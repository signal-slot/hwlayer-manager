#!/usr/bin/env python3
"""Damages every LCDIFV2- line of a complete LCDIFv2 probe log, one damage per
copy, and checks that rt1170-lcdifv2-report.py refuses the copy or prints what
it prints for the whole log. Run by rt1170-lcdifv2-log-damage.test.sh; see
rt1170-lcdifv2-log-damage-README.md.

Usage: rt1170-lcdifv2-log-damage.py READER QEMU_LOG WORK_DIR [--list]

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

MARK = "LCDIFV2-"
DATE = "2027-01-01"

# The known limits: a removed digit that changes the report. (forms, line, fields).
# The reasons are in the README; a change there goes here too.
ALL = ("calls", "late", "nocalls", "late-nocalls")
CALLS = ("calls", "late")
NOCALLS = ("nocalls", "late-nocalls")
LIMITS = (
    (ALL, "LCDIFV2-PROBE", ("board", "period_ns_computed")),
    (ALL, "LCDIFV2-INFO dsi_dpi", ("dsi_dpi_root_hz_before",)),
    (ALL, "LCDIFV2-INFO at=", ("uptime_ms",)),
    (ALL, "LCDIFV2-INFO calls=", ("calls",)),
    (ALL, "LCDIFV2-CAL clean", ("clean_ns_min", "clean_ns_median", "clean_ns_max")),
    (ALL, "LCDIFV2-CAL calls=", ("t_ns_min", "t_ns_max", "irregular")),
    (CALLS, "LCDIFV2-CALL", ("set_last_ns", "clear_first_ns")),
    (NOCALLS, "LCDIFV2-PROBE", ("core_hz",)),
    (NOCALLS, "LCDIFV2-POINT", ("vs_blank_before", "sle_ret", "sle_frame", "sle_cleared", "dur_ns_min", "dur_ns_max",
                                "phase_ns_min", "phase_ns_max", "clear_first_ns_min",
                                "clear_first_ns_max")),
)


def load(path):
    spec = importlib.util.spec_from_file_location("reader", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def late_load(reader, lines):
    """MADE UP, not an emulator's output: the log rewritten as if the load came
    after every return, so that set_last_ns, clear_first_ns and the calls the
    report lists singly carry values. One phase call has clear_first_ns near T
    (case A) and one late delay call is off a boundary (case B)."""
    out, calls, off = [], [], 0
    period = next(int(m.group(1)) for m in
                  (re.search(r" t_ns_median=([0-9]+)", s) for s in lines) if m)
    core_hz = next(int(m.group(1)) for m in
                   (re.search(r" core_hz=([0-9]+)", s) for s in lines) if m)

    def put(line, name, value):
        line, n = re.subn(r"(?<= %s=)[^ ]+" % name, str(value), line)
        assert n == 1, (name, line)
        return line

    seen = collections.Counter()
    for line in lines:
        if line.startswith("LCDIFV2-CALL "):
            sweep, at_ns = re.search(r"sweep=(\w+) at_ns=(-?\d+)", line).groups()
            n = seen[sweep]
            seen[sweep] += 1
            clear = 192000 + 40 * (n % 50)
            set_last = clear - 5000
            if sweep == "phase" and n == 70:
                clear, set_last = period - 3000, period - 4000
            line = put(line, "l5_ret", "0xc0000000")
            line = put(line, "set_last_ns", set_last)
            line = put(line, "clear_first_ns", clear)
            if sweep == "delay" and int(at_ns) > period and n % 30 == 0:
                f = dict(re.findall(r"(\w+)=([^ ]+)", line))
                dur = int(f["boundary"]) * period - 4000000 - int(f["entry_ns"])
                line = put(line, "dur_ns", dur)
                line = put(line, "ret_cyc", (int(f["entry_cyc"]) + dur * core_hz // 10**9)
                           % (1 << 32))
                line = put(line, "phase_ns", -4000000)
                line = put(line, "pos", "off")
            calls.append(reader.call_of(reader.match(reader.CALL, line, "late"), "late"))
        elif line.startswith("LCDIFV2-POINT "):
            got = reader.recompute(calls)
            for name, value in got.items():
                line = put(line, name, "none" if value is None else value)
            off += got["off"]
            calls = []
        elif line.startswith("LCDIFV2-INFO calls="):
            line = put(line, "off_returns", off)
        out.append(line)
    return out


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
        result = "changed"
    else:
        result = "neither: exit %s, stderr %r" % (rc, err)
    return form, i, way, field, result


def main(argv):
    reader_path, log, directory = argv[:3]
    reader = load(reader_path)
    with open(log, "rb") as f:
        whole = f.read().decode("ascii").split("\n")
    if whole[-1] == "":
        whole.pop()
    forms = {}
    for name, lines in (("calls", whole), ("late", late_load(reader, whole))):
        for form, text in ((name, lines),
                           ("nocalls" if name == "calls" else name + "-nocalls",
                            [s for s in lines if not s.startswith("LCDIFV2-CALL ")])):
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

    tally, fails = collections.Counter(), []
    for form, i, way, field, result in results:
        line = forms[form][2][i]
        if result == "changed" and way == "digit":
            for names, prefix, fields in LIMITS:
                if form in names and line.startswith(prefix) and field in fields:
                    result = "limit"
                    if "--list" in argv:
                        print("limit: %s, line %d, %s: %s" % (form, i + 1, field, line[:60]))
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
