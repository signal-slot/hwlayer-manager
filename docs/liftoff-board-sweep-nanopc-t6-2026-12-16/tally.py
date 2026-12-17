#!/usr/bin/env python3
"""Tally of docs/liftoff-board-sweep-nanopc-t6-2026-12-16/ (not a repository tool).

Usage: python3 -I tally.py RUN_DIR [TIMEOUT_NS]
Reads every <chunk>/result.txt and <chunk>/liftoff.out under RUN_DIR and prints:
class counts per family, Rust skip reasons, C driver verdicts, the final-request
verdict and refusals of advise, engine and libliftoff, plane pairs of compared
frames, and liftoff-timeout frames (C driver apply_ns >= TIMEOUT_NS, default 1 s).
"""
import collections
import glob
import os
import sys

run = sys.argv[1]
timeout = int(sys.argv[2]) if len(sys.argv) > 2 else 1_000_000_000


def kv(line):
    out = {}
    for tok in line.split()[3:]:
        k, sep, v = tok.partition("=")
        if sep:
            out[k] = v
    return out


cls = collections.defaultdict(collections.Counter)
rskip = collections.Counter()
cverd = collections.defaultdict(collections.Counter)
final = {p: collections.Counter() for p in ("advise", "engine", "liftoff")}
refusals = {p: collections.Counter() for p in ("advise", "engine")}
pairs = collections.Counter()
comp = collections.Counter()
timeouts = []
total = 0
for chunk in sorted(glob.glob(os.path.join(run, "*", "result.txt"))):
    d = os.path.dirname(chunk)
    for line in open(os.path.join(d, "liftoff.out")):
        if line.startswith("frame "):
            f = kv(line)
            name = line.split()[2]
            fam = name.split(".")[0]
            v = f.get("verdict", "?")
            cverd[fam][v] += 1
            if not v.startswith("skipped"):
                final["liftoff"][v] += 1
                comp[f.get("composed", "?")] += 1
            if int(f.get("apply_ns", "0")) >= timeout:
                timeouts.append(name)
    for line in open(chunk):
        if not line.startswith("frame "):
            continue
        total += 1
        f = kv(line)
        name = line.split()[2]
        fam = name.split(".")[0]
        cls[fam][f.get("class", "?")] += 1
        if "skipped" in f:
            rskip[f["skipped"].split("-")[0] + "-" + "-".join(f["skipped"].split("-")[2:])] += 1
            continue
        for p in ("advise", "engine"):
            final[p][f.get(p, "?")] += 1
            refusals[p][f.get(p + "_refusals", "?")] += 1
        if f.get("liftoff", "").startswith("skipped") is False:
            pairs[(f.get("advise_planes"), f.get("engine_planes"), f.get("liftoff_planes"))] += 1

print(f"run {os.path.basename(run.rstrip('/'))}: {total} frames")
allc = collections.Counter()
for fam in sorted(cls):
    allc.update(cls[fam])
    print(f"  class {fam}: " + " ".join(f"{k}={v}" for k, v in sorted(cls[fam].items())))
print("  class total: " + " ".join(f"{k}={v}" for k, v in sorted(allc.items())))
print("  rust skipped (reason): " + " ".join(f"{k}={v}" for k, v in sorted(rskip.items())))
allv = collections.Counter()
for fam in sorted(cverd):
    allv.update(cverd[fam])
    print(f"  C driver verdict {fam}: " + " ".join(f"{k}={v}" for k, v in sorted(cverd[fam].items())))
print("  C driver verdict total: " + " ".join(f"{k}={v}" for k, v in sorted(allv.items())))
for p in final:
    print(f"  final request {p} (frames it ran): " + " ".join(f"{k}={v}" for k, v in sorted(final[p].items())))
for p in refusals:
    print(f"  {p}_refusals field (frames it ran): " + " ".join(f"{k}={v}" for k, v in sorted(refusals[p].items())))
print("  liftoff composed field (frames it ran): " + " ".join(f"{k}={v}" for k, v in sorted(comp.items())))
for (a, e, l), n in sorted(pairs.items()):
    print(f"  planes advise={a} engine={e} liftoff={l}: {n}")
print(f"  liftoff-timeout (apply_ns >= {timeout}): {len(timeouts)} {' '.join(timeouts)}")
