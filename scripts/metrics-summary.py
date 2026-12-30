#!/usr/bin/env python3
"""Median and spread over repeated runs of RUN/METRIC lines (see
metrics-summary-README.md). Standard library only. Exit 0 ok, 2 input error."""
import re
import statistics
import sys

KEY = r'[A-Za-z_][A-Za-z0-9_.-]*'
FIELD = re.compile(r'(%s)=("[^"]*"|\S*)' % KEY)
# trace-to-metrics.py leaves a value with spaces unquoted (M-5.plane): it
# runs to the next key= or to the end of the line.
SPACED = re.compile(r'(?<!\S)(value)=([^"\s].*?)(?=\s+%s=|\s*$)' % KEY)
GAP = re.compile(r'\s*')
NUM = re.compile(r'^[+-]?\d+(\.\d+)?$')


class Bad(Exception):
    pass


def fields(line, where):
    parts = line.split(None, 1)
    rest = parts[1] if len(parts) > 1 else ""
    spaced = parts[0] == "METRIC"
    out, pos = {}, 0
    while pos < len(rest):
        pos = GAP.match(rest, pos).end()
        m = (spaced and SPACED.match(rest, pos)) or FIELD.match(rest, pos)
        if not m:
            raise Bad("%s: malformed line: %s" % (where, line))
        out[m.group(1)] = m.group(2).strip('"')
        pos = m.end()
    return out


def parse(name, text, runs):
    cur = None
    for n, line in enumerate(text.splitlines(), 1):
        where = "%s:%d" % (name, n)
        s = line.strip()
        if not s or s.startswith("#"):
            continue
        kind = s.split(None, 1)[0]
        if kind == "RUN":
            f = fields(s, where)
            if not re.match(r"^\d{4}-\d{2}-\d{2}$", f.get("date", "")):
                raise Bad("%s: RUN line without date=YYYY-MM-DD: %s" % (where, s))
            variant = f.get("variant") or (
                "alpha=" + f["alpha"] if "alpha" in f else "")
            if "top_format" in f:
                variant = ",".join(
                    v for v in (variant, "top_format=" + f["top_format"]) if v)
            cur = {"date": f["date"], "variant": variant, "m": {}}
            runs.append(cur)
        elif kind == "METRIC":
            f = fields(s, where)
            if cur is None:
                raise Bad("%s: METRIC before any RUN line: %s" % (where, s))
            for k in ("id", "value"):
                if k not in f:
                    raise Bad("%s: METRIC without %s=: %s" % (where, k, s))
            key = (f["id"], f.get("unit", ""))
            if key in cur["m"]:
                raise Bad("%s: duplicate METRIC %s in one run" % (where, f["id"]))
            cur["m"][key] = (f.get("name", ""), f["value"])
        else:
            raise Bad("%s: malformed line: %s" % (where, s))


def num(v):
    return "%.6f" % v


def main(argv):
    paths = argv[1:]
    runs = []
    try:
        if not paths or paths == ["-"]:
            parse("<stdin>", sys.stdin.read(), runs)
        else:
            for p in paths:
                try:
                    with open(p, encoding="utf-8") as fh:
                        parse(p, fh.read(), runs)
                except OSError as e:
                    raise Bad("%s: %s" % (p, e.strerror))
        if not any(r["m"] for r in runs):
            raise Bad("no METRIC lines in the input")
    except Bad as e:
        sys.stderr.write("metrics-summary: %s\n" % e)
        return 2
    out = []
    for v in sorted(set(r["variant"] for r in runs)):
        vr = [r for r in runs if r["variant"] == v]
        dates = ",".join(sorted(set(r["date"] for r in vr)))
        out.append("SUMMARY dates=%s runs=%d variant=%s" % (dates, len(vr), v or "none"))
        for key in sorted(set(k for r in vr for k in r["m"])):
            have = [r["m"][key] for r in vr if key in r["m"]]
            unit = " unit=" + key[1] if key[1] else ""
            head = 'METRIC id=%s name="%s"%s' % (key[0], have[0][0], unit)
            if not all(NUM.match(h[1]) for h in have):
                out.append("%s n=%d skipped=non-numeric" % (head, len(have)))
                continue
            vals = [float(h[1]) for h in have]
            line = "%s n=%d median=%s min=%s max=%s spread=%s" % (
                head, len(vals), num(statistics.median(vals)), num(min(vals)),
                num(max(vals)), num(max(vals) - min(vals)))
            if len(vals) >= 4:
                q = statistics.quantiles(vals, n=4, method="inclusive")
                line += " iqr=%s" % num(q[2] - q[0])
            if len(vals) < len(vr):
                line += " missing=%d" % (len(vr) - len(vals))
            out.append(line)
    print("\n".join(out))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
