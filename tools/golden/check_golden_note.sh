#!/bin/sh
# Fails when golden files or test fixtures changed and the change log was not touched.
#
# Usage: check_golden_note.sh <base-commit>
#
# The golden files record what Java JSword reads; the fixtures are the modules they were recorded
# from. Neither should change by accident, so a change to either must add a line to
# crates/jsword-rs/tests/golden/CHANGES.md that says why.
set -eu
base="$1"
dir=crates/jsword-rs/tests
changed=$(git diff --name-only "$base" HEAD)
if printf '%s\n' "$changed" | grep -Eq "^$dir/(golden|fixtures)/"; then
  if ! printf '%s\n' "$changed" | grep -Fxq "$dir/golden/CHANGES.md"; then
    echo "Golden files or fixtures changed, but $dir/golden/CHANGES.md did not." >&2
    echo "Add a line there that says what changed and why. Changed files:" >&2
    printf '%s\n' "$changed" | grep -E "^$dir/(golden|fixtures)/" | sed 's/^/  /' >&2
    exit 1
  fi
fi
