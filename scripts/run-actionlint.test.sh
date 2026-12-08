#!/bin/sh
# Offline test for scripts/run-actionlint.sh: a fake tarball, file:// URLs.
set -u
here=$(cd "$(dirname "$0")" && pwd)
case "$(uname -s)/$(uname -m)" in
    Linux/x86_64|Linux/amd64) ;;
    *) echo "SKIP: run-actionlint supports linux amd64 only"; exit 0 ;;
esac
w=$(mktemp -d "${TMPDIR:-.}/run-actionlint-test.XXXXXX") || exit 2
trap 'rm -rf "$w"' EXIT HUP INT TERM
rc=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; rc=1; }

mkdir "$w/src"
printf '#!/bin/sh\necho "fake actionlint $*"\nexit 3\n' > "$w/src/actionlint"
chmod +x "$w/src/actionlint"
tar -czf "$w/fake.tgz" -C "$w/src" actionlint
good=$(sha256sum "$w/fake.tgz" | cut -d' ' -f1)
url=file://$w/fake.tgz

# 1. mismatch is refused, nothing is run or kept.
out=$(ACTIONLINT_URL=$url ACTIONLINT_SHA256=0000000000000000000000000000000000000000000000000000000000000000 \
    sh "$here/run-actionlint.sh" "$w/c1" x.yml 2>&1); st=$?
echo "$out"
[ "$st" = 2 ] && ok "mismatch exits 2" || bad "mismatch exit status $st"
case "$out" in *"sha256 mismatch"*) ok "mismatch message" ;; *) bad "no mismatch message" ;; esac
[ ! -e "$w/c1/actionlint" ] && ok "no binary after mismatch" || bad "binary present after mismatch"

# 2. matching sha runs the binary and passes its status through.
out=$(ACTIONLINT_URL=$url ACTIONLINT_SHA256=$good sh "$here/run-actionlint.sh" "$w/c2" a.yml b.yml 2>&1); st=$?
[ "$st" = 3 ] && ok "actionlint status passed through" || bad "status $st, want 3"
[ "$out" = "fake actionlint a.yml b.yml" ] && ok "files passed" || bad "output: $out"

# 3. verified binary is reused without the URL; a different pin is not.
out=$(ACTIONLINT_URL=file://$w/missing ACTIONLINT_SHA256=$good sh "$here/run-actionlint.sh" "$w/c2" a.yml 2>&1); st=$?
[ "$st" = 3 ] && ok "cached binary reused" || bad "reuse failed: $out"
out=$(ACTIONLINT_URL=$url ACTIONLINT_SHA256=1111111111111111111111111111111111111111111111111111111111111111 \
    sh "$here/run-actionlint.sh" "$w/c2" a.yml 2>&1); st=$?
[ "$st" = 2 ] && ok "cached binary not reused for another pin" || bad "stale reuse: $out"

# 4. /tmp cache refused.
out=$(sh "$here/run-actionlint.sh" /tmp/al x.yml 2>&1); st=$?
[ "$st" = 2 ] && ok "/tmp cache refused" || bad "/tmp cache accepted"

[ "$rc" = 0 ] && echo "PASS" || echo "FAILED"
exit $rc
