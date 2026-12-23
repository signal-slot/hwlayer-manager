#!/bin/bash
# Short fixture test: check-trace-log.sh on a log shaped like the STM32MP257
# A1-A6 --trace output (3ec4792b:docs/stm32mp257-board-scenarios-2026-11-28-trace.md).
# Run: bash scripts/check-trace-log-stm32-short.test.sh
#
# Behaviour pinned: check-trace-log.sh checks only the header shape (v=1 on
# every CETRACE line, one consistent '# date:' line, a host/dry marker needs
# 'not a hardware result'). It prints 'ok' or 'fail <file>:<line>: <reason>'
# and NO event counts; the TRACE count lines come from the harness's
# trace-check. So the per-scenario event counts below are counted from the
# fixture by this test (awk, split at the '# scenario' comments, which the
# script ignores) and compared with the expected table, next to the script's
# verdict. The fixture is synthetic: no board address or id.
set -u
here=$(cd "$(dirname "$0")" && pwd)
s=$here/check-trace-log.sh
tmp=$(mktemp -d "${TMPDIR:-/tmp}/ctl-stm32.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fail=0
bad() { echo "FAIL $*"; fail=1; }

good=$tmp/good.log
cat >"$good" <<'FIX'
# date: 2026-11-28
# board: hardware evidence, synthetic shape only
CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1000000000 t0=1 at_unit=same build="x" board="x"
# scenario A1
CETRACE v=1 ev=check seq=1 t=10 at=10 out=0 n=1 result=ok
CETRACE v=1 ev=commit seq=2 t=20 at=10 out=0 result=ok sub=1
CETRACE v=1 ev=latched seq=3 t=30 at=10 out=0 sub=1 tev=29
# scenario A2
CETRACE v=1 ev=commit seq=4 t=40 at=40 out=0 result=ok sub=2
CETRACE v=1 ev=latched seq=5 t=50 at=40 out=0 sub=2 tev=49
CETRACE v=1 ev=released seq=6 t=50 at=40 buf=1 sub=1
# scenario A3
CETRACE v=1 ev=commit seq=7 t=60 at=60 out=0 result=ok sub=3
CETRACE v=1 ev=latched seq=8 t=70 at=60 out=0 sub=3 tev=69
# scenario A4
CETRACE v=1 ev=commit seq=9 t=80 at=80 out=0 result=ok sub=4
CETRACE v=1 ev=device_lost seq=10 t=90 at=80 out=0
# scenario A5
CETRACE v=1 ev=validate seq=11 t=100 at=100 out=0 layers=1 result=ok
CETRACE v=1 ev=commit seq=12 t=110 at=100 out=0 result=ok sub=5
CETRACE v=1 ev=latched seq=13 t=120 at=100 out=0 sub=5 tev=119
# scenario A6
CETRACE v=1 ev=commit seq=14 t=130 at=130 out=0 result=ok sub=6
CETRACE v=1 ev=commit seq=15 t=140 at=140 out=0 result=backend.busy
FIX

# scenario:CETRACE-lines:commit-lines (expected)
expected="A1:3:1 A2:3:1 A3:2:1 A4:2:1 A5:3:1 A6:2:2"
actual=$(awk '
  /^# scenario /{ if (n) printf "%s:%d:%d ", n, e, c; n=$3; e=0; c=0; next }
  n && /^CETRACE /{ e++; if ($3=="ev=commit") c++ }
  END{ printf "%s:%d:%d", n, e, c }' "$good")
[ "$actual" = "$expected" ] || bad "counts: got '$actual' want '$expected'"

out=$(sh "$s" "$good" 2>/dev/null); rc=$?
[ "$rc" = 0 ] && [ "$out" = ok ] || bad "good fixture: rc=$rc out=$out"

# Negative: one event line with a wrong version must make the script fail,
# naming the line (fixture line 6 is the A1 commit).
badlog=$tmp/bad.log
sed '6s/^CETRACE v=1/CETRACE v=2/' "$good" >"$badlog"
out=$(sh "$s" "$badlog" 2>/dev/null); rc=$?
if [ "$rc" != 1 ] || ! printf '%s\n' "$out" | grep -Eq 'bad\.log:6: .*version'; then
    bad "bad version: rc=$rc out=$out"
fi

# Negative: a log without its date comment fails.
sed '/^# date:/d' "$good" >"$tmp/nodate.log"
out=$(sh "$s" "$tmp/nodate.log" 2>/dev/null); rc=$?
if [ "$rc" != 1 ] || ! printf '%s\n' "$out" | grep -q 'date'; then
    bad "no date: rc=$rc out=$out"
fi

[ $fail = 0 ] && echo "check-trace-log-stm32-short.test.sh: all passed"
exit $fail
