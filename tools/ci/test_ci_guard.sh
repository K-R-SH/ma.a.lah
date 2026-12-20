#!/usr/bin/env bash
# Tests for ci_guard.sh with a stand-in `gh` that serves canned data and records what is sent.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin"

cat > "$tmp/bin/gh" <<'STUB'
#!/usr/bin/env bash
# Answers the three reads of ci_guard.sh and logs every write.
args="$*"
case "$args" in
  *"/pulls/"*"/files"*) cat "$FAKE_FILES"; exit 0 ;;
  *"/issues/"*"/comments?"*) [ -n "${FAKE_COMMENT_ID:-}" ] && echo "$FAKE_COMMENT_ID"; exit 0 ;;
esac
echo "$args" >> "$LOG"
case "$args" in
  *"/labels/touches-ci"*) [ "${FAKE_NO_LABEL:-}" = 1 ] && exit 1 ;;
esac
exit 0
STUB
chmod +x "$tmp/bin/gh"

export PATH="$tmp/bin:$PATH" GITHUB_REPOSITORY=owner/repo GH_TOKEN=x
export FAKE_FILES="$tmp/files" LOG="$tmp/log"
fail=0
check() { # name, condition result
  if [ "$2" = 0 ]; then echo "ok   $1"; else echo "FAIL $1"; fail=1; fi
}
run() { : > "$LOG"; bash "$here/ci_guard.sh" 7 > "$tmp/out" 2>&1; }
logged() { grep -q -- "$1" "$LOG"; }

# 1. Ordinary files: nothing is written.
printf '%s\n' app/src/screens/Library.tsx crates/step-core/src/import.rs docs/content/docs/index.mdx app/package.json > "$tmp/files"
unset FAKE_COMMENT_ID
run
check "ordinary files: no label, no comment" "$([ -z "$(grep -E 'POST|PATCH' "$LOG" || true)" ] && echo 0 || echo 1)"

# 2. Each protected path is caught.
for f in .github/workflows/app.yml .github/CODEOWNERS .opengrep/rules/x.yaml tools/ci/ci_guard.sh \
         deny.toml clippy.toml Cargo.toml app/vite.config.ts app/biome.json app/tsconfig.app.json \
         src-tauri/capabilities/default.json src-tauri/tauri.conf.json; do
  printf '%s\n' app/src/a.ts "$f" > "$tmp/files"
  run
  check "caught: $f" "$(logged 'labels\[\]=touches-ci' && logged "$f" && echo 0 || echo 1)"
done

# 3. Near misses are not caught.
for f in crates/step-core/Cargo.toml app/package.json docs/deny.toml src-tauri/Cargo.toml tools/golden/x.sh app/src/vite.config.ts; do
  printf '%s\n' "$f" > "$tmp/files"
  run
  check "not caught: $f" "$([ -z "$(grep -E 'POST|PATCH' "$LOG" || true)" ] && echo 0 || echo 1)"
done

# 4. A rename away from a protected path is caught by its old name.
printf '%s\n' tools/ci/moved.sh tools/ci/ci_guard.sh > "$tmp/files"
run
check "rename: both names listed" "$(logged 'tools/ci/moved.sh' && logged 'tools/ci/ci_guard.sh' && echo 0 || echo 1)"

# 5. An existing guard comment is updated, not duplicated.
printf '%s\n' deny.toml > "$tmp/files"
FAKE_COMMENT_ID=555 run
check "existing comment is patched" "$(logged 'PATCH repos/owner/repo/issues/comments/555' && ! logged 'POST repos/owner/repo/issues/7/comments' && echo 0 || echo 1)"
unset FAKE_COMMENT_ID
run
check "first time the comment is created" "$(logged 'POST repos/owner/repo/issues/7/comments' && echo 0 || echo 1)"

# 6. When the PR stops touching protected files, label and comment go away.
printf '%s\n' app/src/a.ts > "$tmp/files"
FAKE_COMMENT_ID=555 run
check "label removed" "$(logged 'DELETE repos/owner/repo/issues/7/labels/touches-ci' && echo 0 || echo 1)"
check "comment removed" "$(logged 'DELETE repos/owner/repo/issues/comments/555' && echo 0 || echo 1)"
unset FAKE_COMMENT_ID
FAKE_NO_LABEL=1 run
check "missing label is not an error" "$([ -s "$tmp/out" ] && echo 0 || echo 1)"

# 7. File names cannot break out of the code span, and long lists are cut.
printf '%s\n' '.github/a`b.yml' > "$tmp/files"
run
check "backtick removed from names" "$(logged '`.github/ab.yml`' && echo 0 || echo 1)"
: > "$tmp/files"
for i in $(seq 1 45); do echo ".github/w$i.yml" >> "$tmp/files"; done
run
check "long list is cut with a count" "$(logged 'and 5 more' && echo 0 || echo 1)"

exit $fail
