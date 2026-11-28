#!/usr/bin/env python3
"""Set AM62P cells of docs/am62p-imx95-matrix.md from a facts file.

See am62p-matrix-fill-README.md. Standard library only.
"""
import argparse
import datetime
import re
import sys

TAGS = ("observed", "read from source", "inferred", "not recorded")
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")


def die(msg):
    print("am62p-matrix-fill: " + msg, file=sys.stderr)
    sys.exit(2)


def valid_date(d):
    if not d or not DATE_RE.match(d):
        return False
    try:
        datetime.date.fromisoformat(d)
    except ValueError:
        return False
    return True


def is_sep(line):
    return re.match(r"^\s*\|[\s:|-]+\|\s*$", line) is not None and "-" in line


def parse_facts(text, date):
    facts = {}
    for n, raw in enumerate(text.splitlines(), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if "=" not in line or "|" not in line:
            die("facts line %d: expected 'row key = value | tag'" % n)
        key, rest = line.split("=", 1)
        value, tag = rest.rsplit("|", 1)
        key, value, tag = key.strip(), value.strip(), tag.strip()
        if not key:
            die("facts line %d: empty row key" % n)
        if tag not in TAGS:
            die("facts line %d: unknown tag %r (allowed: %s)" % (n, tag, ", ".join(TAGS)))
        if "|" in value:
            die("facts line %d: a value must not contain '|'" % n)
        if tag == "observed" and not valid_date(date):
            die("facts line %d: 'observed' needs --date YYYY-MM-DD" % n)
        if tag == "not recorded" and value:
            die("facts line %d: 'not recorded' takes no value" % n)
        if tag != "not recorded" and not value:
            die("facts line %d: empty value" % n)
        if key in facts:
            die("facts line %d: duplicate row key %r" % (n, key))
        if tag == "observed":
            cell = "%s; observed (%s)" % (value, date)
        elif tag == "not recorded":
            cell = "not recorded"
        else:
            cell = "%s; %s" % (value, tag)
        facts[key] = cell
    return facts


def fill(lines, facts):
    """Return the new lines. Row keys: 'label', or 'label@N' (Nth AM62P table)."""
    rows = []  # (line index, table number, label, column)
    intable = False
    col = 0
    tabno = 0
    for i, line in enumerate(lines):
        if not line.lstrip().startswith("|"):
            intable = False
            continue
        if is_sep(line):
            continue
        parts = line.rstrip("\r\n").split("|")
        if not intable:
            intable = True
            col = 0
            for c in range(1, len(parts) - 1):
                if parts[c].strip().startswith("AM62P"):
                    col = c
                    break
            if col:
                tabno += 1
            continue
        if col and len(parts) > col + 1:
            rows.append((i, tabno, parts[1].strip(), col))
    counts = {}
    for r in rows:
        counts[r[2]] = counts.get(r[2], 0) + 1
    targets = {}
    for key, cell in facts.items():
        m = re.match(r"^(.*)@(\d+)$", key)
        hit = []
        if m:
            hit = [r for r in rows if r[2] == m.group(1) and r[1] == int(m.group(2))]
        if not hit:
            if counts.get(key, 0) > 1:
                die("row key %r is ambiguous (%d tables); use %s@N" % (key, counts[key], key))
            hit = [r for r in rows if r[2] == key]
        if not hit:
            die("unknown row key %r" % key)
        targets[hit[0][0]] = (hit[0][3], cell)
    out = list(lines)
    for i, (col, cell) in targets.items():
        body = lines[i].rstrip("\r\n")
        eol = lines[i][len(body):]
        parts = body.split("|")
        parts[col] = " " + cell + " "
        out[i] = "|".join(parts) + eol
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("matrix")
    ap.add_argument("facts")
    ap.add_argument("--date", help="YYYY-MM-DD, used for 'observed' facts")
    ap.add_argument("--check", action="store_true",
                    help="print nothing; exit 1 if the output would differ")
    a = ap.parse_args()
    if a.date and not valid_date(a.date):
        die("--date must be YYYY-MM-DD")
    try:
        with open(a.matrix, newline="", encoding="utf-8") as f:
            lines = f.read().splitlines(keepends=True)
        with open(a.facts, encoding="utf-8") as f:
            facts = parse_facts(f.read(), a.date)
    except OSError as e:
        die(str(e))
    out = fill(lines, facts)
    if a.check:
        if out != lines:
            print("am62p-matrix-fill: matrix would change", file=sys.stderr)
            return 1
        return 0
    sys.stdout.write("".join(out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
