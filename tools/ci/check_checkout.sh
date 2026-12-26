#!/bin/sh
# A pull request from a fork has its branch in the fork, so a checkout by branch name reads the wrong
# code, or nothing. Workflows check out the commit of the event, $GITHUB_SHA.
#
# docs-preview.yml is let through while it says it only builds branches of this repository.
dir=.github/workflows
preview="$dir/docs-preview.yml"
exempt="^$preview:"
if ! grep -qF 'if: github.event.pull_request.head.repo.full_name == github.repository' "$preview"; then
  exempt='^$'
fi
if grep -rnE 'GITHUB_HEAD_REF|github\.head_ref|pull_request\.head\.ref' "$dir" | grep -v "$exempt"; then
  echo "Check out \$GITHUB_SHA, not the pull request's branch name (see tools/ci/check_checkout.sh)." >&2
  exit 1
fi
