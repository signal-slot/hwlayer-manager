#!/usr/bin/env python3
"""board-scenarios.sh logs to one board section of a dated results doc.

usage: scenario-report.py --board NAME [--pictures FILE] [--disclaimer] LOG...
See scripts/scenario-report-README.md. Standard library only.
"""
import argparse
import os
import re
import sys

ROWS = ["A1", "A2", "A3", "A4", "A5", "A6"]
ISO = r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:Z|[+-]\d{2}:\d{2})?"
RE_ISO = re.compile(ISO)
# `[TIME] A1 name RESULT`, as printed by board-scenarios.sh (TIME prefixed by
# the caller).
RE_SUMMARY = re.compile(
    r"^(?:\[?(?P<ts>" + ISO + r")\]?\s+)?(?P<row>A[1-6])\s+(?P<name>[\w-]+)\s+"
    r"(?P<res>PASS|FAIL|BLOCKED|NOT-RUN)"
    r"(?:\s+host_start=(?P<hs>" + ISO + r")\s+host_end=(?P<he>" + ISO + r")"
    r"\s+host_seconds=(?P<hsec>\d+))?\s*$")
RE_HOSTKV = re.compile(r"^host_(start|end|seconds)=(\S+)\s*$")
# A standalone time line applies to the summary lines after it.
RE_TIMELINE = re.compile(
    r"^(?:#\s*)?(?:host[ -]?time|date|time)\s*[:=]?\s*(?P<ts>" + ISO + r")\s*$",
    re.I)
RE_SCENARIO = re.compile(r"^SCENARIO\s+([\w-]+)\s+(PASS|FAIL|BLOCKED|NOT-RUN)\s*$")
RE_TRACE = re.compile(r"^trace:\s.*$")
# `trace failure: ...` in a result.txt block, or the same text on the summary
# stream prefixed `A1 startup `.
# A well-formed `trace:` record is `trace: none (...)` or key=<decimal> pairs.
RE_TGOOD = re.compile(r"^trace:\s+(?:none\b.*|[a-z_]+=\d+(?:\s+[a-z_]+=\d+)*)$")
RE_TFAIL = re.compile(r"^(?:A[1-6]\s+(?P<name>[\w-]+)\s+)?trace failure:\s.*$")
RE_TFPFX = re.compile(r"^A[1-6]\s+[\w-]+\s+")
# `PROVOKE name PASS|FAIL host_start=.. host_end=.. host_seconds=..` and
# `VERDICT provoke-name PASS|FAIL reason`, printed by `board-scenarios.sh
# --provoke` after the rows.
RE_PROVOKE = re.compile(
    r"^PROVOKE\s+(?P<name>[\w-]+)\s+(?P<res>PASS|FAIL)"
    r"(?:\s+host_start=(?P<hs>" + ISO + r")\s+host_end=(?P<he>" + ISO + r")"
    r"\s+host_seconds=(?P<hsec>\d+))?\s*$")
RE_PVERDICT = re.compile(
    r"^VERDICT\s+provoke-(?P<name>[\w-]+)\s+(?P<res>PASS|FAIL)\b\s*(?P<r>.*)$")
# A4's `pre_revoke_hold ms=<N> frames=<n>` record (harness --pre-revoke-ms).
RE_PREHOLD = re.compile(r"^pre_revoke_hold\s+ms=(?P<ms>\d+)\s+frames=(?P<fr>\d+)\s*$")
RE_REASON = re.compile(r"^(?:BLOCKED|failed):\s*(?P<r>.+)$")

FILE_EXT = {"log", "txt", "json", "png", "md", "sh", "py", "rs", "toml", "c",
            "h", "csv"}
RE_IPV4 = re.compile(r"\b\d{1,3}(?:\.\d{1,3}){3}(?::\d+)?\b")
RE_MAC = re.compile(r"\b[0-9A-Fa-f]{2}(?::[0-9A-Fa-f]{2}){5}\b")
RE_USERHOST = re.compile(r"\b[\w.-]+@[\w.-]+\b")
RE_URL = re.compile(r"\b[a-z][a-z0-9+.-]*://\S+", re.I)
RE_TTY = re.compile(r"/dev/(?:tty|serial|cu\.)\S*")
RE_DOTTED = re.compile(r"\b[A-Za-z0-9][A-Za-z0-9-]*(?:\.[A-Za-z0-9-]+)+\b")
RE_SERIAL = re.compile(r"\b(?:serial|s/n|sn)\s*[:=]?\s*\S+", re.I)
MASK = "<redacted>"


def _dotted(m):
    last = m.group(0).rsplit(".", 1)[1].lower()
    return m.group(0) if last in FILE_EXT or last.isdigit() else MASK


def trace_invalid(traces):
    """Note for a row with malformed `trace:` records, else []."""
    n = sum(1 for t in traces if not RE_TGOOD.match(t.strip()))
    return ["trace invalid: %d malformed" % n] if n else []


def sanitize(text):
    """Strip anything that looks like an address, host name, serial or tty."""
    text = RE_URL.sub(MASK, text)
    text = RE_USERHOST.sub(MASK, text)
    text = RE_MAC.sub(MASK, text)
    text = RE_IPV4.sub(MASK, text)
    text = RE_TTY.sub(MASK, text)
    text = RE_SERIAL.sub(MASK, text)
    text = RE_DOTTED.sub(_dotted, text)
    return text.replace("|", "/").replace("\n", " ").strip()


def parse_log(path, rows, prov=None):
    """Fill rows[row] = dict(res, name, ts, reasons) from one log."""
    cur_ts = None
    # A run is (scenario name, n): the n-th SCENARIO block and the n-th
    # summary line of that name belong together (both appear in run order).
    # Summary-stream `A1 name trace failure:` lines belong to the latest
    # summary line of that name.
    scen = {}      # run -> reasons seen under its SCENARIO block
    block = None
    nblocks = {}   # name -> SCENARIO blocks seen so far
    nsums = {}     # name -> summary lines seen so far
    traces = {}    # run -> `trace:` lines, verbatim
    tfails = {}    # run -> `trace failure:` lines, verbatim, no repeats
    hostkv = {}    # run -> host_start/end/seconds from result.txt
    holds = {}     # run -> `pre_revoke_hold ms=.. frames=..` text
    pend_hold = None  # a record seen outside any block: next block's
    found = []
    pfound = {}    # provoke name -> dict, later runs replace earlier ones
    with open(path, errors="replace") as fh:
        for line in fh:
            line = line.rstrip("\n")
            m = RE_TIMELINE.match(line.strip())
            if m:
                cur_ts = m.group("ts")
                continue
            m = RE_PROVOKE.match(line.strip())
            if m:
                block = None
                pfound[m.group("name")] = {
                    "res": m.group("res"), "hs": m.group("hs"),
                    "he": m.group("he"), "hsec": m.group("hsec"),
                    "reason": "", "traces": [], "reasons": []}
                continue
            m = RE_PVERDICT.match(line.strip())
            if m:
                block = None
                d = pfound.setdefault(m.group("name"), {
                    "res": m.group("res"), "hs": None, "he": None,
                    "hsec": None, "traces": [], "reasons": []})
                d["res"] = m.group("res")
                d["reason"] = m.group("r").strip()
                continue
            m = RE_PREHOLD.match(line.strip())
            if m:
                text = "pre_revoke_hold ms=%s frames=%s" % (m.group("ms"),
                                                            m.group("fr"))
                if block:
                    holds[block] = text
                else:
                    pend_hold = text
                continue
            m = RE_SCENARIO.match(line)
            if m:
                n = nblocks.get(m.group(1), 0)
                nblocks[m.group(1)] = n + 1
                block = (m.group(1), n)
                scen.setdefault(block, [])
                if pend_hold:
                    holds[block] = pend_hold
                    pend_hold = None
                continue
            m = RE_HOSTKV.match(line)
            if m and block:
                hostkv.setdefault(block, {})[m.group(1)] = m.group(2)
                continue
            m = RE_TFAIL.match(line.strip())
            if m and (m.group("name") or block):
                if m.group("name"):
                    key = (m.group("name"),
                           max(nsums.get(m.group("name"), 0) - 1, 0))
                else:
                    key = block
                lst = tfails.setdefault(key, [])
                text = RE_TFPFX.sub("", line.strip())
                if text not in lst:
                    lst.append(text)
                continue
            if block and RE_TRACE.match(line):
                traces.setdefault(block, []).append(line.rstrip())
                continue
            m = RE_REASON.match(line)
            if m and block:
                scen[block].append(m.group("r"))
                continue
            m = RE_SUMMARY.match(line.strip())
            if m:
                block = None
                nm = m.group("name")
                nsums[nm] = nsums.get(nm, 0) + 1
                found.append((m.group("row"), nsums[nm] - 1, {
                    "res": m.group("res"), "name": m.group("name"),
                    "ts": m.group("ts") or m.group("hs") or cur_ts,
                    "hs": m.group("hs"), "he": m.group("he"),
                    "hsec": m.group("hsec")}))
    for row, n, r in found:
        run = (r["name"], n)
        r["reasons"] = scen.get(run, [])
        r["traces"] = traces.get(run, [])
        r["tfails"] = tfails.get(run, [])
        r["hold"] = holds.get(run)
        kv = hostkv.get(run, {})
        r["hs"] = r["hs"] or kv.get("start")
        r["he"] = r["he"] or kv.get("end")
        r["hsec"] = r["hsec"] or kv.get("seconds")
        r["ts"] = r["ts"] or r["hs"]
        rows[row] = r
    if prov is not None:
        for nm, d in pfound.items():
            run = ("provoke-" + nm, nblocks.get("provoke-" + nm, 1) - 1)
            d["traces"] = traces.get(run, [])
            d["reasons"] = scen.get(run, [])
            kv = hostkv.get(run, {})
            d["hs"] = d["hs"] or kv.get("start")
            d["he"] = d["he"] or kv.get("end")
            d["hsec"] = d["hsec"] or kv.get("seconds")
            prov[nm] = d


def parse_pictures(path):
    """pictures.log lines: ROW PHASE TIME FILE VERDICT... -> {row: [text]}."""
    pics = {}
    with open(path, errors="replace") as fh:
        for line in fh:
            f = line.split(None, 4)
            if len(f) < 5 or not re.fullmatch(r"A[1-6]", f[0]):
                continue
            pics.setdefault(f[0], []).append("picture %s %s" % (f[1], f[4].strip()))
    return pics


def render(board, rows, pics, disclaimer, prov=None):
    out = []
    if disclaimer:
        out += ["These runs are portability evidence and never count toward "
                "M1, M2 or M3.", ""]
    out += ["## Board: " + board, "",
            "| Row | Verdict | Host time | Tag | Detail |",
            "| --- | --- | --- | --- | --- |"]
    no_time = []
    for row in ROWS:
        r = rows.get(row)
        if r is None:
            verdict, ts, detail = "BLOCKED", "", "not in log"
        else:
            verdict = {"NOT-RUN": "SKIPPED"}.get(r["res"], r["res"])
            ts = r["ts"] or ""
            parts = [r["name"]]
            if r["res"] == "NOT-RUN":
                parts.append("not run")
            if r["hs"] and r["he"] and r["hsec"]:
                parts.append("host_start=%s host_end=%s host_seconds=%s"
                             % (r["hs"], r["he"], r["hsec"]))
            parts += r["reasons"]
            if r.get("hold"):
                parts.append(r["hold"])
            parts += r.get("traces", [])
            parts += trace_invalid(r.get("traces", []))
            parts += r.get("tfails", [])
            detail = "; ".join(sanitize(p) for p in parts)
        if row in pics:
            detail += "; " + "; ".join(sanitize(p) for p in pics[row])
        if not ts:
            no_time.append(row)
            detail += "; host time missing from log"
        out.append("| %s | %s | %s | observed | %s |" % (row, verdict, ts, detail))
    for nm in sorted(prov or {}):
        d = prov[nm]
        parts = ["provoke-" + nm]
        if d["hs"] and d["he"] and d["hsec"]:
            parts.append("host_start=%s host_end=%s host_seconds=%s"
                         % (d["hs"], d["he"], d["hsec"]))
        if d["reason"]:
            parts.append(d["reason"])
        for x in d["reasons"] + d["traces"]:
            if x not in parts:
                parts.append(x)
        parts += trace_invalid(d["traces"])
        out.append("| provoke-%s | %s | %s | observed | %s |"
                   % (nm, d["res"], d["hs"] or "",
                      "; ".join(sanitize(p) for p in parts)))
    return "\n".join(out) + "\n", no_time


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--board", required=True)
    ap.add_argument("--pictures")
    ap.add_argument("--disclaimer", action="store_true",
                    help="print the portability-evidence disclaimer first")
    ap.add_argument("logs", nargs="+", metavar="LOG")
    a = ap.parse_args(argv)
    if not re.fullmatch(r"[A-Za-z0-9_+-]+", a.board):
        print("scenario-report: --board must be a plain label "
              "(letters, digits, _, + and -)", file=sys.stderr)
        return 2
    for p in a.logs + ([a.pictures] if a.pictures else []):
        if not os.path.isfile(p):
            print("scenario-report: not a file: %s" % p, file=sys.stderr)
            return 2
    rows = {}
    prov = {}
    for p in a.logs:
        parse_log(p, rows, prov)
    pics = parse_pictures(a.pictures) if a.pictures else {}
    text, no_time = render(a.board, rows, pics, a.disclaimer, prov)
    sys.stdout.write(text)
    if no_time:
        print("scenario-report: no host time for %s (left empty)"
              % ",".join(no_time), file=sys.stderr)
        return 3
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
