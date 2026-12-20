#!/usr/bin/env bash
# CI guard: a pull request can change what CI checks, or how strict it is, and a quick review may
# not notice. When a PR touches such a file this labels it `touches-ci` and comments with the list;
# when it no longer does, the label and comment are removed.
#
# Usage: tools/ci/ci_guard.sh <pull request number>
# Needs GH_TOKEN and GITHUB_REPOSITORY. Reads file names only: it never runs or reads PR code.
set -euo pipefail

pr="${1:?usage: ci_guard.sh <pull request number>}"
repo="${GITHUB_REPOSITORY:?GITHUB_REPOSITORY is not set}"
label="touches-ci"
marker="<!-- ci-guard -->"
max_listed=40

# Files that decide what CI checks or how strict it is. Keep CODEOWNERS in step with this list.
protected='^(\.github/|\.opengrep/|tools/ci/|deny\.toml$|clippy\.toml$|Cargo\.toml$|app/vite\.config\.ts$|app/biome\.json$|app/tsconfig[^/]*\.json$|src-tauri/capabilities/|src-tauri/tauri\.conf\.json$)'

# A rename counts for both names: moving a protected file away is a change to it.
files=$(gh api --paginate "repos/$repo/pulls/$pr/files?per_page=100" \
  --jq '.[] | .filename, (.previous_filename // empty)' | tr -d '\r' | sort -u)
hits=$(printf '%s\n' "$files" | grep -E "$protected" || true)

# Only the comment this workflow wrote itself, never one a person wrote with the same first line.
comment_id=$(gh api --paginate "repos/$repo/issues/$pr/comments?per_page=100" \
  --jq ".[] | select(.user.login == \"github-actions[bot]\" and (.body | startswith(\"$marker\"))) | .id" |
  head -n 1 || true)

if [ -z "$hits" ]; then
  gh api -X DELETE "repos/$repo/issues/$pr/labels/$label" >/dev/null 2>&1 || true
  if [ -n "$comment_id" ]; then
    gh api -X DELETE "repos/$repo/issues/comments/$comment_id" >/dev/null
  fi
  echo "No protected files changed."
  exit 0
fi

count=$(printf '%s\n' "$hits" | wc -l | tr -d ' ')
# File names are shown in code spans: take out anything that could end the span or the line.
listed=$(printf '%s\n' "$hits" | head -n "$max_listed" | tr -d '`\r' | sed 's/^/- `/; s/$/`/')
more=""
if [ "$count" -gt "$max_listed" ]; then
  more=$'\n'"- and $((count - max_listed)) more"
fi

body="$marker"$'\n'"**This pull request changes files that decide what CI checks, or how strict it is.**"$'\n\n'"$listed$more"$'\n\n'"A pull request can edit its own checks, so a green CI does not cover these changes. Please read them in the diff: a removed step, a lowered coverage floor, a loosened lint, a new permission."

gh api -X POST "repos/$repo/labels" -f name="$label" -f color="d93f0b" \
  -f description="Changes files that decide what CI checks" >/dev/null 2>&1 || true
gh api -X POST "repos/$repo/issues/$pr/labels" -f "labels[]=$label" >/dev/null

if [ -n "$comment_id" ]; then
  gh api -X PATCH "repos/$repo/issues/comments/$comment_id" -f body="$body" >/dev/null
else
  gh api -X POST "repos/$repo/issues/$pr/comments" -f body="$body" >/dev/null
fi
echo "Labelled and commented: $count protected file(s)."
