#!/bin/sh
# Every crate in the workspace must opt in to the shared lints (unsafe code is forbidden there).
# Without `[lints] workspace = true` a new crate would silently skip them.
set -eu
status=0
for manifest in crates/*/Cargo.toml src-tauri/Cargo.toml; do
  if ! awk '/^\[lints\]/ {f=1; next} /^\[/ {f=0} f && /^workspace *= *true/ {ok=1} END {exit !ok}' "$manifest"; then
    echo "$manifest: missing [lints] workspace = true" >&2
    status=1
  fi
done
# And no unsafe code or lint override slipped in past the compiler's own check.
if grep -rnE '\bunsafe\b|allow\(unsafe_code' --include='*.rs' crates src-tauri/src | grep -v '^\S*:[0-9]*:\s*//'; then
  echo "unsafe code is not allowed (see [workspace.lints.rust] in Cargo.toml)" >&2
  status=1
fi
exit $status
