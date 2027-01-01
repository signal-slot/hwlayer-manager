#!/usr/bin/env python3
"""Damages every LATCH- line of synthetic eLCDIF latch-probe logs, one damage
per copy, and checks that rt1170-latch-report.py refuses the copy or prints what
it prints for the whole log. Then one made-up damage for every check of the
reader, which it must refuse for that reason. Run by
rt1170-latch-log-damage.test.sh; see rt1170-latch-log-damage-README.md.

Usage: rt1170-latch-log-damage.py READER APP_MAIN_C WORK_DIR [--list]

The logs are made up: their line formats are the printk calls of the app's
main.c. --list also prints every copy that changes the report within a known
limit.
"""
import collections
import contextlib
import importlib.util
import io
import multiprocessing
import os
import re
import sys

sys.dont_write_bytecode = True

MARK = "LATCH-"
DATE = "2027-01-01"

CLASSES = ("next", "later", "never", "mixed", "bad")
CRC = {"next": "ABB", "later": "AAB", "never": "AAA", "mixed": "A?B", "bad": "ABB"}
# Made up: a line of the panel, the frame period (1312 lines), the clock.
LINE_NS, PERIOD_NS, HZ = 12703, 16666000, 996000000
COARSE_REPS = FINE_REPS = 4

# ---- The generator ----

STRING = r'"(?:[^"\\\n]|\\.)*"'
STRINGS = r"((?:(?:%s|PRId64)\s*)+)" % STRING


class App:
    def __init__(self, source):
        self.source = source
        self.formats = []
        for m in re.finditer(r"\bprintk\(\s*" + STRINGS, source):
            parts = re.findall(r"(%s)|PRId64" % STRING, m.group(1))
            self.formats.append("".join(p[1:-1] if p else "d" for p in parts)
                                .replace("\\n", "\n"))

    def text(self, prefix, *args):
        """The one printk format starting with prefix, filled in."""
        found = [f for f in self.formats if f.startswith(prefix)]
        if len(found) != 1:
            sys.exit("FAIL: %d printk formats start with %r" % (len(found), prefix))
        return found[0] % args

    def line(self, prefix, *args):
        s = self.text(prefix, *args)
        if not s.endswith("\n"):
            sys.exit("FAIL: no line end in the printk format %r" % prefix)
        return s[:-1]

    def define(self, name):
        m = re.search(r"^#define %s\s+([0-9]+)u?\b" % name, self.source, re.M)
        if not m:
            sys.exit("FAIL: no #define %s in the app" % name)
        return int(m.group(1))

    def coarse(self):
        m = re.search(r"\bcoarse_lines\[\] = \{(.*?)\};", self.source, re.S)
        if not m:
            sys.exit("FAIL: no coarse_lines[] in the app")
        return [int(v) for v in re.findall(r"-?[0-9]+", m.group(1))]


def lines_str(o):
    """An offset in 1/8 lines, as the app's lines_str()."""
    return "%s%d.%03d" % ("-" if o < 0 else "", abs(o) // 8, abs(o) % 8 * 125)


def depends(split):
    n, m = (sum(split[q].values()) for q in (0, 1))
    return n >= 2 and m >= 2 and any(
        4 * abs(split[0][c] * m - split[1][c] * n) >= 3 * n * m for c in CLASSES)


def one_pass(app, p, offsets, trials):
    """offsets: (offset in 1/8 lines, the classes of its trials). Returns the
    lines and (w_ns_min, w_ns_max) of every offset."""
    out, n = [], len(offsets)
    reps = len(offsets[0][1])
    frames, extras = app.define("TRIAL_FRAMES"), app.define("EXTRA_FRAMES")
    x, need, extra = app.define("SEQ_SEED"), extras, ""
    for i in range(n):  # pick_extra()
        x = (x * 1103515245 + 12345) % (1 << 32)
        take = (x >> 16) % (n - i) < need
        extra += "1" if take else "0"
        need -= take
    f1, numbers = 1000 * p, {}
    for rep in range(reps):
        for i in range(n):
            f1 += frames + int(extra[i])
            numbers[i, rep] = f1
    ws = {(i, rep): offsets[i][0] * LINE_NS // 8 + 137 + 211 * ((rep + i) % reps)
          for i in range(n) for rep in range(reps)}
    # CUR_BUF at F1 to F3: B from F1 in even repeats, from F2 in odd ones.
    curs = ["ABB" if rep % 2 else "BBB" for rep in range(reps)]
    if trials:
        for rep in range(reps):
            for i, (o, classes) in enumerate(offsets):
                w, c = ws[i, rep], classes[rep]
                out.append(app.text("LATCH-TRIAL ", p, lines_str(o), rep, w, w) +
                           app.text("%d", w + 9000) +
                           app.line(" cur=", curs[rep], CRC[c], c))
    out.append(app.line("LATCH-SEQ ", p, 1, frames, extra, frames * n + extras,
                        numbers[0, 0], numbers[n - 1, reps - 1]))
    times, splits = [], []
    for i, (o, classes) in enumerate(offsets):
        mine = [ws[i, rep] for rep in range(reps)]
        times.append((min(mine), max(mine)))
        disagree = sum(any(a == "B" and b == "A" for a, b in zip(curs[rep], CRC[c]))
                       for rep, c in enumerate(classes))
        out.append(app.line("LATCH-OFFSET ", p, lines_str(o), reps,
                            *[classes.count(c) for c in CLASSES], disagree,
                            sum(cur[0] == "B" for cur in curs), *times[-1]))
        splits.append([{c: sum(numbers[i, rep] % 2 == q and classes[rep] == c
                               for rep in range(reps)) for c in CLASSES} for q in (0, 1)])
    for (o, _), split in zip(offsets, splits):
        s = app.text("LATCH-PARITY pass=%d o_lines", p, lines_str(o))
        for q in ("even", "odd"):
            for c in CLASSES:
                s += app.text(" %s_%s", q, c, split[q == "odd"][c])
        out.append(s + app.line(" depends=", depends(split)))
    out.append(app.line("LATCH-PARITY pass=%d dependent", p, sum(map(depends, splits))))
    return out, times


def log(app, trials=True, setup=True, latency=True, figure=True, off=0):
    """A complete log of one run. figure False: pass 1 gives none, pass 2 is
    skipped. off: frames off by a line."""
    coarse = app.coarse()
    fine = app.define("FINE_OFFSETS")
    vtotal = round(PERIOD_NS / LINE_NS)
    out = [app.line("LATCH-BOOT "),
           app.line("LATCH-PROBE v1", "mimxrt1170_evk@B/mimxrt1176/cm7", "himax,hx8394",
                    720, 1280, vtotal, len(coarse), COARSE_REPS, fine, FINE_REPS),
           app.line("LATCH-INFO display=", "display", 1, "panel", 1),
           app.line("LATCH-INFO core_hz=", HZ, HZ, 62000000),
           app.line("LATCH-INFO dwt ", 0, 0, 0x40000001, 4012),
           app.line("LATCH-INFO buffers", 0x80000000, 0x801c2000),
           app.line("LATCH-INFO at=start", 45012)]
    if setup:
        for i, (buf, ns) in enumerate((("A", 9012345), ("B", 16661234), ("A", 16670987))):
            out.append(app.line("LATCH-SETUP write=", i + 1, buf, ns))
        # frame done and VSYNC set, their interrupts off, underflow's on.
        out.append(app.line("LATCH-SETUP flags", app.define("SETUP_WAIT_MS"), 0x00074300,
                            1, 0, 1, 0, 0, 1))
    frames = app.define("CAL_FRAMES")
    out += [app.line("LATCH-CAL frames=", frames, PERIOD_NS - 1893, PERIOD_NS,
                     PERIOD_NS + (3 * LINE_NS if off else 2117), off, LINE_NS),
            app.line("LATCH-CAL vsync_after_done n=", frames, 211000, 212000, 213000),
            app.line("LATCH-CAL crc_a=", 0x1234abcd, 0x4321dcba, 1, 1)]
    if latency:
        out += [app.line("LATCH-CAL irq_latency_ns=%", 1497),
                app.line("LATCH-CAL poll_gap_ns_max=", 736)]
    else:
        out.append(app.line("LATCH-CAL irq_latency_ns=unavailable"))
    nxt, later = ["next"] * COARSE_REPS, ["later"] * COARSE_REPS
    if figure:
        # All next up to -4 lines, mixed at -2, none next from -1 line.
        rows = [(8 * c, nxt if c <= -4 else ["mixed"] * COARSE_REPS if c == -2 else later)
                for c in coarse]
    else:
        rows = [(8 * c, nxt) for c in coarse]
    lines, times = one_pass(app, 1, rows, trials)
    out += lines + [app.line("LATCH-CUR n=", COARSE_REPS, -1000, 1000)]
    if not figure:
        out += [app.line("LATCH-RESULT pass=%d none", 1, "no_offset_without_next", 1),
                app.line("LATCH-INFO pass=2 skipped")]
    else:
        result = "LATCH-RESULT pass=%d last"
        out.append(app.line(result, 1, times[coarse.index(-4)][1], times[coarse.index(-1)][0]))
        # Pass 2 from -4 to -1 line: all next up to -3.25, split at -2.875 and
        # -2.5, mixed at -2.125, none next from -1.75.
        half = ["next", "later"] * (FINE_REPS // 2)
        classes = [nxt, nxt, nxt, half, ["next"] * 2 + ["later"] * 2,
                   ["mixed"] * FINE_REPS] + [later] * (fine - 6)
        step = 3 * 8 // (fine - 1)
        lines, times = one_pass(app, 2, [(-32 + i * step, c) for i, c in enumerate(classes)],
                                trials)
        out += lines + [app.line(result, 2, times[2][1], times[6][0])]
    out += [app.line("LATCH-INFO underflow_events=", 3, 48),
            app.line("LATCH-INFO at=end", 395012),
            app.line("LATCH-DONE status=%s", "ok")]
    return out


FORMS = {
    "full": {},
    "notrials": {"trials": False},
    "nolatency": {"setup": False, "latency": False, "off": 12},
    "nofigure": {"figure": False},
}

# ---- The known limits ----
# A digit removed or changed that changes the report: (forms, line, fields). The
# reasons are in the README; a change there goes here too.
ALL = tuple(FORMS)
NOTRIALS = ("notrials",)
LIMITS = (
    (ALL, "LATCH-PROBE", ("board", "panel", "output")),
    (ALL, "LATCH-INFO core_hz=", ("core_hz",)),
    (ALL, "LATCH-INFO underflow_events=", ("underflow_events", "store_ns_max")),
    (ALL, "LATCH-SETUP write=", ("ns",)),
    (ALL, "LATCH-CAL frames=", ("t_ns_min", "t_ns_median", "t_ns_max", "off_by_a_line",
                                "line_ns")),
    (ALL, "LATCH-CAL irq_latency_ns=", ("irq_latency_ns",)),
    (ALL, "LATCH-CAL poll_gap", ("poll_gap_ns_max",)),
    (NOTRIALS, "LATCH-OFFSET", ("disagree", "w_ns_min", "w_ns_max")),
)

# ---- Damage ----


def numbers(line):
    """(field, start of the digits, end) of every number after the keyword."""
    for token in list(re.finditer(r"\S+", line))[1:]:
        text, base = token.group(0), token.start()
        key, eq, value = text.partition("=")
        if eq:
            base += len(key) + 1
        else:
            key, value = text, text
        for m in re.finditer(r"0x([0-9a-f]+)|([0-9]+)", value):
            group = 1 if m.group(1) else 2
            yield key, base + m.start(group), base + m.end(group)


def copies(lines):
    """(line number, way, field, damaged lines) of every damaged copy."""
    for i, line in enumerate(lines):
        if MARK not in line:
            continue
        before, after = lines[:i], lines[i + 1:]
        yield i, "removed", None, before + after
        yield i, "doubled", None, before + [line, line] + after
        if after and after[0] != line:
            yield i, "swapped", None, before + [after[0], line] + after[1:]
        half = line[:len(line) // 2]
        # The rest of the line lost, and with it the line end or not.
        yield i, "cut", None, before + [half] + after
        if after:
            yield i, "cut, joined", None, before + [half + after[0]] + after[1:]
        for field, start, end in numbers(line):
            # The first digit of the number, and its last: removed, or another.
            for at in sorted({start, end - 1}):
                yield i, "digit removed", field, before + [line[:at] + line[at + 1:]] + after
                if line[at] in "0123456789":
                    other = str((int(line[at]) + 1) % 10)
                    yield (i, "digit changed", field,
                           before + [line[:at] + other + line[at + 1:]] + after)


# ---- One damage for every check of the reader ----


def sub(prefix, old, new, count=1):
    """Replaces in the first `count` lines that start with prefix."""
    def edit(lines):
        left, out = count, []
        for s in lines:
            if left and s.startswith(prefix):
                assert old in s, (prefix, old, s)
                s, left = s.replace(old, new, 1), left - 1
            out.append(s)
        assert left < count, prefix
        return out
    return edit


def drop(*prefixes):
    def edit(lines):
        out = [s for s in lines if not s.startswith(prefixes)]
        assert len(out) < len(lines), prefixes
        return out
    return edit


def twice(prefix):
    def edit(lines):
        i = next(i for i, s in enumerate(lines) if s.startswith(prefix))
        return lines[:i + 1] + lines[i:]
    return edit


def append(prefix, text):
    """Adds text to the end of the first line that starts with prefix."""
    def edit(lines):
        i = next(i for i, s in enumerate(lines) if s.startswith(prefix))
        return lines[:i] + [lines[i] + text] + lines[i + 1:]
    return edit


def field(prefix, name, value, count=1):
    """Sets name= in the first `count` lines that start with prefix."""
    def edit(lines):
        left, out = count, []
        for s in lines:
            if left and s.startswith(prefix):
                s, n = re.subn(r"(?<= %s=)[^ ]+" % name, str(value), s)
                assert n == 1, (prefix, name)
                left -= 1
            out.append(s)
        assert left < count, prefix
        return out
    return edit


def checks():
    """(form, reason the reader must give, damage)."""
    p1 = "LATCH-OFFSET pass=1 o_lines=-656.000"
    # The control offset without its trials' help: notrials form.
    rows = [("LATCH-DONE", "no LATCH-DONE"), ("LATCH-PROBE", "no LATCH-PROBE header"),
            ("LATCH-CAL frames", "no LATCH-CAL frames="),
            ("LATCH-CAL irq", "no LATCH-CAL irq_latency_ns="),
            ("LATCH-CAL poll", "no LATCH-CAL poll_gap_ns_max="),
            ("LATCH-INFO core_hz", "no LATCH-INFO core_hz="),
            ("LATCH-INFO underflow", "no LATCH-INFO underflow_events="),
            ("LATCH-RESULT pass=1", "no LATCH-RESULT pass=1"),
            ("LATCH-RESULT pass=2", "pass=2 is missing"),
            ("LATCH-SETUP write=2", "LATCH-SETUP lines are missing"),
            ("LATCH-SEQ pass=2", "LATCH-SEQ or LATCH-PARITY line is missing"),
            (p1.replace("OFFSET", "PARITY"), "LATCH-PARITY lines are missing"),
            (p1, "the header says")]
    for prefix, reason in rows:
        yield "full", reason, drop(prefix)
    for prefix, reason in (("LATCH-PROBE", "second header"), ("LATCH-DONE", "second LATCH-DONE"),
                           ("LATCH-INFO core_hz", "second core_hz"),
                           ("LATCH-INFO underflow", "second underflow_events"),
                           ("LATCH-SETUP write=1", "second LATCH-SETUP write=1"),
                           ("LATCH-SETUP flags", "second LATCH-SETUP flags"),
                           ("LATCH-CAL frames", "second frame period"),
                           ("LATCH-CAL irq", "second irq_latency_ns"),
                           ("LATCH-CAL poll", "second poll_gap_ns_max"),
                           ("LATCH-TRIAL", "second trial"), (p1, "second LATCH-OFFSET"),
                           ("LATCH-SEQ pass=1", "second LATCH-SEQ"),
                           ("LATCH-PARITY pass=1 dependent", "second LATCH-PARITY pass=1 dep"),
                           ("LATCH-PARITY pass=1 o", "second LATCH-PARITY pass=1 o_lines"),
                           ("LATCH-RESULT pass=1", "second LATCH-RESULT")):
        yield "full", reason, twice(prefix)
    for prefix in ("LATCH-PROBE", "LATCH-DONE", "LATCH-INFO core_hz",
                   "LATCH-INFO underflow", "LATCH-SETUP write", "LATCH-SETUP flags",
                   "LATCH-CAL frames", "LATCH-CAL irq", "LATCH-CAL poll", "LATCH-TRIAL",
                   "LATCH-OFFSET", "LATCH-SEQ", "LATCH-PARITY pass=1 dependent",
                   "LATCH-PARITY pass=1 o", "LATCH-RESULT"):
        yield "full", "malformed line", append(prefix, " x")
    yield "full", "status=fail", sub("LATCH-DONE", "ok", "fail")
    yield ("full", "LATCH-ERROR line in a run with status=ok",
           lambda lines: lines[:-1] + ["LATCH-ERROR 1 bad trials"] + lines[-1:])
    yield ("full", "without an irq_latency_ns figure",
           sub("LATCH-CAL irq", "=1497", "=unavailable (x)"))
    yield ("nofigure", "pass=2 is present", lambda lines: lines[:-1] +
           ["LATCH-RESULT pass=2 none reason=x monotonic=1"] + lines[-1:])
    yield ("nofigure", "lines without its LATCH-RESULT", lambda lines: lines[:-1] +
           [next(s for s in lines if s.startswith(p1)).replace("pass=1", "pass=2")] +
           lines[-1:])
    yield ("nofigure", "lines without a LATCH-RESULT", lambda lines: lines[:-1] +
           [next(s for s in lines if s.startswith("LATCH-SEQ")).replace("pass=1", "pass=2")] +
           lines[-1:])
    yield "full", "does not follow from its LATCH-OFFSET", sub("LATCH-RESULT pass=2",
                                                             "w_ns=-", "w_ns=-1")
    # The set-up, calibration and clock lines against each other and the app.
    yield "full", "is not sys_clock", field("LATCH-INFO core_hz", "core_hz", 99600000)
    yield "full", "the app waits", field("LATCH-SETUP flags", "wait_ms", 10)
    yield "full", "does not follow from ctrl1", field("LATCH-SETUP flags", "frame_done", 0)
    yield "full", "the app measures", field("LATCH-CAL frames", "frames", 60)
    yield "full", "out of order", field("LATCH-CAL frames", "t_ns_max", PERIOD_NS - 1)
    yield "full", "more than the frames", field("LATCH-CAL frames", "off_by_a_line", 601)
    yield "full", "is not t_ns_median / vtotal", field("LATCH-CAL frames", "line_ns", 1270)
    yield "full", "does not go with t_ns_min", field("LATCH-CAL frames", "off_by_a_line", 1)
    yield "full", "does not go with t_ns_min", field("LATCH-CAL frames", "t_ns_min", 1666)
    # The offset lines, each by itself.
    yield ("full", "not in the app's order", lambda lines: sub(
        "LATCH-OFFSET pass=1 o_lines=-256.000", "-256.000", "-700.000")(lines))
    yield "notrials", "do not add up", field(p1, "never", 1)
    yield "notrials", "is more than n", field(p1, "disagree", 5)
    yield "notrials", "is more than n", field(p1, "cur_f1_b", 5)
    yield "notrials", "is above w_ns_max", field(p1, "w_ns_min", -1)
    yield "notrials", "not near its offset", field(p1, "w_ns_min", -83330000)
    yield "notrials", "not near its offset", field(p1, "w_ns_max", -833)
    # The trials against the offset lines.
    yield ("full", "does not follow from crc",
           sub("LATCH-TRIAL", "class=next", "class=mixed"))
    yield ("full", "have no LATCH-OFFSET", lambda lines: lines[:-1] + [
        next(s for s in lines if s.startswith("LATCH-TRIAL")).replace("-656.000", "-657.000")]
        + lines[-1:])
    yield "full", "trial lines, not rep 0", drop("LATCH-TRIAL pass=2 o_lines=-4.000 rep=1")
    yield "full", "the trials give disagree", field(p1, "disagree", 3)
    # The sequence and parity lines.
    yield "full", "do not fit 26 offsets", field("LATCH-SEQ pass=1", "round_frames", 164)
    yield "full", "the sequence ends at", field("LATCH-SEQ pass=1", "f1_last", 1)
    parity = p1.replace("OFFSET", "PARITY")
    yield ("full", "no LATCH-PARITY line", sub(parity, "-656.000", "-657.000"))
    yield "full", "does not fit the LATCH-OFFSET", field(parity, "even_bad", 1)

    def other_split(lines):
        """Moves one trial of each parity to the other class: the sums stay."""
        s = next(s for s in lines if s.startswith("LATCH-PARITY pass=2 o_lines=-2.875"))
        f = {k: int(v) for k, v in re.findall(r"((?:even|odd)_\w+)=([0-9]+)", s)}
        a, b = ("next", "later") if f["even_next"] and f["odd_later"] else ("later", "next")
        new = s
        for k, d in (("even_" + a, -1), ("even_" + b, 1), ("odd_" + a, 1), ("odd_" + b, -1)):
            new = new.replace(" %s=%d" % (k, f[k]), " %s=%d" % (k, f[k] + d))
        return [new if x == s else x for x in lines]
    yield "full", "another split", other_split
    yield "full", "does not follow from the counts", field(parity, "depends", 1)
    yield "full", "the lines give", field("LATCH-PARITY pass=1 dependent", "dependent_offsets", 1)


# ---- Running the reader ----


def run(reader, path, lines):
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        try:
            rc = reader.main(["--date", DATE, path])
        except Exception as e:  # a traceback is a failure, not a refusal
            rc = "exception %r" % e
    return rc, out.getvalue(), err.getvalue()


WORK = {}


def try_one(job):
    form, index = job
    reader, directory, forms = WORK["reader"], WORK["dir"], WORK["forms"]
    i, way, name, damaged = forms[form][1][index]
    # The report names the log file, so every copy of a form has one name.
    sub_dir = os.path.join(directory, str(os.getpid()))
    os.makedirs(sub_dir, exist_ok=True)
    rc, out, err = run(reader, os.path.join(sub_dir, form + ".log"), damaged)
    if rc == 1 and not out and err.strip():
        result = "refused"
    elif rc == 0 and out == forms[form][0]:
        result = "same"
    elif rc == 0:
        result = "changed"
    else:
        result = "neither: exit %s, stderr %r" % (rc, err)
    return form, i, way, name, result


def main(argv):
    reader_path, source, directory = argv[:3]
    spec = importlib.util.spec_from_file_location("reader", reader_path)
    reader = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(reader)
    with open(source) as f:
        app = App(f.read())
    forms = {}
    for form, options in FORMS.items():
        text = log(app, **options)
        rc, out, err = run(reader, os.path.join(directory, form + ".log"), text)
        if rc != 0:
            print("FAIL: the whole log, form %s, is not accepted: %s" % (form, err))
            return 1
        forms[form] = (out, list(copies(text)), text)
    WORK.update(reader=reader, dir=directory, forms=forms)
    jobs = [(form, n) for form in ALL for n in range(len(forms[form][1]))]
    # fork: the workers inherit WORK.
    with multiprocessing.get_context("fork").Pool() as pool:
        results = pool.map(try_one, jobs, chunksize=50)

    tally, fails, used = collections.Counter(), [], set()
    for form, i, way, name, result in results:
        line = forms[form][2][i]
        if result == "changed" and way.startswith("digit"):
            for k, (names, prefix, fields) in enumerate(LIMITS):
                if form in names and line.startswith(prefix) and name in fields:
                    result = "limit"
                    used.add((k, name))
                    if "--list" in argv:
                        print("limit: %s, line %d, %s of %s: %s" %
                              (form, i + 1, way, name, line[:60]))
                    break
        tally[result] += 1
        if result not in ("refused", "same", "limit"):
            fails.append("%s, line %d, %s%s: %s: %s" %
                         (form, i + 1, way, " of " + name if name else "", result, line[:100]))
    fails += ["the limit %s %s is not needed: take it out" % (prefix, name)
              for k, (_, prefix, fields) in enumerate(LIMITS) for name in fields
              if (k, name) not in used]
    made = 0
    for form, reason, damage in checks():
        made += 1
        rc, out, err = run(reader, os.path.join(directory, form + ".log"),
                           damage(list(forms[form][2])))
        if rc != 1 or out or reason not in err:
            fails.append("check %r, form %s: exit %s, stderr %r" % (reason, form, rc, err))
    for text in fails[:60]:
        print("FAIL: " + text)
    print("%d damaged logs tried: %d refused, %d with the same report, %d changed within a "
          "known limit; %d targeted damages; %d failures" %
          (len(results), tally["refused"], tally["same"], tally["limit"], made, len(fails)))
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
