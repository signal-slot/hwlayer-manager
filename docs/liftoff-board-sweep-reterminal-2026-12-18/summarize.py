#!/usr/bin/env python3
"""Record of how the tables of docs/liftoff-board-sweep-reterminal-2026-12-18.md were counted.

Not a repository tool. Reads run-<pass>/<chunk>/result.txt and liftoff.out of this directory.
A frame with liftoff_apply_ns >= TIMEOUT_NS (the --timeout-ns passed to driver_real) is counted
as liftoff-timeout, whatever class `real` printed; its `real` class is kept as a note only.
Usage: python3 -I summarize.py PASS   (PASS = plain or comp)
"""
import collections
import pathlib
import re
import sys

TIMEOUT_NS = 1_000_000_000
here = pathlib.Path(__file__).resolve().parent


def frames(pass_):
    for d in sorted((here / f"run-{pass_}").iterdir()):
        r = d / "result.txt"
        if not r.is_file():
            continue
        comp = {}
        for line in (d / "liftoff.out").read_text().splitlines():
            m = re.match(r"frame \d+ (\S+) ", line)
            if m:
                c = re.search(r" comp=(\S+)", line)
                comp[m.group(1)] = c.group(1) if c else "absent"
        for line in r.read_text().splitlines():
            if not line.startswith("frame "):
                continue
            f = dict(kv.split("=", 1) for kv in line.split()[3:] if "=" in kv)
            name = line.split()[2]
            f["name"] = name
            f["family"] = name.split(".")[0]
            f["chunk"] = d.name
            f["comp"] = comp.get(name, "?")
            yield f


def apply_ns(f):
    v = f.get("liftoff_apply_ns", "-")
    return int(v) if v.isdigit() else None


def placed(v):
    m = re.match(r"(\d+)/(\d+)", v or "")
    return int(m.group(1)) if m else None


def table(rows, cols, title):
    print(f"\n### {title}\n")
    print("| family | " + " | ".join(f"`{c}`" for c in cols) + " | total |")
    print("|---|" + "---|" * (len(cols) + 1))
    tot = collections.Counter()
    for fam in sorted(rows):
        c = rows[fam]
        tot.update(c)
        print(f"| {fam} | " + " | ".join(str(c.get(k, 0) or "") for k in cols) + f" | {sum(c.values())} |")
    print("| total | " + " | ".join(str(tot.get(k, 0)) for k in cols) + f" | {sum(tot.values())} |")


def main():
    pass_ = sys.argv[1]
    fs = list(frames(pass_))
    per = collections.defaultdict(collections.Counter)
    note = collections.Counter()
    final = collections.defaultdict(collections.Counter)
    diff = collections.Counter()
    near = 0
    layers_to = collections.defaultdict(list)
    comp_to = collections.Counter()
    for f in fs:
        a = apply_ns(f)
        to = a is not None and a >= TIMEOUT_NS
        cls = "liftoff-timeout" if to else f["class"]
        per[f["family"]][cls] += 1
        if to:
            note[f["class"]] += 1
            layers_to[f["family"]].append(int(f["layers"]))
            comp_to[f["comp"]] += 1
            ap, lp = placed(f.get("advise_placed")), placed(f.get("liftoff_placed"))
            if ap is not None and lp is not None:
                diff[ap - lp] += 1
        elif a is not None and a >= TIMEOUT_NS * 0.9:
            near += 1
        for p in ("advise", "engine", "liftoff"):
            v = f.get(p, "-")
            final[p][re.sub(r"\{layer:\d+;", "{", v) if v.startswith("reject") else v] += 1
        for p in ("advise_refusals", "engine_refusals"):
            if f.get(p, "-") != "-":
                final[p][f[p]] += 1
    cols = ["same-split", "liftoff-more-planes", "advise-more-planes", "not-compared(advise-skipped)",
            "not-compared(liftoff-skipped)", "liftoff-timeout"]
    extra = sorted({k for c in per.values() for k in c} - set(cols))
    print(f"# {pass_}: {len(fs)} frames, timeout_ns={TIMEOUT_NS}")
    table(per, cols + extra, f"classes with liftoff-timeout taken out ({pass_})")
    print(f"\n### `real` class of the liftoff-timeout frames ({pass_})\n")
    for k, v in sorted(note.items()):
        print(f"- `{k}`: {v}")
    print(f"\nadvise placed minus libliftoff placed on timeout frames: {dict(sorted(diff.items()))}")
    print(f"comp= on timeout frames: {dict(comp_to)}; comp= on all frames: "
          f"{dict(collections.Counter(f['comp'] for f in fs))}")
    print(f"frames with 0.9 s <= apply_ns < 1 s: {near}")
    print("smallest layer count among timeout frames per family: "
          + ", ".join(f"{k} {min(v)}" for k, v in sorted(layers_to.items())))
    print(f"\n### final verdicts per planner ({pass_})\n")
    for p, c in final.items():
        print(f"- {p}: " + ", ".join(f"`{k}` {v}" for k, v in sorted(c.items())))


main()
