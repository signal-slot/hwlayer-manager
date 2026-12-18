# Board-vs-fake join of the reTerminal CM4 generated sweep frames (host, 2026-12-18)

This directory already carried the four per-frame joins; this file is the record
of what they are, how they were made, and what a 2026-12-18 host re-run of the
same pipeline produces on another machine. No join file was changed.

For every generated sweep frame the fake (host) model's predicted class is set
next to the class the board showed. The board side is the committed
`run-plain/*/result.txt` and `run-comp/*/result.txt` of this directory,
observed (reterminal, 2026-12-17), i.e. the runs of
[`../liftoff-board-sweep-reterminal-2026-12-16.md`](../liftoff-board-sweep-reterminal-2026-12-16.md);
its §6 already compares with the fake model per family, these files are per
frame. Like the page and the baseline this is portability evidence: **no M1,
M2 or M3 claim and no timing claim.**

Tags: **observed (reterminal, 2026-12-17)** for board data; **observed host
(2026-12-18)** for the host steps of this file; *read from source* names the
file read; *inferred* is an own conclusion, not run.

## The board class is the raw `real` class

The board column of every join is the raw `class=` of `result.txt`, not a
re-bucketed one. A frame whose libliftoff `apply` reached the run's bound shows
here as `advise-more-planes` or `liftoff-more-planes`; the board run's bound was
**50 ms per frame** (`--timeout-ns 50000000`, page §1), not the 1 s the fake
prediction uses, and 514 (plain) / 594 (comp) frames reached it (page §4.2,
observed (reterminal, 2026-12-17)). **The two sides are therefore cut off at
different bounds**: a join row `predicted both-accept / board
advise-more-planes` says the board's search was stopped at 50 ms, not that the
board disagrees with the model. Read the joins together with page §4.2.

## Files

| file | board run | fake model setting | frames joined | frames with a prediction | coarse group differs |
|---|---|---|---|---|---|
| `vs-fake-full-plain.md` | plain | `full` | 852 | 852 | 410 |
| `vs-fake-structural-plain.md` | plain | `structural` | 852 | 852 | 390 |
| `vs-fake-full-comp.md` | comp | `full` | 852 | 852 | 410 |
| `vs-fake-structural-comp.md` | comp | `structural` | 852 | 852 | 390 |

All 852 board frames of each pass have a prediction: there is no
`no-prediction` row in any of the four files, so the predictions cover exactly
the frames the board ran (observed host 2026-12-18, reading the four files).
The four files are the verbatim output of `scripts/liftoff-sweep-vs-fake.py`
with `--max-rows 40`; its README
(`scripts/liftoff-sweep-vs-fake-README.md`) explains the coarse groups.

**File names.** These four are `vs-fake-<model>-<pass>.md`. The NanoPC-T6,
rpi4 and rpi5 joins use the reverse word order
(`vs-fake-<pass>-<model>.md`). They were left as they are: the board page's raw
file list and its §6 link them by these names, and this item does not edit the
page. The comparison item (`sweep-comparison`) may want to note the difference.

## How the four files were made (read from source)

Read from the board page §1, §6 and `session.sh` of this directory; the host
session ran on 2026-12-17 and its prediction outputs were not kept.

1. Builds: `build-liftoff.sh` (libliftoff `c4226a7` on the fake libdrm 2.4.124,
   the fake driver) and `cargo build --release` in `tools/liftoff-crosscheck`.
2. Generation: `liftoff-crosscheck sweep topologies/bcm2711-reterminal.xcheck
   --driver <fake driver> --out $TMPDIR/sweep --frame-budget-ms 1000`, seed and
   samples at their defaults; `sweep` writes the 22 chunk files before its
   comparison and was stopped once they were written (`session.sh` step 2).
3. plain inputs: the chunk files copied unchanged. comp inputs: the same files
   with one line `liftoff-composition-layer on` right after `origin`, made with
   the `awk` one-liner of `session.sh` step 2. **No `liftoff-modeset`**: both
   CRTCs were active on the board (page §1, §2).
4. Predictions: `liftoff-crosscheck run <chunk> --driver <fake driver>
   --frame-budget-ms 1000` per chunk file, four `run` processes in parallel for
   the small chunks and one at a time for the `zperm` chunks (page §6).
5. Joins: `python3 -I scripts/liftoff-sweep-vs-fake.py --model <setting>
   --max-rows 40 --predicted <the pass's run outputs> --board
   run-<pass>/*/result.txt`.

## Verification on this host (observed host 2026-12-18)

Repository commit `3c3352193cc7` (the workspace tip this item started from).
Host: 8-core x86-64, ~11 GB of memory, no device. Nothing below touched a
board, and no address, host name or serial path enters any file.

**a. The generator reproduces the recorded chunks.**
`sha256sum -c` of the 22 regenerated `bcm2711-reterminal` chunk files against
the table of [`../liftoff-sweep-baseline-bcm-2026-12-16.md`](../liftoff-sweep-baseline-bcm-2026-12-16.md)
§3.3: **22 of 22 OK**, `grep -c '^frame '` 852 in total (fill 16, zperm 500,
fmt 64, scale 12, tie 12, alpha0 48, rand 200), the per-family counts of page
§1. The baseline's §1 states the chunk files do not depend on the driver, and
this run confirms it: the regeneration used `--driver /bin/false`, because only
the files were needed and `sweep` needs a driver to start. `sweep` then exited
non-zero in its comparison phase, after all 22 files were on disk — the
comparison output was not used; the hashes still match a table made with the
fake driver.

**b. The comp copies.** The board run recorded **no sha256 for the comp
copies** (only the plain chunk hashes, page §1; the rpi4 and NanoPC-T6
directories are the ones that keep a `sha256-comp.txt`), so there is no record
for the comp side to match against — the match count for comp is **0 recorded
hashes**, and the comp inputs were verified structurally instead: 22 files,
each with exactly one `liftoff-composition-layer on` line, and removing that
line makes each file byte-identical to its plain counterpart (frame lines
included), so the comp predictions are for exactly the frames the board ran.
The hashes of the copies regenerated here, for a later re-run to compare
against:

| chunk | sha256 (comp copy, observed host 2026-12-18) |
|---|---|
| `alpha0.00.xcheck` | `ab3bad4ba0b2ecea7ca75cf0e9d2b4b367ae7f6da2d2a78dee841a7d328349a1` |
| `fill.00.xcheck` | `72f799daae1f8b3d0ec9ce123416dd89934aaab13ac91b10878ef989623d0f56` |
| `fmt.00.xcheck` | `16bb226010aeeef2b070fc1bb357695862e5ac00a713e3d32bab3edfea87ddc2` |
| `rand.00.xcheck` | `505f049571aa40a3a8bdeaf42ed11421d3d480c2935f7e1a400285c162838b0b` |
| `rand.01.xcheck` | `2a786d842103704c4ebda41ca6144fb1f8b7f2f1d2408748a2cd644c2da7d6d8` |
| `rand.02.xcheck` | `cb5da3052f9d319accf20798aca04b5b587787a668a730e8229ac40afc0a4e35` |
| `rand.03.xcheck` | `bbb65ab02b7b7f4dfe74f71b6c25633f30d96c6e560d1562db4f73ee50035b1f` |
| `rand.04.xcheck` | `70a17f17c37832f7ff9452725f5e56a887718430c6636c37b8f7c5ad75c4f4f1` |
| `rand.05.xcheck` | `a208635b77ab43d9641b1017b419fff6220b5d7979838be33f2de96b3a274bcc` |
| `rand.06.xcheck` | `dbd6eced188fbd6e0cbc97c51c8b3978551769607cdc8f21e2e5e653b1314524` |
| `rand.07.xcheck` | `00ca142c922ef305f57c57d2379d2d329db21603653084abced4b9d5d9549392` |
| `rand.08.xcheck` | `c998af021323140a866ec94dba4776a2e29673f8094f62494e7c17b4240fa173` |
| `rand.09.xcheck` | `f0e66d50cb4994ab31586e88d14c87b4b47be176f22776c4551f4c43598846d1` |
| `rand.10.xcheck` | `54905319c9bfdfd02855025a41ff36b73dc8369a26efb4bf381d109dd5c84c08` |
| `rand.11.xcheck` | `546f5378c23ae1bbcdc33af99fa50324d491bc472015ad4c9e387cb84df84f80` |
| `rand.12.xcheck` | `537defcb9d0d7f171e30c90bd32fdb51c49a8211423be37a70e165b116701eb0` |
| `rand.13.xcheck` | `56d7967bf6595c97dd5aa51715bfa1e8b8cfa523724e3dc5ef9d4cfe9d9ca50a` |
| `rand.14.xcheck` | `a8f210cb609890e12bbc9b36bfaf7bb30e3c7e2bf97af7662f7a7fa69250a92e` |
| `scale.00.xcheck` | `84a90b11fc4d5a9fe74f16f3cbce622e3911e810217a1d9bc2a7294ed0c97816` |
| `tie.00.xcheck` | `e7bb0d505377f73e0b4070dc0b1c9266d4d41e206b140acbcab2d8e7439d911f` |
| `zperm.00.xcheck` | `7e0a247d93c382442316172df86a5bc99e60df4c86e69327d353f0299fa24232` |
| `zperm.01.xcheck` | `28b674963d20c154cb9f07f854e67bd34261243c7edaf6af8c8f6853adf55bf0` |

**c. The board side of the committed joins is the board's own data.** Summing
the board columns of each committed file over all predicted rows gives, plain:
`advise-more-planes` 478, `liftoff-more-planes` 35, `same-split` 123,
`not-compared(advise-skipped)` 53, `not-compared(liftoff-skipped)` 163, total
852; comp: 434, 141, 61, 53, 163, total 852. Those are exactly the §4.1 class
counts of the page (observed (reterminal, 2026-12-17)), and the two passes
differ, so each join is joined with its own pass (observed host 2026-12-18).

**d. The committed joins were not byte-reproduced here.** Re-running the whole
pipeline on this host (regenerate, comp copies, 44 `run` outputs — 22 chunks ×
2 passes, all exit 0 — and the four joins) gives the same 852/852 join, but a
different predicted class split, because the 1000 ms budget is wall clock on
the host (baseline §7; the rpi4 join's README records the same effect):

| join | predicted `not-compared(timeout:liftoff)`, committed (2026-12-17 host) | same, this host (2026-12-18) | group differs, committed | group differs, this host |
|---|---|---|---|---|
| plain, `full` | 354 | 506 | 410 | 507 |
| plain, `structural` | 360 | 548 | 390 | 502 |
| comp, `full` | 354 | 496 | 410 | 496 |
| comp, `structural` | 360 | 503 | 390 | 463 |

The difference is confined to the timeout cells: `fmt` (64 `both-accept`),
`scale` (12) and `tie` (12) come out the same on both hosts in all four joins,
and every predicted class that moved between the two hosts is a move into or
out of `not-compared(timeout:liftoff)`. This host is slower under the bound than
the 2026-12-17 host. Three repeats of `run` on one unchanged 18-frame chunk
differed on 0 and 1 of its 36 `(model, frame)` entries, so the bound is only
marginal for a few frames per chunk. Most of the plain/comp gap above is
therefore host speed and load under the bound rather than per-frame noise, but
how much of it is the composition opt-in itself was not separated (observed host
2026-12-18). **The committed files stand as the record of the 2026-12-17 run;
they were not replaced.**

**e. One thing the re-run could not settle.** In the committed files the
predicted class totals per family are *identical* between the plain and the comp
join, in both model settings (`full`: alpha0 41/2/5, fill 14/2, fmt 64, rand
22/68/110, scale 12, tie 12, zperm 241/20/239; `structural`: alpha0 45/0/3,
fill 12/2/2, fmt 64, rand 22/2/38/138, scale 12, tie 12, zperm 231/52/217 —
read from the four files). On this host the `liftoff-composition-layer on`
opt-in moves 88 of 852 predicted classes with `full` and 89 with `structural`,
every one of them a move into or out of a timeout cell (observed host
2026-12-18). So either the 2026-12-17 host's timing left no frame near the
bound differently between the two passes, or the comp joins were produced from
the plain prediction inputs. **This was not checked and cannot be settled from
the committed files**; the board side of the comp joins is correct (item c), so
only the predicted side is in question. Left to the planner.

## Predicted per-family totals of the committed joins (read from the four files)

`T` = `not-compared(timeout:liftoff)`.

| family | plain `full` | plain `structural` | comp `full` | comp `structural` |
|---|---|---|---|---|
| alpha0 | accept 41, reject 2, T 5 | accept 45, T 3 | accept 41, reject 2, T 5 | accept 45, T 3 |
| fill | accept 14, reject 2 | accept 12, reject 2, T 2 | accept 14, reject 2 | accept 12, reject 2, T 2 |
| fmt | accept 64 | accept 64 | accept 64 | accept 64 |
| rand | accept 22, reject 68, T 110 | accept 22, reject 2, liftoff-only 38, T 138 | accept 22, reject 68, T 110 | accept 22, reject 2, liftoff-only 38, T 138 |
| scale | reject 12 | liftoff-only 12 | reject 12 | liftoff-only 12 |
| tie | accept 12 | accept 12 | accept 12 | accept 12 |
| zperm | accept 241, reject 20, T 239 | accept 231, reject 52, T 217 | accept 241, reject 20, T 239 | accept 231, reject 52, T 217 |

The baseline's single `sweep` of the same 852 frames on 2026-12-16 predicted
(structural) accept 401, reject 61, liftoff-only 56, T 334 and (`full`) accept
399, reject 150, T 303 (baseline §4.3, observed host 2026-12-16); the 2026-12-17
per-chunk runs above differ exactly in the T column, as the baseline's §7 says.

## What the joins show (read from the four files; board observed (reterminal, 2026-12-17))

- **No matrix has a board refusal column.** The kernel refused no planner's
  final `TEST_ONLY` request in either pass (page §5: `advise_refusals` and
  `engine_refusals` `-` for every frame), so nothing on the board opposes a
  completed fake verdict. A predicted `both-reject` ends on the board as
  `advise-more-planes` (plain: alpha0 2, fill 2, zperm 20 with `full`, zperm 52
  with `structural`), as `liftoff-more-planes` in the comp pass, or in a harness
  `not-compared` cell.
- **`scale` (12 frames), the shape the baseline predicted.** `full` predicts
  `both-reject` and `structural` `liftoff-only`; the board shows
  `liftoff-more-planes` 12 in both passes: vc4 placed every scaled layer the
  Rust planners refuse on `scaling=none` planes (page §4.2, §5). Same reading as
  the rpi4 and NanoPC-T6 joins.
- **`fmt` (64 frames).** The fake accepts all 64 in both settings and both
  passes; the board compared only 18 (`same-split`) and left 46 `not-compared`
  (22 `advise-skipped`, 24 `liftoff-skipped`) — the buffer harness gaps L-2 of
  the page, visible here frame by frame.
- **`tie` (12 frames).** `both-accept` predicted, `same-split` 12 on the board
  in the plain pass; in the comp pass 8 of the 12 are `advise-more-planes`,
  i.e. cut off at the board's 50 ms bound.
- **Frames the fake could not compare are cut off on the board too.** Every
  `zperm` frame predicted `T` is `advise-more-planes` on the board in the plain
  joins (239 of 239 with `full`, 217 of 217 with `structural`, zero
  `same-split`); in the comp joins they split `advise-more-planes` 151 /
  `liftoff-more-planes` 88 (`full`) and 161 / 56 (`structural`). The board's
  bound is 50 ms against the fake's 1000 ms, and 514 / 594 board frames reached
  it (page §4.2), so these rows say where the board stopped, not that the board
  and the model agree.
- **`rand`.** Predicted `both-reject` frames (`full`: 68 in both passes) meet
  `liftoff-more-planes` 18 (plain) and 12 (comp) plus harness `not-compared`
  cells; predicted `liftoff-only` frames (`structural`: 38) meet
  `liftoff-more-planes` 18 (plain) and 12 (comp). The causes are the page's
  static `SCALING` / `TRANSFORM` blockers (§5), not re-checked here.

## Limits

- The predicted classes for frames near the 1 s bound depend on the host that
  ran them; the table above is the 2026-12-17 host, §d is 2026-12-18. The two
  differ only in the timeout cells.
- The board bound (50 ms) and the fake bound (1000 ms) are not the same
  question; see the section at the top. No timing claim is made.
- Predicted and board classes use two vocabularies and two oracles; the coarse
  groups of the script's README are what the diff rows use.
- The prediction outputs, the chunk files and the re-run joins of §d are working
  files under `$TMPDIR` and are not committed; generated `.xcheck` files must
  never be committed (`scripts/check-no-sweep-frames.sh`).