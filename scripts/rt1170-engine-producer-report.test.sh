#!/bin/sh
# Self-test for rt1170-engine-producer-report.py.
# Run: sh scripts/rt1170-engine-producer-report.test.sh
# SYNTHETIC: every console log below is made up (invented numbers, written by
# hand in the apps' formats) and says so in its first line. The committed logs
# of the emulated apps (tests/board/mps2_an500_*/qemu-run-*.txt) are read too.
# None is a board run and no figure in them is a measurement.
here=$(cd "$(dirname "$0")" && pwd)
report=$here/rt1170-engine-producer-report.py
work=$(mktemp -d "${TMPDIR:-/tmp}/rt1170-ep-report-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# stats CMIN CMED CMAX: at 1 GHz, so that ns equal cycles.
stats() { echo "cycles_min=$1 cycles_median=$2 cycles_max=$3 ns_min=$1 ns_median=$2 ns_max=$3"; }

# engine log: CR LF, a boot banner, a Zephyr log prefix, serial noise.
printf '%s\r\n' \
    'SYNTHETIC console log: invented numbers, not a board run' \
    '*** Booting Zephyr OS build v4.5.0 ***' \
    'ENGINE-INFO app=rt1170_engine_bench board=mimxrt1170_evk@B/mimxrt1176/cm7 iterations=200 warmup=2' \
    'ENGINE-INFO placement ce_present_multi=0x30001000 engine=0x80000000 main_stack=0x80002f60' \
    'ENGINE-INFO abi_check=1' \
    'CLOCK m7_root_hz=1000000000 sys_clock_hw_cycles_per_sec=999000000 SystemCoreClock=528000000 (unused)' \
    'CLOCK ns_from=m7_root hz=1000000000' \
    'CACHE dcache=on icache=on ccr=0x00070200 (board default, not changed by the app)' \
    'DWT lsr=0x00000000 unlocked=0 ctrl=0x40000001 count_check_cycles=4012 read_overhead_cycles=1' \
    'ENGINE-INFO at=header uptime_ms=45012' \
    'ENGINE-BENCH v1 soc=nxp,mimxrt1176 output=720x1280 overlay=360x640 iterations=200' \
    'ENGINE-SCENE scene=composed planes=1 layers=2 compose_mask=0x2 blended=1' \
    "ENGINE-CASE case=composed-validate $(stats 100 110 130)" \
    "xx@@ENGINE-CASE case=composed-present $(stats 400 500 900)" \
    "ENGINE-SPAN case=composed-present span=before_blend $(stats 200 250 300)" \
    "[00:00:45.100,000] <inf> x: ENGINE-SPAN case=composed-present span=rest $(stats 50 60 70)" \
    "ENGINE-SPAN case=composed-present span=blender $(stats 10 11 12)" \
    "ENGINE-SPAN case=composed-present span=blend_to_commit $(stats 20 21 22)" \
    "ENGINE-CASE case=composed-present-cold $(stats 4000 5000 9000)" \
    "ENGINE-SPAN case=composed-present-cold span=before_blend $(stats 2000 2500 3000)" \
    "ENGINE-SPAN case=composed-present-cold span=blender $(stats 100 110 120)" \
    "ENGINE-SPAN case=composed-present-cold span=blend_to_commit $(stats 200 210 220)" \
    "ENGINE-SPAN case=composed-present-cold span=rest $(stats 500 600 700)" \
    'ENGINE-INFO at=end uptime_ms=47012 main_stack_size=24576 main_stack_unused=9368' \
    'ENGINE-DONE status=ok cases=3 errors=0' \
    > "$work/engine.txt"

# producer log: bare CR line ends.
printf '%s\r' \
    'SYNTHETIC console log: invented numbers, not a board run' \
    'PRODUCER-BENCH v1 board=mimxrt1170_evk@B/mimxrt1176/cm7 iterations=20' \
    'PRODUCER-INFO buffers sdram_dst=0x80000000 sdram_src=0x80800000 ocram_dst=0x20240000' \
    'CLOCK m7_root_hz=1000000000 sys_clock_hw_cycles_per_sec=999000000 SystemCoreClock=528000000 (unused)' \
    'CLOCK ns_from=m7_root hz=1000000000' \
    'PRODUCER-INFO at=header uptime_ms=45012' \
    'PRODUCER-CASE case=fill-720x1280-sdram-draw op=fill path=draw size=720x1280 bytes=3686400 dst=SDRAM src=none' \
    'PRODUCER-CHECK case=fill-720x1280-sdram-draw ok sum=0x0000abcd want=0x0000abcd' \
    "PRODUCER-RESULT case=fill-720x1280-sdram-draw $(stats 900000 921600 950000) ns_per_px_median=1.000" \
    'PRODUCER-CASE case=memcpy-256x256-ocram-draw+clean op=memcpy path=draw+clean size=256x256 bytes=262144 dst=OCRAM src=SDRAM' \
    'PRODUCER-CHECK case=memcpy-256x256-ocram-draw+clean ok sum=0x00001234 want=0x00001234' \
    "PRODUCER-RESULT case=memcpy-256x256-ocram-draw+clean $(stats 130000 131072 140000) ns_per_px_median=2.000" \
    'PRODUCER-INFO at=end uptime_ms=46000' \
    'PRODUCER-DONE status=ok cases=2 errors=0' \
    > "$work/producer.txt"

run() { python3 -I "$report" --date 2026-12-30 "$@" > "$work/out" 2> "$work/err"; rc=$?; }
has() { grep -F -x -q -- "$1" "$work/out" && ok "$2" || bad "$2: missing line: $1"; }
good() { [ $rc -eq 0 ] && ok "$1 exits 0" || bad "$1 rc $rc: $(cat "$work/err")"; }

run "$work/engine.txt"
good "engine log"
has '| engine.txt | mimxrt1170_evk@B/mimxrt1176/cm7 | 200 | 1000000000 Hz, from m7_root | 3 |' "engine facts"
has '| engine.txt | 24576 | 9368 |' "stack"
has '| composed-validate | - | 100 | 110 | 130 | 100 | 110 | 130 |' "case row, ns and cycles"
has '| composed-present | - | 400 | 500 | 900 | 400 | 500 | 900 |' "noise before a case stripped"
has '| composed-present | before_blend | 200 | 250 | 300 | 200 | 250 | 300 |' "span row"
has '| composed-present | rest | 50 | 60 | 70 | 50 | 60 | 70 |' "log prefix stripped"
has '| composed-present-cold | - | 4000 | 5000 | 9000 | 4000 | 5000 | 9000 |' "cold case"
grep -q '2026-12-30' "$work/out" && ok "date in caption" || bad "date in caption"
grep -q 'spread of the medians' "$work/out" && bad "spread with one log" || ok "no spread with one log"

run "$work/producer.txt"
good "producer log"
has '| producer.txt | mimxrt1170_evk@B/mimxrt1176/cm7 | 20 | 1000000000 Hz, from m7_root | 2 |' "producer facts"
has '| fill-720x1280-sdram-draw | fill | draw | 720x1280 | SDRAM | none | 900000 | 921600 | 950000 | 1.000 |' "fill row"
has '| memcpy-256x256-ocram-draw+clean | memcpy | draw+clean | 256x256 | OCRAM | SDRAM | 130000 | 131072 | 140000 | 2.000 |' "memcpy row"

sed '/composed-validate/s/median=110 /median=121 /g' "$work/engine.txt" > "$work/engine2.txt"
run "$work/engine.txt" "$work/engine2.txt"
good "two engine logs"
has '| composed-validate | - | 2 | 110 | 121 | 11 | 10.0 % |' "engine spread"
has '| composed-present | rest | 2 | 60 | 60 | 0 | 0.0 % |' "span spread"
tr '\r' '\n' < "$work/producer.txt" | sed 's/median=921600 /median=930000 /g; s/ns_per_px_median=1.000/ns_per_px_median=1.009/' > "$work/producer2.txt"
run "$work/producer.txt" "$work/producer2.txt" "$work/producer.txt"
good "three producer logs"
has '| fill-720x1280-sdram-draw | 3 | 921600 | 930000 | 8400 | 0.9 % |' "producer spread"

# Noise: NUL bytes inside lines, non-UTF-8 bytes on their own and before a
# keyword, unrelated lines, ANSI colour around a line.
{
    printf '\377\376\000\000 garbage \200\n'
    awk '{ sub(/\r$/, ""); if (/ENGINE-CASE/) printf "\377\200"; print }' "$work/engine.txt" \
        | sed 's/ cases=3/ cas\x00es=3/; s/^ENGINE-BENCH.*/\x1b[0m&\x1b[0m\x00/'
    printf 'unrelated line\n'
} > "$work/noise.txt"
run "$work/engine.txt"
grep -v '^|.*engine\.txt' "$work/out" | sed 's/engine\.txt/X/' > "$work/want"
run "$work/noise.txt"
good "noisy log"
grep -v '^|.*noise\.txt' "$work/out" | sed 's/noise\.txt/X/' > "$work/got"
cmp -s "$work/want" "$work/got" && ok "noise changes no figure" || bad "noise changed the tables"

# refused LOG SED_EXPRESSION REASON NAME
refused() {
    tr '\r' '\n' < "$work/$1.txt" | sed -e "$2" > "$work/bad.txt"
    run "$work/bad.txt"
    if [ $rc -eq 1 ] && [ ! -s "$work/out" ] && grep -F -q -- "$3" "$work/err"; then
        ok "$4 refused"
    else
        bad "$4: rc $rc: $(cat "$work/err")"
    fi
}
for app in engine producer; do
    APP=$(echo $app | tr a-z A-Z)
    refused $app '/-DONE/d' 'no DONE line' "$app: cut log"
    refused $app 's/DONE status=ok/DONE status=fail/' 'status=fail, not ok' "$app: status=fail"
    refused $app "s/^$APP-DONE/$APP-ERROR synthetic\\n&/" "$APP-ERROR synthetic" "$app: ERROR line"
    refused $app 's/ cases=[0-9]*/ cases=7/' 'DONE cases=7 but' "$app: wrong case count"
    refused $app 's/cycles_min=[0-9]*/cycles_min=0/' 'minimum of 0 cycles' "$app: zero minimum"
    refused $app "/^$APP-BENCH/d" "no $APP-BENCH v1 header" "$app: no header"
    refused $app "/^$APP-BENCH/p" 'second header' "$app: two runs"
    refused $app 's/ns_max=\([0-9]*\)/ns_max=\1x/' 'malformed line' "$app: garbled line"
done
refused engine '/span=rest/s/cycles_min=50/cycles_min=0/' 'span rest: minimum of 0' "zero span minimum"
refused engine '/at=end/d' 'main stack figures' "missing stack line"
refused engine '/ENGINE-CASE case=composed-present /d; s/cases=3/cases=2/' \
    'has no ENGINE-CASE' "span without case"
# A lost line or digit.
for app in engine producer; do
    refused $app '/^CLOCK ns_from=/d' 'no CLOCK ns_from= line' "$app: lost CLOCK line"
    refused $app 's/hz=1000000000$/hz=100000000/' 'do not agree at 100000000 Hz' \
        "$app: digit lost from the clock"
done
refused engine '/ENGINE-CASE case=composed-validate /s/ns_median=110 /ns_median=11 /; /ENGINE-CASE case=composed-validate /s/ns_min=100 /ns_min=10 /' \
    'composed-validate: ns and cycles do not agree' "engine: digit lost from ns"
refused engine '/composed-present span=blender /d' \
    'case composed-present: no ENGINE-SPAN line for span blender ' "engine: lost span line"
refused engine '/composed-present-cold span=/d' \
    'no ENGINE-SPAN line for span before_blend, blender, blend_to_commit, rest' \
    "engine: case without spans"
refused engine '/ENGINE-INFO app=/s/iterations=200/iterations=20/' 'iterations differ' \
    "engine: digit lost from iterations"
refused producer '/PRODUCER-CASE case=fill/s/size=720x1280/size=72x1280/' \
    'do not match the case name' "producer: digit lost from size"
refused producer 's/ns_per_px_median=1.000/ns_per_px_median=1.00/' 'malformed line' \
    "producer: digit lost from ns/px"
refused producer 's/ns_per_px_median=2.000/ns_per_px_median=2.001/' 'does not follow' \
    "producer: wrong ns/px"
refused producer '/PRODUCER-CHECK case=fill/s/ ok / fail /' 'failed PRODUCER-CHECK' "failed check"
refused producer '/PRODUCER-CHECK case=fill/d' 'no PRODUCER-CHECK' "missing check"
refused producer '/PRODUCER-RESULT case=fill/d; s/cases=2/cases=1/' \
    'no PRODUCER-RESULT' "case without result"

# Titles. An RT1170 log keeps them; another board is named and not called
# RT1170; a log without the app line has no board to name.
# titles NAME SUBJECT: every "Table:" line starts with "Table: SUBJECT ".
titles() {
    if [ $rc -eq 0 ] && grep -q '^Table: ' "$work/out" \
        && ! grep '^Table: ' "$work/out" | awk -v s="Table: $2 " 'index($0, s) != 1' | grep -q .; then
        ok "$1"
    else
        bad "$1: rc $rc, titles: $(grep '^Table: ' "$work/out")"
    fi
}
run "$work/engine.txt" "$work/engine2.txt"
titles "RT1170 engine titles" 'RT1170 engine-bench'
has 'Table: RT1170 engine-bench run facts, run of 2026-12-30 (date given by the caller; the logs carry none).' \
    "RT1170 engine facts title, whole line"
has 'Table: RT1170 engine-bench time per case, 2026-12-30, log engine.txt. span - is the whole call or redraw.' \
    "RT1170 engine case title, whole line"
run "$work/producer.txt" "$work/producer2.txt"
titles "RT1170 producer titles" 'RT1170 producer-bench'
has 'Table: RT1170 producer-bench time per case, 2026-12-30, log producer.txt. ns/px = median ns per pixel, as the app printed it.' \
    "RT1170 producer case title, whole line"

for app in engine producer; do
    emulated=$(ls "$here/../tests/board/mps2_an500_${app}_bench/"qemu-run-*.txt)
    run "$emulated"
    titles "committed emulated $app log" "$app-bench (not an RT1170 run: board mps2/an500)"
    sed 's/board=mimxrt1170_evk[^ ]*/board=mps2\/an500/; s/soc=nxp,mimxrt1176/soc=an500/' \
        "$work/$app.txt" > "$work/emu.txt"
    run "$work/emu.txt"
    titles "synthetic emulated $app log" "$app-bench (not an RT1170 run: board mps2/an500)"
    run "$work/$app.txt" "$work/emu.txt"
    good "$app: RT1170 and emulated logs together"
    has "Table: $app-bench (not every log is an RT1170 run: board mps2/an500) run facts, run of 2026-12-30 (date given by the caller; the logs carry none)." \
        "$app: mixed logs, title over all"
    grep -q "^Table: RT1170 $app-bench time per case, 2026-12-30, log $app.txt\." "$work/out" \
        && grep -q "^Table: $app-bench (not an RT1170 run: board mps2/an500) time per case, 2026-12-30, log emu.txt\." "$work/out" \
        && ok "$app: mixed logs, title per log" || bad "$app: mixed logs, title per log"
done
sed '/ENGINE-INFO app=/d' "$work/engine.txt" > "$work/noboard.txt"
run "$work/noboard.txt"
titles "engine log without a board" 'engine-bench (board not in the log)'

# A bad second log: nothing on stdout. Both apps in one call: refused.
head -n 8 "$work/engine.txt" > "$work/cut.txt"
run "$work/engine.txt" "$work/cut.txt"
[ $rc -eq 1 ] && [ ! -s "$work/out" ] && grep -q 'cut.txt' "$work/err" \
    && ok "bad second log refused" || bad "bad second log rc $rc"
run "$work/engine.txt" "$work/producer.txt"
[ $rc -eq 1 ] && [ ! -s "$work/out" ] && grep -q 'one app per call' "$work/err" \
    && ok "mixed apps refused" || bad "mixed apps rc $rc"

exits2() {
    name=$1; shift
    python3 -I "$report" "$@" > "$work/out" 2> "$work/err"; rc=$?
    [ $rc -eq 2 ] && [ ! -s "$work/out" ] && ok "$name exits 2" || bad "$name rc $rc"
}
exits2 "no --date" "$work/engine.txt"
exits2 "bad date" --date 2026-13-01 "$work/engine.txt"
exits2 "no log" --date 2026-12-30
exits2 "missing log" --date 2026-12-30 "$work/missing.txt"

[ $fail -eq 0 ] && echo "all passed (synthetic logs, not a board run)" || echo "FAILED"
exit $fail
