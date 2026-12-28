#!/bin/bash
# Checks that the commits since a branch, and the pull request in $PR_TITLE, are titled as CONTRIBUTING.md says.
# Usage: scripts/check-titles.sh origin/develop
set -euo pipefail

pattern='^(feat|fix|docs|refactor|perf|test|build|ci|chore)(\([a-z0-9-]+\))?!?: [^ ]'
# Merge commits keep the title git gives them.
titles=$(git log --no-merges --format=%s "$1..HEAD")
if [[ -n "${PR_TITLE:-}" ]]; then titles+=$'\n'$PR_TITLE; fi

wrong=$(grep -vE "$pattern" <<<"$titles" | grep . || true)
if [[ -n "$wrong" ]]; then
  echo "These titles need a type, such as \"fix: keep windows on their display\". See Branches in CONTRIBUTING.md."
  echo "$wrong"
  exit 1
fi
echo "Every title has a type."
