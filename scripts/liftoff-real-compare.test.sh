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
has "| 1 | rotate | accept | 2/2 | - | reject:EINVAL | - | - | same-split | both-reject | n/a/n/a | n/a/n/a | changed |" "changed verdict row"
has "| 0 | two-layer | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/n/a | n/a/n/a | same |" "same row"
has "| 2 | old-only |" "old-only frame listed"
has "| 3 | new-only |" "new-only frame listed"
has "| changed | 1 |" "count changed"
has "| only-old | 1 |" "count only-old"
has "| only-new | 1 |" "count only-new"
has "| libliftoff | synthetic | synthetic-2 |" "header versions"
has "| key | A | B |" "labels"

out=$(run $D/old.result $D/new-unknown-key.result) || bad "unknown key exit"
has "| same | 3 |" "unknown keys ignored"

# modeset run (liftoff-modeset on) against a pre-fix run with libliftoff skipped
out=$(run --old-label pre --new-label modeset $D/pre-modeset.result $D/modeset.result) || bad "modeset exit"
has "| 0 | two-layer | skipped:crtc-inactive | 0/2 | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | n/a/n/a | n/a/n/a | newly-compared |" "skipped to accept is newly-compared"
has "| 1 | rotate | skipped:crtc-inactive | 0/2 | - | reject:EINVAL | 0/2 | - | not-compared(liftoff-skipped) | both-reject | n/a/n/a | n/a/n/a | newly-compared |" "skipped to reject is newly-compared"
has "| 2 | fmt | skipped:unsupported-format | 0/1 | - | skipped:no-mode | 0/1 | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | n/a/n/a | changed |" "skip reason change is changed"
has "| 3 | same-acc | accept | 1/1 | - | skipped:modeset-blob-ENOMEM | 0/1 | - | both-accept | not-compared(liftoff-skipped) | n/a/n/a | n/a/n/a | no-longer-compared |" "accept to skipped is no-longer-compared"
has "| newly-compared | 2 |" "count newly-compared"
has "| no-longer-compared | 1 |" "count no-longer-compared"
has "| total | 4 |" "modeset total"

# composition-target plane: libliftoff comp= against advise_target
out=$(run --old-label split --new-label moved $D/comp-split.result $D/comp-moved.result) || bad "comp moved exit"
has "| 0 | comp-moved | accept | 2/3 | 0 | accept | 2/3 | 0 | same-split | same-split | 33/57 | 45/57 | changed |" "comp 33 vs 45 against 57 is changed, not same"
has "| 1 | comp-equal | accept | 2/3 | 0 | accept | 2/3 | 0 | same-split | same-split | 57/57 | 57/57 | same |" "equal comp planes are same"
has "| 2 | comp-absent | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | -/- | -/- | same |" "comp absent is same"
has "| changed | 1 |" "comp moved counted"

out=$(run $D/comp-split.result $D/comp-split.result) || bad "comp split exit"
has "| 0 | comp-moved | accept | 2/3 | 0 | accept | 2/3 | 0 | same-split | same-split | 33/57 | 33/57 | comp-split |" "33 vs 57 within a run is comp-split, not same"
has "| comp-split | 1 |" "count comp-split"
has "| same | 2 |" "other comp rows same"

out=$(run $D/comp-equal.result $D/comp-equal.result) || bad "comp equal exit"
has "| comp-split | 0 |" "no comp-split when equal"

# liftoff.out beside the result file supplies libliftoff's comp (the join drops it)
T=$(mktemp -d); mkdir $T/a $T/b
cp $D/comp-equal.result $T/a/result.txt; cp $D/comp-equal.result $T/b/result.txt
sed -i 's/ liftoff_comp=[^ ]*//' $T/a/result.txt $T/b/result.txt
printf 'frame 0 comp-moved liftoff verdict=accept comp=33\nframe 1 comp-equal liftoff verdict=accept comp=57\nframe 2 comp-absent liftoff verdict=accept comp=-\n' > $T/b/liftoff.out
out=$(run $T/a/result.txt $T/b/result.txt) || bad "liftoff.out exit"
has "| n/a/57 | 33/57 | comp-unknown |" "liftoff.out comp joined; missing side is comp-unknown, not changed"
rm -rf "$T"

# a run without comp= data on one side: comp-unknown, never changed or comp-split
out=$(run $D/comp-na.result $D/comp-split.result) || bad "comp-na exit"
has "| 0 | comp-moved | accept | 2/3 | 0 | accept | 2/3 | 0 | same-split | same-split | n/a/57 | 33/57 | comp-unknown |" "missing comp on old side is comp-unknown"
has "| comp-unknown | 1 |" "count comp-unknown"
has "| changed | 0 |" "comp-unknown is not counted as changed"
has "| comp-split | 0 |" "comp-unknown is not counted as comp-split"
# a value known in both runs that moved stays changed even when the other value is n/a
T2=$(mktemp -d)
sed 's/advise_target=57/advise_target=45/' $D/comp-na.result > $T2/na45.result
out=$(run $D/comp-na.result $T2/na45.result) || bad "na/57 vs na/45 exit"
has "| n/a/57 | n/a/45 | changed |" "n/a/57 against n/a/45 is changed"
has "| comp-unknown | 0 |" "known-moved value is not comp-unknown"
sed 's/advise_target=57 /liftoff_comp=33 /' $D/comp-na.result > $T2/a33.result
sed 's/advise_target=57 /liftoff_comp=45 /' $D/comp-na.result > $T2/a45.result
out=$(run $T2/a33.result $T2/a45.result) || bad "33/na vs 45/na exit"
has "| 33/n/a | 45/n/a | changed |" "33/n/a against 45/n/a is changed"
rm -rf "$T2"
out=$(run $D/comp-split.result $D/comp-na.result) || bad "comp-na rev exit"
has "| 33/57 | n/a/57 | comp-unknown |" "missing comp on new side is comp-unknown"
out=$(run $D/comp-na.result $D/comp-na.result) || bad "comp-na self exit"
has "| comp-unknown | 0 |" "both sides unknown and equal is not comp-unknown"

for f in $D/malformed.result /nonexistent; do
  run $D/old.result "$f" >/dev/null 2>&1
  [ $? -eq 2 ] && ok "exit 2: $f" || bad "exit 2: $f"
done
exit $fail
