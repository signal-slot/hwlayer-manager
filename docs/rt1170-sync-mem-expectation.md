# RT1170 cm7: what the sync and memory benches should show, worked out before the measurement

Host-only page, 2027-01-01. **Nothing here is measured.** Every bound is
**inferred** from a disassembly and from cited source; no board was used.

**Portability and timing evidence only.** This page never counts toward M1 to M3
and does not choose the M3-06 third target; that choice stays with the owner.

It covers every case of
[`rt1170_sync_bench`](../tests/board/rt1170_sync_bench/README.md) and
[`rt1170_mem_bench`](../tests/board/rt1170_mem_bench/README.md), in the style of
[`rt1170-blend-expectation.md`](rt1170-blend-expectation.md), called "the blend
page" below:

- **Floor**: the core cannot be faster under the stated rules.
- **Question above**: a deliberately pessimistic estimate. A result above it needs
  an explanation first. It is not a proven maximum.

Tags: **[S]** read from source (an app, Zephyr or a cited page). **[C]** read from
the compiled code: the listing, or counted by running the linked image in an
emulator without timing. **[I]** inferred: calculated or assumed. Every cycle
count and time, and every statement without a tag, is **[I]**.

## 1. Check table

| check | expected | outside it, first suspect |
|---|---|---|
| sync: the cheapest clean | `all`, in all eight cases. In six of them the bounds even exclude `ranges-total` | a set/way operation costs much more than one by address (section 5) |
| sync: `all` | at most 183 us, whatever the overlay | `dcache_bytes` above 32768, or a line write-back above 151.5 ns |
| sync: `rect` | SDRAM 135 to 1573 us, OCRAM 18.7 to 309 us | the cost of one clean operation: see `flush-clean` |
| sync: `ranges-total` against `rect` | slower for `full` (the bounds do not overlap); probably slower for `block25`; open for `text5`; probably faster for `empty` | the operation cost against the break-even of section 5 |
| sync: `960x540-full` `blend` | 18.0 to 106.0 ms, the row `960x540-premul100-blend` of the blend page | the two benches are not in the same state |
| mem: `dtcm-*` | 1.5 to 7.1 cycles per word for `read` and `copy`, 1 to 4.1 `write`, 2.5 to 11.1 `rmw` | the counter, the I-cache, or DTCM wait states |
| mem: cached, 16384 bytes | the same as DTCM if every access hits | D-cache off, or lines evicted |
| mem: `sdram-read-2097152` | 4.95 to 25.9 cycles per word | SDRAM rate, or a line transfer above 151.5 ns |
| mem: `*-flush-clean-*` | 2 to 20.4 cycles per line, and the same per line at 128 KiB and 2 MiB | the assumed 20 cycles per operation is wrong: recalculate (section 7) |

Cycles are what both apps print. At 996 MHz one cycle is 1.004 ns.

## 2. Rules used

From the blend page, unchanged: the core rules and both formulas (its section 4),
the peak rates and line transfers (section 5) and the clean terms (section 7).

```
floor, core         = (I - B - T) / 2                     cycles
question above core = I + 2 L + M + B                     cycles
question above clean = D * line transfer + 20 N + 200 calls   cycles
```

**I** instructions, **B** branches, **T** `it` instructions, **L** loads, **M**
multiplies, **N** lines visited, **D** lines that can still be dirty.

| memory | line of 32 bytes at peak, for the floor | line transfer, for the question figure |
|---|---|---|
| SDRAM | 40.4 ns = 40.2 cycles | 151.5 ns = 150.9 cycles (assumed) |
| OCRAM | 16.7 ns = 16.6 cycles | 83.3 ns = 83.0 cycles (assumed) |
| DTCM | not cached **[S]** | 0 |

- **Clock:** 996 MHz **[S]**
  ([`rt1170-cm7-memory-source.md`](rt1170-cm7-memory-source.md), section 4).
- **Cache:** lines of 32 bytes **[S]**; 32 KiB = 1024 lines, 256 sets of 4 ways
  **[I]** ([`rt1170-blend-cache-clean-source.md`](rt1170-blend-cache-clean-source.md),
  section 1). Both apps print `dcache_bytes`: check it first.
- **Floors take the larger of core and memory time.** SDRAM reads and writes share
  one bus and add up. OCRAM reads and writes may overlap, so the larger counts.
- **What the cache can hide from a floor:** 1024 lines already present at the
  start of a pass, and 1040 written lines still inside at its end (1024 plus 16 in
  write buffers, as in section 12.2 of the blend page).
- **A clean's floor charges no write-back**, because the number of dirty lines is
  not known from source.

Interrupts and SDRAM refresh are in no figure.

## 3. Sync bench: bounds

Cases `960x540-*` are in SDRAM, `256x256-*.ocram` in OCRAM **[S]**. Floors are
rounded down, the other figures up.

| case | `op` | floor, cycles | question above, cycles | floor, us | question above, us | floor set by |
|---|---|---|---|---|---|---|
| `960x540-full` | `blend` | 17958623 | 105600000 | 18030 | 106000 | core |
| | `rect` | 134467 | 1567000 | 135 | 1573 | core |
| | `ranges-list` | 3309523 | 13440000 | 3322 | 13500 | core |
| | `ranges-flush` | 135273 | 1566000 | 135 | 1572 | core |
| | `ranges-total` | 3444797 | 15010000 | 3458 | 15100 | core |
| | `all` | 2056 | 181800 | 2.06 | 183 | core |
| `960x540-block25` | `blend` | 5666198 | 39140000 | 5688 | 39300 | core |
| | `rect` | 134467 | 1567000 | 135 | 1573 | core |
| | `ranges-list` | 1013038 | 4105000 | 1017 | 4121 | core |
| | `ranges-flush` | 35238 | 539100 | 35.3 | 542 | core |
| | `ranges-total` | 1048277 | 4644000 | 1052 | 4662 | core |
| | `all` | 2056 | 181800 | 2.06 | 183 | core |
| `960x540-text5` | `blend` | 2827110 | 20650000 | 2838 | 20800 | memory |
| | `rect` | 134467 | 1567000 | 135 | 1573 | core |
| | `ranges-list` | 401353 | 1620000 | 402 | 1627 | core |
| | `ranges-flush` | 23493 | 549900 | 23.5 | 553 | core |
| | `ranges-total` | 424847 | 2170000 | 426 | 2179 | core |
| | `all` | 2056 | 181800 | 2.06 | 183 | core |
| `960x540-empty` | `blend` | 2566500 | 16970000 | 2576 | 17100 | memory |
| | `rect` | 134467 | 1412000 | 135 | 1418 | core |
| | `ranges-list` | 247455 | 975000 | 248 | 979 | core |
| | `ranges-flush` | 3 | 3631 | 0 | 3.65 | core |
| | `ranges-total` | 247458 | 978600 | 248 | 983 | core |
| | `all` | 2056 | 57290 | 2.06 | 57.6 | core |
| `256x256-full.ocram` | `blend` | 2279129 | 11160000 | 2288 | 11200 | core |
| | `rect` | 18695 | 307700 | 18.7 | 309 | core |
| | `ranges-list` | 419972 | 1758000 | 421 | 1765 | core |
| | `ranges-flush` | 16398 | 255600 | 16.4 | 257 | core |
| | `ranges-total` | 436370 | 2013000 | 438 | 2021 | core |
| | `all` | 2056 | 116600 | 2.06 | 118 | core |
| `256x256-block25.ocram` | `blend` | 722073 | 3998000 | 724 | 4014 | core |
| | `rect` | 18695 | 307700 | 18.7 | 309 | core |
| | `ranges-list` | 129732 | 577900 | 130 | 581 | core |
| | `ranges-flush` | 5443 | 158100 | 5.46 | 159 | core |
| | `ranges-total` | 135175 | 736000 | 135 | 739 | core |
| | `all` | 2056 | 116600 | 2.06 | 118 | core |
| `256x256-text5.ocram` | `blend` | 269600 | 1990000 | 270 | 1998 | core |
| | `rect` | 18695 | 257600 | 18.7 | 259 | core |
| | `ranges-list` | 52850 | 265600 | 53 | 267 | core |
| | `ranges-flush` | 3048 | 91830 | 3.06 | 92.2 | core |
| | `ranges-total` | 55898 | 357400 | 56.1 | 359 | core |
| | `all` | 2056 | 74420 | 2.06 | 74.8 | core |
| `256x256-empty.ocram` | `blend` | 199385 | 1599000 | 200 | 1605 | core |
| | `rect` | 18695 | 222700 | 18.7 | 224 | core |
| | `ranges-list` | 32901 | 166300 | 33 | 167 | core |
| | `ranges-flush` | 3 | 3631 | 0 | 3.65 | core |
| | `ranges-total` | 32905 | 169900 | 33 | 171 | core |
| | `all` | 2056 | 39580 | 2.06 | 39.8 | core |

- **The ranges are wide, mostly because of two assumptions:** 20 cycles per clean
  operation and 151.5 or 83.3 ns per line. The memory bench measures both
  (section 7).
- **`ranges-flush` of an `empty` case** is a call that does nothing: 10
  instructions between the two reads of the counter **[C]**. The cost of such a
  read is not in the sources. Compare it with `read_overhead_cycles`.
- `ranges-total` is the sum of the two rows above it, before rounding.

## 4. Sync bench: derivation

### 4.1 The loops

Clean by address, `arch_dcache_flush_range`, 5 instructions per line **[C]**:

```asm
30003a66: str.w r0, [r1, #616] ; adds r0, #32 ; subs r2, r3, r0 ; cmp r2, #0 ; bgt.n 30003a66
```

Clean by set and way, `arch_dcache_flush_all`, 4 per way and 5 more per set
**[C]**, 5376 in the two loops for 256 sets of 4 ways:

```asm
300039dc: and.w r6, r3, r4 ; mov r2, r0
300039e2: orr.w r5, r6, r2, lsl #30 ; subs r2, #1 ; str.w r5, [r1, #620] ; bcs.n 300039e2
300039ee: subs r3, #32 ; cmn.w r3, #32 ; bne.n 300039dc
```

`ranges-list`, per run of 16 pixels whose bit in the map is clear, 20
instructions in `write_ranges` of `composition-ffi` **[C]**:

```asm
300086e6: cmp sl, fp ; bcs.n <row done> ; mov r6, sl ; cmn.w sl, #17
300086f0: itee hi ; movhi.w sl, #0xffffffff ; bicls.w r1, r6, #15 ; addls.w sl, r1, #16
300086fe: ldr r4, [r7, #16] ; add.w r1, r8, r6, lsr #9 ; cmp r1, r4 ; bcs.w <panic>
3000870a: ldr.w r1, [r5, r1, lsl #2] ; ubfx r4, r6, #4, #5 ; cmp sl, fp
30008714: it cs ; movcs sl, fp ; lsrs r1, r4 ; lsls r1, r1, #31 ; beq.n 300086e6
```

**A set bit costs about 223 instructions more**, because `write_ranges` then calls
`touched_ranges` of `composition-blend` for that one run **[C]**. So building the
list costs, at the floor:

```
list floor = 7.5 x runs + 94.5 x set runs + 8.6 x rows        cycles
```

This fits all eight cases to 0.2 %. By the pessimistic core formula the three costs
are 27, 384 and 35 cycles, before the misses of section 4.3.

### 4.2 Counts

One timed pass **[C]**. **XL** and **XS** are the extra words of loads and stores
of several words; **code** is the number of 32-byte code lines touched.
Revisions A and B give identical counts in every row.

| case | `op` | I | B | T | L | M | XL | XS | code |
|---|---|---|---|---|---|---|---|---|---|
| `960x540-full` | `blend` | 41985065 | 3959630 | 2108189 | 7401898 | 5705107 | 523315 | 5188 | 91 |
| `960x540-full` | `ranges-list` | 7885440 | 812770 | 453623 | 1523939 | 32945 | 356976 | 486034 | 70 |
| `960x540-full` | `ranges-flush` | 338590 | 68043 | 0 | 1623 | 0 | 5 | 5 | 5 |
| `960x540-block25` | `blend` | 13922615 | 2038310 | 551909 | 2318338 | 1427767 | 132085 | 3028 | 92 |
| `960x540-block25` | `ranges-list` | 2465730 | 277630 | 162023 | 430709 | 8645 | 89676 | 121534 | 70 |
| `960x540-block25` | `ranges-flush` | 88300 | 17823 | 0 | 813 | 0 | 5 | 5 | 5 |
| `960x540-text5` | `blend` | 5805745 | 1520890 | 77789 | 982858 | 111787 | 24355 | 13828 | 92 |
| `960x540-text5` | `ranges-list` | 1024740 | 137770 | 84263 | 137759 | 2165 | 18396 | 24334 | 70 |
| `960x540-text5` | `ranges-flush` | 59950 | 12963 | 0 | 4863 | 0 | 5 | 5 | 5 |
| `960x540-empty` | `blend` | 4550645 | 1396250 | 32429 | 620038 | 1627 | 55 | 868 | 75 |
| `960x540-empty` | `ranges-list` | 658625 | 98892 | 64823 | 66480 | 545 | 576 | 34 | 47 |
| `960x540-empty` | `ranges-flush` | 10 | 3 | 0 | 3 | 0 | 5 | 5 | 2 |
| `256x256-full.ocram` | `blend` | 5328480 | 502928 | 267294 | 940919 | 722183 | 67895 | 2298 | 90 |
| `256x256-full.ocram` | `ranges-list` | 1000548 | 103236 | 57367 | 193337 | 4357 | 45348 | 61474 | 70 |
| `256x256-full.ocram` | `ranges-flush` | 40997 | 8201 | 0 | 6 | 0 | 5 | 5 | 5 |
| `256x256-block25.ocram` | `blend` | 1773792 | 259472 | 70174 | 296567 | 181255 | 17591 | 1274 | 91 |
| `256x256-block25.ocram` | `ranges-list` | 315873 | 35906 | 20503 | 54970 | 1285 | 11556 | 15394 | 70 |
| `256x256-block25.ocram` | `ranges-flush` | 13706 | 2819 | 0 | 387 | 0 | 5 | 5 | 5 |
| `256x256-text5.ocram` | `blend` | 742818 | 193612 | 10006 | 126971 | 15055 | 3205 | 1930 | 91 |
| `256x256-text5.ocram` | `ranges-list` | 134597 | 18162 | 10735 | 18258 | 471 | 2602 | 3184 | 70 |
| `256x256-text5.ocram` | `ranges-flush` | 7780 | 1683 | 0 | 633 | 0 | 5 | 5 | 5 |
| `256x256-empty.ocram` | `blend` | 580448 | 177552 | 4126 | 79991 | 775 | 55 | 250 | 74 |
| `256x256-empty.ocram` | `ranges-list` | 87142 | 13124 | 8215 | 9019 | 261 | 292 | 34 | 47 |
| `256x256-empty.ocram` | `ranges-flush` | 10 | 3 | 0 | 3 | 0 | 5 | 5 | 2 |

Two operations do not depend on the overlay:

| `op` | I | B | T | L | M | XL | XS | code |
|---|---|---|---|---|---|---|---|---|
| `rect`, `960x540-*` | 336979 | 68044 | 0 | 2167 | 1 | 3 | 3 | 6 |
| `rect`, `256x256-*.ocram` | 47123 | 9732 | 0 | 1031 | 1 | 3 | 3 | 6 |
| `all` | 5398 | 1286 | 0 | 3 | 0 | 3 | 3 | 7 |

`960x540-full` has 21 instructions more than `960x540-premul100-blend` in section 3
of the blend page: the app's own wrapper. Loads and
multiplies agree to 4, and `it` exactly; this page counts 552 more branches (0.02 %).

### 4.3 From counts to bounds

**`blend`.** The formulas of the blend page, with its two kinds of source read: the
scan that rebuilds the map, then the blend of the visited runs.

- Question above: every source line once for the scan, and 3 lines per 8 visited
  pixels. This gives 106.0 ms for `960x540-full`, as there. The coverage map (135
  lines, below 0.1 ms) is left out, as there.
- Floor: the scan stops at the first pixel of a run that is not transparent **[S]**,
  so it touches one or two lines per run. From the lines of each of the two reads
  1024 are taken off, from the writes 1040.

| case | lines scanned | source and destination lines read by the blend | lines written |
|---|---|---|---|
| `960x540-full` | 32400 | 129600 | 64800 |
| `960x540-block25` | 56700 | 32400 | 16200 |
| `960x540-text5` | 63620 | 6480 | 3240 |
| `960x540-empty` | 64800 | 0 | 0 |
| `256x256-full.ocram` | 4096 | 16384 | 8192 |
| `256x256-block25.ocram` | 7168 | 4096 | 2048 |
| `256x256-text5.ocram` | 8022 | 840 | 420 |
| `256x256-empty.ocram` | 8192 | 0 | 0 |

Memory is the larger term only in `960x540-text5` and `960x540-empty`: at the floor
these two blends wait for the scan.

**`rect`, `ranges-flush`.** The clean formula with *N* and the calls that the app
prints (`rect_lines`, `range_lines`, `ranges`). Only visited lines can be dirty, so
D = min(`range_lines`, 1024) for both; it is 0 for `empty`.

**`all`.** 1024 operations, one call. It also writes back lines that are not
destination: D = min(1024, `range_lines` + map + 64). The map has 135 lines
(SDRAM) or 32 (OCRAM). The 64 lines of stack and kernel data, in SDRAM, are an
assumption.

**`ranges-list`.** The core formula, plus 3 cycles per XL and 1 per XS as in section
12.2 of the blend page. The map is read once (135 or 32 lines); with up to 19 stack
lines each costs two line transfers, so a dirty destination line that it pushes out
is paid for. The ranges themselves go to DTCM **[S]**.

**Every clean and the list** are also charged once with the code and constant lines
they touch, at 0.75 us per flash line (section 12.2 there). An untimed pass runs
first, so this is pessimistic.

## 5. Which clean should win

Let *c* be the cost of one clean operation in cycles, without a write-back. The
floor is 2 and the assumption in the question figures is 20; the real value is not
known. The dirty destination lines are written back by all three methods, so they
cancel. A per-call cost of 10 to 200 cycles is used below.

| case | expected order | `ranges-total` beats `rect` when *c* is above | `ranges-total` beats `all` when *c* is above |
|---|---|---|---|
| `960x540-full` | `all`, `rect`, `ranges-total` | never | never |
| `960x540-block25` | `all`, `rect`, `ranges-total` | 20 to 85 | never |
| `960x540-text5` | `all`, then open | 6.7 to 30 | never |
| `960x540-empty` | `all`, probably `ranges-total`, `rect` | 2.2 to 15 | 212 to 952 |
| `256x256-full.ocram` | `all`, `rect`, `ranges-total` | never | never |
| `256x256-block25.ocram` | `all`, `rect`, `ranges-total` | 17 to 94 | never |
| `256x256-text5.ocram` | `all`, then open | 5.6 to 34 | 71 to 509 |
| `256x256-empty.ocram` | `all`, probably `ranges-total`, `rect` | 0 to 20 | 20 to 162 |

The lower end of a range uses the list's floor, the upper end its question figure.
"Never" means that no *c* is enough: the ranges hold as many lines as the
rectangle, or more than the 1024 operations of `all`.

**What the bounds separate.** "Separated" means that the question figure of one is
below the floor of the other. It holds only under the assumptions of section 2, above
all 20 cycles per operation and the line transfers.

- `all` below `ranges-total`: separated for the four SDRAM cases, `256x256-full.ocram` and
  `256x256-block25.ocram`. For the other two it is expected only.
- `rect` below `ranges-total`: separated for both `full` cases only.
- `all` below `rect`: the bounds overlap, because both contain the same
  write-backs. Compared term by term, `all` has 1024 operations against 64800 or
  8192, and its
  extra write-backs of map, stack and kernel lines take at most about 30000 (SDRAM)
  or 12300 (OCRAM) cycles. It wins as soon as *c* is above 0.5 or 1.8 cycles,
  which is below the floor of 2. This assumes that an operation by set and way
  costs the same as one by address.

**The reason is the list, not the clean.** In `960x540-empty` there is nothing to
clean, and walking 32400 clear bits still costs at least 247455 cycles; `all` has
1024 operations in total.

### Break-even for other overlays

Here calls and extra write-backs are ignored, and the list is at its floor unless
stated.

- **`all` against `rect`:** 1024 lines in the rectangle, that is 8192 pixels of
  whole lines. Below that, clean the rectangle; above it, the whole cache.
- **`ranges-total` against `all`**, for an overlay with no set bit at all: it can
  only win below 1024 *c* / 7.5 runs. For *c* = 2, 10 and 20 that is 273, 1366 and
  2733 runs; 2733 runs are about 43700 pixels. The extra write-backs of `all` move
  the limit up: with the 12300 cycles of the OCRAM cases it is about 4370 runs at
  *c* = 20, just above the 4096 of `256x256`. So `256x256-empty.ocram` is the
  case where `ranges-total` is most likely to win.
- **`ranges-total` against `rect`** depends on the share *p* of set runs, two lines
  each. The ranges win when *p* < (2 *c* - 7.5) / (2 *c* + 94.5):

| *c*, cycles | largest share of set runs, list at its floor | the same, list at its question figure |
|---|---|---|
| 3.7 or less | none | none |
| 5 | 2.3 % | none |
| 10 | 10.9 % | none |
| 20 | 24.1 % | 3.0 % |
| 40 | 41.5 % | 11.4 % |

Two limits of this comparison. `all` also cleans data that other code left dirty;
a system with more of it pays more, up to 1024 lines. And `text5` has no two marks
side by side **[S]**, which gives the most ranges for its coverage.

## 6. Memory bench: bounds

The case name is `<region>-<op>-<bytes>`, as printed. The unit is a word of 4 bytes
for the four loops and a line of 32 bytes for the cleans. "All hits" is the
question figure without any line transfer, for the cached 16 KiB cases.

| case | floor, cycles | question above, cycles | floor per unit | question above per unit | unit | all hits, at most, cycles | floor set by |
|---|---|---|---|---|---|---|---|
| `dtcm-read-16384` | 6150 | 28710 | 1.5 | 7.1 | word | - | core |
| `dtcm-write-16384` | 4100 | 16410 | 1 | 4.1 | word | - | core |
| `dtcm-copy-16384` | 6149 | 28700 | 1.5 | 7.1 | word | - | core |
| `dtcm-rmw-16384` | 10245 | 45090 | 2.5 | 11.1 | word | - | core |
| `dtcm-read-131072` | 49158 | 229500 | 1.5 | 7.1 | word | - | core |
| `dtcm-write-131072` | 32772 | 131100 | 1 | 4.1 | word | - | core |
| `dtcm-copy-131072` | 49157 | 229500 | 1.5 | 7.1 | word | - | core |
| `dtcm-rmw-131072` | 81925 | 360500 | 2.5 | 11.1 | word | - | core |
| `ocram-read-16384` | 6150 | 71190 | 1.5 | 17.4 | word | 28710 | core |
| `ocram-write-16384` | 4100 | 101400 | 1 | 24.8 | word | 16410 | core |
| `ocram-copy-16384` | 6149 | 156200 | 1.5 | 38.2 | word | 28700 | core |
| `ocram-rmw-16384` | 10245 | 172600 | 2.5 | 42.2 | word | 45090 | core |
| `ocram-flush-dirty-16384` | 1035 | 52920 | 2.02 | 103.4 | line | - | core |
| `ocram-flush-clean-16384` | 1030 | 10440 | 2.01 | 20.4 | line | - | core |
| `ocram-read-131072` | 50995 | 569300 | 1.55 | 17.4 | word | - | memory |
| `ocram-write-131072` | 50729 | 810800 | 1.54 | 24.8 | word | - | memory |
| `ocram-copy-131072` | 50995 | 1249000 | 1.55 | 38.2 | word | - | memory |
| `ocram-rmw-131072` | 118988 | 1380000 | 3.63 | 42.2 | word | - | memory |
| `ocram-flush-dirty-131072` | 8203 | 167100 | 2 | 40.8 | line | - | core |
| `ocram-flush-clean-131072` | 8198 | 82120 | 2 | 20.1 | line | - | core |
| `sdram-read-16384` | 6150 | 106000 | 1.5 | 25.9 | word | 28710 | core |
| `sdram-write-16384` | 4100 | 171000 | 1 | 41.8 | word | 16410 | core |
| `sdram-copy-16384` | 6149 | 260500 | 1.5 | 63.6 | word | 28700 | core |
| `sdram-rmw-16384` | 10245 | 276900 | 2.5 | 67.6 | word | 45090 | core |
| `sdram-flush-dirty-16384` | 1035 | 87700 | 2.02 | 171.3 | line | - | core |
| `sdram-flush-clean-16384` | 1030 | 10440 | 2.01 | 20.4 | line | - | core |
| `sdram-read-131072` | 123624 | 847500 | 3.77 | 25.9 | word | - | memory |
| `sdram-write-131072` | 122980 | 1368000 | 3.75 | 41.8 | word | - | memory |
| `sdram-copy-131072` | 246605 | 2084000 | 7.52 | 63.6 | word | - | memory |
| `sdram-rmw-131072` | 411438 | 2215000 | 12.55 | 67.6 | word | - | memory |
| `sdram-flush-dirty-131072` | 8203 | 236700 | 2 | 57.8 | line | - | core |
| `sdram-flush-clean-131072` | 8198 | 82120 | 2 | 20.1 | line | - | core |
| `sdram-read-2097152` | 2596119 | 13560000 | 4.95 | 25.9 | word | - | memory |
| `sdram-write-2097152` | 2595475 | 21880000 | 4.95 | 41.8 | word | - | memory |
| `sdram-copy-2097152` | 5191594 | 33340000 | 9.9 | 63.6 | word | - | memory |
| `sdram-rmw-2097152` | 7828922 | 35440000 | 14.93 | 67.6 | word | - | memory |
| `sdram-flush-dirty-2097152` | 131083 | 1466000 | 2 | 22.4 | line | - | core |
| `sdram-flush-clean-2097152` | 131078 | 1311000 | 2 | 20.1 | line | - | core |
| `sdram-ocram-copy-16384` | 6149 | 191000 | 1.5 | 46.7 | word | 28700 | core |
| `sdram-ocram-copy-131072` | 123624 | 1528000 | 3.77 | 46.7 | word | - | memory |

### 6.1 Derivation

Loops, one word per round **[C]**, the same in both revisions:

```asm
loop_read:  ldr.w r3, [r0], #4 ; cmp r0, r2 ; add r1, r3 ; bne.n
loop_write: str.w r2, [r0], #4 ; cmp r0, r1 ; bne.n
loop_copy:  ldr.w r3, [r1], #4 ; cmp r1, r2 ; str.w r3, [r0], #4 ; bne.n
loop_rmw:   ldr.w r2, [r1], #4 ; ldr r3, [r0, #0] ; cmp r1, ip ; eor.w r3, r3, r2 ; str.w r3, [r0], #4 ; bne.n
```

| `op` | I per word | B | L | core floor, cycles per word | core, pessimistic | outside the loop: I, B, L per pass |
|---|---|---|---|---|---|---|
| `read` | 4 | 1 | 1 | 1.5 | 7 | 20, 7, 2 |
| `write` | 3 | 1 | 0 | 1 | 4 | 13, 5, 2 |
| `copy` | 4 | 1 | 1 | 1.5 | 7 | 17, 6, 1 |
| `rmw` | 6 | 1 | 2 | 2.5 | 11 | 18, 7, 1 |
| `flush-*`, per line | 5 | 1 | 0 | 2 | 20 (assumed) | 25 or 16, 3, 1 |

`flush-dirty` has 9 instructions more than `flush-clean`: the compiler moved part of
the uptime arithmetic between the two reads of the counter **[C]**.

Lines moved, for a range of *N* lines:

| `op` | floor: reads | floor: writes | question above: line transfers |
|---|---|---|---|
| `read` | N - 1024 | 0 | N |
| `write` | 0 | N - 1040 | 2 N: read, then written back |
| `copy` | N - 1024 | N - 1040 | 3 N |
| `rmw` | 2 N - 1024 | N - 1040 | 3 N |
| `flush-dirty` | 0 | 0 | min(N, 1024) |
| `flush-clean` | 0 | 0 | 0 |

- **At 16 KiB (512 lines) the memory floor is zero**, except that `copy` and `rmw`
  use both buffers, 1024 lines together. That is exactly the assumed cache size, so
  stack lines must push some of them out, and "all hits" is not assured there.
- **`flush-dirty` at 128 KiB and 2 MiB** finds fewer than 1024 dirty lines: the
  `rmw` before it fills the cache with source lines as well. With LRU about 512.
- **`sdram-ocram`** reads SDRAM and writes OCRAM; the floor takes the larger of
  the two.

### 6.2 Figures between the bounds that say something

| figure | threshold | what it shows |
|---|---|---|
| `sdram-write-2097152` | 9.90 cycles per word | the floor if each line is read before it is written. Below it, most lines were not read: the core stopped allocating on the long run of stores |
| `sdram-copy-2097152` | 14.93 cycles per word | the same for the destination of the copy |
| cached 16 KiB `read` or `write` | the "all hits" column | above it, lines were missing |
| `flush-dirty-16384` | 20600 cycles in SDRAM, 8500 in OCRAM | the write-back of 512 lines at the peak rate. Below it, fewer lines were dirty, or the closing `DSB` does not wait for the memory |
| per word, 128 KiB against 2 MiB in SDRAM | floors 3.77 and 4.95 for `read` | a much lower figure at 128 KiB points to a cache larger than 32 KiB |

## 7. Reading a board run against this page

1. **The run is valid:** `status=ok`, `dcache=on`, `icache=on`,
   `dcache_bytes=32768`, `core_hz=996000000`. With another cache size *D*, `all`
   and every memory floor change.
2. **Run the memory bench first.** It replaces the two assumptions:
   - *c* = `flush-clean` cycles / lines, from `sdram-flush-clean-2097152` (65536
     lines). `rect` of `960x540-empty` / 64800 should give nearly the same: nothing
     is dirty there, and a call per 120 lines adds little.
   - Line transfer, at most: `sdram-read-2097152` / 65536. It still contains the
     loop, 12 to 56 cycles per line.
   - Write-back of a line, at least: (`flush-dirty-16384` - `flush-clean-16384`) /
     512. It is exact only if all 512 lines were dirty.
3. **Put *c* into the table of section 5.** It then predicts the order of `rect`
   and `ranges-total`. Take the list's own cost from `ranges-list`.
4. **Use `cycles_median`**, and look at `cycles_min` to `cycles_max` first. A
   difference inside that spread decides nothing.

**When a figure is outside its bounds:**

| figure | most likely meaning | look at |
|---|---|---|
| any figure with "core" in the last column, below its floor | the counter stopped, or the image has other loops. A wrong clock cannot do it: both sides are in core cycles | the `dwt` line; disassemble again (section 8) |
| a figure with "memory" below its floor | the memory is faster than the peak of section 2, the cache is larger, or the core is slower than 996 MHz: one line then takes fewer core cycles | `dcache_bytes`; the clock against host time ([`rt1170-clock-check.py`](../scripts/rt1170-clock-check-README.md)). For OCRAM, first doubt the assumed 240 MHz bus |
| `dtcm-*` above its question figure | I-cache off, or DTCM wait states. Memory and D-cache play no part | `icache=` |
| cached 16 KiB cases far above "all hits" | the D-cache does not hold the buffers | `dcache=`, then `flush-dirty` against `flush-clean` |
| large SDRAM cases above the question figure | a line costs more than 151.5 ns. The question figures of the blend page are then too low as well | the same case in OCRAM; if that is high too, the clock |
| `flush-clean` above 20.4 cycles per line | the assumption of 20 is too low. `rect`, `ranges-flush`, `all` and the `blend+sync` rows of the blend page move with it | `rect` of `960x540-empty`, per line |
| `flush-dirty` equal to `flush-clean` at 16 KiB | no line was dirty: a write-through mapping | `CONFIG_ARM_MPU_SRAM_WRITE_THROUGH` in the image |
| `all` above 183 us | operations by set and way are dearer, or more or dearer write-backs | `all` of the `empty` cases: with few dirty lines it shows the operations almost alone |
| `all` slower than `rect` | the same. Divide `all` of `960x540-empty` by 1024 and compare with *c* | as above |
| `rect` of `full` and of `empty` equal | the blend left no dirty line | `control=` in the `check` line: `differs` proves that lines were dirty |
| `ranges-list` above its question figure | the map or the code misses more than once per pass | `ranges-list` of `empty`, per run; it should be 7.6 to 30 cycles |
| `ranges-total` faster than `all` in an SDRAM case | contradicts the bounds: an operation by set and way would cost over 200 cycles, or the list was not built | `ranges=` against the README, then `all` as above |
| `blend` of `960x540-empty` close to that of `full` | the map is not used | `covered=`: it must be 0 |

A figure inside its bounds is plausible, not confirmed.

## 8. Method, and how to repeat the counts

Repository commit `605efd670cb8`, Zephyr v4.5.0 (`41d10b59730`), Zephyr SDK 1.0.1
(GCC 14.3.0), `rustc 1.100.1 (20ddd0171 2026-11-25)`, unicorn 2.1.3. Both revisions
of both apps were built, disassembled and counted.

```sh
cd $ZEPHYR_WORKSPACE
for r in A B; do for a in sync mem; do
  west build -p always -b mimxrt1170_evk@$r/mimxrt1176/cm7 -d <build>/${a}_$r <repo>/tests/board/rt1170_${a}_bench
  arm-zephyr-eabi-objdump -d --no-show-raw-insn <build>/${a}_$r/zephyr/zephyr.elf > <build>/${a}_$r.s
done; done
```

The loops: `loop_read`, `loop_write`, `loop_copy`, `loop_rmw`,
`arch_dcache_flush_range`, `arch_dcache_flush_all` and the function whose symbol
ends in `12write_ranges`.

The counts: save the listing below as `count.py`, then

```sh
python3 -m venv <build>/venv && <build>/venv/bin/pip install unicorn==2.1.3
<build>/venv/bin/python count.py <build>/sync_B/zephyr/zephyr.elf <build>/sync_B.s
<build>/venv/bin/python count.py <build>/mem_B/zephyr/zephyr.elf <build>/mem_B.s
```

It prints I, B, T, L, M, XL, XS and code for each timed span; `op=` is 0 `blend`, 1
`rect`, 2 `ranges-list`, 2+ `ranges-flush` and 5 `all`. It takes under a minute.

- It runs the app's own `main` and counts between the app's own reads of `CYCCNT`.
  `printk`, the uptime, the clock query and the CRC are replaced. In the sync
  bench only the first timed pass runs, so that app reports missing samples at the
  end of each case; this does not touch the counted passes.
- A predicated instruction counts even when its condition is false.
- `CCSIDR` is set to 256 sets of 4 ways. This is what makes `all` 1024 operations.
- The emulator has no cache and no timing. It says nothing about cycles.
- A different compiler or library changes the counts, and possibly the registers
  that the script's patterns name. It then stops at an `assert` or an index error.

```python
# usage: rtcount.py ELF LISTING; prints, per timed span: I B T L M XL XS code-lines
import re, struct, sys
from unicorn import *
from unicorn.arm_const import *
elf = open(sys.argv[1], "rb").read()
sym, ins, at, func = {}, {}, {}, None
for l in open(sys.argv[2]):
    if m := re.match(r"([0-9a-f]+) <(.+)>:$", l):
        func = m[2]; sym[func] = int(m[1], 16)
    elif m := re.match(r"([0-9a-f]+):\t([a-z]\S*)\s*([^@]*)", l):
        a, op, arg = int(m[1], 16), m[2].split(".")[0], m[3].strip()
        words = (arg[arg.find("{"):].count(",") if "{" in arg else op[3:4] == "d" and op[:4] in ("ldrd", "strd"))
        load, store = op.startswith(("ldr", "ldm", "pop")), op.startswith(("str", "stm", "push"))
        jump = re.match(r"(b|bl|bx|blx|cbn?z|b(eq|ne|cs|cc|mi|pl|vs|vc|hi|ls|ge|lt|gt|le))$", op) or load and "pc" in arg and "[pc" not in arg
        ins[a] = (1, bool(jump), op[:2] == "it", load, bool(re.match("mul|ml[as]|[us]m(ul|la)l", op)), load * words, store * words)
        at[a] = (func, m[2] + " " + arg)
def find(f, pat): return [a for a, (g, t) in at.items() if g == f and re.match(pat, t)]
sync = "time_way" in sym
if sync:    # the reads of CYCCNT, and the end of the loop over the iterations
    rd = find("time_way", r"ldr\.w r\d+, \[r9, #4\]"); starts = rd[0], rd[3]
    loop = find("time_way", r"cmp\.w sl, #20$")[0]
else:
    rd = find("run_case", r"ldr\.w \w+, \[sl, #4\]") + find("run_region", r"ldr r\d, \[r4, #4\]"); starts = rd[::2]
assert len(rd) == (5 if sync else 6)
u = Uc(UC_ARCH_ARM, UC_MODE_THUMB | UC_MODE_MCLASS); u.ctl_set_cpu_model(UC_CPU_ARM_CORTEX_M7)
for base, size in ((0, 1 << 18), (0x20000000, 1 << 18), (0x20200000, 5 << 18), (0x30000000, 1 << 24), (0x40000000, 1 << 24), (0x80000000, 1 << 26), (0xE0000000, 1 << 20)):
    u.mem_map(base, size)
for i in range(struct.unpack_from("<H", elf, 44)[0]):
    t, off, va, pa, n = struct.unpack_from("<5I", elf, struct.unpack_from("<I", elf, 28)[0] + 32 * i)
    if t == 1 and n:
        u.mem_write(pa, elf[off:off + n]); u.mem_write(va, elf[off:off + n])
def put(a, v): u.mem_write(a, struct.pack("<I", v))
def get(a): return struct.unpack("<I", u.mem_read(a, 4))[0]
put(0xE000ED80, 0xF01FE019); put(0xE000ED14, 0x30000)   # CCSIDR: 256 sets, 4 ways; CCR: caches on
def ret(v):
    u.reg_write(UC_ARM_REG_R0, v); u.reg_write(UC_ARM_REG_R1, 0); u.reg_write(UC_ARM_REG_PC, u.reg_read(UC_ARM_REG_LR))
def text(a):
    return bytes(u.mem_read(a, 64)).split(b"\0")[0].decode()
name, done, blocks, now, spans = "", set(), {}, 0, []
def show(n, s): print(n, *s)
def printk(*_):
    global name, spans
    f, r1, r2 = text(u.reg_read(UC_ARM_REG_R0)), u.reg_read(UC_ARM_REG_R1), u.reg_read(UC_ARM_REG_R2)
    if f.startswith("SYNC-BENCH case="): name = text(r1)
    if f.startswith("MEM case="):        # printed after its passes, flush-dirty first
        show(f"{text(r1)}-{text(r2)}-{u.reg_read(UC_ARM_REG_R3)}", spans.pop(0)); done.clear()
    ret(0)
def stub(f, g):
    if f in sym: u.hook_add(UC_HOOK_CODE, g, begin=sym[f], end=sym[f])
stub("printk", printk); stub("z_impl_k_uptime_ticks", lambda *_: ret(500000)); stub("crc32_ieee", lambda *_: ret(0))
for f in ("CLOCK_GetFreq", "CLOCK_GetRootClockFreq"): stub(f, lambda *_: ret(996000000))
def one_pass(*_):                        # a warm-up and one timed pass are enough
    if u.reg_read(UC_ARM_REG_R10) == 1: u.reg_write(UC_ARM_REG_R10, 20)
if sync: u.hook_add(UC_HOOK_CODE, one_pass, begin=loop, end=loop)
def tick(*_):
    global now
    now += 1000; put(0xE0001004, now)
u.hook_add(UC_HOOK_MEM_READ, tick, begin=0xE0001004, end=0xE0001007)
def block(_, a, n, __): blocks[a, n] = blocks.get((a, n), 0) + 1
stepping = False
for a in rd: u.hook_add(UC_HOOK_CODE, lambda *_: stepping or u.emu_stop(), begin=a, end=a)
u.reg_write(UC_ARM_REG_SP, 0x83F00000); u.reg_write(UC_ARM_REG_LR, 0x3FF01)
pc, hook, op = sym["main"], None, 0
while True:
    u.emu_start(pc | 1, 0x3FF00)
    pc = u.reg_read(UC_ARM_REG_PC)
    if pc == 0x3FF00: break
    if hook:                             # a span ends before this read
        s, code = [0] * 7, set()
        for (a, n), c in blocks.items():
            for i in range(a, min(a + n, pc) if a <= pc < a + n else a + n, 2):
                if i in ins: s = [x + c * y for x, y in zip(s, ins[i])]; code.add(i >> 5)
        s.append(len(code)); u.hook_del(hook); hook = None; blocks.clear()
        if sync: show(f"{name} op={op}{'+' if start == rd[3] else ''}", s)
        else: spans.append(s)
    start, stepping = pc, True
    u.emu_start(pc | 1, 0xFFFFFFFF, count=1)
    pc, stepping = u.reg_read(UC_ARM_REG_PC), False
    if start in starts and (u.reg_read(UC_ARM_REG_R10) == 0 if sync else start not in done):
        done.add(start); op = u.reg_read(UC_ARM_REG_R7); u.ctl_flush_tb(); hook = u.hook_add(UC_HOOK_BLOCK, block)
```
