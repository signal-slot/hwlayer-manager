#!/bin/sh
# Host test for build.sh and the Dockerfile. Needs no docker.
set -u
here=$(cd "$(dirname "$0")" && pwd)
b=$here/build.sh
d=$here/Dockerfile
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }

sh -n "$b" && ok "sh -n build.sh" || bad "sh -n build.sh"
sh -n "$here/build.test.sh" && ok "sh -n build.test.sh" || bad "sh -n build.test.sh"
if command -v shellcheck >/dev/null 2>&1; then
    shellcheck -s sh "$b" "$here/build.test.sh" && ok shellcheck || bad shellcheck
else
    echo "skip shellcheck (not installed)"
fi

sh "$b" --help 2>&1 | grep -q '^usage:' && ok "--help prints usage" || bad "--help"
sh "$b" --help >/dev/null 2>&1 && ok "--help exits 0" || bad "--help exit"

for args in "" "--bogus" "-o" "-c abc" "-o /tmp/x" "-o /var/tmp/x" "-o out -c -x"; do
    # shellcheck disable=SC2086
    sh "$b" $args >/dev/null 2>&1
    [ $? -eq 2 ] && ok "rejects '$args'" || bad "rejects '$args'"
done
out=$(sh "$b" -o "${TMPDIR:-.}/wp5c-test-out" -c no-such-commit-xyz 2>&1)
case "$out" in *"not a commit"*) ok "rejects unknown commit" ;; *) bad "unknown commit: $out" ;; esac
rmdir "${TMPDIR:-.}/wp5c-test-out" 2>/dev/null

grep -q '^FROM ' "$d" && ok "Dockerfile has FROM" || bad "no FROM"
if grep -v '^#' "$d" | grep -iEq '(^|[^a-z])latest([^a-z]|$)'; then bad "Dockerfile uses latest"; else ok "no 'latest' in Dockerfile"; fi
grep -qE '^ARG BASE_IMAGE=[a-z]+:[A-Za-z0-9._-]+' "$d" && ok "base image pinned by tag" || bad "base image tag"
grep -qE '^ARG RUST_VERSION=[0-9]+\.[0-9]+\.[0-9]+$' "$d" && ok "Rust version pinned" || bad "Rust version"
grep -q 'gcc-aarch64-linux-gnu' "$d" && ok "aarch64 cross tools listed" || bad "cross tools"

[ "$fail" -eq 0 ] && echo "all passed" || { echo "FAILED"; exit 1; }
