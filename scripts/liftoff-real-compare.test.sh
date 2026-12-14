#!/usr/bin/env bash
# Self-test for liftoff-real-compare.py. All inputs are synthetic, not board data.
set -u
cd "$(dirname "$0")"
D=testdata/liftoff-real-compare
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
run() { python3 -I liftoff-real-compare.py "$@"; }
has() { grep -qF -- "$1" <<<"$out" && ok "$2" || bad "$2"; }

out=$(run $D/old.result $D/new-identical.result) || bad "identical exit"
has "| same | 3 |" "identical: 3 same"
has "| changed | 0 |" "identical: 0 changed"
grep -qE '[0-9] ?(ns|us|ms)\b' <<<"$out" && bad "no timings printed" || ok "no timings printed"

out=$(run --old-label A --new-label B $D/old.result $D/new-changed.result) || bad "changed exit"
has "| 1 | rotate | accept | 2/2 | - | reject:EINVAL | - | - | same-split | both-reject | changed |" "changed verdict row"
has "| 0 | two-layer | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |" "same row"
has "| 2 | old-only |" "old-only frame listed"
has "| 3 | new-only |" "new-only frame listed"
has "| changed | 1 |" "count changed"
has "| only-old | 1 |" "count only-old"
has "| only-new | 1 |" "count only-new"
has "| libliftoff | synthetic | synthetic-2 |" "header versions"
has "| key | A | B |" "labels"

out=$(run $D/old.result $D/new-unknown-key.result) || bad "unknown key exit"
has "| same | 3 |" "unknown keys ignored"

for f in $D/malformed.result /nonexistent; do
  run $D/old.result "$f" >/dev/null 2>&1
  [ $? -eq 2 ] && ok "exit 2: $f" || bad "exit 2: $f"
done
exit $fail
