#!/bin/sh
# Self-test for rt1170-frame-bench-report.py.
# Run: sh scripts/rt1170-frame-bench-report.test.sh
# SYNTHETIC: every console log below is made up (invented numbers, written by
# hand in the app's formats) and says so in its first line. The committed log of
# the emulated app (tests/board/mps2_an500_frame_bench/qemu-run-*.txt) is read
# too. None is a board run and no figure in them is a measurement.
here=$(cd "$(dirname "$0")" && pwd)
report=$here/rt1170-frame-bench-report.py
work=$(mktemp -d "${TMPDIR:-/tmp}/rt1170-frame-report-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# stats CMIN CMED CMAX: at 1 GHz, so that ns equal cycles.
stats() { echo "cycles_min=$1 cycles_median=$2 cycles_max=$3 ns_min=$1 ns_median=$2 ns_max=$3"; }

# CR LF, a boot banner, a Zephyr log prefix, serial noise, a span name the app
# does not have. The span medians of the first case do not add up to its frame.
printf '%s\r\n' \
    'SYNTHETIC console log: invented numbers, not a board run' \
    '*** Booting Zephyr OS build v4.5.0 ***' \
    'FRAME-INFO app=rt1170_frame_bench board=mimxrt1170_evk@B/mimxrt1176/cm7 iterations=50 warmup=2' \
    'FRAME-INFO buffers dst0=0x80000000 dst1=0x80384000 overlay=0x80708000 map=0x807e9000 ranges=0x20000000' \
    'FRAME-INFO placement ce_present_multi=0x30001000 ce_blend=0x30002000 engine=0x80800000 main_stack=0x80002f60' \
    'FRAME-INFO abi_check=1' \
    'CLOCK m7_root_hz=1000000000 sys_clock_hw_cycles_per_sec=999000000 SystemCoreClock=528000000 (unused)' \
    'CLOCK ns_from=m7_root hz=1000000000' \
    'CACHE dcache=on icache=on ccr=0x00070200 (board default, not changed by the app)' \
    'DWT lsr=0x00000000 unlocked=0 ctrl=0x40000001 count_check_cycles=4012 read_overhead_cycles=1' \
    'FRAME-INFO at=header uptime_ms=45012' \
    'FRAME-BENCH v1 soc=nxp,mimxrt1176 output=720x1280 iterations=50' \
    'FRAME-SCENE case=64x64-opaque output=720x1280 overlay=64x64 at=328,608 blend=opaque' \
    'FRAME-CHECK case=64x64-opaque ok inside=4096 inside_bad=0 outside=917504 outside_bad=0' \
    "FRAME-CASE case=64x64-opaque $(stats 900 1000 1500)" \
    "xx@@FRAME-SPAN case=64x64-opaque span=draw $(stats 600 750 800)" \
    "[00:00:45.100,000] <inf> x: FRAME-SPAN case=64x64-opaque span=brand_new_span $(stats 100 125 130)" \
    "FRAME-SPAN case=64x64-opaque span=before_blend $(stats 5 6 7)" \
    "FRAME-SPAN case=64x64-opaque span=blend $(stats 40 50 60)" \
    "FRAME-SPAN case=64x64-opaque span=clean $(stats 8 9 10)" \
    "FRAME-SPAN case=64x64-opaque span=after_blend $(stats 2 3 4)" \
    "FRAME-SPAN case=64x64-opaque span=rest $(stats 10 20 30)" \
    'FRAME-SCENE case=no-overlay+draw_clean output=720x1280 overlay=0x0 at=0,0 blend=none' \
    'FRAME-CHECK case=no-overlay+draw_clean ok inside=0 inside_bad=0 outside=921600 outside_bad=0' \
    "FRAME-CASE case=no-overlay+draw_clean $(stats 1800 2000 2500)" \
    "FRAME-SPAN case=no-overlay+draw_clean span=draw $(stats 1400 1500 1600)" \
    "FRAME-SPAN case=no-overlay+draw_clean span=draw_clean $(stats 100 110 120)" \
    "FRAME-SPAN case=no-overlay+draw_clean span=engine $(stats 300 340 400)" \
    "FRAME-SPAN case=no-overlay+draw_clean span=rest $(stats 30 40 50)" \
    'FRAME-INFO at=end uptime_ms=47012 main_stack_size=24576 main_stack_unused=9272' \
    'FRAME-DONE status=ok cases=2 errors=0' \
    > "$work/frame.txt"

run() { python3 -I "$report" --date 2026-12-30 "$@" > "$work/out" 2> "$work/err"; rc=$?; }
has() { grep -F -x -q -- "$1" "$work/out" && ok "$2" || bad "$2: missing line: $1"; }
good() { [ $rc -eq 0 ] && ok "$1 exits 0" || bad "$1 rc $rc: $(cat "$work/err")"; }

run "$work/frame.txt"
good "good log"
has '| frame.txt | mimxrt1170_evk@B/mimxrt1176/cm7 | 50 | 1000000000 Hz, from m7_root | 2 |' "run facts"
has '| 64x64-opaque | - | 900 | 1000 | 1500 | - |' "whole frame"
has '| 64x64-opaque | draw | - | 750 | - | 75.0 % |' "span, noise before it stripped"
has '| 64x64-opaque | brand_new_span | - | 125 | - | 12.5 % |' "unknown span, log prefix stripped"
has '| no-overlay+draw_clean | engine | - | 340 | - | 17.0 % |' "share of its own case"
has 'Medians of the spans need not add up to the median frame.' "note under the table"
grep -q '2026-12-30' "$work/out" && ok "date in caption" || bad "date in caption"
grep -q 'spread of the medians' "$work/out" && bad "spread with one log" || ok "no spread with one log"

sed 's/median=1000 /median=1100 /g' "$work/frame.txt" > "$work/frame2.txt"
run "$work/frame.txt" "$work/frame2.txt" "$work/frame.txt"
good "several logs"
has '| 64x64-opaque | - | 3 | 1000 | 1100 | 100 | 10.0 % |' "frame spread"
has '| 64x64-opaque | brand_new_span | 3 | 125 | 125 | 0 | 0.0 % |' "span spread"
has '| 64x64-opaque | draw | - | 750 | - | 68.2 % |' "share uses its own log's median frame"

# Noise: NUL bytes inside lines, non-UTF-8 bytes on their own and before a
# keyword, unrelated lines, ANSI colour around a line, bare CR line ends.
{
    printf '\377\376\000\000 garbage \200\n'
    awk '{ sub(/\r$/, ""); if (/FRAME-CASE/) printf "\377\200"; print }' "$work/frame.txt" \
        | sed 's/ cases=2/ cas\x00es=2/; s/^FRAME-BENCH.*/\x1b[0m&\x1b[0m\x00/' | tr '\n' '\r'
    printf 'unrelated line\n'
} > "$work/noise.txt"
run "$work/frame.txt"
sed 's/frame\.txt/X/' "$work/out" > "$work/want"
run "$work/noise.txt"
good "noisy log"
sed 's/noise\.txt/X/' "$work/out" > "$work/got"
cmp -s "$work/want" "$work/got" && ok "noise changes no figure" || bad "noise changed the tables"

# refused SED_EXPRESSION REASON NAME
refused() {
    tr -d '\r' < "$work/frame.txt" | sed -e "$1" > "$work/bad.txt"
    run "$work/bad.txt"
    if [ $rc -eq 1 ] && [ ! -s "$work/out" ] && grep -F -q -- "$2" "$work/err"; then
        ok "$3 refused"
    else
        bad "$3: rc $rc: $(cat "$work/err")"
    fi
}
refused '/FRAME-DONE/,$d' 'no FRAME-DONE line' "cut log"
refused 's/DONE status=ok/DONE status=fail/' 'status=fail, not ok' "status=fail"
refused 's/ cases=2/ cases=3/' 'cases=3 but 2 case lines' "wrong case count"
refused 's/^FRAME-DONE/FRAME-ERROR synthetic\n&/' 'FRAME-ERROR synthetic' "FRAME-ERROR"
refused '/CHECK case=64x64/s/ ok / fail /' 'failed FRAME-CHECK' "failed check"
refused '/CHECK case=64x64/d' 'no FRAME-CHECK line' "missing check"
refused '/^FRAME-CASE case=64x64/s/cycles_min=900/cycles_min=0/' '64x64-opaque: minimum of 0' \
    "zero case minimum"
refused '/span=rest/s/cycles_min=10/cycles_min=0/' 'span rest: minimum of 0' "zero span minimum"
refused '/span=rest/s/ns_min=10/ns_min=0/' 'span rest: minimum of 0' "zero ns minimum"
refused '/^FRAME-BENCH/d' 'no FRAME-BENCH v1 header' "no header"
refused '/^FRAME-BENCH/p' 'second FRAME-BENCH' "two runs"
refused '/^FRAME-CASE case=64x64/d; s/cases=2/cases=1/' 'has no FRAME-CASE' "span without case"
refused '/SPAN case=no-overlay/d' 'no-overlay+draw_clean: no FRAME-SPAN line for span draw, draw_clean, engine, rest' \
    "case without spans"
refused 's/ns_max=30$/ns_max=30x/' 'malformed line' "garbled line"
refused 's/ns_median=20 /ns_median=40 /' 'min <= median <= max' "median above max"
# A lost line or digit.
refused '/^CLOCK ns_from=/d' 'no CLOCK ns_from= line' "lost CLOCK line"
refused 's/hz=1000000000$/hz=100000000/' 'do not agree at 100000000 Hz' "digit lost from the clock"
refused '/^FRAME-CASE case=64x64/s/ns_median=1000 /ns_median=100 /; /^FRAME-CASE case=64x64/s/ns_min=900 /ns_min=90 /' \
    '64x64-opaque: ns and cycles do not agree' "digit lost from ns"
refused '/^FRAME-INFO app=/s/iterations=50/iterations=5/' 'iterations differ' \
    "digit lost from iterations"

# One span line lost or doubled, the case keeping its others. The lost one may
# be the first, a middle or the last of its case.
refused '/SPAN case=64x64-opaque span=draw /d' \
    'case 64x64-opaque: no FRAME-SPAN line for span draw ' "lost first span"
refused '/SPAN case=64x64-opaque span=blend /d' \
    'case 64x64-opaque: no FRAME-SPAN line for span blend ' "lost middle span"
refused '/SPAN case=no-overlay+draw_clean span=rest /d' \
    'case no-overlay+draw_clean: no FRAME-SPAN line for span rest ' "lost last span"
refused '/SPAN case=no-overlay+draw_clean span=draw_clean /d' \
    'case no-overlay+draw_clean: no FRAME-SPAN line for span draw_clean ' "lost draw_clean span"
refused '/SPAN case=64x64-opaque span=clean /s/FRAME-SPAN/FRAME-SPN/' \
    'case 64x64-opaque: no FRAME-SPAN line for span clean ' "garbled keyword"
refused '/SPAN case=64x64-opaque span=blend /p' \
    'second FRAME-SPAN blend of case 64x64-opaque' "doubled span"
refused 's/case=64x64-opaque/case=65x65-opaque/' \
    "case 65x65-opaque is not one of the app's" "unknown case"

# SPANS_OF_CASE against cases[], span_name[] and span_used() of the app.
if python3 -I - "$report" "$here/../tests/board/rt1170_frame_bench/src/main.c" <<'PY'
import importlib.util
import re
import sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("report", sys.argv[1])
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
with open(sys.argv[2]) as f:
    src = f.read()


def block(pattern, what):
    found = re.search(pattern, src, re.S)
    if not found:
        sys.exit("main.c: cannot find " + what)
    return found.group(1)


body = block(r"\bcases\[\] = \{(.*?)\n\};", "cases[]")
cases = re.findall(r'\{"([^"]+)", (\w+), \w+, \w+, (true|false)\}', body)
if not cases or len(cases) != body.count("{"):
    sys.exit("main.c: an entry of cases[] was not understood")
names = re.findall(r'"([^"]*)"', block(r"\bspan_name\[SPANS\] = \{(.*?)\};", "span_name[]"))
enum = re.findall(r"\bSPAN_(\w+)", block(r"\benum span \{(.*?)\n\};", "enum span"))
if names != [e.lower() for e in enum]:
    sys.exit("main.c: span_name[] does not follow enum span")

# span_used(): groups of labels, each with the one expression it returns.
used = block(r"\bbool span_used\([^)]*\)\n\{(.*?)\n\}", "span_used()")
RETURNS = {"true": lambda w, clean: True,
           "fc->draw_clean": lambda w, clean: clean,
           "fc->w == 0": lambda w, clean: w == "0",
           "fc->w != 0": lambda w, clean: w != "0"}
rules, default = {}, None
group = r"((?:\s*(?:case SPAN_\w+|default):)+)\s*return ([^;]+);"
for labels, expr in re.findall(group, used):
    if expr not in RETURNS:
        sys.exit("main.c: span_used() returns something new: " + expr)
    for label in re.findall(r"SPAN_(\w+)", labels):
        rules[label.lower()] = RETURNS[expr]
    if "default" in labels:
        default = RETURNS[expr]
rest = re.sub(group, "", used)
if default is None or " ".join(rest.split()) != "switch (s) { }":
    sys.exit("main.c: span_used() was not understood")

app = {name: [s for s in names if rules.get(s, default)(w, clean == "true")]
       for name, w, clean in cases}
table = {name: list(spans) for name, spans in report.SPANS_OF_CASE.items()}
if app != table:
    for name in sorted(set(app) | set(table)):
        if app.get(name) != table.get(name):
            print("case %s: app %s, script %s" % (name, app.get(name), table.get(name)))
    sys.exit(1)
PY
then ok "span table matches the app's source"
else bad "span table differs from the app's source"
fi

# The lines of a failed counter check: refused, and quoted.
for line in 'span=blend has a sample of 0 cycles, counter enabled: DEMCR=0x01000000 CTRL=0x40000001' \
    'span=- cycle counter disabled: DEMCR=0x00000000 CTRL=0x40000000 min=5'; do
    refused "s|^FRAME-DONE|FRAME-ERROR case=64x64-opaque $line\n&|" \
        "FRAME-ERROR case=64x64-opaque $line" "counter check line (${line%% *})"
done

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
run "$work/frame.txt" "$work/frame2.txt"
titles "RT1170 titles" 'RT1170 frame-bench'
has 'Table: RT1170 frame-bench run facts, run of 2026-12-30 (date given by the caller; the logs carry none).' \
    "RT1170 facts title, whole line"
has "Table: RT1170 frame-bench time per case, 2026-12-30, log frame.txt. span - is the whole frame. share = the span's median in percent of the case's median frame." \
    "RT1170 case title, whole line"
has 'Table: RT1170 frame-bench spread of the medians over 2 logs, 2026-12-30. span - is the whole frame. spread = highest - lowest median; % is of the lowest.' \
    "RT1170 spread title, whole line"

run "$(ls "$here/../tests/board/mps2_an500_frame_bench/"qemu-run-*.txt)"
titles "committed emulated log" 'frame-bench (not an RT1170 run: board mps2/an500)'
sed 's/board=mimxrt1170_evk[^ ]*/board=mps2\/an500/; s/soc=nxp,mimxrt1176/soc=an500/' \
    "$work/frame.txt" > "$work/emu.txt"
run "$work/emu.txt"
titles "synthetic emulated log" 'frame-bench (not an RT1170 run: board mps2/an500)'
run "$work/frame.txt" "$work/emu.txt"
good "RT1170 and emulated logs together"
has 'Table: frame-bench (not every log is an RT1170 run: board mps2/an500) run facts, run of 2026-12-30 (date given by the caller; the logs carry none).' \
    "mixed logs, title over all"
has "Table: RT1170 frame-bench time per case, 2026-12-30, log frame.txt. span - is the whole frame. share = the span's median in percent of the case's median frame." \
    "mixed logs, RT1170 log keeps its title"
has "Table: frame-bench (not an RT1170 run: board mps2/an500) time per case, 2026-12-30, log emu.txt. span - is the whole frame. share = the span's median in percent of the case's median frame." \
    "mixed logs, emulated log's title"
grep -v '^FRAME-INFO app=' "$work/frame.txt" > "$work/noboard.txt"
run "$work/noboard.txt"
titles "log without a board" 'frame-bench (board not in the log)'

# A bad second log: nothing on stdout.
head -n 16 "$work/frame.txt" > "$work/cut.txt"
run "$work/frame.txt" "$work/cut.txt"
[ $rc -eq 1 ] && [ ! -s "$work/out" ] && grep -q 'cut.txt' "$work/err" \
    && ok "bad second log refused" || bad "bad second log rc $rc"

exits2() {
    name=$1; shift
    python3 -I "$report" "$@" > "$work/out" 2> "$work/err"; rc=$?
    [ $rc -eq 2 ] && [ ! -s "$work/out" ] && ok "$name exits 2" || bad "$name rc $rc"
}
exits2 "no --date" "$work/frame.txt"
exits2 "bad date" --date 2026-13-01 "$work/frame.txt"
exits2 "no log" --date 2026-12-30
exits2 "missing log" --date 2026-12-30 "$work/missing.txt"

[ $fail -eq 0 ] && echo "all passed (synthetic logs, not a board run)" || echo "FAILED"
exit $fail
