#!/usr/bin/env bash
# Self-test for liftoff-sweep-vs-fake.py. All inputs are synthetic.
set -u
cd "$(dirname "$0")"
D=testdata/liftoff-sweep-vs-fake
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
run() { python3 -I liftoff-sweep-vs-fake.py --predicted $D/predicted.txt --board $D/board.result "$@"; }
out=$(run) || bad "exit code"
has() { grep -qF -- "$1" <<<"$out" && ok "$2" || bad "$2"; }
has "## Family \`fill\`" "fill family"
has "| both-accept | 1 | 1 | 2 |" "fill matrix row"
has "| both-reject | 1 | 0 | 0 | 1 |" "zperm both-reject row"
has "| core-only | 0 | 0 | 1 | 1 |" "zperm core-only row"
has "| no-prediction | 0 | 1 | 0 | 1 |" "no-prediction row"
has "| fill.0001 | both-accept | both-reject |" "diff row"
has "2 frames differ" "diff count"
has "No hardware claim" "no hardware claim"
out=$(run --max-rows 1) || bad "exit"
has "more not listed (--max-rows 1)" "max-rows"
out=$(run --model structural) || bad "exit structural"
has "Predicted class: fake model setting \`structural\`" "structural model"
python3 -I liftoff-sweep-vs-fake.py --predicted $D/predicted.txt --board /nonexistent >/dev/null 2>&1
[ $? -eq 2 ] && ok "missing file exit 2" || bad "missing file exit 2"
head -n -1 $D/board.result > "$T/trunc"
python3 -I liftoff-sweep-vs-fake.py --predicted $D/predicted.txt --board "$T/trunc" >/dev/null 2>&1
[ $? -eq 2 ] && ok "truncated exit 2" || bad "truncated exit 2"
exit $fail
