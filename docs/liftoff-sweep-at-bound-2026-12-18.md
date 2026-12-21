# Generated sweep frames re-bucketed at a common libliftoff bound (2026-12-18)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

**Portability evidence only. This page makes no M1, M2 or M3 claim, no hardware
milestone claim and no timing claim.**

The five generated-sweep board runs of 2026-12-17 (the 2026-12-16 pages) each
used a different libliftoff per-frame bound, so their class counts are not
comparable across boards. This page re-buckets the committed frames of all five
trees at three common bounds with
[`scripts/liftoff-sweep-at-bound.py`](../scripts/liftoff-sweep-at-bound.py)
([README](../scripts/liftoff-sweep-at-bound-README.md)), a host script that
reads the committed `result.txt` files and writes nothing.

**Every at-bound figure on this page is inferred, not observed.** It is inferred
from observed (`<board>`, 2026-12-17) `liftoff_apply_ns` values. No board was
run for this page, and no board was touched. libliftoff with a **shorter**
deadline may return a different partial allocation, not only time out (read from
source: the C driver keeps the best allocation found when its deadline hits), so
a frame counted as `liftoff-timeout` at a bound B says only that its recorded
apply time reached B. A frame that hit a recorded bound **below** B cannot be
re-bucketed at all and is counted apart as
`liftoff-timeout (below bound, unknown at B)`: what libliftoff would answer with
more time is not measured anywhere in the repository.

## 1. The five committed trees and the bound each used

The bound of a run is the `timeout_ns=` line of the `header.txt` beside each
`result.txt`, which `scripts/liftoff-board-run.sh` writes from its
`--timeout-ns`. The largest apply time is over the frames of that tree that
carry a `liftoff_apply_ns`.

| tree | board | runs in the tree | `result.txt` files | frames | recorded `timeout_ns` | largest `liftoff_apply_ns`, observed (2026-12-17) |
|---|---|---|---|---|---|---|
| `docs/liftoff-board-sweep-nanopc-t6-2026-12-16` | NanoPC-T6 (RK3588) | run-a, run-b | 28 | 1140 | 1000000000 ns | 365735 ns |
| `docs/liftoff-board-sweep-ok3572-c-2026-12-16` | Forlinx OK3572-C (RK3572) | one pass, 12 chunk directories | 12 | 466 | 100000000 ns | 14683410 ns |
| `docs/liftoff-board-sweep-rpi5-2026-12-16` | Raspberry Pi 5 (BCM2712, vc4) | run-plain, run-comp | 40 | 1696 | 50000000 ns | 50173755 ns |
| `docs/liftoff-board-sweep-rpi4-2026-12-16` | Raspberry Pi 4 (BCM2711, vc4) | plain, comp | 44 | 1704 | 1000000000 ns | 1000345598 ns |
| `docs/liftoff-board-sweep-reterminal-2026-12-16` | reTerminal CM4 (BCM2711, vc4) | run-plain, run-comp | 44 | 1704 | 50000000 ns | 50672690 ns |
| total | five boards | | 168 | 6710 | | |

The five runs used three bounds: two boards at 1000000000 ns, one at
100000000 ns and two at 50000000 ns, a factor of 20 between the smallest and
the largest. The board pages count a frame as `liftoff-timeout` when its apply
time reaches the bound *of that run*, so a page written at 50000000 ns sets
aside far more frames than a page written at 1000000000 ns, and the class counts
next to it are not the same measurement. That is the reason for this page; it
changes no board page and no raw file.

### 1.1 The classes as recorded, all five trees (2026-12-17)

The class counts before any re-bucketing. They are the same at every bound of
§2 to §4, so they are given once here.

| family | frames | advise-more-planes | liftoff-more-planes | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|---|---|
| alpha0 | 357 | 122 | 2 | 21 | 54 | 158 |
| fill | 119 | 64 | 2 | 7 | 18 | 28 |
| fmt | 674 | 0 | 0 | 197 | 342 | 135 |
| rand | 1800 | 9 | 129 | 383 | 1235 | 44 |
| scale | 108 | 0 | 71 | 12 | 24 | 1 |
| tie | 108 | 16 | 0 | 12 | 24 | 56 |
| zperm | 3544 | 2550 | 108 | 136 | 408 | 342 |
| total | 6710 | 2761 | 312 | 768 | 2105 | 764 |

## 2. At B = 50000000 ns

The smallest bound any of the five runs used. Every recorded bound is at or above B, so no frame is below the bound and every at-bound class here is a re-bucketing of a measured apply time.

### 2.1 The five trees together

Basis of every row: inferred from observed (`nanopc-t6`, `ok3572-c`, `rpi5`, `rpi4`, `reterminal`, 2026-12-17) apply times. The `liftoff-timeout` column is the at-bound class; the `below bound` column counts frames that hit their own recorded bound, which is below B.

```text
5 input set(s), 6710 frames.

| input | frames | re-bucketed | liftoff-timeout | liftoff-timeout (below bound, unknown at B) |
|---|---|---|---|---|
| docs/liftoff-board-sweep-nanopc-t6-2026-12-16 | 1140 | 0 | 0 | 0 |
| docs/liftoff-board-sweep-ok3572-c-2026-12-16 | 466 | 0 | 0 | 0 |
| docs/liftoff-board-sweep-rpi5-2026-12-16 | 1696 | 1141 | 1141 | 0 |
| docs/liftoff-board-sweep-rpi4-2026-12-16 | 1704 | 1077 | 1077 | 0 |
| docs/liftoff-board-sweep-reterminal-2026-12-16 | 1704 | 1108 | 1108 | 0 |
| total | 6710 | 3326 | 3326 | 0 |

`re-bucketed` counts frames whose at-bound class differs from the class as recorded; the two class columns are included in the frames column, not added to it.

```

### 2.2 nanopc-t6 (`docs/liftoff-board-sweep-nanopc-t6-2026-12-16`)

Basis: inferred from observed (nanopc-t6, 2026-12-17) apply times; the run's recorded bound was 1000000000 ns.

| family | frames | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|
| alpha0 | 54 | 0 | 54 | 0 |
| fill | 18 | 0 | 18 | 0 |
| fmt | 212 | 14 | 180 | 18 |
| rand | 400 | 0 | 400 | 0 |
| scale | 24 | 0 | 24 | 0 |
| tie | 24 | 0 | 24 | 0 |
| zperm | 408 | 0 | 408 | 0 |
| total | 1140 | 14 | 1108 | 18 |

### 2.3 ok3572-c (`docs/liftoff-board-sweep-ok3572-c-2026-12-16`)

Basis: inferred from observed (ok3572-c, 2026-12-17) apply times; the run's recorded bound was 100000000 ns.

| family | frames | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|
| alpha0 | 21 | 21 | 0 | 0 |
| fill | 7 | 7 | 0 | 0 |
| fmt | 78 | 35 | 34 | 9 |
| rand | 200 | 113 | 87 | 0 |
| scale | 12 | 12 | 0 | 0 |
| tie | 12 | 12 | 0 | 0 |
| zperm | 136 | 136 | 0 | 0 |
| total | 466 | 336 | 121 | 9 |

### 2.4 rpi5 (`docs/liftoff-board-sweep-rpi5-2026-12-16`)

Basis: inferred from observed (rpi5, 2026-12-17) apply times; the run's recorded bound was 50000000 ns.

| family | frames | liftoff-more-planes | liftoff-timeout | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|---|---|
| alpha0 | 90 | 0 | 40 | 0 | 0 | 50 |
| fill | 30 | 0 | 22 | 0 | 0 | 8 |
| fmt | 128 | 0 | 0 | 60 | 32 | 36 |
| rand | 400 | 25 | 156 | 18 | 194 | 7 |
| scale | 24 | 23 | 1 | 0 | 0 | 0 |
| tie | 24 | 0 | 6 | 0 | 0 | 18 |
| zperm | 1000 | 0 | 916 | 0 | 0 | 84 |
| total | 1696 | 48 | 1141 | 78 | 226 | 203 |

### 2.5 rpi4 (`docs/liftoff-board-sweep-rpi4-2026-12-16`)

Basis: inferred from observed (rpi4, 2026-12-17) apply times; the run's recorded bound was 1000000000 ns.

| family | frames | liftoff-more-planes | liftoff-timeout | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|---|---|
| alpha0 | 96 | 0 | 44 | 0 | 0 | 52 |
| fill | 32 | 0 | 24 | 0 | 0 | 8 |
| fmt | 128 | 0 | 0 | 44 | 48 | 36 |
| rand | 400 | 22 | 79 | 14 | 276 | 9 |
| scale | 24 | 24 | 0 | 0 | 0 | 0 |
| tie | 24 | 0 | 6 | 0 | 0 | 18 |
| zperm | 1000 | 0 | 924 | 0 | 0 | 76 |
| total | 1704 | 46 | 1077 | 58 | 324 | 199 |

### 2.6 reterminal (`docs/liftoff-board-sweep-reterminal-2026-12-16`)

Basis: inferred from observed (reterminal, 2026-12-17) apply times; the run's recorded bound was 50000000 ns.

| family | frames | liftoff-more-planes | liftoff-timeout | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|---|---|
| alpha0 | 96 | 0 | 50 | 0 | 0 | 46 |
| fill | 32 | 0 | 26 | 0 | 0 | 6 |
| fmt | 128 | 0 | 0 | 44 | 48 | 36 |
| rand | 400 | 19 | 86 | 7 | 278 | 10 |
| scale | 24 | 24 | 0 | 0 | 0 | 0 |
| tie | 24 | 0 | 8 | 0 | 0 | 16 |
| zperm | 1000 | 0 | 938 | 0 | 0 | 62 |
| total | 1704 | 43 | 1108 | 51 | 326 | 176 |

## 3. At B = 100000000 ns

B larger than the recorded bound of the Pi 5 and of the reTerminal (50000000 ns): their frames that reached 50000000 ns cannot be re-bucketed upwards and are counted apart. The other three trees ran at a recorded bound at or above B.

### 3.1 The five trees together

Basis of every row: inferred from observed (`nanopc-t6`, `ok3572-c`, `rpi5`, `rpi4`, `reterminal`, 2026-12-17) apply times. The `liftoff-timeout` column is the at-bound class; the `below bound` column counts frames that hit their own recorded bound, which is below B.

```text
5 input set(s), 6710 frames.

| input | frames | re-bucketed | liftoff-timeout | liftoff-timeout (below bound, unknown at B) |
|---|---|---|---|---|
| docs/liftoff-board-sweep-nanopc-t6-2026-12-16 | 1140 | 0 | 0 | 0 |
| docs/liftoff-board-sweep-ok3572-c-2026-12-16 | 466 | 0 | 0 | 0 |
| docs/liftoff-board-sweep-rpi5-2026-12-16 | 1696 | 1141 | 0 | 1141 |
| docs/liftoff-board-sweep-rpi4-2026-12-16 | 1704 | 1077 | 1077 | 0 |
| docs/liftoff-board-sweep-reterminal-2026-12-16 | 1704 | 1108 | 0 | 1108 |
| total | 6710 | 3326 | 1077 | 2249 |

`re-bucketed` counts frames whose at-bound class differs from the class as recorded; the two class columns are included in the frames column, not added to it.

```

### 3.2 nanopc-t6 (`docs/liftoff-board-sweep-nanopc-t6-2026-12-16`)

Basis: inferred from observed (nanopc-t6, 2026-12-17) apply times; the run's recorded bound was 1000000000 ns.

| family | frames | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|
| alpha0 | 54 | 0 | 54 | 0 |
| fill | 18 | 0 | 18 | 0 |
| fmt | 212 | 14 | 180 | 18 |
| rand | 400 | 0 | 400 | 0 |
| scale | 24 | 0 | 24 | 0 |
| tie | 24 | 0 | 24 | 0 |
| zperm | 408 | 0 | 408 | 0 |
| total | 1140 | 14 | 1108 | 18 |

### 3.3 ok3572-c (`docs/liftoff-board-sweep-ok3572-c-2026-12-16`)

Basis: inferred from observed (ok3572-c, 2026-12-17) apply times; the run's recorded bound was 100000000 ns.

| family | frames | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|
| alpha0 | 21 | 21 | 0 | 0 |
| fill | 7 | 7 | 0 | 0 |
| fmt | 78 | 35 | 34 | 9 |
| rand | 200 | 113 | 87 | 0 |
| scale | 12 | 12 | 0 | 0 |
| tie | 12 | 12 | 0 | 0 |
| zperm | 136 | 136 | 0 | 0 |
| total | 466 | 336 | 121 | 9 |

### 3.4 rpi5 (`docs/liftoff-board-sweep-rpi5-2026-12-16`)

Basis: inferred from observed (rpi5, 2026-12-17) apply times; the run's recorded bound was 50000000 ns.

| family | frames | liftoff-more-planes | liftoff-timeout (below bound, unknown at B) | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|---|---|
| alpha0 | 90 | 0 | 40 | 0 | 0 | 50 |
| fill | 30 | 0 | 22 | 0 | 0 | 8 |
| fmt | 128 | 0 | 0 | 60 | 32 | 36 |
| rand | 400 | 25 | 156 | 18 | 194 | 7 |
| scale | 24 | 23 | 1 | 0 | 0 | 0 |
| tie | 24 | 0 | 6 | 0 | 0 | 18 |
| zperm | 1000 | 0 | 916 | 0 | 0 | 84 |
| total | 1696 | 48 | 1141 | 78 | 226 | 203 |

### 3.5 rpi4 (`docs/liftoff-board-sweep-rpi4-2026-12-16`)

Basis: inferred from observed (rpi4, 2026-12-17) apply times; the run's recorded bound was 1000000000 ns.

| family | frames | liftoff-more-planes | liftoff-timeout | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|---|---|
| alpha0 | 96 | 0 | 44 | 0 | 0 | 52 |
| fill | 32 | 0 | 24 | 0 | 0 | 8 |
| fmt | 128 | 0 | 0 | 44 | 48 | 36 |
| rand | 400 | 22 | 79 | 14 | 276 | 9 |
| scale | 24 | 24 | 0 | 0 | 0 | 0 |
| tie | 24 | 0 | 6 | 0 | 0 | 18 |
| zperm | 1000 | 0 | 924 | 0 | 0 | 76 |
| total | 1704 | 46 | 1077 | 58 | 324 | 199 |

### 3.6 reterminal (`docs/liftoff-board-sweep-reterminal-2026-12-16`)

Basis: inferred from observed (reterminal, 2026-12-17) apply times; the run's recorded bound was 50000000 ns.

| family | frames | liftoff-more-planes | liftoff-timeout (below bound, unknown at B) | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|---|---|
| alpha0 | 96 | 0 | 50 | 0 | 0 | 46 |
| fill | 32 | 0 | 26 | 0 | 0 | 6 |
| fmt | 128 | 0 | 0 | 44 | 48 | 36 |
| rand | 400 | 19 | 86 | 7 | 278 | 10 |
| scale | 24 | 24 | 0 | 0 | 0 | 0 |
| tie | 24 | 0 | 8 | 0 | 0 | 16 |
| zperm | 1000 | 0 | 938 | 0 | 0 | 62 |
| total | 1704 | 43 | 1108 | 51 | 326 | 176 |

## 4. At B = 1000000000 ns

The largest bound any run used, and the recorded bound of the NanoPC-T6 and of the Pi 4. Three of the five trees are now below the bound: everything they set aside at 50000000 or 100000000 ns is unknown at B.

### 4.1 The five trees together

Basis of every row: inferred from observed (`nanopc-t6`, `ok3572-c`, `rpi5`, `rpi4`, `reterminal`, 2026-12-17) apply times. The `liftoff-timeout` column is the at-bound class; the `below bound` column counts frames that hit their own recorded bound, which is below B.

```text
5 input set(s), 6710 frames.

| input | frames | re-bucketed | liftoff-timeout | liftoff-timeout (below bound, unknown at B) |
|---|---|---|---|---|
| docs/liftoff-board-sweep-nanopc-t6-2026-12-16 | 1140 | 0 | 0 | 0 |
| docs/liftoff-board-sweep-ok3572-c-2026-12-16 | 466 | 0 | 0 | 0 |
| docs/liftoff-board-sweep-rpi5-2026-12-16 | 1696 | 1141 | 0 | 1141 |
| docs/liftoff-board-sweep-rpi4-2026-12-16 | 1704 | 923 | 923 | 0 |
| docs/liftoff-board-sweep-reterminal-2026-12-16 | 1704 | 1108 | 0 | 1108 |
| total | 6710 | 3172 | 923 | 2249 |

`re-bucketed` counts frames whose at-bound class differs from the class as recorded; the two class columns are included in the frames column, not added to it.

```

### 4.2 nanopc-t6 (`docs/liftoff-board-sweep-nanopc-t6-2026-12-16`)

Basis: inferred from observed (nanopc-t6, 2026-12-17) apply times; the run's recorded bound was 1000000000 ns.

| family | frames | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|
| alpha0 | 54 | 0 | 54 | 0 |
| fill | 18 | 0 | 18 | 0 |
| fmt | 212 | 14 | 180 | 18 |
| rand | 400 | 0 | 400 | 0 |
| scale | 24 | 0 | 24 | 0 |
| tie | 24 | 0 | 24 | 0 |
| zperm | 408 | 0 | 408 | 0 |
| total | 1140 | 14 | 1108 | 18 |

### 4.3 ok3572-c (`docs/liftoff-board-sweep-ok3572-c-2026-12-16`)

Basis: inferred from observed (ok3572-c, 2026-12-17) apply times; the run's recorded bound was 100000000 ns.

| family | frames | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|
| alpha0 | 21 | 21 | 0 | 0 |
| fill | 7 | 7 | 0 | 0 |
| fmt | 78 | 35 | 34 | 9 |
| rand | 200 | 113 | 87 | 0 |
| scale | 12 | 12 | 0 | 0 |
| tie | 12 | 12 | 0 | 0 |
| zperm | 136 | 136 | 0 | 0 |
| total | 466 | 336 | 121 | 9 |

### 4.4 rpi5 (`docs/liftoff-board-sweep-rpi5-2026-12-16`)

Basis: inferred from observed (rpi5, 2026-12-17) apply times; the run's recorded bound was 50000000 ns.

| family | frames | liftoff-more-planes | liftoff-timeout (below bound, unknown at B) | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|---|---|
| alpha0 | 90 | 0 | 40 | 0 | 0 | 50 |
| fill | 30 | 0 | 22 | 0 | 0 | 8 |
| fmt | 128 | 0 | 0 | 60 | 32 | 36 |
| rand | 400 | 25 | 156 | 18 | 194 | 7 |
| scale | 24 | 23 | 1 | 0 | 0 | 0 |
| tie | 24 | 0 | 6 | 0 | 0 | 18 |
| zperm | 1000 | 0 | 916 | 0 | 0 | 84 |
| total | 1696 | 48 | 1141 | 78 | 226 | 203 |

### 4.5 rpi4 (`docs/liftoff-board-sweep-rpi4-2026-12-16`)

Basis: inferred from observed (rpi4, 2026-12-17) apply times; the run's recorded bound was 1000000000 ns.

| family | frames | liftoff-more-planes | liftoff-timeout | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|---|---|
| alpha0 | 96 | 0 | 34 | 0 | 0 | 62 |
| fill | 32 | 0 | 18 | 0 | 0 | 14 |
| fmt | 128 | 0 | 0 | 44 | 48 | 36 |
| rand | 400 | 28 | 65 | 20 | 276 | 11 |
| scale | 24 | 24 | 0 | 0 | 0 | 0 |
| tie | 24 | 0 | 2 | 0 | 0 | 22 |
| zperm | 1000 | 0 | 804 | 0 | 0 | 196 |
| total | 1704 | 52 | 923 | 64 | 324 | 341 |

### 4.6 reterminal (`docs/liftoff-board-sweep-reterminal-2026-12-16`)

Basis: inferred from observed (reterminal, 2026-12-17) apply times; the run's recorded bound was 50000000 ns.

| family | frames | liftoff-more-planes | liftoff-timeout (below bound, unknown at B) | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split |
|---|---|---|---|---|---|---|
| alpha0 | 96 | 0 | 50 | 0 | 0 | 46 |
| fill | 32 | 0 | 26 | 0 | 0 | 6 |
| fmt | 128 | 0 | 0 | 44 | 48 | 36 |
| rand | 400 | 19 | 86 | 7 | 278 | 10 |
| scale | 24 | 24 | 0 | 0 | 0 | 0 |
| tie | 24 | 0 | 8 | 0 | 0 | 16 |
| zperm | 1000 | 0 | 938 | 0 | 0 | 62 |
| total | 1704 | 43 | 1108 | 51 | 326 | 176 |

## 5. What changes between the bounds

Per board, the at-bound `liftoff-timeout` count at each of the three bounds
(inferred from observed (`<board>`, 2026-12-17) apply times; the bound of the run
is in §1):

| board | recorded bound | B = 50000000 ns | B = 100000000 ns | B = 1000000000 ns | frames |
|---|---|---|---|---|---|
| nanopc-t6 | 1000000000 ns | 0 | 0 | 0 | 1140 |
| ok3572-c | 100000000 ns | 0 | 0 | 0 | 466 |
| rpi5 | 50000000 ns | 1141 | 0 (1141 unknown at B) | 0 (1141 unknown at B) | 1696 |
| rpi4 | 1000000000 ns | 1077 | 1077 | 923 | 1704 |
| reterminal | 50000000 ns | 1108 | 0 (1108 unknown at B) | 0 (1108 unknown at B) | 1704 |
| total | | 3326 | 1077 (2249 unknown at B) | 923 (2249 unknown at B) | 6710 |

Readings:

- **Only two of the five trees were measured at the largest bound.** The
  NanoPC-T6 and the Pi 4 ran at 1000000000 ns, so their class counts are the
  only ones that a larger bound would not invalidate. The Pi 5 and the
  reTerminal ran at 50000000 ns and the OK3572-C at 100000000 ns: for those
  three, a re-bucketing *upwards* is not a measurement at all. A search cut off
  at 50000000 ns says nothing about what it would place with more time, so the
  `below bound, unknown at B` column is the size of that hole: 1141 frames for
  the Pi 5 and 1108 for the reTerminal at both 100000000 ns and
  1000000000 ns.
- **A re-bucketing *downwards* is an inference about a cut-off search, not a
  measurement.** The Pi 4's 1077 frames at 50000000 ns and at 100000000 ns were
  timed under a 1000000000 ns deadline. Their apply times are wall times of the
  whole search, so a frame that took longer than the smaller bound would have
  been cut off there; what it would have returned is not measured, and libliftoff
  with a shorter deadline may return a different partial allocation rather than
  time out. Only the 923 frames at 1000000000 ns are the Pi 4's own measured
  timeouts.
- **The two fastest boards do not move at all.** No NanoPC-T6 frame and no
  OK3572-C frame reaches 50000000 ns: the largest apply time of either tree is
  365735 ns and 14683410 ns (observed 2026-12-17). Their class counts in §1.1
  are their counts at every bound of this page.
- **The families are the same shape at every bound.** Of the 2761 recorded
  `advise-more-planes` frames, 2550 are `zperm`; at 50000000 ns 2778 of the
  3544 `zperm` frames are `liftoff-timeout`. The 2105 `not-compared(liftoff-skipped)`
  frames are unchanged at every bound, because libliftoff never ran them and they
  carry no `liftoff_apply_ns` (§1.1). The `fmt` family has no timeout at any of
  the three bounds: most of its frames were skipped before either side ran.
- **Re-bucketing cannot make the five boards comparable.** It can only move
  frames into `liftoff-timeout` or leave them alone. The class counts of the
  Pi 5 and the reTerminal at a common bound still need a rerun at that bound;
  that is device work, not host work, and it is not done here.

## 6. The own-bound figures against the board pages

At each board's own recorded bound this page must reproduce that board's page.
It does, with one exception that the Pi 4 page explains itself (§6.1).

| board | recorded bound | frames | `liftoff-timeout` at the recorded bound, this page | the board page's figure | equal |
|---|---|---|---|---|---|
| nanopc-t6 | 1000000000 ns | 1140 | 0 | 0 in both runs ([page](liftoff-board-sweep-nanopc-t6-2026-12-16.md) §3) | yes |
| ok3572-c | 100000000 ns | 466 | 0 | 0 ([page](liftoff-board-sweep-ok3572-c-2026-12-16.md) §4) | yes |
| rpi5 | 50000000 ns | 1696 | 1141 | 1141 = 522 plain + 619 comp ([page](liftoff-board-sweep-rpi5-2026-12-16.md) §4.1, §4.2) | yes |
| rpi4 | 1000000000 ns | 1704 | 923 | 923 frames have `liftoff_apply_ns >= 1000000000` ([page](liftoff-board-sweep-rpi4-2026-12-16.md) §4.2); 875 of them are counted as `liftoff-timeout` in §4.1 | yes for the 923, see §6.1 |
| reterminal | 50000000 ns | 1704 | 1108 | 1108 = 514 plain + 594 comp ([page](liftoff-board-sweep-reterminal-2026-12-16.md) §4.2) | yes |

Every other class column matches too, per family, at each board's own bound
(the at-bound tables of §2 to §4 read against the pages' class tables):

| board | classes at the recorded bound, this page | the page |
|---|---|---|
| nanopc-t6 | 18 `same-split`, 1108 `not-compared(liftoff-skipped)`, 14 `not-compared(advise-skipped)`, 0 timeouts | `same-split` 9, `not-compared(liftoff-skipped)` 554, `not-compared(advise-skipped)` 7 in each of the two runs (page §1) |
| ok3572-c | 9 `same-split`, 121 `not-compared(liftoff-skipped)`, 336 `not-compared(advise-skipped)`, 0 timeouts | 9 / 121 / 336 / 0 (page §4) |
| rpi5 | 203 `same-split`, 48 `liftoff-more-planes`, 78 `not-compared(advise-skipped)`, 226 `not-compared(liftoff-skipped)`, 1141 timeouts | 203 / 48 / 78 / 226 / 1141 summed over the two passes (page §4.1, §4.2) |
| rpi4 | 341 `same-split`, 52 `liftoff-more-planes`, 64 `not-compared(advise-skipped)`, 324 `not-compared(liftoff-skipped)`, 923 timeouts | 341 / 52 / 112 / 324 and 875 timeouts summed over the two runs (page §4.1); the 48-frame difference is §6.1 |
| reterminal | 176 `same-split`, 43 `liftoff-more-planes`, 51 `not-compared(advise-skipped)`, 326 `not-compared(liftoff-skipped)`, 1108 timeouts | 176 / 43 / 377 not-compared / 1108 timeouts summed over the two passes (page §4.2) |

### 6.1 The five pages do not use one timeout convention

The Pi 4 page splits the frames whose apply time reached 1000000000 ns two
ways: 923 of them, and of those 48 were already `not-compared(advise-skipped)`
(20 in run A, 28 in run B), which its §4.1 table leaves in
`not-compared(advise-skipped)` and counts as `liftoff-timeout` only if they were
compared. 875 + 48 = 923, so the difference is entirely that convention, and no
frame is missing or double counted. The other four pages, and
[docs/liftoff-sweep-baseline-rk-stm-2026-12-16.md](liftoff-sweep-baseline-rk-stm-2026-12-16.md)
§5/§6, which the rpi5 and reTerminal pages quote, count every frame whose apply
time reached the bound **whatever class `real` printed**.

This script follows that second convention, as its contract says: a frame whose
`liftoff_apply_ns` reaches B becomes `liftoff-timeout`, and only frames below B
keep their class. So on the Pi 4 its `not-compared(advise-skipped)` count is 64
instead of the page's 112, and its `liftoff-timeout` count is 923 instead of
875. Anyone comparing this page with the Pi 4 page has to keep the two
conventions apart. Nothing on this page edits the Pi 4 page or its raw files.

## 7. What this page does not say

- No M1, M2 or M3 claim, no hardware milestone claim, no timing claim, no speed
  claim for either planner. The apply times are used only against a bound, to
  set frames aside.
- The at-bound classes are **inferred, not observed** (title paragraph). No
  board was run and no board was contacted for this page.
- A `not-compared(liftoff-skipped)` or `not-compared(advise-skipped)` frame is
  not evidence about libliftoff's answer: neither side ran it, or only one did.
  Re-bucketing changes none of them.
- The 2026-12-16 pages stay the observed record of what each board did. This
  page adds no observation and replaces nothing.
- Equal-bound comparability still needs the reruns at 1000000000 ns on the
  boards that ran at a smaller bound. Host re-bucketing cannot produce them.

## 8. Reproducing

From the repository root, with no device and nothing written:

```sh
TREES="docs/liftoff-board-sweep-nanopc-t6-2026-12-16 \
docs/liftoff-board-sweep-ok3572-c-2026-12-16 docs/liftoff-board-sweep-rpi5-2026-12-16 \
docs/liftoff-board-sweep-rpi4-2026-12-16 docs/liftoff-board-sweep-reterminal-2026-12-16"
python3 -I scripts/liftoff-sweep-at-bound.py --bound-ns 50000000    --summary $TREES
python3 -I scripts/liftoff-sweep-at-bound.py --bound-ns 100000000   --summary $TREES
python3 -I scripts/liftoff-sweep-at-bound.py --bound-ns 1000000000  --summary $TREES
```

The tables of §2 to §4 are that script's `--summary` output: §*x*.1 is the
`## All inputs combined` section of the five-tree run, and §*x*.2 to §*x*.6 are
the `### At-bound classes, per family` table of a one-tree run each. The
`### Classes as recorded` tables are the same at every bound and are given once
in §1.1; the per-frame rows (`--summary` leaves them out) list every frame with
its recorded class, its `liftoff_apply_ns` and its at-bound class, and are not
reproduced here. The script's self-test is
`bash scripts/liftoff-sweep-at-bound.test.sh` (synthetic fixtures, no board
data).