# STM32MP257F-DK libliftoff board run: draft rows for files other plans are changing

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-13. This file holds drafts, not results. **Update 2026-12-15:** the run has happened (`liftoff-board-stm32mp257f-dk-2026-12-15.md`: plain, modeset and modeset+comp runs, all `TEST_ONLY`); the `pending: board-stm32mp257f-dk` placeholders it answers are filled below with values copied from that page and tagged observed (stm32mp257f-dk, 2026-12-15). Placeholders it does not answer are left as they were. Until then this file said: **No board result is claimed, nothing is observed, and no timing is measured.** The first real-kernel libliftoff cross-check (`TEST_ONLY` only) on the STM32MP257F-DK (LTDC, DSI to an ADV7535 bridge) is plan item `board-run-stm32mp257-dk`; its report is `docs/liftoff-board-stm32mp257f-dk-2026-12-15.md`. The run is portability evidence outside M1-M3, counts toward no milestone, and is never an M1, M2 or M3 result.

The files below are being changed by other plans, so this item changes none of them: `docs/liftoff-board-comparison-*` and `docs/platform-capabilities.md` (plan 433), `docs/open-issues.md` (plan 435), and the WP5 evidence pages `docs/wp5-evidence.md`, `docs/wp5-evidence-index.md`, `docs/wp5-not-measured.md`. Each section quotes the current neighbouring row (read at commit `57676de0`, 2026-12-13) and gives the row or line to add. A later item applies them after the report exists and replaces every placeholder. The pattern is that of [`liftoff-board-pending-rows.md`](liftoff-board-pending-rows.md).

## Placeholders and tags

| Placeholder | Meaning | Filled by |
| --- | --- | --- |
| `pending: board-stm32mp257f-dk` | a value from the STM32MP257F-DK run (counts, class numbers, verdicts, run date, kernel, libliftoff pin, frame file name, frame count) | item `board-run-stm32mp257-dk` |
| `pending: expect-stm32mp257` | a predicted outcome read from source, from `docs/liftoff-board-expect-stm32mp257-source.md` | item `expect-stm32mp257` |
| `pending: probe-stm32mp257-dk` | the fresh probe, topology and frame file names (`topologies/stm32mp257f-dk.xcheck`, `frames/board/stm32mp257f-dk.xcheck`) | item `probe-stm32mp257-dk` |
| `pending: t6-compare` | a row that joins this board to the multi-board comparison, after plan 433's comparison lands | plan 433's t6-compare item, then a later comparison item |
| `not measured` | every timing in this file, until the dated report gives it | item `board-run-stm32mp257-dk` |

Evidence tags keep the repository's wording: `observed <date>` (a board run, the date of the report that records it), `observed host`, `read from source`, `inferred`, `not measured`, `host only`. A figure from one board is never used for another, and a host figure is never compared with a board figure without saying so. Once filled, a board value carries `observed (stm32mp257f-dk, <date>)` as the comparison pages write it. Nothing on this board is claimed for a picture: the KVM capture has failed in every attempt (see `platform-capabilities.md`, STM32MP257), so a `TEST_ONLY` verdict says nothing about colours.

## Which item fills which placeholder

| Placeholder | Appears in sections | Item that fills it | When |
| --- | --- | --- | --- |
| Report file name and run date | all | `board-run-stm32mp257-dk` | after the run |
| Kernel string, driver `stm` version, libliftoff pin, libdrm | comparison, platform-capabilities | `board-run-stm32mp257-dk` | after the run |
| Frame file and frame count | comparison, evidence index | `probe-stm32mp257-dk` (file), `board-run-stm32mp257-dk` (count) | after the probe, then the run |
| Class counts (`same-split`, `liftoff-more-planes`, `not-compared`) | comparison, open-issues | `board-run-stm32mp257-dk` | after the run |
| Kernel refusals of a Rust planner's request | comparison, platform-capabilities | `board-run-stm32mp257-dk` | after the run |
| Prediction held for N of M rows | comparison | `board-run-stm32mp257-dk`, against `expect-stm32mp257` | after the run |
| Downscale refused / upscale accepted on a plane, as `TEST_ONLY` answered it | platform-capabilities | `board-run-stm32mp257-dk` | after the run |
| Planner and libliftoff wall time per frame | comparison, evidence pages, not-measured | `board-run-stm32mp257-dk` (dated) | after the run; `not measured` until then |
| Row joining the multi-board table | comparison | `pending: t6-compare` | after plan 433's t6-compare lands |

Input of the plan: `wp5-04-crosscheck-plan.md` §5 items 2 (board frame list), 3 (`TEST_ONLY` verdicts) and 4 (libliftoff timing on a board). Item 1 of that section (zpos writability) is answered only if the report says so.

## docs/liftoff-board-comparison-*

Format: a comparison note per board, `docs/liftoff-board-comparison-<board>-<date>.md`, with sections "1. Kernel and driver per board", "2. Class counts per board", "3. Disagreements", "4. Timings side by side", "5. What this note does not claim", "6. Draft row for docs/platform-capabilities.md" (read: `liftoff-board-comparison-2026-12-03.md` and `liftoff-board-comparison-bcm2711-2026-12-08.md` at `57676de0`). Plan 433's NanoPC-T6 comparison (`pending: t6-compare`) is not on main yet, so this board is added to a new note or to that one, whichever plan 433 leaves; this item does not choose the file name.

Current neighbouring row (section 1 of the 2026-12-08 note, the "Tag" row):

```markdown
| Tag | observed (rpi4, 2026-12-08) | observed (rpi5, 2026-11-29) and (rpi5, 2026-12-03) | observed (verdin-imx95, 2026-12-03) |
```

Draft, a new column in section 1, section 2 and section 4 (one cell per row; the cells below are for the first two tables):

```markdown
| Run date | 2026-12-15 (host UTC; the board clock read 2026-12-11) observed (stm32mp257f-dk, 2026-12-15) |
| Kernel | `6.6.129` observed (stm32mp257f-dk, 2026-12-15) (the earlier probes record 6.6.129; not read again by this item) |
| KMS driver, node | `stm` 1.0.0 observed (stm32mp257f-dk, 2026-12-15), `/dev/dri/card0` (`driver.err`) observed (stm32mp257f-dk, 2026-12-15) |
| Frame file | `stm32mp257f-dk.xcheck`, 35 observed (stm32mp257f-dk, 2026-12-15) frames (name from pending: probe-stm32mp257-dk) |
| `real` options | `profile=Generic`, per-plane `scaling=34=up:0xffffffff/down:0x10000,42=up:0xffffffff/down:0x10000,49=none`, `--iterations 100`; `liftoff-modeset on` for the modeset runs, plus `liftoff-composition-layer on` for the modeset+comp run observed (stm32mp257f-dk, 2026-12-15) |
| Planes offered to `real` | `device-planes: 34,42,49`, `device-outputs: 41` observed (stm32mp257f-dk, 2026-12-15) (the earlier probe lists 3 planes on one CRTC, no cursor plane) |
| Tag | observed (stm32mp257f-dk, 2026-12-15) |
```

Current neighbouring row (section 2, "Final libliftoff verdict"):

```markdown
| Final libliftoff verdict | `accept` on all compared frames | `accept` on all 34 compared frames | `accept` on all 33 compared frames |
```

Draft:

```markdown
| Frames | 35 observed (stm32mp257f-dk, 2026-12-15) |
| `same-split` | 0 in all three runs observed (stm32mp257f-dk, 2026-12-15) |
| `liftoff-more-planes` | 0 in all three runs; `advise-more-planes` is 34 in the modeset and modeset+comp runs and 0 in the plain run observed (stm32mp257f-dk, 2026-12-15) |
| `not-compared(liftoff-skipped)` | plain: 35 (34 `skipped:crtc-inactive`, frame 29 `skipped:unsupported-format`); modeset and modeset+comp: 1 (frame 29) observed (stm32mp257f-dk, 2026-12-15) |
| Kernel refusal of a Rust planner's request | only `combo-nv12-upscale-2x` (frame 28): 4 `EINVAL` for `advise`, 2 for the engine, the same in all runs and on 2026-12-13 observed (stm32mp257f-dk, 2026-12-15) |
| Final libliftoff verdict | plain: none asked (all `skipped`); modeset and modeset+comp: `accept` on all 34 asked frames, 32 with `placed=0/n`, frames 9 and 20 `placed=1/2` observed (stm32mp257f-dk, 2026-12-15) |
```

Section 3 (disagreements) gets rows triaged as the report triages them, each against the predictions page: `| <frame> | <what differs> | STM32MP257F-DK | <triage as written in the report> | observed (stm32mp257f-dk, 2026-12-15); prediction pending: expect-stm32mp257 |`. Section 3 has a "Prediction vs run" row for the Pi 4; the same row here reads: `The prediction (written before the run) held for 35 of 35 libliftoff-column rows and the class column of the modeset run (`liftoff-board-expect-stm32mp257-modeset-source.md`), observed (stm32mp257f-dk, 2026-12-15)`.

Section 4, timings (every cell `not measured` until the report gives a dated figure, with the CPU governor and the build profile the report states):

```markdown
| `advise` median, 1-7 layers | `advise` 436.8-2275.2 µs per frame in the modeset run, 2026-12-15 (median over frames 455.8 µs; governor `schedutil`, release build, 100 iterations, `TEST_ONLY` calls included); not split by layer count in this file; observed (stm32mp257f-dk, 2026-12-15) |
| `Engine::plan+validate` median, 1-7 layers | engine 5.0-899.5 µs per frame in the modeset run, 2026-12-15 (same conditions; 24 frames accepted, 10 refused); observed (stm32mp257f-dk, 2026-12-15) |
| libliftoff `apply`, per layer count | modeset run median 51.4 µs over the 34 asked frames (37.4-1280.5 µs), modeset+comp 742.8 µs (706.5-2361.3 µs), 2026-12-15; not split by layer count in this file; observed (stm32mp257f-dk, 2026-12-15); plain run: not measured (skipped) |
| libliftoff last `TEST_ONLY` alone | modeset run median 631.7 µs (524.9-737.8 µs), modeset+comp 529.3 µs (510.1-1877.3 µs), 2026-12-15; observed (stm32mp257f-dk, 2026-12-15); plain run: not measured (skipped) |
```

The "no cross-board speed statement is made" rule of the 2026-12-08 note stays. Section 5 gains: no picture was checked (capture not attempted in the 2026-12-15 run; no picture claim); `TEST_ONLY` is not a milestone test; one board, one kernel, one boot.

## docs/platform-capabilities.md

Format: per platform, sections `observed`, `unsupported combinations`, `read from source`, `inferred`, `not measured`; tables `| Item | Finding | Basis |`. Tags are kept as they are: a `TEST_ONLY` answer from the run is **observed**; the LTDC rules in `ltdc.c` stay **read from source**; any line that goes beyond the frames run stays **inferred**.

Current neighbouring row (STM32MP257, observed, the scaling row from the 2026-11-27 harness run):

```markdown
| Scaling, harness run | No KMS scaling property. At 2x, `TEST_ONLY` accepted upscale and rejected downscale (all 6 candidates). 2x was the only factor in the harness run, and `TEST_ONLY` the only check | observed 2026-11-27 |
```

Draft: add rows after the "Scaling, later measurement" row, only from the report:

```markdown
| `TEST_ONLY` cross-check against libliftoff (35 frames) | `scripts/liftoff-board-run.sh` on the STM32MP257F-DK, kernel `6.6.129`, `card0` = `stm`, libliftoff pin `c4226a7`: `same-split` 0, `liftoff-more-planes` 0 (`advise-more-planes` 34 with `liftoff-modeset on`), `not-compared` 35 plain, 1 with `liftoff-modeset on`. Kernel refusals of a request sent by `advise` or `Engine`: only frame 28 (`combo-nv12-upscale-2x`), 4 `EINVAL` for `advise` and 2 for the engine. libliftoff's final verdict: `accept` on 34 frames with `liftoff-modeset on`, `skipped` on every asked frame without it. Picture: not measured (no capture). Portability evidence outside M1-M3, counts toward no milestone | observed (stm32mp257f-dk, 2026-12-15) (`docs/liftoff-board-stm32mp257f-dk-2026-12-15.md`) |
| Scaled layers in a libliftoff `TEST_ONLY` commit | Which plane libliftoff put a 2x up- or downscaled layer on and whether the kernel accepted it: libliftoff put no scaled layer on a plane: the scaled frames (22, 23, 28) have `opaque` layers, which fail libliftoff's blend rule, so it answered `accept placed=0/2` and the kernel was not asked about their scaling by libliftoff; the kernel's scaling answer comes only from the Rust planners (frame 28 `EINVAL`) (prediction: pending: expect-stm32mp257) | observed (stm32mp257f-dk, 2026-12-15) (libliftoff scaling not asked) |
| Planner and libliftoff wall time on this board | the report gives dated figures (2026-12-15, governor `schedutil` not pinned, 35 frames, 100 iterations): see the section 4 rows above. No advantage is claimed | observed (stm32mp257f-dk, 2026-12-15) |
```

Current neighbouring text (STM32MP257, inferred):

```markdown
- `TEST_ONLY` covers the scaling rules (in `atomic_check`). The rotation buffer-size and 1366 checks are in `ltdc_plane_update`, past `TEST_ONLY`, so `TEST_ONLY` can pass and the commit then leave the display stopped. Not run on the board. inferred
```

Draft: keep the line; if the report shows a frame with a rotated primary or a layer that exercises the `ltdc_plane_update` checks, add `The cross-check sent no commit, only TEST_ONLY, so the post-TEST_ONLY failure path was not exercised (observed (stm32mp257f-dk, 2026-12-15): only `TEST_ONLY` was sent). inferred`. No existing `observed 2026-11-27` or `2026-11-28` row changes. The ADV7535 route (DSI to HDMI) is not a new finding of this run unless the probe records one (pending: probe-stm32mp257-dk). Add to the "Sources" list only `liftoff-board-expect-stm32mp257-source.md`, once merged (pending: expect-stm32mp257).

## docs/open-issues.md

Format: tables with columns `ID | Issue | Evidence | What would close it`. Row ids stay.

Current rows (WP5-04, WP5-06, X-04 and X-07 on `57676de0`; WP5-04 and WP5-06 still carry their 2026-11-28 wording, so plans 433 and 435 may have changed them by the time this is applied; re-read before applying):

```markdown
| WP5-04 | No cross-check of the planner against libliftoff on a shared topology; the observed i.MX95 topology (M1 WP0) is the natural input (W5-05, W5-06) | same, sections 4, 6 | Dev-only test harness over capability dumps; compare accepted frames |
```

Draft, appended to the Issue cell of whatever the row says at apply time:

```markdown
STM32MP257F-DK (LTDC): host run only (recorded topology `stm32mp257.xcheck`, observed host) until the board report exists; the board `TEST_ONLY` run: `accept` on 34 of 35 frames with `liftoff-modeset on`, observed (stm32mp257f-dk, 2026-12-15) ([`liftoff-board-stm32mp257f-dk-2026-12-15.md`](liftoff-board-stm32mp257f-dk-2026-12-15.md)). Counts toward no milestone
```

Current row (WP5-06):

```markdown
| WP5-06 | The SoW §4.1 justification for not reusing libliftoff is a desk argument, with no measurement of either planner on hardware (W5-08). No measured advantage is claimed | same, section 7 | Benchmarks from the M1 board runs plus the cross-check in WP5-04 |
```

Draft, appended to the Issue cell:

```markdown
A first timing of libliftoff and `advise` on the STM32MP257F-DK is planned in the board run: first dated timing: observed (stm32mp257f-dk, 2026-12-15), `apply` median 51.4 µs and last `TEST_ONLY` median 631.7 µs with `liftoff-modeset on`, `advise` median over frames 455.8 µs. No measured advantage is claimed, and one timing on one board is not a benchmark package
```

Current row (X-04), the sentence to extend:

```markdown
… the rest of X-04 is unchanged (i.MX95 M1 figures, M2 comparison, AM62P M3 regression) …
```

Draft: add after the report exists: `; plane-assignment wall time per frame on the STM32MP257F-DK: `advise` median over frames 455.8 µs, libliftoff `apply` median 51.4 µs (modeset run), observed (stm32mp257f-dk, 2026-12-15) (TEST_ONLY wall time, outside M1-M3)`.

Current row (X-07, the STM32MP257F-DK status, which ends its list of runs with the OK3572-C sentence):

```markdown
… Board-regression run on the STM32MP257F-DK, observed 2026-12-11 at `73af7b2` ([`docs/board-regression-stm32mp257f-dk-2026-12-11.md`](board-regression-stm32mp257f-dk-2026-12-11.md)): the KVM capture failed for the eighth time (HTTP 404), so the run used capture none and every row is NOT-RUN (log and trace PASS, picture NOT-RUN). …
```

Draft, one sentence after the 2026-12-12 A4 repeat text:

```markdown
libliftoff `TEST_ONLY` cross-check on the STM32MP257F-DK, observed (stm32mp257f-dk, 2026-12-15) ([`docs/liftoff-board-stm32mp257f-dk-2026-12-15.md`](liftoff-board-stm32mp257f-dk-2026-12-15.md)): libliftoff accepted 34 of 35 frames with `liftoff-modeset on` (the 35th is `skipped:unsupported-format`); no picture; portability evidence only. The run changed no display setting beyond the display-guard stop and restore (`restore: ok`, `run: ok`, guard `restore exit 0`)
```

Other rows that mention the cross-check (WP5-03, WP5-09, X-02): no change drafted. X-02 stays: a `TEST_ONLY` run is not one of the SoW §10 hardware tests.

## docs/wp5-evidence.md

Format: milestone tables `| # | Evidence the SoW asks for | What exists | Status |` and WP tables `| Deliverable | What exists | Status |`. Its rules: a board result only after the recording document exists, with its date; host results stay **host only**; one board's figure is not used for another; **not measured** instead of an estimate.

Current row (WP5, benchmark, board):

```markdown
| Benchmark evidence, board | Harness figures in [`m1-imx95-report.md`](m1-imx95-report.md) "Condition 7 fields" (2026-11-27). Plane assignment time on a board, M7 frame interval, M7 submit-to-latch, CPU and memory on the M7, display bandwidth and power: not measured ([`wp5-evidence-plan.md`](wp5-evidence-plan.md) §3) | observed 2026-11-27 (Linux harness only); the rest not measured |
```

Draft: append to "What exists" (the Raspberry Pi 4 and 5 and the other boards' reports are added by their own items, not here):

```markdown
Planner and libliftoff `TEST_ONLY` cross-check on the STM32MP257F-DK: [`liftoff-board-stm32mp257f-dk-2026-12-15.md`](liftoff-board-stm32mp257f-dk-2026-12-15.md) (observed (stm32mp257f-dk, 2026-12-15)). Plane assignment wall time per frame: not measured. Portability evidence outside M1-M3
```

Status stays `observed 2026-11-27 (Linux harness only); the rest not measured` unless the report gives a dated timing: then add `; observed (stm32mp257f-dk, 2026-12-15) (TEST_ONLY wall time, not a benchmark package)`. No change to the M1, M2 or M3 rows.

## docs/wp5-evidence-index.md

Format of the open-issues table: `id | deliverable | doc(s) on the tip | kind of evidence | date | still open | pending`.

Current rows (WP5-04, WP5-06, S-5):

```markdown
| WP5-04 | Cross-check of the planner against libliftoff | [`libliftoff-crosscheck.md`](libliftoff-crosscheck.md); [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md); `tools/liftoff-crosscheck/` | observed host (libliftoff `c4226a7` against a fake libdrm; inputs are the recorded 2026-11-28 probe dump and synthetic topologies) | 2026-11-28 | Not run on board data; not in CI; counts toward no milestone; no rerun on the current tip recorded | rerun record; cross-check plan on board data (names not fixed) |
| WP5-06 | SoW §4.1 justification for not reusing libliftoff | [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md); [`wp5-proposal.md`](wp5-proposal.md); [`host-metrics.md`](host-metrics.md) | observed host (cross-check counts, e.g. the step (f) table); read from source | 2026-11-28 | Still a desk argument; no measurement of either planner on hardware; every advantage is not measured | host timing record (name not fixed) |
| S-5 | Benchmark evidence | [`host-metrics.md`](host-metrics.md) (plane assignment time, host); [`m1-imx95-report.md`](m1-imx95-report.md) "Condition 7 fields"; [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md) | observed host (plan time, cross-check); observed on board (Linux harness figures only) | 2026-11-28 (host); 2026-11-27 (board harness) | Board plane assignment time, M7 figures, display bandwidth, power and any advantage over libliftoff: not measured. No benchmark package from a clean checkout | host timing record of `advise` (name not fixed) |
```

Draft for WP5-04, to be merged with whatever other boards' drafts add to the same cells: add `liftoff-board-stm32mp257f-dk-2026-12-15.md` to the doc list; add `observed (stm32mp257f-dk, 2026-12-15) TEST_ONLY answers for 35 frames (34 libliftoff answers with `liftoff-modeset on`), STM32MP257F-DK (LTDC)` to the kind; add the run date to the date column; "still open" keeps `counts toward no milestone` and gains `disagreements triaged only as the report says (`advise` and the engine agree on every frame where both accept; the libliftoff column differs by encoding, 32 frames `placed=0/n`)`.

Draft for WP5-06: add the report to the doc list; the kind gains `observed (stm32mp257f-dk, 2026-12-15) per-frame timing (100 iterations, `schedutil`), libliftoff only with `liftoff-modeset on``; "still open" keeps `every advantage is not measured` unless the report states a dated figure with frame count, origin label and governor.

Draft for S-5: append the report to the doc list and `; observed (stm32mp257f-dk, 2026-12-15) (TEST_ONLY timing, planner and libliftoff)` to the kind. Keep `not measured` for what the report does not time. Row S-2 gains `observed (stm32mp257f-dk, 2026-12-15) on board (TEST_ONLY verdicts vs the planners): 34 of 35 frames asked of libliftoff` and the report in its doc list.

## docs/wp5-not-measured.md

Format: `| # | Claim (the advantage, as argued) | Where it appears | Tag now | Measurement that would settle it | Owner |`.

Current rows (A5, A17):

```markdown
| A5 | Same answers as libliftoff on hardware (the advisory planner as a separate library) | `wp5-proposal.md` §4.1 | **not measured** (host cross-check: host only, 2026-11-28) | Per-frame comparison of `advise` and libliftoff against kernel `TEST_ONLY` verdicts on board frames; a difference counts as hardware only when a kernel answer exists | R-XC |
| A17 | Board plane-assignment time of the planner (M-5) | `wp5-evidence-plan.md`; `wp5-evidence.md` | **not measured** on a board (validate with the kernel: observed 2026-11-27, 135-142 µs median in the M1 report, planner share unknown) | Same planner timed alone on the board, with the host figure kept apart because the CPU differs | R-PKG, R-XC |
```

Draft: do not change the claim text. After the report, the Tag cell of A5 gains `; on the STM32MP257F-DK: observed (stm32mp257f-dk, 2026-12-15), the kernel accepted libliftoff's `TEST_ONLY` on 34 of 34 asked frames, and `advise` and the engine agree on every frame where both accept (one board, synthetic frames, no advantage claimed)`; A6 gains the same with the frame count and the input's origin label (`probe 2026-12-xx`, pending: probe-stm32mp257-dk). A17 gains `; STM32MP257F-DK: `advise` median over frames 455.8 µs (observed (stm32mp257f-dk, 2026-12-15), TEST_ONLY wall time)`. A1 and A2 (fewer commits, lower latency) stay `not measured`: a single board timing does not settle them.

## What this file does not do

- It edits none of the files named above, and `liftoff-board-pending-rows.md` is unchanged.
- It claims no result and no hardware observation. Every value from the run is a placeholder; every timing is `not measured`.
- It makes no M1, M2 or M3 claim. The Verdin AM62P and every other board are untouched, and no board address, host name or serial number appears here.
- It does not choose the file name of the multi-board comparison; that depends on plan 433.
