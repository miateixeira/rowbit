#!/usr/bin/env bash
set -euo pipefail

repo_root="$(git rev-parse --show-toplevel)"
cd "$repo_root"

chmod +x .githooks/pre-commit .githooks/commit-msg .githooks/pre-push
git config core.hooksPath .githooks

echo "Installed Rowbit git hooks from .githooks/ (core.hooksPath=.githooks)."
echo "Commits on main, non-Conventional commit subjects, and pushes to main will be blocked locally."
