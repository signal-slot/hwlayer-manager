#!/usr/bin/env python3
"""Damages every line of complete event-delay logs, one damage per copy, and
checks that rt1170-event-delay-report.py refuses the copy or prints what it
prints for the whole log. Run by rt1170-event-delay-log-damage.test.sh; see
rt1170-event-delay-log-damage-README.md.

Usage: rt1170-event-delay-log-damage.py READER MAIN_C QEMU_LOG [--list]

--list also prints every copy that changes the report within a known limit.
"""
import collections
import importlib.util
import multiprocessing
import os
import re
import sys

sys.dont_write_bytecode = True

# What the reader knows a line of the app by.
MARK = re.compile(r"EVENT-DELAY|CLOCK (?:m7_root|ns_from)|CACHE dcache|DWT lsr")
DATE = "2027-01-02"

# The known limits: a damage that changes the report. (line, field, ways, forms).
# The reasons are in the README; a change there goes here too. Each way of each
# entry must be reached by at least one damaged log, or the run fails. A count
# of NEVER_ZERO that a damage turns into 0 is a failure all the same: other
# lines of the log show that it was not 0.
NEVER_ZERO = ("late", "inside_poll")
ALL = ("plain", "events", "underflow", "qemu")
SYNTHETIC = ALL[:3]
CHAR = ("lost", "changed")
BLANKING = "EVENT-DELAY-INFO display_blanking_off"
RUN = "EVENT-DELAY-RUN"
LIMITS = (
    ("EVENT-DELAY v1", "board", CHAR, ALL),
    ("EVENT-DELAY v1", "output", ("changed",), ALL),
    ("CLOCK m7_root_hz", "lcdif_root_hz", CHAR + ("cut",), SYNTHETIC),
    (BLANKING, None, ("removed",), ("events",)),
    (BLANKING, "EVENT-DELAY-INFO", CHAR + ("cut", "cut and joined"), ("events",)),
    (BLANKING, "-88", CHAR + ("cut",), ("events",)),
    (RUN, "late", ("changed",), ("events", "underflow", "qemu")),
    (RUN, "late", ("lost",), ("underflow",)),
    (RUN, "empty_wakes", CHAR, ALL),
    (RUN, "inside_poll", ("changed",), ("events", "underflow", "qemu")),
    (RUN, "inside_poll", ("lost",), ("underflow", "qemu")),
    (RUN, "underflows", ("changed",), ALL),
    (RUN, "underflows", ("lost", "cut"), ("underflow",)),
)

# ---- The synthetic logs. Every number is made up: no board, no measurement ----

HZ = 996000000
FRAME = 16035 * 996  # cycles
FRAMES = 600
CASES = (("woken", "semaphore", "flag-reads"), ("poll", "timer", "flag-reads"),
         ("woken-blend", "semaphore", "blend"))


def formats(source):
    """The printk formats of src/main.c as Python % formats."""
    with open(source, encoding="utf-8") as f:
        text = re.sub(r"/\*.*?\*/", "", f.read(), flags=re.S)
    out = []
    for m in re.finditer(r'\bprintk\(\s*((?:(?:"(?:\\.|[^"\\])*"|PRI[du]64)\s*)+)', text):
        parts = re.findall(r'"((?:\\.|[^"\\])*)"|PRI([du])64', m.group(1))
        out.append("".join(s or macro for s, macro in parts).replace("\\n", "\n"))
    return out


def synthetic(source, late=0, inside=0, underflows=0, blanking=False):
    """One run. late, inside and underflows are the counts of every case (inside
    of the polling one only); late latches make the largest spans longer than a
    frame."""
    found = formats(source)

    def pick(prefix, *args):
        got = [f for f in found if f.startswith(prefix)]
        if len(got) != 1:
            sys.exit("%d printk formats of src/main.c start with %r" % (len(got), prefix))
        return (got[0].replace("%zu", "%d") % args).rstrip("\n")

    def stats(lo, mid, hi):
        ns = [(c * 10**9 + HZ // 2) // HZ for c in (lo, mid, hi)]
        return pick(" count=", FRAMES, lo, mid, hi, *ns)

    out = [pick("EVENT-DELAY-BOOT "),
           pick("EVENT-DELAY v1", "mimxrt1170_evk@B/mimxrt1176/cm7", 720, 1280, 360, 640, FRAMES, 4),
           pick("CLOCK m7_root_hz", HZ, HZ, 58666666),
           pick("CLOCK ns_from", "m7_root", HZ),
           pick("CACHE ", "on", "on", 0x00070200),
           pick("DWT lsr", 3, 1, 0x40000001, 9000, 1),
           pick("EVENT-DELAY-POLL", 1000, 10, 10000, 1000000),
           pick("EVENT-DELAY-INFO at=start", 45000)]
    if blanking:
        out.append(pick("EVENT-DELAY-INFO display_blanking_off", -88))
    for case, client, background in CASES:
        poll = case == "poll"
        inner = inside if poll else 0
        out.append(pick("EVENT-DELAY-RUN", case, client, background,
                        40 if background == "blend" else 9999999, late,
                        9000 if poll else 0, inner, underflows))
        out.append(pick("EVENT-DELAY-CASE case=%s span=frame_interval", case) +
                   stats(FRAME - 200, FRAME, FRAME + 200))
        if background == "blend":
            out.append(pick("EVENT-DELAY-INFO case=", case, "event_to_handler_at_most"))
        else:
            out.append(pick("EVENT-DELAY-CASE case=%s span=%s", case, "event_to_handler_at_most") +
                       stats(700, 800, 900))
        mid, hi = (500000, 990000) if poll else (1010, 1020)
        hi += late * FRAME
        low = 0 if inner else 1000
        for span, values in (("handler_to_thread", (low, mid, hi)),
                             ("thread_to_engine", (2000, 2010, 2040)),
                             ("handler_to_engine", (low + 2010, mid + 2010, hi + 2030))):
            out.append(pick("EVENT-DELAY-CASE case=%s span=%s", case, span) + stats(*values))
    out += [pick("EVENT-DELAY-INFO at=end", 74100, 24576, 9000),
            pick("EVENT-DELAY-DONE", "ok", len(CASES), 0)]
    return out


# ---- The damage ----

def field_at(line, at):
    """The name of the key=value word at a column, or the word itself; None
    between words."""
    for m in re.finditer(r"\S+", line):
        if m.start() <= at < m.end():
            return m.group().partition("=")[0]
    return None


def others(char):
    """What a changed character is changed to."""
    if char in "0123456789":
        return [d for d in "0123456789" if d != char]
    # The next letter of the alphabet, and a character of no field.
    nxt = [chr(ord(char) + 1)] if char.isalpha() and char not in "zZ" else []
    return nxt + ["?"]


def copies(lines):
    """(line number, way, field, damaged lines) of every damaged copy."""
    for i, line in enumerate(lines):
        if not MARK.search(line):
            continue
        before, after = lines[:i], lines[i + 1:]
        yield i, "removed", None, before + after
        yield i, "doubled", None, before + [line, line] + after
        if after and after[0] != line:
            yield i, "swapped", None, before + [after[0], line] + after[1:]
        if after:
            yield i, "joined", None, before + [line + after[0]] + after[1:]
        # The rest of the line lost, and with it the line end or not.
        for at in range(1, len(line)):
            field = field_at(line, at)
            yield i, "cut", field, before + [line[:at]] + after
            if after:
                yield i, "cut and joined", field, before + [line[:at] + after[0]] + after[1:]
        for at, char in enumerate(line):
            field = field_at(line, at)
            yield i, "lost", field, before + [line[:at] + line[at + 1:]] + after
            for new in others(char):
                yield i, "changed", field, before + [line[:at] + new + line[at + 1:]] + after


def load(path):
    spec = importlib.util.spec_from_file_location("reader", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def run(reader, name, lines):
    """(report, None) of the reader, or (None, why there is none). As its
    main(), without a file per copy; the report names the log."""
    data = ("\n".join(lines) + "\n").encode()
    try:
        return reader.report(DATE, name, reader.check(reader.parse(data))), None
    except reader.Bad as e:
        return None, "refused" if str(e) else "refused without a reason"
    except Exception as e:  # a traceback is a failure, not a refusal
        return None, "exception %r" % e


WORK = {}


def zeroed(before, after, field):
    """Whether the damaged line says 0 for a count that was not 0."""
    old, new = (re.search(r" %s=([0-9]+)" % field, line) for line in (before, after))
    return bool(old and new and int(old.group(1)) and not int(new.group(1)))


def try_one(job):
    form, index = job
    reader, forms = WORK["reader"], WORK["forms"]
    i, way, field, damaged = forms[form][1][index]
    out, why = run(reader, form + ".log", damaged)
    if out is None:
        result = why
    else:
        result = "same" if out == forms[form][0] else "changed"
    whole = forms[form][2]
    # A damaged character leaves every line in its place.
    if result == "changed" and way in ("lost", "changed") and field in NEVER_ZERO \
            and zeroed(whole[i], damaged[i], field):
        result = "a count turned into 0"
    return form, i, way, field, result


def main(argv):
    reader_path, source, qemu_log = argv[:3]
    reader = load(reader_path)
    with open(qemu_log, "rb") as f:
        qemu = f.read().decode("ascii").split("\n")
    if qemu[-1] == "":
        qemu.pop()
    forms = {}
    for name, lines in (("plain", synthetic(source)),
                        ("events", synthetic(source, late=2, inside=5, blanking=True)),
                        ("underflow", synthetic(source, late=12, inside=12, underflows=12)),
                        ("qemu", qemu)):
        out, why = run(reader, name + ".log", lines)
        if out is None:
            print("FAIL: the whole log, form %s, is not accepted: %s" % (name, why))
            return 1
        forms[name] = (out, list(copies(lines)), lines)
    WORK.update(reader=reader, forms=forms)
    jobs = [(form, n) for form in ALL for n in range(len(forms[form][1]))]
    # fork: the workers inherit WORK.
    with multiprocessing.get_context("fork").Pool() as pool:
        results = pool.map(try_one, jobs, chunksize=100)

    tally, fails, reached = collections.Counter(), [], set()
    for form, i, way, field, result in results:
        line = forms[form][2][i]
        if result == "changed":
            for n, (prefix, name, ways, names) in enumerate(LIMITS):
                if form in names and way in ways and line.startswith(prefix) and field == name:
                    result = "limit"
                    reached.add((n, way))
                    if "--list" in argv:
                        print("limit: %s, line %d, %s %s: %s" %
                              (form, i + 1, way, field or "", line[:60]))
                    break
        tally[result] += 1
        if result not in ("refused", "same", "limit"):
            fails.append("%s, line %d, %s%s: %s: %s" %
                         (form, i + 1, way, " of " + field if field else "", result, line[:100]))
    for n, (prefix, name, ways, _) in enumerate(LIMITS):
        for way in ways:
            if (n, way) not in reached:
                fails.append("known limit that no damaged log reaches: %s, %s, %s" %
                             (prefix, name, way))
    for text in fails[:40]:
        print("FAIL: " + text)
    print("%d damaged logs tried: %d refused, %d with the same report, %d changed within a "
          "known limit, %d failures" % (len(results), tally["refused"], tally["same"],
                                        tally["limit"], len(fails)))
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
