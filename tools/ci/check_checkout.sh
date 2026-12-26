#!/bin/sh
# A pull request from a fork has its branch in the fork, so a checkout by branch name reads the wrong
# code, or nothing. Workflows check out the commit of the event, $GITHUB_SHA.
# docs-preview.yml is let through: it only builds branches of this repository.
if grep -nE 'GITHUB_HEAD_REF|github\.head_ref|pull_request\.head\.ref' .github/workflows/*.yml |
  grep -v '^\.github/workflows/docs-preview\.yml:'; then
  echo "Check out \$GITHUB_SHA, not the pull request's branch name (see tools/ci/check_checkout.sh)." >&2
  exit 1
fi
