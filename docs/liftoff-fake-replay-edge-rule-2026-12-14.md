# Fake replays with the edge rule (RK3572, RK3588, BCM2711, BCM2712), 2026-12-14

> Note, 2026-12-21: the raw logs, captures and pictures, and the superseded or internal pages, that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Status: **host fake-device results only**. Portability evidence only; no M1, M2 or M3 claim, no hardware claim. Tags: **host-observed (host, 2026-12-14)** = a figure this page's replay printed; **read from source** = taken from the repository; **earlier replay** = a figure copied from the cited earlier report.

Raw files: `docs/liftoff-fake-replay-edge-rule-2026-12-14/` (`commands.sh` holds the exact commands; `control/`, `edge-accept/`, `calibration/`, `frames-edge-accept/`).

## 1. What was run

- Host replay (task machine, 2026-12-14), `liftoff-crosscheck run <frames> --driver <fake driver>`; release binary of the tip `3dcb3ceb` (edge rule, item lb-edge-rule). Driver built by `tools/liftoff-crosscheck/build-liftoff.sh`: libliftoff `c4226a7`, fake libdrm 2.4.124 (host-observed, 2026-12-14; the driver path is replaced by a placeholder in the raw outputs).
- Two replays per board file `frames/board/{ok3572-c-rk3572,nanopc-t6-rk3588,rpi4-bcm2711,rpi5-bcm2712}.xcheck`:
  - **control**: the committed file, unchanged. Its `profile generic` line has no `edge=` field, so the rule is `strict` (read from source: `notes/model-rules.md` R7a).
  - **edge-accept**: a copy in `frames-edge-accept/` whose only change is `profile generic` -> `profile generic edge=accept` (`sed`, see `commands.sh`). `frames/board/` was not edited, because the real board runs read the same files (the field does nothing there). Frame lines, topology and origin lines are identical to the control.
- The 35 frames and 70 result lines per board were produced in every run (host-observed, 2026-12-14).
- A caveat for reading the results: the `run` class compares the planner's `plan` (all layers placed, or a refusal) against libliftoff's all-layers reading on the fake model. These classes are not a board's classes (same caveat as §8 of `docs/liftoff-board-ok3572-c-2026-12-13.md`).

## 2. Class counts, control against edge-accept

Counts per model setting (`structural` and `full` give the same counts for the two frames that change; they differ among themselves only where noted). All host-observed, 2026-12-14.

| Board file | control, `structural` | control, `full` | edge-accept, `structural` | edge-accept, `full` |
| --- | --- | --- | --- | --- |
| RK3572 (OK3572-C) | accept 28 / reject 5 / core-only 2 | 28 / 5 / 2 | **30 / 5 / 0** | **30 / 5 / 0** |
| RK3588 (NanoPC-T6) | 27 / 6 / 2 | 27 / 6 / 2 | **29 / 6 / 0** | **29 / 6 / 0** |
| BCM2711 (Pi 4) | 28 / 2 / core-only 2 / liftoff-only 3 | 28 / 5 / 2 | **30 / 2 / 0 / 3** | **30 / 5 / 0** |
| BCM2712 (Pi 5) | 27 / 3 / 2 / liftoff-only 3 | 27 / 6 / 2 | **29 / 3 / 0 / 3** | **29 / 6 / 0** |

(accept = both-accept, reject = both-reject.) Total 35 frames per cell.

## 3. Frame by frame (all frames, both settings)

A `diff` of the result lines of control and edge-accept (origin text removed) shows, for every board, **exactly four changed result lines** (frames 25 and 26, x two settings) and nothing else. The same four lines also appear again in the divergence list at the foot of the control output and disappear from it in edge-accept. Every one of the other 33 frames has the same class, core planes and libliftoff planes in both replays (host-observed, 2026-12-14).

| Board | Frame | control (both settings) | edge-accept (both settings) |
| --- | --- | --- | --- |
| RK3572 | 25 `combo-off-screen` | core-only: core accept (plane 59), libliftoff reject (placed 1/2) | both-accept: core accept (59), libliftoff accept 2/2 on 59,77, 3 tests |
| RK3572 | 26 `combo-partly-off-screen` | core-only: core accept (59,149), libliftoff reject (placed 1/2) | both-accept: core (59,149), libliftoff 2/2 on 59,77, 3 tests |
| RK3588 | 25 | core-only: core accept (57), libliftoff reject (placed 1/2) | both-accept: core (57), libliftoff 2/2 on 69,75, 2 tests |
| RK3588 | 26 | core-only: core accept (57,63), libliftoff reject (placed 0/2) | both-accept: core (57,63), libliftoff 2/2 on 69,75, 2 tests |
| BCM2711 | 25 | core-only: core accept (89), libliftoff reject (placed 1/2) | both-accept: core (89), libliftoff 2/2 on 89,686, 3 tests |
| BCM2711 | 26 | core-only: core accept (89,125), libliftoff reject (placed 1/2) | both-accept: core (89,125), libliftoff 2/2 on 89,686, 3 tests |
| BCM2712 | 25 | core-only: core accept (83), libliftoff reject (placed 1/2) | both-accept: core (83), libliftoff 2/2 on 83,228, 3 tests |
| BCM2712 | 26 | core-only: core accept (83,107), libliftoff reject (placed 1/2) | both-accept: core (83,107), libliftoff 2/2 on 83,228, 3 tests |

Reading: before, libliftoff's request had the off-screen destination refused by the fake kernel (`destination outside the WxH output`), so the layer fell back to composition and the frame counted as `core-only`; with `edge=accept` the fake model accepts it as VOP2 and vc4/HVS did on the boards (read from source: `notes/model-rules.md` R7a, citing the reports below), so libliftoff places both layers directly with the core's planes unchanged. Accepting an invisible plane did not change which planes the core chose (host-observed, 2026-12-14).

## 4. Against the earlier replay of each board

| Board | Earlier replay cited | Control of today against it | Edge-accept against it |
| --- | --- | --- | --- |
| RK3572 | `docs/liftoff-board-ok3572-c-2026-12-13/fake-replay.txt` (§5.2 and §8 of `docs/liftoff-board-ok3572-c-2026-12-13.md`): 28 / 5 / 2, core-only = frames 25, 26 (earlier replay, 2026-12-13) | **Identical**: every result line equal; the only textual difference is the `file=` path (`diff` of the frame lines, host-observed 2026-12-14) | frames 25, 26 move from core-only to both-accept; the 33 others unchanged |
| RK3588 | NanoPC-T6 replay of 2026-12-13, 27 / 6 / 2 (earlier replay, quoted in §8 of the OK3572-C report; raw output not kept in `docs/liftoff-board-nanopc-t6-2026-12-13/`, its page says the replay was not rerun there) | Same counts 27 / 6 / 2 and the same two core-only frames (25, 26); no line-level comparison possible | 29 / 6 / 0 |
| BCM2711 | `frames/board/README.md`, fake-driver replay of 2026-12-08 (35 frames, 70 result lines, **7 divergences**; cited by §2 of `docs/liftoff-board-rpi4-2026-12-08.md`; no raw output kept) | Divergences today: structural 2 core-only + 3 liftoff-only, full 2 core-only = **7** (host-observed). Same total; per-frame comparison not possible | divergences 3 (the three liftoff-only, structural only) |
| BCM2712 | `docs/liftoff-board-rpi5-2026-11-29/host-fake-run.txt` (§5.2 of `docs/liftoff-board-rpi5-2026-11-29.md`): structural 27 / 3 / 2 core-only / 3 liftoff-only; full 27 / 6 / 2 (earlier replay, 2026-11-29) | **Identical**: every result line equal (`diff` after dropping the origin text, host-observed 2026-12-14) | frames 25, 26 move to both-accept (29 / 3 / 0 / 3 and 29 / 6 / 0); the three structural liftoff-only frames are unchanged |

The 2026-11-29 and 2026-12-13 reports said that the core-only frames 25 and 26 were fake-device artefacts of the missing edge rule (RPi5 §5.2 row 26, RPi4 §4 row 26, OK3572-C L-b). The replay confirms that the rule is sufficient for them on the host: setting `edge=accept` removes exactly those frames and nothing else. It confirms nothing about hardware beyond what those reports observed (RPi4 H4 2026-12-08, RPi5 2026-11-29, RK3588 R9 and RK3572 2026-12-13, each tagged observed in its own report).

Frame 25 is a wholly off-screen destination; its `edge=accept` verdict matches the VOP2 and vc4 observations and is **not** what `edge=clip` would give (clip refuses wholly-outside; read from source, R7a). Whether an invisible plane counts towards resource groups is inferred, not observed on any board (R7a). The BCM2711 and BCM2712 topologies in `topologies/` already carry `edge=accept`; the board frame files do not, which is why the frame files were copied here (see item notes).

## 5. Calibration rerun

`calibration/*.xcheck` run unmodified (no `edge=` field, so `strict`; all their layers lie inside the 640x480 output, read from `calibration/README.md`), eight files, 24 frames, host-observed 2026-12-14. Each result is compared with the `.expect` prediction (inferred, 2026-11-28) and, where one exists, with the earlier run of `docs/liftoff-crosscheck-rerun-2026-11-29.md`.

| File | Result today (structural / full) | Verdict |
| --- | --- | --- |
| all-planes | both-accept / both-accept, both frames | unchanged, as predicted |
| alpha-zero | all three frames both-accept in both settings | unchanged; inside the predicted `liftoff-only\|both-accept` range |
| format-absent | both-reject for `format-absent`, `modifier-absent`; control both-accept | unchanged, as predicted |
| more-layers | both-reject for `four-*`; `three-control` both-accept | unchanged, as predicted |
| scaled-group | `one-scaled` both-accept; `two-scaled`, `three-scaled` liftoff-only (structural) / both-reject (full) | unchanged: identical to the 2026-11-29 rerun row ("liftoff-only / both-reject"); the `.expect` allowed `knowledge-gap\|both-accept` for structural, so this is the already explained S7-10 pattern, not a change |
| zpos-disjoint-inverted | `disjoint-inverted` liftoff-only; `overlap-inverted` both-reject; control both-accept | unchanged, as predicted |
| zpos-programmable | `restack-needed` core-only; control both-accept | unchanged, as predicted |
| zpos-tie | all three both-accept | unchanged, as predicted |

**All eight calibration verdicts are unchanged** by the edge rule (host-observed 2026-12-14; the rule is inert for `strict` and for in-output rectangles).

## 6. Findings and limits

- No bug in the rule showed. No result line outside frames 25 and 26 moved.
- Not measured: `edge=clip` replays (not asked); STM32MP257F-DK, Verdin and i.MX95 files (their topologies stay `strict`, no observation used).
- The replay says nothing about the C real driver, composition layers (la-composition-layer) or per-plane scaling in `real`; it uses the fake model only.
- Not done by this item: any change to `frames/board/*.xcheck`. If the planner wants the committed board files to replay with the rule, their `profile` lines need `edge=accept`; that is a one-word edit in files that the board runs share, left to the owner of those items.
