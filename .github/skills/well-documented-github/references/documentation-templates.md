# Documentation templates and quality bars

Use these in SKILL.md Phases 4 to 6. They are structures to fill with facts derived from the project, never text to paste with the brackets still in. If a section does not apply to the project, leave it out entirely rather than writing "N/A".

## Contents

- README
- User guide
- CHANGELOG
- GitHub Release notes
- Pull request body
- Issues
- Commit messages
- Repo metadata
- Accuracy checklist

## README

Fit the length to the project: a small CLI needs a short README, a platform needs more plus links into `docs/`.

```markdown
# Project Name

One-sentence description of what it is and who it is for.

[badges that are real and working: CI, version, license]

![screenshot or demo, only if one exists](docs/images/demo.png)

## Why

The problem it solves, in two to four sentences.

## Features

- Concrete feature (only things the code actually does)

## Tech stack

Languages, frameworks, databases, services, with versions where they matter.

## Getting started

### Prerequisites
Exact tool versions (Node 20+, Python 3.11+, JDK 17, Docker, ...).

### Installation
```bash
git clone https://github.com/<owner>/<repo>.git
cd <repo>
<install command verified against the manifest>
```

### Configuration
```bash
cp .env.sample .env
```
Table of variables: name, required or optional, meaning, where to get it.

### Run
Dev, build and production commands, copied from real scripts.

## Usage
Real examples: commands, API calls, screenshots, expected output.

## Project structure
```text
src/        application code
tests/      test suite
docs/       user guide and extra docs
```
Only the directories that matter, each with a one-line purpose.

## Testing
How to run tests, lint and type checks.

## Deployment
Only if the project is deployable; the real steps or a link to them.

## Roadmap / Known issues
Link to GitHub issues or milestones instead of listing speculative items.

## Contributing
Link to CONTRIBUTING.md, or a short how-to.

## License
Name of the license and link to LICENSE.

## Acknowledgements / Contact
Optional, real people and links only.
```

## User guide (`docs/user-guide.md`, or a README section for small projects)

A user guide is task-oriented and written for someone who has not seen the code. Suggested structure:

1. **Overview**: what you can do with it and what you need first
2. **Installation and setup**: step by step, per operating system when it differs, ending with a check that proves it works ("you should see ...")
3. **First run / quick start**: the shortest path to a useful result
4. **Core tasks**: one section per task, each with steps, an example, and the expected result
5. **Configuration reference**: every option and environment variable, default, and effect
6. **Troubleshooting**: symptoms and fixes for problems you can actually find (from issues, CI failures, setup pitfalls)
7. **FAQ and limitations**: honest about what it does not do
8. **Getting help**: issues link, discussions, contact

For libraries and APIs, add an API/reference section generated from or checked against the code. For apps with UI, include screenshots that exist in the repo; if none exist and they would clearly help, say so in the report rather than inserting broken image links.

## CHANGELOG (`CHANGELOG.md`, Keep a Changelog format)

```markdown
# Changelog

All notable changes to this project are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.2.0] - 2026-12-06

### Added
- New thing, with PR or issue reference (#123)

### Changed
- Behavior that changed

### Deprecated
### Removed
### Fixed
- Bug that was fixed (#120)

### Security
- Vulnerability addressed

[Unreleased]: https://github.com/<owner>/<repo>/compare/v1.2.0...HEAD
[1.2.0]: https://github.com/<owner>/<repo>/compare/v1.1.0...v1.2.0
```

Build entries from `git log <last-tag>..HEAD`, merged PRs and closed issues. Write for users ("Added CSV export"), not as commit-message dumps ("fix stuff"). Use the date of the release, not a guess. Omit empty subsections. If no changelog exists, create one starting from the first meaningful version rather than inventing history.

## GitHub Release notes

Title: `v1.2.0` or `v1.2.0: Short theme` when there is a clear headline.

```markdown
## Highlights
Two or three sentences on what matters most in this release.

## What's changed
### Added / Changed / Fixed
- Item (#PR) by @author

## Breaking changes
What breaks, who is affected, and how to migrate. Omit the section if none.

## Upgrade notes
Commands, config changes, new environment variables (point to `.env.sample`), migrations.

## Contributors
@name, @name

**Full changelog**: https://github.com/<owner>/<repo>/compare/v1.1.0...v1.2.0
```

`gh release create --generate-notes` gives a draft from merged PRs; use it as raw material, then add Highlights, Breaking changes and Upgrade notes by hand. Mark pre-releases with `--prerelease`.

## Pull request body

If `.github/PULL_REQUEST_TEMPLATE.md` (or a template folder) exists, use it and fill every section. Otherwise:

```markdown
## Summary
What this PR does, in one to three sentences.

## Motivation
Why: the problem, the issue, the user need. Closes #123

## Changes
- Grouped, specific list of what changed and where

## How it was tested
Commands run and results; manual steps; new tests added.

## Screenshots / output
Before and after for UI or CLI changes. Omit if not applicable.

## Breaking changes and migration
Omit if none.

## Checklist
- [ ] Tests pass locally
- [ ] Docs, README and CHANGELOG updated
- [ ] `.env.sample` updated for any new variables
- [ ] No secrets, build output or generated files committed
```

Title: imperative, specific, in the project's convention (`feat(auth): add Google sign-in`). Link issues with `Closes #n` / `Fixes #n` for what it resolves and plain `Refs #n` for related ones. Set labels, reviewers or assignees and milestone when the repo uses them, and open as a draft if work is incomplete.

## Issues

Search before creating (`gh issue list --search "..." --state all`). When creating follow-up issues for real gaps found during the work (a known bug, a missing feature the docs now mention as a limitation), give each one a specific title, a description with context and reproduction or acceptance criteria, and labels. Do not create issues just to look busy, and do not file more than a handful without asking.

## Commit messages

Follow the project's existing style from `git log`. If none, use Conventional Commits:

```text
type(scope): short imperative summary under ~72 chars

Why the change was made and what it affects, wrapped at ~72 chars.

Closes #123
```

Types: `feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `build`, `ci`, `perf`. Keep hygiene commits separate when practical (`chore: update .gitignore and untrack build output`, `docs: add .env.sample`).

## Repo metadata

- **Description**: one sentence, under about 350 characters, plain language, no trailing hype
- **Homepage**: the live site or docs URL if one exists
- **Topics**: 5 to 10 lowercase, hyphenated, relevant (language, framework, domain)
- **Visibility, default branch, features** (Issues, Discussions, Wiki) matching how the project is actually run
- **License** detected by GitHub (check the repo page)

## Accuracy checklist (before you finish any doc)

- Every command was run or checked against the manifest, Makefile or CI workflow
- Every path, port, file name, env var and version mentioned exists in the repo
- Links resolve (relative links point to real files; URLs are the repo's actual owner/name)
- No placeholder text, empty headings, or stale references to old names
- Version, changelog and README agree with each other and with the tag that will be created
- The README matches the real project structure as of this commit
