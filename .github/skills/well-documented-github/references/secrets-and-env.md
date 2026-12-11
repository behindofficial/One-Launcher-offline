# Secrets and environment variables

Use this for SKILL.md Phase 3b. Two goals: nothing secret ever reaches GitHub, and anyone cloning the repo can see exactly what configuration the project needs.

## Contents

- What counts as a secret
- Scanning before you push
- If a secret is found
- Discovering the environment variables the project uses
- Writing `.env.sample`
- Non-`.env` places secrets hide
- Verifying

## What counts as a secret

API keys and tokens, passwords, database URLs with credentials, OAuth client secrets, JWT/signing/encryption keys, private keys and certificates (`*.pem`, `*.key`, `*.p12`, `*.pfx`), keystores (`*.jks`, `*.keystore`), service-account JSON, cloud credentials, webhook secrets, session secrets, SSH keys, `.npmrc` / `.pypirc` files containing auth tokens, and any real personal data (customer exports, dumps).

Values that are public by design are not secrets even though they sit in env files: for example frontend-exposed keys prefixed `NEXT_PUBLIC_`, `VITE_`, `REACT_APP_`, `EXPO_PUBLIC_`. They still belong in `.env.sample` as placeholders, and the README should note that these values are visible to anyone using the app.

## Scanning before you push

Run all of these and read the results; do not just run one tool and trust silence.

```bash
# 1. Env and credential files already tracked?
git ls-files | grep -iE '(^|/)\.env($|\.)|secret|credential|\.pem$|\.key$|\.p12$|\.pfx$|\.jks$|\.keystore$|id_rsa|service-account'

# 2. Same check for files about to be added
git status --short | grep -iE '\.env|secret|credential|\.pem|\.key|\.p12|\.pfx|\.jks|\.keystore'

# 3. Secret-looking strings in tracked and staged content
git grep -nIE '(api[_-]?key|secret|token|passwd|password|private[_-]?key|client[_-]?secret)\s*[:=]\s*["'\''][^"'\'' ]{8,}' -- . ':!*.lock' ':!package-lock.json'
git grep -nIE 'AKIA[0-9A-Z]{16}|ghp_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9_]{20,}|xox[baprs]-[A-Za-z0-9-]{10,}|sk-[A-Za-z0-9]{20,}|AIza[0-9A-Za-z_-]{35}|-----BEGIN (RSA |EC |OPENSSH |)PRIVATE KEY-----'

# 4. Connection strings with embedded credentials
git grep -nIE '[a-z]+://[^/\s:@]+:[^/\s@]+@'

# 5. Secrets that were committed earlier in history
git log --all --oneline -- '*.env' '.env*' '*.pem' '*.key' '*.keystore'
```

If a dedicated scanner is installed, run it too: `gitleaks detect --source . --no-banner`, `trufflehog git file://. --only-verified`, or `git secrets --scan`. Do not install global tooling without being asked; the grep checks above are the baseline.

Treat matches carefully: `password = "changeme"` in a test fixture or a clearly fake placeholder is not a leak, but a real-looking token is. When unsure, treat it as real and ask.

## If a secret is found

1. **In the working tree only (not yet committed):** move the value into an ignored `.env` (or the proper secret store), replace the code with an environment lookup, add the key to `.env.sample` with a placeholder, and make sure the file is ignored.
2. **Tracked but never pushed:** `git rm --cached <file>`, ignore it, and consider whether it is in local commits that need amending before the first push. Tell the user.
3. **Already pushed, or in history that will be pushed:** stop pushing. Tell the user plainly which secret, which commit, and that it must be treated as compromised: **rotate or revoke it first**, because deleting a file does not remove it from history or from forks and caches. Offer history cleanup (`git filter-repo` or BFG) as a separate, explicit step that requires their approval, since it rewrites history and needs a force push. Never do it silently.
4. **Found in a repo you are auditing on GitHub:** report it in your summary, recommend rotation, and, if the repo has GitHub secret scanning or push protection available, mention enabling it. Do not paste the secret value into issues, PR text, or your report; reference file and line only.

## Discovering the environment variables the project uses

Derive the key list from the project itself, never from memory or guesswork. Search for reads of the environment in the languages present:

```bash
# JavaScript / TypeScript
git grep -nE 'process\.env\.[A-Z0-9_]+|import\.meta\.env\.[A-Z0-9_]+|Deno\.env\.get'
# Python
git grep -nE "os\.environ(\[|\.get\()|os\.getenv\(|getenv\(|env\(['\"]|config\(['\"]"
# Java / Kotlin / Spring
git grep -nE 'System\.getenv|@Value\("\$\{|\$\{[A-Z0-9_]+\}'
# Go
git grep -nE 'os\.Getenv|os\.LookupEnv|viper\.'
# Ruby
git grep -nE "ENV\[|ENV\.fetch"
# PHP / Laravel
git grep -nE "getenv\(|env\(['\"]|\\\$_ENV"
# Rust
git grep -nE 'env::var|std::env'
# .NET
git grep -nE 'GetEnvironmentVariable|Configuration\['
# Shell / Docker / CI / infra
git grep -nE '\$\{?[A-Z][A-Z0-9_]{2,}\}?' -- Dockerfile 'docker-compose*.yml' '.github/workflows/*' Makefile '*.sh'
```

Also read: existing `.env*` files (for key names only, never copy values), `docker-compose.yml` `environment:` / `env_file:` blocks, CI workflow `env:` and `secrets.*` references, framework config (`next.config.js`, `settings.py`, `application.yml`, `config/*.php`), and any README setup section that mentions variables.

Record for each key: name, what it is for, whether it is required or optional, a default if the code defines one, and where it is read.

## Writing `.env.sample`

Create it when the project reads environment variables and no `.env.sample` or `.env.example` exists. If one exists, diff it against the discovered keys and add what is missing, remove keys the code no longer reads, and leave the author's wording where it is still correct. Follow the file name the project already uses (`.env.example` vs `.env.sample`); if neither exists, use `.env.sample`.

Rules:

- **Never copy real values.** Use obvious placeholders: `your-api-key-here`, `postgres://user:password@localhost:5432/dbname`, `change-me`, `sk-xxxxxxxx`, `https://example.com`.
- Keep real, harmless defaults where the code defines them (`PORT=3000`, `LOG_LEVEL=info`, `NODE_ENV=development`).
- One short comment per key explaining what it is, whether it is required, and where to get it. Group related keys under headers.
- Include every key the app needs to start and run its documented features; mark optional ones as optional.
- For multiple environments, ship one sample (`.env.sample`), or `.env.development.sample` and `.env.production.sample` if the project really uses them, and say which in the README.
- Make sure `.gitignore` ignores the real files but not the sample (`.env`, `.env.*`, then `!.env.sample`, `!.env.example`).
- Document usage in the README: `cp .env.sample .env`, then fill in the values.

Example:

```dotenv
# ---------- App ----------
# Port the server listens on (optional, default 3000)
PORT=3000
# development | production
NODE_ENV=development

# ---------- Database ----------
# Required. Postgres connection string
DATABASE_URL=postgres://user:password@localhost:5432/app_db

# ---------- Auth ----------
# Required. Long random string used to sign sessions (generate with: openssl rand -hex 32)
SESSION_SECRET=change-me
# Required for Google login. Create at https://console.cloud.google.com/apis/credentials
GOOGLE_CLIENT_ID=your-google-client-id
GOOGLE_CLIENT_SECRET=your-google-client-secret

# ---------- Third-party ----------
# Optional. Enables email sending
SMTP_URL=smtp://user:password@smtp.example.com:587
```

## Non-`.env` places secrets hide

Check these as well; they are the usual misses:

- `appsettings*.json`, `application*.properties|yml`, `config/secrets.yml`, `config/database.yml`, `wp-config.php`, `settings_local.py`
- `local.properties`, `key.properties`, `gradle.properties` (signing passwords, tokens)
- `*.tfvars`, `terraform.tfstate`
- `docker-compose.yml` with inline passwords, Kubernetes `Secret` manifests with real base64 values
- Notebooks (`*.ipynb`) with keys in cell source or outputs
- Hard-coded keys in tests, scripts, `Makefile`, CI files
- Firebase/Google service-account JSON; `google-services.json` and similar client configs are usually public, but check for private keys (see `gitignore-by-stack.md`, judgment calls)
- Postman/Insomnia exports with auth headers, and HAR files

## Verifying

Before pushing:

```bash
git check-ignore -v .env           # should print the rule that ignores it
git ls-files | grep -E '(^|/)\.env' # should list only .env.sample / .env.example
git diff --staged | grep -iE 'secret|token|password|api[_-]?key' # read every hit
```

After pushing, confirm on GitHub that `.env` is not in the file list and that `.env.sample` is.
