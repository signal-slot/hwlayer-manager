#!/usr/bin/env python3
"""Record of how §6 of docs/liftoff-board-sweep-reterminal-2026-12-18.md was counted. Not a repository tool.

Joins each frame of this run (1 s bound) with the same frame of the 2026-12-16 page's raw files
(50 ms bound) by chunk and frame name, and prints the class transitions with liftoff-timeout taken
out at each run's own bound. Also re-buckets this run at 50 ms from its own liftoff_apply_ns.
Usage: python3 -I compare-50ms.py PASS
"""
import collections
import pathlib
import sys

here = pathlib.Path(__file__).resolve().parent
old = here.parent / "liftoff-board-sweep-reterminal-2026-12-16"


def load(root, pass_, bound):
    out = {}
    for d in sorted((root / f"run-{pass_}").iterdir()):
        r = d / "result.txt"
        if not r.is_file():
            continue
        for line in r.read_text().splitlines():
            if not line.startswith("frame "):
                continue
            w = line.split()
            f = dict(kv.split("=", 1) for kv in w[3:] if "=" in kv)
            a = f.get("liftoff_apply_ns", "-")
            a = int(a) if a.isdigit() else None
            to = a is not None and a >= bound
            out[(d.name, w[2])] = ("liftoff-timeout" if to else f["class"], f["class"], a, f.get("liftoff_placed"))
    return out


def main():
    p = sys.argv[1]
    new = load(here, p, 1_000_000_000)
    o = load(old, p, 50_000_000)
    assert set(new) == set(o), "frame sets differ"
    tr = collections.Counter((o[k][0], new[k][0]) for k in new)
    print(f"# {p}: {len(new)} frames joined by chunk and frame name\n")
    print("| 50 ms class (2026-12-17) | 1 s class (2026-12-18) | frames |\n|---|---|---|")
    for (a, b), n in sorted(tr.items()):
        print(f"| `{a}` | `{b}` | {n} |")
    rb = collections.Counter("liftoff-timeout" if v[2] is not None and v[2] >= 50_000_000 else v[1] for v in new.values())
    ob = collections.Counter(v[0] for v in o.values())
    print("\nthis run re-bucketed at 50 ms from its own apply_ns: "
          + ", ".join(f"{k} {rb[k]}" for k in sorted(rb)))
    print("2026-12-16 page at 50 ms: " + ", ".join(f"{k} {ob[k]}" for k in sorted(ob)))
    same_nt = [k for k in new if o[k][0] != "liftoff-timeout" and new[k][0] != "liftoff-timeout"]
    diff = [k for k in same_nt if o[k][0] != new[k][0] or o[k][3] != new[k][3]]
    print(f"frames compared at both bounds: {len(same_nt)}; class or liftoff_placed differs on {len(diff)}")
    for k in diff[:20]:
        print(f"- {k[0]} {k[1]}: {o[k][0]} {o[k][3]} -> {new[k][0]} {new[k][3]}")


main()
