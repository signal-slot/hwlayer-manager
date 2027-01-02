#!/bin/sh
# Self-test for summary.py. Run: sh tests/board/rt1170_mem_bench/host/summary-test.sh
# SYNTHETIC: the console logs below are made up (invented numbers, written by
# hand in the app's format). They are not a board run and no figure in them is
# a measurement.
here=$(cd "$(dirname "$0")" && pwd)
summary=$here/summary.py
work=$(mktemp -d "${TMPDIR:-/tmp}/rt1170-mem-summary-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# A good run: CR LF, a boot banner, a log prefix and serial noise.
printf '%s\r\n' \
    '*** Booting Zephyr OS build v4.5.0 ***' \
    'MEM-BENCH v1 board=synthetic core_hz=1000000000 clock_from=m7_root dcache=on icache=on dcache_bytes=32768 iterations=20' \
    'MEM-INFO buffers dtcm_dst=0x20000000' \
    'MEM case=dtcm-read-16384 region=dtcm op=read bytes=16384 cycles_min=8000 cycles_median=8192 cycles_max=9000 ns_median=8192' \
    '[00:00:01.000,000] <inf> app: MEM case=sdram-flush-dirty-131072 region=sdram op=flush-dirty bytes=131072 cycles_min=60000 cycles_median=65536 cycles_max=70000 ns_median=65536' \
    'xx@@MEM case=sdram-ocram-copy-16384 region=sdram-ocram op=copy bytes=16384 cycles_min=16000 cycles_median=16384 cycles_max=17000 ns_median=16384' \
    'MEM-DONE status=ok cases=3 errors=0' \
    > "$work/good.txt"

python3 -I "$summary" "$work/good.txt" > "$work/table" 2> "$work/err"; rc=$?
[ $rc -eq 0 ] && ok "good log exits 0" || bad "good log rc $rc: $(cat "$work/err")"
# 8192 cycles for 4096 words at 1 GHz: 2.00 cycles/word, 2000 MB/s.
grep -q '^| dtcm | read | 16384 | 8000 | 8192 | 9000 | 2.00 | 2000.0 |$' "$work/table" \
    && ok "cycles per word and MB/s" || bad "read row"
grep -q '^| sdram | flush-dirty | 131072 |.*| 2.00 | 2000.0 |$' "$work/table" && ok "log prefix stripped" || bad "prefix"
grep -q '^| sdram-ocram | copy | 16384 |.*| 4.00 | 1000.0 |$' "$work/table" && ok "noise stripped" || bad "noise"
grep -q 'core 1000000000 Hz (m7_root), D-cache on (32768 bytes)' "$work/table" && ok "header facts" || bad "caption"

# refused NAME EXPECTED_MESSAGE: $work/NAME.txt exits 1, says why, prints no table.
refused() {
    python3 -I "$summary" "$work/$1.txt" > "$work/out" 2> "$work/err"; rc=$?
    [ $rc -eq 1 ] && [ ! -s "$work/out" ] && grep -q "$2" "$work/err" \
        && ok "$1 refused" || bad "$1 rc $rc: $(cat "$work/err")"
}
grep -v 'MEM-DONE' "$work/good.txt" > "$work/cut.txt"
refused cut 'no MEM-DONE'
sed 's/status=ok cases=3 errors=0/status=fail cases=3 errors=1/' "$work/good.txt" > "$work/failed.txt"
refused failed 'reported a failure'
sed 's/^MEM case=dtcm-read-16384 .*$/MEM-ERROR dtcm-read-16384 wrong result\r/' "$work/good.txt" > "$work/apperror.txt"
refused apperror 'wrong result'
grep -v 'MEM-BENCH' "$work/good.txt" > "$work/nohead.txt"
refused nohead 'out of place\|no MEM-BENCH'
grep -v 'case=dtcm-read' "$work/good.txt" > "$work/lost.txt"
refused lost 'says 3 cases, the log has 2'
sed 's/cycles_max=9000/cycles_ma/' "$work/good.txt" > "$work/garbled.txt"
refused garbled 'malformed'
sed '/case=dtcm-read/p' "$work/good.txt" > "$work/twice.txt"
refused twice 'case twice'
cat "$work/good.txt" "$work/good.txt" > "$work/tworuns.txt"
refused tworuns 'more than one MEM-BENCH'
sed 's/cycles_median=8192/cycles_median=0/' "$work/good.txt" > "$work/zero.txt"
refused zero 'impossible'
# A stopped cycle counter: only the smallest sample of a case is 0.
sed 's/cycles_min=8000 /cycles_min=0 /' "$work/good.txt" > "$work/zeromin.txt"
refused zeromin 'impossible figures: .*cycles_min=0 '
# A digit lost from one of the two forms of the median, or from core_hz.
sed 's/cycles_median=8192 /cycles_median=812 /;s/cycles_min=8000 /cycles_min=800 /' "$work/good.txt" > "$work/lostcycles.txt"
refused lostcycles 'ns_median disagree'
sed 's/ns_median=8192/ns_median=819/' "$work/good.txt" > "$work/lostns.txt"
refused lostns 'ns_median disagree'
sed 's/core_hz=1000000000/core_hz=100000000/' "$work/good.txt" > "$work/losthz.txt"
refused losthz 'ns_median disagree'
sed 's/ ns_median=8192//' "$work/good.txt" > "$work/nons.txt"
refused nons 'malformed'

# The app's rounding: 8192 cycles at 996 MHz are 8224.9 ns, said as 8225.
sed 's/core_hz=1000000000/core_hz=996000000/;s/ns_median=8192/ns_median=8225/;s/ns_median=65536/ns_median=65799/;s/ns_median=16384/ns_median=16450/' "$work/good.txt" > "$work/round.txt"
python3 -I "$summary" "$work/round.txt" > /dev/null 2> "$work/err" && ok "rounded ns accepted" || bad "rounding: $(cat "$work/err")"
sed 's/ns_median=8225/ns_median=8224/' "$work/round.txt" > "$work/down.txt"
refused down 'ns_median disagree'
: > "$work/empty.txt"
refused empty 'no MEM-BENCH'

python3 -I "$summary" "$work/missing.txt" > /dev/null 2>&1; [ $? -eq 2 ] && ok "missing log exits 2" || bad "missing log"
python3 -I "$summary" > /dev/null 2>&1; [ $? -eq 2 ] && ok "usage exits 2" || bad "usage"

[ $fail -eq 0 ] && echo "all passed (synthetic logs, not a board run)" || echo "FAILED"
exit $fail
