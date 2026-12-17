#!/usr/bin/env python3
"""Host script of docs/liftoff-board-sweep-reterminal-2026-12-16.md (a record, not a repository tool).

Reads the fetched result.txt of every chunk of run-plain/ and run-comp/ and prints, per pass and
family: frames, frames whose libliftoff apply took >= the run's timeout_ns (counted as
`liftoff-timeout`, never as compared), the `real` classes of the remaining frames, and the
final-request verdicts per planner (advise, engine, libliftoff) split into static refusals
(plan= already reject) and refusals of a TEST_ONLY request. Run with python3 -I from the repository root.
"""
import collections
import glob
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def fields(line):
    out = {}
    for tok in line.split()[3:]:
        if "=" in tok:
            k, v = tok.split("=", 1)
            out[k] = v
    return out


def timeout_ns(chunk_dir):
    with open(os.path.join(chunk_dir, "header.txt")) as f:
        for line in f:
            if line.startswith("timeout_ns="):
                return int(line.strip().split("=", 1)[1])
    sys.exit("no timeout_ns in " + chunk_dir)


def one_pass(name):
    fam = collections.OrderedDict()
    refusals = collections.Counter()
    tos = []
    for d in sorted(glob.glob(os.path.join(HERE, "run-" + name, "*", ""))):
        t = timeout_ns(d)
        with open(os.path.join(d, "result.txt")) as f:
            for line in f:
                if not line.startswith("frame "):
                    continue
                parts = line.split()
                frame = parts[2]
                fm = frame.split(".")[0]
                x = fields(line)
                row = fam.setdefault(fm, collections.Counter())
                row["frames"] += 1
                apply_ns = int(x.get("liftoff_apply_ns", "0") or 0)
                if apply_ns >= t:
                    row["liftoff-timeout"] += 1
                    tos.append(frame)
                else:
                    row[x["class"]] += 1
                for p in ("advise", "engine", "liftoff"):
                    v = x.get(p, "-")
                    if v.startswith("reject"):
                        static = p == "engine" and x.get("plan", "").startswith("reject")
                        refusals[(p, "static (plan= reject)" if static else "TEST_ONLY request")] += 1
                for p in ("advise_refusals", "engine_refusals"):
                    v = x.get(p, "-")
                    if v not in ("-", ""):
                        refusals[(p, "intermediate TEST_ONLY refusals, frames")] += 1
    return fam, refusals, tos


def table(name, fam):
    cols = ["liftoff-timeout"]
    for row in fam.values():
        for k in row:
            if k not in ("frames", "liftoff-timeout") and k not in cols:
                cols.append(k)
    cols = cols[:1] + sorted(cols[1:])
    print(f"### {name}: liftoff-timeout separated (apply_ns >= timeout_ns), other frames by `real` class\n")
    print("| family | frames | " + " | ".join(cols) + " |")
    print("|---|---|" + "---|" * len(cols))
    tot = collections.Counter()
    for fm, row in fam.items():
        tot.update(row)
        print(f"| {fm} | {row['frames']} | " + " | ".join(str(row[c]) for c in cols) + " |")
    print(f"| total | {tot['frames']} | " + " | ".join(str(tot[c]) for c in cols) + " |\n")


for p in ("plain", "comp"):
    fam, ref, tos = one_pass(p)
    table(p, fam)
    print(f"{p}: final-request verdicts that are reject, per planner:")
    if not ref:
        print("  none")
    for (planner, kind), n in sorted(ref.items()):
        print(f"  {planner}: {kind}: {n}")
    print()
