#!/usr/bin/env python3
"""Judge a saved downscale_probe log: one verdict line per plane, then PASS/FAIL.

  downscale-probe-expect.py [DOWNSCALE_PROBE_OUTPUT|-]

Reads downscale_probe stdout (file or stdin). The lines used are

  SHRINK plane=P axis=h|v|both src=WxH dst=WxH ratio=R test_only=accepted|rejected errno=E
  RESULT plane=P kind=K format=F max_ratio_h=X max_ratio_v=X max_ratio_both=X
  VERDICT downscale_probe: OK|FAIL ...

For each plane and axis it takes the accepted ratios and the rejected ratios
(order of the lines does not matter: the binary search revisits ratios) and
prints one line per plane:

  PLANE 107 h pass=1.0000..64.0000 first_refused=none; v ...; both ...

pass=<smallest accepted>..<largest accepted>, first_refused=<smallest
rejected ratio> or none. Then  DOWNSCALE PASS  or  DOWNSCALE FAIL.
FAIL: malformed log (bad SHRINK/RESULT line, accepted with errno != 0,
rejected with errno 0, RESULT disagreeing with the SHRINK lines, no SHRINK
line, no final VERDICT line, a VERDICT FAIL that is not the baseline case),
or an accepted ratio larger than a refused one on the same plane and axis.
Exit status: 0 = PASS, 1 = FAIL, 2 = usage or unreadable input.
Judges text only; it makes no claim about hardware.
Python 3, standard library only.
"""
import re
import sys

AXES = ("h", "v", "both")
SHRINK = re.compile(
    r"^SHRINK\s+plane=(\d+)\s+axis=(h|v|both)\s+src=\d+x\d+\s+dst=\d+x\d+"
    r"\s+ratio=(\d+(?:\.\d+)?)\s+test_only=(accepted|rejected)\s+errno=(\d+)\s*$"
)
RESULT = re.compile(
    r"^RESULT\s+plane=(\d+)\s+kind=\S+\s+format=\S+\s+max_ratio_h=(\S+)"
    r"\s+max_ratio_v=(\S+)\s+max_ratio_both=(\S+)\s*$"
)
VERDICT = re.compile(r"^VERDICT\s+downscale_probe:\s+(OK|FAIL)\b(.*)$")
BASELINE_FAIL = "some plane rejects ratio 1 or the baseline"


def parse(text):
    """Return (planes, results, verdict) or raise ValueError."""
    planes = {}  # plane -> axis -> {"acc": [..], "rej": [..]}
    results = {}
    verdict = None
    for n, raw in enumerate(text.splitlines(), 1):
        line = raw.strip()
        if line.startswith("SHRINK"):
            m = SHRINK.match(line)
            if not m:
                raise ValueError("line %d: malformed SHRINK line" % n)
            plane, axis, ratio, status, errno = m.groups()
            if (status == "accepted") != (int(errno) == 0):
                raise ValueError("line %d: %s with errno=%s" % (n, status, errno))
            slot = planes.setdefault(int(plane), {}).setdefault(
                axis, {"acc": [], "rej": []}
            )
            slot["acc" if status == "accepted" else "rej"].append(float(ratio))
        elif line.startswith("RESULT"):
            m = RESULT.match(line)
            if not m:
                raise ValueError("line %d: malformed RESULT line" % n)
            results[int(m.group(1))] = dict(zip(AXES, m.groups()[1:]))
        elif line.startswith("VERDICT downscale_probe:"):
            m = VERDICT.match(line)
            if not m:
                raise ValueError("line %d: malformed VERDICT line" % n)
            verdict = (m.group(1), m.group(2))
    if not planes:
        raise ValueError("no SHRINK line")
    if verdict is None:
        raise ValueError("no VERDICT line (truncated log?)")
    if verdict[0] == "FAIL" and BASELINE_FAIL not in verdict[1]:
        raise ValueError("probe reported VERDICT FAIL:%s" % verdict[1])
    return planes, results, verdict


def check_result(plane, axis, slot, text):
    """The RESULT maximum must match the largest accepted SHRINK ratio."""
    acc = slot["acc"]
    if not acc:
        if text != "none":
            raise ValueError(
                "plane %d %s: RESULT %s but nothing accepted" % (plane, axis, text)
            )
        return
    try:
        want = float(text.rstrip("+"))
    except ValueError:
        raise ValueError("plane %d %s: bad RESULT value %r" % (plane, axis, text))
    if abs(want - max(acc)) > 0.00015:
        raise ValueError(
            "plane %d %s: RESULT %s but largest accepted is %.4f"
            % (plane, axis, text, max(acc))
        )
    if text.endswith("+") and slot["rej"]:
        raise ValueError(
            "plane %d %s: RESULT %s but a ratio was rejected" % (plane, axis, text)
        )


def judge(planes, results):
    """Return (lines, ok)."""
    lines, ok = [], True
    for plane in sorted(planes):
        if plane not in results:
            raise ValueError("plane %d: no RESULT line" % plane)
        parts = []
        for axis in AXES:
            slot = planes[plane].get(axis)
            if slot is None:
                raise ValueError("plane %d: no SHRINK line for axis %s" % (plane, axis))
            check_result(plane, axis, slot, results[plane][axis])
            acc, rej = slot["acc"], slot["rej"]
            passed = "%.4f..%.4f" % (min(acc), max(acc)) if acc else "none"
            refused = "%.4f" % min(rej) if rej else "none"
            note = ""
            if acc and rej and max(acc) > min(rej):
                ok = False
                note = " NON_MONOTONIC(accepted %.4f after refused %.4f)" % (
                    max(acc),
                    min(rej),
                )
            parts.append("%s pass=%s first_refused=%s%s" % (axis, passed, refused, note))
        lines.append("PLANE %d %s" % (plane, "; ".join(parts)))
    return lines, ok


def main(argv):
    if len(argv) > 2 or (len(argv) == 2 and argv[1] in ("-h", "--help")):
        print(__doc__, file=sys.stderr)
        return 2
    try:
        if len(argv) == 1 or argv[1] == "-":
            text = sys.stdin.read()
        else:
            with open(argv[1], encoding="utf-8", errors="replace") as f:
                text = f.read()
    except OSError as e:
        print("downscale-probe-expect: %s" % e, file=sys.stderr)
        return 2
    try:
        planes, results, _ = parse(text)
        lines, ok = judge(planes, results)
    except ValueError as e:
        print("DOWNSCALE malformed: %s" % e)
        print("DOWNSCALE FAIL")
        return 1
    for line in lines:
        print(line)
    print("DOWNSCALE %s" % ("PASS" if ok else "FAIL"))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
