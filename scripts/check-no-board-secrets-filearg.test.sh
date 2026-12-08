#!/bin/sh
# Self-test for the path form of check-no-board-secrets.sh.
# Run: scripts/check-no-board-secrets-filearg.test.sh
# Builds a throwaway git repository under $TMPDIR. RFC 5737 addresses are on
# the scanner's allowlist, so the hit uses a fake private address assembled
# from pieces (like check-no-board-secrets.test.sh).

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-no-board-secrets.sh
root=$(mktemp -d "${TMPDIR:-.}/nbs-fa.XXXXXX") || exit 2
case $root in /*) ;; *) root=$(cd "$root" && pwd) ;; esac
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ip="10.1.2.""3"
repo=$root/r
mkdir -p "$repo"
cd "$repo" || exit 2
git init -q -b main . &&
    git config user.email t@example.invalid && git config user.name t &&
    echo base >README && git add README && git commit -q -m base || exit 2
printf 'nothing here\nversion 1.2.3\n' >clean.txt
printf 'ok line\nboard at %s\n' "$ip" >hit.txt
printf 'board at %s secrets-ok\n' "$ip" >allow.txt
printf 'doc address 192.0.2.10 is allowlisted\n' >rfc.txt
printf 'also %s\n' "$ip" >hit2.txt

# check NAME WANT GREP_PATTERN_OR_EMPTY ARGS...
check() {
    name=$1 want=$2 pat=$3
    shift 3
    sh "$script" "$@" >"$root/out" 2>&1
    got=$?
    if [ "$got" -ne "$want" ]; then
        echo "FAIL $name: want $want got $got"; cat "$root/out"; fail=1
    elif [ -n "$pat" ] && ! grep -q -e "$pat" "$root/out"; then
        echo "FAIL $name: output lacks $pat"; cat "$root/out"; fail=1
    else
        echo "ok   $name"
    fi
}

check clean 0 "" clean.txt
check hit 1 "ipv4: hit.txt:2:" hit.txt
check hit-dashdash 1 "ipv4: hit.txt:2:" -- hit.txt
check allowlisted 0 "" allow.txt
check rfc5737 0 "" rfc.txt
check dashdash-missing 2 "" -- missing
check dashdash-none 2 ""  --
check mixed-nonfile 2 "" clean.txt missing
check two-files 1 "ipv4: hit.txt:2:" hit.txt hit2.txt
grep -q "ipv4: hit2.txt:1:" "$root/out" || { echo "FAIL two-files: hit2 missing"; fail=1; }
check dotslash 1 "ipv4: hit.txt:2:" ./hit.txt

# Directory arguments.
mkdir -p cleandir hitdir/sub/deep emptydir
printf 'fine\n' >cleandir/a.txt
printf 'ok\n' >hitdir/ok.txt
printf 'board at %s\n' "$ip" >hitdir/sub/deep/h.txt
check dir-clean 0 "" cleandir
check dir-clean-slash 0 "" cleandir/
check dir-hit 1 "ipv4: hitdir/sub/deep/h.txt:1:" hitdir
check dir-dashdash 1 "ipv4: hitdir/sub/deep/h.txt:1:" -- hitdir
check dir-mixed 1 "ipv4: hit.txt:2:" cleandir hit.txt
check dir-mixed-clean 0 "" cleandir clean.txt
check dir-two 1 "ipv4: hitdir/sub/deep/h.txt:1:" cleandir hitdir
check dir-empty 0 "" emptydir
check dir-missing-mixed 2 "" cleandir nosuchname
check single-nonexistent 2 "unknown base ref" nosuchname

# BASE_REF form unchanged: unknown ref exit 2; topic commit with hit exit 1.
check unknown-ref 2 "unknown base ref" nosuchref
git checkout -q -b topic
cp hit.txt added.txt && git add added.txt && git commit -q -m add
check ref-hit 1 "ipv4: added.txt:2:" main
check ref-clean 0 "clean" HEAD
# commit message not scanned in path form
git commit -q --allow-empty -m "board $ip"
check ref-msg 1 "commit:" main
check file-no-msg 0 "" clean.txt

[ "$fail" -eq 0 ]
