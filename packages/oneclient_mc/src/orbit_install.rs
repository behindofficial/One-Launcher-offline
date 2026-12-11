//! Orbit-style standalone **vanilla** Minecraft download.
//!
//! Faithful port of Orbit Client's `orbit-core` download method, reusing
//! OneLauncher's shared directory layout. Key properties (from Orbit):
//! - metadata `officialJson`: HTTPS-only host allowlist, no redirects, 30s
//!   timeout, 8 MiB cap, optional SHA-1 verify
//! - `planVersion` / `planAssets` jobs `{url, path, sha1, size}`
//! - **4 concurrent workers**, **3 attempts**, 300ms linear backoff
//! - HTTPS-only **download host allowlist**, no redirects, require HTTP 200
//! - **size == expected && SHA-1 match**, `.part` temp + atomic rename,
//!   delete temp on error, **skip-if-already-valid**
//! - destination must stay inside `root`
//!
//! No mods are added (no Orbit mods, no bundles). Mods can be merged later.

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use futures_util::stream::{self, StreamExt};
use interfrost::api::minecraft::VersionInfo;
use oneclient_common::paths;
use oneclient_events::GroupedProgressSession;
use serde_json::Value;

use crate::McCtx;
use crate::error::{McError, McResult};

const META_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const ASSETS_URL: &str = "https://resources.download.minecraft.net";
const META_TIMEOUT_SECS: u64 = 30;
const CONNECT_TIMEOUT_SECS: u64 = 15;
const READ_TIMEOUT_SECS: u64 = 30;
const MAX_META_BYTES: usize = 8 * 1024 * 1024;
const MAX_SIZE: u64 = 2_147_483_648;
const CONCURRENCY: usize = 4;
const ATTEMPTS: u32 = 3;
const RETRY_BASE_MS: u64 = 300;

/// Orbit download hosts (HTTPS only, exact match).
const DOWNLOAD_HOSTS: [&str; 6] = [
    "piston-data.mojang.com",
    "piston-meta.mojang.com",
    "resources.download.minecraft.net",
    "libraries.minecraft.net",
    "launcher.mojang.com",
    "launchermeta.mojang.com",
];
/// Orbit metadata hosts.
const META_HOSTS: [&str; 3] = [
    "piston-meta.mojang.com",
    "launchermeta.mojang.com",
    "piston-data.mojang.com",
];

#[derive(Clone, Debug)]
struct Job {
    url: String,
    path: PathBuf,
    sha1: String,
    size: u64,
}

// ---- Orbit `officialJson` ----

fn host_of(url: &reqwest::Url) -> McResult<String> {
    let host = url
        .host_str()
        .ok_or_else(|| orbit_err("unapproved metadata source"))?
        .to_string();
    Ok(host)
}

fn orbit_err(msg: &str) -> McError {
    McError::Orbit(msg.to_string())
}

async fn official_json(http: &reqwest::Client, url: &str, sha1: Option<&str>) -> McResult<Value> {
    let parsed = reqwest::Url::parse(url).map_err(|_| orbit_err("unapproved metadata source"))?;
    if parsed.scheme() != "https" {
        return Err(orbit_err("unapproved metadata source"));
    }
    let host = host_of(&parsed)?;
    if !META_HOSTS.contains(&host.as_str()) {
        return Err(orbit_err("unapproved metadata source"));
    }
    let resp = http
        .get(parsed)
        .timeout(std::time::Duration::from_secs(META_TIMEOUT_SECS))
        .send()
        .await
        .map_err(|e| orbit_err(&format!("metadata request failed: {e}")))?;
    // Orbit rejects redirects; reqwest never sees one with Policy::none
    if !resp.status().is_success() {
        return Err(orbit_err(&format!(
            "metadata request failed (HTTP {})",
            resp.status().as_u16()
        )));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| orbit_err(&format!("metadata read failed: {e}")))?;
    if bytes.len() > MAX_META_BYTES {
        return Err(orbit_err("metadata exceeded the size limit"));
    }
    if let Some(want) = sha1 {
        let got = hex_sha1(&bytes);
        if !got.eq_ignore_ascii_case(want) {
            return Err(orbit_err("metadata checksum mismatch"));
        }
    }
    serde_json::from_slice(&bytes).map_err(|e| orbit_err(&format!("invalid metadata JSON: {e}")))
}

// ---- Orbit `downloadJob` + `allowed` ----

fn valid_sha1(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn download_job(root: &Path, url: &str, sha1: &str, size: u64, relative: &str) -> McResult<Job> {
    if !url.starts_with("https://") || !valid_sha1(sha1) || size == 0 || size > MAX_SIZE {
        return Err(orbit_err("official metadata has an invalid download entry"));
    }
    let parsed = reqwest::Url::parse(url).map_err(|_| orbit_err("unapproved download host"))?;
    let host = host_of(&parsed)?;
    if !DOWNLOAD_HOSTS.contains(&host.as_str()) {
        return Err(orbit_err("unapproved download host"));
    }
    let path = inside(root, relative)?;
    Ok(Job {
        url: url.to_string(),
        path,
        sha1: sha1.to_string(),
        size,
    })
}

/// Orbit `inside` + `validate` destination escape checks.
fn inside(root: &Path, relative: &str) -> McResult<PathBuf> {
    let result = root.join(relative.replace('/', std::path::MAIN_SEPARATOR_STR));
    let canon_root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut full = canon_root.clone();
    for comp in Path::new(&relative).components() {
        match comp {
            Component::Normal(c) => full.push(c),
            Component::CurDir => {}
            _ => return Err(orbit_err("destination escapes root")),
        }
    }
    if !full.starts_with(&canon_root) {
        return Err(orbit_err("destination escapes root"));
    }
    let _ = result;
    Ok(full)
}

/// Orbit `allowed(rules)` — Windows x64 features subset.
fn allowed(rules: Option<&Value>, features: &[(&str, bool)]) -> bool {
    let Some(rules) = rules.and_then(|r| r.as_array()) else {
        return true;
    };
    if rules.is_empty() {
        return true;
    }
    let mut allow = false;
    for rule in rules {
        if let Some(os) = rule.get("os").and_then(|o| o.as_object()) {
            if let Some(name) = os.get("name").and_then(|n| n.as_str()) {
                if name != "windows" {
                    continue;
                }
            }
            if let Some(arch) = os.get("arch").and_then(|a| a.as_str()) {
                if !matches!(arch, "x86_64" | "amd64") {
                    continue;
                }
            }
            // os.version regex ignored on this path (Orbit checks it; vanilla Mojang rules rarely use it)
        }
        if let Some(req) = rule.get("features").and_then(|f| f.as_object()) {
            let satisfied = req.iter().all(|(k, v)| {
                let want = v.as_bool().unwrap_or(false);
                let have = features
                    .iter()
                    .find(|(n, _)| n == k)
                    .map(|(_, val)| *val)
                    .unwrap_or(false);
                have == want
            });
            if !satisfied {
                continue;
            }
        }
        allow = rule.get("action").and_then(|a| a.as_str()) == Some("allow");
    }
    allow
}

// ---- Orbit `planVersion` (vanilla, no mods) ----

fn plan_version(root: &Path, meta: &Value) -> McResult<Vec<Job>> {
    let mut jobs = Vec::new();
    // client.jar
    if let Some(client) = meta.pointer("/downloads/client") {
        let url = client.get("url").and_then(|u| u.as_str()).unwrap_or("");
        let sha1 = client.get("sha1").and_then(|s| s.as_str()).unwrap_or("");
        let size = client.get("size").and_then(|s| s.as_u64()).unwrap_or(0);
        let id = meta.get("id").and_then(|i| i.as_str()).unwrap_or("version");
        jobs.push(download_job(
            root,
            url,
            sha1,
            size,
            &format!("versions/{id}/{id}.jar"),
        )?);
    }
    // libraries (rules-filtered) + windows natives
    if let Some(libs) = meta.get("libraries").and_then(|l| l.as_array()) {
        for lib in libs {
            if !allowed(lib.get("rules"), &[]) {
                continue;
            }
            let downloads = lib.get("downloads");
            if let Some(artifact) = downloads.and_then(|d| d.get("artifact")) {
                if let (Some(url), Some(sha1), Some(size), Some(path)) = (
                    artifact.get("url").and_then(|u| u.as_str()),
                    artifact.get("sha1").and_then(|s| s.as_str()),
                    artifact.get("size").and_then(|s| s.as_u64()),
                    artifact.get("path").and_then(|p| p.as_str()),
                ) {
                    jobs.push(download_job(
                        root,
                        url,
                        sha1,
                        size,
                        &format!("libraries/{path}"),
                    )?);
                }
            }
            // natives.windows + classifiers[classifier.replace(${arch},"64")]
            if let Some(classifier) = lib
                .pointer("/natives/windows")
                .and_then(|c| c.as_str())
                .map(|c| c.replace("${arch}", "64"))
            {
                if let Some(native) = downloads
                    .and_then(|d| d.get("classifiers"))
                    .and_then(|c| c.get(&classifier))
                {
                    if let (Some(url), Some(sha1), Some(size), Some(path)) = (
                        native.get("url").and_then(|u| u.as_str()),
                        native.get("sha1").and_then(|s| s.as_str()),
                        native.get("size").and_then(|s| s.as_u64()),
                        native.get("path").and_then(|p| p.as_str()),
                    ) {
                        jobs.push(download_job(
                            root,
                            url,
                            sha1,
                            size,
                            &format!("libraries/{path}"),
                        )?);
                    }
                }
            }
        }
    }
    // asset index json
    if let Some(ai) = meta.get("assetIndex") {
        let url = ai.get("url").and_then(|u| u.as_str()).unwrap_or("");
        let sha1 = ai.get("sha1").and_then(|s| s.as_str()).unwrap_or("");
        let size = ai.get("size").and_then(|s| s.as_u64()).unwrap_or(0);
        let id = ai.get("id").and_then(|i| i.as_str()).unwrap_or("assets");
        jobs.push(download_job(
            root,
            url,
            sha1,
            size,
            &format!("assets/indexes/{id}.json"),
        )?);
    }
    // dedup by path
    let mut seen = std::collections::HashSet::new();
    jobs.retain(|j| seen.insert(j.path.clone()));
    Ok(jobs)
}

// ---- Orbit `planAssets` ----

fn plan_assets(root: &Path, index: &Value) -> McResult<Vec<Job>> {
    let mut jobs = Vec::new();
    let objects = index
        .get("objects")
        .and_then(|o| o.as_object())
        .ok_or_else(|| orbit_err("invalid asset index"))?;
    let mut seen = std::collections::HashSet::new();
    for (_name, obj) in objects {
        let hash = obj
            .get("hash")
            .and_then(|h| h.as_str())
            .ok_or_else(|| orbit_err("invalid asset hash"))?;
        let size = obj.get("size").and_then(|s| s.as_u64()).unwrap_or(0);
        if hash.len() != 40 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(orbit_err("invalid asset hash"));
        }
        let (h2, url) = (&hash[0..2], format!("{ASSETS_URL}/{}/{hash}", &hash[0..2]));
        let job = download_job(
            root,
            &url,
            hash,
            size,
            &format!("assets/objects/{h2}/{hash}"),
        )?;
        if seen.insert(job.path.clone()) {
            jobs.push(job);
        }
    }
    Ok(jobs)
}

// ---- Orbit download worker ----

fn hex_sha1(bytes: &[u8]) -> String {
    polyio::sha1_bytes(bytes)
}

fn sha1_file(path: &Path) -> Option<String> {
    polyio::sha1_file_sync(path).ok()
}

fn already_valid(job: &Job) -> bool {
    std::fs::metadata(&job.path).is_ok_and(|m| m.len() == job.size)
        && sha1_file(&job.path).is_some_and(|h| h.eq_ignore_ascii_case(&job.sha1))
}

async fn download_one(http: &reqwest::Client, job: &Job) -> Result<(), String> {
    // honor shared cancel + pause (every downloadable thing)
    let _registered = oneclient_net::register_download();
    let control = oneclient_net::ControlHandle::new(
        oneclient_net::global_download_control(),
        _registered.control(),
    );
    if control.is_cancelled() {
        return Err(CANCELLED.to_string());
    }
    if !control.wait_if_paused().await {
        return Err(CANCELLED.to_string());
    }
    if already_valid(job) {
        return Ok(());
    }
    let parsed =
        reqwest::Url::parse(&job.url).map_err(|_| "unapproved download host".to_string())?;
    if parsed.scheme() != "https" {
        return Err("only HTTPS downloads are allowed".into());
    }
    let host = parsed.host_str().unwrap_or("").to_string();
    if !DOWNLOAD_HOSTS.contains(&host.as_str()) {
        return Err("unapproved download host".into());
    }
    let mut resp = http
        .get(parsed)
        .send()
        .await
        .map_err(|e| format!("request failed: {e}"))?;
    // no redirects (Policy::none); require 200
    if resp.status().as_u16() != 200 {
        return Err(format!("download HTTP {}: {host}", resp.status().as_u16()));
    }
    if let Some(parent) = job.path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| e.to_string())?;
    }
    let temp = job
        .path
        .with_extension(format!("orbit-part-{}", std::process::id()));

    // Streamed chunk by chunk rather than buffered in one `bytes()` call, so a
    // cancel or pause lands inside the transfer instead of after the whole body.
    // size cap + hash verified BEFORE the final rename.
    let result: Result<(), String> = async {
        use tokio::io::AsyncWriteExt;

        let mut file = tokio::fs::File::create(&temp)
            .await
            .map_err(|e| e.to_string())?;
        let mut hasher = polyio::ChecksumStream::new(polyio::ChecksumAlgorithm::Sha1);
        let mut written = 0u64;

        loop {
            if control.is_cancelled() {
                return Err(CANCELLED.to_string());
            }
            if !control.wait_if_paused().await {
                return Err(CANCELLED.to_string());
            }
            let Some(chunk) = resp
                .chunk()
                .await
                .map_err(|e| format!("read failed: {e}"))?
            else {
                break;
            };
            written += chunk.len() as u64;
            hasher.update(&chunk);
            file.write_all(&chunk).await.map_err(|e| e.to_string())?;
        }
        file.flush().await.map_err(|e| e.to_string())?;
        drop(file);

        if written != job.size {
            return Err(format!("size mismatch: {}", job.path.display()));
        }
        if !hasher.finish().eq_ignore_ascii_case(&job.sha1) {
            return Err(format!("checksum mismatch: {}", job.path.display()));
        }

        // fsync
        if let Ok(f) = tokio::fs::File::open(&temp).await {
            let _ = f.sync_all().await;
        }
        tokio::fs::rename(&temp, &job.path)
            .await
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    .await;

    if result.is_err() {
        let _ = tokio::fs::remove_file(&temp).await;
    }
    result
}

/// Retries are for flaky networks; a cancel is a decision, so it is not
/// retried and it is reported as a cancellation rather than an Orbit failure.
const CANCELLED: &str = "download cancelled";

async fn download_jobs(http: &reqwest::Client, jobs: Vec<Job>) -> McResult<usize> {
    let total = jobs.len();
    let http = Arc::new(http.clone());
    let mut results = stream::iter(jobs.into_iter().map(|job| {
        let http = http.clone();
        async move {
            let mut last = Ok(());
            for attempt in 0..ATTEMPTS {
                match download_one(&http, &job).await {
                    Ok(()) => return Ok(()),
                    Err(e) => {
                        let cancelled = e == CANCELLED;
                        last = Err(e);
                        if cancelled {
                            return last;
                        }
                        if attempt + 1 < ATTEMPTS {
                            tokio::time::sleep(std::time::Duration::from_millis(
                                RETRY_BASE_MS * u64::from(attempt + 1),
                            ))
                            .await;
                        }
                    }
                }
            }
            last
        }
    }))
    .buffer_unordered(CONCURRENCY);

    let mut ok = 0usize;
    while let Some(r) = results.next().await {
        match r {
            Ok(()) => ok += 1,
            Err(e) if e == CANCELLED => {
                return Err(oneclient_net::RequestError::Cancelled.into());
            }
            Err(e) => return Err(orbit_err(&e)),
        }
    }
    let _ = total;
    Ok(ok)
}

/// Faithful Orbit `installBase` for **vanilla** Minecraft, into OneLauncher dirs.
/// Returns parsed `VersionInfo`. Downloads game files; **no mods**.
pub async fn install_vanilla(
    _ctx: &McCtx,
    _progress: &GroupedProgressSession,
    mc_version: &str,
    force: bool,
) -> McResult<VersionInfo> {
    let http = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(std::time::Duration::from_secs(CONNECT_TIMEOUT_SECS))
        .read_timeout(std::time::Duration::from_secs(READ_TIMEOUT_SECS))
        .user_agent(concat!("OneClient ", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| orbit_err(&e.to_string()))?;

    // version manifest -> entry -> metadata (sha1 verified)
    let manifest = official_json(&http, META_URL, None).await?;
    let entry = manifest
        .pointer("/versions")
        .and_then(|v| v.as_array())
        .and_then(|arr| {
            arr.iter()
                .find(|v| v.get("id").and_then(|i| i.as_str()) == Some(mc_version))
        })
        .cloned()
        .ok_or_else(|| orbit_err("this version is missing from the official Minecraft manifest"))?;
    let meta_url = entry
        .get("url")
        .and_then(|u| u.as_str())
        .ok_or_else(|| orbit_err("missing version url"))?;
    let meta_sha1 = entry.get("sha1").and_then(|s| s.as_str());
    let meta = official_json(&http, meta_url, meta_sha1).await?;

    let id = meta
        .get("id")
        .and_then(|i| i.as_str())
        .unwrap_or(mc_version)
        .to_string();
    let version_info: VersionInfo = serde_json::from_value(meta.clone())
        .map_err(|e| orbit_err(&format!("unsupported metadata: {e}")))?;

    // write version json (vanilla target dir in OneLauncher layout too)
    let versions_root = paths::versions_dir().map_err(|e| orbit_err(&e.to_string()))?;
    let vdir = versions_root.join(&id);
    std::fs::create_dir_all(&vdir).map_err(|e| orbit_err(&e.to_string()))?;
    let vjson_path = vdir.join(format!("{id}.json"));
    std::fs::write(
        &vjson_path,
        serde_json::to_vec_pretty(&meta).unwrap_or_default(),
    )
    .map_err(|e| orbit_err(&e.to_string()))?;

    // OneLauncher layout: everything under data_dir/metadata.
    let shared = paths::metadata_dir().map_err(|e| orbit_err(&e.to_string()))?;

    let jobs = plan_version(&shared, &meta)?;
    // The asset index job is part of `jobs`; after downloading, read it for planAssets.
    let _ = force;
    download_jobs(&http, jobs).await?;

    // asset index id -> file
    let asset_id = meta
        .pointer("/assetIndex/id")
        .and_then(|i| i.as_str())
        .unwrap_or("assets");
    let index_path = shared
        .join("assets")
        .join("indexes")
        .join(format!("{asset_id}.json"));
    if index_path.exists() {
        let index_bytes = std::fs::read(&index_path).map_err(|e| orbit_err(&e.to_string()))?;
        let index: Value = serde_json::from_slice(&index_bytes)
            .map_err(|e| orbit_err(&format!("invalid asset index: {e}")))?;
        let asset_jobs = plan_assets(&shared, &index)?;
        download_jobs(&http, asset_jobs).await?;
    }

    Ok(version_info)
}

/// Re-export the retry count for transparency/testing.
pub const ORBIT_ATTEMPTS: u32 = ATTEMPTS;
pub const ORBIT_CONCURRENCY: usize = CONCURRENCY;
