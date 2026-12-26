# Contributing to Rowbit

Rowbit is developed issue-by-issue: **one GitHub issue → one branch → atomic commits → one pull request**, reviewed and merged by the maintainer. AI agents must also follow [`AGENTS.md`](AGENTS.md), which encodes the same rules in more detail.

The product scope and release train live in [`rowbit-v0-spec-and-roadmap.md`](rowbit-v0-spec-and-roadmap.md); work is tracked in [GitHub issues](https://github.com/miateixeira/rowbit/issues) and version [milestones](https://github.com/miateixeira/rowbit/milestones).

## 1. Set up your clone

```sh
git clone https://github.com/miateixeira/rowbit.git
cd rowbit
./scripts/setup-dev.sh
```

`setup-dev.sh` points Git at the repository hooks in `.githooks/`:

- `pre-commit` refuses direct commits on `main`.
- `commit-msg` enforces Conventional Commit headers.
- `pre-push` refuses pushes to `main`.

The repository ruleset and GitHub merge settings enforce the same rules remotely once configured; local hooks are a safety net.

## 2. Start an issue branch

Pick an open, unblocked issue from a milestone. Then run:

```sh
./scripts/start-issue.sh <issue-number> <short-slug>
```

For example: `./scripts/start-issue.sh 12 order-list-ui` creates `issue/12-order-list-ui` from updated `origin/main` and links it to issue #12 with `gh issue develop`.

Rules:

- Branch pattern: `issue/<issue-number>-<lowercase-kebab-slug>`.
- One issue per branch and PR. Split oversized work into new issues instead of growing the branch.
- Do not start an issue while its dependencies are open.
- **Design gate:** when the Figma/design workflow is active, UI issues stay blocked until their design-handoff issue is accepted. Figma integration is currently paused by the maintainer.

## 3. Commit atomically

Use Conventional Commits:

```text
<type>(<scope>): <imperative summary>
```

Allowed types: `feat`, `fix`, `docs`, `test`, `refactor`, `chore`, `ci`, `build`, `release`.

Keep each commit to one logical change that leaves the repository consistent. Run the relevant checks before committing. Do not leave WIP/fixup commits in a PR that is ready for review — clean them up with an interactive rebase before requesting review. After review starts, prefer review-fix commits unless the maintainer asks for a rebase.

Never merge `main` into your issue branch; rebase on `origin/main` instead.

## 4. Open and prepare the pull request

Push your branch and open a draft PR early:

```sh
git push -u origin HEAD
gh pr create --draft --base main --fill
```

Complete `.github/pull_request_template.md`:

- Put `Closes #<issue-number>` in the PR body. `pr-policy` CI checks that this matches the branch.
- Summarize what changed and why.
- List verification commands/results.
- For UI changes, link the accepted Figma frame(s) and include screenshots or golden-test evidence.
- Call out risks and follow-ups.

Mark the PR **ready for review** only when the acceptance criteria are met, commits are clean, and relevant checks pass. If you are blocked, keep it as a draft and explain the blocker. New scope discovered along the way goes into a new issue, not this PR.

## 5. Review, merge, and clean up

- The maintainer reviews every PR. Agents and contributors **never self-merge or approve their own PR**.
- Review feedback is addressed with additional commits (or a rebase when the maintainer asks).
- Merge method: **Rebase and merge only**. Merge commits and squash merging are disabled so each atomic commit lands on `main`.
- GitHub auto-deletes the remote head branch after merge.
- After merge, clean up locally:

```sh
git switch main
git pull --prune --ff-only
git branch -d issue/<number>-<slug>
```

Never delete the remote branch before merge. Do not bypass hooks with `--no-verify` unless the maintainer explicitly asks.

## 6. Checks and tooling

- `pr-policy` runs on pull requests and checks the branch name and closing issue link.
- Rust and Flutter CI checks will be added in issue #6 (Test baseline and CI checks). Until then, run the relevant local tests for your change and report what you ran.
- The detailed contribution workflow was bootstrapped in issue #152.
