# `.gitignore` by stack

Use this when building or auditing `.gitignore` (SKILL.md, Phase 3a). Detect the stacks from the manifests first, then combine the universal block with one block per detected stack. Keep the user's existing rules, merge, group by section with comment headers, and remove duplicates.

The goal is simple: only source and production-ready files are committed. Dependencies, compiled output, caches, local tool state, IDE files, logs, local databases and secrets stay on the machine.

## Contents

- Universal block
- Per-stack blocks
- Must NOT be ignored (common mistakes)
- Judgment calls
- Verification commands

## Universal block (always)

```gitignore
# --- OS ---
.DS_Store
.AppleDouble
.LSOverride
._*
.Spotlight-V100
.Trashes
Thumbs.db
ehthumbs.db
Desktop.ini
$RECYCLE.BIN/
*.lnk
.directory

# --- Editors and IDEs (keep shared team settings, see exceptions) ---
.idea/
*.iml
*.iws
.vscode/*
!.vscode/settings.json
!.vscode/extensions.json
!.vscode/launch.json
!.vscode/tasks.json
.vs/
*.swp
*.swo
*~
.project
.classpath
.settings/
.history/
*.sublime-workspace
*.sublime-project
.fleet/
.zed/

# --- Logs and temp ---
*.log
logs/
npm-debug.log*
yarn-debug.log*
yarn-error.log*
pnpm-debug.log*
tmp/
temp/
*.tmp
*.temp
*.bak
*.orig
*.rej

# --- Secrets and credentials (see secrets-and-env.md) ---
.env
.env.*
!.env.sample
!.env.example
!.env.template
*.pem
*.key
*.p12
*.pfx
*.crt
*.cer
*.jks
*.keystore
id_rsa*
id_ed25519*
*.gpg
credentials.json
service-account*.json
secrets.*
*.secret
.netrc
.pypirc
.aws/
.ssh/

# --- Local databases and data dumps ---
*.sqlite
*.sqlite3
*.db
*.sql.gz
dump.rdb

# --- Coverage and test output ---
coverage/
.coverage
.coverage.*
htmlcov/
.nyc_output/
test-results/
playwright-report/

# --- Archives of build output (adjust if you ship them on purpose) ---
*.tar.gz
*.tgz
*.zip
*.rar
*.7z
```

## Per-stack blocks

### Node.js / JavaScript / TypeScript (npm, pnpm, yarn, bun)

```gitignore
node_modules/
jspm_packages/
.pnpm-store/
.npm/
.yarn/*
!.yarn/patches
!.yarn/plugins
!.yarn/releases
!.yarn/sdks
!.yarn/versions
.pnp.*
dist/
build/
out/
.cache/
.parcel-cache/
.turbo/
.nx/
.eslintcache
.stylelintcache
*.tsbuildinfo
.rpt2_cache/
.rts2_cache_*/
.node_repl_history
*.tgz
```

Frameworks and tooling (add only if detected):

```gitignore
.next/                 # Next.js
next-env.d.ts
.nuxt/                 # Nuxt
.output/
.svelte-kit/           # SvelteKit
.astro/                # Astro
.angular/              # Angular
.docusaurus/           # Docusaurus
.vitepress/cache/
.vitepress/dist/
.expo/                 # Expo / React Native
.expo-shared/
web-build/
storybook-static/
.vercel/
.netlify/
.wrangler/             # Cloudflare
.dev.vars
.serverless/
.firebase/
firebase-debug.log*
.cache-loader/
.temp/
```

Commit lockfiles (`package-lock.json`, `pnpm-lock.yaml`, `yarn.lock`, `bun.lockb`) for applications. For a published library, committing them is still fine; just be consistent with the project.

### Python

```gitignore
__pycache__/
*.py[cod]
*$py.class
*.so
.Python
.venv/
venv/
env/
ENV/
.python-version        # remove this line if the team pins versions via pyenv on purpose
build/
dist/
develop-eggs/
eggs/
.eggs/
*.egg-info/
*.egg
pip-wheel-metadata/
wheels/
.installed.cfg
pip-log.txt
.pytest_cache/
.mypy_cache/
.ruff_cache/
.pytype/
.pyre/
.hypothesis/
.tox/
.nox/
.ipynb_checkpoints/
*.ipynb_checkpoints
.pdm-python
.pdm-build/
__pypackages__/
celerybeat-schedule
instance/              # Flask instance folder
local_settings.py      # Django
staticfiles/
media/
```

Commit `poetry.lock`, `uv.lock`, `Pipfile.lock`, `requirements.txt` for applications.

### Java / Kotlin / Gradle / Maven / Android

```gitignore
.gradle/
build/
!gradle/wrapper/gradle-wrapper.jar
!**/src/main/**/build/
!**/src/test/**/build/
target/
!.mvn/wrapper/maven-wrapper.jar
.mvn/timing.properties
*.class
*.jar
*.war
*.ear
hs_err_pid*
replay_pid*
out/
bin/
.kotlin/
.apt_generated/
.factorypath
.springBeans
```

Android (add if `AndroidManifest.xml` or `com.android` plugin found):

```gitignore
local.properties
*.apk
*.aab
*.ap_
*.dex
captures/
.externalNativeBuild/
.cxx/
proguard/
lint/intermediates/
lint/generated/
lint/outputs/
lint/tmp/
gen/
```

`*.jar` ignores libraries too; keep the `!gradle/wrapper/gradle-wrapper.jar` exception and add others the project vendors on purpose. Keep `google-services.json` / `GoogleService-Info.plist` out only if they contain private project keys the owner wants private (see judgment calls).

### Go

```gitignore
bin/
*.exe
*.exe~
*.dll
*.dylib
*.test
*.out
coverage.txt
go.work
go.work.sum
```

`vendor/` is ignored only if the project does not commit vendored dependencies on purpose.

### Rust

```gitignore
target/
**/*.rs.bk
*.pdb
```

Commit `Cargo.lock` for binaries and applications. Libraries traditionally ignore it, but committing is acceptable.

### C / C++ / CMake

```gitignore
build/
cmake-build-*/
CMakeCache.txt
CMakeFiles/
cmake_install.cmake
CTestTestfile.cmake
Makefile.in
compile_commands.json
*.o
*.obj
*.a
*.lib
*.so
*.so.*
*.dylib
*.dll
*.exe
*.out
*.gch
*.pch
*.d
.cache/
.ccls-cache/
.clangd/
```

### C# / .NET

```gitignore
[Bb]in/
[Oo]bj/
[Dd]ebug/
[Rr]elease/
x64/
x86/
*.user
*.suo
*.userosscache
*.sln.docstates
.vs/
packages/
*.nupkg
*.snupkg
TestResults/
*.pidb
*.binlog
project.lock.json
appsettings.Development.json   # only if it holds local secrets; otherwise commit it
secrets.json
```

### PHP / Laravel / Symfony / WordPress

```gitignore
vendor/
composer.phar
.phpunit.result.cache
.phpunit.cache/
.php-cs-fixer.cache
.phpstan.cache
# Laravel
/storage/*.key
/storage/logs/
/storage/framework/cache/
/storage/framework/sessions/
/storage/framework/views/
/bootstrap/cache/
/public/hot
/public/storage
/public/build
Homestead.json
Homestead.yaml
# Symfony
/var/
/public/bundles/
# WordPress (themes/plugins repo)
wp-config.php
wp-content/uploads/
wp-content/cache/
```

### Ruby / Rails

```gitignore
.bundle/
vendor/bundle/
log/
tmp/
coverage/
public/assets/
public/packs/
public/packs-test/
config/master.key
config/credentials/*.key
db/*.sqlite3
db/*.sqlite3-journal
storage/
.byebug_history
*.gem
.rvmrc
.ruby-gemset
```

### Swift / iOS / macOS

```gitignore
.build/
DerivedData/
xcuserdata/
*.xcuserstate
*.xcscmblueprint
*.xccheckout
*.hmap
*.ipa
*.dSYM.zip
*.dSYM
Pods/
Carthage/Build/
.swiftpm/
*.moved-aside
*.mode1v3
*.mode2v3
*.perspectivev3
fastlane/report.xml
fastlane/Preview.html
fastlane/screenshots/**/*.png
fastlane/test_output
```

Commit `Podfile.lock` and `Package.resolved` for apps.

### Flutter / Dart

```gitignore
.dart_tool/
.packages
.pub-cache/
.pub/
build/
.flutter-plugins
.flutter-plugins-dependencies
.metadata
*.g.dart               # only if generated files are rebuilt in CI; otherwise commit them
*.freezed.dart         # same rule
ios/Pods/
ios/.symlinks/
ios/Flutter/Generated.xcconfig
ios/Flutter/flutter_export_environment.sh
android/.gradle/
android/local.properties
android/key.properties
```

Commit `pubspec.lock` for apps, not for packages.

### Unity / Godot / game engines

```gitignore
# Unity
[Ll]ibrary/
[Tt]emp/
[Oo]bj/
[Bb]uild/
[Bb]uilds/
[Ll]ogs/
[Uu]ser[Ss]ettings/
[Mm]emoryCaptures/
*.csproj
*.sln
*.pidb.meta
*.pdb.meta
# Godot
.godot/
.import/
export.cfg
export_presets.cfg
*.translation
# Unreal
Binaries/
DerivedDataCache/
Intermediate/
Saved/
```

Large binary assets belong in Git LFS (see judgment calls).

### Terraform / IaC / cloud tooling

```gitignore
.terraform/
.terraform.lock.hcl    # keep committed if you want reproducible providers; remove this line then
*.tfstate
*.tfstate.*
*.tfvars
*.tfvars.json
!example.tfvars
crash.log
crash.*.log
override.tf
override.tf.json
*_override.tf
.terragrunt-cache/
.pulumi/
cdk.out/
.aws-sam/
.serverless/
.vagrant/
```

### Docker / Kubernetes / Helm

```gitignore
docker-compose.override.yml
.docker/
*.pid
charts/*.tgz
kubeconfig
*.kubeconfig
```

### Data science, ML and notebooks

```gitignore
.ipynb_checkpoints/
data/raw/
data/processed/
datasets/
*.csv.gz
*.parquet
*.feather
*.h5
*.hdf5
*.pkl
*.pickle
*.npy
*.npz
*.ckpt
*.pt
*.pth
*.onnx
*.safetensors
wandb/
mlruns/
runs/
lightning_logs/
.dvc/cache
.dvc/tmp
outputs/
```

If large data or model files must travel with the repo, use Git LFS or DVC and say so in the README. Check `git lfs` availability before relying on it.

### R / Julia / MATLAB

```gitignore
# R
.Rproj.user/
.Rhistory
.RData
.Ruserdata
renv/library/
renv/staging/
# Julia
Manifest.toml          # commit for applications, ignore for libraries
.julia/
# MATLAB
*.asv
*.autosave
*.mex*
slprj/
```

### Elixir / Erlang / Haskell / Scala / OCaml / Clojure / Lua

```gitignore
# Elixir / Erlang
_build/
deps/
*.ez
erl_crash.dump
.fetch
.elixir_ls/
# Haskell
.stack-work/
dist-newstyle/
dist/
*.hi
*.o
# Scala / sbt
.bsp/
.metals/
.bloop/
.ammonite/
target/
project/target/
project/project/
# OCaml
_build/
_opam/
# Clojure
.lein-*
.nrepl-port
.cpcache/
target/
# Lua
luac.out
```

### Mobile and desktop cross-platform extras

```gitignore
# Electron / Tauri
out/
release/
src-tauri/target/
src-tauri/gen/
# React Native
ios/Pods/
android/app/build/
*.jsbundle
```

### Backend-as-a-service and local CLI state

```gitignore
.supabase/
supabase/.temp/
supabase/.branches/
.firebase/
.runtimeconfig.json
.sentryclirc
.vercel/
.netlify/
.wrangler/
.dev.vars
.prisma/               # generated client only; commit prisma/schema.prisma and migrations
```

## Must NOT be ignored (common mistakes)

Always confirm these are tracked, since an over-eager ignore rule silently drops them:

- Source code, tests, assets the app needs at runtime
- Lockfiles for applications
- Database migrations and schema files
- `gradle/wrapper/gradle-wrapper.jar` and `gradlew`, `.mvn/wrapper/maven-wrapper.jar`, `mvnw`
- `.env.sample` / `.env.example`, `docker-compose.yml`, `Dockerfile`
- CI configuration (`.github/workflows/`)
- Shared editor settings the team agreed on (`.vscode/settings.json`, `.editorconfig`)
- `LICENSE`, `README.md`, `CHANGELOG.md`, docs

## Judgment calls (decide, then tell the user)

- **Generated code** (`*.g.dart`, protobuf output, OpenAPI clients): commit if consumers do not run the generator, ignore if CI regenerates it.
- **Public client config** (`google-services.json`, `GoogleService-Info.plist`, Firebase web config): these identify a project and are usually not secret, but some teams keep them private. Check for private keys inside, then follow the owner's convention, and mention it.
- **Vendored dependencies** (`vendor/`, `Pods/`): commit only if the project deliberately vendors.
- **Large binaries**: anything over a few MB that cannot be rebuilt should use Git LFS, or live in Releases or object storage, not in git history.
- **Environment-specific config files** (`appsettings.Development.json`, `application-local.properties`): commit if free of secrets, ignore if they hold local credentials.

## Verification commands

```bash
# Tracked files that now match an ignore rule (remove with: git rm --cached <path>)
git ls-files -ci --exclude-standard

# Why is this path ignored (or not)?
git check-ignore -v path/to/file

# Everything currently ignored and everything untracked, to spot junk and mistakes
git status --short --ignored

# Largest tracked files
git ls-files -z | xargs -0 du -k 2>/dev/null | sort -rn | head -20

# Dry run of what an add would stage
git add -n .
```

If `.gitignore` rules were added after files were already committed, the files stay tracked until removed from the index. Use `git rm -r --cached <path>` (this keeps files on disk), commit, and note it in the message. If the files were already pushed and contain secrets, follow the leak procedure in `secrets-and-env.md`; ignoring them does not remove them from history.
