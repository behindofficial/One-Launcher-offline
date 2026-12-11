---
name: well-documented-github
description: Strict pre-push hygiene and complete GitHub documentation for pushing code, creating repos, opening pull requests, and cutting releases. Understands the whole project first, builds a stack-aware .gitignore, keeps secrets out and generates .env.sample, checks existing versions, releases, tags and issues on GitHub, then writes a complete README, user guide, changelog, release notes and PR description with no blank fields. Works locally with git and on GitHub itself via gh or Copilot. Explicit invocation only, via /well-documented-github.
disable-model-invocation: true
---

# Well Documented GitHub

AI agents tend to fail at GitHub work in the same ways: they push before understanding the project, commit build output and secrets, leave the repo description, version, release notes or PR body empty, and never look at what already exists on GitHub. This skill exists to prevent that. When it is invoked, the job is not "get the code onto GitHub". The job is to leave the repository in a state where a stranger can understand it, trust it, clone it, run it, and review it.

## Invocation guard

This skill runs only when the user, an owner, an explicit agent handoff, or an automation deliberately invokes it (for example `/well-documented-github`, or a request that names the skill). It must never start on its own because a task happens to mention git or GitHub. If you find yourself here without a deliberate invocation, stop and carry on with the original task without applying this workflow.

## Modes

Pick the mode from the request or from the argument passed with the slash command. If it is ambiguous, infer the most likely one and say which you chose.

| Mode | Trigger | Ends with |
|---|---|---|
| `push` | "push this", "commit and push", "upload to GitHub" | Clean commits on the right branch, remote verified |
| `create-repo` | "create a repo", "publish this project" | New repo with full metadata and docs, first push verified |
| `pull-request` | "open a PR", "submit this for review" | Fully filled PR, linked issues, checks reviewed |
| `release` | "cut a release", "tag v1.2.0", "publish a version" | Tag, changelog entry, GitHub Release with notes |
| `audit` | "document this repo", "fix the GitHub side", or Copilot / `gh` with no local work to push | Gaps found and fixed directly on GitHub, via PR when the default branch is protected or the user wants review |

Every mode runs the same phases in order. Skip a phase only when it genuinely does not apply, and say so in the final report.

## The one rule that matters most: no blank fields

Every field you touch is filled with real, verified content, or you tell the user exactly what you could not determine and why. That covers repo description, topics, homepage, README sections, version, changelog entry, release title and notes, PR title and body, labels, linked issues, and `.env.sample` keys.

Do not write placeholders such as "TBD", "Description here", "Lorem ipsum", "Add details later", or an empty template section. Do not invent facts either: derive features, commands, versions and requirements from the code, manifests, scripts and git history. A confident wrong README is worse than a short true one.

When there is a human, ask one concise question for anything you cannot derive. When running unattended (automation, handoff, Copilot agent), choose the conservative option, and record each assumption in the PR description or final report so a human can correct it.

## Phase 1: Understand the project from A to Z

Before touching git, build a working picture of the project. This is what makes everything later accurate rather than generic.

1. Map the structure: top-level tree, entry points, source vs generated vs vendored directories.
2. Read the manifests and configs that define the stack: `package.json`, `pyproject.toml`, `requirements*.txt`, `Cargo.toml`, `go.mod`, `build.gradle*`, `pom.xml`, `pubspec.yaml`, `*.csproj`, `composer.json`, `Gemfile`, `Package.swift`, `Dockerfile`, `docker-compose*.yml`, `Makefile`, CI workflows, and so on.
3. Read existing docs: `README*`, `docs/`, `CHANGELOG*`, `CONTRIBUTING*`, `LICENSE*`, `.github/`.
4. Find how it is installed, configured, run, tested and built (scripts, Makefile targets, CI steps).
5. Read recent history: `git log --oneline -30`, `git status`, current branch, existing tags.
6. Note what the project is, who uses it, what problem it solves, and which environment variables, external services, and secrets it needs.

Write a short internal brief (purpose, stack, structure, run/test/build commands, required config). You will reuse it for the README, repo description, PR body and release notes. If a monorepo, brief each package and treat the repo-level docs as an index.

## Phase 2: Inspect GitHub before changing anything

Find out what already exists so you extend rather than duplicate or contradict it. Use `gh` when available; see `references/github-operations.md` for exact commands and the no-local-clone fallbacks.

- Auth and target: `gh auth status`, which remote, which account/org, default branch, visibility.
- Repo state: description, homepage, topics, license, README rendering, branch protection, open and merged PRs, branches.
- Versions: tags and Releases (`gh release list`), and compare them with the version in the manifests and the top of `CHANGELOG`.
- Issues: search open and closed issues related to the work. Link the ones this change fixes or touches, avoid filing duplicates, and note issues that the docs should mention (known limitations, roadmap).
- Community files: `.github/` contents such as issue and PR templates, `CODEOWNERS`, `SECURITY.md`, workflows.

If the repo does not exist yet (`create-repo`), confirm the name is free under the intended owner, and check for an existing local `origin` so you do not push to the wrong place.

## Phase 3: Pre-push hygiene (strict, before any commit)

Run these checks every time, even if the user only asked for a quick push. The point is that nothing which should stay local ever leaves the machine, and the cost of a leaked key is far higher than the cost of ten extra seconds.

### 3a. `.gitignore` and build artifacts

Do not rely on a short list like `node_modules`, `build`, `dist`, `.gradle`. Those are examples, not the standard. Treat `.gitignore` as something you derive from the actual project:

1. Detect every stack in the repo from Phase 1 (there are often several: a web app plus Docker plus Terraform, say).
2. Build the file from `references/gitignore-by-stack.md`: universal block (OS, editors, logs, temp, secrets, local databases) plus a block for each detected stack, covering dependencies, compiled output, caches, coverage, local tool state, and IDE files.
3. Preserve and merge with any existing `.gitignore`. Never overwrite the user's rules; add what is missing, group by section with comments, remove exact duplicates.
4. Check what is already tracked that should not be: `git ls-files -ci --exclude-standard` lists tracked files that now match ignore rules. Remove them from the index with `git rm --cached` (never delete them from disk), and mention it in the commit.
5. Check for unignored junk: `git status --short --ignored` and a look at untracked files. Anything generated, cached, local-only, huge, or binary-and-rebuildable belongs in the ignore file or in Git LFS.
6. Check the other direction: make sure you did not ignore something that must ship (source, lockfiles for applications, migrations, `gradle-wrapper.jar`, `.env.sample`, shared editor settings the team wants). `git check-ignore -v <path>` explains why a path is ignored.
7. Flag large files (over about 50 MB blocks pushes; over a few MB is suspicious) and decide: ignore, LFS, or ask.

Only clean source and production-ready files get committed.

### 3b. Secrets and environment variables

Read `references/secrets-and-env.md` for the full procedure. The essentials:

- Real `.env` files, keys, tokens, certificates, service-account JSON, keystores and similar never get committed. Make sure `.gitignore` covers them, that none are tracked (`git ls-files | grep -iE '\.env|secret|credential|\.pem|\.key'`), and scan the diff and untracked files for secret-looking strings.
- If a secret is already in git history, stop. Tell the user, recommend rotating it, and do not push until they decide how to handle history. Never silently rewrite history or force push.
- If the project reads environment variables and has no `.env.sample` (or `.env.example`), generate one before pushing: every key the code, Docker, CI or config actually reads, with dummy placeholder values and a one-line comment per key. Make sure the sample is not caught by `.gitignore` (`!.env.sample`). If one exists, check that it is complete and up to date against the code, and add missing keys.
- Mention the sample and the setup step (`cp .env.sample .env`) in the README.

### 3c. Quality gate

Run the project's own checks if they exist (tests, lint, type-check, build) so you do not push something broken, and report failures instead of hiding them. Build output from this step must stay ignored.

## Phase 4: Version and release decision

Versions and release notes are the fields most often left blank, so decide them deliberately.

1. Find every place the version lives (manifest, lockfile root, `version.py`, Gradle `versionName`, `pubspec.yaml`, Docker tags, docs badges).
2. Compare with GitHub: `git tag --list`, `gh release list`, and the top entry of `CHANGELOG.md`.
3. Decide:
   - Version already tagged or released and the code has not changed since: do not create a duplicate. Report that the version exists.
   - Code changed since the last release: this is a new version. Propose the bump from the changes using Semantic Versioning (breaking = major, features = minor, fixes = patch), state your reasoning, and make all version locations agree.
   - First ever release: use `0.1.0` or `1.0.0` according to the project's maturity, and say why.
4. Update `CHANGELOG.md` (Keep a Changelog format, see `references/documentation-templates.md`) with real entries derived from commits, merged PRs and closed issues.
5. For `release` mode, or when the user wants a release as part of the push: create an annotated tag and a GitHub Release whose title and notes are complete (highlights, changes, breaking changes, upgrade steps, contributors, full-changelog link).

If the user did not ask for a release, still keep version and changelog consistent, and mention that no Release was cut.

## Phase 5: Documentation

For a new repo, a new version, or an `audit`, make sure the following are present, accurate and consistent with the project's real structure. For small incremental pushes, update only what the change affects, but still verify the README has not drifted from the code.

- `README.md`: what it is, why it exists, features, tech stack, prerequisites, installation, configuration (including `.env.sample`), usage with real commands, project structure, testing, deployment if relevant, contributing, license, links. Every command in it must be one you verified against the manifests or scripts.
- User guide: for anything with users beyond developers, a task-oriented guide in `docs/` (or a section of the README for small projects) explaining how to set up and use the project, with examples, common problems and how to fix them.
- `CHANGELOG.md`, `LICENSE` (never invent a license; if none exists and the owner has not chosen one, ask, or flag it in the report if unattended), and `CONTRIBUTING.md`, `SECURITY.md`, issue and PR templates where they fit the project's size and audience.
- Repo metadata on GitHub: one-sentence description, homepage URL if one exists, topics (5 to 10 relevant), default branch, and a social preview or screenshots when the project is visual.

Templates and quality bars are in `references/documentation-templates.md`.

## Phase 6: Commit, push, and the GitHub action

- Review exactly what will be committed (`git status`, `git diff --staged --stat`). Stage deliberately instead of `git add -A` blindly after Phase 3.
- Make small, logical commits with clear messages in the project's existing style (Conventional Commits if there is no style): hygiene and docs changes separate from feature changes where practical.
- Branching: do not push straight to a protected or default branch when the user asked for a pull request or the repo uses PRs. Use a descriptive branch name. Never force push; if a push is rejected, find out why.
- `create-repo`: create it with description, visibility and topics set in the same step. If visibility was not specified, default to private and say so. Then push, set upstream, and apply metadata.
- `pull-request`: fill every field. Title that states the change, body with summary, motivation, what changed, how it was tested, screenshots when UI changed, breaking changes, `Closes #n` links for issues this resolves, plus labels, reviewers or assignees, and draft status when work is incomplete. Respect the repo's PR template if it has one. See `references/github-operations.md`.
- `release`: tag and publish the Release after the code is pushed and checks pass.

## Phase 7: Verify and report

Do not assume the push worked. Check from GitHub's side: `gh repo view`, confirm the branch and latest commit, confirm ignored files really are absent (`gh api` or the web view of the file list), confirm README renders and the right files exist, check the PR or Release page, and look at CI status (`gh run list` / `gh pr checks`).

Finish with a short report to the user:

- What the project is (one line) and what you did (mode)
- Hygiene results: `.gitignore` changes, files untracked, secrets found or not, `.env.sample` created or updated
- Version decision and why; links to tag, release, PR, issues
- Documentation added or changed
- Assumptions you made, and anything that still needs a human (license choice, rotated keys, missing screenshots)

## Working as GitHub Copilot or with `gh` only

When the agent operates through GitHub rather than a local working tree (Copilot coding agent, Copilot CLI, `gh` against a remote repo), the same phases apply, but the work happens on GitHub:

- Inspect with `gh repo view`, `gh api`, `gh issue list`, `gh pr list`, `gh release list`, and read files through the contents API.
- Write changes on a branch and open a PR so humans can review, unless the user explicitly authorizes committing to the default branch.
- Update repo settings and metadata directly (`gh repo edit`, labels, topics, issue templates, releases).
- Keep the PR description current as the work evolves, and link every issue it affects.
- Verify everything on GitHub afterward, including that previously committed junk or secrets are found and reported (see `references/secrets-and-env.md`).

## Reference files

Read these when you reach the matching phase:

- `references/gitignore-by-stack.md`: universal and per-stack ignore blocks, "must not ignore" exceptions, verification commands
- `references/secrets-and-env.md`: secret scanning, handling leaks, discovering env keys, `.env.sample` rules
- `references/documentation-templates.md`: README, user guide, CHANGELOG, release notes, PR body, issue and commit formats
- `references/github-operations.md`: `gh` command playbook, API fallbacks for editing files on GitHub, releases, issues, PRs
