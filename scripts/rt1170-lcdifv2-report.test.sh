#!/bin/sh
# Self-test of rt1170-lcdifv2-report.py with SYNTHETIC logs. No board figure
# here: every number below is made up.
set -u

here=$(cd "$(dirname "$0")" && pwd)
report=$here/rt1170-lcdifv2-report.py
source_c=$here/../tests/board/rt1170_lcdifv2_latch_probe/src/main.c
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

# Every printk format but the LCDIFV2-ERROR ones, which the report only detects.
found = []
for m in re.finditer(r'\bprintk\(\s*((?:(?:"(?:\\.|[^"\\])*"|PRI[du]64)\s*)+)', text):
    parts = re.findall(r'"((?:\\.|[^"\\])*)"|PRI([du])64', m.group(1))
    fmt = "".join(s if not macro else macro for s, macro in parts).replace("\\n", "\n")
    if "LCDIFV2-ERROR" not in fmt:
        found.append(fmt)

EXPECTED = [
    "LCDIFV2-BOOT app=rt1170_lcdifv2_latch_probe starting display drivers\n",
    "LCDIFV2-INFO dwt lsr=0x%08x unlocked=%d ctrl=0x%08x count_check_cycles=%u\n",
    " %s_min=none %s_max=none",
    " %s_min=%d %s_max=%d",
    "LCDIFV2-CAL clean_ns_min=%d clean_ns_median=%d clean_ns_max=%d\n",
    "LCDIFV2-CAL calls=%u t_ns_min=%d t_ns_median=%d t_ns_max=%d irregular=%u tol_ns=%u\n",
    "LCDIFV2-CALL sweep=%s at_ns=%d rep=%u buf=%c entry_cyc=%u ret_cyc=%u entry_ns=%d "
    "dur_ns=%d boundary=%u phase_ns=%d pos=%s int_before=0x%08x l5_wait=",
    "0x%08x",
    "none",
    " l5_ret=0x%08x l5_frame=0x%08x",
    " set_last_ns=%d clear_first_ns=%d\n",
    " set_last_ns=%s clear_first_ns=none\n",
    "LCDIFV2-POINT sweep=%s at_ns=%d n=%u at=%u off=%u vs_blank_before=%u sle_ret=%u "
    "sle_frame=%u sle_cleared=%u",
    "\n",
    "LCDIFV2-DONE status=%s cases=%u errors=%d\n",
    "LCDIFV2-PROBE v1 board=%s core_hz=%u panel=%ux%u period_ns_computed=%u (devicetree clock, "
    "not measured) delay=%ux%u phase=%ux%u\n",
    "LCDIFV2-INFO display=%s ready=%d panel=%s ready=%d fb_num=%d\n",
    "LCDIFV2-INFO lcdifv2_root_hz=%u period_ns_from_root=%u (computed, not measured) "
    "htotal=%u vtotal=%u\n",
    "LCDIFV2-INFO dsi_dpi_root_hz=%u dsi_dpi_root_hz_before=%u\n",
    "LCDIFV2-INFO buffers a=0x%08x b=0x%08x bytes=%u\n",
    "LCDIFV2-INFO at=start uptime_ms=%d\n",
    "LCDIFV2-INFO calls=%u off_returns=%u (off_returns=0 does not exclude case A)\n",
    "LCDIFV2-INFO at=end uptime_ms=%d\n",
]
if found != EXPECTED:
    for fmt in EXPECTED:
        if fmt not in found:
            print("not in src/main.c any more: %r" % fmt, file=sys.stderr)
    for fmt in found:
        if fmt not in EXPECTED:
            print("new in src/main.c: %r" % fmt, file=sys.stderr)
    sys.exit("the printk formats of src/main.c are not those the report reads")
for needed in ("#define TOL_NS 5000 ",
               "outer_ns[] = {-1000000, -300000, -100000, 100000, 300000, 1000000};"):
    if needed not in text:
        sys.exit("src/main.c no longer has: " + needed)

(BOOT, DWT, NONE_R, RANGE, CLEAN, PERIOD, CALL, HEX, NONE, L5, SETN, SETS, POINT, NL, DONE,
 PROBE, DISPLAY, ROOT, DSI, BUFFERS, START, TOTALS, END) = found

T, C = 16000000, 800000          # synthetic period and clean time, ns
SLE, LAYER = 1 << 30, 1 << 31
EIGHTHS = (0, 2, 7, 8, 12)
OUTER = (-1000000, -300000, -100000, 100000, 300000, 1000000)


def call(sweep, at_ns, mode):
    """One synthetic call. mode 'wait': the flag sets only while enabled;
    'pending': it sets while disabled too."""
    c = dict(dur=C + 20000, phase=900, pos="at", blank=0, wait=SLE | LAYER, ret=SLE | LAYER,
             frame=LAYER, set_last=1000, clear=2000)
    pend = mode == "pending" and ((sweep == "delay" and at_ns >= T) or
                                  (sweep == "phase" and at_ns >= 0))
    if sweep == "phase":
        if not pend:
            c["dur"] = C - at_ns + 900 if at_ns < 0 else C + T - at_ns
    if pend:
        c.update(dur=C + 900, blank=1, wait=None, set_last=9000000, clear=9001000)
        c["phase"] = at_ns + 900 if sweep == "phase" else 3000000
        c["pos"] = "at" if abs(c["phase"]) <= 5000 else "off"
    return c


def make(mode="wait", calls=True, steps=4, step=500, centre=0, reps=3, tweak=None):
    """A whole synthetic run. tweak(sweep, at_ns, rep, c) edits single calls."""
    delay = [e * T // 8 for e in EIGHTHS]
    phase = ([centre + o for o in OUTER[:3]] +
             [centre + i * step for i in range(-steps, steps + 1)] +
             [centre + o for o in OUTER[3:]])
    out = ["SYNTHETIC LOG made by rt1170-lcdifv2-report.test.sh: no board, no measurement",
           BOOT,
           PROBE % ("SYNTHETIC-not-a-board", 996000000, 720, 1280, T, len(delay), reps,
                    len(phase), reps),
           DISPLAY % ("synthetic-display", 1, "synthetic-panel", 1, 0),
           ROOT % (1000000, T, 800, 1312),
           DSI % (1000000, 500000),
           DWT % (1, 1, 1, 100),
           BUFFERS % (0x80000000, 0x80200000, 1843200),
           START % 45001,
           CLEAN % (C - 10, C, C + 10),
           PERIOD % (120, T - 100, T, T + 100, 0, 5000)]
    off_total = 0
    for sweep, points in (("delay", delay), ("phase", phase)):
        for at_ns in points:
            made = []
            for rep in range(reps):
                c = call(sweep, at_ns, mode)
                if tweak:
                    tweak(sweep, at_ns, rep, c)
                made.append(c)
                if not calls:
                    continue
                line = CALL % (sweep, at_ns, rep, "ab"[rep % 2], 1000, 2000, at_ns, c["dur"],
                               1, c["phase"], c["pos"], 4 if c["blank"] else 0)
                line += NONE if c["wait"] is None else HEX % c["wait"]
                line += L5 % (c["ret"], c["frame"])
                if c["clear"] is None:
                    line += SETS % c["set_last"]
                else:
                    line += SETN % (c["set_last"], c["clear"])
                out.append(line)
            line = POINT % (sweep, at_ns, reps,
                            sum(c["pos"] == "at" for c in made),
                            sum(c["pos"] == "off" for c in made),
                            sum(c["blank"] for c in made),
                            sum(bool(c["ret"] & SLE) for c in made),
                            sum(bool(c["frame"] & SLE) for c in made),
                            sum(c["clear"] is not None for c in made))
            for name, key in (("dur_ns", "dur"), ("phase_ns", "phase"),
                              ("clear_first_ns", "clear")):
                v = [c[key] for c in made if c[key] is not None]
                line += RANGE % (name, min(v), name, max(v)) if v else NONE_R % (name, name)
            out.append(line + NL)
            off_total += sum(c["pos"] == "off" for c in made)
    out += [TOTALS % (999, off_total), END % 90000,
            DONE % ("ok", len(delay) + len(phase), 0)]
    return [s.rstrip("\n") for s in out]


def write(name, lines, end="\r\n"):
    with open("%s/synthetic-%s.log" % (d, name), "wb") as f:
        f.write((end.join(lines) + end).encode("latin-1"))


good = make()
write("good", good)
write("lf", good, "\n")
write("stamped", ["%d.%06d %s\x00\x80" % (i, i, s) for i, s in enumerate(good)])
write("nocalls", make(calls=False))
write("pending", make("pending", steps=40))
write("pending-nocalls", make("pending", calls=False, steps=40))
# Flag pending, but the fine part ends before phase_ns can show it.
write("pending-narrow", make("pending"))
# The whole sweep after the blanking start: it is not crossed.
write("nocross", make(steps=4, centre=900000 + 200000, step=500,
                      tweak=lambda s, at, rep, c: s == "phase" and c.update(dur=C + T - 5000000)))
# Crossed between two outer points only.
write("outside", make(tweak=lambda s, at, rep, c: s == "phase" and
                      c.update(dur=C + T if at >= 100000 else C + 1000)))


def odd(sweep, at_ns, rep, c):
    # A candidate for case A, and one call of each reading of case C.
    if sweep == "phase" and at_ns == 500 and rep == 1:
        c.update(clear=T - 3000, set_last=T - 4000)
    if sweep == "delay" and at_ns == 0:
        if rep == 0:
            c.update(wait=SLE | LAYER, ret=LAYER, clear=None, set_last="none")
        if rep == 1:
            c.update(clear=None, set_last="end")
        if rep == 2:
            c.update(wait=LAYER, ret=LAYER, clear=None, set_last="none")
    if sweep == "delay" and at_ns == 12 * T // 8 and rep == 0:
        c.update(pos="off", phase=-4000000, dur=C + 100)


write("odd", make(tweak=odd))


def index(prefix, lines=good, nth=0):
    return [i for i, s in enumerate(lines) if s.startswith(prefix)][nth]


def edit(name, prefix, old, new, lines=good, nth=0):
    i = index(prefix, lines, nth)
    assert old in lines[i], (name, lines[i])
    write(name, lines[:i] + [lines[i].replace(old, new, 1)] + lines[i + 1:])


def drop(name, prefix, lines=good, nth=0):
    i = index(prefix, lines, nth)
    write(name, lines[:i] + lines[i + 1:])


def double(name, prefix, lines=good, nth=0):
    i = index(prefix, lines, nth)
    write(name, lines[:i + 1] + lines[i:])


nocalls = make(calls=False)
drop("noheader", "LCDIFV2-PROBE")
drop("nodone", "LCDIFV2-DONE")
edit("fail", "LCDIFV2-DONE", "status=ok", "status=fail")
write("error", good[:-1] + ["LCDIFV2-ERROR synthetic", good[-1]])
drop("lost-call", "LCDIFV2-CALL", nth=4)
double("twice-call", "LCDIFV2-CALL", nth=4)
drop("lost-point", "LCDIFV2-POINT", nth=2)
double("twice-point", "LCDIFV2-POINT", nth=2)
drop("lost-delay-nocalls", "LCDIFV2-POINT", nocalls, 2)
double("twice-delay-nocalls", "LCDIFV2-POINT", nocalls, 2)
drop("lost-phase-nocalls", "LCDIFV2-POINT sweep=phase", nocalls, 6)
# One lost and one doubled: the count is right.
i = index("LCDIFV2-POINT sweep=phase", nocalls, 6)
write("swapped-nocalls", nocalls[:i] + [nocalls[i + 1]] + nocalls[i + 1:])
i = index("LCDIFV2-CALL sweep=phase")
write("cut-call", good[:i] + [good[i][:90] + good[i + 1]] + good[i + 2:])
write("cut-short", good[:i] + [good[i][:90]] + good[i + 1:])
write("cut-keyword", good[:i] + ["LCDIFV2-CA"] + good[i:])
write("cut-end", good[:-1] + [good[-1][:-4]])
write("two", good + good)
write("two-partial", good[:20] + good)
# A boot that hung in the display init, then a whole run.
write("two-boot", [BOOT.rstrip("\n")] + good)
edit("point-count", "LCDIFV2-POINT", "vs_blank_before=0", "vs_blank_before=1")
edit("point-range", "LCDIFV2-POINT", "dur_ns_max=820000", "dur_ns_max=820001")
edit("point-clear", "LCDIFV2-POINT", "clear_first_ns_min=2000", "clear_first_ns_min=1999")
edit("totals", "LCDIFV2-INFO calls=", "off_returns=0", "off_returns=1")
drop("no-period", "LCDIFV2-CAL calls=")
EOF
python3 -I "$dir/gen.py" "$dir" "$source_c" || exit 1

# ok NAME: exit 0, output in $dir/out.
ok() {
    (cd "$dir" && python3 -I "$report" --date 2026-12-31 "synthetic-$1.log" >out 2>err)
    rc=$?
    [ "$rc" -eq 0 ] || fail "$1: exit $rc: $(cat "$dir/err")"
    case_name=$1
}
has() {
    grep -qF -- "$1" "$dir/out" || fail "$case_name: output lacks: $1"
}
lacks() {
    ! grep -qF -- "$1" "$dir/out" || fail "$case_name: output has: $1"
}
# refused NAME REASON: exit 1, the reason on stderr, nothing on stdout.
refused() {
    (cd "$dir" && python3 -I "$report" --date 2026-12-31 "synthetic-$1.log" >out 2>err)
    rc=$?
    [ "$rc" -eq 1 ] || fail "$1: exit $rc, not 1"
    [ ! -s "$dir/out" ] || fail "$1: output on stdout"
    grep -qF -- "$2" "$dir/err" || fail "$1: stderr: $(cat "$dir/err")"
}

ok good
has '# RT1170 LCDIFv2 latch probe, 2026-12-31'
has 'never counts toward M1 to M3'
has 'SYNTHETIC-not-a-board'
has 'was checked against its LCDIFV2-CALL lines'
has '| measured period T ns, median (min, max) | 16000000 (15999900, 16000100) |'
has '| D-cache clean time ns, median (min, max) | 800000 (799990, 800010) |'
has 'The sweep crosses the blanking start between at_ns=-500 and at_ns=0 (dur_ns grows by about T).'
has 'That is inside the fine part.'
has 'vs_blank_before=0 and off=0 at every point: B did not occur in this run.'
has 'A return at one is no proof of a correct wait. off=0 does not exclude case A.'
has 'under T/2: **0**.'
has '| l5_wait and l5_ret set, then clear: returned before the bit cleared | 15 | 1000 to 1000 | 2000 to 2000 |'
cp "$dir/out" "$dir/good.out"
for same in lf stamped; do
    ok "$same"
    sed "s/synthetic-$same\.log/synthetic-good.log/" "$dir/out" | cmp -s - "$dir/good.out" ||
        fail "$same: the report changes"
done

ok nocalls
has '**The log has no LCDIFV2-CALL lines**'
has 'from the LCDIFV2-POINT lines alone'
has 'Without CALL lines l5_wait and set_last_ns are not in the log.'
has 'B did not occur in this run.'
has 'between at_ns=-500 and at_ns=0'
lacks 'was checked against its'

ok pending
has 'phase_ns follows at_ns from at_ns=4500 on'
has 'That is inside the fine part.'
has 'vs_blank_before > 0: the flag sets while its interrupt is disabled.'
has 'A cannot be told from it there.'
lacks 'B did not occur'
ok pending-nocalls
has 'Points with off returns'
has 'vs_blank_before > 0'
ok pending-narrow
has 'phase_ns follows at_ns from at_ns=100000 on'
has 'That is **not inside the fine part**'

ok nocross
has '**The phase sweep did not cross the blanking start**'
ok outside
has 'That is **not inside the fine part**'

ok odd
has 'under T/2: **1**.'
has '| 500 | 1 | 15997000 |'
has 'off returns with vs_blank_before=0 do not fit B. Look at them singly:'
has '| 24000000 | 0 | 800100 | -4000000 |'
has '| l5_wait set, l5_ret clear: cleared before the return | 1 |'
has '| set to the end: not cleared within two periods, the bit does not show the load | 1 |'
has '| never seen set, l5_wait read and clear: may not read back, no conclusion | 1 |'

refused noheader 'before the LCDIFV2-PROBE header'
refused nodone 'no LCDIFV2-DONE line'
refused fail 'status=fail'
refused error 'LCDIFV2-ERROR line in a run with status=ok'
refused lost-call 'LCDIFV2-CALL lines are missing or doubled'
refused twice-call 'LCDIFV2-CALL lines are missing or doubled'
refused lost-point 'belongs to another point'
refused twice-point 'LCDIFV2-CALL lines are missing or doubled'
refused lost-delay-nocalls 'a point is missing or doubled'
refused twice-delay-nocalls 'a point is missing or doubled'
refused lost-phase-nocalls 'a point is missing or doubled'
refused swapped-nocalls 'the phase points are not those of the app'
refused cut-call 'malformed or cut line'
refused cut-short 'malformed or cut line'
refused cut-keyword 'malformed or cut line'
refused cut-end 'malformed or cut line'
refused two 'more than one run'
refused two-partial 'more than one run'
refused two-boot 'second LCDIFV2-BOOT line'
refused point-count 'the LCDIFV2-CALL lines give vs_blank_before=0'
refused point-range 'the LCDIFV2-CALL lines give dur_ns_max=820000'
refused point-clear 'the LCDIFV2-CALL lines give clear_first_ns_min=2000'
refused totals 'off_returns=1'
refused no-period "no 'LCDIFV2-CAL calls=' line"

# Usage and read errors: exit 2.
for args in "synthetic-good.log" "--date 2026-13-01 synthetic-good.log" "--date 2026-12-31" \
    "--date 2026-12-31 missing.log" "--date 2026-12-31 synthetic-good.log synthetic-lf.log"; do
    # shellcheck disable=SC2086
    (cd "$dir" && python3 -I "$report" $args >out 2>err)
    rc=$?
    [ "$rc" -eq 2 ] || fail "usage '$args': exit $rc, not 2"
done

if [ "$fails" -ne 0 ]; then
    echo "rt1170-lcdifv2-report.test: $fails failures" >&2
    exit 1
fi
echo "rt1170-lcdifv2-report.test: all tests passed"
