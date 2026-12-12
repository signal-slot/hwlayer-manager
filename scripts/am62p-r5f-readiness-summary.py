#!/usr/bin/env python3
"""Summarise console logs of several runs of tests/board/am62p_r5f_readiness.

Summarises; does not measure. Run with: python3 -I am62p-r5f-readiness-summary.py LOG...
See am62p-r5f-readiness-summary-README.md.
Exit: 0 ok, 1 a log has no (complete) RESULT line, 2 usage or I/O error.
"""
import os
import re
import statistics
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CALIB = os.path.join(HERE, "am62p-r5f-pmu-calib.py")
CASES = (("ready", ("ready-isr", "ready-thread")),
         ("failed", ("failed-isr", "failed-thread")),
         ("timeout", ("timeout",)))
MS_PER_TICK = 40e-6  # 25 MHz tick = 40 ns
SCENE_CASE = {s: c for c, ss in CASES for s in ss}
TIME_RE = re.compile(r"^TIME (\d+) (\S+) (\S+): count (\d+) cycles min (\d+) max (\d+) mean (\d+)(.*)$")
TICKS_RE = re.compile(r"\b(?:ticks|ref) min (\d+) max (\d+) mean (\d+)")
OVF_RE = re.compile(r"\b(?:ovf|overflow|pmovsr)[ =](\w+)")
KV_RE = re.compile(r"(\w+)=(\d+)")
PMU_ENABLE_RE = re.compile(r"^PMU enable pmcr (0x[0-9a-fA-F]+) pmcntenset (0x[0-9a-fA-F]+)(?: pmovsr (0x[0-9a-fA-F]+))?")
PMU_CALIB_RE = re.compile(r"^PMU calib (\d+):.*\bticks25 (\d+) pmu_cycles (\d+) f_core_hz (\d+)(?: pmovsr (0x[0-9a-fA-F]+))?")
PMU_OVH_RE = re.compile(r"^PMU overhead (\S+):.*\bmin (\d+) median (\d+) unit (\S+)")
PMU_SPAN_RE = re.compile(r"^PMU span (\d+) (\S+) (\S+):.*?(?: pmovsr (0x[0-9a-fA-F]+))?\s*$")
SCENE_RE = re.compile(r"^SCENE (\d+) (\S+?):.*: (ok|FAIL)\s*$")


def parse_pmu(r, line):
    """The app's `PMU enable|calib|overhead|span` lines (tests/board/am62p_r5f_readiness/src/ccnt.c, main.c)."""
    m = PMU_ENABLE_RE.match(line)
    if m:
        r["pmu_enable"].append((int(m.group(1), 16), int(m.group(2), 16)))
        if m.group(3):
            r["pmovsr"].append(int(m.group(3), 16))
        return
    m = PMU_CALIB_RE.match(line)
    if m:
        r["pmu_calib"].append({"ticks25": int(m.group(2)), "pmu_cycles": int(m.group(3)), "f_core_hz": int(m.group(4))})
        if m.group(5):
            r["pmovsr"].append(int(m.group(5), 16))
        return
    m = PMU_OVH_RE.match(line)
    if m:
        r["pmu_ovh"].append({"what": m.group(1), "min": int(m.group(2)), "median": int(m.group(3)), "unit": m.group(4)})
        return
    m = PMU_SPAN_RE.match(line)
    if m:
        r["pmu_spans"] += 1
        tk = re.search(r"\bticks25 min (\d+) max (\d+) mean (\d+)", line)
        if tk:
            r["span_ticks"][(m.group(2), m.group(3))] = (int(tk.group(1)), int(tk.group(3)), int(tk.group(2)))
        if m.group(4):
            r["pmovsr"].append(int(m.group(4), 16))
        return
    r["notes"].append("unparsed PMU line: " + line[:40])


def pmu_flags(r):
    f = []
    for _, en in r["pmu_enable"]:
        if not en & 0x80000000:
            f.append("PMCNTENSET-BIT31-CLEAR")
            break
    if not r["pmu_enable"]:
        f.append("NO-PMU-ENABLE-LINE")
    if any(r["pmovsr"]):
        f.append("PMOVSR-NONZERO")
    return f


def ovh_cycles(r):
    """pmccntr overhead median in PMU cycles; shown beside the cycle figures, never subtracted."""
    v = [o["median"] for o in r["pmu_ovh"] if o["what"] == "pmccntr"]
    return v[0] if v else None


def parse_log(path):
    with open(path, errors="replace") as fh:
        text = fh.read()
    r = {"path": path, "result": None, "times": {}, "cal": [], "overhead": [], "clock": None,
         "scene_fail": [], "notes": [], "pmu_enable": [], "pmu_calib": [],
         "pmu_ovh": [], "pmu_spans": 0, "span_ticks": {}, "pmovsr": []}
    for line in text.splitlines():
        line = line.rstrip("\r")
        if line.startswith("RESULT"):
            if re.match(r"^RESULT (PASS|FAIL)\b", line):
                r["result"] = line.split()[1]
            else:
                r["notes"].append("RESULT line cut short")
        elif line.startswith("PMU "):
            parse_pmu(r, line)
        elif line.startswith("CLOCK "):
            m = re.search(r"measured_hz (\d+)", line)
            if m:
                r["clock"] = int(m.group(1))
        elif line.startswith("CAL ") or line.startswith("OVERHEAD "):
            kv = {k: int(v) for k, v in KV_RE.findall(line)}
            if line.startswith("CAL ") and "pmu_delta" in kv and kv.get("ref_delta", 0) >= 1:
                r["cal"].append(kv)
            elif line.startswith("OVERHEAD ") and "pmu_delta" in kv:
                r["overhead"].append(kv["pmu_delta"])
            else:
                r["notes"].append("unparsed: " + line[:40])
        elif line.startswith("TIME "):
            m = TIME_RE.match(line)
            if not m:
                r["notes"].append("unparsed TIME line")
                continue
            n, scene, metric, cnt, a, b, c, rest = m.groups()
            t = {"count": int(cnt), "cyc": (int(a), int(c), int(b)), "ticks": None, "ovf": None}
            tm = TICKS_RE.search(rest)
            if tm:
                t["ticks"] = (int(tm.group(1)), int(tm.group(3)), int(tm.group(2)))
            om = OVF_RE.search(rest)
            if om:
                t["ovf"] = om.group(1) not in ("0", "no")
            r["times"][(scene, metric)] = t
        else:
            m = SCENE_RE.match(line)
            if m and m.group(3) == "FAIL":
                r["scene_fail"].append(m.group(2))
    return r


def calib(run):
    """Run pmu-calib on one run's spans. Returns (source, {(scene,metric,stat): (us, flags)}) or (None, msg)."""
    cal = [("app", c["pmu_delta"], c["ref_delta"], c.get("overflow", 0)) for c in run["cal"]]
    src = "CAL lines"
    if not cal and run["clock"]:
        cal = [("clock_line", run["clock"], 25000000, 0)]
        src = "CLOCK line measured_hz (1 s equivalent span)"
    if not cal:
        return None, "no CAL or CLOCK line"
    lines = ["kind=cal name=%s%d pmu_delta=%d ref_delta=%d overflow=%d" % (n, i, p, r, o)
             for i, (n, p, r, o) in enumerate(cal)]
    for o in run["overhead"]:
        lines.append("kind=overhead pmu_delta=%d" % o)
    keys = {}
    for (scene, metric), t in sorted(run["times"].items()):
        for stat, i in (("min", 0), ("mean", 1), ("max", 2)):
            name = "s%d" % len(keys)
            keys[name] = (scene, metric, stat)
            ref = t["ticks"][i] if t["ticks"] else 0
            lines.append("kind=span name=%s pmu_delta=%d ref_delta=%d overflow=%d" %
                         (name, t["cyc"][i], ref, 1 if t["ovf"] else 0))
    if not keys:
        return None, "no TIME lines"
    try:
        p = subprocess.run([sys.executable, "-I", CALIB], input="\n".join(lines) + "\n",
                           capture_output=True, text=True, timeout=60)
    except (OSError, subprocess.SubprocessError) as e:
        return None, "pmu-calib failed: %s" % e
    if p.returncode != 0:
        return None, "pmu-calib exit %d: %s" % (p.returncode, p.stderr.strip())
    out = {}
    for row in p.stdout.splitlines():
        f = row.split()
        if len(f) >= 8 and f[0] in keys:
            out[keys[f[0]]] = (float(f[4]), f[7])
    return src, out


def t_has_ticks(run, scene, metric):
    return run["times"][(scene, metric)]["ticks"] is not None


def fmt(v, d=0):
    return "-" if v is None else ("%.*f" % (d, v))


def main(argv):
    if not argv or any(a.startswith("-") for a in argv):
        print("usage: am62p-r5f-readiness-summary.py LOG...  (python3 -I)", file=sys.stderr)
        return 2
    runs = []
    for p in argv:
        try:
            runs.append(parse_log(p))
        except OSError as e:
            print("error: %s: %s" % (p, e.strerror), file=sys.stderr)
            return 2
    print("readiness summary: %d run(s). Summarised from the given logs; this tool measures nothing." % len(runs))
    print("Cycles are PMCCNTR; ticks are k_cycle_get_32 (25 MHz). Spans are the app's per-run min/mean/max over its reps.")
    print()
    bad = 0
    print("RESULT per run")
    for i, r in enumerate(runs, 1):
        flag = "" if r["result"] else "  MISSING-RESULT"
        bad += not r["result"]
        extra = ("  scenes FAIL: " + ",".join(r["scene_fail"])) if r["scene_fail"] else ""
        print("  run%d %s: %s%s%s" % (i, os.path.basename(r["path"]), r["result"] or "-", flag, extra))
    print()
    conv = []
    for r in runs:
        conv.append(calib(r))
    for i, (src, res) in enumerate(conv, 1):
        if src is None:
            print("  run%d: no microseconds (%s)" % (i, res))
        else:
            print("  run%d: microseconds via am62p-r5f-pmu-calib.py, calibration from %s" % (i, src))
    print()
    hdr = ("case", "scene", "metric", "runs", "cyc min", "cyc median-mean", "cyc max", "ovh med", "ticks min/med/max",
           "us min", "us median-mean", "us max", "flags")
    rows = []
    for case, scenes in CASES:
        seen = False
        for scene in scenes:
            metrics = sorted({m for r in runs for (s, m) in r["times"] if s == scene})
            if not metrics:
                rows.append((case, scene, "-", "0", "-", "-", "-", "-", "-", "-", "-", "-", "MISSING-LINES", "-", "-", "-", "-"))
                continue
            seen = True
            for metric in metrics:
                ts = [(i, r["times"].get((scene, metric))) for i, r in enumerate(runs)]
                have = [(i, t) for i, t in ts if t]
                flags = []
                if len(have) < len(runs):
                    flags.append("MISSING-IN-%d-RUN(S)" % (len(runs) - len(have)))
                if any(t["ovf"] for _, t in have):
                    flags.append("OVERFLOW")
                if any(t["ovf"] is None for _, t in have):
                    flags.append("NO-OVF-INFO")
                if any(t["ticks"] is None and (scene, metric) not in runs[i]["span_ticks"] for i, t in have):
                    flags.append("NO-TICKS")
                if any(r["result"] != "PASS" for r in runs):
                    flags.append("NON-PASS-RUN")
                cmin = min(t["cyc"][0] for _, t in have)
                cmax = max(t["cyc"][2] for _, t in have)
                cmed = statistics.median(t["cyc"][1] for _, t in have)
                tk = [t["ticks"] for _, t in have if t["ticks"]]
                tks = "-" if not tk else "%d/%s/%d" % (min(x[0] for x in tk),
                                                      fmt(statistics.median(x[1] for x in tk)), max(x[2] for x in tk))
                us = {"min": [], "mean": [], "max": []}
                for i, _ in have:
                    src, res = conv[i]
                    if src is None:
                        continue
                    for st in us:
                        v = res.get((scene, metric, st))
                        if v:
                            us[st].append(v[0])
                            if v[1] not in ("ok", "OVERFLOW", "REF0") or (v[1] == "REF0" and t_has_ticks(runs[i], scene, metric)):
                                tag = "CAL-" + v[1].replace(",", "+")
                                if tag not in flags and st == "mean":
                                    flags.append(tag)
                if us["mean"]:
                    u = (fmt(min(us["min"]), 3), fmt(statistics.median(us["mean"]), 3), fmt(max(us["max"]), 3))
                else:
                    u = ("-", "-", "-")
                    flags.append("NO-US")
                ov = [ovh_cycles(runs[i]) for i, _ in have if ovh_cycles(runs[i]) is not None]
                ovs = fmt(statistics.median(ov)) if ov else "-"
                sp = [runs[i]["span_ticks"][(scene, metric)] for i, _ in have if (scene, metric) in runs[i]["span_ticks"]]
                if sp:
                    t25 = "%d/%s/%d" % (min(x[0] for x in sp), fmt(statistics.median(x[1] for x in sp)), max(x[2] for x in sp))
                    ms = tuple(fmt(v * MS_PER_TICK, 4) for v in
                               (min(x[0] for x in sp), statistics.median(x[1] for x in sp), max(x[2] for x in sp)))
                else:
                    t25, ms = "-", ("-", "-", "-")
                rows.append((case, scene, metric, str(len(have)), str(cmin), fmt(cmed), str(cmax), ovs, tks,
                             u[0], u[1], u[2], ",".join(flags) or "ok") + (t25,) + ms)
        if not seen:
            pass
    extra = ("ticks25 min/med/max", "ms min", "ms median-mean", "ms max")
    if any(r["span_ticks"] for r in runs):
        # span-ticks columns follow the flags column, only when some log has `PMU span ... ticks25` lines
        hdr = hdr + extra
    else:
        pass
        rows = [x[:13] for x in rows]
    w = [max(len(h), *(len(x[i]) for x in rows)) for i, h in enumerate(hdr)]
    for row in [hdr] + rows:
        print("  ".join(c.ljust(w[i]) for i, c in enumerate(row)).rstrip())
    print()
    print("ovh med = median over runs of the app's `PMU overhead pmccntr` median (PMU cycles), printed beside the cycle figures; not subtracted.")
    print("PMU lines per run")
    for i, r in enumerate(runs, 1):
        en = "; ".join("pmcr 0x%08x pmcntenset 0x%08x" % e for e in r["pmu_enable"]) or "no PMU enable line"
        print("  run%d enable: %s" % (i, en))
        fc = [c["f_core_hz"] for c in r["pmu_calib"]]
        if fc:
            print("  run%d f_core_hz (PMU calib, %d line(s)): min %d max %d median %s; CLOCK measured_hz %s" %
                  (i, len(fc), min(fc), max(fc), fmt(statistics.median(fc)), r["clock"] if r["clock"] else "-"))
        else:
            print("  run%d f_core_hz: no PMU calib line; CLOCK measured_hz %s" % (i, r["clock"] if r["clock"] else "-"))
        for o in r["pmu_ovh"]:
            print("  run%d overhead %s: min %d median %d %s (not subtracted)" % (i, o["what"], o["min"], o["median"], o["unit"]))
        print("  run%d PMU span lines: %d; pmovsr values seen: %s" % (i, r["pmu_spans"],
              ",".join(sorted({"0x%08x" % v for v in r["pmovsr"]})) or "-"))
        for f in pmu_flags(r):
            print("  run%d FLAG %s" % (i, f))
    print()
    for i, r in enumerate(runs, 1):
        for n in sorted(set(r["notes"])):
            print("note run%d: %s" % (i, n))
    for i, r in enumerate(runs, 1):
        if r["clock"]:
            print("run%d CLOCK measured_hz %d" % (i, r["clock"]))
    if bad:
        print("INCOMPLETE: %d log(s) without a complete RESULT line" % bad)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
