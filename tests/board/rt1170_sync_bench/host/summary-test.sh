#!/bin/sh
# Self-test for summary.py. Run: sh tests/board/rt1170_sync_bench/host/summary-test.sh
# SYNTHETIC: the console logs below are made up (invented numbers, written by
# hand in the app's format). They are not a board run and no figure in them is
# a measurement.
here=$(cd "$(dirname "$0")" && pwd)
summary=$here/summary.py
work=$(mktemp -d "${TMPDIR:-/tmp}/rt1170-sync-summary-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# A good run: CR LF, a boot banner, a log prefix and serial noise.
printf '%s\r\n' \
    '*** Booting Zephyr OS build v4.5.0 ***' \
    'SYNC-BENCH v1 board=synthetic core_hz=1000000000 clock_from=m7_root dcache=on icache=on dcache_bytes=32768 iterations=20' \
    'SYNC-BENCH info clock m7_root_hz=1000000000 sys_clock_hw_cycles_per_sec=25000000 SystemCoreClock=0 (unused)' \
    'SYNC-BENCH case=960x540-text5 dst=SDRAM src=SDRAM map=SDRAM surface=1920x1080 rect=960x540 at=480,270 covered=25920 alpha_px=9720 ranges=1620 rect_lines=64800 range_lines=3240' \
    'SYNC-BENCH time case=960x540-text5 op=blend cycles_min=7900000 cycles_median=8000000 cycles_max=8100000 ns_median=8000000' \
    '[00:00:01.000,000] <inf> app: SYNC-BENCH time case=960x540-text5 op=rect cycles_min=390000 cycles_median=400000 cycles_max=410000 ns_median=400000' \
    'SYNC-BENCH time case=960x540-text5 op=ranges-list cycles_min=190000 cycles_median=200000 cycles_max=210000 ns_median=200000' \
    'SYNC-BENCH time case=960x540-text5 op=ranges-flush cycles_min=90000 cycles_median=100000 cycles_max=110000 ns_median=100000' \
    'xx@@SYNC-BENCH time case=960x540-text5 op=ranges-total cycles_min=280000 cycles_median=300000 cycles_max=320000 ns_median=300000' \
    'SYNC-BENCH time case=960x540-text5 op=all cycles_min=7000 cycles_median=8000 cycles_max=9000 ns_median=8000' \
    'SYNC-BENCH check case=960x540-text5 rect=ok ranges=ok all=ok control=differs crc=0123abcd' \
    'SYNC-BENCH case=256x256-empty.ocram dst=OCRAM src=OCRAM map=OCRAM surface=256x256 rect=256x256 at=0,0 covered=0 alpha_px=0 ranges=0 rect_lines=8192 range_lines=0' \
    'SYNC-BENCH time case=256x256-empty.ocram op=blend cycles_min=900 cycles_median=1000 cycles_max=1100 ns_median=1000' \
    'SYNC-BENCH time case=256x256-empty.ocram op=rect cycles_min=900 cycles_median=1000 cycles_max=1100 ns_median=1000' \
    'SYNC-BENCH time case=256x256-empty.ocram op=ranges-list cycles_min=90 cycles_median=100 cycles_max=110 ns_median=100' \
    'SYNC-BENCH time case=256x256-empty.ocram op=ranges-flush cycles_min=9 cycles_median=10 cycles_max=11 ns_median=10' \
    'SYNC-BENCH time case=256x256-empty.ocram op=ranges-total cycles_min=99 cycles_median=110 cycles_max=121 ns_median=110' \
    'SYNC-BENCH time case=256x256-empty.ocram op=all cycles_min=900 cycles_median=1000 cycles_max=1100 ns_median=1000' \
    'SYNC-BENCH check case=256x256-empty.ocram rect=ok ranges=ok all=ok control=none crc=89abcdef' \
    'SYNC-DONE status=ok cases=2 errors=0' \
    > "$work/good.txt"

python3 -I "$summary" "$work/good.txt" > "$work/table" 2> "$work/err"; rc=$?
[ $rc -eq 0 ] && ok "good log exits 0" || bad "good log rc $rc: $(cat "$work/err")"
# has NAME LINE: the tables have exactly this line.
has() { grep -qxF -e "$2" "$work/table" && ok "$1" || bad "$1"; }
has "case facts" '| 960x540-text5 | SDRAM / SDRAM / SDRAM | 960x540 at 480,270 of 1920x1080 | 25920 | 5.0 | 9720 | 64800 | 1620 | 3240 | ok |'
has "time row, log prefix stripped" '| 960x540-text5 | rect | 390000 | 400000 | 410000 | 400.0 | 5.0 |'
has "time row, noise stripped" '| 960x540-text5 | ranges-total | 280000 | 300000 | 320000 | 300.0 | 3.8 |'
has "empty case" '| 256x256-empty.ocram | ranges-flush | 9 | 10 | 11 | 0.0 | 1.0 |'
grep -q 'core 1000000000 Hz (m7_root), D-cache on (32768 bytes)' "$work/table" && ok "header facts" || bad "caption"

# refused NAME EXPECTED_MESSAGE: $work/NAME.txt exits 1, says why, prints no table.
refused() {
    python3 -I "$summary" "$work/$1.txt" > "$work/out" 2> "$work/err"; rc=$?
    [ $rc -eq 1 ] && [ ! -s "$work/out" ] && grep -q "$2" "$work/err" \
        && ok "$1 refused" || bad "$1 rc $rc: $(cat "$work/err")"
}
# Incomplete logs.
grep -v 'SYNC-DONE' "$work/good.txt" > "$work/cut.txt"
refused cut 'no SYNC-DONE'
grep -v 'SYNC-BENCH v1' "$work/good.txt" > "$work/nohead.txt"
refused nohead 'out of place'
grep -v 'case=256x256-empty' "$work/good.txt" > "$work/lostcase.txt"
refused lostcase 'says 2 cases, the log has 1'
grep -v 'text5 op=ranges-list' "$work/good.txt" > "$work/losttime.txt"
refused losttime 'no time line: 960x540-text5 ranges-list'
grep -v 'check case=960x540' "$work/good.txt" > "$work/lostcheck.txt"
refused lostcheck 'no check line: 960x540-text5'
: > "$work/empty.txt"
refused empty 'no SYNC-BENCH v1'
# Failed runs.
sed 's/status=ok cases=2 errors=0/status=fail cases=2 errors=1/' "$work/good.txt" > "$work/failed.txt"
refused failed 'reported a failure'
sed 's/^SYNC-BENCH info .*$/SYNC-BENCH error case=x a D-cache clean failed (-5)/' "$work/good.txt" > "$work/apperror.txt"
refused apperror 'clean failed'
sed 's/rect=ok ranges=ok all=ok control=differs/rect=ok ranges=fail all=ok control=differs/' "$work/good.txt" > "$work/badcheck.txt"
refused badcheck 'check of a case is not ok: 960x540-text5'
sed 's/control=differs/control=same/' "$work/good.txt" > "$work/nocontrol.txt"
refused nocontrol 'check of a case is not ok: 960x540-text5'
# Inconsistent logs.
sed 's/cycles_max=410000/cycles_ma/' "$work/good.txt" > "$work/garbled.txt"
refused garbled 'malformed'
sed '/text5 op=rect/p' "$work/good.txt" > "$work/twice.txt"
refused twice 'time twice'
cat "$work/good.txt" "$work/good.txt" > "$work/tworuns.txt"
refused tworuns 'more than one SYNC-BENCH v1'
sed 's/cycles_median=8000000/cycles_median=1/' "$work/good.txt" > "$work/order.txt"
refused order 'impossible'
# A stopped cycle counter: only the smallest sample of an op is 0.
sed 's/cycles_min=7000 /cycles_min=0 /' "$work/good.txt" > "$work/zeromin.txt"
refused zeromin 'impossible figures: .*cycles_min=0 '
# A digit lost from one of the two forms of the median.
sed 's/cycles_median=8000 /cycles_median=800 /;s/cycles_min=7000 /cycles_min=700 /' "$work/good.txt" > "$work/lostcycles.txt"
refused lostcycles 'ns_median disagree'
sed 's/ns_median=8000$/ns_median=800/;s/ns_median=8000\r$/ns_median=800\r/' "$work/good.txt" > "$work/lostns.txt"
refused lostns 'ns_median disagree'
sed 's/ ns_median=8000000//' "$work/good.txt" > "$work/nons.txt"
refused nons 'malformed'

# A digit lost from the facts of a case.
for edit in 's/surface=1920x1080/surface=920x1080/' 's/rect=960x540/rect=96x540/' \
    's/at=480,270/at=48,270/' 's/rect_lines=64800/rect_lines=6480/'; do
    sed "$edit" "$work/good.txt" > "$work/geometry.txt"
    refused geometry 'contradict each other: 960x540-text5'
done
sed 's/rect=256x256 at=0,0 covered=0 /rect=256x256 at=0,0 covered=1 /' "$work/good.txt" > "$work/covered.txt"
refused covered 'contradict each other: 256x256-empty'

# core_hz against the info clock line, under either clock_from.
sed 's/core_hz=1000000000/core_hz=100000000/' "$work/good.txt" > "$work/hz.txt"
refused hz 'info clock line differ'
sed 's/clock_from=m7_root/clock_from=sys_clock/' "$work/good.txt" > "$work/hzsys.txt"
refused hzsys 'info clock line differ'

# The figures the reader rebuilds from the overlay, each with one digit lost.
# one CASE SURFACE RECT AT COVERED ALPHA_PX RANGES RECT_LINES RANGE_LINES
one() {
    echo 'SYNC-BENCH v1 board=synthetic core_hz=1000000000 clock_from=m7_root dcache=on icache=on dcache_bytes=32768 iterations=20'
    echo "SYNC-BENCH case=$1 dst=M src=M map=M surface=$2 rect=$3 at=$4 covered=$5 alpha_px=$6 ranges=$7 rect_lines=$8 range_lines=$9"
    for op in blend rect ranges-list ranges-flush ranges-total all; do
        echo "SYNC-BENCH time case=$1 op=$op cycles_min=9 cycles_median=10 cycles_max=11 ns_median=10"
    done
    control=differs; [ "$5" = 0 ] && control=none
    echo "SYNC-BENCH check case=$1 rect=ok ranges=ok all=ok control=$control crc=89abcdef"
    echo 'SYNC-DONE status=ok cases=1 errors=0'
}
sd='1920x1080 960x540 480,270'
oc='256x256 256x256 0,0'
for facts in \
    "960x540-full $sd 518400 518400 540 64800 64800" \
    "960x540-block25 $sd 129600 129600 270 64800 16200" \
    "960x540-text5 $sd 25920 9720 1620 64800 3240" \
    "960x540-empty $sd 0 0 0 64800 0" \
    "256x256-full $oc 65536 65536 1 8192 8192" \
    "256x256-block25 $oc 16384 16384 128 8192 2048" \
    "256x256-text5 $oc 3360 1260 210 8192 420" \
    "256x256-empty $oc 0 0 0 8192 0"; do
    one $facts > "$work/one.txt"
    python3 -I "$summary" "$work/one.txt" > /dev/null 2> "$work/err" \
        && ok "$facts accepted" || bad "$facts: $(cat "$work/err")"
    name=${facts%% *}
    for key in covered alpha_px ranges range_lines; do
        # The last digit lost. A lone digit leaves no number: not tried here.
        grep -q " $key=[0-9][0-9]" "$work/one.txt" || continue
        sed "s/ $key=\([0-9]*\)[0-9]/ $key=\1/" "$work/one.txt" > "$work/figure.txt"
        refused figure "contradict each other: $name"
    done
done

python3 -I "$summary" "$work/missing.txt" > /dev/null 2>&1; [ $? -eq 2 ] && ok "missing log exits 2" || bad "missing log"
python3 -I "$summary" > /dev/null 2>&1; [ $? -eq 2 ] && ok "usage exits 2" || bad "usage"

[ $fail -eq 0 ] && echo "all passed (synthetic logs, not a board run)" || echo "FAILED"
exit $fail
