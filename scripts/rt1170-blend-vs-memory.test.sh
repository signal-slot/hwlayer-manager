#!/bin/sh
# Test of rt1170-blend-vs-memory.py.
#
# EVERY LOG BELOW IS SYNTHETIC: written by hand in the format the two apps
# print (tests/board/rt1170_blend_bench/src/main.c and
# tests/board/rt1170_mem_bench/src/main.c). All figures are invented. None of
# them is a measurement.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/rt1170-blend-vs-memory.py
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

fail() {
	echo "FAIL: $*" >&2
	exit 1
}

# case_lines NAME MEM W H COVERED CYCLES PATH
case_lines() {
	echo "CASE-MEM case=$1 dst=$2 src=$2 map=none dst_surface=$3x$4 at=0,0"
	echo "CASE-CHECK case=$1 ok synthetic first=0xffff0000 last_row=0xffff0000"
	echo "CASE-CYCLES case=$1 covered=$5 min=$6 median=$6 max=$6"
	echo "BENCH case=$1 dst=$3x$4 src=$3x$4 covered=$5 path=$7 ns_min=$6 ns_median=$6 ns_max=$6"
}

{
	echo "# SYNTHETIC LOG: invented figures, not a measurement"
	echo "BENCH-INFO app=rt1170_blend_bench board=synthetic output=1920x1080 iterations=3"
	echo "CLOCK m7_root_hz=1000000000 sys_clock_hw_cycles_per_sec=1000000000 SystemCoreClock=1 (unused)"
	echo "CLOCK ns_from=m7_root hz=1000000000"
	echo "CACHE dcache=on icache=on ccr=0x00070200 (synthetic)"
	echo "DWT lsr=0x00000000 unlocked=0 ctrl=0x40000001 count_check_cycles=9 read_overhead_cycles=1"
	echo "PRECOMPOSE-BENCH v1 date=@DATE@ soc=nxp,mimxrt1176 output=1920x1080 format=XR24 iterations=3"
	case_lines 64x64-opaque-blend SDRAM 64 64 4096 40960 blend
	case_lines 256x256-opaque-blend SDRAM 256 256 65536 1310720 blend
	case_lines 1920x120-opaque-blend SDRAM 1920 120 230400 4608000 blend
	case_lines 64x64-opaque-blend.dtcm DTCM 64 64 4096 24576 blend
	case_lines 64x64-opaque-blend+sync.ocram OCRAM 64 64 4096 49152 blend+sync
	echo "BENCH-END cases=5"
	echo "BENCH-DONE status=ok errors=0"
} >"$tmp/blend.log"

# mem_line REGION OP BYTES CYCLES
mem_line() {
	echo "MEM case=$1-$2-$3 region=$1 op=$2 bytes=$3 cycles_min=$4 cycles_median=$4 cycles_max=$4 ns_median=$4"
}

{
	echo "# SYNTHETIC LOG: invented figures, not a measurement"
	echo "MEM-BENCH v1 board=synthetic core_hz=1000000000 clock_from=m7_root dcache=on icache=on dcache_bytes=32768 iterations=3"
	mem_line sdram rmw 16384 8192             # 2 cycles/word
	mem_line sdram rmw 131072 163840          # 5
	mem_line sdram rmw 2097152 5242880        # 10
	mem_line dtcm rmw 16384 12288             # 3
	mem_line ocram rmw 16384 16384            # 4
	mem_line ocram flush-dirty 16384 8192     # 2
	echo "MEM-DONE status=ok cases=6 errors=0"
} >"$tmp/mem.log"

# Good pair.
python3 -I "$tool" "$tmp/blend.log" "$tmp/mem.log" >"$tmp/out" || fail "good pair refused"
row() {
	grep -qxF "$1" "$tmp/out" || { cat "$tmp/out" >&2; fail "no row: $1"; }
}
row '| 64x64-opaque-blend | blend | SDRAM / SDRAM | 4096 | 10.00 | rmw | sdram | 16384 | 2.00 | 5.00 |'
row '| 256x256-opaque-blend | blend | SDRAM / SDRAM | 65536 | 20.00 | rmw | sdram | 131072 | 5.00 | 4.00 |'
row '| 1920x120-opaque-blend | blend | SDRAM / SDRAM | 230400 | 20.00 | rmw | sdram | 2097152 | 10.00 | 2.00 |'
row '| 64x64-opaque-blend.dtcm | blend | DTCM / DTCM | 4096 | 6.00 | rmw | dtcm | 16384 | 3.00 | 2.00 |'
row '| 64x64-opaque-blend+sync.ocram | blend+sync | OCRAM / OCRAM | 4096 | 12.00 | rmw+flush-dirty | ocram | 16384 | 6.00 | 2.00 |'
grep -q 'Ratio (inferred)' "$tmp/out" || fail "ratio not labelled inferred"
grep -q 'not a strict lower bound' "$tmp/out" || fail "no bound caveat"

# refused NAME BLEND_LOG MEM_LOG REASON
refused() {
	rc=0
	python3 -I "$tool" "$2" "$3" >"$tmp/out" 2>"$tmp/err" || rc=$?
	[ "$rc" = 1 ] || fail "$1: exit $rc, want 1"
	[ ! -s "$tmp/out" ] || fail "$1: wrote to stdout"
	grep -q "$4" "$tmp/err" || { cat "$tmp/err" >&2; fail "$1: reason lacks '$4'"; }
}

grep -v '^BENCH-DONE' "$tmp/blend.log" >"$tmp/cut-blend.log"
refused "incomplete blend log" "$tmp/cut-blend.log" "$tmp/mem.log" "blend log: no 'BENCH-DONE status=ok'"
grep -v '^MEM-DONE' "$tmp/mem.log" >"$tmp/cut-mem.log"
refused "incomplete mem log" "$tmp/blend.log" "$tmp/cut-mem.log" "mem log: no MEM-DONE"
sed 's/^BENCH-DONE status=ok/BENCH-DONE status=fail/' "$tmp/blend.log" >"$tmp/fail-blend.log"
refused "failed blend log" "$tmp/fail-blend.log" "$tmp/mem.log" "reported a failure"
sed 's/^MEM-DONE status=ok/MEM-DONE status=fail/' "$tmp/mem.log" >"$tmp/fail-mem.log"
refused "failed mem log" "$tmp/blend.log" "$tmp/fail-mem.log" "reported a failure"

# One Hz less: ns_median still agrees with the cycles at this core_hz.
sed 's/core_hz=1000000000/core_hz=999999999/' "$tmp/mem.log" >"$tmp/clock.log"
refused "different clocks" "$tmp/blend.log" "$tmp/clock.log" "different core clocks"

grep -v 'region=dtcm' "$tmp/mem.log" | sed 's/cases=6/cases=5/' >"$tmp/nodtcm.log"
refused "missing region" "$tmp/blend.log" "$tmp/nodtcm.log" "no matching region.*region dtcm"
sed '/^CASE-MEM case=64x64-opaque-blend /s/src=SDRAM/src=OCRAM/' "$tmp/blend.log" >"$tmp/mixed.log"
refused "mixed memories" "$tmp/mixed.log" "$tmp/mem.log" "no matching region: dst SDRAM, src OCRAM"

rc=0
python3 -I "$tool" "$tmp/blend.log" >/dev/null 2>&1 || rc=$?
[ "$rc" = 2 ] || fail "usage: exit $rc"
rc=0
python3 -I "$tool" "$tmp/blend.log" "$tmp/absent" >/dev/null 2>&1 || rc=$?
[ "$rc" = 2 ] || fail "unreadable log: exit $rc"

echo "rt1170-blend-vs-memory: all tests passed (synthetic logs)"
