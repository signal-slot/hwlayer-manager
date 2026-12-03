#!/bin/sh
# Scanner false-positive regression: one small fixture case per script.
#
#   check-no-board-secrets.sh  a fake board address and a fake credential in
#     a fixture file are still flagged (path form); the Rust readiness
#     identifiers ReadyToken / readiness are not.
#   check-no-farm-ids.sh       same through its whole-repo scan: fake address
#     and fake credential still flagged, ReadyToken / readiness not.
#   check-doc-links.sh         a broken link inside scripts/testdata/** (the
#     fixture trees of the script tests, like the check-board-apps-index
#     fixture) is skipped; a real broken link still exits 1.
#
# Run: sh scripts/check-scanner-false-positives.test.sh
# Builds throwaway git repositories under $TMPDIR; never touches the real one.
# The fake address and credential are assembled at runtime from parts, so
# this file itself carries no scanner literal; it must pass both scanners.

here=$(cd "$(dirname "$0")" && pwd)
sec=$here/check-no-board-secrets.sh
ids=$here/check-no-farm-ids.sh
lnk=$here/check-doc-links.sh

root=$(mktemp -d "${TMPDIR:-.}/sfp-test.XXXXXX") || exit 2
case $root in /*) ;; *) root=$(cd "$root" && pwd) ;; esac
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0

# Fake values, assembled at runtime (documentation-grade placeholders).
o1=10 o2=40 o3=50 o4=60
fake_ip="$o1.$o2.$o3.$o4"
fake_cred='to'"ken: abc123"
fake_cred_eq='to'"ken=abc123def"
# Rust readiness identifiers: code, never a credential.
rt_lines='const T: ReadyToken = ReadyToken(7);
let token = ReadyToken(7);
let had_token = self.presentation.readiness(b).is_some();
fn signal(readiness: u32, token: ReadyToken) { readiness }'

# --- check-no-board-secrets.sh, path form (no repository needed) -----------
srun() { # NAME WANT PATTERN FILE_CONTENT...
    name=$1 want=$2 pat=$3
    shift 3
    f=$root/sec-$name.txt
    printf '%s\n' "$@" >"$f"
    got=$(sh "$sec" -- "$f" 2>&1)
    rc=$?
    if [ "$rc" != "$want" ]; then
        echo "FAIL $name: exit $rc, want $want"; printf '%s\n' "$got"; fail=1
    elif [ -n "$pat" ] && ! printf '%s\n' "$got" | grep -Fq -- "$pat"; then
        echo "FAIL $name: output lacks '$pat'"; printf '%s\n' "$got"; fail=1
    else
        echo "ok   $name"
    fi
}
srun readytoken-clean 0 '' "$rt_lines"
srun fake-ip-flagged 1 'ipv4:' "board at $fake_ip"
srun fake-cred-flagged 1 'secret:' "$fake_cred_eq"
# A real value next to a ReadyToken line: flagged, and only for the real line.
srun real-next-to-readytoken 1 ':5:' "$rt_lines" "board at $fake_ip"
if sh "$sec" -- "$root/sec-real-next-to-readytoken.txt" 2>&1 | grep -q ReadyToken; then
    echo "FAIL readytoken-not-reported: ReadyToken line reported"; fail=1
else
    echo "ok   readytoken-not-reported"
fi

# --- check-no-farm-ids.sh, whole-repo scan of a throwaway repository -------
irun() { # NAME WANT FILE PATTERN CONTENT...
    name=$1 want=$2 file=$3 pat=$4
    shift 4
    repo=$root/ids-$name
    mkdir -p "$repo/scripts" "$repo/$(dirname "$file")" || exit 2
    cp "$ids" "$repo/scripts/" || exit 2
    printf '%s\n' "$@" >>"$repo/$file"
    got=$(cd "$repo" && git init -q . && git add . &&
        sh scripts/check-no-farm-ids.sh 2>&1)
    rc=$?
    if [ "$rc" != "$want" ]; then
        echo "FAIL $name: exit $rc, want $want"; printf '%s\n' "$got"; fail=1
    elif [ -n "$pat" ] && ! printf '%s\n' "$got" | grep -Fq -- "$pat"; then
        echo "FAIL $name: output lacks '$pat'"; printf '%s\n' "$got"; fail=1
    else
        echo "ok   $name"
    fi
}
irun readytoken-clean 0 a.rs '' "$rt_lines"
irun fake-ip-flagged 1 a.txt '== IPv4 address ==' "board at $fake_ip"
irun fake-cred-flagged 1 a.txt '== credential ==' "$fake_cred"
irun real-next-to-readytoken 1 a.rs 'a.rs:5:' "$rt_lines" "$fake_cred"
if (cd "$root/ids-real-next-to-readytoken" && sh scripts/check-no-farm-ids.sh 2>&1) |
    grep -q ReadyToken; then
    echo "FAIL readytoken-not-reported-ids: ReadyToken line reported"; fail=1
else
    echo "ok   readytoken-not-reported-ids"
fi

# --- check-doc-links.sh: fixture trees skipped, real broken links reported -
repo=$root/dl
mkdir -p "$repo/docs" || exit 2
cd "$repo" || exit 2
git init -q . || exit 2
# The exact shape of the scripts/testdata/check-board-apps-index fixture:
# a tests/board README whose app_a/ target is missing on purpose.
mkdir -p scripts/testdata/check-board-apps-index/all/tests/board
echo '[A](app_a/README.md)' >scripts/testdata/check-board-apps-index/all/tests/board/README.md
echo '# Apps index fixture' >scripts/testdata/check-board-apps-index/README.md
git add . >/dev/null 2>&1
got=$(sh "$lnk" 2>&1)
rc=$?
if [ "$rc" != 0 ]; then
    echo "FAIL testdata-fixture-skipped: exit $rc, want 0"; printf '%s\n' "$got"; fail=1
else
    echo "ok   testdata-fixture-skipped"
fi
# A real broken link in docs/ is still reported, with the fixture unreported.
echo '[gone](missing-draft.md)' >docs/real.md
git add . >/dev/null 2>&1
got=$(sh "$lnk" 2>&1)
rc=$?
if [ "$rc" != 1 ] || ! printf '%s\n' "$got" | grep -Fq 'docs/real.md:1: missing target missing-draft.md'; then
    echo "FAIL real-broken-link-reported: exit $rc, want 1 with the docs miss"; printf '%s\n' "$got"; fail=1
elif printf '%s\n' "$got" | grep -q testdata; then
    echo "FAIL real-broken-link-reported: fixture reported too"; fail=1
else
    echo "ok   real-broken-link-reported"
fi

[ "$fail" = 0 ] && echo "all tests passed"
exit "$fail"
