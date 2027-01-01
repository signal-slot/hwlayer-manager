#!/usr/bin/env python3
"""Tables from a console log of the RT1170 LCDIFv2 latch probe.

Usage: rt1170-lcdifv2-report.py --date YYYY-MM-DD CONSOLE_LOG

The log is of tests/board/rt1170_lcdifv2_latch_probe. Prints Markdown: the run
facts, one table per sweep and what the app's README, "Reading the cases", tells
the reader to look at. See rt1170-lcdifv2-report-README.md. Exit 0: report
printed; 1: the log is refused (the reason goes to stderr, nothing to stdout);
2: usage or read error.

Portability and timing evidence only, never M1 to M3.
"""
import argparse
import datetime
import os
import re
import sys

PROG = "rt1170-lcdifv2-report"

# Anything before the first "LCDIFV2-" on a line (a time stamp, a log prefix,
# serial noise) is dropped. Lines without it are ignored.
MARK = "LCDIFV2-"
KEYWORD = re.compile(r"LCDIFV2-(?:BOOT|PROBE|INFO|CALL|CAL|POINT|ERROR|DONE)(?= |$)")
ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
# Bytes after the end of a line that are not printable ASCII.
TRAILING = re.compile(r"[^!-~]+$")

# As src/main.c: TOL_NS, outer_ns[] and the bits the README names.
TOL_NS = 5000
OUTER_NS = (-1000000, -300000, -100000, 100000, 300000, 1000000)
VS_BLANK = 1 << 2          # INT_STATUS
SHADOW_LOAD_EN = 1 << 30   # CTRLDESCL5
DELAY_EIGHTHS = (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16, 20, 24, 28, 32)
SETTLE_CALLS, CAL_CALLS = 8, 120
PIXEL_BYTES = 2            # RGB565
# The app computes period_ns_from_root exactly. The bound is wide so that
# rt1170-log-pipeline.test.sh's made-up figures pass; a lost digit is far outside.
ROOT_TOL = 0.10

INT = r"-?[0-9]{1,19}"
NUM = r"[0-9]{1,19}"
HEX = r"0x[0-9a-f]{8}"
# A value that goes into a Markdown cell.
WORD = r"[^\s|`]+"
SWEEPS = ("delay", "phase")


def fields(template, **kinds):
    """A line regex: <name> in the template is a group of the named kind."""
    parts = re.split(r"<(\w+)>", template)
    out = [re.escape(parts[0])]
    for name, text in zip(parts[1::2], parts[2::2]):
        out.append("(?P<%s>%s)" % (name, kinds.get(name, NUM)))
        out.append(re.escape(text))
    return re.compile("".join(out) + "$")


BOOT = fields("LCDIFV2-BOOT app=rt1170_lcdifv2_latch_probe starting display drivers")
HEADER = fields(
    "LCDIFV2-PROBE v1 board=<board> core_hz=<core_hz> panel=<panel> "
    "period_ns_computed=<computed> (devicetree clock, not measured) "
    "delay=<dp>x<dr> phase=<pp>x<pr>", board=WORD, panel=r"[0-9]+x[0-9]+")
# (key in the facts, start of the line, regex)
ONCE = (
    ("display", "LCDIFV2-INFO display=", fields(
        "LCDIFV2-INFO display=<display> ready=<ready> panel=<panel_dev> ready=<panel_ready> "
        "fb_num=<fb_num>", display=WORD, panel_dev=WORD)),
    ("root", "LCDIFV2-INFO lcdifv2_root_hz=", fields(
        "LCDIFV2-INFO lcdifv2_root_hz=<pixel_hz> period_ns_from_root=<from_root> "
        "(computed, not measured) htotal=<htotal> vtotal=<vtotal>")),
    ("dsi", "LCDIFV2-INFO dsi_dpi_root_hz=", fields(
        "LCDIFV2-INFO dsi_dpi_root_hz=<dsi> dsi_dpi_root_hz_before=<dsi_before>")),
    ("dwt", "LCDIFV2-INFO dwt ", fields(
        "LCDIFV2-INFO dwt lsr=<lsr> unlocked=<unlocked> ctrl=<ctrl> count_check_cycles=<count>",
        lsr=HEX, ctrl=HEX)),
    ("buffers", "LCDIFV2-INFO buffers ", fields(
        "LCDIFV2-INFO buffers a=<a> b=<b> bytes=<bytes>", a=HEX, b=HEX)),
    ("start", "LCDIFV2-INFO at=start ", fields("LCDIFV2-INFO at=start uptime_ms=<ms>")),
    ("clean", "LCDIFV2-CAL clean_ns_min=", fields(
        "LCDIFV2-CAL clean_ns_min=<min> clean_ns_median=<median> clean_ns_max=<max>")),
    ("period", "LCDIFV2-CAL calls=", fields(
        "LCDIFV2-CAL calls=<calls> t_ns_min=<min> t_ns_median=<median> t_ns_max=<max> "
        "irregular=<irregular> tol_ns=<tol>")),
    ("totals", "LCDIFV2-INFO calls=", fields(
        "LCDIFV2-INFO calls=<calls> off_returns=<off> (off_returns=0 does not exclude case A)")),
    ("end", "LCDIFV2-INFO at=end ", fields("LCDIFV2-INFO at=end uptime_ms=<ms>")),
)
CALL = fields(
    "LCDIFV2-CALL sweep=<sweep> at_ns=<at_ns> rep=<rep> buf=<buf> entry_cyc=<entry_cyc> "
    "ret_cyc=<ret_cyc> entry_ns=<entry_ns> dur_ns=<dur_ns> boundary=<boundary> "
    "phase_ns=<phase_ns> pos=<pos> int_before=<int_before> l5_wait=<l5_wait> l5_ret=<l5_ret> "
    "l5_frame=<l5_frame> set_last_ns=<set_last> clear_first_ns=<clear>",
    sweep="delay|phase", at_ns=INT, buf="[ab]", entry_ns=INT, phase_ns=INT, pos="at|off",
    int_before=HEX, l5_wait=HEX + "|none", l5_ret=HEX, l5_frame=HEX,
    set_last=INT + "|end|none", clear=INT + "|none")
RANGES = ("dur_ns", "phase_ns", "clear_first_ns")
COUNTS = ("at", "off", "vs_blank_before", "sle_ret", "sle_frame", "sle_cleared")
POINT = fields(
    "LCDIFV2-POINT sweep=<sweep> at_ns=<at_ns> n=<n> " +
    " ".join("%s=<%s>" % (c, c) for c in COUNTS) + " " +
    " ".join("%s_min=<%s_min> %s_max=<%s_max>" % (r, r, r, r) for r in RANGES),
    sweep="delay|phase", at_ns=INT, dur_ns_min=INT, dur_ns_max=INT, phase_ns_min=INT,
    phase_ns_max=INT, clear_first_ns_min=INT + "|none", clear_first_ns_max=INT + "|none")
DONE = fields("LCDIFV2-DONE status=<status> cases=<cases> errors=<errors>",
              status="ok|fail", errors="[01]")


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


def number(text):
    return int(text, 0) if text.startswith("0x") else int(text)


def point_of(f, where):
    p = {"where": where, "sweep": f["sweep"], "at_ns": int(f["at_ns"]), "n": int(f["n"])}
    for name in COUNTS:
        p[name] = int(f[name])
    for r in RANGES:
        pair = (f[r + "_min"], f[r + "_max"])
        if (pair[0] == "none") != (pair[1] == "none"):
            raise Bad("%s: %s_min and %s_max disagree on none" % (where, r, r))
        for end, text in zip(("_min", "_max"), pair):
            p[r + end] = None if text == "none" else int(text)
        if pair[0] != "none" and p[r + "_min"] > p[r + "_max"]:
            raise Bad("%s: %s_min is above %s_max" % (where, r, r))
    return p


def call_of(f, where):
    c = {"where": where, "sweep": f["sweep"], "pos": f["pos"], "set_last": f["set_last"],
         "l5_wait": None if f["l5_wait"] == "none" else number(f["l5_wait"]),
         "clear": None if f["clear"] == "none" else int(f["clear"])}
    for name in ("at_ns", "rep", "dur_ns", "phase_ns", "int_before", "l5_ret", "l5_frame",
                 "entry_cyc", "ret_cyc", "entry_ns", "boundary"):
        c[name] = number(f[name])
    # set_last_ns is a number exactly when the bit was seen to clear.
    if (c["clear"] is None) != (c["set_last"] in ("end", "none")):
        raise Bad("%s: set_last_ns=%s does not go with clear_first_ns=%s" %
                  (where, f["set_last"], f["clear"]))
    # The read that still saw the bit set came before the one that saw it clear.
    if c["clear"] is not None and int(f["set_last"]) > c["clear"]:
        raise Bad("%s: set_last_ns=%s is after clear_first_ns=%s" %
                  (where, f["set_last"], f["clear"]))
    if ((c["pos"] == "at" and abs(c["phase_ns"]) > TOL_NS) or
            (c["pos"] == "off" and abs(c["phase_ns"]) < TOL_NS)):
        raise Bad("%s: pos=%s does not go with phase_ns=%d" % (where, c["pos"], c["phase_ns"]))
    return c


def parse(data):
    """The lines of one run: the facts, and the calls and points in order."""
    text = data.replace(b"\0", b"").decode("utf-8", "replace")
    facts, events, errors = {}, [], []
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
        if key == "LCDIFV2-ERROR":
            errors.append(line)
            continue
        if "done" in facts:
            raise Bad("%s: a line after LCDIFV2-DONE (more than one run in the log?)" % where)
        if key == "LCDIFV2-BOOT":
            once(facts, "boot", match(BOOT, line, where), where, "LCDIFV2-BOOT line")
            if "header" in facts:
                raise Bad("%s: LCDIFV2-BOOT after the header (more than one run in the log?)" %
                          where)
            continue
        if key == "LCDIFV2-PROBE":
            once(facts, "header", match(HEADER, line, where), where, "LCDIFV2-PROBE header")
            continue
        if key == "LCDIFV2-DONE":
            once(facts, "done", match(DONE, line, where), where, "LCDIFV2-DONE line")
            continue
        if key == "LCDIFV2-CALL":
            events.append(("call", call_of(match(CALL, line, where), where)))
        elif key == "LCDIFV2-POINT":
            events.append(("point", point_of(match(POINT, line, where), where)))
        else:
            for name, prefix, regex in ONCE:
                if line.startswith(prefix):
                    once(facts, name, match(regex, line, where), where,
                         "'%s' line" % prefix.strip())
                    break
            else:
                raise Bad("%s: malformed or cut line: %r" % (where, line))
        if "header" not in facts and key in ("LCDIFV2-CALL", "LCDIFV2-POINT"):
            raise Bad("%s: %s before the LCDIFV2-PROBE header (no header, or more than one run)" %
                      (where, key))
    return facts, events, errors


def recompute(calls):
    """What run_point() sums up over the calls of one point."""
    got = {
        "at": sum(c["pos"] == "at" for c in calls),
        "off": sum(c["pos"] == "off" for c in calls),
        "vs_blank_before": sum(bool(c["int_before"] & VS_BLANK) for c in calls),
        "sle_ret": sum(bool(c["l5_ret"] & SHADOW_LOAD_EN) for c in calls),
        "sle_frame": sum(bool(c["l5_frame"] & SHADOW_LOAD_EN) for c in calls),
        "sle_cleared": sum(c["clear"] is not None for c in calls),
    }
    for r, key in zip(RANGES, ("dur_ns", "phase_ns", "clear")):
        values = [c[key] for c in calls if c[key] is not None]
        got[r + "_min"] = min(values) if values else None
        got[r + "_max"] = max(values) if values else None
    return got


def name_of(p):
    return "sweep=%s at_ns=%d" % (p["sweep"], p["at_ns"])


def check_calls(p, calls):
    where = "%s (%s)" % (name_of(p), p["where"])
    for c in calls:
        if (c["sweep"], c["at_ns"]) != (p["sweep"], p["at_ns"]):
            raise Bad("%s: the call of %s belongs to another point: a LCDIFV2-POINT line or "
                      "calls are missing" % (c["where"], name_of(c)))
    reps = [c["rep"] for c in calls]
    if reps != list(range(p["n"])):
        lost = sorted(set(range(p["n"])) - set(reps))
        twice = sorted({r for r in reps if reps.count(r) > 1})
        raise Bad("%s: LCDIFV2-CALL lines are missing or doubled: n=%d, %d lines, missing "
                  "rep %s, doubled rep %s" % (where, p["n"], len(reps), lost or "none",
                                              twice or "none"))
    for field, value in recompute(calls).items():
        if p[field] != value:
            raise Bad("%s: the LCDIFV2-CALL lines give %s=%s, the LCDIFV2-POINT line says %s" %
                      (where, field, "none" if value is None else value,
                       "none" if p[field] is None else p[field]))


def check_phase_points(at):
    """The at_ns of the phase sweep, as phase_point_ns() of src/main.c. Returns
    (centre, step, steps)."""
    count = len(at)
    steps = (count - len(OUTER_NS) - 1) // 2
    if steps < 1 or 2 * steps + 1 + len(OUTER_NS) != count:
        raise Bad("phase=%d points in the header is not a count the app makes" % count)
    centre = at[count // 2]
    step = at[count // 2 + 1] - centre
    half = len(OUTER_NS) // 2
    expect = ([centre + o for o in OUTER_NS[:half]] +
              [centre + i * step for i in range(-steps, steps + 1)] +
              [centre + o for o in OUTER_NS[half:]])
    if step <= 0 or at != expect:
        raise Bad("the phase points are not those of the app: a LCDIFV2-POINT line is missing, "
                  "doubled or out of order")
    return centre, step, steps


def check_facts(facts):
    """What the lines of the run facts repeat of each other."""
    h, root, cal, clean = facts["header"], facts["root"], facts["period"], facts["clean"]
    width, height = (int(v) for v in h["panel"].split("x"))
    if int(facts["buffers"]["bytes"]) != width * height * PIXEL_BYTES:
        raise Bad("panel=%s does not go with the buffers of bytes=%s" %
                  (h["panel"], facts["buffers"]["bytes"]))
    pixel_hz = int(root["pixel_hz"])
    if pixel_hz == 0 or int(h["core_hz"]) == 0:
        raise Bad("a clock of 0 Hz")
    # The app copies the LCDIFv2 root's source and divider to the DSI DPI root.
    if int(facts["dsi"]["dsi"]) != pixel_hz:
        raise Bad("dsi_dpi_root_hz=%s is not lcdifv2_root_hz=%s" %
                  (facts["dsi"]["dsi"], root["pixel_hz"]))
    period = int(root["htotal"]) * int(root["vtotal"]) * 1000000000 // pixel_hz
    if abs(int(root["from_root"]) - period) > ROOT_TOL * period:
        raise Bad("period_ns_from_root=%s, but htotal, vtotal and lcdifv2_root_hz give %d" %
                  (root["from_root"], period))
    if int(cal["calls"]) != CAL_CALLS or int(cal["tol"]) != TOL_NS:
        raise Bad("calls=%s tol_ns=%s, the app prints %d and %d" %
                  (cal["calls"], cal["tol"], CAL_CALLS, TOL_NS))
    for what, f in (("t_ns", cal), ("clean_ns", clean)):
        if not int(f["min"]) <= int(f["median"]) <= int(f["max"]):
            raise Bad("%s: not min <= median <= max" % what)
    t, irregular = int(cal["median"]), int(cal["irregular"])
    if irregular > CAL_CALLS // 10:
        raise Bad("irregular=%d: the app ends such a run with status=fail" % irregular)
    if not irregular and max(t - int(cal["min"]), int(cal["max"]) - t) > TOL_NS + 1:
        raise Bad("irregular=0, but t_ns_min or t_ns_max is more than tol_ns from the median")
    if int(clean["median"]) > t // 2 + 1:
        raise Bad("clean_ns_median is above half of t_ns_median")
    if int(facts["end"]["ms"]) < int(facts["start"]["ms"]):
        raise Bad("at=end uptime_ms is before at=start")


def check_cycles(calls, core_hz):
    """dur_ns against the two cycle counter values of the same line."""
    for c in calls:
        cycles = (c["ret_cyc"] - c["entry_cyc"]) % (1 << 32)
        ns = (cycles * 1000000000 + core_hz // 2) // core_hz
        if abs(ns - c["dur_ns"]) > 2:
            raise Bad("%s: dur_ns=%d, but entry_cyc, ret_cyc and core_hz give %d" %
                      (c["where"], c["dur_ns"], ns))


def check_phase_ns(c, t):
    """For a call the report lists by itself: phase_ns is the return, counted
    from the anchor, less boundary periods. T is rounded to 1 ns."""
    ns = c["entry_ns"] + c["dur_ns"] - c["boundary"] * t
    if abs(ns - c["phase_ns"]) > c["boundary"] // 2 + 2:
        raise Bad("%s: phase_ns=%d, but entry_ns, dur_ns, boundary and t_ns_median give %d" %
                  (c["where"], c["phase_ns"], ns))


def check_delay_points(points, t, core_hz):
    """The at_ns of the delay sweep: delay_eighths[] of src/main.c, in T/8."""
    if len(points) != len(DELAY_EIGHTHS):
        raise Bad("the app makes %d delay points, not %d" % (len(DELAY_EIGHTHS), len(points)))
    for p, eighths in zip(points, DELAY_EIGHTHS):
        # Cut to a whole cycle, and T rounded to 1 ns.
        if abs(p["at_ns"] - eighths * t // 8) > 1000000000 // core_hz + eighths // 8 + 2:
            raise Bad("%s: not %d eighths of t_ns_median=%d" % (name_of(p), eighths, t))


def check(facts, events, errors):
    if "header" not in facts:
        raise Bad("no LCDIFV2-PROBE header")
    if "done" not in facts:
        raise Bad("no LCDIFV2-DONE line (cut log?)")
    done = facts["done"]
    if done["status"] != "ok":
        raise Bad("LCDIFV2-DONE status=%s: %s" %
                  (done["status"], "; ".join(errors) or "no LCDIFV2-ERROR line"))
    if errors:
        raise Bad("LCDIFV2-ERROR line in a run with status=ok: %s" % errors[0])
    if done["errors"] != "0":
        raise Bad("LCDIFV2-DONE status=ok with errors=%s" % done["errors"])
    for name, prefix, _ in ONCE:
        if name not in facts:
            raise Bad("no '%s' line" % prefix.strip())

    have_calls = any(kind == "call" for kind, _ in events)
    points, pending = [], []
    for kind, item in events:
        if kind == "call":
            pending.append(item)
            continue
        if have_calls:
            check_calls(item, pending)
            check_cycles(pending, int(facts["header"]["core_hz"]) or 1)
        item["calls"], pending = pending, []
        points.append(item)
    if pending:
        raise Bad("calls of %s have no LCDIFV2-POINT line" % name_of(pending[0]))

    check_facts(facts)
    h = facts["header"]
    sweeps = {s: [p for p in points if p["sweep"] == s] for s in SWEEPS}
    if [p["sweep"] for p in points] != sorted(p["sweep"] for p in points):
        raise Bad("a delay point after a phase point (more than one run in the log?)")
    for s, count, reps in (("delay", "dp", "dr"), ("phase", "pp", "pr")):
        if len(sweeps[s]) != int(h[count]):
            raise Bad("the header says %s=%s points, the log has %d LCDIFV2-POINT lines: a point "
                      "is missing or doubled" % (s, h[count], len(sweeps[s])))
        for p in sweeps[s]:
            if p["n"] != int(h[reps]):
                raise Bad("%s: n=%d, the header says %s repeats" % (name_of(p), p["n"], h[reps]))
            if p["at"] + p["off"] != p["n"] or any(p[c] > p["n"] for c in COUNTS):
                raise Bad("%s: counts that do not fit n=%d" % (name_of(p), p["n"]))
            if p["dur_ns_min"] is None or p["phase_ns_min"] is None:
                raise Bad("%s: no dur_ns or phase_ns range" % name_of(p))
            if (p["sle_cleared"] == 0) != (p["clear_first_ns_min"] is None):
                raise Bad("%s: sle_cleared=%d does not go with clear_first_ns" %
                          (name_of(p), p["sle_cleared"]))
    at = [p["at_ns"] for p in sweeps["delay"]]
    if any(b <= a for a, b in zip(at, at[1:])):
        raise Bad("the delay points do not ascend: a LCDIFV2-POINT line is doubled or out of order")
    check_delay_points(sweeps["delay"], int(facts["period"]["median"]), int(h["core_hz"]))
    phase = check_phase_points([p["at_ns"] for p in sweeps["phase"]])
    if int(done["cases"]) != len(points):
        raise Bad("LCDIFV2-DONE cases=%s, the log has %d points" % (done["cases"], len(points)))
    # At least one call to find the anchor of each measured one.
    least = SETTLE_CALLS + CAL_CALLS + sum(p["n"] for p in points)
    if int(facts["totals"]["calls"]) < least:
        raise Bad("the totals line says calls=%s, this run makes at least %d" %
                  (facts["totals"]["calls"], least))
    off = sum(p["off"] for p in points)
    if int(facts["totals"]["off"]) != off:
        raise Bad("the totals line says off_returns=%s, the LCDIFV2-POINT lines add up to %d" %
                  (facts["totals"]["off"], off))
    return {"facts": facts, "sweeps": sweeps, "have_calls": have_calls, "phase": phase,
            "t": int(facts["period"]["median"]), "clean": int(facts["clean"]["median"])}


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out += ["| " + " | ".join("none" if c is None else str(c) for c in row) + " |"
            for row in rows]
    return out + [""]


def span(values):
    values = [v for v in values if v is not None]
    return "none" if not values else "%d to %d" % (min(values), max(values))


def run_facts(run):
    f = run["facts"]
    h, root, dsi, cal, clean = f["header"], f["root"], f["dsi"], f["period"], f["clean"]
    rows = [
        ["board", h["board"]],
        ["panel", h["panel"]],
        ["core clock Hz", h["core_hz"]],
        ["LCDIFv2 pixel clock root Hz", root["pixel_hz"]],
        ["DSI DPI clock root Hz (before the app set it)",
         "%s (%s)" % (dsi["dsi"], dsi["dsi_before"])],
        ["period ns from the devicetree clock (computed, not measured)", h["computed"]],
        ["period ns from the clock root (computed, not measured)", root["from_root"]],
        ["measured period T ns, median (min, max)",
         "%s (%s, %s)" % (cal["median"], cal["min"], cal["max"])],
        ["calls timed for T; irregular; tolerance ns",
         "%s; %s; %s" % (cal["calls"], cal["irregular"], cal["tol"])],
        ["D-cache clean time ns, median (min, max)",
         "%s (%s, %s)" % (clean["median"], clean["min"], clean["max"])],
        ["sweeps, points x repeats",
         "delay %sx%s, phase %sx%s" % (h["dp"], h["dr"], h["pp"], h["pr"])],
        ["calls made; off returns", "%s; %s" % (f["totals"]["calls"], f["totals"]["off"])],
        ["uptime ms at start, at end", "%s, %s" % (f["start"]["ms"], f["end"]["ms"])],
    ]
    return ["## Run facts", ""] + table(["fact", "value"], rows)


def sweep_tables(run):
    out = []
    for s, title in (("delay", "Delay sweep (at_ns: entry after the anchor)"),
                     ("phase", "Phase sweep (at_ns: planned interrupt enable after the "
                               "predicted blanking start)")):
        out += ["## " + title, ""]
        if s == "phase":
            centre, step, steps = run["phase"]
            out += ["Fine part: %d to %d ns in steps of %d ns." %
                    (centre - steps * step, centre + steps * step, step), ""]
        out += table(
            ["at_ns", "n"] + list(COUNTS) + [r + " min..max" for r in RANGES],
            [[p["at_ns"], p["n"]] + [p[c] for c in COUNTS] +
             ["none" if p[r + "_min"] is None else
              "%d..%d" % (p[r + "_min"], p[r + "_max"]) for r in RANGES]
             for p in run["sweeps"][s]])
    return out


def case_a(run):
    t, clean, points = run["t"], run["clean"], run["sweeps"]["phase"]
    centre, step, steps = run["phase"]
    half = len(OUTER_NS) // 2
    limit = clean + t // 2
    out = ["## Case A: blanking between the enable and the trigger (phase sweep)", ""]

    # The two signs of a crossing, between points in the order of the sweep.
    order = sorted(range(len(points)), key=lambda i: points[i]["at_ns"])
    found = None
    for a, b in zip(order, order[1:]):
        if points[a]["dur_ns_min"] < limit < points[b]["dur_ns_min"]:
            found = (a, b, "dur_ns grows by about T")
            break
    if not found:
        waited = None
        for i in order:
            p = points[i]
            if abs(p["phase_ns_min"]) <= TOL_NS:
                waited = i
            elif (waited is not None and p["phase_ns_min"] > TOL_NS and p["dur_ns_max"] < limit and
                  abs(p["phase_ns_min"] - p["at_ns"]) <= 2 * TOL_NS):
                found = (waited, i, "phase_ns follows at_ns")
                break
    follows = found is not None and found[2].startswith("phase")
    if not found:
        out += ["**The phase sweep did not cross the blanking start** (by this script's test: no "
                "step in dur_ns_min of about T and no point where phase_ns follows at_ns). Case A "
                "cannot be read from this run. Build again with another "
                "CONFIG_LCDIFV2_PROBE_PHASE_CENTER_NS.", ""]
    else:
        a, b, sign = found
        first, last = half, half + 2 * steps
        if follows:
            # phase_ns cannot be told from at_ns within TOL_NS of a boundary, so
            # there is no lower point to name: only the first one that shows it.
            inside = first < b <= last
            out += ["The sweep crosses the blanking start: phase_ns follows at_ns from at_ns=%d "
                    "on (%s). Within %d ns of a boundary this cannot show, so the start may lie "
                    "below that point." % (points[b]["at_ns"], sign, TOL_NS), ""]
        else:
            inside = first <= a and b <= last
            out += ["The sweep crosses the blanking start between at_ns=%d and at_ns=%d (%s)." %
                    (points[a]["at_ns"], points[b]["at_ns"], sign), ""]
        if inside:
            out += ["That is inside the fine part.", ""]
        else:
            out += ["That is **not inside the fine part**: build again with another "
                    "CONFIG_LCDIFV2_PROBE_PHASE_CENTER_NS.", ""]
    pending = sum(p["vs_blank_before"] for p in run["sweeps"]["delay"])
    if follows or pending:
        out += ["The flag appears to set while its interrupt is disabled: every call enabled just "
                "after the blanking start also returns at once (that is B), and A cannot be told "
                "from it there.", ""]

    # An A return comes at a boundary: it can show only in clear_first_ns.
    def near(v):
        return v is not None and abs(v - t) <= t // 4

    rows = []
    for i, p in enumerate(points):
        around = points[max(i - 1, 0):i + 2]
        if run["have_calls"]:
            for c in p["calls"]:
                others = sorted(o["clear"] for q in around for o in q["calls"]
                                if o is not c and o["clear"] is not None)
                if near(c["clear"]) and others and others[len(others) // 2] < t // 2:
                    check_phase_ns(c, t)
                    rows.append([p["at_ns"], c["rep"], c["clear"], c["dur_ns"], c["phase_ns"]])
        else:
            lows = [q["clear_first_ns_min"] for q in around if q["clear_first_ns_min"] is not None]
            if near(p["clear_first_ns_max"]) and lows and min(lows) < t // 2:
                rows.append([p["at_ns"], p["clear_first_ns_min"], p["clear_first_ns_max"]])
    if run["have_calls"]:
        out += ["Calls with clear_first_ns within T/4 of T while the median of the other calls of "
                "this and the neighbouring points is under T/2: **%d**." % len(rows), ""]
        head = ["at_ns", "rep", "clear_first_ns", "dur_ns", "phase_ns"]
    else:
        out += ["Without CALL lines: points whose clear_first_ns_max is within T/4 of T while a "
                "clear_first_ns_min of this or a neighbouring point is under T/2: **%d**." %
                len(rows), ""]
        head = ["at_ns", "clear_first_ns_min", "clear_first_ns_max"]
    if rows:
        out += table(head, rows)
        out += ["These are calls to look at, not a proof of case A.", ""]
    out += ["A return of case A shows this only if the load happens at the blanking start; if it "
            "happens later, at VSYNC, A looks like C (inferred). **A run without such a call does "
            "not exclude case A**, and off=0 does not exclude it.", ""]
    return out


def case_b(run):
    t, clean = run["t"], run["clean"]
    late = [p for p in run["sweeps"]["delay"] if p["at_ns"] >= t]
    early = [p for p in run["sweeps"]["delay"] if p["at_ns"] < t]
    if not late:
        return []
    out = ["## Case B: a flag already pending (delay sweep, points of one period and more)", ""]
    n = sum(p["n"] for p in late)
    blank = sum(p["vs_blank_before"] for p in late)
    off = sum(p["off"] for p in late)
    out += table(["points", "calls", "vs_blank_before", "off returns",
                  "off returns at points under one period"],
                 [[len(late), n, blank, off, sum(p["off"] for p in early)]])
    if blank:
        out += ["vs_blank_before > 0: the flag sets while its interrupt is disabled.", ""]
    if not blank and not off:
        out += ["vs_blank_before=0 and off=0 at every point: B did not occur in this run.", ""]
    if not off:
        return out
    if run["have_calls"]:
        offs = [c for p in late for c in p["calls"] if c["pos"] == "off"]
        quick = [c for c in offs if c["dur_ns"] <= clean + TOL_NS]
        loading = [c for c in quick if c["l5_ret"] & SHADOW_LOAD_EN]
        out += table(
            ["off returns", "with dur_ns at most clean time + %d ns (returned without waiting)"
             % TOL_NS, "of those, SHADOW_LOAD_EN set at the return (load still pending)",
             "their clear_first_ns"],
            [[len(offs), len(quick), len(loading), span(c["clear"] for c in loading)]])
        odd = [c for c in offs if not c["int_before"] & VS_BLANK]
        for c in odd:
            check_phase_ns(c, t)
        if odd:
            out += ["off returns with vs_blank_before=0 do not fit B. Look at them singly:", ""]
            out += table(["at_ns", "rep", "dur_ns", "phase_ns"],
                         [[c["at_ns"], c["rep"], c["dur_ns"], c["phase_ns"]] for c in odd])
    else:
        out += ["Points with off returns (without CALL lines the single calls cannot be told "
                "apart; the D-cache clean takes %d ns):" % clean, ""]
        out += table(["at_ns", "n", "off", "vs_blank_before", "sle_ret", "dur_ns_min",
                      "dur_ns_max", "clear_first_ns_min", "clear_first_ns_max"],
                     [[p[k] for k in ("at_ns", "n", "off", "vs_blank_before", "sle_ret",
                                      "dur_ns_min", "dur_ns_max", "clear_first_ns_min",
                                      "clear_first_ns_max")] for p in late if p["off"]])
        if any(not p["vs_blank_before"] for p in late if p["off"]):
            out += ["off returns with vs_blank_before=0 do not fit B. Look at them singly.", ""]
    return out


# The README's four readings of an 'at' return, and what none of them covers.
C_ROWS = (
    "l5_wait and l5_ret set, then clear: returned before the bit cleared",
    "l5_wait set, l5_ret clear: cleared before the return",
    "set to the end: not cleared within two periods, the bit does not show the load",
    "never seen set, l5_wait read and clear: may not read back, no conclusion",
    "never seen set, l5_wait none: no read during the wait, no conclusion",
    "another combination: look at the calls",
)


def c_row(c):
    wait = None if c["l5_wait"] is None else bool(c["l5_wait"] & SHADOW_LOAD_EN)
    ret = bool(c["l5_ret"] & SHADOW_LOAD_EN)
    if c["set_last"] == "end":
        return 2
    if ret:
        return 0 if wait and c["clear"] is not None else 5
    if c["clear"] is not None:
        return 5
    if wait:
        return 1
    return 4 if wait is None else 3


def case_c(run):
    points = [p for p in run["sweeps"]["delay"] if p["at"]]
    if not points:
        return []
    out = ["## Case C: the return before the load without a race (at returns of the delay sweep)",
           ""]
    if run["have_calls"]:
        calls = [c for p in points for c in p["calls"] if c["pos"] == "at"]
        rows = []
        for i, text in enumerate(C_ROWS):
            here = [c for c in calls if c_row(c) == i]
            rows.append([text, len(here),
                         span(int(c["set_last"]) for c in here if c["clear"] is not None),
                         span(c["clear"] for c in here)])
        out += ["at returns: %d. Where the bit cleared after the return, it was set_last_ns at "
                "least and clear_first_ns at most after it." % len(calls), ""]
        out += table(["reading", "calls", "set_last_ns", "clear_first_ns"], rows)
    else:
        pure = [p for p in points if not p["off"]]
        out += ["Without CALL lines l5_wait and set_last_ns are not in the log. Only the points "
                "whose returns are all 'at' are listed (%d of %d with an at return)." %
                (len(pure), len(points)), ""]
        out += table(["at_ns", "n", "sle_ret", "sle_frame", "sle_cleared", "clear_first_ns_min",
                      "clear_first_ns_max"],
                     [[p[k] for k in ("at_ns", "n", "sle_ret", "sle_frame", "sle_cleared",
                                      "clear_first_ns_min", "clear_first_ns_max")] for p in pure])
    out += ["That the bit clears when the load happens is an assumption: the sources do not say "
            "so.", ""]
    return out


def report(date, name, run):
    out = ["# RT1170 LCDIFv2 latch probe, %s" % date, "",
           "Log: %s." % name, "",
           "**Portability and timing evidence only**: never counts toward M1 to M3, and does not "
           "choose the M3-06 third target.", ""]
    if run["have_calls"]:
        out += ["Every LCDIFV2-POINT line was checked against its LCDIFV2-CALL lines.", ""]
    else:
        out += ["**The log has no LCDIFV2-CALL lines** (CONFIG_LCDIFV2_PROBE_PRINT_CALLS=n, or "
                "all were lost): this report is from the LCDIFV2-POINT lines alone, and their "
                "counts and ranges were not checked against calls.", ""]
    out += run_facts(run) + sweep_tables(run)
    out += ["## Reading the cases", "",
            "The app prints no verdict. A return off a boundary did not wait for a new blanking "
            "start. A return at one is no proof of a correct wait. off=0 does not exclude case A. "
            "status=ok means only that every point was run. These are registers, not the glass, "
            "on an idle system. Case D (a stale give) is excluded by reading the driver; the log "
            "is not read for it.", ""]
    out += case_a(run) + case_b(run) + case_c(run)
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
        name = os.path.basename(args.log).replace("|", "\\|")
        text = report(args.date, name, check(*parse(data)))
    except Bad as e:
        print("%s: %s: refused: %s" % (PROG, args.log, e), file=sys.stderr)
        return 1
    sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
