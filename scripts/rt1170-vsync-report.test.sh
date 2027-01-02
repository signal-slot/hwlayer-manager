#!/bin/sh
# Self-test of rt1170-vsync-report.py. The hand-written logs are SYNTHETIC:
# every number in them is made up. The one real input is the committed log of an
# EMULATED run (QEMU, not a board, not an RT1170). No board figure here.
set -u

here=$(cd "$(dirname "$0")" && pwd)
report=$here/rt1170-vsync-report.py
source_c=$here/../tests/board/rt1170_vsync_probe/src/main.c
emulated=$here/../tests/board/mps2_an500_vsync_probe/qemu-run-2027-01-01.txt
dir=$(mktemp -d) || exit 1
trap 'rm -rf "$dir"' EXIT

fails=0
fail() {
    echo "FAIL: $*" >&2
    fails=$((fails + 1))
}

# The generator takes the printk format strings from the app's source, checks
# that they are the ones the report was written for, and writes the synthetic
# logs through them.
cat >"$dir/gen.py" <<'EOF'
import re
import sys

d, source = sys.argv[1], sys.argv[2]
with open(source, encoding="utf-8") as f:
    text = re.sub(r"/\*.*?\*/", "", f.read(), flags=re.S)

found = []
for m in re.finditer(r'\bprintk\(\s*((?:(?:"(?:\\.|[^"\\])*"|PRI[du]64)\s*)+)', text):
    parts = re.findall(r'"((?:\\.|[^"\\])*)"|PRI([du])64', m.group(1))
    found.append("".join(s if not macro else macro for s, macro in parts).replace("\\n", "\n"))

EXPECTED = [
    "VSYNC-BOOT app=rt1170_vsync_probe starting display drivers\n",
    "VSYNC-DONE status=%s\n",
    "VSYNC-ERROR display_write returned %d\n",
    "VSYNC-ERROR no frame-done event for %u ms (events=%u of %u)\n",
    "VSYNC-PROBE v1 board=%s panel=%s output=%ux%u intervals=%u\n",
    "VSYNC-INFO display=%s ready=%d panel=%s ready=%d\n",
    "VSYNC-INFO display device not ready, nothing measured\n",
    "VSYNC-ERROR unexpected mode %ux%u format=0x%x\n",
    "VSYNC-INFO core_hz=%u sys_clock_hw_cycles_per_sec=%u\n",
    "VSYNC-ERROR a clock root reads 0 Hz\n",
    "VSYNC-INFO lcdif_root_hz=%u mux=%u div=%u frame_clocks=%u period_from_root_ns=%u\n",
    "VSYNC-INFO candidate_a_ns=%u (devicetree clock) candidate_b_ns=%u (divider %u)\n",
    "VSYNC-INFO dwt_cycles_in_1ms_busy_wait=%u\n",
    "VSYNC-ERROR DWT CYCCNT does not count\n",
    "VSYNC-INFO pattern border=white top_left=red top_right=green bottom_left=blue "
    "bottom_right=yellow\n",
    "VSYNC-ERROR display_register_event_cb returned %d\n",
    "VSYNC-INFO display_blanking_off returned %d\n",
    "VSYNC-START warmup=%u\n",
    "VSYNC-STOP frames=%u span_us=%u\n",
    "VSYNC-INFO writes=%u vsync_events=%u underflow_events=%u\n",
    "VSYNC-CYCLES min=%u median=%u max=%u core_hz=%u off_median_1pct=%u\n",
    "VSYNC intervals=%u us_min=%u us_median=%u us_max=%u\n",
    "VSYNC-PARITY even_ns=%u odd_ns=%u mean_ns=%u\n",
    "VSYNC-NEAREST candidate=%s candidate_ns=%u mean_ns=%u distance_ppm=%u\n",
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
for needed in ("#define WARMUP 8 ", "#define STALL_MS 1000u ",
               "return (n * mul + hz / 2) / hz;", "sum[i & 1] += intervals[i];",
               "mean_ns(sum[0], (INTERVALS + 1) / 2, core_hz)", "#define SOC_DIV (SYS_PLL2_FREQ / DT_PIXEL_HZ + 1)"):
    if needed not in flat:
        sys.exit("src/main.c no longer has: " + needed)

(BOOT, DONE, EWRITE, ESTALL, PROBE, DISPLAY, NOTREADY, EMODE, CORE, EZERO, ROOT, CAND, DWT,
 EDWT, PATTERN, ECB, BLANK, START, STOP, COUNTS, CYCLES, US, PARITY, NEAREST) = found


def scale(n, mul, hz):
    return (n * mul + hz // 2) // hz


def make(board="mimxrt1170_evk@B/mimxrt1176/cm7", underflow=0, writes=608, late=0,
         median=16000000, n=600, longer=0, jitter=100):
    """A whole synthetic run: 1 GHz core, so that cycles are ns. With longer, the
    odd intervals are that much longer; late is added to one even interval."""
    hz, clocks, root_hz, divider = 1000000000, 1000000, 528000000 // 9, 9
    a, b = 16000100, scale(clocks * divider, 10**9, 528000000)
    cmin, cmed, cmax = median - jitter, median, median + max(late, longer + jitter)
    evens, odds = (n + 1) // 2, n // 2
    total = n * median + late + odds * longer
    even, odd = scale(evens * median + late, 1, evens), median + longer
    mean = scale(total, 1, n)
    near, cand = ("a", a) if abs(mean - a) <= abs(mean - b) else ("b", b)
    off = (late > cmed // 100) + (odds if longer > cmed // 100 else 0)
    out = ["SYNTHETIC LOG made by rt1170-vsync-report.test.sh: no board, no measurement",
           BOOT,
           PROBE % (board, "synthetic,panel", 720, 1280, n),
           DISPLAY % ("synthetic-display", 1, "synthetic-panel", 1),
           CORE % (hz, hz),
           ROOT % (root_hz, 4, 9, clocks, scale(clocks, 10**9, root_hz)),
           CAND % (a, b, divider),
           DWT % 1000000,
           PATTERN,
           START % 8,
           STOP % (n + 9, scale(total + 8 * median, 10**6, hz)),
           COUNTS % (writes, 608, underflow),
           CYCLES % (cmin, cmed, cmax, hz, off),
           US % (n, scale(cmin, 10**6, hz), scale(cmed, 10**6, hz), scale(cmax, 10**6, hz)),
           PARITY % (even, odd, mean),
           NEAREST % (near, cand, mean, scale(abs(mean - cand), 10**6, cand)),
           DONE % "ok"]
    return [s.rstrip("\n") for s in out]


def write(name, lines, end="\r\n"):
    with open("%s/synthetic-%s.log" % (d, name), "wb") as f:
        f.write((end.join(lines) + end).encode("latin-1"))


good = make()
write("good", good)
write("lf", good, "\n")
write("stamped", ["%d.%06d %s\x00\x80" % (i, i, s) for i, s in enumerate(good)])
write("noboot", [s for s in good if not s.startswith("VSYNC-BOOT")])
write("underflow", make(underflow=3, writes=612))
write("candidate-b", make(median=17045500))
write("late", make(late=16000000))
write("alternating", make(median=16035000, longer=2012000))
write("alternating-odd-count", make(median=16035000, longer=2012000, n=301, writes=309))
write("alternating-80us", make(longer=80000))
write("alternating-late", make(median=16035000, longer=2012000, late=16000000))
write("alternating-in-jitter", make(longer=8000, jitter=40000))
i = good.index(PATTERN.rstrip("\n"))
write("blanking", good[:i + 1] + [(BLANK % -88).rstrip("\n")] + good[i + 1:])


def index(prefix):
    return [i for i, s in enumerate(good) if s.startswith(prefix)][0]


def edit(name, prefix, old, new, lines=good):
    i = [i for i, s in enumerate(lines) if s.startswith(prefix)][0]
    assert old in lines[i], (name, lines[i])
    write(name, lines[:i] + [lines[i].replace(old, new, 1)] + lines[i + 1:])


# An error of the app, as it ends a run.
i = index("VSYNC-START")
write("error", good[:i + 1] + [(ESTALL % (1000, 100, 609)).rstrip("\n"),
                               (STOP % (100, 1600000)).rstrip("\n"),
                               (COUNTS % (99, 99, 0)).rstrip("\n"),
                               (DONE % "fail").rstrip("\n")])
write("error-cut", good[:i + 1] + [(EWRITE % -5).rstrip("\n")])
write("nopanel", good[:3] + [(DISPLAY % ("synthetic-display", 0, "synthetic-panel", 1)).rstrip(),
                             NOTREADY.rstrip(), (DONE % "nopanel").rstrip()])
write("fail", good[:-1] + ["VSYNC-DONE status=fail"])

# Cut off.
write("nodone", good[:-1])
write("cut-half", good[:index("VSYNC-STOP")])
write("cut-end", good[:-1] + [good[-1][:-1]])
i = index("VSYNC-CYCLES")
write("cut-cycles", good[:i] + [good[i][:30]])
write("cut-keyword", good[:i] + ["VSYNC-CYC"] + good[i + 1:])

# Every required line once missing and once doubled.
required = ("VSYNC-PROBE", "VSYNC-INFO display=", "VSYNC-INFO core_hz", "VSYNC-INFO lcdif",
            "VSYNC-INFO candidate", "VSYNC-INFO dwt", "VSYNC-INFO pattern", "VSYNC-START",
            "VSYNC-STOP", "VSYNC-INFO writes", "VSYNC-CYCLES", "VSYNC intervals=",
            "VSYNC-PARITY", "VSYNC-NEAREST")
for n, prefix in enumerate(required):
    i = index(prefix)
    write("missing%d" % n, good[:i] + good[i + 1:])
    write("double%d" % n, good[:i + 1] + good[i:])
with open(d + "/required", "w") as f:
    f.write("".join("%d %s\n" % (n, p) for n, p in enumerate(required)))
write("two", good + good)
i = index("VSYNC-CYCLES")
write("order", good[:i] + [good[i + 1], good[i]] + good[i + 2:])

# Damaged, and lines that contradict each other.
edit("damaged", "VSYNC intervals=", "us_median=16000", "us_median=16?00")
edit("damaged-prefix", "VSYNC-STOP", "VSYNC-STOP", "VSYNC-ST?P")
edit("us", "VSYNC intervals=", "us_median=16000", "us_median=16001")
edit("core", "VSYNC-CYCLES", "core_hz=1000000000", "core_hz=996000000")
edit("intervals", "VSYNC intervals=", "intervals=600", "intervals=60")
edit("frames", "VSYNC-STOP", "frames=609", "frames=600")
edit("span-short", "VSYNC-STOP", "span_us=9728000", "span_us=972800")
edit("span-long", "VSYNC-STOP", "span_us=9728000", "span_us=97280000")
edit("from-root", "VSYNC-INFO lcdif", "from_root_ns=17045455", "from_root_ns=17045456")
edit("cand-a", "VSYNC-INFO candidate", "candidate_a_ns=16000100", "candidate_a_ns=1600010")
edit("cand-b", "VSYNC-INFO candidate", "divider 9", "divider 8")
edit("nearest", "VSYNC-NEAREST", "candidate=a", "candidate=b")
edit("nearest-ns", "VSYNC-NEAREST", "candidate_ns=16000100", "candidate_ns=16000101")
edit("mean-ns", "VSYNC-NEAREST", "mean_ns=16000000", "mean_ns=16000001")
edit("parity-mean", "VSYNC-PARITY", "mean_ns=16000000", "mean_ns=16000002")
edit("parity-range", "VSYNC-PARITY", "mean_ns=16000000", "mean_ns=16100000")
edit("parity-even", "VSYNC-PARITY", "even_ns=16000000", "even_ns=16000090")
edit("parity-odd", "VSYNC-PARITY", "odd_ns=16000000", "odd_ns=17000000")
# As the app printed before the VSYNC-PARITY line.
i = index("VSYNC-PARITY")
write("old-app", good[:i] + [good[i + 1].replace(" mean_ns=", " median_ns=")] + good[i + 2:])
edit("ppm", "VSYNC-NEAREST", "distance_ppm=6", "distance_ppm=60")
edit("off", "VSYNC-CYCLES", "off_median_1pct=0", "off_median_1pct=2")
edit("order-cycles", "VSYNC-CYCLES", "min=15999900", "min=16000001")
edit("writes-few", "VSYNC-INFO writes", "writes=608", "writes=60")
edit("writes-many", "VSYNC-INFO writes", "writes=608", "writes=6080")
edit("underflow-many", "VSYNC-INFO writes", "underflow_events=0", "underflow_events=700")
EOF
python3 -I "$dir/gen.py" "$dir" "$source_c" || exit 1

run() {
    (cd "$dir" && python3 -I "$report" --date 2026-12-31 "$1" >out 2>err)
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
# refused NAME REASON: exit 1, the reason on stderr, nothing on stdout, so no
# interval figure.
refused() {
    run "synthetic-$1.log"
    [ "$rc" -eq 1 ] || fail "$1: exit $rc, not 1"
    [ ! -s "$dir/out" ] || fail "$1: output on stdout"
    grep -qF -- "$2" "$dir/err" || fail "$1: stderr: $(cat "$dir/err")"
    ! grep -qF -- "us_median=16000" "$dir/err" || fail "$1: interval figure on stderr"
}

ok good
has '# RT1170 vsync probe, 2026-12-31'
lacks 'NOT AN RT1170'
has 'never counts toward M1 to M3'
has '| board | mimxrt1170_evk@B/mimxrt1176/cm7 |'
has '| panel | synthetic,panel |'
has '| mode (output) | 720x1280 |'
has '| core clock Hz (register reading) | 1000000000 |'
has '| LCDIF clock root Hz (register reading) | 58666666 (mux 4, div 9) |'
has '| minimum | 16000 | 15999900 | 62.500 |'
has '| median | 16000 | 16000000 | 62.500 |'
has '| maximum | 16000 | 16000100 | 62.500 |'
has 'included: 16000.000 us (span 9728000 us).'
has '| a | devicetree clock-frequency | 16000.100 | yes |'
has '| b | 528 MHz / 9 | 17045.455 | no |'
has 'Nearest: **a**. Mean minus candidate: -0.100 us (6 ppm of the candidate).'
has '| display_write calls returned | 608 |'
has '| vsync events | 608 |'
has '| underflow events | 0 |'
has '| all measured intervals | 16000.000 | 62.500 |'
has 'Even and odd intervals differ by 0.000 us on average, which jitter can explain'
has 'nothing else about their order, such as a pattern over three or more frames'
lacks 'alternates between frames'
lacks 'underflowed'
cp "$dir/out" "$dir/good.out"
for same in lf stamped noboot; do
    ok "$same"
    sed "s/synthetic-$same\.log/synthetic-good.log/" "$dir/out" | cmp -s - "$dir/good.out" ||
        fail "$same: the report changes"
done

ok underflow
has '**underflow_events=3: the FIFO underflowed in this run.**'
has '| underflow events | 3 |'
has '| display_write calls returned | 612 |'
has '| median | 16000 | 16000000 | 62.500 |'
ok candidate-b
has 'Nearest: **b**. Mean minus candidate: +0.045 us (3 ppm of the candidate).'
ok late
has '| maximum | 32000 | 32000000 | 31.250 |'
has 'from the median: 1.'
lacks 'alternates between frames'
ok alternating
has '**The interval alternates between frames**: even and odd intervals differ by 2012.000 us'
has 'frame length that changes and an event callback that is delayed on every second frame cannot be told apart from this log.'
has '| median | 16035 | 16035000 | 62.364 |'
has '| all measured intervals | 17041.000 | 58.682 |'
has '| even intervals (0, 2, ...) | 16035.000 | 62.364 |'
has '| odd intervals (1, 3, ...) | 18047.000 | 55.411 |'
has 'Nearest: **b**.'
lacks 'does not show an alternation'
ok alternating-odd-count
has '**The interval alternates between frames**'
has '| all measured intervals | 17037.658 |'
has 'Nearest: **b**.'
ok alternating-80us
has '**The interval alternates between frames**: even and odd intervals differ by 80.000 us'
has 'from the median: 0.'
ok alternating-late
has '**The interval alternates between frames**'
has 'from the median: 301.'
ok alternating-in-jitter
lacks 'alternates between frames'
has 'Even and odd intervals differ by 8.000 us on average, which jitter can explain'
ok blanking
has '| display_blanking_off returned | -88 |'

refused error 'the app reported: VSYNC-ERROR no frame-done event for 1000 ms (events=100 of 609)'
refused error-cut 'the app reported: VSYNC-ERROR display_write returned -5'
refused nopanel 'status=nopanel: display device not ready'
refused fail 'status=fail and no VSYNC-ERROR line'
refused nodone 'no VSYNC-DONE line'
refused cut-half 'no VSYNC-DONE line'
refused cut-end 'malformed or cut line'
refused cut-cycles 'malformed or cut line'
refused cut-keyword 'malformed or cut line'
while read -r n prefix; do
    refused "missing$n" "no '$prefix"
    refused "double$n" "second '$prefix"
done <"$dir/required"
refused two 'more than one run'
refused order "out of the app's order"
refused damaged 'malformed or cut line'
refused damaged-prefix 'malformed or cut line'
refused us '(VSYNC intervals=): us_median=16001, but'
refused core '(VSYNC-CYCLES): core_hz=996000000'
refused intervals '(VSYNC intervals=): intervals=60,'
refused frames '(VSYNC-STOP): frames=600'
refused span-short '(VSYNC-STOP): span_us=972800 '
refused span-long '(VSYNC-STOP): span_us=97280000 '
refused from-root 'period_from_root_ns=17045456'
refused cand-a 'candidate_a_ns=1600010'
refused cand-b 'candidate_b_ns='
refused nearest 'candidate=b, but'
refused nearest-ns 'candidate_ns=16000101'
refused mean-ns '(VSYNC-NEAREST): mean_ns=16000001'
refused parity-mean 'is not the mean of even_ns'
refused parity-range '(VSYNC-PARITY): mean_ns=16100000, but the cycle values allow'
refused parity-even 'is not the mean of even_ns'
refused parity-odd 'odd_ns=17000000 is not between'
refused old-app 'malformed or cut line'
refused ppm 'distance_ppm=60'
refused off 'off_median_1pct=2'
refused order-cycles 'not 0 < min <= median <= max'
refused writes-few 'writes=60 with underflow_events=0'
refused writes-many 'writes=6080 with underflow_events=0'
refused underflow-many 'underflow_events=700'

# The committed log of the emulated run: one run, reported as not an RT1170.
[ "$(grep -c '^VSYNC-DONE ' "$emulated")" -eq 1 ] ||
    fail "the emulated log does not hold exactly one run: check each of them here"
cp "$emulated" "$dir/emulated.log" || exit 1
case_name=emulated
run emulated.log
[ "$rc" -eq 0 ] || fail "emulated: exit $rc: $(cat "$dir/err")"
has '# Vsync probe on mps2/an500, 2026-12-31: NOT AN RT1170 RESULT'
has '**The board in this log is `mps2/an500`, not an RT1170. No value below is an RT1170 figure.**'
has '## Frame interval on mps2/an500 (not an RT1170)'
has '| median | 16035 | 400875 | 62.364 |'
has 'Nearest: **a**. Mean minus candidate: -0.354 us (22 ppm of the candidate).'
has '| display_write calls returned | 608 |'
has '| frame-done events recorded | 609 |'
has '| underflow events | 0 |'
lacks '# RT1170 vsync probe'

# A mux-4 root that is not 528 MHz / div. One more Hz moves the period by less
# than 1 ns, so only this check sees it.
sed 's/lcdif_root_hz=58666666 /lcdif_root_hz=58666667 /' "$dir/emulated.log" \
    >"$dir/synthetic-root-hz.log"
refused root-hz 'lcdif_root_hz=58666667 is not 528 MHz / div=9'

# Damage: every VSYNC line of four logs, one damage per copy. Each copy must be
# refused, give the report of the whole log, or change only fields that the
# README lists under "Known limits" (read from there, so the two cannot differ).
cat >"$dir/damage.py" <<'EOF'
import collections
import contextlib
import importlib.util
import io
import os
import re
import sys

sys.dont_write_bytecode = True
reader_path, readme, directory = sys.argv[1:4]
logs = sys.argv[4:]

spec = importlib.util.spec_from_file_location("reader", reader_path)
reader = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reader)

# "| `line` | `field`, `field` | reason |" rows of the section.
with open(readme, encoding="utf-8") as f:
    section = f.read().split("\n## Known limits\n", 1)[1].split("\n## ", 1)[0]
names = {what: key for key, what, _, _ in reader.LINES}
limits = set()
for row in section.split("\n"):
    cells = row.split("|")
    if len(cells) == 5 and cells[1].strip().startswith("`"):
        key = names[cells[1].strip().strip("`")]
        limits.update((key, field) for field in re.findall(r"`(\w+)`", cells[2]))
if not limits:
    sys.exit("FAIL: no known limits read from the README")


def run(lines):
    path = os.path.join(directory, "damaged.log")
    with open(path, "wb") as f:
        f.write(b"\r\n".join(lines) + b"\r\n")
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        try:
            rc = reader.main(["--date", "2026-12-31", path])
        except Exception as e:  # a traceback is a failure, not a refusal
            rc = "exception %r" % e
    return rc, out.getvalue(), err.getvalue()


def values(lines):
    """{(line key, field): text} of an accepted log."""
    parsed = reader.parse(b"\n".join(lines))
    return {(key, field): text for key, (_, f) in parsed.items() for field, text in f.items()}


def copies(lines):
    """(line number, way, damaged lines) of every damaged copy."""
    for i, line in enumerate(lines):
        if b"VSYNC" not in line:
            continue
        before, after = lines[:i], lines[i + 1:]
        yield i, "removed", before + after
        yield i, "doubled", before + [line, line] + after
        if after:
            yield i, "joined", before + [line + after[0]] + after[1:]
        for at in range(len(line)):
            yield i, "cut at %d" % at, before + [line[:at]] + after
            if after:
                yield i, "cut at %d, joined" % at, before + [line[:at] + after[0]] + after[1:]
            # Any one character lost, the digits among them.
            yield i, "lost %d" % at, before + [line[:at] + line[at + 1:]] + after
        for m in re.finditer(rb"[0-9]", line):
            for digit in b"0123456789":
                if digit != line[m.start()]:
                    changed = line[:m.start()] + bytes([digit]) + line[m.end():]
                    yield i, "digit at %d to %c" % (m.start(), digit), before + [changed] + after


tally, fails, hit = collections.Counter(), [], set()
for log in logs:
    with open(log, "rb") as f:
        lines = re.split(rb"\r?\n", f.read())
    if lines[-1] == b"":
        lines.pop()
    rc, whole, err = run(lines)
    if rc != 0:
        sys.exit("FAIL: the whole log %s is not accepted: %s" % (log, err))
    good = values(lines)
    for i, way, damaged in copies(lines):
        tally["tried"] += 1
        rc, out, err = run(damaged)
        if rc == 1 and not out and err.strip():
            tally["refused"] += 1
            continue
        if rc == 0 and out == whole:
            tally["same"] += 1
            continue
        why = "exit %s, stderr %r" % (rc, err)
        if rc == 0:
            got = values(damaged)
            changed = {k for k in set(good) | set(got) if good.get(k) != got.get(k)}
            # The two parity means have a check that leaves 2 ns.
            far = {k for k in changed
                   if k in (("parity", "even"), ("parity", "odd")) and
                   abs(int(got[k]) - int(good[k])) > 2}
            wrong = (changed - limits) | far
            if changed and not wrong:
                tally["limit"] += 1
                hit |= changed
                continue
            why = "the report changes: %s" % sorted(wrong)
        fails.append("%s, line %d, %s: %s" % (os.path.basename(log), i + 1, way, why))

for text in fails[:30]:
    print("FAIL: " + text, file=sys.stderr)
unmet = sorted(limits - hit)
for key, field in unmet:
    print("FAIL: known limit never met, take it out of the README: %s %s" % (key, field),
          file=sys.stderr)
print("damage: %d copies: %d refused, %d with the same report, %d changed within a known limit, "
      "%d failures" % (tally["tried"], tally["refused"], tally["same"], tally["limit"],
                       len(fails)))
sys.exit(1 if fails or unmet else 0)
EOF
# The synthetic complete log has every line of a good run, the optional ones
# included; the other two bring an underflow and late, alternating intervals.
python3 -I "$dir/damage.py" "$report" "$here/rt1170-vsync-report-README.md" "$dir" \
    "$dir/emulated.log" "$dir/synthetic-blanking.log" "$dir/synthetic-underflow.log" \
    "$dir/synthetic-alternating-late.log" || fail "damaged logs"

# Usage and read errors: exit 2.
for args in "synthetic-good.log" "--date 2026-13-01 synthetic-good.log" "--date 2026-12-31" \
    "--date 2026-12-31 missing.log" "--date 2026-12-31 synthetic-good.log synthetic-lf.log"; do
    # shellcheck disable=SC2086
    (cd "$dir" && python3 -I "$report" $args >out 2>err)
    rc=$?
    [ "$rc" -eq 2 ] || fail "usage '$args': exit $rc, not 2"
done

if [ "$fails" -ne 0 ]; then
    echo "rt1170-vsync-report.test: $fails failures" >&2
    exit 1
fi
echo "rt1170-vsync-report.test: all tests passed"
