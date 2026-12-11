#!/usr/bin/env python3
"""am62p-m3-03-report-skeleton: draft the dated M3-03 board report.

Usage:
  python3 -I scripts/am62p-m3-03-report-skeleton.py --date YYYY-MM-DD
        [--console FILE]
        [--gobit-stats FILE]
        [--params LINE | --params-file FILE]
        [--map-symbols FILE]
        [--photo-manifest FILE] [--camera-check FILE]...
        [--torizon-check FILE] [--r5f-run FILE]
        [--host-time LABEL=TEXT]...
        > m3-03-am62p-report-DATE.md

  --date           the date of the board run (YYYY-MM-DD).  Required: the
                   checker needs it in the heading and in every observed line.
  --console        the output of scripts/am62p-trace-extract.py for the
                   am62p_r5f_m3_03 image (SCENE/HOLD/RESULT lines).
  --gobit-stats    the output of scripts/am62p-gobit-stats.py (GO bit and
                   commit-to-latch figures).
  --params         the -DEXTRA_CFLAGS=... line of
                   scripts/am62p-m3-03-params.py, or --params-file FILE
                   holding that line.  Write --params=LINE: the line starts
                   with -D, which argparse would otherwise read as an option.
  --map-symbols    the output of scripts/map-symbol-provider.py for
                   __aeabi_memclr4.
  --photo-manifest the output of scripts/am62p-photo-manifest.py
                   --scenes 9-12 (the camera-check verdicts come with it).
  --camera-check   a saved output of scripts/camera-check.py; repeatable.
  --torizon-check  the output of scripts/am62p-torizon-check.sh.
  --r5f-run        the summary output of scripts/am62p-r5f-run.sh (its before,
                   start, restored and after lines fill the firmware lines).
                   A line of this input or of --torizon-check that names an
                   address, host name, serial number or UART path is dropped.
  --host-time      LABEL=TEXT, the wall-clock time of one run; repeatable,
                   one field per run.  A bare number is read as seconds.

Every input is optional.  A field with no input is printed as
"not measured: <reason>", the form scripts/check-m3-03-report.sh accepts, so
the draft always holds every section and every line the checker looks for --
including the ones no placeholder can satisfy, which then fail on purpose:
a report with no input must not pass.  Nothing is invented, no file is
written and no board is touched: the tool reads the text files it is given
and prints Markdown on stdout.

The report belongs in docs/m3-03-am62p-report-<date>.md; the session writes
that file by hand and runs scripts/check-m3-03-report.sh on it.  Nothing here
is ever written there by this tool.

Exit: 0 the report was printed (placeholders included), 2 a usage or read
error.  Standard library only.  See am62p-m3-03-report-skeleton-README.md.
"""

import argparse
import datetime
import re
import sys

TOOL = "am62p-m3-03-report-skeleton.py"

# The four scenes of this report, by number.
# Read from source: the scene table of tests/board/am62p_r5f_m3_03/README.md
# and the headings of docs/m3-03-board-test-design.md.
SCENE_NAMES = {
    9: "producer-stop",
    10: "flip-sweep",
    11: "burst",
    12: "cache",
}

# Anything that could name a board, a host or a link goes out of the report
# before it is printed; a hit is reported on stderr, never silently dropped.
# Same list as scripts/m3-report-fill.py, so both tools scrub alike.
SECRET_RES = [
    ("an IPv4 address", re.compile(r"(?<![0-9.])(?:[0-9]{1,3}\.){3}[0-9]{1,3}(?![0-9])")),
    ("an IPv6 address", re.compile(r"(?<![0-9A-Fa-f:])(?:[0-9A-Fa-f]{1,4}:){3,7}[0-9A-Fa-f]{1,4}(?![0-9A-Fa-f:])")),
    ("a MAC address", re.compile(r"(?<![0-9A-Fa-f:-])(?:(?:[0-9A-Fa-f]{2}:){5}|(?:[0-9A-Fa-f]{2}-){5})[0-9A-Fa-f]{2}(?![0-9A-Fa-f:-])")),
    ("a UART path", re.compile(r"/dev/(?:tty[A-Za-z0-9_]*|serial/by-(?:id|path))\S*")),
    ("a user@host", re.compile(r"[A-Za-z0-9_][A-Za-z0-9._-]*@(?!example\.|github\.com)[A-Za-z][A-Za-z0-9-]*\.[A-Za-z]{2,}")),
    ("a private key", re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----")),
]

# A leading [trace] or timestamp marker the extract tools may add; stripped so
# a SCENE line still starts the line in the report.
PREFIX_RE = re.compile(r"^\s*(?:\[[^\]]{0,40}\]\s*)+")
DATE_RE = re.compile(r"[0-9]{4}-[0-9]{2}-[0-9]{2}")
# -DM3_NAME=3u inside a -DEXTRA_CFLAGS=... line.
PARAM_RE = re.compile(r"-D(M3_[A-Za-z0-9_]+)=([0-9]+)u?")
# "SYMBOL __aeabi_memclr4: libc_nano.a(memset.o) section .text addr 0x..."
MAP_RE = re.compile(r"^SYMBOL\s+(\S+):\s+(.*)$")
# "- Scene 9 (hold producer-stop-a): camera-check PASS - [a.jpg](b) sha256 x"
MANIFEST_RE = re.compile(r"^-\s*Scene\s+([0-9]+)(?:\s*\(hold\s+([^)]+)\))?:\s*(.*)$")
# A KEY value line of am62p-torizon-check.sh output.
TORIZON_KEY_RE = re.compile(r"^([A-Z][A-Z0-9_]*)\s+(.*)$")
# The boot id is a board-identifying UUID; it buys nothing in a report.
TORIZON_SKIP_KEYS = ("BOOT_ID", "PROC_UPTIME", "UPTIME", "OSTREE")


# A line of the two board-output inputs that names a host, a serial number or
# a link is dropped whole, not redacted: nothing of it is worth keeping.
HOST_RE = re.compile(
    r"(?<![A-Za-z0-9_-])[A-Za-z0-9][A-Za-z0-9-]*(?:\.[A-Za-z0-9-]+)*"
    r"\.(?:local|lan|home|internal|corp|localdomain|net|com|org|io|dev|de|jp|ch)(?![A-Za-z0-9_-])"
    r"|(?:host ?name|serial|uart|ttyS|ttyUSB|ttyACM)", re.I)


def unsafe(line):
    return HOST_RE.search(line) is not None or any(rx.search(line) for _, rx in SECRET_RES)


def drop_unsafe(lines, notes):
    out = []
    for line in lines:
        if unsafe(line):
            notes.append("a line naming an address, host name, serial number or UART path was dropped from an input")
        else:
            out.append(line)
    return out


def fail(msg):
    sys.stderr.write("%s: %s\n" % (TOOL, msg))
    raise SystemExit(2)


def note(msg):
    sys.stderr.write("%s: %s\n" % (TOOL, msg))


def plural(n, word):
    return "%d %s%s" % (n, word, "" if n == 1 else "s")


def not_measured(reason):
    """'not measured: <reason>', in the form the checker accepts.

    scripts/check-m3-03-report.sh reads the separator and then
    `[^ ]{3,}`, so the reason must open with a word of three or more
    characters: "not measured: no run" would not count as a reason.
    """
    if len(reason.split()[0]) < 3:
        raise ValueError("a 'not measured' reason must open with a word of at least three characters: %r" % reason)
    return "not measured: %s" % reason


def clean(text, notes):
    """One line of report text: whitespace folded, identifiers scrubbed."""
    text = text.replace("\r", "").replace("\n", " ")
    text = re.sub(r"[ \t]+", " ", text).strip()
    text = text.replace("<", "(").replace(">", ")")
    for kind, rx in SECRET_RES:
        if rx.search(text):
            notes.append("%s was redacted from a line of the report" % kind)
            text = rx.sub("[redacted]", text)
    return text


def read_lines(path, notes):
    """Read an input file into cleaned lines.  A path is never printed."""
    try:
        with open(path, "r", encoding="utf-8", errors="replace") as fh:
            raw = fh.read().splitlines()
    except OSError as exc:
        fail("cannot read the %s input (%s)" % (path.rsplit("/", 1)[-1], exc.strerror))
    return [clean(line, notes) for line in raw]


# --------------------------------------------------------------------------
# input parsers: each returns (data, what_is_missing)
# --------------------------------------------------------------------------

def parse_console(path, notes):
    """SCENE/HOLD/RESULT lines of the extracted board console."""
    lines = read_lines(path, notes)
    scenes = dict((n, []) for n in SCENE_NAMES)
    holds = []
    result = None
    body = []
    for raw in lines:
        line = PREFIX_RE.sub("", raw)
        if not line:
            continue
        body.append(line)
        m = re.match(r"^SCENE\s+([0-9]+)\b\s*(.*)$", line)
        if m and int(m.group(1)) in scenes:
            scenes[int(m.group(1))].append(m.group(2).strip())
            continue
        m = re.match(r"^HOLD\s+([0-9]+)\s+([^:]+):", line)
        if m:
            holds.append((int(m.group(1)), m.group(2).strip()))
        if re.match(r"^RESULT\b", line):
            result = line
    return {"body": body, "scenes": scenes, "holds": holds, "result": result}


def parse_gobit(path, notes):
    """The GO bit and commit-to-latch figures of am62p-gobit-stats.py."""
    lines = read_lines(path, notes)
    data = {"setus": None, "interval": None, "commitsummary": None, "commit": None,
            "bound": [], "nosamples": None}
    for raw in lines:
        line = raw.strip()
        if not line:
            continue
        m = re.match(r"^GOSAMPLE\s+SETUS\s+min=([0-9.]+)us median=([0-9.]+)us max=([0-9.]+)us", line)
        if m:
            data["setus"] = m.groups()
            continue
        m = re.match(r"^GOSAMPLE\s+INTERVAL\s+min=([0-9.]+)us median=([0-9.]+)us max=([0-9.]+)us", line)
        if m:
            data["interval"] = m.groups()
            continue
        if line.startswith("GOSAMPLE COMMITSUMMARY"):
            data["commitsummary"] = clean(line, notes)
            m = re.search(r"matched=([0-9]+) min=[0-9.]+us median=([0-9.]+)us max=([0-9.]+)us", line)
            if m:
                data["commit"] = m.groups()
            continue
        if line.startswith("GOSAMPLE BOUND:"):
            data["bound"].append(line)
            continue
        if line.startswith("GOSAMPLE NOSAMPLES"):
            data["nosamples"] = clean(line, notes)
    return data


def parse_params(text, notes):
    """The -D names and values of an am62p-m3-03-params.py flag line."""
    line = clean(text, notes)
    pairs = PARAM_RE.findall(line)
    return {"line": line, "pairs": pairs}


def parse_map(path, notes):
    """The __aeabi_memclr4 answer of map-symbol-provider.py."""
    lines = read_lines(path, notes)
    data = {"provider": None, "pulled": [], "duplicates": [], "absent": False}
    for raw in lines:
        m = MAP_RE.match(raw)
        if m:
            if m.group(2) == "not in map":
                data["absent"] = True
            else:
                data["provider"] = clean(m.group(2), notes)
            continue
        line = raw.strip()
        if line.startswith("pulled in by"):
            data["pulled"].append(clean(line, notes))
        elif line.startswith("DUPLICATE"):
            data["duplicates"].append(clean(line, notes))
    return data


def parse_manifest(path, notes):
    """The photograph and camera-check lines of am62p-photo-manifest.py."""
    lines = read_lines(path, notes)
    entries = []
    for raw in lines:
        m = MANIFEST_RE.match(raw)
        if m:
            entries.append({"scene": int(m.group(1)), "hold": m.group(2), "text": clean(m.group(3), notes), "line": clean(raw, notes)})
    return {"entries": entries, "lines": [clean(line, notes) for line in lines if line.startswith("#") or line.startswith("- ")]}


def parse_camera_checks(paths, notes):
    """The VERDICT lines of the saved camera-check outputs."""
    out = []
    for path in paths:
        lines = read_lines(path, notes)
        verdicts = [clean(line, notes) for line in lines if line.startswith("VERDICT")]
        fails = [clean(line, notes) for line in lines if line.startswith("FAIL")]
        out.append({"name": clean(path.rsplit("/", 1)[-1], notes), "verdicts": verdicts or ["VERDICT: not in the saved output"], "fails": fails})
    return out


def parse_torizon(path, notes):
    """The verdict and KEY lines of am62p-torizon-check.sh output."""
    lines = drop_unsafe(read_lines(path, notes), notes)
    data = {"verdict": None, "keys": []}
    for raw in lines:
        if raw.startswith("TORIZON "):
            data["verdict"] = clean(raw, notes)
            continue
        m = TORIZON_KEY_RE.match(raw)
        if m and m.group(1) not in TORIZON_SKIP_KEYS and m.group(2):
            data["keys"].append((m.group(1), clean(m.group(2), notes)))
    return data


# Lines of the summary of am62p-r5f-run.sh worth a report line.  The log,
# state-file and directory paths of the summary are never kept.
RUN_PREFIXES = ("before:", "start:", "running", "state-after-run:", "restored:",
                "after:", "result:", "note:")
RUN_PATH_RE = re.compile(r"\s+(?:dir|firmware_class\.path|state|log)=\S*")


def parse_r5f_run(path, notes):
    """Firmware and restore lines of the am62p-r5f-run.sh summary."""
    lines = drop_unsafe(read_lines(path, notes), notes)
    out = []
    for raw in lines:
        if raw.startswith(RUN_PREFIXES):
            if raw.startswith(("before:", "start:", "after:")):
                raw = RUN_PATH_RE.sub("", raw)
            out.append(clean(raw, notes))
    return out


def parse_host_times(specs, notes):
    """LABEL=TEXT run times; a bare number is read as seconds."""
    out = []
    for spec in specs:
        label, sep, value = spec.partition("=")
        if not sep:
            label, value = "run", label
        label = clean(label, notes)
        value = clean(value, notes)
        if not value:
            notes.append("an empty host time was dropped")
            continue
        if re.match(r"^[0-9]+(\.[0-9]+)?$", value):
            value = "%s s" % value
        out.append((label, value))
    return out


# --------------------------------------------------------------------------
# report building
# --------------------------------------------------------------------------

class Report(object):
    """The report as sections; each section names the tags it carries."""

    def __init__(self, date):
        self.date = date
        self.sections = []
        self.missing = []

    def section(self, title):
        self.sections.append([title, []])
        return self.sections[-1][1]

    @property
    def body(self):
        return self.sections[-1][1]

    def placeholder(self, field, reason):
        """Record a field that stays 'not measured'."""
        self.missing.append((field, reason))
        return not_measured(reason)

    def tags(self):
        """The per-section tag line check-doc-tags.sh expects, computed last."""
        for title, lines in self.sections:
            text = "\n".join(lines)
            found = []
            if re.search(r"(?<![a-z])observed", text):
                found.append("observed %s" % self.date)
            if re.search(r"read from source", text, re.I):
                found.append("read from source")
            if re.search(r"(?<![a-z])inferred", text):
                found.append("inferred")
            if found:
                lines.append("")
                lines.append("Tags in this section: %s." % ", ".join(found))
            else:
                lines.append("")
                lines.append("Tags in this section: none, this section states no measurement.")

    def text(self):
        self.tags()
        out = []
        for title, lines in self.sections:
            out.append("## %s" % title)
            out.append("")
            out.extend(lines)
            out.append("")
        return "\n".join(out).rstrip("\n") + "\n"


def build(date, args, notes):
    rep = Report(date)
    used = []

    console = parse_console(args.console, notes) if args.console else None
    if console:
        used.append("--console (the output of scripts/am62p-trace-extract.py)")

    # ---- Date ------------------------------------------------------------
    b = rep.section("Date")
    b.append("Date: %s (the date of the board run this report is about)." % date)
    b.append("")
    b.append("The report is a draft written by `scripts/%s`; every 'not measured' line of it has to be replaced before it is committed." % TOOL)

    # ---- Run -------------------------------------------------------------
    b = rep.section("Run")
    if console and console["body"]:
        b.append("The image was run through `scripts/am62p-r5f-run.sh`; the"
                 " console below is the remoteproc trace buffer of that run, not"
                 " a serial line.")
    else:
        b.append("This report is about a run made through"
                 " `scripts/am62p-r5f-run.sh`, whose console is the remoteproc"
                 " trace buffer and not a serial line. Nothing of that run is in"
                 " this draft yet.")
    b.append("")
    b.append("read from source: the run procedure of `scripts/am62p-r5f-run.sh`"
             " and docs/m3-03-session-procedure.md.")
    b.append("")
    if console and console["result"]:
        b.append("observed %s: %s" % (date, console["result"]))
        b.append("")
        b.append("The RESULT line above is the console's own; a scene can print"
                 " PASS while a HOLD still needs the photograph and the register"
                 " log to be judged.")
    else:
        reason = ("the console file has no RESULT line"
                  if console else "the console file was not supplied")
        b.append("RESULT: %s" % rep.placeholder("result-line", reason))

    # ---- Board, BSP, kernel and firmware ----------------------------------
    b = rep.section("Board, BSP, kernel and firmware")
    tz = parse_torizon(args.torizon_check, notes) if args.torizon_check else None
    run = parse_r5f_run(args.r5f_run, notes) if args.r5f_run else None
    if run is not None:
        used.append("--r5f-run (the summary of scripts/am62p-r5f-run.sh)")
    keys = dict(tz["keys"]) if tz else {}
    remote = [v for k, v in (tz["keys"] if tz else []) if k == "REMOTEPROC"]
    bsp = " ".join(keys[k] for k in ("OS_PRETTY_NAME", "OS_VERSION_ID") if keys.get(k))
    b.append("Board: Verdin AM62P (as the plan names it; no board identifier is in this file).")
    b.append("")
    if bsp:
        b.append("- observed %s: BSP, os-release as read by scripts/am62p-torizon-check.sh: %s" % (date, bsp))
    else:
        b.append("- BSP: %s" % rep.placeholder("bsp", "missing os-release line in a --torizon-check input"))
    if keys.get("KERNEL"):
        b.append("- observed %s: kernel, uname -r: %s" % (date, keys["KERNEL"]))
    else:
        b.append("- kernel: %s" % rep.placeholder("kernel", "missing KERNEL line in a --torizon-check input"))
    for v in remote:
        b.append("- observed %s: remoteproc, %s" % (date, re.sub(r"^\S+ ", "", v)))
    if run:
        for line in run:
            b.append("- observed %s: firmware run, %s" % (date, line))
    else:
        b.append("- firmware image: %s" % rep.placeholder("firmware-image", "the --r5f-run summary was not supplied"))
    b.append("- panel: %s" % rep.placeholder("panel", "the panel is not named in any tool output"))
    b.append("- fixes: %s" % rep.placeholder("fixes", "fixes made during the session are for the session to list"))

    # ---- Scene results ---------------------------------------------------
    b = rep.section("Scene results")
    b.append("One line per scene, from the console of this run. The names are"
             " read from source: the scene table of"
             " tests/board/am62p_r5f_m3_03/README.md.")
    b.append("")
    for n in sorted(SCENE_NAMES):
        name = SCENE_NAMES[n]
        lines = console["scenes"][n] if console else []
        if not lines:
            reason = ("the console file has no SCENE %d line" % n if console
                      else "the console file was not supplied")
            b.append("SCENE %d %s: %s" % (n, name, rep.placeholder("scene-%d" % n, reason)))
            continue
        oks = sum(1 for line in lines if ": ok" in line or line.endswith("ok"))
        bads = sum(1 for line in lines if "FAIL" in line or ": err" in line)
        skips = sum(1 for line in lines if "skipped" in line)
        if bads:
            verdict = "FAIL (%s of %s report a failure)" % (plural(bads, "line"), plural(len(lines), "SCENE line"))
        elif skips:
            verdict = "not run on the board (%s)" % "; ".join(
                line for line in lines if "skipped" in line)
        else:
            verdict = "PASS (%d of %s ok)" % (oks, plural(len(lines), "SCENE line"))
        b.append("SCENE %d %s: %s" % (n, name, verdict))
    b.append("")
    b.append("inferred: a scene the host skipped is not a pass; the line of the"
             " scene that says it was skipped on the host has to be quoted.")

    # ---- Console ---------------------------------------------------------
    b = rep.section("Console (trace buffer)")
    if console and console["body"]:
        b.append("observed %s: the console of the run, verbatim apart from the"
                 " scrubbing this tool does to every line." % date)
        b.append("")
        b.append("```")
        b.extend(console["body"])
        b.append("```")
    else:
        reason = ("the console file holds no SCENE line" if console
                  else "the console file was not supplied")
        b.append(rep.placeholder("console", reason))

    # ---- GO bit ----------------------------------------------------------
    b = rep.section("GO bit and commit-to-latch (M3-01)")
    gobit = parse_gobit(args.gobit_stats, notes) if args.gobit_stats else None
    if gobit:
        used.append("--gobit-stats (the output of scripts/am62p-gobit-stats.py)")
    interval = ""
    if gobit and gobit["interval"]:
        interval = " (the sampling interval of the sampler was %s us at its median)" % gobit["interval"][1]
    if gobit and gobit["setus"]:
        b.append("observed %s: GO bit set for at most %s us, median %s us over"
                 " the samples that saw both ends%s." % (date, gobit["setus"][2], gobit["setus"][1], interval))
    else:
        reason = ("the sampler collected no sample" if gobit and gobit["nosamples"]
                  else "the am62p-gobit-stats.py output holds no sampled set period"
                  if gobit else "the am62p-gobit-stats.py output was not supplied")
        b.append("GO bit: %s" % rep.placeholder("go-bit", reason))
    b.append("")
    if gobit and gobit["commit"]:
        matched, med, hi = gobit["commit"]
        b.append("observed %s: commit-to-latch is at most %s us over %s matched"
                 " commits, median %s us." % (date, hi, matched, med))
        b.append("")
        b.append("read from source: the tool's own summary, %s" % gobit["commitsummary"])
        b.append("")
        b.append("inferred: the bound is taken at the first sample after the"
                 " commit, so the real latency is shorter by at most one"
                 " sampling interval.")
    else:
        reason = ("the sampler collected no matched commit" if gobit and gobit["nosamples"]
                  else "the am62p-gobit-stats.py output holds no matched commit"
                  if gobit else "the am62p-gobit-stats.py output was not supplied")
        b.append("commit-to-latch: %s" % rep.placeholder("commit-to-latch", reason))
    for line in gobit["bound"] if gobit else []:
        b.append("")
        b.append("read from source: the tool's own bound, %s" % line[len("GOSAMPLE BOUND:"):].strip())

    # ---- Parameters ------------------------------------------------------
    b = rep.section("Scene parameters used")
    params = None
    if args.params_file:
        params = parse_params(read_first_line(args.params_file, notes), notes)
    elif args.params:
        params = parse_params(args.params, notes)
    if params and params["pairs"]:
        used.append("the -D flag line of scripts/am62p-m3-03-params.py")
        b.append("inferred: every value below is derived by"
                 " scripts/am62p-m3-03-params.py from the measured GO bit and"
                 " frame figures; none of them is a measurement.")
        b.append("")
        for name, value in params["pairs"]:
            b.append("%s = %s" % (name, value))
        b.append("")
        b.append("The flag line that produced them:")
        b.append("")
        b.append("```")
        b.append(params["line"])
        b.append("```")
    elif params:
        reason = "the parameter line carries no -DM3_... value"
        b.append("M3_BURST_N: %s" % rep.placeholder("m3-params", reason))
        b.append("")
        b.append("observed %s: the parameter line that was supplied reads"
                 " `%s`." % (date, params["line"]))
    else:
        b.append("M3_BURST_N: %s" % rep.placeholder("m3-params",
                 "the am62p-m3-03-params.py output was not supplied"))
        b.append("")
        b.append("The report has to name the parameters the image was built"
                 " with, because the burst and sweep lengths of scenes 10 and 11"
                 " are what those scenes measured.")

    # ---- memclr4 ---------------------------------------------------------
    b = rep.section("Which object supplies __aeabi_memclr4 (M3-05)")
    if args.map_symbols:
        used.append("--map-symbols (the output of scripts/map-symbol-provider.py)")
    mapping = parse_map(args.map_symbols, notes) if args.map_symbols else None
    if mapping and mapping["provider"]:
        b.append("observed %s: __aeabi_memclr4 is supplied by %s, read from the"
                 " map file of the image through"
                 " scripts/map-symbol-provider.py." % (date, mapping["provider"]))
    else:
        reason = ("the map file does not carry the symbol"
                  if mapping and mapping["absent"]
                  else "the map-symbol-provider.py output names no symbol"
                  if mapping else "the map-symbol-provider.py output was not supplied")
        b.append("__aeabi_memclr4: %s" % rep.placeholder("memclr4", reason))
    extra = ["- read from source: the symbol is %s" % line for line in (mapping["pulled"] if mapping else [])]
    extra += ["- read from source: %s" % line for line in (mapping["duplicates"] if mapping else [])]
    if extra:
        b.append("")
        b.extend(extra)
    if not (mapping and (mapping["provider"] or mapping["absent"])):
        b.append("")
        b.append("The symbol decides where the scene 12 cache work runs, so the"
                 " object that supplies it belongs in the report.")

    # ---- Photographs -----------------------------------------------------
    b = rep.section("Photograph and camera-check verdicts")
    manifest = parse_manifest(args.photo_manifest, notes) if args.photo_manifest else None
    if manifest:
        used.append("--photo-manifest (the output of scripts/am62p-photo-manifest.py)")
    checks = parse_camera_checks(args.camera_check, notes) if args.camera_check else []
    if checks:
        used.append("the saved camera-check outputs")
    if manifest and manifest["entries"]:
        for entry in manifest["entries"]:
            b.append(entry["line"])
        b.append("")
        b.append("A picture is judged together with the console and the register"
                 " log, never alone (docs/m3-03-session-procedure.md).")
    else:
        reason = ("the photo manifest holds no Scene line" if manifest
                  else "the photo manifest was not supplied")
        b.append("- Photographs: %s" % rep.placeholder("photo-manifest", reason))
    if checks:
        b.append("")
    for check in checks:
        b.append("- camera-check %s: %s" % (check["name"], "; ".join(check["verdicts"])))
        for line in check["fails"]:
            b.append("  - %s" % line)
    if (manifest and manifest["entries"]) or checks:
        b.append("")
        b.append("observed %s: the verdicts above are the tool's; what they saw"
                 " is for the reader to check against the console." % date)

    # ---- HOLD coverage ---------------------------------------------------
    b = rep.section("HOLD coverage")
    if console and manifest:
        console_holds = console["holds"]
        photo_holds = set((e["scene"], e["hold"]) for e in manifest["entries"] if e["hold"])
        for n, name in console_holds:
            if (n, name) in photo_holds:
                b.append("- HOLD %d %s: a console line and a photograph." % (n, name))
            else:
                b.append("- HOLD %d %s: a console line, and %s" % (n, name,
                         rep.placeholder("hold-%d-%s" % (n, name),
                                         "the manifest holds no photograph line")))
        for entry in manifest["entries"]:
            if entry["hold"] and (entry["scene"], entry["hold"]) not in console_holds:
                b.append("- Scene %d (hold %s): a photograph, and no HOLD line in"
                         " the console." % (entry["scene"], entry["hold"]))
        b.append("")
        b.append("read from source: docs/m3-03-session-procedure.md counts a"
                 " photograph against the HOLD of the console, so the manifest"
                 " cannot tell on its own that a HOLD is missing.")
    else:
        reason = ("the console and the photo manifest were not both supplied"
                  if console or manifest
                  else "neither a console nor a photo manifest was supplied")
        b.append("- HOLD coverage: %s" % rep.placeholder("hold-coverage", reason))

    # ---- Restore and Torizon ---------------------------------------------
    b = rep.section("Restore and Torizon confirmation")
    torizon = parse_torizon(args.torizon_check, notes) if args.torizon_check else None
    if torizon:
        used.append("--torizon-check (the output of scripts/am62p-torizon-check.sh)")
    if torizon and torizon["verdict"]:
        b.append("observed %s: the verdict, pasted as the tool printed it." % date)
        b.append("")
        b.append("```")
        b.append(torizon["verdict"])
        b.append("```")
        if torizon["keys"]:
            b.append("")
        for key, value in torizon["keys"]:
            b.append("- observed %s: the check's own %s line, %s" % (date, key, value))
        if not torizon["verdict"].startswith("TORIZON UP"):
            b.append("")
            b.append("The board is not on the Torizon boot chain: put it back and"
                     " re-run scripts/am62p-torizon-check.sh before this report"
                     " is committed.")
    else:
        reason = ("the am62p-torizon-check.sh output holds no verdict line"
                  if torizon else "the am62p-torizon-check.sh output was not supplied")
        b.append("Torizon: %s" % rep.placeholder("torizon-up", reason))
        b.append("")
        b.append("The report needs the tool's own verdict line, pasted verbatim;"
                 " nothing here invents one.")

    # ---- Host time -------------------------------------------------------
    b = rep.section("Host time per run")
    host_times = parse_host_times(args.host_time, notes) if args.host_time else []
    if host_times:
        used.append("the run times given with --host-time")
        b.append("observed %s: the wall clock of each run, as the session"
                 " measured it." % date)
        b.append("")
        for label, value in host_times:
            b.append("- host time per run: %s, %s." % (label, value))
        b.append("")
        b.append("A run time is what a repeat costs; it is not a measurement of"
                 " the board.")
    else:
        b.append("- host time per run: %s" % rep.placeholder("host-time",
                 "the run times were not recorded"))

    # ---- Not measured ----------------------------------------------------
    b = rep.section("Not measured")
    if rep.missing:
        b.append("Every line below is a placeholder. Replace it with a value and"
                 " its evidence, or with the real reason, before the report is"
                 " committed; `sh scripts/check-m3-03-report.sh` has to print"
                 " `REPORT PASS` on the finished file.")
        b.append("")
        for field, reason in rep.missing:
            b.append("- %s: %s" % (field, not_measured(reason)))
    else:
        b.append("No field of this draft is a placeholder: every input was"
                 " supplied. Check that each figure still matches the file it"
                 " came from.")

    return rep, used


def read_first_line(path, notes):
    lines = read_lines(path, notes)
    if not lines:
        fail("the file given as a parameter line is empty")
    return lines[0]


def parse_args(argv):
    ap = argparse.ArgumentParser(add_help=True, description=__doc__.splitlines()[0])
    ap.add_argument("--date", required=True, help="date of the board run, YYYY-MM-DD")
    ap.add_argument("--console", help="the output of scripts/am62p-trace-extract.py")
    ap.add_argument("--gobit-stats", help="the output of scripts/am62p-gobit-stats.py")
    ap.add_argument("--params", help="the -DEXTRA_CFLAGS=... line of scripts/am62p-m3-03-params.py")
    ap.add_argument("--params-file", help="a file holding that line")
    ap.add_argument("--map-symbols", help="the output of scripts/map-symbol-provider.py")
    ap.add_argument("--photo-manifest", help="the output of scripts/am62p-photo-manifest.py")
    ap.add_argument("--camera-check", action="append", default=[],
                    help="a saved output of scripts/camera-check.py; repeatable")
    ap.add_argument("--torizon-check", help="the output of scripts/am62p-torizon-check.sh")
    ap.add_argument("--r5f-run", help="the summary output of scripts/am62p-r5f-run.sh")
    ap.add_argument("--host-time", action="append", default=[], metavar="LABEL=TEXT",
                    help="the wall clock of one run; repeatable, a bare number is seconds")
    args = ap.parse_args(argv)
    if not DATE_RE.match(args.date):
        raise SystemExit(usage_error("%s is not a date: use YYYY-MM-DD" % args.date))
    try:
        datetime.date(*[int(part) for part in args.date.split("-")])
    except ValueError:
        raise SystemExit(usage_error("%s is not a date: use YYYY-MM-DD" % args.date))
    return args


def usage_error(msg):
    sys.stderr.write("%s: %s\n" % (TOOL, msg))
    return 2


def render(rep, used, notes, date):
    head = []
    head.append("# M3-03 AM62P board report %s" % date)
    head.append("")
    head.append("Scenes 9 to 12 of `tests/board/am62p_r5f_m3_03` on a Verdin"
                " AM62P, run through `scripts/am62p-r5f-run.sh`. This draft was"
                " written by `scripts/%s` on %s from the inputs listed under"
                " \"Inputs\"." % (TOOL, date))
    head.append("")
    head.append("**This file is a draft.** A field whose input was not supplied"
                " says `not measured: <reason>`, the form"
                " `scripts/check-m3-03-report.sh` accepts, so every section and"
                " every line the checker wants is here from the start. Nothing is"
                " invented in its place: replace each line with a value and its"
                " evidence, or with the real reason, and make the checker print"
                " `REPORT PASS` before the report is committed.")
    head.append("")
    head.append("Inputs used: %s" % ("; ".join(used) if used else "none; every field is a placeholder"))
    head.append("")
    head.append("Evidence tags follow docs/board-tests.md: observed is a value"
                " read from the board or from a tool run on its output and"
                " carries a date, read from source is a value stated in a file"
                " of this repository, inferred is a value that follows from what"
                " is stated. Each section ends with the tags it carries.")
    head.append("")
    head.append("No board address, host name, IP, serial number or UART path is"
                " in this file; every line taken from an input has been through"
                " the same scrubbing as scripts/m3-report-fill.py applies.")
    head.append("")
    tail = []
    if notes:
        tail.append("Scrubbing notes for this draft, kept here so a redaction is"
                    " never silent:")
        tail.append("")
        for item in sorted(set(notes)):
            tail.append("- %s" % item)
        tail.append("")
    tail.append("The finished report goes to `docs/m3-03-am62p-report-%s.md`;" % date)
    tail.append("`sh scripts/check-m3-03-report.sh` on it must print `REPORT PASS`.")
    tail.append("")
    return ("\n".join(head).rstrip("\n") + "\n\n" + rep.text().rstrip("\n")
            + "\n\n" + "\n".join(tail).rstrip("\n") + "\n")


def main(argv=None):
    args = parse_args(sys.argv[1:] if argv is None else argv)
    date = args.date
    notes = []
    try:
        rep, used = build(date, args, notes)
    except ValueError as exc:
        fail(str(exc))
    sys.stdout.write(render(rep, used, notes, date))
    missing = [field for field, _ in rep.missing]
    if missing:
        note("%d field(s) stay placeholders (%s)" % (len(missing), ", ".join(missing)))
        note("the draft will not pass scripts/check-m3-03-report.sh until they are filled")
    else:
        note("every input was supplied; the draft still needs a human read")
    note("write the finished report to docs/m3-03-am62p-report-%s.md by hand" % date)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except BrokenPipeError:
        sys.exit(0)