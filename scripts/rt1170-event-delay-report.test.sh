#!/bin/sh
# Self-test of rt1170-event-delay-report.py. The hand-written logs are
# SYNTHETIC: every number in them is made up. The real inputs are the committed
# logs of EMULATED runs (QEMU, not a board, not an RT1170). For those it also
# checks the app's values against the simulation's true times (EMU-TRUTH lines).
set -u

here=$(cd "$(dirname "$0")" && pwd)
report=$here/rt1170-event-delay-report.py
source_c=$here/../tests/board/rt1170_event_delay/src/main.c
emulated=$here/../tests/board/mps2_an500_event_delay
dir=$(mktemp -d) || exit 1
trap 'rm -rf "$dir"' EXIT

fails=0
fail() {
    echo "FAIL: $*" >&2
    fails=$((fails + 1))
}

# Writes the synthetic logs through the printk formats of the app's source,
# after checking that they are those the report was written for.
cat >"$dir/gen.py" <<'EOF'
import importlib.util
import re
import sys

d, source, report = sys.argv[1:4]
with open(source, encoding="utf-8") as f:
    text = re.sub(r"/\*.*?\*/", "", f.read(), flags=re.S)
found = []
for m in re.finditer(r'\bprintk\(\s*((?:(?:"(?:\\.|[^"\\])*"|PRI[du]64)\s*)+)', text):
    parts = re.findall(r'"((?:\\.|[^"\\])*)"|PRI([du])64', m.group(1))
    found.append("".join(s if not macro else macro for s, macro in parts).replace("\\n", "\n"))

EXPECTED = [
    "EVENT-DELAY-BOOT app=rt1170_event_delay starting display drivers\n",
    "EVENT-DELAY-ERROR ",
    "DWT lsr=0x%08x unlocked=%d ctrl=0x%08x count_check_cycles=%u read_overhead_cycles=%u\n",
    "CLOCK m7_root_hz=%u sys_clock_hw_cycles_per_sec=%u lcdif_root_hz=%u\n",
    "CLOCK ns_from=%s hz=%u\n",
    "CACHE dcache=%s icache=%s ccr=0x%08x (board default, not changed by the app)\n",
    "EVENT-DELAY-INFO display_blanking_off returned %d\n",
    " count=%u cycles_min=%u cycles_median=%u cycles_max=%u ns_min=%u ns_median=%u ns_max=%u\n",
    "EVENT-DELAY-RUN case=%s client=%s background=%s rounds=%u late=%u empty_wakes=%u "
    "inside_poll=%u underflows=%u\n",
    "EVENT-DELAY-CASE case=%s span=frame_interval",
    "EVENT-DELAY-INFO case=%s %s not visible: nothing reads the flag while the blend runs\n",
    "EVENT-DELAY-CASE case=%s span=%s",
    "EVENT-DELAY-DONE status=%s cases=%u errors=%u\n",
    "EVENT-DELAY v1 board=%s output=%ux%u overlay=%ux%u frames=%u warmup=%u\n",
    "EVENT-DELAY-POLL period_us=%u ticks=%u tick_hz=%u period_ns=%u\n",
    "EVENT-DELAY-INFO at=start uptime_ms=%d\n",
    "EVENT-DELAY-INFO at=end uptime_ms=%d main_stack_size=%d main_stack_unused=%zu\n",
]
if found != EXPECTED:
    for fmt in EXPECTED:
        if fmt not in found:
            print("not in src/main.c any more: %r" % fmt, file=sys.stderr)
    for fmt in found:
        if fmt not in EXPECTED:
            print("new in src/main.c: %r" % fmt, file=sys.stderr)
    sys.exit("the printk formats of src/main.c are not those the report reads")
flat = " ".join(text.split()) + " "
for needed in ("#define WARMUP 4 ", "#define RING 16u ",
               "return ((uint64_t)c * 1000000000ull + core_hz / 2u) / core_hz;"):
    if needed not in flat:
        sys.exit("src/main.c no longer has: " + needed)

(BOOT, ERROR, DWT, ROOTS, CLOCK, CACHE, BLANK, STATS, RUN, INTERVAL, NOTVIS, CASE, DONE, HEADER,
 POLL, START, END) = found
HZ = 996000000
FRAME = 16035 * 996  # cycles


def stats(lo, mid, hi):
    ns = [(c * 10**9 + HZ // 2) // HZ for c in (lo, mid, hi)]
    return STATS % ((600, lo, mid, hi) + tuple(ns))


def make(board="mimxrt1170_evk@B/mimxrt1176/cm7", underflows=0, late=0, inside=0, blanking=False,
         period=1000):
    """A whole synthetic run."""
    out = ["SYNTHETIC LOG made by rt1170-event-delay-report.test.sh: no board, no measurement",
           BOOT,
           HEADER % (board, 720, 1280, 360, 640, 600, 4),
           ROOTS % (HZ, HZ, 58666666),
           CLOCK % ("m7_root", HZ),
           CACHE % ("on", "on", 0x00070200),
           DWT % (3, 1, 0x40000001, 9000, 1),
           POLL % (period, period // 100, 10000, period * 1000),
           START % 45000]
    if blanking:
        out.append(BLANK % -88)
    for case, client, background in (("woken", "semaphore", "flag-reads"),
                                     ("poll", "timer", "flag-reads"),
                                     ("woken-blend", "semaphore", "blend")):
        poll = case == "poll"
        out.append(RUN % (case, client, background, 40 if background == "blend" else 9999999,
                          late, 9000 if poll else 0, inside if poll else 0, underflows))
        out.append(INTERVAL % case + stats(FRAME - 200, FRAME, FRAME + 200))
        if background == "blend":
            out.append(NOTVIS % (case, "event_to_handler_at_most"))
        else:
            out.append(CASE % (case, "event_to_handler_at_most") + stats(700, 800, 900))
        mid, hi = (500000, 990000) if poll else (1010, 1020)
        hi += late * FRAME
        out.append(CASE % (case, "handler_to_thread") +
                   stats(0 if inside and poll else 1000, mid, hi))
        out.append(CASE % (case, "thread_to_engine") + stats(2000, 2010, 2040))
        out.append(CASE % (case, "handler_to_engine") + stats(2010 if inside and poll else 3010, mid + 2010, hi + 2030))
    out.append((END % (45000 + 29100, 24576, 9000)) if "%zu" not in END else
               END.replace("%zu", "%d") % (45000 + 29100, 24576, 9000))
    out.append(DONE % ("ok", 3, 0))
    return [s.rstrip("\n") for s in out]


def write(name, lines, end="\r\n"):
    with open("%s/synthetic-%s.log" % (d, name), "wb") as f:
        f.write((end.join(lines) + end).encode("latin-1"))


def index(prefix, lines):
    return [i for i, s in enumerate(lines) if s.startswith(prefix)][0]


good = make()
write("good", good)
write("lf", good, "\n")
write("stamped", ["%d.%06d %s\x00\x80" % (i, i, s) for i, s in enumerate(good)])
write("noboot", [s for s in good if not s.startswith("EVENT-DELAY-BOOT")])
write("underflow", make(underflows=3))
write("late", make(late=2))
write("inside", make(inside=5))
write("blanking", make(blanking=True))
write("other-board", make(board="mps2/an500"))
# 16035 us is 3 * 5400 - 165, so the event moves far against the timer; it is
# 2 * 8017 + 1, so there it hardly moves.
write("moves", make(period=5400))
i = index("EVENT-DELAY-POLL", good)
write("still", good[:i] + [(POLL % (8017, 8017, 1000000, 8017000)).rstrip("\n")] + good[i + 1:])


def edit(name, prefix, old, new, lines=good):
    i = index(prefix, lines)
    assert old in lines[i], (name, lines[i])
    write(name, lines[:i] + [lines[i].replace(old, new, 1)] + lines[i + 1:])


# Errors of the app.
i = index("EVENT-DELAY-RUN case=poll", good)
fail = (DONE % ("fail", 1, 1)).rstrip("\n")
write("stopped", good[:i] + [ERROR + "case=poll counted 7 cycles in 1603 ms of uptime, "
                             "DEMCR=0x00000000 CTRL=0x40000001, the cycle counter stopped, was "
                             "changed or may have wrapped", good[-2], fail])
write("nocount", good[:7] + [ERROR + "DWT CYCCNT does not count", fail])
write("error-cut", good[:i] + [ERROR + "no frame-done event for 1000 ms (events=5)"])
write("fail", good[:-1] + [fail])

# Cut, doubled, mixed up.
write("nodone", good[:-1])
write("cut-half", good[:i + 3])
write("cut-end", good[:-1] + [good[-1][:-2]])
write("cut-line", good[:i + 2] + [good[i + 2][:60]] + good[i + 3:])
write("two", good + good)
write("order", good[:i + 2] + [good[i + 3], good[i + 2]] + good[i + 4:])
write("nocase", good[:i] + good[index("EVENT-DELAY-RUN case=woken-blend", good):])

# A counter that stood still without an error line.
edit("dwt-zero", "DWT ", "count_check_cycles=9000", "count_check_cycles=0")
edit("dwt-off", "DWT ", "ctrl=0x40000001", "ctrl=0x40000000")
j = index("EVENT-DELAY-CASE case=woken span=thread_to_engine", good)
write("standstill", good[:j] + [(CASE % ("woken", "thread_to_engine") +
                                 stats(0, 0, 0)).rstrip("\n")] + good[j + 1:])
edit("slow-counter", "EVENT-DELAY-INFO at=end", "uptime_ms=74100", "uptime_ms=145000")

# Lines that contradict each other.
EVENT = "EVENT-DELAY-CASE case=woken span="
edit("damaged", EVENT + "handler_to_engine", "cycles_median=3020", "cycles_median=3?20")
edit("ns", EVENT + "handler_to_engine", "ns_median=3032", "ns_median=3033")
edit("count", EVENT + "handler_to_thread", "count=600", "count=60")
write("sum", good[:j + 1] + [(CASE % ("woken", "handler_to_engine") +
                              stats(3010, 3200, 3300)).rstrip("\n")] + good[j + 2:])
edit("clock", "CLOCK ns_from", "hz=996000000", "hz=996000001")
edit("cache", "CACHE", "dcache=on", "dcache=off")
edit("ticks", "EVENT-DELAY-POLL", "ticks=10 ", "ticks=11 ")
edit("overlay", "EVENT-DELAY v1", "overlay=360x640", "overlay=360x64")
edit("frames", "EVENT-DELAY v1", "frames=600", "frames=601")
edit("late-none", "EVENT-DELAY-RUN case=woken ", "late=0", "late=3")
edit("late-hidden", "EVENT-DELAY-RUN case=woken ", "late=2", "late=0", make(late=2))
edit("inside-none", "EVENT-DELAY-RUN case=poll", "inside_poll=0", "inside_poll=4")
edit("inside-hidden", "EVENT-DELAY-RUN case=poll", "inside_poll=5", "inside_poll=0", make(inside=5))
edit("inside-half", "EVENT-DELAY-RUN case=poll", "inside_poll=5", "inside_poll=500", make(inside=5))
edit("rounds", "EVENT-DELAY-RUN case=woken-blend", "rounds=40", "rounds=0")
edit("uptime", "EVENT-DELAY-INFO at=end", "uptime_ms=74100", "uptime_ms=47410")
edit("errors", "EVENT-DELAY-DONE", "errors=0", "errors=1")

# Every line once lost and once doubled, and every digit of every figure once
# wrong: always refused.
spec = importlib.util.spec_from_file_location("report", report)
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)


def accepted(lines):
    try:
        mod.check(mod.parse("\n".join(lines).encode()))
        return True
    except mod.Bad:
        return False


assert accepted(good)
tried = 0
for i, line in enumerate(good):
    if i >= 2 and accepted(good[:i] + good[i + 1:]):
        sys.exit("accepted without line: " + line)
    if i >= 1 and accepted(good[:i + 1] + good[i:]):
        sys.exit("accepted with a doubled line: " + line)
    if line.startswith("EVENT-DELAY-CASE"):
        for m in re.finditer("[0-9]", line):
            for new in {"0", "9", str((int(m.group()) + 1) % 10)} - {m.group()}:
                tried += 1
                if accepted(good[:i] + [line[:m.start()] + new + line[m.end():]] + good[i + 1:]):
                    sys.exit("accepted a wrong digit %r at %d: %s" % (new, m.start(), line))
assert tried > 1000, tried
EOF
python3 -I "$dir/gen.py" "$dir" "$source_c" "$report" || exit 1

run() {
    (cd "$dir" && python3 -I "$report" --date 2027-01-02 "$1" >out 2>err)
    rc=$?
}
# ok NAME: exit 0, output in $dir/out.
ok() {
    case_name=$1
    run "synthetic-$1.log"
    [ "$rc" -eq 0 ] || fail "$1: exit $rc: $(cat "$dir/err")"
}
has() {
    grep -qF -- "$1" "$dir/out" || fail "$case_name: output lacks: $1"
}
lacks() {
    ! grep -qF -- "$1" "$dir/out" || fail "$case_name: output has: $1"
}
# refused NAME REASON: exit 1, the reason on stderr, nothing on stdout.
refused() {
    run "synthetic-$1.log"
    [ "$rc" -eq 1 ] || fail "$1: exit $rc, not 1"
    [ ! -s "$dir/out" ] || fail "$1: output on stdout"
    grep -qF -- "$2" "$dir/err" || fail "$1: stderr: $(cat "$dir/err")"
}

ok good
has '# RT1170 frame event to engine, 2027-01-02'
lacks 'NOT AN RT1170'
has 'never counts toward M1 to M3'
has '| board | mimxrt1170_evk@B/mimxrt1176/cm7 |'
has '| core clock Hz (register reading) | 996000000 |'
has '| period of the polling client, us | 1000.000 |'
has '| poll | timer | flag-reads | 0 | 9000 | 0 | 0 |'
has '| frame_interval | frame event to frame event; no part of the delay | 16034.799 | 16035.000 | 16035.201 |'
has '| handler_to_engine | **handler to latch reported** | 3.022 | 3.032 | 3.062 | 3010 / 3020 / 3050 |'
has '| event_to_handler_at_most | frame event to handler, **upper bound only** | not visible |'
has 'not from the latch'
lacks 'underflowed'
lacks 'close to a multiple'
cp "$dir/out" "$dir/good.out"
for same in lf stamped noboot; do
    ok "$same"
    sed "s/synthetic-$same\.log/synthetic-good.log/" "$dir/out" | cmp -s - "$dir/good.out" ||
        fail "$same: the report changes"
done
ok underflow
has '**woken: underflows=3, the FIFO underflowed during this case.**'
ok late
has '| woken | semaphore | flag-reads | 2 | 0 | 0 | 0 |'
ok inside
has '| poll | timer | flag-reads | 0 | 9000 | 5 | 0 |'
ok blanking
has '| display_blanking_off returned | -88 |'
ok moves
lacks 'close to a multiple'
ok still
has 'the event moved by only about 600.000 us of 8017.000 us'
ok other-board
has '# Event-delay app on mps2/an500, 2027-01-02: NOT AN RT1170 RESULT'
lacks '3.032'
lacks '996000000'

refused stopped 'the app reported: EVENT-DELAY-ERROR case=poll counted 7 cycles'
refused nocount 'the app reported: EVENT-DELAY-ERROR DWT CYCCNT does not count'
refused error-cut 'the app reported: EVENT-DELAY-ERROR no frame-done event'
refused fail 'status=fail and no EVENT-DELAY-ERROR line'
refused nodone 'no EVENT-DELAY-DONE line'
refused cut-half 'no EVENT-DELAY-DONE line'
refused cut-end 'malformed or cut line'
refused cut-line 'malformed or cut line'
refused two 'more than one run'
refused order "but no 'poll event_to_handler_at_most' line before it"
refused nocase "but no 'poll' line before it"
refused dwt-zero 'the cycle counter did not count'
refused dwt-off 'the cycle counter did not count'
refused standstill 'the cycle counter stood still'
refused slow-counter 'did the cycle counter stop?'
refused damaged 'malformed or cut line'
refused ns 'ns_median=3033, but'
refused count 'count=60, but the header gives 600'
refused sum 'but the two parts allow'
refused clock 'hz=996000001, but'
refused cache 'dcache=off, but'
refused ticks 'ticks=11, but'
refused overlay 'overlay=(360, 64), but'
refused frames 'count=600, but the header gives 601'
refused late-none 'late=3, but every latch was reported within a frame'
refused late-hidden 'late=0, but a latch was reported after more than a frame'
refused inside-none 'inside_poll=4, but handler_to_thread cycles_min=1000'
refused inside-hidden 'inside_poll=0, but handler_to_thread cycles_min=0'
refused inside-half 'inside_poll=500, but handler_to_thread cycles_median=500000'
refused rounds 'rounds=0'
refused uptime 'the frame intervals alone take'
refused errors 'errors=1, but'

# The committed logs of the emulated runs: accepted, as not an RT1170, without
# a figure; and the app's values lie between the simulation's true times.
cat >"$dir/truth.py" <<'EOF'
import re
import sys

app, truth, run, count = {}, {}, {}, {}
for line in open(sys.argv[1], encoding="ascii"):
    f = dict(re.findall(r"(\w+)=(\S+)", line))
    if line.startswith("EVENT-DELAY-CASE "):
        app[f["case"], f["span"]] = f
    elif line.startswith("EVENT-DELAY-RUN "):
        run[f["case"]] = f
    elif line.startswith("EMU-TRUTH "):
        (truth if "span" in f else count)[f["case"], f.get("span")] = f
assert len(app) == 14 and len(truth) == 15 and len(run) == len(count) == 3, "lines missing"
wrong = []


def check(where, value, bounds, upper=True):
    low, high = map(int, bounds.split(".."))
    if int(value) < low or upper and int(value) > high:
        wrong.append("%s: %s is not in %s" % (where, value, bounds))


for (case, span), t in truth.items():
    # The app knows an upper bound of this one only: no less than the truth.
    bound = span == "event_to_handler"
    a = app.get((case, span + "_at_most" if bound else span))
    if a is None and bound and case == "woken-blend":
        continue
    for name in ("cycles_min", "cycles_median", "cycles_max"):
        check("%s %s %s" % (case, span, name), a[name], t[name], not bound)
for (case, _), t in count.items():
    for name in ("late", "inside_poll"):
        check("%s %s" % (case, name), run[case][name], t[name])
if "late-inside" in sys.argv[1]:
    if not all(int(r["late"]) for r in run.values()) or not int(run["poll"]["inside_poll"]):
        wrong.append("a log that should have late latches and events inside the poll has none")
sys.exit("\n".join(wrong) or 0)
EOF
logs=0
for log in "$emulated"/qemu-run-*.txt; do
    logs=$((logs + 1))
    case_name=$(basename "$log")
    cp "$log" "$dir/$case_name" || exit 1
    run "$case_name"
    [ "$rc" -eq 0 ] || fail "$case_name: exit $rc: $(cat "$dir/err")"
    has '# Event-delay app on mps2/an500, 2027-01-02: NOT AN RT1170 RESULT'
    has '**no clock, cycle count or time of this log is printed**'
    lacks '## Delay after the frame event'
    lacks '25000000'
    python3 -I "$dir/truth.py" "$log" || fail "$case_name: a span is not between the true points"
    # The check can fail: one wrong value is found.
    sed '/^EVENT-DELAY-CASE/s/\(case=poll span=handler_to_engine .*cycles_median=\)[0-9]*/\17/' "$log" >"$dir/wrong.txt"
    ! python3 -I "$dir/truth.py" "$dir/wrong.txt" 2>/dev/null || fail "$case_name: truth check is blind"
done
[ "$logs" -eq 2 ] || fail "$logs emulated logs, not 2"

# Usage and read errors: exit 2.
for args in "synthetic-good.log" "--date 2027-13-01 synthetic-good.log" "--date 2027-01-02" \
    "--date 2027-01-02 missing.log" "--date 2027-01-02 synthetic-good.log synthetic-lf.log"; do
    # shellcheck disable=SC2086
    (cd "$dir" && python3 -I "$report" $args >out 2>err)
    rc=$?
    [ "$rc" -eq 2 ] || fail "usage '$args': exit $rc, not 2"
done

if [ "$fails" -ne 0 ]; then
    echo "rt1170-event-delay-report.test: $fails failures" >&2
    exit 1
fi
echo "rt1170-event-delay-report.test: all tests passed"
