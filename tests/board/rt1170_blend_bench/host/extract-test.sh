#!/bin/sh
# Self-test for extract.sh. Run: sh tests/board/rt1170_blend_bench/host/extract-test.sh
# SYNTHETIC: the console logs below are made up (invented numbers, written
# by hand in the app's format). They are not a board run and no figure in
# them is a measurement.
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../../../.." && pwd)
extract=$here/extract.sh
summary=$repo/scripts/precompose-bench-summary.py
work=$(mktemp -d "${TMPDIR:-/tmp}/rt1170-extract-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
date=2026-12-24T12:34:56Z

# A good run: CR LF line ends, a boot banner, a Zephyr log prefix on one bench
# line, serial noise before another, CASE-MEM/CASE-CYCLES/CASE-CHECK lines.
printf '%s\r\n' \
    '***** delaying boot 45000ms (per build configuration) *****' \
    '*** Booting Zephyr OS build v4.5.0 (delayed boot 45000ms) ***' \
    'BENCH-INFO app=rt1170_blend_bench board=mimxrt1170_evk@B/mimxrt1176/cm7 output=1920x1080 iterations=20' \
    'BENCH-INFO placement ce_blend=0x300084fe main_stack=0x80002f60' \
    'BENCH-INFO abi_check_blend=1' \
    'CLOCK m7_root_hz=996000000 sys_clock_hw_cycles_per_sec=996000000 SystemCoreClock=528000000 (unused)' \
    'CLOCK ns_from=m7_root hz=996000000' \
    'CACHE dcache=on icache=on ccr=0x00070200 (board default, not changed by the app)' \
    'DWT lsr=0x00000000 unlocked=0 ctrl=0x40000001 count_check_cycles=4012 read_overhead_cycles=1' \
    'BENCH-INFO at=header uptime_ms=45012' \
    'PRECOMPOSE-BENCH v1 date=@DATE@ soc=nxp,mimxrt1176 output=1920x1080 format=XR24 iterations=20' \
    'CASE-MEM case=64x64-opaque-blend dst=SDRAM src=SDRAM map=none dst_surface=1920x1080 at=928,508' \
    'CASE-CHECK case=64x64-opaque-blend ok opaque copy first=0xffff0000 last_row=0xffff0000' \
    'CASE-CYCLES case=64x64-opaque-blend covered=4096 min=10000 median=10100 max=12000' \
    'BENCH case=64x64-opaque-blend dst=64x64 src=64x64 covered=4096 path=blend ns_min=10040 ns_median=10141 ns_max=12048' \
    'CASE-MEM case=64x64-premul25-blend dst=SDRAM src=SDRAM map=SDRAM dst_surface=1920x1080 at=928,508' \
    '[00:00:02.000,000] <inf> blend_bench: BENCH case=64x64-premul25-blend dst=64x64 src=64x64 covered=1024 path=blend ns_min=5000 ns_median=5100 ns_max=6000' \
    'CASE-MEM case=64x64-opaque-blend.dtcm dst=DTCM src=DTCM map=none dst_surface=64x64 at=0,0' \
    'xx@@BENCH case=64x64-opaque-blend.dtcm dst=64x64 src=64x64 covered=4096 path=blend ns_min=4000 ns_median=4100 ns_max=4500' \
    'CASE-MEM case=64x64-opaque-blend+sync dst=SDRAM src=SDRAM map=none dst_surface=1920x1080 at=928,508' \
    'CASE-SYNC case=64x64-opaque-blend+sync clean=dst rows=64 row_bytes=256 calls=64 start=after_untimed_ce_blend src_invalidate=none' \
    'CASE-CYCLES case=64x64-opaque-blend+sync covered=4096 min=11000 median=11100 max=13000' \
    'BENCH case=64x64-opaque-blend+sync dst=64x64 src=64x64 covered=4096 path=blend+sync ns_min=11044 ns_median=11145 ns_max=13052' \
    '[00:00:03.000,000] <inf> blend_bench: BENCH case=64x64-premul25-blend+sync.ocram dst=64x64 src=64x64 covered=1024 path=blend+sync ns_min=5500 ns_median=5600 ns_max=6500' \
    'BENCH-INFO at=end uptime_ms=47012' \
    'BENCH-END cases=5' \
    'BENCH-DONE status=ok errors=0' \
    > "$work/good.txt"

sh "$extract" "$work/good.txt" "$date" > "$work/bench.log" 2> "$work/err"; rc=$?
[ $rc -eq 0 ] && ok "good log exits 0" || bad "good log rc $rc: $(cat "$work/err")"
[ "$(wc -l < "$work/bench.log")" -eq 7 ] && ok "only header, 5 BENCH, BENCH-END kept" \
    || bad "line count $(wc -l < "$work/bench.log")"
grep -q "^PRECOMPOSE-BENCH v1 date=$date soc=nxp,mimxrt1176 output=1920x1080 format=XR24 iterations=20\$" \
    "$work/bench.log" && ok "date stamped into the header" || bad "header"
if grep -q "$(printf '\r')" "$work/bench.log"; then bad "CR left"; else ok "no CR"; fi
grep -q '^BENCH case=64x64-premul25-blend ' "$work/bench.log" && ok "log prefix stripped" || bad "log prefix"
grep -q '^BENCH case=64x64-opaque-blend.dtcm ' "$work/bench.log" && ok "noise stripped" || bad "noise"
if grep -E -q 'CASE-|BENCH-DONE|BENCH-INFO|Booting' "$work/bench.log"; then bad "non-bench line kept"; else ok "non-bench lines dropped"; fi

python3 -I "$summary" "$work/bench.log" > "$work/table" 2> "$work/err"; rc=$?
[ $rc -eq 0 ] && ok "summary accepts the extract" || bad "summary rc $rc: $(cat "$work/err")"
grep -q "observed $date" "$work/table" && ok "summary caption has the host date" || bad "caption"
grep -q '^Verdict: OK, 5 cases' "$work/table" && ok "summary verdict 5 cases" || bad "verdict"

[ "$(grep -c '| blend |' "$work/table")" -eq 3 ] && [ "$(grep -c '| blend+sync |' "$work/table")" -eq 2 ] \
    && ok "summary has both paths" || bad "paths in the table"

# Incomplete and failed runs, bad usage.
grep -v 'BENCH-DONE' "$work/good.txt" > "$work/cut.txt"
sh "$extract" "$work/cut.txt" "$date" > "$work/out" 2> "$work/err"; rc=$?
[ $rc -eq 1 ] && [ ! -s "$work/out" ] && ok "no BENCH-DONE refused" || bad "cut rc $rc"
sed 's/BENCH-DONE status=ok errors=0/BENCH-DONE status=fail errors=1/' "$work/good.txt" > "$work/failed.txt"
sh "$extract" "$work/failed.txt" "$date" > "$work/out" 2> "$work/err"; rc=$?
[ $rc -eq 1 ] && grep -q 'reported a failure' "$work/err" && ok "status=fail refused" || bad "failed rc $rc"
# A refused D-cache clean: the case has no BENCH line, the error is shown.
sed -e '/^BENCH case=64x64-opaque-blend+sync /s/.*/BENCH-ERROR case=64x64-opaque-blend+sync warm-up D-cache clean returned -134/' \
    -e 's/BENCH-END cases=5/BENCH-END cases=4/' \
    -e 's/BENCH-DONE status=ok errors=0/BENCH-DONE status=fail errors=1/' "$work/good.txt" > "$work/noclean.txt"
sh "$extract" "$work/noclean.txt" "$date" > "$work/out" 2> "$work/err"; rc=$?
[ $rc -eq 1 ] && [ ! -s "$work/out" ] && grep -q 'D-cache clean returned -134' "$work/err" \
    && ok "failed D-cache clean refused and shown" || bad "noclean rc $rc"
# A cycle counter that stopped: likewise no BENCH line, and refused.
sed -e '/^BENCH case=64x64-opaque-blend /s/.*/BENCH-ERROR case=64x64-opaque-blend cycle counter stopped: DEMCR=0x00000000 CTRL=0x00000000 min=0/' \
    -e 's/BENCH-END cases=5/BENCH-END cases=4/' \
    -e 's/BENCH-DONE status=ok errors=0/BENCH-DONE status=fail errors=1/' "$work/good.txt" > "$work/stopped.txt"
sh "$extract" "$work/stopped.txt" "$date" > "$work/out" 2> "$work/err"; rc=$?
[ $rc -eq 1 ] && [ ! -s "$work/out" ] && grep -q 'cycle counter stopped' "$work/err" \
    && ok "stopped cycle counter refused and shown" || bad "stopped rc $rc"
# Binary bytes, as a capture across a power cycle can hold: NUL and 0xFF in
# lines of their own and in front of the first line of the boot.
binary_noise() {
    printf '\000\377\376 U\200\000\r\n\377\000'
    cat "$1"
}
binary_noise "$work/good.txt" > "$work/good-bin.txt"
sh "$extract" "$work/good-bin.txt" "$date" > "$work/out" 2> "$work/err"; rc=$?
[ $rc -eq 0 ] && [ ! -s "$work/err" ] && cmp -s "$work/bench.log" "$work/out" \
    && ok "binary bytes in the boot noise: same output as the clean log" \
    || bad "binary good rc $rc: $(cat "$work/err")"
binary_noise "$work/stopped.txt" > "$work/stopped-bin.txt"
sh "$extract" "$work/stopped-bin.txt" "$date" > "$work/out" 2> "$work/err"; rc=$?
[ $rc -eq 1 ] && [ ! -s "$work/out" ] && grep -a -q 'cycle counter stopped' "$work/err" \
    && ! grep -a -q 'inary file' "$work/err" \
    && ok "binary bytes in a failing log: reason shown" || bad "binary stopped rc $rc: $(cat "$work/err")"
grep -v 'PRECOMPOSE-BENCH' "$work/good.txt" > "$work/nohead.txt"
sh "$extract" "$work/nohead.txt" "$date" > "$work/out" 2> "$work/err"; rc=$?
[ $rc -eq 1 ] && ok "no header refused" || bad "no header rc $rc"
# A digit lost on the console, where the log says the value twice.
# lost SED_EXPRESSION REASON NAME
lost() {
    tr -d '\r' < "$work/good.txt" | sed -e "$1" > "$work/lost.txt"
    sh "$extract" "$work/lost.txt" "$date" > "$work/out" 2> "$work/err"; rc=$?
    [ $rc -eq 1 ] && [ ! -s "$work/out" ] && grep -q "$2" "$work/err" \
        && ok "$3 refused" || bad "$3: rc $rc: $(cat "$work/err")"
}
lost '/BENCH case=64x64-opaque-blend /s/ns_median=10141/ns_median=1041/' \
    'ns and CASE-CYCLES do not agree' "digit lost from ns"
lost '/^BENCH case=64x64-opaque-blend /s/covered=4096/covered=409/' 'covered differs' \
    "digit lost from covered"
lost '/^BENCH case=64x64-opaque-blend /s/src=64x64/src=4x64/' 'dst and src differ' \
    "digit lost from src"
lost 's/^BENCH case=64x64-opaque-blend /BENCH case=64x4-opaque-blend /' \
    'CASE-CYCLES line without a BENCH line' "digit lost from a case name"
lost '/^PRECOMPOSE-BENCH/s/iterations=20/iterations=2/' 'iterations differ' \
    "digit lost from iterations"
lost '/^PRECOMPOSE-BENCH/s/output=1920x1080/output=1920x108/' 'output differs' \
    "digit lost from the output size"
sh "$extract" "$work/good.txt" "2026-12-24 12:00" > /dev/null 2>&1; [ $? -eq 2 ] && ok "bad date exits 2" || bad "bad date"
sh "$extract" "$work/missing.txt" "$date" > /dev/null 2>&1; [ $? -eq 2 ] && ok "missing log exits 2" || bad "missing log"
sh "$extract" > /dev/null 2>&1; [ $? -eq 2 ] && ok "usage exits 2" || bad "usage"

[ $fail -eq 0 ] && echo "all passed (synthetic logs, not a board run)" || echo "FAILED"
exit $fail
