# rt1170-blend-vs-memory.py

Puts the RT1170 Cortex-M7 blend cost next to the raw memory cost, to show how
much of a blend **could** be memory cost. It reads one raw console log of each
app:

- [`tests/board/rt1170_blend_bench`](../tests/board/rt1170_blend_bench/README.md):
  time of `ce_blend` per case, with the memory of each case;
- [`tests/board/rt1170_mem_bench`](../tests/board/rt1170_mem_bench/README.md):
  cycles of plain loops and of the D-cache clean per memory region.

```
python3 -I scripts/rt1170-blend-vs-memory.py BLEND_LOG MEM_LOG
```

Python 3, standard library only. The logs are parsed and checked by
[`rt1170-blend-bench-report.py`](rt1170-blend-bench-report-README.md) and by the
mem-bench `host/summary.py`, loaded from their places in this repository. Test:
`sh scripts/rt1170-blend-vs-memory.test.sh` (**synthetic** logs, invented
figures, not a board run).

## The matching memory figure

**Operation.** The present blend loop loads the source pixel, loads the
destination pixel and stores the destination, one 32-bit word at a time. It
loads the destination even for an opaque source
([`composition-blend-loop-study.md`](../docs/composition-blend-loop-study.md)).
So the nearest mem-bench loop is `rmw` (load src, load dst, XOR, store dst), for
every `path=blend` case. A `path=blend+sync` case also cleans the written rows,
so its figure is `rmw` plus `flush-dirty`, cycles per word added (the table says
`rmw+flush-dirty`). If the blend loop changes (the loop study's direct opaque
path does not load the destination), this choice has to change with it.

**Region.** From `CASE-MEM`: dst and src both DTCM → `dtcm`, both OCRAM →
`ocram` (mem-bench uses OCRAM1 for dst and OCRAM2 for src, as the blend app
does), both SDRAM → `sdram`. Other pairs are refused: mem-bench has no
read-modify-write between two regions (`sdram-ocram` is copy only). The
coverage map's memory is not considered.

**Size class.** The mem-bench `bytes` closest to `4 × covered` on a log scale,
among the sizes the log has for that region and operation (16 KiB, 128 KiB and,
in SDRAM, 2 MiB); a tie goes to the larger. This is a class, not the blend's
size: 16 KiB is served from the D-cache in a cached region, the others are
larger than it.

## Output

A header with the core clock, both boards, cache states and iteration counts,
then one row per blend case in the order of the `BENCH` lines:

| Column | Value |
|---|---|
| `Blend cycles/px` | `CASE-CYCLES` median / covered pixels |
| `Mem operation`, `Mem region`, `Mem bytes` | the mem-bench case(s) used |
| `Mem cycles/word` | median / (bytes / 4); the sum for two operations |
| `Ratio (inferred)` | blend cycles/px / mem cycles/word |

## The ratio is inferred, and no lower bound

The memory figure is not a strict lower bound of the blend's memory time, and
`1 / ratio` is not a measured memory share:

- the mem-bench loops are C at `-O2`, the blend is release Rust;
- row layout differs: mem-bench walks one contiguous range, the blend walks
  rows of a surface, in SDRAM with the full output's stride;
- size differs (the size class above);
- a `premul` case rebuilds the coverage map inside the timed call, which reads
  source pixels; with `premul25` that includes the three quarters that are then
  not blended, and the cycles are still divided by the covered pixels only;
- the mem-bench figures include their own loop instructions;
- the `blend+sync` figure adds two separately timed cases, and a mem-bench range
  larger than the D-cache cannot be fully dirty (its README).

A ratio near or below 1 suggests that memory could account for much of the
blend; a large one that it does not. Either is a hint for what to measure next.

## Exit codes

- 0: table printed.
- 1: refused; the reason goes to stderr, nothing to stdout:
  - the blend log is one that `rt1170-blend-bench-report.py` refuses
    (incomplete, failed, inconsistent, two runs);
  - the mem log is one that `host/summary.py` refuses (the same);
  - the two logs have different core clocks;
  - a blend case has no matching region: dst and src in different memories, or
    the mem log lacks the region's operation.

  One refused case refuses the whole run; no partial table is printed. Board
  targets and cache states are printed but not compared.
- 2: usage error, or a log cannot be read.
