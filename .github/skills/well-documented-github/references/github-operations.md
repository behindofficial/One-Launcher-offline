# GitHub operations playbook (`gh`, API, Copilot)

Command reference for SKILL.md Phases 2, 6 and 7, including how to inspect and write on GitHub when there is no local checkout. Check `gh --version` and `gh auth status` first; if `gh` is unavailable or unauthenticated, say so and fall back to plain `git` plus whatever API access exists, or ask the user to authenticate. Never print or store tokens.

## Contents

- Orient: auth and remote
- Inspect an existing repo
- Versions, tags and releases
- Issues
- Create a repo
- Edit repo metadata
- Pull requests
- Writing files directly on GitHub (no local clone)
- Verify after pushing
- Safety rules

## Orient: auth and remote

```bash
gh auth status                      # who am I, which scopes
git remote -v                       # where would a push go?
git branch --show-current
gh repo view --json nameWithOwner,defaultBranchRef,visibility,description,homepageUrl,licenseInfo,repositoryTopics,isPrivate,url
```

Confirm the owner and repo name are the intended ones before any write.

## Inspect an existing repo

```bash
gh repo view OWNER/REPO                       # README and metadata summary
gh api repos/OWNER/REPO/contents              # top-level files
gh api repos/OWNER/REPO/contents/.github      # templates, workflows, CODEOWNERS
gh api repos/OWNER/REPO/git/trees/HEAD?recursive=1 --jq '.tree[].path'   # full file list
gh api repos/OWNER/REPO/branches --jq '.[].name'
gh api repos/OWNER/REPO/branches/main/protection   # 404 means not protected
gh pr list --state all --limit 30
gh run list --limit 10                        # CI health
gh api repos/OWNER/REPO/community/profile     # which community files exist
```

Read the tree for things that should not be there (`node_modules/`, `dist/`, `.env`, `*.log`, `.DS_Store`, keystores). Report them, and fix through a PR that adds proper ignore rules and removes them from tracking.

## Versions, tags and releases

```bash
git fetch --tags
git tag --list --sort=-v:refname | head
gh release list --limit 10
gh release view v1.2.0                        # does this version exist already?
git describe --tags --abbrev=0                # last tag
git log $(git describe --tags --abbrev=0)..HEAD --oneline   # changes since last release
```

Cut a release only after the code is on the remote and checks pass:

```bash
git tag -a v1.2.0 -m "v1.2.0"
git push origin v1.2.0
gh release create v1.2.0 --title "v1.2.0: Short theme" --notes-file RELEASE_NOTES.md [--latest] [--prerelease]
# or draft notes from merged PRs, then edit them:
gh release create v1.2.0 --generate-notes --draft
gh release edit v1.2.0 --notes-file RELEASE_NOTES.md --draft=false
```

Attach build artifacts with extra file arguments only when the project intends to ship binaries. Do not retag or delete existing tags or releases without explicit approval.

## Issues

```bash
gh issue list --state all --limit 50
gh issue list --state all --search "keyword in:title,body"
gh issue view 123
gh issue create --title "..." --body-file issue.md --label bug --assignee @me
gh issue comment 123 --body "..."
gh label list                                  # reuse existing labels
```

Use issues to link work (`Closes #123`), avoid duplicates, and see what the docs should mention. Do not close issues you did not resolve.

## Create a repo

```bash
# From an existing local project (preferred: sets remote and pushes)
gh repo create OWNER/REPO --private --source=. --remote=origin \
  --description "One-sentence description" --push

# Public only when the user said so
gh repo create OWNER/REPO --public --source=. --description "..." --push
```

Then, in the same session:

```bash
gh repo edit OWNER/REPO --homepage "https://..." --add-topic topic-one --add-topic topic-two
gh repo edit OWNER/REPO --enable-issues --enable-wiki=false   # match how the project is run
```

Do the hygiene phases and the first commit before `gh repo create ... --push` so the first push is already clean. Do not add `--license` or `--gitignore` flags to the create command if you already have those files locally, because the remote would diverge.

## Edit repo metadata

```bash
gh repo edit --description "..." --homepage "https://..."
gh repo edit --add-topic python --add-topic cli
gh repo edit --default-branch main
```

## Pull requests

```bash
git push -u origin feature/short-descriptive-name

gh pr create \
  --title "feat(scope): imperative summary" \
  --body-file pr-body.md \
  --base main \
  --label enhancement \
  --reviewer user1,org/team \
  --assignee @me \
  [--draft] [--milestone "v1.2"]

gh pr view --web                               # or: gh pr view --json url,title,body,labels,reviewRequests
gh pr edit 45 --body-file pr-body.md --add-label docs
gh pr checks 45                                # CI status
gh pr ready 45                                 # leave draft
```

Check first for `.github/PULL_REQUEST_TEMPLATE.md` or `.github/PULL_REQUEST_TEMPLATE/` and follow it. Write the body to a file and pass `--body-file` so multi-line Markdown survives shell quoting. Read the PR back with `gh pr view` to confirm no field is empty.

## Writing files directly on GitHub (no local clone)

Use this for `audit` mode or when the agent only has GitHub access (Copilot, remote `gh`). Prefer a branch plus PR over writing to the default branch.

```bash
# 1. Create a branch from the default branch
BASE=$(gh api repos/OWNER/REPO --jq .default_branch)
SHA=$(gh api repos/OWNER/REPO/git/ref/heads/$BASE --jq .object.sha)
gh api repos/OWNER/REPO/git/refs -f ref="refs/heads/docs/audit-readme-env" -f sha="$SHA"

# 2. Create or update a file on that branch (content must be base64; updates need the current blob sha)
CUR=$(gh api "repos/OWNER/REPO/contents/README.md?ref=docs/audit-readme-env" --jq .sha 2>/dev/null)
gh api -X PUT repos/OWNER/REPO/contents/README.md \
  -f message="docs: rewrite README with setup and usage" \
  -f content="$(base64 -w0 README.md)" \
  -f branch="docs/audit-readme-env" \
  ${CUR:+-f sha="$CUR"}

# 3. Remove a tracked file that should not be committed
gh api -X DELETE repos/OWNER/REPO/contents/path/to/file \
  -f message="chore: remove tracked build output" \
  -f sha="$(gh api "repos/OWNER/REPO/contents/path/to/file?ref=docs/audit-readme-env" --jq .sha)" \
  -f branch="docs/audit-readme-env"

# 4. Open the PR
gh pr create --head docs/audit-readme-env --base "$BASE" --title "docs: ..." --body-file pr-body.md
```

For many files or directories, cloning is easier: `gh repo clone OWNER/REPO` to a temp directory, make changes locally, then push a branch. On macOS, `base64 -w0` is `base64 -i file`.

When Copilot's coding agent works from an issue or task, it commits to its own branch and opens a PR; follow the same rules there: fill the PR description completely, link the issue, keep the description updated as the work changes, and list every assumption under a heading the reviewer will see.

## Verify after pushing

```bash
gh repo view OWNER/REPO --json url,description,repositoryTopics,defaultBranchRef
gh api repos/OWNER/REPO/git/trees/HEAD?recursive=1 --jq '.tree[].path' | grep -E '(^|/)(node_modules|dist|build|\.env$|\.gradle|__pycache__|\.DS_Store)'   # should print nothing
gh api repos/OWNER/REPO/contents/.env.sample --jq .name     # present when the project uses env vars
gh release view vX.Y.Z                                       # when a release was cut
gh pr view --json title,body,url,statusCheckRollup
gh run list --limit 5
```

Confirm the README rendered (headings, images, links), the right license is detected, the latest commit is the one you pushed, and checks are passing or the failures are reported.

## Safety rules

- No force pushes, no history rewrites, no deleting branches, tags or releases, and no changing repo visibility, unless the user explicitly asked and you restated the consequence.
- No writing to a protected or default branch when a PR was requested or the repo is reviewed through PRs.
- Never paste secret values into commits, issues, PRs, comments or the report.
- Do not enable or disable repo-wide settings (branch protection, Actions permissions, security features) unless asked; recommend them in the report instead.
- If a `gh` command fails on permissions, report exactly what was blocked and what the user needs to grant, instead of working around it.
