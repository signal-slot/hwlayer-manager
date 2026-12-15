#!/usr/bin/env bash
# Self-test for liftoff-real-table.py. The input file is synthetic.
set -u
cd "$(dirname "$0")"
D=testdata/liftoff-real-table
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
out=$(python3 -I liftoff-real-table.py $D/synthetic.result) || bad "exit code"
has() { grep -qF -- "$1" <<<"$out" && ok "$2" || bad "$2"; }
has "| date | 2000-01-02 |" "header date"
has "### Frame 0 \`two-layer\`" "frame heading"
has "1.5 us observed (synthetic-board, 2000-01-02)" "dated median"
has "2.500 ms observed (synthetic-board, 2000-01-02)" "dated p99"
has "| advise | reject:EINVAL |" "reject verdict"
has "| libliftoff | accept | 2/2 | 0:1 1:3 |" "liftoff assignment"
has "not measured" "not measured"
f2=$(sed -n '/### Frame 2/,/### Summary/p' <<<"$out")
grep -q "observed" <<<"$f2" && bad "no tag on untimed frame" || ok "no tag on untimed frame"
grep -q "not measured" <<<"$f2" && ok "untimed frame says not measured" || bad "untimed frame says not measured"
if grep -qF "| both-reject | 1 |" <<<"$out" && grep -qF "| total | 3 |" <<<"$out"; then ok summary; else bad summary; fi
python3 -I liftoff-real-table.py --board X $D/synthetic.result | grep -qF "(X, 2000-01-02)" && ok board || bad board
head -n -1 $D/synthetic.result > "$T/trunc"
python3 -I liftoff-real-table.py "$T/trunc" >/dev/null 2>&1
[ $? -eq 2 ] && ok "truncated exit 2" || bad "truncated exit 2"
python3 -I liftoff-real-table.py /nonexistent >/dev/null 2>&1
[ $? -eq 2 ] && ok "exit 2" || bad "exit 2"
# modeset-run output (liftoff-modeset on): accept, reject and the new skip reasons
out=$(python3 -I liftoff-real-table.py $D/modeset.result) || bad "modeset exit"
has "| libliftoff | accept | 2/2 | 0:1 1:3 |" "modeset accept row"
has "| libliftoff | reject:EINVAL | 0/2 |" "modeset reject row"
has "| libliftoff | skipped:no-mode |" "skipped:no-mode row"
has "| libliftoff | skipped:modeset-property |" "skipped:modeset-property row"
has "| libliftoff | skipped:modeset-blob-ENOMEM |" "skipped:modeset-blob row"
has "| not-compared(liftoff-skipped) | 3 |" "modeset summary skipped"
has "| total | 5 |" "modeset total"
exit $fail
