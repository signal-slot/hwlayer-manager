#!/usr/bin/env python3
"""Per-frame table of the runner and --verbose runs of
docs/liftoff-board-nanopc-t6-cluster-afbc-2026-12-18.md (run: python3 -I frames_table.py from this
directory). Reads */liftoff.out, */verbose/liftoff.out, */verbose/driver.err, */result.txt."""
import glob, os, re
here = os.path.dirname(os.path.abspath(__file__))

def frames(path):
    out = {}
    for l in open(path):
        m = re.match(r"frame (\d+) (\S+) liftoff verdict=(\S+) placed=(\S+) planes=(\S+) composed=(\S+) apply_ns=(\d+) test_ns=(\d+)", l)
        if m:
            out[int(m[1])] = dict(name=m[2], verdict=m[3], placed=m[4], planes=m[5], composed=m[6], apply=int(m[7]), test=int(m[8]))
    return out

def tests(path):
    return [int(x) for x in re.findall(r"tests: (\d+)\)", open(path).read())]

def tried(path):
    # per frame: the planes with a test line ("-> plane N: success|..."), in order
    per, cur = [], None
    for l in open(path):
        if "Computing plane allocation" in l:
            cur = []; per.append(cur)
        m = re.search(r"-> plane (\d+): (.*)$", l)
        if m and cur is not None and not l.startswith("libliftoff:   Layer"):
            cur.append(f"{m[1]} {m[2].strip()}")
    return per

def advise(path):
    out = {}
    for l in open(path):
        m = re.match(r"frame (\d+) \S+ .*?(skipped=\S+|advise_planes=\S+)", l)
        if m:
            out[int(m[1])] = m[2]
    return out

for kind in ("afbc", "linear"):
    runs = sorted(glob.glob(os.path.join(here, f"{kind}-run-0*")))
    print(f"### {kind}: {len(runs)} runs (runner) + {len(runs)} --verbose runs\n")
    print("| frame | name | libliftoff verdict / plane (all runner + verbose runs) | planes with a TEST_ONLY line in the verbose logs | `tests:` | Rust advise (runner) | final TEST_ONLY test_ns, runner runs (us) |")
    print("| --- | --- | --- | --- | --- | --- | --- |")
    R = [frames(os.path.join(r, "liftoff.out")) for r in runs]
    V = [frames(os.path.join(r, "verbose", "liftoff.out")) for r in runs]
    T = [tests(os.path.join(r, "verbose", "driver.err")) for r in runs]
    P = [tried(os.path.join(r, "verbose", "driver.err")) for r in runs]
    A = [advise(os.path.join(r, "result.txt")) for r in runs]
    for f in sorted(R[0]):
        vp = {f"{x[f]['verdict']} {x[f]['placed']} {x[f]['planes']}" for x in R + V}
        tl = {"; ".join(p[f]) for p in P}
        ts = {str(t[f]) for t in T}
        ad = {a[f] for a in A}
        tn = [x[f]["test"] / 1000 for x in R]
        print(f"| {f} | {R[0][f]['name']} | {' / '.join(sorted(vp))} | {' / '.join(sorted(tl))} | {' / '.join(sorted(ts))} | {' / '.join(sorted(ad))} | {min(tn):.1f} - {max(tn):.1f} |")
    print()
