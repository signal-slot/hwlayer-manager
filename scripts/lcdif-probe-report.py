#!/usr/bin/env python3
"""lcdif-probe-report.py - lcdif_probe stdout to dated Markdown result tables.

Usage: lcdif-probe-report.py --date YYYY-MM-DD [--expect FILE] [--strict] RUN.txt...
See lcdif-probe-report-README.md. Standard library only; no board access.
"""
import argparse
import datetime
import os
import re
import runpy
import sys

# Line grammar, from crates/composition-drm/examples/lcdif_probe.rs:
#   RESULT testonly format=NAME addfb=ok|ERR commit=ok|ERR|skipped
#   RESULT pitch step=base|wide|reset pitch=N [testonly=0|1] [allow_modeset=0|1] commit=C
#   RESULT alpha format=NAME commit=C [seconds=N] [fb=ERR]
# Context lines: CARD, MODE, START, LAYOUT, PHASE, RESTORE, VERDICT.
CONTEXT = ("CARD", "MODE", "START", "LAYOUT", "PHASE", "RESTORE", "VERDICT")
MODES = ("testonly", "pitch", "alpha")
TITLES = {"testonly": "testonly-formats", "pitch": "pitch", "alpha": "alpha"}
KEYS = {
    "testonly": ("format",),
    "pitch": ("step", "testonly", "allow_modeset"),
    "alpha": ("format",),
}
# Fields shown but not compared with the expectation (they vary per run).
IGNORED = ("pitch", "seconds")
FIELD = re.compile(r"^([a-z_]+)=(\S+)$")


def parse_result(line):
    """Return (mode, fields dict, order list) or None if unparsable."""
    words = line.split()
    if len(words) < 3 or words[0] != "RESULT" or words[1] not in MODES:
        return None
    fields, order = {}, []
    for w in words[2:]:
        m = FIELD.match(w)
        if not m or m.group(1) in fields:
            return None
        fields[m.group(1)] = m.group(2)
        order.append(m.group(1))
    mode = words[1]
    if "commit" not in fields or any(k not in fields for k in KEYS[mode] if k in ("format", "step")):
        return None
    return mode, fields, order


def read_run(path, runs):
    rows = {m: [] for m in MODES}
    unparsed, context = [], []
    with open(path, encoding="utf-8", errors="replace") as f:
        for n, raw in enumerate(f, 1):
            line = raw.strip()
            if not line:
                continue
            if line.split()[0] in CONTEXT:
                context.append(line)
                continue
            parsed = parse_result(line) if line.startswith("RESULT") else None
            if parsed is None:
                unparsed.append((n, line))
            else:
                rows[parsed[0]].append(parsed[1:])
    runs.append((os.path.basename(path), rows, unparsed, context))


def load_expect(path):
    if not path or not os.path.exists(path):
        return None
    ns = runpy.run_path(path)
    fn = ns.get("expected")
    table = ns.get("EXPECT")
    if callable(fn):
        return fn
    if isinstance(table, dict):
        return table.get
    return None


def cell(text):
    return text.replace("|", "\\|")


def render(mode, fields, order, date, expect):
    key = " ".join(f"{k}={fields[k]}" for k in KEYS[mode] if k in fields)
    result = " ".join(f"{k}={fields[k]}" for k in order if k not in KEYS[mode])
    cmp_text = " ".join(
        f"{k}={fields[k]}" for k in order if k not in KEYS[mode] and k not in IGNORED
    )
    if expect is None:
        verdict, exp = "no expectation", "-"
    else:
        exp = expect(f"{mode} {key}")
        if exp is None:
            verdict, exp = "no expectation", "-"
        else:
            verdict = "match" if exp.strip() == cmp_text else "differs"
    return key, f"{result} (observed {date})", exp, verdict


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--date", required=True, help="YYYY-MM-DD of the board run")
    ap.add_argument("--expect", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "lcdif-probe-expect.py"))
    ap.add_argument("--strict", action="store_true", help="exit 1 if any line is unparsed or any row differs")
    ap.add_argument("runs", nargs="+", metavar="RUN.txt")
    a = ap.parse_args(argv)
    try:
        datetime.date.fromisoformat(a.date)
        if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", a.date):
            raise ValueError
    except ValueError:
        print(f"bad --date {a.date!r}: want YYYY-MM-DD", file=sys.stderr)
        return 2
    runs = []
    for p in a.runs:
        try:
            read_run(p, runs)
        except OSError as e:
            print(f"cannot read {p}: {e}", file=sys.stderr)
            return 2
    expect = load_expect(a.expect)
    out, bad = [], False
    if expect is None:
        out += [f"_No expectation available from `{os.path.basename(a.expect)}`; the comparison column says so._", ""]
    for mode in MODES:
        out += [f"### {TITLES[mode]}", ""]
        any_rows = False
        out += ["| Run | Case | Result | Expected | vs expect |", "|---|---|---|---|---|"]
        for name, rows, _, _ in runs:
            for fields, order in rows[mode]:
                k, r, e, v = render(mode, fields, order, a.date, expect)
                bad |= v == "differs"
                out.append(f"| {cell(name)} | {cell(k)} | {cell(r)} | {cell(e)} | {v} |")
                any_rows = True
            if not rows[mode]:
                out.append(f"| {cell(name)} | - | no {TITLES[mode]} results in this run (observed {a.date}: not run) | - | missing |")
        if not any_rows:
            bad = True
        out.append("")
    ctx = [(n, l) for n, _, _, c in runs for l in c if l.split()[0] in ("CARD", "MODE", "RESTORE", "VERDICT")]
    if ctx:
        out += ["### Run context", ""]
        out += [f"- `{n}`: `{cell(l)}`" for n, l in ctx]
        out.append("")
    out += ["### Unparsed lines", ""]
    un = [(n, i, l) for n, _, u, _ in runs for i, l in u]
    if un:
        bad = True
        out += [f"- `{n}` line {i}: `{l}`" for n, i, l in un]
    else:
        out.append("None.")
    print("\n".join(out))
    return 1 if (a.strict and bad) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
