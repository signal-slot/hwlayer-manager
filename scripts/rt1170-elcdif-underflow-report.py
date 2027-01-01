#!/usr/bin/env python3
"""Tables from a console log of the RT1170 eLCDIF underflow probe.

Usage: rt1170-elcdif-underflow-report.py --date YYYY-MM-DD CONSOLE_LOG

The log is of tests/board/rt1170_elcdif_underflow_probe. Prints Markdown: the
run facts, the calibration values, one table per part and the reading that the
app's README gives for it. See
rt1170-elcdif-underflow-report-README.md. Exit 0: report printed; 1: the log is
refused (the reason goes to stderr, nothing to stdout); 2: usage or read error.

Portability and timing evidence only, never M1 to M3, and not the M3-06 choice.
"""
import argparse
import datetime
import os
import re
import sys

PROG = "rt1170-elcdif-underflow-report"

# Anything before the first "ELCDIF-UF" on a line (a time stamp, a log prefix,
# serial noise) is dropped. Lines without it are ignored.
MARK = "ELCDIF-UF"
KEYWORD = re.compile(r"ELCDIF-UF-(?:BOOT|PROBE|INFO|CAL|FLAG|DELAY|FOLLOW|NATURAL|INJECTION|"
                     r"SUMMARY|ERROR|DONE)(?= |$)")
ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
# Bytes after the end of a line that are not printable ASCII.
TRAILING = re.compile(r"[^!-~]+$")

# As src/main.c: delay_eighths[], FOLLOW_CALLS, the CTRL1 bits and the texts of
# print_injection_result().
DELAY_EIGHTHS = (2, 6, 10, 14, 18, 22, 28, 36)
FOLLOW_CALLS = 5
NATURAL_EIGHTHS, CAL_CALLS, SETTLE_CALLS = 18, 120, 8
FD, UF, FD_EN, UF_EN = 1 << 9, 1 << 10, 1 << 13, 1 << 14
NEVER = "injection was never tried"
NO_EFFECT = "injection had no effect"
RAN = "the handler ran"
SOME = "injection had no effect in some trials"
GAPS = ("follow-long", "follow-short")
PARTS = ("flag", "control", "natural", "injected") + GAPS
# ns by which before_boundary may differ when recomputed: every time in a line
# is rounded to 1 ns, and the app compares cycles.
ROUND_NS = 3
# ns by which a sum over the lines of one follow-on sequence, taken modulo T, may
# be off: up to ten rounded terms, and T itself rounded, times the periods.
CHAIN_NS = 20

NUM = r"[0-9]{1,19}"
INT = r"-?[0-9]{1,19}"
HEX = r"0x[0-9a-f]{8}"
BIT = "[01]"
BUF = "[ab?]"
# A value that goes into a Markdown cell.
WORD = r"[^\s|`]+"


def fields(template, **kinds):
    """A line regex: <name> in the template is a group of the named kind."""
    parts = re.split(r"<(\w+)>", template)
    out = [re.escape(parts[0])]
    for name, text in zip(parts[1::2], parts[2::2]):
        out.append("(?P<%s>%s)" % (name, kinds.get(name, NUM)))
        out.append(re.escape(text))
    return re.compile("".join(out) + "$")


BOOT = fields("ELCDIF-UF-BOOT v1 app=rt1170_elcdif_underflow_probe starting display drivers")
HEADER = fields(
    "ELCDIF-UF-PROBE v1 board=<board> panel=<panel> output=<output> fb_num=<fb_num> "
    "flag=<flag>x<frames>_frames delay=<points>x<delay> follow=2x<follow>x<calls> "
    "natural=<natural>", board=WORD, panel=WORD, output=r"[0-9]+x[0-9]+")
# (key in the facts, start of the line, regex, required)
ONCE = (
    ("display", "ELCDIF-UF-INFO display=", fields(
        "ELCDIF-UF-INFO display=<display> ready=<ready> panel=<name> ready=<panel_ready>",
        display=WORD, name=WORD), True),
    ("clocks", "ELCDIF-UF-INFO core_hz=", fields(
        "ELCDIF-UF-INFO core_hz=<core> lcdif_root_hz=<pixel> period_ns_from_root=<from_root> "
        "(computed, not measured)"), True),
    ("dwt", "ELCDIF-UF-INFO dwt ", fields(
        "ELCDIF-UF-INFO dwt lsr=<lsr> unlocked=<unlocked> ctrl=<ctrl> count_check_cycles=<count>",
        lsr=HEX, ctrl=HEX), True),
    ("buffers", "ELCDIF-UF-INFO buffers ", fields(
        "ELCDIF-UF-INFO buffers a=<a> b=<b> bytes=<bytes>", a=HEX, b=HEX), True),
    ("blanking", "ELCDIF-UF-INFO display_blanking_off ", fields(
        "ELCDIF-UF-INFO display_blanking_off returned <rc>", rc=INT), False),
    ("start", "ELCDIF-UF-INFO at=start ", fields(
        "ELCDIF-UF-INFO at=start uptime_ms=<ms>"), True),
    ("settled", "ELCDIF-UF-INFO settled ", fields(
        "ELCDIF-UF-INFO settled calls=<calls> ctrl1=<ctrl1> cur_buf=<cur> next_buf=<next>",
        ctrl1=HEX, cur=HEX, next=HEX), True),
    ("clean", "ELCDIF-UF-CAL clean_ns_min=", fields(
        "ELCDIF-UF-CAL clean_ns_min=<min> clean_ns_median=<median> clean_ns_max=<max>"), True),
    ("same", "ELCDIF-UF-CAL buffers=same ", fields(
        "ELCDIF-UF-CAL buffers=same calls=<calls> ns_min=<min> ns_median=<median> ns_max=<max> "
        "irregular=<irregular>"), True),
    ("other", "ELCDIF-UF-CAL buffers=other ", fields(
        "ELCDIF-UF-CAL buffers=other calls=<calls> ns_min=<min> ns_median=<median> "
        "ns_max=<max> irregular=<irregular>"), True),
    ("period", "ELCDIF-UF-CAL period_ns=", fields(
        "ELCDIF-UF-CAL period_ns=<period> latch_frames=<latch>"), True),
    ("end", "ELCDIF-UF-INFO at=end ", fields(
        "ELCDIF-UF-INFO at=end uptime_ms=<ms> calls=<calls>"), True),
)
CALL = ("buf=<buf> dur_ns=<dur_ns> cur_in=<cur_in> next_in=<next_in> cur_out=<cur_out> "
        "next_out=<next_out> ctrl1_in=<ctrl1_in> ctrl1_out=<ctrl1_out>")
INJ = "inj=<inj> inj_before=<inj_before> inj_after=<inj_after> inj_ns=<inj_ns>"
KINDS = dict(buf="[ab]", cur_in=BUF, next_in=BUF, cur_out=BUF, next_out=BUF, ctrl1_in=HEX,
             ctrl1_out=HEX, ctrl1=HEX, ctrl1_after=HEX, inj="ran|no_effect|not_armed",
             inj_before=HEX, inj_after=HEX, locked=BIT, entry_ns=INT, to_boundary_ns=INT,
             gap_ns=INT, uf_seen=BIT, uf_call=BIT, uf_wait=BIT)


def line_re(template, **kinds):
    return fields(template, **dict(KINDS, **kinds))


FLAG = line_re("ELCDIF-UF-FLAG rep=<rep> locked=<locked> wait_ns=<wait_ns> ctrl1_out=<ctrl1_out> "
               "ctrl1=<ctrl1> fd=<fd> fd_en=<fd_en> vs=<vs> vs_en=<vs_en> uf=<uf> uf_en=<uf_en>",
               fd=BIT, fd_en=BIT, vs=BIT, vs_en=BIT, uf=BIT, uf_en=BIT)
DELAY = "ELCDIF-UF-DELAY part=%s delay8=<delay8> rep=<rep> locked=<locked> entry_ns=<entry_ns> " \
        "to_boundary_ns=<to_boundary_ns> " + CALL
CONTROL = line_re(DELAY % "control" + " uf_seen=<uf_seen>")
INJECTED = line_re(DELAY % "injected" + " " + INJ)
FOLLOW = ("ELCDIF-UF-FOLLOW gap=<gap> rep=<rep> seq=<seq> locked=<locked> gap_ns=<gap_ns> "
          "to_boundary_ns=<to_boundary_ns> " + CALL)
FOLLOW_FIRST = line_re(FOLLOW + " " + INJ, gap="long|short")
FOLLOW_NEXT = line_re(FOLLOW, gap="long|short")
NATURAL = line_re("ELCDIF-UF-NATURAL n=<n> " + CALL +
                  " ctrl1_after=<ctrl1_after> uf_call=<uf_call> uf_wait=<uf_wait> "
                  "cb_call=<cb_call> cb_wait=<cb_wait>")
INJECTION = fields(
    "ELCDIF-UF-INJECTION part=<part> n=<n> ran=<ran> no_effect=<no_effect> "
    "not_armed=<not_armed>: <text>", part="injected|" + "|".join(GAPS),
    text="|".join((NEVER, NO_EFFECT + "(?: in some trials)?", RAN)))
SUMMARY = {
    "flag": fields("ELCDIF-UF-SUMMARY part=flag n=<n> unlocked=<unlocked> uf_seen=<uf_seen> "
                   "fd_set_en_clear=<fd_set_en_clear> fd_clear_en_clear=<fd_clear_en_clear> "
                   "fd_en_set=<fd_en_set>"),
    "natural": fields("ELCDIF-UF-SUMMARY part=natural n=<n> locked=<locked> ms=<ms> "
                      "underflow_writes=<underflow_writes> uf_call=<uf_call> uf_wait=<uf_wait> "
                      "not_latched=<not_latched> dur_ns_min=<dur_ns_min> dur_ns_max=<dur_ns_max> "
                      "cb_writes=<cb_writes> cb_call=<cb_call> cb_wait=<cb_wait>",
                      locked=BIT),
}
DELAY_COUNTS = ("used", "latched", "not_latched", "before_boundary", "fd1", "fd1_not_latched",
                "fd0", "fd0_not_latched")
DELAY_RANGES = ("latched_dur_ns_min", "latched_dur_ns_max", "not_latched_dur_ns_min",
                "not_latched_dur_ns_max")
for _part in ("control", "injected"):
    SUMMARY[_part] = fields(
        "ELCDIF-UF-SUMMARY part=%s n=<n> unlocked=<unlocked> uf_seen=<uf_seen> " % _part +
        " ".join("%s=<%s>" % (c, c) for c in DELAY_COUNTS + DELAY_RANGES),
        uf_seen="na" if _part == "injected" else NUM,
        **{r: NUM + "|none" for r in DELAY_RANGES})
for _part in GAPS:
    SUMMARY[_part] = fields(
        "ELCDIF-UF-SUMMARY part=%s n=<n> first_not_latched=<first_not_latched> "
        "not_latched_by_seq=<by_seq>" % _part, by_seq=",".join([NUM] * FOLLOW_CALLS))
DONE = fields("ELCDIF-UF-DONE status=<status> cases=<cases> errors=<errors>", status=WORD)


class Bad(Exception):
    pass


def match(regex, line, where):
    m = regex.match(line)
    if not m:
        raise Bad("%s: malformed or cut line: %r" % (where, line))
    return m.groupdict()


def once(store, key, value, where, what):
    if key in store:
        raise Bad("%s: second %s (more than one run in the log?)" % (where, what))
    store[key] = value


def values(f):
    """The groups of a trial line as numbers; letters and words stay."""
    out = {}
    for name, text in f.items():
        if text.startswith("0x"):
            out[name] = int(text, 16)
        elif re.fullmatch(INT, text):
            out[name] = int(text)
        else:
            out[name] = text
    return out


def trial_of(line, where):
    """(part, fields) of a FLAG, DELAY, FOLLOW or NATURAL line."""
    key = line.split(" ", 1)[0]
    if key == "ELCDIF-UF-FLAG":
        part, regex = "flag", FLAG
    elif key == "ELCDIF-UF-NATURAL":
        part, regex = "natural", NATURAL
    elif key == "ELCDIF-UF-DELAY":
        part = "injected" if line.startswith(key + " part=injected ") else "control"
        regex = INJECTED if part == "injected" else CONTROL
    else:
        part = "follow-long" if line.startswith(key + " gap=long ") else "follow-short"
        regex = FOLLOW_FIRST if " seq=0 " in line else FOLLOW_NEXT
    t = values(match(regex, line, where))
    t["where"] = where
    return part, t


def parse(data):
    """The lines of one run, checked for form and for a second run."""
    text = data.replace(b"\0", b"").decode("utf-8", "replace")
    run = {"facts": {}, "trials": {p: [] for p in PARTS}, "sums": {}, "inj": {}}
    facts = run["facts"]
    for no, raw in enumerate(re.split(r"\r\n?|\n", text), 1):
        line = ANSI.sub("", raw)
        start = line.find(MARK)
        if start < 0:
            continue
        line = TRAILING.sub("", line[start:])
        where = "line %d" % no
        found = KEYWORD.match(line)
        if not found:
            raise Bad("%s: malformed or cut line: %r" % (where, line))
        key = found.group(0)
        if key == "ELCDIF-UF-ERROR":
            raise Bad("%s: %s" % (where, line))
        if key == "ELCDIF-UF-BOOT":
            once(facts, "boot", match(BOOT, line, where), where, "ELCDIF-UF-BOOT line")
            if "header" in facts:
                raise Bad("%s: ELCDIF-UF-BOOT after the header (more than one run in the log?)" %
                          where)
            continue
        if "done" in facts:
            raise Bad("%s: a line after ELCDIF-UF-DONE (more than one run in the log?)" % where)
        if key == "ELCDIF-UF-PROBE":
            once(facts, "header", match(HEADER, line, where), where, "ELCDIF-UF-PROBE v1 header")
            continue
        if "header" not in facts:
            raise Bad("%s: %s before the ELCDIF-UF-PROBE v1 header (no header, or more than one "
                      "run in the log?)" % (where, key))
        if key == "ELCDIF-UF-DONE":
            once(facts, "done", match(DONE, line, where), where, "ELCDIF-UF-DONE line")
        elif key == "ELCDIF-UF-INJECTION":
            f = values(match(INJECTION, line, where))
            f["where"] = where
            once(run["inj"], f["part"], f, where, "ELCDIF-UF-INJECTION line of part " + f["part"])
        elif key == "ELCDIF-UF-SUMMARY":
            m = re.match(r"ELCDIF-UF-SUMMARY part=([a-z-]+) ", line)
            part = m.group(1) if m else None
            if part not in SUMMARY:
                raise Bad("%s: malformed or cut line: %r" % (where, line))
            f = match(SUMMARY[part], line, where)
            f["where"] = where
            once(run["sums"], part, f, where, "ELCDIF-UF-SUMMARY line of part " + part)
        elif key in ("ELCDIF-UF-FLAG", "ELCDIF-UF-DELAY", "ELCDIF-UF-FOLLOW",
                     "ELCDIF-UF-NATURAL"):
            part, t = trial_of(line, where)
            if part in run["sums"]:
                raise Bad("%s: a trial of part %s after its ELCDIF-UF-SUMMARY line" %
                          (where, part))
            run["trials"][part].append(t)
        else:
            for name, prefix, regex, _ in ONCE:
                if line.startswith(prefix):
                    once(facts, name, match(regex, line, where), where,
                         "'%s' line" % prefix.strip())
                    break
            else:
                raise Bad("%s: malformed or cut line: %r" % (where, line))
    return run


def latched(t):
    return t["cur_out"] == t["buf"]


def expected_ids(part, sizes):
    """The identifying fields of each trial line of a part, in the app's order."""
    if part == "flag":
        return [(r,) for r in range(sizes["flag"])]
    if part == "natural":
        return [(n,) for n in range(sizes["natural"])]
    if part in GAPS:
        return [(r, s) for r in range(sizes["follow"]) for s in range(FOLLOW_CALLS)]
    return [(r, q) for r in range(sizes["delay"]) for q in DELAY_EIGHTHS]


ID_FIELDS = {"flag": ("rep",), "natural": ("n",), "control": ("rep", "delay8"),
             "injected": ("rep", "delay8"), "follow-long": ("rep", "seq"),
             "follow-short": ("rep", "seq")}


def span(items):
    items = list(items)
    return (min(items), max(items)) if items else (None, None)


def sequences(trials):
    return [trials[i:i + FOLLOW_CALLS] for i in range(0, len(trials), FOLLOW_CALLS)]


def early(t, period):
    """The call ended more than T/16 before the predicted frame-done event."""
    return t["to_boundary_ns"] - t["dur_ns"] - period / 16 > ROUND_NS


def delay_sum(part, trials):
    """What run_delay() sums up over the given calls."""
    injected = part == "injected"

    def used(t):
        if not t["locked"]:
            return False
        if injected:
            return t["inj"] == "ran"
        return not (t["ctrl1_in"] & UF or not t["ctrl1_in"] & UF_EN)

    def fd(t):
        return bool(t["inj_before" if injected else "ctrl1_in"] & FD)

    kept = [t for t in trials if used(t)]
    got = {"n": len(trials), "unlocked": sum(not t["locked"] for t in trials),
           "uf_seen": "na" if injected else sum(t["uf_seen"] for t in trials),
           "used": len(kept), "latched": sum(latched(t) for t in kept),
           "not_latched": sum(not latched(t) for t in kept),
           "fd1": sum(fd(t) for t in kept),
           "fd1_not_latched": sum(fd(t) and not latched(t) for t in kept),
           "fd0": sum(not fd(t) for t in kept),
           "fd0_not_latched": sum(not fd(t) and not latched(t) for t in kept)}
    for name, want in (("latched", True), ("not_latched", False)):
        got[name + "_dur_ns_min"], got[name + "_dur_ns_max"] = span(
            t["dur_ns"] for t in kept if latched(t) == want)
    got["kept"] = kept
    return got


def flag_sum(trials):
    got = {"n": len(trials), "unlocked": 0, "uf_seen": 0, "fd_set_en_clear": 0,
           "fd_clear_en_clear": 0, "fd_en_set": 0}
    for t in trials:
        v = t["ctrl1"]
        if not t["locked"]:
            got["unlocked"] += 1
        elif v & UF or not v & UF_EN:
            got["uf_seen"] += 1
        elif v & FD_EN:
            got["fd_en_set"] += 1
        elif v & FD:
            got["fd_set_en_clear"] += 1
        else:
            got["fd_clear_en_clear"] += 1
    return got


def follow_sum(trials):
    counted = [s for s in sequences(trials)
               if s[0]["locked"] and s[0]["inj"] == "ran" and not latched(s[0])]
    return {"n": len(trials) // FOLLOW_CALLS, "first_not_latched": len(counted),
            "by_seq": [sum(not latched(s[i]) for s in counted) for i in range(FOLLOW_CALLS)],
            "counted": counted}


def natural_sum(trials):
    got = {"n": len(trials),
           "underflow_writes": sum(bool(t["uf_call"] or t["uf_wait"]) for t in trials),
           "uf_call": sum(t["uf_call"] for t in trials),
           "uf_wait": sum(t["uf_wait"] for t in trials),
           "not_latched": sum(not latched(t) for t in trials),
           "cb_writes": sum(bool(t["cb_call"] or t["cb_wait"]) for t in trials),
           "cb_call": sum(t["cb_call"] for t in trials),
           "cb_wait": sum(t["cb_wait"] for t in trials)}
    got["dur_ns_min"], got["dur_ns_max"] = span(t["dur_ns"] for t in trials)
    return got


def show(value):
    if value is None:
        return "none"
    return ",".join(map(str, value)) if isinstance(value, list) else str(value)


def compare(summary, got, what):
    for name, value in got.items():
        if name in summary and summary[name] != show(value):
            raise Bad("%s: the %s lines give %s=%s, the ELCDIF-UF-SUMMARY line says %s" %
                      (summary["where"], what, name, show(value), summary[name]))


def injection_of(part, trials):
    seen = [t["inj"] for t in (trials[::FOLLOW_CALLS] if part in GAPS else trials)]
    got = {k: seen.count(k) for k in ("ran", "no_effect", "not_armed")}
    got["n"] = len(seen)
    got["text"] = (NEVER if not got["ran"] + got["no_effect"] else NO_EFFECT if not got["ran"]
                   else RAN if not got["no_effect"] else SOME)
    return got


def need(ok, where, what):
    if not ok:
        raise Bad("%s: %s" % (where, what) if where else what)


def check_facts(facts, h, period):
    """What the app computes from, or requires of, the values of its header,
    information and calibration lines."""
    width, height = map(int, h["output"].split("x"))
    d, c = facts["display"], facts["clocks"]
    need(d["ready"] == "1" and d["panel_ready"] == "1", None,
         "a display device is not ready, but status=ok")
    need(int(facts["buffers"]["bytes"]) == width * height * 2, None,
         "bytes=%s is not two per pixel of output=%s" % (facts["buffers"]["bytes"], h["output"]))
    # period_ns_from_root = htotal * vtotal at lcdif_root_hz; htotal is not
    # printed, and no panel has more blanking than picture.
    pixels = int(c["from_root"]) * int(c["pixel"]) / 10**9
    need(width * height * 0.999 <= pixels <= 2 * width * height, None,
         "period_ns_from_root, lcdif_root_hz and output do not go together")
    need(int(facts["settled"]["calls"]) == SETTLE_CALLS, None,
         "settled calls=%s, the app makes %d" % (facts["settled"]["calls"], SETTLE_CALLS))
    clean = [int(facts["clean"][k]) for k in ("min", "median", "max")]
    need(clean == sorted(clean) and clean[1] < period + ROUND_NS, None,
         "clean_ns min, median, max are out of order, or the median is not below the period")
    for kind in ("same", "other"):
        cal = {k: int(v) for k, v in facts[kind].items()}
        what = "ELCDIF-UF-CAL buffers=%s: " % kind
        need(cal["calls"] == CAL_CALLS, None, what + "calls is not %d" % CAL_CALLS)
        need(cal["min"] <= cal["median"] <= cal["max"], None, what + "min, median, max")
        # irregular counts the intervals more than median/64 off the median.
        off = max(cal["median"] - cal["min"], cal["max"] - cal["median"]) - cal["median"] / 64
        need(off <= ROUND_NS if not cal["irregular"] else
             cal["irregular"] <= CAL_CALLS and off >= -ROUND_NS, None,
             what + "irregular=%d does not go with min and max" % cal["irregular"])
    need(int(facts["same"]["irregular"]) <= CAL_CALLS // 10, None,
         "buffers=same has more irregular intervals than the app accepts")
    need(int(facts["same"]["median"]) == period, None,
         "period_ns is not the ns_median of buffers=same")
    latch = int(facts["period"]["latch"])
    need(1 <= latch <= 4 and
         abs(int(facts["other"]["median"]) - latch * period) <= period / 2 + CHAIN_NS, None,
         "latch_frames=%d does not go with the ns_median of buffers=other" % latch)


def check_times(trials, sizes, period, clean_min, frames):
    """The relations between the times of the trial lines that the app's code
    gives. Nothing here assumes what the controller does."""
    for t in trials["flag"]:
        # wait_until(c.ret + eighths(8 * frames + 4)), then the read.
        need(t["wait_ns"] >= (2 * frames + 1) * period / 2 - CHAIN_NS, t["where"],
             "wait_ns is shorter than the app waits")
    calls = [t for part in PARTS if part != "flag" for t in trials[part]]
    for t in calls:
        # display_write cleans the whole buffer before anything else.
        need(t["dur_ns"] >= clean_min / 2, t["where"],
             "dur_ns is below half of the shortest D-cache clean")
    for t in trials["control"] + trials["injected"]:
        need(t["entry_ns"] >= t["delay8"] * period / 8 - ROUND_NS, t["where"],
             "entry_ns is before delay8")
        # to_boundary() of src/main.c, modulo T so that the limit does not matter.
        need(off_period(t["entry_ns"] + t["to_boundary_ns"], period) <= CHAIN_NS, t["where"],
             "entry_ns and to_boundary_ns do not go with the period")
    for gap in GAPS:
        for seq in sequences(trials[gap]):
            entry = 0  # after the anchor
            for i, t in enumerate(seq):
                entry += t["gap_ns"] + (seq[i - 1]["dur_ns"] if i else 0)
                need(off_period(entry + t["to_boundary_ns"], period) <= CHAIN_NS, t["where"],
                     "gap_ns, dur_ns before it and to_boundary_ns do not go with the period")
                t["entry_ns"] = entry


def off_period(ns, period):
    rest = ns % period
    return min(rest, period - rest)


def check_run(facts, trials, sums, period, frames):
    """The figures of the run as a whole, against the times they contain."""
    natural = sums["natural"]
    waited = sum(t["dur_ns"] + NATURAL_EIGHTHS * period / 8 for t in trials["natural"])
    # Uptime and cycle counter are two clocks: 1 % and 2 ms of slack.
    need(natural["ms"] >= waited * 0.99 / 10**6 - 2, None,
         "part natural: ms=%d is shorter than its writes and waits" % natural["ms"])
    spent = 2 * CAL_CALLS * period
    spent += len(trials["flag"]) * (2 * frames + 1) * period / 2
    spent += sum(t["entry_ns"] + t["dur_ns"] for p in ("control", "injected") for t in trials[p])
    spent += sum(s[-1]["entry_ns"] + s[-1]["dur_ns"] for g in GAPS for s in sequences(trials[g]))
    start, end = int(facts["start"]["ms"]), int(facts["end"]["ms"])
    need(end - start >= (spent * 0.99) / 10**6 + natural["ms"] - 2, None,
         "uptime_ms at end is too soon after the one at start for the trials")
    writes = sum(len(trials[p]) for p in PARTS if p != "flag")
    need(int(facts["end"]["calls"]) >= writes, None,
         "calls=%s is below the %d writes that have a line" % (facts["end"]["calls"], writes))


def check(run):
    facts = run["facts"]
    if "header" not in facts:
        raise Bad("no ELCDIF-UF-PROBE v1 header")
    if "done" not in facts:
        raise Bad("no ELCDIF-UF-DONE line (cut log?)")
    done = facts["done"]
    if done["status"] != "ok":
        raise Bad("ELCDIF-UF-DONE status=%s, not ok" % done["status"])
    if done["errors"] != "0":
        raise Bad("ELCDIF-UF-DONE errors=%s, not 0" % done["errors"])
    for name, prefix, _, required in ONCE:
        if required and name not in facts:
            raise Bad("no '%s' line" % prefix.strip())

    h = facts["header"]
    sizes = {k: int(h[k]) for k in ("flag", "delay", "follow", "natural")}
    if int(h["points"]) != len(DELAY_EIGHTHS) or int(h["calls"]) != FOLLOW_CALLS:
        raise Bad("the header says %s delays and %s writes per sequence, this script reads %d and "
                  "%d" % (h["points"], h["calls"], len(DELAY_EIGHTHS), FOLLOW_CALLS))
    period = int(facts["period"]["period"])
    need(period > 0, None, "period_ns is 0")
    check_facts(facts, h, period)

    sums = {}
    for part in PARTS:
        trials, summary = run["trials"][part], run["sums"].get(part)
        if summary is None:
            raise Bad("no ELCDIF-UF-SUMMARY line of part %s" % part)
        per = FOLLOW_CALLS if part in GAPS else 1
        size = (sizes["follow"] * per if part in GAPS else
                sizes["delay"] * len(DELAY_EIGHTHS) if part in ("control", "injected") else
                sizes[part])
        if len(trials) != int(summary["n"]) * per or len(trials) != size:
            raise Bad("%s: part %s: %d trial lines, the SUMMARY line says n=%s, the header %d "
                      "lines: lines are missing or doubled" %
                      (summary["where"], part, len(trials), summary["n"], size))
        for t, want in zip(trials, expected_ids(part, sizes)):
            have = tuple(t[k] for k in ID_FIELDS[part])
            if have != want:
                raise Bad("%s: part %s: expected the trial %s=%s, got %s: a line is missing, "
                          "doubled or out of order" %
                          (t["where"], part, ",".join(ID_FIELDS[part]), want, have))

        if part == "flag":
            got = flag_sum(trials)
            compare(summary, got, "ELCDIF-UF-FLAG")
        elif part == "natural":
            got = natural_sum(trials)
            compare(summary, got, "ELCDIF-UF-NATURAL")
            got.update(locked=int(summary["locked"]), ms=int(summary["ms"]))
        elif part in GAPS:
            got = follow_sum(trials)
            compare(summary, got, "ELCDIF-UF-FOLLOW")
        else:
            got = delay_sum(part, trials)
            compare(summary, got, "ELCDIF-UF-DELAY")
            # before_boundary: rounded ns leave the calls at the limit open.
            low = sum(early(t, period) for t in got["kept"])
            high = sum(t["to_boundary_ns"] - t["dur_ns"] - period / 16 > -ROUND_NS
                       for t in got["kept"])
            got["before_boundary"] = int(summary["before_boundary"])
            if not low <= got["before_boundary"] <= high:
                raise Bad("%s: the ELCDIF-UF-DELAY lines give before_boundary=%d to %d, the "
                          "ELCDIF-UF-SUMMARY line says %s" %
                          (summary["where"], low, high, summary["before_boundary"]))
        sums[part] = got
    check_times(run["trials"], sizes, period, int(facts["clean"]["min"]), int(h["frames"]))
    check_run(facts, run["trials"], sums, period, int(h["frames"]))

    for part in ("injected",) + GAPS:
        line = run["inj"].get(part)
        if line is None:
            raise Bad("no ELCDIF-UF-INJECTION line of part %s" % part)
        got = injection_of(part, run["trials"][part])
        for name, value in got.items():
            if line[name] != value:
                raise Bad("%s: the trial lines of part %s give %s=%s, the ELCDIF-UF-INJECTION "
                          "line says %s" % (line["where"], part, name, value, line[name]))
        sums[part]["injection"] = got

    cases = (len(run["trials"]["flag"]) + len(run["trials"]["control"]) +
             len(run["trials"]["injected"]) + len(run["trials"]["natural"]) +
             sum(len(run["trials"][g]) // FOLLOW_CALLS for g in GAPS))
    if int(done["cases"]) != cases:
        raise Bad("ELCDIF-UF-DONE cases=%s, the log has %d trials" % (done["cases"], cases))
    return dict(run, sizes=sizes, period=period, clean=int(facts["clean"]["median"]), s=sums)


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out += ["| " + " | ".join(show(c) for c in row) + " |" for row in rows]
    return out + [""]


def text_span(low, high):
    return "none" if low is None else "%d..%d" % (low, high)


def run_facts(run):
    f = run["facts"]
    h, clocks, settled = f["header"], f["clocks"], f["settled"]
    buffers = {int(f["buffers"][k], 16): k for k in "ab"}
    buffers[0] = "address 0"

    def which(text):
        return buffers.get(int(text, 16), "?")

    out = ["## Run facts", ""]
    out += table(["fact", "value"], [
        ["board", h["board"]],
        ["panel", h["panel"]],
        ["output", h["output"]],
        ["fb_num (CONFIG_MCUX_ELCDIF_FB_NUM)", h["fb_num"]],
        ["core clock Hz", clocks["core"]],
        ["eLCDIF pixel clock root Hz", clocks["pixel"]],
        ["period ns from the clock root (computed, not measured)", clocks["from_root"]],
        ["sizes: flag, delay, follow, natural",
         "%sx%s frames, %sx%s, 2x%sx%s, %s" % (h["flag"], h["frames"], h["points"], h["delay"],
                                               h["follow"], h["calls"], h["natural"])],
        ["after the first %s writes: ctrl1, CUR_BUF, NEXT_BUF" % settled["calls"],
         "%s, %s, %s" % (settled["ctrl1"], which(settled["cur"]), which(settled["next"]))],
        ["display_blanking_off", "returned " + f["blanking"]["rc"] if "blanking" in f else
         "no line (returned 0)"],
        ["display_write calls made; cases", "%s; %s" % (f["end"]["calls"], f["done"]["cases"])],
        ["uptime ms at start, at end", "%s, %s" % (f["start"]["ms"], f["end"]["ms"])],
    ])
    out += ["## Calibration", ""]
    rows = [["D-cache clean of one buffer ns", f["clean"]["median"], f["clean"]["min"],
             f["clean"]["max"], "", ""]]
    for key, title in (("same", "back-to-back writes, same buffer, ns"),
                       ("other", "back-to-back writes, other buffer, ns")):
        c = f[key]
        rows.append([title, c["median"], c["min"], c["max"], c["calls"], c["irregular"]])
    out += table(["measure", "median", "min", "max", "calls", "irregular"], rows)
    out += ["Period T = %d ns (measured); latch_frames = %s." %
            (run["period"], f["period"]["latch"]), ""]
    return out


def part1(run):
    s, trials = run["s"]["flag"], run["trials"]["flag"]
    names = ("n", "unlocked", "uf_seen", "fd_set_en_clear", "fd_clear_en_clear", "fd_en_set")
    out = ["## Part 1: flag", ""]
    out += table(list(names) + ["wait_ns min..max", "ctrl1 values seen (count)"],
                 [[s[k] for k in names] +
                  [text_span(*span(t["wait_ns"] for t in trials)),
                   ", ".join("0x%08x (%d)" % (v, sum(t["ctrl1"] == v for t in trials))
                             for v in sorted({t["ctrl1"] for t in trials}))]])
    return out


def delay_part(run, part, title):
    trials = run["trials"][part]
    rows = []
    for q in DELAY_EIGHTHS + (None,):
        s = delay_sum(part, [t for t in trials if q is None or t["delay8"] == q])
        rows.append(["all" if q is None else q, s["n"]] +
                    [s[k] for k in DELAY_COUNTS if k != "before_boundary"] +
                    [sum(early(t, run["period"]) for t in s["kept"]),
                     text_span(s["latched_dur_ns_min"], s["latched_dur_ns_max"]),
                     text_span(s["not_latched_dur_ns_min"], s["not_latched_dur_ns_max"])])
    total = run["s"][part]
    rows[-1][-3] = total["before_boundary"]
    out = ["## " + title, "",
           "Trials with locked=0: %d. Trials with an underflow seen: %s." %
           (total["unlocked"], total["uf_seen"]), ""]
    if part == "injected":
        i = total["injection"]
        out += ["Injection: ran=%d, no_effect=%d, not_armed=%d: %s." %
                (i["ran"], i["no_effect"], i["not_armed"], i["text"]), ""]
    out += table(["delay8", "n"] + [k for k in DELAY_COUNTS if k != "before_boundary"] +
                 ["before_boundary", "latched dur_ns", "not latched dur_ns"], rows)
    return out


def part4(run):
    out = ["## Part 4: follow-on", ""]
    rows = []
    for gap in GAPS:
        s, i = run["s"][gap], run["s"][gap]["injection"]
        out += ["%s: %d sequences; injection ran=%d, no_effect=%d, not_armed=%d: %s; "
                "first_not_latched=%d." % (gap, s["n"], i["ran"], i["no_effect"], i["not_armed"],
                                           i["text"], s["first_not_latched"]), ""]
    for i in range(FOLLOW_CALLS):
        row = [i]
        for gap in GAPS:
            counted = run["s"][gap]["counted"]
            row += [run["s"][gap]["by_seq"][i],
                    text_span(*span(q[i]["dur_ns"] for q in counted)),
                    sum(early(q[i], run["period"]) for q in counted)]
        rows.append(row)
    out += table(["seq"] + [g + " " + c for g in GAPS
                            for c in ("not latched", "dur_ns", "before_boundary")], rows)
    return out


def part5(run):
    s = run["s"]["natural"]
    names = ("n", "locked", "ms", "cb_writes", "cb_call", "cb_wait", "underflow_writes", "uf_call",
             "uf_wait", "not_latched")
    out = ["## Part 5: natural", ""]
    out += table(list(names) + ["dur_ns min..max"],
                 [[s[k] for k in names] + [text_span(s["dur_ns_min"], s["dur_ns_max"])]])
    return out


# ---- The readings of the app's README, "Reading the outcomes" ----

OPEN = "**Not settled.**"


def against_no_path(run):
    """What in parts 3 to 5 forbids saying that the path does not exist. Every
    trial line counts, also those the summaries leave out."""
    trials = run["trials"]
    out = []
    for name, lines in (("part 3", trials["injected"]),
                        ("part 4", trials[GAPS[0]] + trials[GAPS[1]]),
                        ("part 5", trials["natural"])):
        n = sum(not latched(t) for t in lines)
        if n:
            out.append("%s has %d early return(s)" % (name, n))
    pending = sum(t.get("inj") == "ran" and bool(t["inj_before"] & FD)
                  for p in ("injected",) + GAPS for t in trials[p])
    if pending:
        out.append("the frame-done flag was pending at %d injection(s) of parts 3 and 4" % pending)
    return out


def reading_flag(run):
    """(does condition (a) hold: True, False, "sometimes" or None, paragraphs)."""
    s = run["s"]["flag"]
    on, off = s["fd_set_en_clear"], s["fd_clear_en_clear"]
    if (s["unlocked"] + s["uf_seen"]) * 2 > s["n"]:
        holds, text = None, ("%s uf_seen or unlocked in most trials (%d of %d): the handler may "
                             "have cleared the flag just before the read." %
                             (OPEN, s["unlocked"] + s["uf_seen"], s["n"]))
    elif not on + off:
        holds, text = None, "%s No counted trial." % OPEN
    elif not off:
        holds, text = True, ("**(a) holds:** the frame-done flag set while its interrupt was off "
                             "in all %d counted trials." % on)
    elif not on:
        holds, text = False, ("**(a) does not hold:** fd_clear_en_clear in all %d counted trials."
                              % off)
        against = against_no_path(run)
        if against:
            text += (" If so, no injection should find the flag pending and parts 3 to 5 should "
                     "show no early return, but %s: about the path, %s" % ("; ".join(against), OPEN))
        elif run["s"]["injected"]["injection"]["ran"]:
            text += (" So the path does not exist on this hardware. Parts 3 and 4 should then show "
                     "no early return.")
        else:
            text += " Without an injection that ran, this script leaves the path open."
    else:
        holds, text = "sometimes", ("**(a) holds sometimes** (%d set, %d clear): compare ctrl1 in "
                                    "the single lines." % (on, off))
    out = [text]
    if s["fd_en_set"]:
        out.append("fd_en_set in %d trials: the interrupt was not off, which the driver source "
                   "does not predict for a call in step. Those trials settle nothing." %
                   s["fd_en_set"])
    return holds, out


def control_ok(run):
    s = run["s"]["control"]
    return s["used"] > 0 and not s["not_latched"]


def reading_control(run):
    s = run["s"]["control"]
    if not s["used"]:
        return ["%s No trial was locked and without an underflow, so part 3 has no control." %
                OPEN]
    if not s["not_latched"]:
        return ["not_latched=0: without an underflow each of the %d used writes waited for its "
                "latch. This is what makes part 3 readable." % s["used"]]
    return ["not_latched=%d of %d: early returns without an underflow seen, so another cause "
            "exists (page section 6.2). Part 3 then proves nothing about underflows on its own." %
            (s["not_latched"], s["used"])]


def reading_injected(run, holds):
    s = run["s"]["injected"]
    i = s["injection"]
    trials = run["trials"]["injected"]
    if not i["ran"]:
        if i["no_effect"]:
            flagged = sum(bool(t["inj_after"] & UF) for t in trials if t["inj"] == "no_effect")
            return ["%s **The injection had no effect:** the hardware did not raise the interrupt "
                    "for a flag set by software. **Parts 3 and 4 then say nothing about the "
                    "path**, for or against it. Bit 10 of inj_after was set in %d of %d such "
                    "trials." % (OPEN, flagged, i["no_effect"])]
        return ["%s The injection was never tried: real underflows came first every time. Read "
                "part 5." % OPEN]
    out = []
    if i["no_effect"]:
        out.append("The injection had no effect in %d trials; they are not counted." %
                   i["no_effect"])
    clean = "%d ns" % run["clean"]
    if not s["used"]:
        text = "%s No trial was both locked and with inj=ran." % OPEN
    elif s["fd0_not_latched"]:
        text = ("%s fd0_not_latched=%d: early returns without a pending frame-done flag, which is "
                "not the page's path." % (OPEN, s["fd0_not_latched"]))
    elif not control_ok(run):
        text = ("%s Part 2 does not give a control without early returns, so this part proves "
                "nothing about underflows on its own." % OPEN)
    elif s["fd1"] and s["fd1_not_latched"] == s["fd1"] and holds is False:
        text = ("%s All %d writes with frame-done pending returned early, but part 1 says that (a) "
                "does not hold." % (OPEN, s["fd1"]))
    elif s["fd1"] and s["fd1_not_latched"] == s["fd1"]:
        text = ("**The path exists:** a handler entry from the underflow flag, with frame-done "
                "pending, made the next display_write return early in all %d such trials, and in "
                "none without it. not_latched dur_ns: %s; the D-cache clean takes %s." %
                (s["fd1"], text_span(s["not_latched_dur_ns_min"], s["not_latched_dur_ns_max"]),
                 clean))
    elif s["fd1"] and not s["not_latched"]:
        kept = sum(bool(t["inj_after"] & FD) for t in s["kept"] if t["inj_before"] & FD)
        text = ("%s The handler ran with the flag pending (fd1=%d) and no early return followed. "
                "This contradicts the page's reading. Check inj_after: the handler should have "
                "cleared bit 9, and it was still set in %d of those trials." % (OPEN, s["fd1"],
                                                                              kept))
    elif s["fd1"]:
        text = ("%s %d of %d writes with frame-done pending returned early; the app's README gives "
                "no reading for a part of them." % (OPEN, s["fd1_not_latched"], s["fd1"]))
    elif holds is False and against_no_path(run):
        text = ("%s The flag was never pending at a used injection of part 3 and no used write was "
                "early, and part 1 shows fd_clear_en_clear, but %s." %
                (OPEN, "; ".join(against_no_path(run))))
    elif holds is False:
        text = ("**The path does not exist:** the flag was never pending at an injection, no "
                "return was early, and part 1 shows fd_clear_en_clear.")
    else:
        text = ("%s The flag was never pending at an injection and no return was early, but part "
                "1 does not show fd_clear_en_clear in all counted trials." % OPEN)
    out.append(text)
    if holds is False and s["fd1"]:
        out.append("Part 3 contradicts part 1: part 1 says that (a) does not hold, but the "
                   "frame-done flag was pending at %d used injection(s)." % s["fd1"])
    return out + ["before_boundary=%d supports not_latched=%d; it can be lower, because the "
                  "clean may last past the boundary." % (s["before_boundary"], s["not_latched"])]


def reading_follow(run, gap):
    s = run["s"][gap]
    i, n, by_seq = s["injection"], s["first_not_latched"], s["by_seq"]
    head = "%s: " % gap
    if not i["ran"]:
        why = ("the injection had no effect" if i["no_effect"] else "the injection was never tried")
        return head + "%s %s, so this says nothing about the path." % (OPEN, why.capitalize())
    if not n:
        return head + ("%s first_not_latched=0: no sequence started with an early return, so there "
                       "was nothing to follow." % OPEN)
    if not control_ok(run):
        return head + ("%s Part 2 does not give a control without early returns, so these counts "
                       "cannot be put down to the underflow." % OPEN)
    seen = "not_latched_by_seq=%s" % show(by_seq)
    if gap == "follow-long":
        if by_seq == [n] * FOLLOW_CALLS:
            return head + ("%s, all equal: one underflow kept the caller out of step for at least "
                           "four more writes, as the page expects." % seen)
        if not by_seq[-1]:
            return head + "%s falls to 0: the caller got back in step by itself." % seen
        return head + ("%s %s: some sequences got back in step and some did not." % (OPEN, seen))
    if any(by_seq[1:]):
        return head + "%s %s: the app's README gives no reading for this." % (OPEN, seen)
    quick = sum(early(q[1], run["period"]) for q in s["counted"])
    if quick:
        return head + ("%s %s, but %d of %d second writes returned more than T/16 before the "
                       "boundary. They queue the address CUR_BUF still holds, so cur_out does not "
                       "show that they waited." % (OPEN, seen, quick, n))
    return head + ("%s: the second write waited and the calls were in step again, as the page "
                   "expects. Its cur_out matches whether or not it waited; by dur_ns against "
                   "to_boundary_ns none of the %d returned early. The buffer of the first write "
                   "is then never shown." % (seen, n))


def reading_natural(run, holds):
    s, trials = run["s"]["natural"], run["trials"]["natural"]
    question = "Whether real underflows trigger the path by themselves: "
    first = next((t["n"] for t in trials if not latched(t)), None)
    if not s["cb_writes"]:
        if s["underflow_writes"]:
            out = [question + OPEN + " CTRL1 shows an underflow in %d of %d writes, but the "
                   "driver's handler reported none: the two contradict each other." %
                   (s["underflow_writes"], s["n"])]
        else:
            out = [question + OPEN + " No underflow was seen in %d ms (%d writes): the driver's "
                   "handler reported none, during the D-cache cleans either. That is a result for "
                   "this panel, format and an idle core only." % (s["ms"], s["n"])]
        if s["not_latched"]:
            out.append("not_latched=%d without an underflow reported: this part cannot put that "
                       "down to the page's path." % s["not_latched"])
        return out
    out = ["Underflows happen: the driver's handler reported %d, in %d of %d writes, in %d ms. "
           "This is a lower bound: several before one run of the handler count once. CTRL1 alone "
           "shows them in %d writes; it does not show one during the D-cache clean." %
           (s["cb_call"] + s["cb_wait"], s["cb_writes"], s["n"], s["ms"], s["underflow_writes"])]
    if not s["not_latched"]:
        return out + [question + OPEN + " No write returned before its latch."]
    before = [t["n"] for t in trials if t["cb_wait"] and t["n"] < first]
    doubts = []
    if not before:
        doubts.append("no line with cb_wait above 0 comes before the first early return (n=%d)" %
                      first)
    if not control_ok(run):
        doubts.append("part 2 does not give a control without early returns")
    if not s["locked"]:
        doubts.append("the part started with locked=0")
    if holds is False:
        doubts.append("part 1 says that (a) does not hold")
    if doubts:
        return out + [question + OPEN + " not_latched=%d, but %s." %
                      (s["not_latched"], "; ".join(doubts))]
    return out + ["**The path exists on real hardware events:** %d early return(s) without any "
                  "injection, the first at n=%d, after an underflow in the wait of n=%d." %
                  (s["not_latched"], first, before[-1])]


def reading(paragraphs):
    out = ["Reading:", ""]
    for text in paragraphs:
        out += [text, ""]
    return out


def report(date, name, run):
    out = ["# RT1170 eLCDIF underflow probe, %s" % date, "",
           "Log: %s." % name, "",
           "**Portability and timing evidence only**: never counts toward M1 to M3, and does not "
           "choose the M3-06 third target.", "",
           "Every ELCDIF-UF-SUMMARY line was checked against its trial lines (a natural part's "
           "locked and ms cannot be recomputed).", ""]
    out += ["The app prints no verdict. The readings below are those of its README, \"Reading "
            "the outcomes\", and are inferred from the driver source. (a) is the page's "
            "condition: the frame-done flag sets while its interrupt is off. status=ok means only "
            "that every part ran. An injected flag is not a real underflow; the core and bus are "
            "idle; these are registers, not the glass.", ""]
    out += run_facts(run)
    holds, flag_text = reading_flag(run)
    out += part1(run) + reading(flag_text)
    out += delay_part(run, "control", "Part 2: control") + reading(reading_control(run))
    out += delay_part(run, "injected", "Part 3: injected")
    out += reading(reading_injected(run, holds))
    out += part4(run) + reading([reading_follow(run, gap) for gap in GAPS])
    out += part5(run) + reading(reading_natural(run, holds))
    if not run["s"]["injected"]["injection"]["ran"] and not run["s"]["natural"]["cb_writes"]:
        out += ["## Both routes", "",
                "No injection effect and no natural underflow leaves the question open: %s Part "
                "1 still says whether condition (a) holds." % OPEN, ""]
    return "\n".join(out)


def date_arg(text):
    try:
        if re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}", text):
            return datetime.date.fromisoformat(text).isoformat()
    except ValueError:
        pass
    raise argparse.ArgumentTypeError("not a date YYYY-MM-DD: %r" % text)


def main(argv):
    ap = argparse.ArgumentParser(prog=PROG, description=__doc__.split("\n")[0])
    ap.add_argument("--date", required=True, type=date_arg, help="date of the run, YYYY-MM-DD")
    ap.add_argument("log", metavar="CONSOLE_LOG")
    args = ap.parse_args(argv)
    try:
        with open(args.log, "rb") as f:
            data = f.read()
    except OSError as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 2
    try:
        run = check(parse(data))
    except Bad as e:
        print("%s: %s: refused: %s" % (PROG, args.log, e), file=sys.stderr)
        return 1
    name = os.path.basename(args.log).replace("|", "\\|")
    sys.stdout.write(report(args.date, name, run))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
