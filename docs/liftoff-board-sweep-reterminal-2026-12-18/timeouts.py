#!/usr/bin/env python3
"""Host script of docs/liftoff-board-sweep-reterminal-2026-12-18.md (a record, not a repository tool).

Reads the fetched result.txt of every chunk of run-plain/ and run-comp/ (this page, 1 s bound) and
prints, per pass and family:
  1. frames, frames whose libliftoff apply took >= the run's timeout_ns (`liftoff-timeout`, never
     counted as compared), and the `real` classes of the remaining frames;
  2. the final-request verdicts that are reject, per planner, split into static refusals (engine
     with plan= already reject) and refusals of a TEST_ONLY request;
  3. timeout frames by layer count, and the apply-time extremes;
  4. a per-frame join with the 2026-12-16 reTerminal page (same frames, 50 ms bound): how each
     frame's timeout-split class moved between the two bounds;
  5. a per-family join with the Pi 4 2026-12-16 page (same 1 s bound, its own topology).
Run with python3 -I from the repository root. Only files in docs/ are read.
"""
import collections
import glob
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DOCS = os.path.dirname(HERE)
OLD = os.path.join(DOCS, "liftoff-board-sweep-reterminal-2026-12-16")  # run-plain/, run-comp/
PI4 = os.path.join(DOCS, "liftoff-board-sweep-rpi4-2026-12-16")  # plain/, comp/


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


def load(run_dir):
    """frame name -> (split class, fields, timeout_ns)"""
    frames = collections.OrderedDict()
    dirs = sorted(glob.glob(os.path.join(run_dir, "*", "")))
    if not dirs:
        sys.exit("no chunk directories in " + run_dir)
    for d in dirs:
        t = timeout_ns(d)
        with open(os.path.join(d, "result.txt")) as f:
            for line in f:
                if not line.startswith("frame "):
                    continue
                x = fields(line)
                apply_ns = int(x.get("liftoff_apply_ns", "0") or 0)
                cls = "liftoff-timeout" if apply_ns >= t else x["class"]
                frames[line.split()[2]] = (cls, x, t)
    return frames


def table(title, fam):
    cols = ["liftoff-timeout"]
    for row in fam.values():
        for k in row:
            if k not in ("frames", "liftoff-timeout") and k not in cols:
                cols.append(k)
    cols = cols[:1] + sorted(cols[1:])
    print(f"### {title}\n")
    print("| family | frames | " + " | ".join(cols) + " |")
    print("|---|---|" + "---|" * len(cols))
    tot = collections.Counter()
    for fm, row in fam.items():
        tot.update(row)
        print(f"| {fm} | {row['frames']} | " + " | ".join(str(row[c]) for c in cols) + " |")
    print(f"| total | {tot['frames']} | " + " | ".join(str(tot[c]) for c in cols) + " |\n")


def per_family(frames):
    fam = collections.OrderedDict()
    for name, (cls, _x, _t) in frames.items():
        row = fam.setdefault(name.split(".")[0], collections.Counter())
        row["frames"] += 1
        row[cls] += 1
    return collections.OrderedDict(sorted(fam.items()))


def refusals(frames):
    ref = collections.Counter()
    for _name, (_cls, x, _t) in frames.items():
        for p in ("advise", "engine", "liftoff"):
            if x.get(p, "-").startswith("reject"):
                static = p == "engine" and x.get("plan", "").startswith("reject")
                ref[(p, "static (plan= reject)" if static else "TEST_ONLY request")] += 1
        for p in ("advise_refusals", "engine_refusals"):
            if x.get(p, "-") not in ("-", ""):
                ref[(p, "intermediate TEST_ONLY refusals, frames")] += 1
    return ref


def apply_stats(frames):
    t = None
    over = []
    under = []
    by_layers = collections.OrderedDict()
    amt = collections.Counter()
    for _name, (cls, x, tt) in frames.items():
        t = tt
        a = int(x.get("liftoff_apply_ns", "0") or 0)
        n = int(x.get("layers", "0") or 0)
        row = by_layers.setdefault(n, collections.Counter())
        row["frames"] += 1
        if cls == "liftoff-timeout":
            row["timeout"] += 1
            over.append(a)
            if x["class"] == "advise-more-planes":
                amt["advise-more-planes at the bound"] += 1
        else:
            under.append(a)
            if x["class"] == "advise-more-planes":
                amt["advise-more-planes finished"] += 1
    return t, over, under, collections.OrderedDict(sorted(by_layers.items())), amt


def main():
    for p in ("plain", "comp"):
        new = load(os.path.join(HERE, "run-" + p))
        print(f"## {p}\n")
        table(f"{p}: 1 s bound, liftoff-timeout separated (apply_ns >= timeout_ns), other frames by `real` class",
              per_family(new))

        ref = refusals(new)
        print(f"{p}: final-request verdicts that are reject, per planner:")
        if not ref:
            print("  none")
        for (planner, kind), n in sorted(ref.items()):
            print(f"  {planner}: {kind}: {n}")
        print()

        t, over, under, by_layers, amt = apply_stats(new)
        print(f"{p}: timeout_ns={t}; frames at the bound {len(over)}, largest apply {max(over or [0]) / 1e6:.2f} ms; "
              f"slowest frame below the bound {max(under or [0]) / 1e6:.2f} ms")
        print(f"{p}: advise-more-planes frames: {dict(amt)}")
        print(f"{p}: frames at the bound per layer count: " +
              ", ".join(f"{n} layers {r['timeout']}/{r['frames']}" for n, r in by_layers.items()))
        print()

        old = load(os.path.join(OLD, "run-" + p))
        moves = collections.Counter()
        for name, (cls, _x, _t) in new.items():
            o = old[name][0] if name in old else "(missing)"
            moves[(o, cls)] += 1
        print(f"### {p}: per frame, 2026-12-16 page (50 ms bound) -> this page (1 s bound)\n")
        print("| class at 50 ms | class at 1 s | frames |")
        print("|---|---|---|")
        for (o, n), c in sorted(moves.items()):
            print(f"| {o} | {n} | {c} |")
        print(f"| total | | {sum(moves.values())} |\n")

        pi4 = load(os.path.join(PI4, p))
        a, b = per_family(new), per_family(pi4)
        cls = sorted({k for r in list(a.values()) + list(b.values()) for k in r if k != "frames"})
        print(f"### {p}: per family, reTerminal (this page) against Pi 4 2026-12-16, both at the 1 s bound\n")
        print("| family | class | reTerminal | Pi 4 |")
        print("|---|---|---|---|")
        for fm in sorted(set(a) | set(b)):
            for c in cls:
                x, y = a.get(fm, {}).get(c, 0), b.get(fm, {}).get(c, 0)
                if x or y:
                    print(f"| {fm} | {c} | {x} | {y} |")
        ta, tb = collections.Counter(), collections.Counter()
        for r in a.values():
            ta.update(r)
        for r in b.values():
            tb.update(r)
        for c in cls:
            print(f"| total | {c} | {ta[c]} | {tb[c]} |")
        print()


main()
