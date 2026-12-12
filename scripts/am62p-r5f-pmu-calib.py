#!/usr/bin/env python3
"""Calibrate R5F PMU cycle deltas against the 25 MHz reference counter.

Computes only; measures nothing. Run with: python3 -I am62p-r5f-pmu-calib.py
See am62p-r5f-pmu-calib-README.md for the input format.
Exit: 0 ok, 1 flagged spans with --strict, 2 malformed input or usage.
"""
import argparse
import csv
import io
import sys

KINDS = ("cal", "span", "overhead")
FIELDS = ("kind", "name", "pmu_delta", "ref_delta", "overflow", "overhead")


class InputError(Exception):
    pass


def parse_int(src, key, val, minimum=0):
    try:
        n = int(val.strip(), 0)
    except ValueError:
        raise InputError("%s: %s=%r is not an integer" % (src, key, val))
    if n < minimum:
        raise InputError("%s: %s=%d is below %d" % (src, key, n, minimum))
    return n


def make_record(src, d):
    unknown = set(d) - set(FIELDS)
    if unknown:
        raise InputError("%s: unknown field(s) %s" % (src, ", ".join(sorted(unknown))))
    kind = d.get("kind", "").strip()
    if kind not in KINDS:
        raise InputError("%s: kind=%r must be one of %s" % (src, kind, "/".join(KINDS)))
    rec = {"kind": kind, "name": (d.get("name") or "").strip() or "-", "src": src,
           "overhead": None, "overflow": 0, "ref_delta": None}
    if (d.get("pmu_delta") or "").strip() == "":
        raise InputError("%s: pmu_delta missing" % src)
    rec["pmu_delta"] = parse_int(src, "pmu_delta", d["pmu_delta"])
    if kind == "overhead":
        return rec
    if (d.get("ref_delta") or "").strip() == "":
        raise InputError("%s: ref_delta missing" % src)
    rec["ref_delta"] = parse_int(src, "ref_delta", d["ref_delta"], 1 if kind == "cal" else 0)
    ov = (d.get("overflow") or "").strip()
    if ov == "":
        raise InputError("%s: overflow missing (0 or 1)" % src)
    rec["overflow"] = parse_int(src, "overflow", ov)
    if rec["overflow"] not in (0, 1):
        raise InputError("%s: overflow=%d must be 0 or 1" % (src, rec["overflow"]))
    if (d.get("overhead") or "").strip() != "":
        rec["overhead"] = parse_int(src, "overhead", d["overhead"])
    return rec


def parse_text(label, text):
    recs = []
    lines = [(i + 1, l.strip()) for i, l in enumerate(text.splitlines())]
    lines = [(i, l) for i, l in lines if l and not l.startswith("#")]
    if not lines:
        return recs
    if "=" in lines[0][1]:
        for i, l in lines:
            d = {}
            for tok in l.replace(",", " ").split():
                if "=" not in tok:
                    raise InputError("%s:%d: token %r is not key=value" % (label, i, tok))
                k, v = tok.split("=", 1)
                if k in d:
                    raise InputError("%s:%d: duplicate key %s" % (label, i, k))
                d[k] = v
            recs.append(make_record("%s:%d" % (label, i), d))
        return recs
    rows = list(csv.reader(io.StringIO("\n".join(l for _, l in lines))))
    hdr = [h.strip() for h in rows[0]]
    if len(set(hdr)) != len(hdr):
        raise InputError("%s:%d: duplicate column in header" % (label, lines[0][0]))
    for h in ("kind", "pmu_delta"):
        if h not in hdr:
            raise InputError("%s:%d: header lacks column %s" % (label, lines[0][0], h))
    for (i, _), row in zip(lines[1:], rows[1:]):
        if len(row) != len(hdr):
            raise InputError("%s:%d: %d fields, header has %d" % (label, i, len(row), len(hdr)))
        recs.append(make_record("%s:%d" % (label, i), dict(zip(hdr, row))))
    return recs


def main(argv):
    ap = argparse.ArgumentParser(prog="am62p-r5f-pmu-calib.py", description=__doc__.split("\n")[0])
    ap.add_argument("files", nargs="*", help="input files; stdin if none or '-'")
    ap.add_argument("--tolerance", type=float, default=5.0, help="max PMU-vs-ref disagreement in percent (default 5)")
    ap.add_argument("--ref-hz", type=float, default=25e6, help="reference counter rate in Hz (default 25000000)")
    ap.add_argument("--overhead", type=int, default=None, help="read overhead in PMU cycles, used where a span has none")
    ap.add_argument("--strict", action="store_true", help="exit 1 if any span is flagged")
    try:
        a = ap.parse_args(argv)
    except SystemExit as e:
        return 2 if e.code else 0
    if a.tolerance < 0 or a.ref_hz <= 0 or (a.overhead is not None and a.overhead < 0):
        print("error: --tolerance, --ref-hz and --overhead must be non-negative (ref-hz positive)", file=sys.stderr)
        return 2
    recs = []
    try:
        for f in a.files or ["-"]:
            if f == "-":
                recs += parse_text("stdin", sys.stdin.read())
            else:
                try:
                    with open(f) as fh:
                        recs += parse_text(f, fh.read())
                except OSError as e:
                    raise InputError("%s: %s" % (f, e.strerror))
    except InputError as e:
        print("error: %s" % e, file=sys.stderr)
        return 2

    cals = [r for r in recs if r["kind"] == "cal"]
    spans = [r for r in recs if r["kind"] == "span"]
    good = [r for r in cals if not r["overflow"]]
    if not good:
        print("error: no usable calibration span (kind=cal with overflow=0)", file=sys.stderr)
        return 2
    if not spans:
        print("error: no kind=span records", file=sys.stderr)
        return 2
    fs = [r["pmu_delta"] * a.ref_hz / r["ref_delta"] for r in good]
    f_core = sum(fs) / len(fs)
    fmin, fmax = min(fs), max(fs)
    spread = (fmax - fmin) / f_core * 100 if f_core else 0.0

    ovs = [r["pmu_delta"] for r in recs if r["kind"] == "overhead"]
    default_ov = min(ovs) if ovs else (a.overhead if a.overhead is not None else 0)

    print("calibration (computed from input; not a measurement by this tool)")
    print("  spans used: %d of %d (overflowed excluded)" % (len(good), len(cals)))
    for r in cals:
        if r["overflow"]:
            print("  excluded %s (%s): overflow set" % (r["name"], r["src"]))
    print("  f_core mean=%.0f Hz min=%.0f Hz max=%.0f Hz spread=%.3f %%" % (f_core, fmin, fmax, spread))
    print("  ref_hz=%.0f (input)  read overhead default=%d cycles" % (a.ref_hz, default_ov))
    print()
    cols = ("name", "pmu_delta", "ref_delta", "ovh", "us_pmu", "us_ref", "diff%", "flags")
    rows = []
    nflag = 0
    for r in spans:
        ov = r["overhead"] if r["overhead"] is not None else default_ov
        flags = []
        if r["overflow"]:
            flags.append("OVERFLOW")
        if ov > r["pmu_delta"]:
            flags.append("OVERHEAD>DELTA")
        us_pmu = max(r["pmu_delta"] - ov, 0) / f_core * 1e6
        us_ref = r["ref_delta"] / a.ref_hz * 1e6
        if r["ref_delta"] == 0:
            diff = "n/a"
            flags.append("REF0")
        else:
            d = abs(us_pmu - us_ref) / us_ref * 100
            diff = "%.2f" % d
            if d > a.tolerance:
                flags.append("DISAGREE")
        nflag += bool(flags)
        rows.append((r["name"], str(r["pmu_delta"]), str(r["ref_delta"]), str(ov),
                     "%.3f" % us_pmu, "%.3f" % us_ref, diff, ",".join(flags) or "ok"))
    w = [max(len(c), *(len(x[i]) for x in rows)) for i, c in enumerate(cols)]
    for row in [cols] + rows:
        print("  ".join(c.ljust(w[i]) for i, c in enumerate(row)).rstrip())
    print()
    print("flagged %d of %d spans (tolerance %.2f %%)" % (nflag, len(spans), a.tolerance))
    return 1 if (a.strict and nflag) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
