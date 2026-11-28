#!/usr/bin/env python3
"""Verdict from the console log of tests/board/imx95_m7_scmi_probe.

Usage: python3 -I scripts/scmi-probe-expect.py LOG [--expect mx95evk|any]

Prints one line per probed resource and a final
"SCMIP: verdict=<m7-owns|linux-owns|denied|incomplete>" line.
Exit: 0 ok, 1 expectation not met (or incomplete), 2 usage / unreadable log.
Runs nothing on a board; it only reads a captured log.
"""
import re
import sys

HEADER = "hwlm-imx95-m7-scmi-probe: read-only SCMI queries"
DONE = "hwlm-imx95-m7-scmi-probe: done"
# Same IDs and names as tests/board/imx95_m7_scmi_probe/src/main.c.
CLOCKS = [(18, "VIDEOPLL1_VCO"), (19, "VIDEOPLL1"), (37, "LDBPLL_VCO"),
          (38, "LDBPLL"), (62, "CAMAPB"), (66, "MIPIPHYCFG"),
          (67, "MIPIPHYPLLBYPASS"), (68, "MIPIPHYPLLREF"),
          (69, "MIPITESTBYTE"), (75, "DISPAPB"), (76, "DISPAXI"),
          (77, "RESERVED77_DISPDP"), (78, "DISPOCRAM"), (80, "DISP1PIX"),
          (81, "DISP2PIX"), (82, "DISP3PIX")]
POWER = [(13, "DISPLAY"), (3, "CAMERA")]
# Clocks that decide the verdict: LDB PLL, display APB/AXI, pixel clock 1.
CORE = (38, 75, 76, 80)
DISPLAY_PD = 13

LINE = re.compile(r"SCMI ([a-z]+\.[a-z_]+) id=(\d+) name=(\S+) "
                  r"result=(ok|denied|not_found|err=-?\d+) value=(.*?)\s*$")
SUMMARY = re.compile(
    r"SCMI-PROBE SUMMARY queries=(\d+) ok=(\d+) denied=(\d+) "
    r"not_found=(\d+) err=(\d+) clocks=(\d+) power_domains=(\d+)")


def parse(text):
    """Return (records, summary, saw_header, saw_done) of the last run."""
    recs, summ, hdr, done = [], None, False, False
    for raw in text.splitlines():
        if HEADER in raw:  # a new boot: forget the earlier one
            recs, summ, hdr, done = [], None, True, False
            continue
        m = SUMMARY.search(raw)
        if m:
            summ = tuple(int(x) for x in m.groups())
            continue
        if DONE in raw:
            done = True
            continue
        m = LINE.search(raw)
        if m:
            recs.append(m.groups())
    return recs, summ, hdr, done


def kv(value):
    return dict(p.split("=", 1) for p in value.split() if "=" in p)


def analyse(text):
    recs, summ, hdr, done = parse(text)
    problems = []
    if not hdr:
        problems.append("no header line")
    if summ is None:
        problems.append("no SUMMARY line")
    if not done:
        problems.append("no done line")
    if summ is not None and summ[0] != len(recs):
        problems.append("summary queries=%d but %d SCMI lines" %
                        (summ[0], len(recs)))
    if summ is not None and sum(summ[1:5]) != summ[0]:
        problems.append("summary counts do not add up")
    perm, cfg, pwr = {}, {}, {}
    for proto, i, _n, res, val in recs:
        i = int(i)
        if proto == "clock.permissions":
            perm[i] = (res, kv(val))
        elif proto == "clock.config":
            cfg[i] = (res, kv(val))
        elif proto == "power.state":
            pwr[i] = (res, val)
    for i, n in CLOCKS:
        if i not in perm:
            problems.append("no clock.permissions line for id %d %s" % (i, n))
    for i, n in POWER:
        if i not in pwr:
            problems.append("no power.state line for id %d %s" % (i, n))

    rows = []
    for i, n in CLOCKS:
        res, f = perm.get(i, ("missing", {}))
        if res != "ok":
            acc = "-"
        elif f.get("rate") == "1" or f.get("parent") == "1":
            acc = "exclusive" if f.get("state") == "1" else "partial"
        elif f.get("state") == "1":
            acc = "set"
        else:
            acc = "none"
        rows.append(("clock", i, n, res, acc))
    for i, n in POWER:
        res, val = pwr.get(i, ("missing", ""))
        if res == "ok" and val.endswith("(on)"):
            acc = "on"
        elif res == "ok" and val.endswith("(off)"):
            acc = "off"
        else:
            acc = "-"
        rows.append(("power", i, n, res, acc))

    if problems:
        return rows, "incomplete", problems
    accs = {r[1]: r[4] for r in rows if r[0] == "clock"}
    if all(accs[i] == "exclusive" for i in CORE):
        return rows, "m7-owns", []
    granted = [i for i in CORE if accs[i] in ("set", "exclusive", "partial")]
    if granted:  # some, not all: the M7 cannot own the whole route
        return rows, "denied", ["partial grant on core clocks %s" % granted]
    # No M7 permission on any core clock. Linux owns it if the SM answered
    # and the display is in use (power domain or a core clock on).
    answered = all(perm[i][0] == "ok" for i in CORE)
    in_use = (pwr.get(DISPLAY_PD, ("", ""))[1].endswith("(on)") or
              any(cfg.get(i, ("", {}))[1].get("on") == "1" for i in CORE))
    if answered and in_use:
        return rows, "linux-owns", []
    return rows, "denied", []


def main(argv):
    path, expect = None, None
    it = iter(argv)
    for a in it:
        if a == "--expect":
            expect = next(it, None)
        elif a.startswith("-") or path is not None:
            expect = "bad"
        else:
            path = a
    if path is None or expect not in (None, "mx95evk", "any"):
        sys.stderr.write(__doc__)
        return 2
    try:
        with open(path, "r", encoding="utf-8", errors="replace") as f:
            text = f.read()
    except OSError as e:
        sys.stderr.write("scmi-probe-expect: %s\n" % e.strerror)
        return 2
    rows, verdict, notes = analyse(text)
    for kind, i, n, res, acc in rows:
        print("SCMIP: %s id=%d name=%s status=%s access=%s" %
              (kind, i, n, res, acc))
    for n in notes:
        print("SCMIP: note=%s" % n)
    print("SCMIP: verdict=%s" % verdict)
    if verdict == "incomplete":
        return 1
    # mx95evk: NXP's configuration gives the M7 agent no display permission
    # (inferred), so Linux keeps it or the SM refuses.
    if expect == "mx95evk" and verdict not in ("denied", "linux-owns"):
        print("SCMIP: expectation mx95evk not met")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
