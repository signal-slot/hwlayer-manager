#!/usr/bin/env python3
"""Damages every ELCDIF-UF line of complete eLCDIF underflow probe logs, one
damage per copy, and checks that rt1170-elcdif-underflow-report.py refuses the
copy or prints what it prints for the whole log. Run by
rt1170-elcdif-underflow-log-damage.test.sh; see
rt1170-elcdif-underflow-log-damage-README.md.

Usage: rt1170-elcdif-underflow-log-damage.py READER MAIN_C QEMU_LOG WORK_DIR [--list]

--list also prints every copy that changes the report within a known limit.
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

MARK = "ELCDIF-UF"
DATE = "2027-01-01"

# The known limits: a damage that changes the report. (forms, way, line, fields).
# The reasons are in the README; a change there goes here too. No limit may
# change a word of a reading: only its figures.
ALL = ("plain", "underflow", "qemu")
LIMITS = (
    (ALL, "digit", "ELCDIF-UF-PROBE", ("board", "panel")),
    (ALL, "digit", "ELCDIF-UF-INFO core_hz=", ("core_hz",)),
    (ALL, "removed", "ELCDIF-UF-INFO display_blanking_off", (None,)),
    (ALL, "digit", "ELCDIF-UF-INFO display_blanking_off", ("-88",)),
    (ALL, "digit", "ELCDIF-UF-INFO at=start", ("uptime_ms",)),
    (ALL, "digit", "ELCDIF-UF-CAL clean_ns_min=", ("clean_ns_min",)),
    (ALL, "digit", "ELCDIF-UF-CAL buffers=", ("ns_min", "irregular")),
    (ALL, "digit", "ELCDIF-UF-FOLLOW gap=short", ("dur_ns",)),
)

# ---- The synthetic logs. Every number is made up: no board, no measurement ----

HZ, T_CYC = 996000000, 15936000  # core clock; period, 16 ms
CLEAN_CYC = 796800               # D-cache clean, 0.8 ms
FD, UF, FD_EN, UF_EN = 1 << 9, 1 << 10, 1 << 13, 1 << 14
EIGHTHS = (2, 6, 10, 14, 18, 22, 28, 36)
SIZES = dict(flag=3, delay=2, follow=2, natural=12)
FRAMES = 5
A, B = 0x80000000, 0x801c2000


def ns(cycles):
    """As to_ns() of src/main.c."""
    return (cycles * 10**9 + HZ // 2) // HZ


def formats(source):
    """The printk formats of src/main.c as Python % formats."""
    with open(source, encoding="utf-8") as f:
        text = re.sub(r"/\*.*?\*/", "", f.read(), flags=re.S)
    out = []
    for m in re.finditer(r'\bprintk\(\s*((?:(?:"(?:\\.|[^"\\])*"|PRI[du]64)\s*)+)', text):
        parts = re.findall(r'"((?:\\.|[^"\\])*)"|PRI([du])64', m.group(1))
        out.append("".join(s or macro for s, macro in parts).replace("\\n", "\n"))
    return out


def synthetic(source, underflow):
    """One run. The frame-done flag sets while its interrupt is off, an injection
    after a boundary makes the next write return early, and one underflow keeps
    writes a period apart out of step. underflow: real underflows in part 5,
    some during the D-cache clean, followed by an early return; also a blanking
    line, an irregular interval and one trial that was not in step."""
    found = formats(source)

    def pick(prefix, *args):
        got = [f for f in found if f.startswith(prefix)]
        if len(got) != 1:
            sys.exit("%d printk formats of src/main.c start with %r" % (len(got), prefix))
        return (got[0] % args).rstrip("\n")

    made = [250]  # display_write calls: 8 to settle, 2 x 121 to calibrate

    def call(entry, early, ctrl_in=UF_EN):
        """One write entered entry cycles after the anchor."""
        made[0] += 1
        buf, old = "ab"[made[0] % 2], "ab"[(made[0] + 1) % 2]
        left = T_CYC - entry % T_CYC
        dur = CLEAN_CYC + 20000 + made[0] if early else left + 300 + made[0]
        text = pick(" buf=%c", buf, ns(dur), old, old, old if early else buf, buf, ctrl_in, UF_EN)
        return text, dur, left, not early

    def span(name, values):
        if not values:
            return pick(" %s_min=none", name, name)
        return pick(" %s_min=%d", name, ns(min(values)), name, ns(max(values)))

    def inject(pending):
        return pick(" inj=", "ran", UF_EN | (FD if pending else 0), 0, 500)

    def injection(part, n):
        return pick("ELCDIF-UF-INJECTION ", part, n, n, 0, 0, "the handler ran")

    period = ns(T_CYC)
    out = [pick("ELCDIF-UF-BOOT "),
           pick("ELCDIF-UF-PROBE v1", "mimxrt1170_evk@B/mimxrt1176/cm7", "himax,hx8394", 720, 1280,
                0, SIZES["flag"], FRAMES, len(EIGHTHS), SIZES["delay"], SIZES["follow"], 5,
                SIZES["natural"]),
           pick("ELCDIF-UF-INFO display=", "lcdif@40804000", 1, "panel@0", 1),
           pick("ELCDIF-UF-INFO core_hz=", HZ, 62000000, 16134193),
           pick("ELCDIF-UF-INFO dwt ", 0, 0, 0x40000001, 4012),
           pick("ELCDIF-UF-INFO buffers", A, B, 1843200)]
    if underflow:
        out.append(pick("ELCDIF-UF-INFO display_blanking_off", -88))
    out += [pick("ELCDIF-UF-INFO at=start", 45012),
            pick("ELCDIF-UF-INFO settled", 8, UF_EN, B, B),
            pick("ELCDIF-UF-CAL clean_ns_min=", ns(CLEAN_CYC - 900), ns(CLEAN_CYC),
                 ns(CLEAN_CYC + 900)),
            pick("ELCDIF-UF-CAL buffers=", "same", 120, period - 1100,
                 period, 2 * period if underflow else period + 1100, 12 if underflow else 0),
            pick("ELCDIF-UF-CAL buffers=", "other", 120, period - 1200, period, period + 1200, 0),
            pick("ELCDIF-UF-CAL period_ns=", period, 1)]
    cases = 0

    # Part 1
    for rep in range(SIZES["flag"]):
        v = UF_EN | FD
        out.append(pick("ELCDIF-UF-FLAG ", rep, 1, ns((2 * FRAMES + 1) * T_CYC // 2 + 150 + rep),
                        UF_EN, v) + pick(" fd=%d", 1, 0, 0, 0, 0, 1))
        cases += 1
    out.append(pick("ELCDIF-UF-SUMMARY part=flag", SIZES["flag"], 0, 0, SIZES["flag"], 0, 0))

    def delay(part):
        nonlocal cases
        injected = part == "injected"
        done = []  # (dur, left, latched, pending, used)
        for rep in range(SIZES["delay"]):
            for q in EIGHTHS:
                entry = q * T_CYC // 8 + 700 + rep
                locked = not (underflow and rep == 1 and q == 36)
                pending = q > 8
                ctrl = UF_EN | (FD if pending else 0)
                text, dur, left, ok = call(entry, injected and pending, UF_EN if injected else ctrl)
                out.append(pick("ELCDIF-UF-DELAY ", part, q, rep, locked, ns(entry), ns(left)) +
                           text + (inject(pending) if injected else pick(" uf_seen=", 0)))
                done.append((dur, left, ok, pending, locked))
                cases += 1
        n = len(done)
        used = [d for d in done if d[4]]
        if injected:
            out.append(injection(part, n))
        line = pick("ELCDIF-UF-SUMMARY part=%s n=%u unlocked=", part, n, n - len(used))
        line += pick("na") if injected else pick("%u", 0)
        line += pick(" used=", len(used), sum(d[2] for d in used), sum(not d[2] for d in used),
                     sum(d[0] + T_CYC // 16 < d[1] for d in used), sum(d[3] for d in used),
                     sum(d[3] and not d[2] for d in used), sum(not d[3] for d in used),
                     sum(not d[3] and not d[2] for d in used))
        line += span("latched_dur_ns", [d[0] for d in used if d[2]])
        line += span("not_latched_dur_ns", [d[0] for d in used if not d[2]])
        out.append(line)

    delay("control")

    # Part 5
    records = []  # (dur, latched, uf_wait, cb_call, cb_wait)
    for n in range(SIZES["natural"]):
        text, dur, _, ok = call(18 * T_CYC // 8 + 900, underflow and n == 3)
        uf_wait = int(underflow and n == 2)
        cb_call = {1: 12, 5: 1}.get(n, 0) if underflow else 0  # during the clean
        cb_wait = {2: 11, 7: 1}.get(n, 0) if underflow else 0
        records.append((dur, ok, uf_wait, cb_call, cb_wait))
        out.append(pick("ELCDIF-UF-NATURAL n=", n) + text +
                   pick(" ctrl1_after=", UF_EN | (UF if uf_wait else 0), 0, uf_wait, cb_call,
                        cb_wait))
        cases += 1
    waited = sum(r[0] + 18 * T_CYC // 8 + 2000 for r in records)
    out.append(pick("ELCDIF-UF-SUMMARY part=natural", len(records), 1, ns(waited) // 10**6,
                    sum(r[2] for r in records), 0, sum(r[2] for r in records),
                    sum(not r[1] for r in records)) +
               span("dur_ns", [r[0] for r in records]) +
               pick(" cb_writes=", sum(bool(r[3] or r[4]) for r in records),
                    sum(r[3] for r in records), sum(r[4] for r in records)))

    delay("injected")

    # Part 4
    for gap in ("long", "short"):
        part = "follow-" + gap
        by_seq = [0] * 5
        for rep in range(SIZES["follow"]):
            at, prev = 18 * T_CYC // 8 + 800, 0
            for seq in range(5):
                if seq:
                    at = at + 2 * T_CYC if gap == "long" else prev + T_CYC // 8 + 60
                text, dur, left, ok = call(at, seq == 0 or gap == "long")
                by_seq[seq] += not ok
                out.append(pick("ELCDIF-UF-FOLLOW ", gap, rep, seq, 1, ns(at - prev), ns(left)) +
                           text + (inject(True) if seq == 0 else ""))
                prev = at + dur
            cases += 1
        out.append(injection(part, SIZES["follow"]))
        line = pick("ELCDIF-UF-SUMMARY part=%s n=%u first", part, SIZES["follow"], by_seq[0])
        for i, count in enumerate(by_seq):
            line += pick("%s%u", "," if i else "", count)
        out.append(line)

    out += [pick("ELCDIF-UF-INFO at=end", 80012, made[0] + 190),
            pick("ELCDIF-UF-DONE ", "ok", cases, 0)]
    return out


# ---- The damage ----

def load(path):
    spec = importlib.util.spec_from_file_location("reader", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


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
            # The first digit of the number, and its last.
            for at in sorted({start, end - 1}):
                yield i, "digit", field, before + [line[:at] + line[at + 1:]] + after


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


def words(report):
    """The readings of a report without their figures."""
    readings = re.findall(r"^Reading:$(.*?)(?=^## |\Z)", report, re.S | re.M)
    return re.sub(r"[0-9]+", "N", "".join(readings))


WORK = {}


def try_one(job):
    form, index = job
    reader, directory, forms = WORK["reader"], WORK["dir"], WORK["forms"]
    i, way, field, damaged = forms[form][1][index]
    # The report names the log file, so every copy of a form has one name.
    sub = os.path.join(directory, str(os.getpid()))
    os.makedirs(sub, exist_ok=True)
    rc, out, err = run(reader, os.path.join(sub, form + ".log"), damaged)
    if rc == 1 and not out and err.strip():
        result = "refused"
    elif rc == 0 and out == forms[form][0]:
        result = "same"
    elif rc == 0:
        result = "changed" if words(out) == words(forms[form][0]) else "another reading"
    else:
        result = "neither: exit %s, stderr %r" % (rc, err)
    return form, i, way, field, result


def main(argv):
    reader_path, source, qemu_log, directory = argv[:4]
    reader = load(reader_path)
    with open(qemu_log, "rb") as f:
        qemu = f.read().decode("ascii").split("\n")
    if qemu[-1] == "":
        qemu.pop()
    forms = {}
    for name, lines in (("plain", synthetic(source, False)),
                        ("underflow", synthetic(source, True)), ("qemu", qemu)):
        rc, out, err = run(reader, os.path.join(directory, name + ".log"), lines)
        if rc != 0:
            print("FAIL: the whole log, form %s, is not accepted: %s" % (name, err))
            return 1
        forms[name] = (out, list(copies(lines)), lines)
    WORK.update(reader=reader, dir=directory, forms=forms)
    jobs = [(form, n) for form in ALL for n in range(len(forms[form][1]))]
    # fork: the workers inherit WORK.
    with multiprocessing.get_context("fork").Pool() as pool:
        results = pool.map(try_one, jobs, chunksize=50)

    tally, fails = collections.Counter(), []
    for form, i, way, field, result in results:
        line = forms[form][2][i]
        if result == "changed":
            for names, kind, prefix, fields in LIMITS:
                if form in names and way == kind and line.startswith(prefix) and field in fields:
                    result = "limit"
                    if "--list" in argv:
                        print("limit: %s, line %d, %s %s: %s" %
                              (form, i + 1, way, field or "", line[:60]))
                    break
        tally[result] += 1
        if result not in ("refused", "same", "limit"):
            fails.append("%s, line %d, %s%s: %s: %s" %
                         (form, i + 1, way, " of " + field if field else "", result, line[:100]))
    for text in fails[:40]:
        print("FAIL: " + text)
    print("%d damaged logs tried: %d refused, %d with the same report, %d changed within a "
          "known limit, %d failures" % (len(results), tally["refused"], tally["same"],
                                        tally["limit"], len(fails)))
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
