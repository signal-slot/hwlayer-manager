#!/bin/sh
# Self-test of rt1170-latch-report.py with generated logs. No board figure here.
set -u

here=$(cd "$(dirname "$0")" && pwd)
report=$here/rt1170-latch-report.py
dir=$(mktemp -d) || exit 1
trap 'rm -rf "$dir"' EXIT

fails=0
fail() {
    echo "FAIL: $*" >&2
    fails=$((fails + 1))
}

# The generator writes the logs in the app's line formats, with counts and
# result lines that agree with the trials. Every line is checked against the
# printk formats in the app's source.
cat >"$dir/gen.py" <<'EOF'
import re
import sys

d = sys.argv[1]
with open(sys.argv[2]) as f:
    source = f.read()


def formats():
    """The app's printk formats as (regex, ends the line)."""
    conv = {"d": "-?[0-9]+", "u": "[0-9]+", "x": "[0-9a-f]+", "s": ".*", "c": "."}
    for m in re.finditer(r'\bprintk\(\s*((?:"(?:[^"\\]|\\.)*"\s*|PRId64\s*)+)', source):
        text = "".join(a or "d" for a, _ in
                       re.findall(r'"((?:[^"\\]|\\.)*)"|(PRId64)', m.group(1)))
        end = text.endswith("\\n")
        parts = re.split(r"%[0-9]*([duxsc])", text[:-2] if end else text)
        yield re.compile("".join(conv[s] if i % 2 else re.escape(s)
                                 for i, s in enumerate(parts))), end


FORMATS = list(formats())


def from_app(lines):
    """Stops if the app cannot print one of the lines. A format that another
    printk continues only has to match the start."""
    for s in lines:
        if not any(f.fullmatch(s) if end else s.startswith("LATCH-") and f.match(s)
                   for f, end in FORMATS):
            sys.exit("FAIL: no printk format of the app gives: " + s)
    return lines


CRC = {"next": "ABB", "later": "AAB", "never": "AAA", "mixed": "A?B"}
CLASSES = ("next", "later", "never", "mixed", "bad")


def line_o(o):
    return "%.3f" % o


def one_pass(p, spec, reps, trials, parity):
    """spec: (offset, number of trials that are next, the rest being later), or
    (offset, the classes of its trials)."""
    out, rows = [], []
    # One round over the three offsets is 19 frames, so the parity of an offset
    # alternates from one repeat to the next.
    start, frames = 700 * p, 6 * len(spec) + 1
    for i, (o, classes) in enumerate(spec):
        if isinstance(classes, int):
            classes = ["next"] * classes + ["later"] * (reps - classes)
        ws = []
        split = {(q, c): 0 for q in (0, 1) for c in CLASSES}
        for rep, cls in enumerate(classes):
            w = int(o * 1000) + rep  # line_ns is 1000
            ws.append(w)
            split[(start + rep * frames + 6 * i) % 2, cls] += 1
            if trials:
                out.append("LATCH-TRIAL pass=%d o_lines=%s rep=%d w_ns=%d cur_lo_ns=%d "
                           "cur_hi_ns=%s cur=BBB crc=%s class=%s" %
                           (p, line_o(o), rep, w, w, "none" if rep else 900, CRC[cls], cls))
        rows.append((o, classes, min(ws), max(ws), split))
    if parity:
        out.append("LATCH-SEQ pass=%d seed=1 trial_frames=6 extra=%s round_frames=%d "
                   "f1_first=%d f1_last=%d" %
                   (p, "1" + "0" * (len(spec) - 1), frames, start,
                    start + (reps - 1) * frames + 6 * (len(spec) - 1)))
    for o, classes, lo, hi, _ in rows:
        out.append("LATCH-OFFSET pass=%d o_lines=%s n=%d %s disagree=%d cur_f1_b=%d "
                   "w_ns_min=%d w_ns_max=%d" %
                   (p, line_o(o), reps,
                    " ".join("%s=%d" % (c, classes.count(c)) for c in CLASSES),
                    reps, reps, lo, hi))
    if parity:
        total = 0
        for o, classes, _, _, split in rows:
            # Here the shares are 0, 1/2 or 1; the app's limit is 3/4.
            depends = reps >= 4 and any(
                abs(split[0, c] - split[1, c]) == reps // 2 for c in CLASSES)
            total += depends
            out.append("LATCH-PARITY pass=%d o_lines=%s %s depends=%d" %
                       (p, line_o(o), " ".join("%s_%s=%d" % (("even", "odd")[q], c, split[q, c])
                                               for q in (0, 1) for c in CLASSES), depends))
        out.append("LATCH-PARITY pass=%d dependent_offsets=%d" % (p, total))
    return out


def run(latency="1500", trials=True, last=-4, none=False, gap="700", parity=True):
    out = [
        "LATCH-BOOT app=rt1170_latch_probe starting display drivers",
        "LATCH-PROBE v1 board=mimxrt1170_evk@B/mimxrt1176/cm7 panel=himax,hx8394 "
        "output=720x1280 vtotal=1312 coarse=3x4 fine=3x2",
        "LATCH-INFO core_hz=996000000 sys_clock_hw_cycles_per_sec=996000000 "
        "lcdif_root_hz=62000000",
        "LATCH-CAL frames=600 t_ns_min=1311500 t_ns_median=1312000 t_ns_max=1312500 "
        "off_by_a_line=0 line_ns=1000",
        "LATCH-CAL crc_a=0x1 crc_b=0x2 crc_stable=1 readback_ok=1",
    ]
    if latency is None:
        out.append("LATCH-CAL irq_latency_ns=unavailable (the flag did not set with the "
                   "interrupt disabled; times are relative to the callback)")
    else:
        out.append("LATCH-CAL irq_latency_ns=" + latency)
        if gap is not None:
            out.append("LATCH-CAL poll_gap_ns_max=" + gap)
    if none:
        out += one_pass(1, [(-16, 4), (-4, 4), (0, 4)], 4, trials, parity)
        out += ["LATCH-RESULT pass=1 none reason=no_offset_without_next monotonic=1",
                "LATCH-INFO pass=2 skipped: pass 1 gave no pair of offsets"]
    else:
        out += one_pass(1, [(-16, 4), (last, 4), (0, 0)], 4, trials, parity)
        # w_ns of a trial is 1000 * offset + rep.
        out.append("LATCH-RESULT pass=1 last_all_next_w_ns=%d first_no_next_w_ns=0 "
                   "monotonic=1" % (last * 1000 + 3))
        mid = last / 2
        out += one_pass(2, [(last, 2), (mid, 1), (0, 0)], 2, trials, parity)
        out.append("LATCH-RESULT pass=2 last_all_next_w_ns=%d first_no_next_w_ns=0 "
                   "monotonic=1" % (last * 1000 + 1))
    out += ["LATCH-INFO underflow_events=0 store_ns_max=40",
            "LATCH-DONE status=ok"]
    return from_app(out)


def write(name, lines, end="\r\n"):
    with open("%s/%s" % (d, name), "wb") as f:
        f.write((end.join(lines) + end).encode("latin-1"))


write("found.log", run())
write("second.log", run(last=-8))
write("nolat.log", run(latency=None))
write("none.log", run(none=True))
write("nogap.log", run(gap=None, parity=False))
write("lostgap.log", run(gap=None))
write("withgap.log", run(parity=False))
write("zerogap.log", run(gap="0"))
write("notrials.log", run(trials=False))
write("lf.log", run(), "\n")
noisy = []
for i, line in enumerate(run()):
    noisy.append("\x00\xff\xfe[00:00:45.%03d] <inf> x: \x1b[0m%s\x00\x80\x1b[0m" % (i % 1000, line))
    noisy.append("\x00\xc3\x28 garbage \xff")
write("noise.log", noisy)

good = run()
write("old.log", run(parity=False))


def coarse_only(classes, result):
    """A run whose pass 1 has these classes at its offsets -16, -8, -4 and 0 and
    gives no figure."""
    lines = run(none=True)
    a = next(i for i, s in enumerate(lines) if s.startswith("LATCH-TRIAL"))
    b = next(i for i, s in enumerate(lines) if s.startswith("LATCH-RESULT"))
    return from_app([s.replace("coarse=3x4", "coarse=4x4") for s in lines[:a]] +
                    one_pass(1, list(zip((-16, -8, -4, 0), classes)), 4, True, True) +
                    ["LATCH-RESULT pass=1 " + result] + lines[b + 1:])


def fine(rows, result):
    """The good run with a pass 2 of 5 offsets and 4 repeats."""
    a = next(i for i, s in enumerate(good) if s.startswith("LATCH-TRIAL pass=2"))
    b = next(i for i, s in enumerate(good) if s.startswith("LATCH-RESULT pass=2"))
    return from_app([s.replace("fine=3x2", "fine=5x4") for s in good[:a]] +
                    one_pass(2, list(zip((-4, -3, -2, -1, 0), rows)), 4, True, True) +
                    ["LATCH-RESULT pass=2 " + result] + good[b + 1:])


# Two alternating latch points: the offsets between them are next in every
# second trial.
ALT = ["next", "later"] * 2
write("alternates.log", fine([4, ALT, ALT, 0, 0],
      "last_all_next_w_ns=-3997 first_no_next_w_ns=-1000 monotonic=1"))
# Mixed trials at the first offsets without next: the next clean one counts.
MIX = ["mixed"] * 4
write("mixed.log", fine([4, MIX, ["later", "later", "mixed", "later"], 0, 0],
      "last_all_next_w_ns=-3997 first_no_next_w_ns=-1000 monotonic=1"))
write("mixedold.log", fine([4, 4, MIX, 0, 0],
      "last_all_next_w_ns=-2997 first_no_next_w_ns=-2000 monotonic=1"))
write("mixedonly.log", fine([4, 4, MIX, MIX, MIX],
      "none reason=only_mixed_without_next monotonic=1"))
# A controller that stops taking addresses: never, in trials of the same length.
NEVER = ["never"] * 4
write("never.log", fine([4, 2, NEVER, NEVER, NEVER],
      "last_all_next_w_ns=-3997 first_no_next_w_ns=-2000 monotonic=1"))
write("mixedinside.log", coarse_only([4, MIX, 4, 0], "none reason=not_monotonic monotonic=0"))

def edit(name, prefix, old, new):
    i = next(i for i, s in enumerate(good) if s.startswith(prefix))
    assert old in good[i], (name, good[i])
    write(name, good[:i] + [good[i].replace(old, new, 1)] + good[i + 1:])


def drop(name, prefix):
    i = next(i for i, s in enumerate(good) if s.startswith(prefix))
    write(name, good[:i] + good[i + 1:])


write("cut.log", good[:-1])
write("cutmid.log", good[:20])
edit("fail.log", "LATCH-DONE", "ok", "fail")
# Counts that differ from the trials: one trial changes class.
edit("counts.log", "LATCH-TRIAL pass=2", "crc=ABB class=next", "crc=AAB class=later")
edit("disagree.log", "LATCH-OFFSET pass=1", "disagree=4", "disagree=3")
drop("losttrial.log", "LATCH-TRIAL pass=1")
drop("lostoffset.log", "LATCH-OFFSET pass=2")
drop("lostpass2.log", "LATCH-RESULT pass=2")
drop("lostlatency.log", "LATCH-CAL irq_latency_ns")
drop("loststore.log", "LATCH-INFO underflow_events")
write("nostore.log", [s for s in run(parity=False)
                      if not s.startswith("LATCH-INFO underflow_events")])
edit("badgap.log", "LATCH-CAL poll_gap_ns_max", "=700", "=-700")
edit("gaponly.log", "LATCH-CAL irq_latency_ns", "1500", "unavailable (x)")
i = good.index("LATCH-CAL poll_gap_ns_max=700")
write("twogaps.log", good[:i] + good[i:i + 1] + good[i:])
edit("result.log", "LATCH-RESULT pass=2", "w_ns=-3999", "w_ns=-399")
drop("lostseq.log", "LATCH-SEQ pass=2")
drop("lostparity.log", "LATCH-PARITY pass=1 o_lines=-4.000")
drop("lostdependent.log", "LATCH-PARITY pass=2 dependent")
write("lastpairlost.log", [s for s in good if not s.startswith(("LATCH-SEQ pass=2",
                                                            "LATCH-PARITY pass=2"))])
edit("seqend.log", "LATCH-SEQ pass=1", "f1_last=7", "f1_last=8")
edit("seqextra.log", "LATCH-SEQ pass=1", "extra=100", "extra=110")
edit("seqshift.log", "LATCH-SEQ pass=1", "extra=100", "extra=010")
edit("depends.log", "LATCH-PARITY pass=1", "depends=0", "depends=1")
edit("dependent.log", "LATCH-PARITY pass=2 dependent", "offsets=0", "offsets=1")
i = next(i for i, s in enumerate(good) if s.startswith("LATCH-PARITY pass=2 o_lines=-2.000"))
split = re.sub(r"(even|odd)", lambda m: {"even": "odd", "odd": "even"}[m.group(0)], good[i])
write("split.log", good[:i] + [" ".join(split.split()[:3] + split.split()[8:13] +
                                        split.split()[3:8] + split.split()[13:])] + good[i + 1:])
write("twoseq.log", good[:i] + [next(s for s in good if s.startswith("LATCH-SEQ"))] + good[i:])
edit("malformed.log", "LATCH-CAL frames", "t_ns_median=1", "t_ns_median=x")
write("two.log", good + good)
# Lines that repeat a figure of another, or of the app.
edit("clock.log", "LATCH-INFO core_hz", "core_hz=996000000", "core_hz=99600000")
edit("frames.log", "LATCH-CAL frames", "frames=600", "frames=60")
edit("order.log", "LATCH-CAL frames", "t_ns_max=1312500", "t_ns_max=131250")
edit("offmany.log", "LATCH-CAL frames", "off_by_a_line=0", "off_by_a_line=601")
edit("linens.log", "LATCH-CAL frames", "line_ns=1000", "line_ns=100")
edit("offline.log", "LATCH-CAL frames", "off_by_a_line=0", "off_by_a_line=1")
edit("crcclass.log", "LATCH-TRIAL pass=2", "class=next", "class=mixed")
edit("offsetorder.log", "LATCH-OFFSET pass=1 o_lines=-4", "o_lines=-4.000", "o_lines=-40.000")


def offsets_only(old, new):
    """A log without trial lines, one field of its control offset changed."""
    lines = run(trials=False)
    i = next(i for i, s in enumerate(lines) if s.startswith("LATCH-OFFSET"))
    assert old in lines[i], (old, lines[i])
    lines[i] = lines[i].replace(old, new, 1)
    return lines


write("sum.log", offsets_only("never=0", "never=1"))
write("disagreemany.log", offsets_only("disagree=4", "disagree=5"))
write("wrange.log", offsets_only("w_ns_min=-16000", "w_ns_min=-1600"))
write("wfar.log", offsets_only("w_ns_min=-16000", "w_ns_min=-160000"))


def setup(flags="1 0 1 0 0 1"):
    names = ("frame_done", "frame_done_en", "vsync", "vsync_en", "underflow", "underflow_en")
    new = ["LATCH-SETUP write=1 buf=A ns=9000000",
           "LATCH-SETUP write=2 buf=B ns=16660000",
           "LATCH-SETUP write=3 buf=A ns=16670000",
           "LATCH-SETUP flags wait_ms=100 ctrl1=0x%08x " % sum(
               bit for bit, v in zip((0x200, 0x2000, 0x100, 0x1000, 0x400, 0x4000),
                                     flags.split()) if v == "1") +
           " ".join("%s=%s" % p for p in zip(names, flags.split()))]
    return good[:3] + (from_app(new) if "x" not in flags else new) + good[3:]


write("setup.log", setup())
write("setupno.log", setup("0 0 1 0 0 1"))
write("setupunder.log", setup("0 0 0 0 0 0"))
write("setupon.log", setup("1 1 1 0 0 1"))
write("setuplost.log", [s for s in setup() if "write=2" not in s])
write("setupnoflags.log", [s for s in setup() if "SETUP flags" not in s])
write("setupbad.log", setup("x 0 1 0 0 1"))
write("setuptwice.log", setup()[:4] + setup()[3:])
write("setupwait.log", [s.replace("wait_ms=100", "wait_ms=10") for s in setup()])
write("setupctrl.log", [s.replace("frame_done=1", "frame_done=0") for s in setup()])
EOF
python3 -I "$dir/gen.py" "$dir" "$here/../tests/board/rt1170_latch_probe/src/main.c" || exit 1

# ok NAME LOG...: exit 0, output in $dir/out.
ok() {
    name=$1
    shift
    (cd "$dir" && python3 -I "$report" --date 2026-12-30 "$@" >out 2>err)
    rc=$?
    [ "$rc" -eq 0 ] || fail "$name: exit $rc: $(cat "$dir/err")"
}
has() {
    grep -qF -- "$1" "$dir/out" || fail "output lacks: $1"
}
lacks() {
    ! grep -qF -- "$1" "$dir/out" || fail "output has: $1"
}
# refused NAME REASON ARGS...: exit 1, the reason on stderr, nothing on stdout.
refused() {
    name=$1 reason=$2
    shift 2
    (cd "$dir" && python3 -I "$report" --date 2026-12-30 "$@" >out 2>err)
    rc=$?
    [ "$rc" -eq 1 ] || fail "$name: exit $rc, not 1"
    [ ! -s "$dir/out" ] || fail "$name: output on stdout"
    grep -qF -- "$reason" "$dir/err" || fail "$name: stderr: $(cat "$dir/err")"
}

# A latch point: last all-next write of pass 2 is -3999 ns, latency 1500 ns.
ok found found.log
has '# RT1170 eLCDIF latch probe, 2026-12-30'
has '| found.log | 600 | 1312000 | 1311500 | 1312500 | 0 | 1000 |'
has '| 2 | -2.000 | -2000 | -1999 | 2 | 1 | 1 | 0 | 0 | 2 |'
has '| found.log | 2 | 2499 | 1500 | the frame-done event |'
has 'checked against the trials'
lacks 'Spread of g'
# The first no-next write is at 0 ns: -(0 + 1500), widened by 700 + 40.
has '| found.log | 2 | -1500 to 2499 | 700 | 40 | -2240 to 2499 | - |'
cp "$dir/out" "$dir/found.out"

ok 'no latency' nolat.log
has '| nolat.log | 2 | 3999 | unavailable | relative to the callback (latency not subtracted) |'
has '| nolat.log | 2 | 0 to 3999 | - | 40 | none | irq_latency_ns is unavailable |'

# Without the poll interval or the store time there is no widened window, and
# the rest of the report is the same.
ok 'no poll interval' nogap.log
has '| nogap.log | 2 | 2499 | 1500 | the frame-done event |'
has '| nogap.log | 2 | -1500 to 2499 | - | 40 | none | no poll_gap_ns_max line in the log |'
sed -e 's/nogap\.log/withgap.log/' -e '/^## Window of/,$d' "$dir/out" >"$dir/a"
ok 'with a poll interval' withgap.log
sed '/^## Window of/,$d' "$dir/out" | cmp -s - "$dir/a" ||
    fail 'the poll interval changes the rest of the report'
ok 'no store time' nostore.log
has '| nostore.log | 2 | -1500 to 2499 | 700 | - | none | no store_ns_max in the log |'
refused 'lost poll interval' 'no LATCH-CAL poll_gap_ns_max= line' lostgap.log
refused 'lost store time' 'no LATCH-INFO underflow_events= line' loststore.log
refused 'poll interval 0' 'malformed line' zerogap.log
refused 'negative poll interval' 'malformed line' badgap.log
refused 'poll interval without latency' 'without an irq_latency_ns figure' gaponly.log
refused 'second poll interval' 'second poll_gap_ns_max line' twogaps.log

# Even and odd frames. found.log has one trial of each class in pass 2: too few
# to depend on anything, but listed.
ok 'even and odd' found.log
has '| found.log | 2 | -2.000 | 1 of 1 | 0 of 1 | no |'
ok 'alternating' alternates.log
has '| alternates.log | 2 | -3.000 | 2 of 2 | 0 of 2 | **yes** |'
has '| alternates.log | 2 | -2.000 | 2 of 2 | 0 of 2 | **yes** |'
lacks '| alternates.log | 2 | -1.000 | 0 of'
has '| alternates.log | 2 | -500 to 2497 | 700 | 40 | -1240 to 2497 | - |'
ok 'no split offset' none.log
has '| none.log | all | none | - | - | no |'
ok 'log without parity lines' old.log found.log
has '**old.log has no LATCH-SEQ and LATCH-PARITY lines**'
lacks '**found.log has no'
has '| old.log | 2 | 2499 | 1500 | the frame-done event |'
refused 'lost sequence line' 'LATCH-SEQ or LATCH-PARITY line is missing' lostseq.log
refused 'lost parity line' 'LATCH-PARITY lines are missing' lostparity.log
refused 'lost count of offsets' 'LATCH-SEQ or LATCH-PARITY line is missing' lostdependent.log
refused 'parity of pass 2 lost' 'LATCH-SEQ or LATCH-PARITY line is missing' lastpairlost.log
refused 'sequence end' 'the sequence ends at' seqend.log
refused 'sequence length' 'do not fit 3 offsets' seqextra.log
refused 'sequence shifted' 'the sequence ends at' seqshift.log
refused 'depends differs' 'depends=1 does not follow' depends.log
refused 'dependent_offsets differs' 'the lines give 0' dependent.log
refused 'split differs' 'another split' split.log
refused 'second sequence' 'second LATCH-SEQ pass=1' twoseq.log

# Mixed trials: an offset with any is never the first one not in time.
ok 'mixed' mixed.log
has '| 2 | -3.000 | -3000 | -2997 | 4 | 0 | 0 | 0 | 4 | 4 |'
has '| mixed.log | 2 | -500 to 2497 | 700 | 40 | -1240 to 2497 | - |'
refused 'a mixed offset taken for a late one' 'does not follow' mixedold.log
ok 'never' never.log
has '| 2 | -2.000 | -2000 | -1997 | 4 | 0 | 0 | 4 | 0 | 4 |'
has '| never.log | 2 | 500 to 2497 | 700 | 40 | -240 to 2497 | - |'
ok 'only mixed' mixedonly.log
has '| mixedonly.log | 2 | - | - | no figure: only_mixed_without_next |'
ok 'mixed before all next' mixedinside.log
has '| mixedinside.log | 1 | - | - | no figure: not_monotonic |'

ok 'none' none.log
has '| none.log | 1 | - | - | none: no_offset_without_next |'
has '| none.log | 1 | - | - | no figure: no_offset_without_next |'
has '| none.log | 1 | - | - | - | - | no figure: no_offset_without_next |'

ok 'no trials' notrials.log
has 'not checked (no trial lines)'
has 'Counts not checked'
has '| notrials.log | 2 | 2499 | 1500 | the frame-done event |'

ok 'several logs' found.log second.log nolat.log none.log
has '| second.log | 2 | 6499 | 1500 | the frame-done event |'
has '| the frame-done event | 2 of 4 | 2499 | 6499 | 4000 |'
has '| the callback | 1 of 4 | 3999 | 3999 | 0 |'

ok 'several without a figure' none.log none.log
has 'No log gives a figure.'

ok 'LF ends' lf.log
sed 's/lf\.log/found.log/' "$dir/out" | cmp -s - "$dir/found.out" || fail 'LF ends change the report'
ok 'noise' noise.log
sed 's/noise\.log/found.log/' "$dir/out" | cmp -s - "$dir/found.out" || fail 'noise changes the report'

# The set-up lines: shown when present, and nothing else changes.
! grep -qF '## Set-up' "$dir/found.out" || fail 'a set-up section without the lines'
ok 'set-up lines' setup.log
has '| setup.log | 9000000 | 16660000 | 16670000 | 100 | 1 (0) | 1 (0) | 0 (1) | yes |'
sed -e '/^## Set-up$/,/^## Frame period$/{/^## Frame period$/!d;}' \
    -e 's/setup\.log/found.log/' "$dir/out" | cmp -s - "$dir/found.out" ||
    fail 'the set-up lines change the rest of the report'
ok 'set-up readings' setupno.log setupunder.log setupon.log found.log
has '| 0 (0) | 1 (0) | 0 (1) | no |'
has '| 0 (0) | 0 (0) | 0 (0) | not settled (an underflow was handled) |'
has '| 1 (1) | 1 (0) | 0 (1) | not settled (interrupt on) |'
lacks '| found.log | 9000000'
refused 'lost set-up write' 'LATCH-SETUP lines are missing' setuplost.log
refused 'lost set-up flags' 'LATCH-SETUP lines are missing' setupnoflags.log
refused 'malformed set-up line' 'malformed line' setupbad.log
refused 'second set-up write' 'second LATCH-SETUP write=1' setuptwice.log

refused 'cut log' 'no LATCH-DONE' cut.log
refused 'cut early' 'no LATCH-DONE' cutmid.log
refused 'status=fail' 'status=fail' fail.log
refused 'counts differ' 'the trials give next=1' counts.log
refused 'disagree differs' 'the trials give disagree=4' disagree.log
refused 'lost trial' 'trial lines' losttrial.log
refused 'lost offset' 'the header says' lostoffset.log
refused 'lost pass 2' 'pass=2 is missing' lostpass2.log
refused 'lost latency' 'irq_latency_ns' lostlatency.log
refused 'result differs' 'does not follow' result.log
refused 'malformed' 'malformed line' malformed.log
refused 'two runs' 'second' two.log
refused 'one bad log of two' 'no LATCH-DONE' found.log cut.log

refused 'another clock' 'is not sys_clock_hw_cycles_per_sec' clock.log
refused 'another frame count' 'the app measures 600' frames.log
refused 'period out of order' 'out of order' order.log
refused 'too many off by a line' 'more than the frames' offmany.log
refused 'another line time' 'is not t_ns_median / vtotal' linens.log
refused 'off by a line, none far' 'does not go with t_ns_min' offline.log
refused 'class against CRC' 'does not follow from crc=' crcclass.log
refused 'offsets out of order' "not in the app's order" offsetorder.log
refused 'classes do not add up' 'do not add up to n' sum.log
refused 'disagree above n' 'is more than n' disagreemany.log
refused 'write times crossed' 'w_ns_min is above w_ns_max' wrange.log
refused 'write time far from offset' 'not near its offset' wfar.log
refused 'another set-up wait' 'the app waits 100' setupwait.log
refused 'flag against ctrl1' 'does not follow from ctrl1' setupctrl.log

# Usage and read errors: exit 2.
for args in "found.log" "--date 2026-13-01 found.log" "--date 2026-12-30" \
    "--date 2026-12-30 missing.log"; do
    # shellcheck disable=SC2086
    (cd "$dir" && python3 -I "$report" $args >out 2>err)
    rc=$?
    [ "$rc" -eq 2 ] || fail "usage '$args': exit $rc, not 2"
done

if [ "$fails" -ne 0 ]; then
    echo "rt1170-latch-report.test: $fails failures" >&2
    exit 1
fi
echo "rt1170-latch-report.test: all tests passed"
