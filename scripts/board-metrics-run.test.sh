#!/bin/sh
# Stub-only test of board-metrics-run.sh. Runs no real m2scene, no cargo.
here=$(cd "$(dirname "$0")" && pwd)
run=$here/board-metrics-run.sh
t=$(mktemp -d) || exit 1
trap 'rm -rf "$t"' EXIT
fail=0
ck() { if eval "$1"; then :; else echo "FAIL: $2"; fail=1; fi; }

cat > "$t/stub" <<'S'
#!/bin/sh
echo "CETRACE v=1 ev=validate t=1 at=1"
echo "CETRACE v=1 ev=commit t=2 at=2"
echo "CETRACE v=1 ev=latched t=3 at=3"
echo "RESULT committed=1 latched=1 dropped=0 timeouts=0"
[ -n "$STUB_SLEEP" ] && exec sleep "$STUB_SLEEP"
exit "${STUB_EXIT:-0}"
S
cat > "$t/sampler" <<'S'
#!/bin/sh
echo "METRIC stub pid=$2" > "$4"
S
chmod +x "$t/stub" "$t/sampler"

# 1: three successes
STUB_EXIT=0 timeout 30 sh "$run" -b "$t/stub" -o "$t/o1" -s "$t/sampler" -t 5; rc=$?
ck "[ $rc -eq 0 ]" "success rc=$rc"
for k in 1 2 3; do
    ck "grep -q '^# date: ' $t/o1/run-$k.log" "date in run-$k"
    ck "grep -q '^# cmd: ' $t/o1/run-$k.log" "cmd in run-$k"
    ck "grep -q '^RESULT' $t/o1/run-$k.log" "RESULT in run-$k"
    ck "[ -s $t/o1/run-$k.proc ]" "proc file $k"
done
ck "[ \$(wc -l < $t/o1/summary.txt) -eq 3 ]" "summary has 3 entries"

# 2: exit 2 stops after first run
STUB_EXIT=2 timeout 30 sh "$run" -b "$t/stub" -o "$t/o2" -s "$t/sampler" -t 5; rc=$?
ck "[ $rc -eq 2 ]" "exit2 rc=$rc"
ck "[ ! -e $t/o2/run-2.log ]" "no run 2"
ck "grep -q 'run 1: exit 2 (not DRM master; nothing stopped)' $t/o2/summary.txt" "exit2 summary"

# 3: timeout
STUB_SLEEP=20 timeout 30 sh "$run" -b "$t/stub" -o "$t/o3" -s "$t/sampler" -r 1 -t 1; rc=$?
ck "[ $rc -eq 124 ]" "timeout rc=$rc"
ck "grep -q 'run 1: exit 124' $t/o3/summary.txt" "timeout summary"

[ $fail -eq 0 ] && echo "board-metrics-run.test.sh: ok"
exit $fail
