#!/usr/bin/env python3
"""RT1170 blend cost next to the raw memory cost, from two console logs.

Usage: rt1170-blend-vs-memory.py BLEND_LOG MEM_LOG

BLEND_LOG is a console log of tests/board/rt1170_blend_bench, MEM_LOG one of
tests/board/rt1170_mem_bench. Prints a Markdown table. Every ratio is inferred.
See rt1170-blend-vs-memory-README.md. Exit 0: table printed; 1: a log or the
pair is refused (the reason goes to stderr, nothing to stdout); 2: usage or
read error.
"""
import importlib.util
import os
import sys

PROG = "rt1170-blend-vs-memory"
HERE = os.path.dirname(os.path.abspath(__file__))

# dst and src memory of a blend case (CASE-MEM) -> mem-bench region with the
# same placement. Any other pair has no region with a read-modify-write.
REGIONS = {("DTCM", "DTCM"): "dtcm", ("OCRAM", "OCRAM"): "ocram",
           ("SDRAM", "SDRAM"): "sdram"}
# Blend path -> the mem-bench operations whose cycles per word are added.
OPS = {"blend": ("rmw",), "blend+sync": ("rmw", "flush-dirty")}


class Refused(Exception):
    pass


def load(name, path):
    """Imports an existing parser by path, writing no bytecode next to it."""
    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, path))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


blend_log = load("rt1170_blend_report", "rt1170-blend-bench-report.py")
mem_log = load("rt1170_mem_summary",
               "../tests/board/rt1170_mem_bench/host/summary.py")


def read_blend(text):
    try:
        run, *rest = blend_log.parse(text)
        return run, blend_log.validate(run, *rest)
    except blend_log.Bad as e:
        raise Refused("blend log: %s" % e)


def read_mem(text):
    try:
        return mem_log.parse(text)
    except mem_log.Refused as e:
        raise Refused("mem log: %s" % e)


def nearest(sizes, want):
    """The size closest to want on a log scale; a tie goes to the larger."""
    best = None
    for size in sorted(sizes):
        # best < size: size is at least as close if want^2 >= best * size.
        if best is None or want * want >= best * size:
            best = size
    return best


def match(case, mem):
    """(region, ops, bytes, cycles per word) for one blend case."""
    dst, src, _ = case["mem"]
    region = REGIONS.get((dst, src))
    if region is None:
        raise Refused("case %s: no matching region: dst %s, src %s; mem-bench has no "
                      "read-modify-write between those" % (case["name"], dst, src))
    ops = OPS[case["path"]]
    want = 4 * case["covered"]
    sizes = None
    for op in ops:
        have = {size for r, o, size in mem if r == region and o == op}
        if not have:
            raise Refused("case %s: no matching region: the mem log has no %s case "
                          "in region %s" % (case["name"], op, region))
        sizes = have if sizes is None else sizes & have
    if not sizes:
        raise Refused("case %s: no matching region: %s have no common size in region %s"
                      % (case["name"], " and ".join(ops), region))
    size = nearest(sizes, want)
    per_word = sum(mem[(region, op, size)] / (size / 4) for op in ops)
    return region, ops, size, per_word


def report(run, cases, header, mem_cases):
    board, hz, _, dcache, icache, _, mem_iterations = header
    blend_hz = run["clock"]["hz"]
    if int(blend_hz) != int(hz):
        raise Refused("different core clocks: blend log %s Hz, mem log %s Hz"
                      % (blend_hz, hz))
    mem = {(region, op, size): median
           for _, region, op, size, _, median, _ in mem_cases}
    cache = run["cache"]
    out = [
        "Blend cycles next to raw memory cycles. Core %s Hz in both logs." % hz,
        "Blend log: board `%s`, D-cache %s, I-cache %s, %s iterations. "
        "Mem log: board `%s`, D-cache %s, I-cache %s, %s iterations."
        % (run["app"]["board"], cache["dcache"], cache["icache"],
           run["header"]["iterations"], board, dcache, icache, mem_iterations),
        "",
        "**Every ratio is inferred, and the memory figure is not a strict lower "
        "bound:** the mem-bench loops are C at -O2, the blend is release Rust, and "
        "row layout and size differ.",
        "",
        "Ratio = blend median cycles per covered pixel / mem-bench median cycles per "
        "32-bit word (`rmw+flush-dirty`: the two added).",
        "",
        "| Case | Path | dst / src | Covered px | Blend cycles/px | Mem operation "
        "| Mem region | Mem bytes | Mem cycles/word | Ratio (inferred) |",
        "|---|---|---|---:|---:|---|---|---:|---:|---:|",
    ]
    for case in cases:
        region, ops, size, per_word = match(case, mem)
        per_px = case["cycles"] / case["covered"]
        out.append("| %s | %s | %s / %s | %d | %.2f | %s | %s | %d | %.2f | %.2f |"
                   % (case["name"], case["path"], case["mem"][0], case["mem"][1],
                      case["covered"], per_px, "+".join(ops), region, size,
                      per_word, per_px / per_word))
    return "\n".join(out)


def main(argv):
    if len(argv) != 2:
        print("usage: %s.py BLEND_LOG MEM_LOG" % PROG, file=sys.stderr)
        return 2
    texts = []
    for path in argv:
        try:
            with open(path, "rb") as f:
                texts.append(f.read().decode("utf-8", "replace"))
        except OSError as e:
            print("%s: %s" % (PROG, e), file=sys.stderr)
            return 2
    try:
        run, cases = read_blend(texts[0])
        text = report(run, cases, *read_mem(texts[1]))
    except Refused as why:
        print("%s: %s" % (PROG, why), file=sys.stderr)
        return 1
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
