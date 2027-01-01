#!/usr/bin/env python3
"""Short report from a console log of the RT1170 blend check.

Usage: rt1170-blend-check-report.py --date YYYY-MM-DD [--ram] CONSOLE_LOG

The log is of tests/board/rt1170_blend_check. The expected case names, CRCs and
pixel counts are read from the app's src/vectors.h and the repeats from its
src/main.c at run time. Prints Markdown: board target, cases per memory
placement, the verdict and each failing case. See
rt1170-blend-check-report-README.md. Exit 0: the log is complete and reported,
whether its cases passed or failed; 1: the log is refused (the reason goes to
stderr, nothing to stdout); 2: usage or read error.

Portability evidence only, never M1 to M3.
"""
import argparse
import datetime
import os
import re
import sys

PROG = "rt1170-blend-check-report"
SOURCES = os.path.join(os.path.dirname(os.path.abspath(__file__)), os.pardir, "tests",
                       "board", "rt1170_blend_check", "src")

# Anything before the first "BLEND-CHECK" or "CHECK" on a line (a time stamp, a
# log prefix, serial noise) is dropped. Lines without "CHECK" are ignored.
MARK = re.compile(r"(?:BLEND-)?CHECK")
ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
# Bytes after the end of a line that are not printable ASCII.
TRAILING = re.compile(r"[^!-~]+$")

HEX8 = r"[0-9a-f]{8}"
NUM = r"[0-9]{1,19}"
HEADER = re.compile(
    r"BLEND-CHECK v1 app=rt1170_blend_check board=(?P<board>[^\s|`]+) table=(?P<table>%s) "
    r"seed=0x(?P<seed>%s) abi_check_blend=(?P<abi>[01])" % (NUM, HEX8))
CASE = re.compile(
    r"CHECK case=(?P<name>[^\s|`]+) crc=(?P<crc>%s) expected=(?P<expected>%s) "
    r"count=(?P<count>-?%s) result=(?P<result>ok|fail)" % (HEX8, HEX8, NUM))
DONE = re.compile(r"CHECK-DONE status=(?P<status>ok|fail) cases=(?P<cases>%s) "
                  r"failed=(?P<failed>%s)" % (NUM, NUM))

# struct blend_check_case: the number of fields and the ones read here.
FIELDS, NAME, SUBSET, COUNT, CRC = 20, 0, 5, 18, 19
# run_case() is skipped like this in main() of src/main.c.
SUBSET_RULE = "if (p != 0 && !blend_check_cases[i].subset) { continue; }"
# The memory of each name suffix, as the app's README, "Memory placement".
MEMORY = {"": "SDRAM", ".dtcm": "DTCM", ".ocram": "OCRAM"}
# ram.overlay has no SDRAM: zephyr,sram is OCRAM.
RAM_MEMORY = "OCRAM"


class Bad(Exception):
    """The log is refused."""


class Source(Exception):
    """vectors.h or main.c is not as this script reads it."""


def read_source(name):
    with open(os.path.join(SOURCES, name), encoding="utf-8") as f:
        return re.sub(r"/\*.*?\*/|//[^\n]*", " ", f.read(), flags=re.S)


def block(text, name, file):
    """The inside of the array initialiser '<name>[] = { ... };'."""
    m = re.search(r"\b%s\[\]\s*=\s*\{(.*?)\}\s*;" % name, text, flags=re.S)
    if not m:
        raise Source("%s: no %s[] array" % (file, name))
    return m.group(1)


def table_of():
    """(seed, rows) of vectors.h."""
    text = read_source("vectors.h")
    seed = re.search(r"#define\s+BLEND_CHECK_SEED\s+(0x[0-9A-Fa-f]+)u?\b", text)
    if not seed:
        raise Source("vectors.h: no BLEND_CHECK_SEED")
    inside = block(text, "blend_check_cases", "vectors.h")
    row = r"\{([^{}]*)\}"
    if re.sub(row, "", inside).strip(", \t\r\n"):
        raise Source("vectors.h: something in blend_check_cases[] is not a row")
    rows = []
    for body in re.findall(row, inside):
        f = [v.strip() for v in body.split(",")]
        if f[-1] == "":
            f.pop()
        try:
            if len(f) != FIELDS or not re.fullmatch(r'"[^"\\\s|`]+"', f[NAME]):
                raise ValueError
            if f[SUBSET] not in ("0", "1"):
                raise ValueError
            rows.append({"name": f[NAME][1:-1], "subset": f[SUBSET] == "1",
                         "count": int(f[COUNT], 0), "crc": int(f[CRC], 0)})
        except ValueError:
            raise Source("vectors.h: a row is not read: {%s}" % body) from None
    if not rows:
        raise Source("vectors.h: no rows")
    return int(seed.group(1), 16), rows


def suffixes_of():
    """The name suffixes of places[] of main.c; the first runs every case."""
    text = read_source("main.c")
    if SUBSET_RULE not in " ".join(text.split()):
        raise Source("main.c: the repeats are not chosen by: %s" % SUBSET_RULE)
    suffixes = re.findall(r'\{\s*"([^"]*)"', block(text, "places", "main.c"))
    if not suffixes or suffixes[0] != "" or len(set(suffixes)) != len(suffixes):
        raise Source("main.c: places[] is not read")
    unknown = [s for s in suffixes if s not in MEMORY]
    if unknown:
        raise Source("main.c: no memory known for the suffix %s" % ", ".join(unknown))
    return suffixes


def expected_cases(rows, suffixes):
    """The CHECK lines of a whole run, in the app's order."""
    return [{"name": r["name"] + s, "suffix": s, "count": r["count"], "crc": r["crc"]}
            for i, s in enumerate(suffixes) for r in rows if i == 0 or r["subset"]]


def check(data, seed, rows, want):
    """The header, the CHECK lines and the verdict of the one run in the log."""
    text = data.replace(b"\0", b"").decode("utf-8", "replace")
    header, done, cases = None, None, []
    for no, raw in enumerate(re.split(r"\r\n?|\n", text), 1):
        line = ANSI.sub("", raw)
        found = MARK.search(line)
        if not found:
            continue
        line = TRAILING.sub("", line[found.start():])
        where = "line %d" % no
        if done:
            raise Bad("%s: a line after CHECK-DONE (more than one run in the log?)" % where)
        if line.startswith("BLEND-CHECK"):
            m = HEADER.fullmatch(line)
            if not m:
                raise Bad("%s: malformed or cut line: %r" % (where, line))
            if header:
                raise Bad("%s: second BLEND-CHECK header (more than one run in the log?)" % where)
            header = m.groupdict()
            if int(header["seed"], 16) != seed:
                raise Bad("%s: seed=0x%s, vectors.h has 0x%08x" % (where, header["seed"], seed))
            if int(header["table"]) != len(rows):
                raise Bad("%s: table=%s, vectors.h has %d rows" %
                          (where, header["table"], len(rows)))
            if header["abi"] == "0":
                want = []       # the app then blends nothing
            continue
        m = CASE.fullmatch(line) or DONE.fullmatch(line)
        if not m:
            raise Bad("%s: malformed or cut line: %r" % (where, line))
        if not header:
            raise Bad("%s: no BLEND-CHECK header before this line" % where)
        if m.re is DONE:
            done = m.groupdict()
            continue
        c = m.groupdict()
        if len(cases) >= len(want):
            raise Bad("%s: more CHECK lines than the %d of the run" % (where, len(want)))
        e = want[len(cases)]
        if c["name"] != e["name"]:
            raise Bad("%s: case=%s where case=%s comes next (a line is missing, repeated or "
                      "garbled)" % (where, c["name"], e["name"]))
        if int(c["expected"], 16) != e["crc"]:
            raise Bad("%s: case=%s: expected=%s, vectors.h has %08x" %
                      (where, c["name"], c["expected"], e["crc"]))
        ok = int(c["crc"], 16) == e["crc"] and int(c["count"]) == e["count"]
        if ok != (c["result"] == "ok"):
            raise Bad("%s: case=%s: result=%s does not go with crc=%s count=%s (vectors.h: "
                      "%08x, %d)" % (where, c["name"], c["result"], c["crc"], c["count"],
                                     e["crc"], e["count"]))
        cases.append(dict(e, ok=ok, printed_crc=c["crc"], printed_count=int(c["count"])))
    if not header:
        raise Bad("no BLEND-CHECK header")
    if not done:
        raise Bad("no CHECK-DONE line: the log ends early")
    if len(cases) != len(want):
        raise Bad("%d CHECK lines, the run has %d; the first missing is case=%s" %
                  (len(cases), len(want), want[len(cases)]["name"]))
    failed = sum(not c["ok"] for c in cases)
    abi = header["abi"] == "1"
    status = "ok" if abi and not failed else "fail"
    if (int(done["cases"]), int(done["failed"]), done["status"]) != (len(cases), failed, status):
        raise Bad("CHECK-DONE says status=%s cases=%s failed=%s, the log gives status=%s "
                  "cases=%d failed=%d" % (done["status"], done["cases"], done["failed"], status,
                                          len(cases), failed))
    return header, cases


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out += ["| " + " | ".join(str(v) for v in r) + " |" for r in rows]
    return out + [""]


def report(date, name, ram, suffixes, header, cases):
    failing = [c for c in cases if not c["ok"]]
    out = ["# RT1170 blend check, %s" % date, "",
           "Log: %s." % name, "",
           "**Portability evidence only**: never counts toward M1 to M3, and does not choose "
           "the M3-06 third target.", "",
           "Board target: `%s`." % header["board"], ""]
    if ram:
        out += ["RAM image (`--ram`): it has no SDRAM, so the cases without a suffix ran in "
                "OCRAM.", ""]
    if header["abi"] == "0":
        out += ["**Verdict: fail.** abi_check_blend=0: the structures of the C header and the "
                "library differ, and no case was run.", ""]
    elif failing:
        out += ["**Verdict: fail.** %d of %d cases failed." % (len(failing), len(cases)), ""]
    else:
        out += ["**Verdict: pass.** All %d cases gave the CRC and pixel count of vectors.h." %
                len(cases), ""]
    rows = []
    for s in suffixes:
        here = [c for c in cases if c["suffix"] == s]
        memory = RAM_MEMORY if ram and not s else MEMORY[s]
        bad = sum(not c["ok"] for c in here)
        rows.append([memory, "`%s`" % s if s else "none", len(here), len(here) - bad, bad])
    out += ["## Cases per memory placement", ""]
    out += table(["memory", "name suffix", "cases", "ok", "failed"], rows)
    if failing:
        out += ["## Failing cases", ""]
        out += table(["case", "expected CRC", "printed CRC", "expected count", "printed count"],
                     [[c["name"], "%08x" % c["crc"], c["printed_crc"], c["count"],
                       c["printed_count"]] for c in failing])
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
    ap.add_argument("--ram", action="store_true",
                    help="log of the RAM image: unsuffixed cases are in OCRAM, not SDRAM")
    ap.add_argument("log", metavar="CONSOLE_LOG")
    args = ap.parse_args(argv)
    try:
        seed, rows = table_of()
        suffixes = suffixes_of()
        with open(args.log, "rb") as f:
            data = f.read()
    except (OSError, UnicodeError, Source) as e:
        print("%s: %s" % (PROG, e), file=sys.stderr)
        return 2
    try:
        header, cases = check(data, seed, rows, expected_cases(rows, suffixes))
    except Bad as e:
        print("%s: %s: refused: %s" % (PROG, args.log, e), file=sys.stderr)
        return 1
    name = os.path.basename(args.log).replace("|", "\\|")
    sys.stdout.write(report(args.date, name, args.ram, suffixes, header, cases))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
