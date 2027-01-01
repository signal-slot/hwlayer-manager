#!/bin/sh
# Self-test for rt1170-blend-bench-report.py.
# Run: sh scripts/rt1170-blend-bench-report.test.sh
# SYNTHETIC: every console log below is made up (invented numbers, written by
# hand in the app's format) and says so in its first line. None is a board run
# and no figure in them is a measurement.
here=$(cd "$(dirname "$0")" && pwd)
report=$here/rt1170-blend-bench-report.py
extract=$here/../tests/board/rt1170_blend_bench/host/extract.sh
summary=$here/precompose-bench-summary.py
work=$(mktemp -d "${TMPDIR:-/tmp}/rt1170-report-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# A good run with both paths: CR LF line ends, a boot banner, a Zephyr log
# prefix on two lines, serial noise before one. 64x64 opaque in SDRAM and
# premul25 in OCRAM are paired; the DTCM case has no blend+sync partner.
printf '%s\r\n' \
    'SYNTHETIC console log: invented numbers, not a board run' \
    '*** Booting Zephyr OS build v4.5.0 ***' \
    'BENCH-INFO app=rt1170_blend_bench board=mimxrt1170_evk@B/mimxrt1176/cm7 output=1920x1080 iterations=20' \
    'BENCH-INFO buffers sdram_dst=0x80000000 sdram_src=0x80800000 sdram_map=0x81000000' \
    'BENCH-INFO placement ce_blend=0x300084fe main_stack=0x80002f60' \
    'BENCH-INFO abi_check_blend=1' \
    'CLOCK m7_root_hz=1000000000 sys_clock_hw_cycles_per_sec=999000000 SystemCoreClock=528000000 (unused)' \
    'CLOCK ns_from=m7_root hz=1000000000' \
    'CACHE dcache=on icache=on ccr=0x00070200 (board default, not changed by the app)' \
    'DWT lsr=0x00000000 unlocked=0 ctrl=0x40000001 count_check_cycles=4012 read_overhead_cycles=1' \
    'BENCH-INFO at=header uptime_ms=45012' \
    'PRECOMPOSE-BENCH v1 date=@DATE@ soc=nxp,mimxrt1176 output=1920x1080 format=XR24 iterations=20' \
    'CASE-MEM case=64x64-opaque-blend dst=SDRAM src=SDRAM map=none dst_surface=1920x1080 at=928,508' \
    'CASE-CHECK case=64x64-opaque-blend ok opaque copy first=0xffff0000 last_row=0xffff0000' \
    'CASE-CYCLES case=64x64-opaque-blend covered=4096 min=8192 median=10240 max=12288' \
    'BENCH case=64x64-opaque-blend dst=64x64 src=64x64 covered=4096 path=blend ns_min=8192 ns_median=10240 ns_max=12288' \
    'CASE-MEM case=64x64-opaque-blend.dtcm dst=DTCM src=DTCM map=none dst_surface=64x64 at=0,0' \
    'CASE-CHECK case=64x64-opaque-blend.dtcm ok opaque copy first=0xffff0000 last_row=0xffff0000' \
    'CASE-CYCLES case=64x64-opaque-blend.dtcm covered=4096 min=4096 median=4096 max=4096' \
    'xx@@BENCH case=64x64-opaque-blend.dtcm dst=64x64 src=64x64 covered=4096 path=blend ns_min=4096 ns_median=4096 ns_max=4096' \
    'CASE-MEM case=64x64-premul25-blend.ocram dst=OCRAM src=OCRAM map=OCRAM dst_surface=64x64 at=0,0' \
    'CASE-CHECK case=64x64-premul25-blend.ocram ok top quarter blended, last row untouched first=0xff40 last_row=0xff002080' \
    'CASE-CYCLES case=64x64-premul25-blend.ocram covered=1024 min=17000000 median=20000000 max=21000000' \
    'BENCH case=64x64-premul25-blend.ocram dst=64x64 src=64x64 covered=1024 path=blend ns_min=17000000 ns_median=20000000 ns_max=21000000' \
    'CASE-MEM case=64x64-opaque-blend+sync dst=SDRAM src=SDRAM map=none dst_surface=1920x1080 at=928,508' \
    'CASE-SYNC case=64x64-opaque-blend+sync clean=dst rows=64 row_bytes=256 calls=64 start=after_untimed_ce_blend src_invalidate=none' \
    'CASE-CHECK case=64x64-opaque-blend+sync ok opaque copy first=0xffff0000 last_row=0xffff0000' \
    'CASE-CYCLES case=64x64-opaque-blend+sync covered=4096 min=12000 median=12800 max=13000' \
    '[00:00:02.000,000] <inf> blend_bench: BENCH case=64x64-opaque-blend+sync dst=64x64 src=64x64 covered=4096 path=blend+sync ns_min=12000 ns_median=12800 ns_max=13000' \
    'CASE-MEM case=64x64-premul25-blend+sync.ocram dst=OCRAM src=OCRAM map=OCRAM dst_surface=64x64 at=0,0' \
    '[00:00:03.000,000] <inf> blend_bench: CASE-CHECK case=64x64-premul25-blend+sync.ocram ok top quarter blended' \
    'CASE-CYCLES case=64x64-premul25-blend+sync.ocram covered=1024 min=20000000 median=21000000 max=22000000' \
    'BENCH case=64x64-premul25-blend+sync.ocram dst=64x64 src=64x64 covered=1024 path=blend+sync ns_min=20000000 ns_median=21000000 ns_max=22000000' \
    'BENCH-INFO at=end uptime_ms=47012' \
    'BENCH-END cases=5' \
    'BENCH-DONE status=ok errors=0' \
    > "$work/good.txt"

run() { python3 -I "$report" "$@" > "$work/out" 2> "$work/err"; rc=$?; }
has() { grep -F -x -q -- "$1" "$work/out" && ok "$2" || bad "$2: missing line: $1"; }

run "$work/good.txt"
[ $rc -eq 0 ] && ok "good log exits 0" || bad "good log rc $rc: $(cat "$work/err")"
has '| board target | `mimxrt1170_evk@B/mimxrt1176/cm7` |' "board target"
has '| output | 1920x1080 XR24 |' "output"
has '| iterations per case | 20 |' "iterations"
has '| core clock used for ns | 1000000000 Hz, from m7_root |' "clock and source"
has '| cache | D-cache on, I-cache on, CCR 0x00070200 |' "cache state"
has '| DWT check | counts: 4012 cycles over the check loop, read overhead 1 cycles, CTRL 0x40000001, LSR 0x00000000, unlocked 0 |' "DWT check"
has '| 64x64-opaque-blend | 64x64 | SDRAM | SDRAM | none | 4096 | blend | 10240 | 2.50 | 2.50 | 40.0 % |' "case row"
has '| 64x64-opaque-blend.dtcm | 64x64 | DTCM | DTCM | none | 4096 | blend | 4096 | 1.00 | 1.00 | 0.0 % |' "noise stripped"
has '| 64x64-premul25-blend+sync.ocram | 64x64 | OCRAM | OCRAM | OCRAM | 1024 | blend+sync | 21000000 | 20507.81 | 20507.81 | 9.5 % |' "OCRAM sync row"
has '| 64x64-opaque-blend | 64x64-opaque-blend+sync | 10240 | 12800 | 2560 | 25.0 % |' "SDRAM pair"
has '| 64x64-premul25-blend.ocram | 64x64-premul25-blend+sync.ocram | 20000000 | 21000000 | 1000000 | 5.0 % |' "OCRAM pair"
has 'Cases without a partner: 64x64-opaque-blend.dtcm (blend).' "unpaired DTCM case"
grep -q 'latch' "$work/out" && bad "frame table without --frame-ms" || ok "no frame table without --frame-ms"

run --frame-ms 20 --frame-ms 16.667 "$work/good.txt"
[ $rc -eq 0 ] && ok "--frame-ms exits 0" || bad "--frame-ms rc $rc: $(cat "$work/err")"
has 'Table: median below the frame period? Every yes/no is inferred: blend time only, not a latch verdict.' "latch label"
has '| case | path | median ns/frame | below 20 ms (inferred) | below 16.667 ms (inferred) |' "period columns"
has '| 64x64-opaque-blend | blend | 10240 | yes | yes |' "below both"
has '| 64x64-premul25-blend.ocram | blend | 20000000 | no | no |' "equal to the period is not below"

# A digit lost on the console, where the log says the value twice.
# lost SED_EXPRESSION REASON NAME
lost() {
    tr -d '\r' < "$work/good.txt" | sed -e "$1" > "$work/lost.txt"
    run "$work/lost.txt"
    if [ $rc -eq 1 ] && [ ! -s "$work/out" ] && grep -F -q -- "$2" "$work/err"; then
        ok "$3 refused"
    else
        bad "$3: rc $rc: $(cat "$work/err")"
    fi
}
lost '/^BENCH case=64x64-opaque-blend /s/ns_median=10240/ns_median=1024/; /^BENCH case=64x64-opaque-blend /s/ns_min=8192/ns_min=819/' \
    'does not follow from the CASE-CYCLES' "digit lost from ns"
lost 's/^CLOCK ns_from=m7_root hz=1000000000/CLOCK ns_from=m7_root hz=100000000/' \
    'differs from the clock read' "digit lost from the clock"
lost '/^BENCH case=64x64-opaque-blend /s/src=64x64/src=4x64/' 'dst and src differ' \
    "digit lost from src"
lost '/^PRECOMPOSE-BENCH/s/output=1920x1080/output=1920x108/' 'output or iterations differ' \
    "digit lost from the output size"

# The same log goes through the acceptance check.
sh "$extract" "$work/good.txt" 2026-12-29T00:00:00Z > "$work/bench.log" \
    && python3 -I "$summary" "$work/bench.log" > /dev/null \
    && ok "extract.sh and the summary accept the good log" || bad "acceptance check"

# Pairing by the names of the summary README (full-blend / full-blend-sync),
# and a blend+sync case whose blend case has another covered count.
sed -e 's/64x64-opaque-blend+sync/64x64-opaque-blend-sync/g' \
    -e '/64x64-premul25-blend+sync.ocram/s/covered=1024/covered=1000/' \
    "$work/good.txt" > "$work/names.txt"
run "$work/names.txt"
has '| 64x64-opaque-blend | 64x64-opaque-blend-sync | 10240 | 12800 | 2560 | 25.0 % |' "-sync name paired"
has 'Cases without a partner: 64x64-opaque-blend.dtcm (blend), 64x64-premul25-blend.ocram (blend), 64x64-premul25-blend+sync.ocram (blend+sync).' "mismatched pair not paired"

# Only path=blend: no pair.
sed -e '/blend+sync/d' -e 's/BENCH-END cases=5/BENCH-END cases=3/' "$work/good.txt" > "$work/blendonly.txt"
run "$work/blendonly.txt"
[ $rc -eq 0 ] && ok "blend-only log exits 0" || bad "blend-only rc $rc: $(cat "$work/err")"
has 'No blend / blend+sync pair in this log.' "blend-only note"

# refused SED_EXPRESSION REASON NAME
refused() {
    sed -e "$1" "$work/good.txt" > "$work/bad.txt"
    run "$work/bad.txt"
    if [ $rc -eq 1 ] && [ ! -s "$work/out" ] && grep -F -q -- "$2" "$work/err"; then
        ok "$3 refused"
    else
        bad "$3: rc $rc: $(cat "$work/err")"
    fi
}
refused '/BENCH-DONE/d' "no 'BENCH-DONE status=ok': the run did not finish" "missing BENCH-DONE"
refused 's/BENCH-DONE status=ok errors=0/BENCH-ERROR case=x synthetic error\nBENCH-DONE status=fail errors=1/' \
    'BENCH-ERROR case=x synthetic error' "status=fail"
refused 's/CASE-CHECK case=64x64-opaque-blend ok/CASE-CHECK case=64x64-opaque-blend fail/' \
    'CASE-CHECK failed: 64x64-opaque-blend' "failed CASE-CHECK"
refused '/CASE-MEM case=64x64-opaque-blend /d' \
    'case 64x64-opaque-blend has no CASE-MEM' "BENCH without CASE-MEM"
refused 's/BENCH-END cases=5/BENCH-END cases=4/' 'BENCH-END cases=4 but 5 BENCH lines' "BENCH-END count"
refused '/BENCH-END/d' 'missing BENCH-END' "missing BENCH-END"
refused '/CASE-CHECK case=64x64-opaque-blend /d' 'has no CASE-CHECK' "BENCH without CASE-CHECK"
refused '/CASE-CYCLES case=64x64-opaque-blend /d' 'has no CASE-CYCLES' "BENCH without CASE-CYCLES"
# A counter that stopped: 0 cycles, which the app once printed as 1 ns.
refused '/ case=64x64-opaque-blend /{s/ min=8192/ min=0/;s/ns_min=8192/ns_min=1/;}' \
    'case 64x64-opaque-blend: minimum of 0 cycles' "minimum of 0 cycles"
refused '/^BENCH case=64x64-opaque-blend /s/ns_min=8192/ns_min=0/' \
    'case 64x64-opaque-blend needs 0 < ns_min' "ns_min=0"
refused '/^DWT /d' 'missing DWT line' "missing DWT line"
refused 's/ns_median=10240/ns_median=1x/' 'malformed line' "garbled BENCH line"
refused '/^PRECOMPOSE-BENCH/p' 'second header' "two runs in one log"

# tcm-bench logs. MADE UP: the lines are the printk formats of the app's
# src/main.c, read from it here and filled with invented values. Not a board
# run, not an emulated run.
python3 -I - "$here/../tests/board/rt1170_tcm_bench/src/main.c" "$work" <<'PY' || bad "tcm log generation"
import re
import sys

source, work = sys.argv[1:]
# "%" PRId64 "..." is one format: join it, also across a line end.
text = re.sub(r'"\s*PRI[du]64\s*"', "d", open(source).read())
formats = [
    "".join(re.findall(r'"((?:[^"\\]|\\.)*)"', m)).replace("\\n", "").replace("%p", "0x%08x")
    for m in re.findall(r'printk\(\s*((?:"(?:[^"\\]|\\.)*"\s*)+)', text)
]


def line(start, *values):
    found = [f for f in formats if f.startswith(start)]
    assert len(found) == 1, (start, found)
    return found[0] % values


# 1 GHz, so that ns equal cycles: the script checks one against the other.
for code, region, hz in (("flash", "FLASH", 1000000000), ("itcm", "ITCM", 1000000000)):
    out = [
        "SYNTHETIC console log: invented numbers, not a board run",
        line("BENCH-INFO app=", "mimxrt1170_evk@B/mimxrt1176/cm7", 720, 1280, 20, 16, code),
        line("CLOCK m7_root_hz=", hz, hz, 528000000),
        line("CLOCK ns_from=m7_root", hz),
        line("CACHE ", "on", "on", 0x70200),
        line("DWT lsr=", 0, 0, 0x40000001, 4012, 1),
        line("PRECOMPOSE-BENCH v1 ", 720, 1280, 20),
    ]
    count = 0
    for kind in ("opaque", "premul100"):
        for stack in ("SDRAM", "DTCM"):
            for src, reads, calls in (("sdram", "SDRAM", 1), ("dtcm-copy16", "DTCM", 40)):
                name = "360x640-%s-blend.code-%s.stack-%s.src-%s" % (
                    kind, code, stack.lower(), src)
                count += 1
                median = 230400 * (count + 1)
                out += [
                    line("CASE-MEM ", name, region, stack, "SDRAM", "SDRAM", reads,
                         "none" if kind == "opaque" else "SDRAM", calls, 720, 1280, 180, 320),
                    line("CASE-CHECK case=%s ok", name, 0x20000f00),
                    line("CASE-CYCLES ", name, 230400, median, median, median),
                    line("BENCH case=", name, 360, 640, 360, 640, 230400,
                         median, median, median),
                ]
    out += [line("BENCH-END ", count), line("BENCH-DONE status=%s", "ok", 0)]
    with open("%s/tcm-%s.txt" % (work, code), "w", newline="") as f:
        f.write("\r\n".join(out) + "\r\n")
PY

head='| case | overlay | code | stack | dst mem | src mem | blend_reads | map mem | covered px | path | median ns/frame | ns/covered px | cycles/covered px | spread |'
for code in flash itcm; do
    region=$(echo $code | tr a-z A-Z)
    run --frame-ms 16.667 "$work/tcm-$code.txt"
    [ $rc -eq 0 ] && ok "tcm $code log exits 0" || bad "tcm $code rc $rc: $(cat "$work/err")"
    has 'Table: RT1170 tcm-bench run facts, from the console log.' "tcm $code title"
    has '| core clock used for ns | 1000000000 Hz, from m7_root |' "tcm $code clock"
    has '| cache | D-cache on, I-cache on, CCR 0x00070200 |' "tcm $code cache"
    has '| DWT check | counts: 4012 cycles over the check loop, read overhead 1 cycles, CTRL 0x40000001, LSR 0x00000000, unlocked 0 |' "tcm $code DWT"
    has "$head" "tcm $code columns"
    has "| 360x640-opaque-blend.code-$code.stack-sdram.src-sdram | 360x640 | $region | SDRAM | SDRAM | SDRAM | SDRAM | none | 230400 | blend | 460800 | 2.00 | 2.00 | 0.0 % |" "tcm $code direct row"
    has "| 360x640-premul100-blend.code-$code.stack-dtcm.src-dtcm-copy16 | 360x640 | $region | DTCM | SDRAM | SDRAM | DTCM | SDRAM | 230400 | blend | 2073600 | 9.00 | 9.00 | 0.0 % |" "tcm $code copy row"
    [ "$(grep -c '^| 360x640-.*| 230400 |' "$work/out")" -eq 8 ] && ok "tcm $code 8 case rows" || bad "tcm $code case rows"
    has 'No blend / blend+sync pair in this log.' "tcm $code no pair"
done

# Each app's CASE-MEM form only, and importers of the script still refuse tcm.
sed 's/ blend_reads=[A-Z]*//' "$work/tcm-flash.txt" > "$work/bad.txt"
run "$work/bad.txt"
[ $rc -eq 1 ] && [ ! -s "$work/out" ] && grep -q 'malformed line' "$work/err" \
    && ok "tcm CASE-MEM without blend_reads refused" || bad "tcm without blend_reads: rc $rc"
refused 's/^CASE-MEM case=64x64-opaque-blend dst=/CASE-MEM case=64x64-opaque-blend code=FLASH stack=SDRAM dst=/' \
    'malformed line' "tcm fields in a blend-bench log"
python3 -I "$here/rt1170-blend-vs-memory.py" "$work/tcm-flash.txt" "$work/good.txt" \
    > "$work/out" 2> "$work/err"
[ $? -eq 1 ] && [ ! -s "$work/out" ] && grep -q 'BENCH-INFO app=rt1170_tcm_bench' "$work/err" \
    && ok "blend-vs-memory still refuses a tcm log" || bad "blend-vs-memory tcm: $(cat "$work/err")"

# Usage and read errors.
exits2() { name=$1; shift; run "$@"; [ $rc -eq 2 ] && [ ! -s "$work/out" ] && ok "$name exits 2" || bad "$name rc $rc"; }
exits2 "no argument"
exits2 "two logs" "$work/good.txt" "$work/good.txt"
exits2 "unknown option" --no-such "$work/good.txt"
exits2 "missing log" "$work/missing.txt"
exits2 "--frame-ms 0" --frame-ms 0 "$work/good.txt"
exits2 "--frame-ms nan" --frame-ms nan "$work/good.txt"
exits2 "--frame-ms text" --frame-ms soon "$work/good.txt"

[ $fail -eq 0 ] && echo "all passed (synthetic logs, not a board run)" || echo "FAILED"
exit $fail
