//! Shared cancel + pause for **every** download.
//!
//! OneLauncher funnels all file transfers through
//! [`crate::download_verified`]; this module adds cooperative **cancel** and
//! **pause** without touching call sites. A process-wide registry plus
//! per-download [`DownloadControl`]s let a UI cancel/pause a whole session or a
//! single transfer.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use tokio::sync::Notify;

/// `Notify::notify_waiters` keeps no permit, so a resume landing between the
/// flag check and the wait would be missed and the download would hang until
/// the next resume. Re-checking on a timer bounds that window while the notify
/// still gives an instant wake-up in the common case.
const WAKE_RECHECK: Duration = Duration::from_millis(100);

/// Cooperative cancel + pause flag for one (or a group of) download(s).
#[derive(Clone, Default)]
pub struct DownloadControl {
    cancelled: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    wake: Arc<Notify>,
}

impl DownloadControl {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        self.wake.notify_waiters();
    }

    pub fn pause(&self) {
        self.paused.store(true, Ordering::SeqCst);
        // Wake anything waiting on cancel so it re-reads the new pause flag
        // within the bounded re-check instead of sleeping out its timeout.
        self.wake.notify_waiters();
    }

    pub fn resume(&self) {
        self.paused.store(false, Ordering::SeqCst);
        self.wake.notify_waiters();
    }

    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    #[must_use]
    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }

    /// Resolve when not paused. Returns `false` if cancelled while paused.
    pub async fn wait_if_paused(&self) -> bool {
        while self.is_paused() {
            if self.is_cancelled() {
                return false;
            }
            let _ = tokio::time::timeout(WAKE_RECHECK, self.wake.notified()).await;
        }
        !self.is_cancelled()
    }

    /// Resolve as soon as cancel or pause is requested.
    ///
    /// Lets a transfer racing an idle connection (`stream.next()` with no data
    /// arriving) still honour the buttons immediately instead of waiting for
    /// the next chunk or a timeout.
    pub async fn wait_interrupt(&self) {
        while !self.is_cancelled() && !self.is_paused() {
            let _ = tokio::time::timeout(WAKE_RECHECK, self.wake.notified()).await;
        }
    }
}

/// The process-wide flag next to one download's own flag, so every layer of a
/// transfer checks both with a single call.
#[derive(Clone)]
pub struct ControlHandle {
    global: DownloadControl,
    local: DownloadControl,
}

impl ControlHandle {
    #[must_use]
    pub fn new(global: DownloadControl, local: DownloadControl) -> Self {
        Self { global, local }
    }

    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.global.is_cancelled() || self.local.is_cancelled()
    }

    #[must_use]
    pub fn is_paused(&self) -> bool {
        self.global.is_paused() || self.local.is_paused()
    }

    /// Resolve when neither control is paused. Returns `false` if cancelled
    /// while paused.
    pub async fn wait_if_paused(&self) -> bool {
        while self.is_paused() {
            if self.is_cancelled() {
                return false;
            }
            let global = self.global.wake.notified();
            let local = self.local.wake.notified();
            let _ = tokio::time::timeout(WAKE_RECHECK, async {
                tokio::select! {
                    _ = global => {}
                    _ = local => {}
                }
            })
            .await;
        }
        !self.is_cancelled()
    }

    /// Resolve as soon as either control is cancelled or paused.
    pub async fn wait_interrupt(&self) {
        while !self.is_cancelled() && !self.is_paused() {
            let global = self.global.wake.notified();
            let local = self.local.wake.notified();
            let _ = tokio::time::timeout(WAKE_RECHECK, async {
                tokio::select! {
                    _ = global => {}
                    _ = local => {}
                }
            })
            .await;
        }
    }
}

/// RAII guard registering a per-download control; deregisters on drop.
pub struct RegisteredDownload {
    id: u64,
    control: DownloadControl,
}

impl RegisteredDownload {
    #[must_use]
    pub fn control(&self) -> DownloadControl {
        self.control.clone()
    }
    #[must_use]
    pub fn id(&self) -> u64 {
        self.id
    }
}

impl Drop for RegisteredDownload {
    fn drop(&mut self) {
        let mut guard = registry().lock().unwrap();
        guard.remove(&self.id);
        if guard.is_empty() {
            // Nothing is left in flight. A flag left behind by the last
            // cancel/pause would otherwise fail or stall every download that
            // starts after this one, until the app is restarted.
            drop(guard);
            clear_global_state();
        }
    }
}

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn global_cell() -> &'static DownloadControl {
    static G: std::sync::OnceLock<DownloadControl> = std::sync::OnceLock::new();
    G.get_or_init(DownloadControl::new)
}

fn registry() -> &'static Mutex<HashMap<u64, DownloadControl>> {
    static REG: std::sync::OnceLock<Mutex<HashMap<u64, DownloadControl>>> =
        std::sync::OnceLock::new();
    REG.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Register a fresh per-download control.
#[must_use]
pub fn register_download() -> RegisteredDownload {
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let control = DownloadControl::new();
    registry().lock().unwrap().insert(id, control.clone());
    RegisteredDownload { id, control }
}

// ---- process-wide controls (affect every in-flight download) ----

pub fn pause_all() {
    let guard = registry().lock().unwrap();
    if guard.is_empty() {
        // Nothing in flight: a pause left on the global flag would only stall
        // the next download that starts, with no button press to clear it.
        return;
    }
    global_cell().pause();
    for c in guard.values() {
        c.pause();
    }
}
pub fn resume_all() {
    // Always clears: it can only lift a flag, never leave one behind.
    global_cell().resume();
    for c in registry().lock().unwrap().values() {
        c.resume();
    }
}
pub fn cancel_all() {
    let guard = registry().lock().unwrap();
    if guard.is_empty() {
        // Same as pause: with no download to cancel the flag would outlive the
        // click and fail whatever starts next until the app restarts.
        return;
    }
    // The flag goes down first: a download registering while this runs must
    // still see it, and the guard that empties the registry clears it again.
    global_cell().cancel();
    for c in guard.values() {
        c.cancel();
    }
}
/// Clear a global cancel after handling it (per-download cancels are dropped on completion).
pub fn clear_global_cancel() {
    global_cell().cancelled.store(false, Ordering::SeqCst);
}

/// Forget every process-wide flag. A fresh download session starts clean so a
/// cancel issued for the previous one cannot leak into it.
pub fn clear_global_state() {
    let global = global_cell();
    global.cancelled.store(false, Ordering::SeqCst);
    global.paused.store(false, Ordering::SeqCst);
    global.wake.notify_waiters();
}

/// Called when a new install/download session begins.
pub fn begin_download_session() {
    clear_global_state();
    for c in registry().lock().unwrap().values() {
        c.resume();
    }
}

// ---- per-id controls ----
pub fn cancel(id: u64) {
    if let Some(c) = registry().lock().unwrap().get(&id) {
        c.cancel();
    }
}
pub fn pause(id: u64) {
    if let Some(c) = registry().lock().unwrap().get(&id) {
        c.pause();
    }
}
pub fn resume(id: u64) {
    if let Some(c) = registry().lock().unwrap().get(&id) {
        c.resume();
    }
}

// ---- internal used by `download_verified` ----
#[must_use]
pub fn global() -> DownloadControl {
    global_cell().clone()
}
