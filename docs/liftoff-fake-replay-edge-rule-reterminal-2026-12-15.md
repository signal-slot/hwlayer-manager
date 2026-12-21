# Fake replay of the reTerminal CM4 frame file with the edge rule, 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures, and the superseded or internal pages, that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Status: **host (2026-12-15)**: host fake-device results only. Portability evidence only; no hardware claim; no M1, M2 or M3 claim. Tags: **host-observed (host, 2026-12-15)** = a figure this page's replay printed; **read from source** = taken from the repository; **earlier replay / board** = a figure copied from the cited page.

Raw files: `docs/liftoff-fake-replay-edge-rule-reterminal-2026-12-15/` (`commands.sh`, `control/`, `edge-accept/`, `frames-edge-accept/`). The fake driver path is replaced by `<fake-driver>` in the outputs.

## 1. What was run

Method of `docs/liftoff-fake-replay-edge-rule-2026-12-14.md` §1, applied to the one file that page did not cover, `tools/liftoff-crosscheck/frames/board/reterminal-cm4.xcheck` (added 2026-12-14, planes of the board's topology, 35 frames). Driver from `tools/liftoff-crosscheck/build-liftoff.sh` (libliftoff `c4226a7`), `liftoff-crosscheck run <frames> --driver <fake-driver>`, release binary of the repository tip (host-observed).

- **control**: the committed file. Its line `profile generic` has no `edge=` field, so the rule is `strict` (read from source: `notes/model-rules.md` R7a).
- **edge-accept**: a copy (`frames-edge-accept/`) whose only change is line 30 `profile generic` -> `profile generic edge=accept` (checked with `diff`: one line differs). The committed file was not changed.

Both runs exit 0, stderr empty, 35 frames and 70 result lines each (host-observed). The `run` classes compare the Rust planner with libliftoff on the fake model; they are not the board's classes.

## 2. Counts (host-observed, 2026-12-15)

| Setting | control `structural` | control `full` | edge-accept `structural` | edge-accept `full` |
| --- | --- | --- | --- | --- |
| both-accept | 27 | 27 | **29** | **29** |
| both-reject | 3 | 6 | 3 | 6 |
| core-only | 2 | 2 | **0** | **0** |
| liftoff-only | 3 | 0 | 3 | 0 |

Divergences listed at the foot: control 7 (5 structural, 2 full), edge-accept 3 (the structural liftoff-only frames).

## 3. Changed lines

A `diff` of the result lines (origin and `file=` text removed) shows **exactly four changed lines** and nothing else: frames 25 and 26 in both settings. All other 33 frames have identical class, core planes and libliftoff planes in both replays.

| Frame | control (both settings) | edge-accept (both settings) |
| --- | --- | --- |
| 25 `combo-off-screen` | core-only: core accept (91), libliftoff reject (placed 1/2, planes 91,comp, 117 tests) | both-accept: core (91), libliftoff accept 2/2 on 91,688, 3 tests |
| 26 `combo-partly-off-screen` | core-only: core accept (91,127), libliftoff reject (placed 1/2, 27 tests) | both-accept: core (91,127), libliftoff 2/2 on 91,688, 3 tests |

The three structural liftoff-only frames are the same in both runs: `combo-upscale-2x`, `combo-downscale-2x`, `combo-nv12-upscale-2x` (core refuses SCALING because the topology has `scaling=none`; the fake libliftoff accepts). In `full` they are both-reject.

## 4. Against the Pi 4 BCM2711 rows

Pi 4 rows are from `docs/liftoff-fake-replay-edge-rule-2026-12-14.md` §2 (earlier replay of its page).

| | Pi 4 control (structural / full) | reTerminal control | Pi 4 edge-accept | reTerminal edge-accept |
| --- | --- | --- | --- | --- |
| both-accept | 28 / 28 | 27 / 27 | 30 / 30 | 29 / 29 |
| both-reject | 2 / 5 | 3 / 6 | 2 / 5 | 3 / 6 |
| core-only | 2 / 2 | 2 / 2 | 0 / 0 | 0 / 0 |
| liftoff-only | 3 / 0 | 3 / 0 | 3 / 0 | 3 / 0 |

- The edge rule acts the same way on both: the same two frames (25, 26) leave core-only for both-accept, nothing else moves.
- The reTerminal has one more both-reject and one fewer both-accept than the Pi 4 in every column. Frame 34 `combo-16-layers-beyond-planes` explains it: both-reject here (14 planes on CRTC 102, core refuses `NoPlane layer=14`), both-accept on the Pi 4 (core gets 16 planes; read from `docs/liftoff-fake-replay-edge-rule-2026-12-14/control/rpi4-bcm2711.out`, host-observed 2026-12-15). I did not diff the other 34 frames line by line.
- The three liftoff-only frames are the Pi 4 ones.

## 5. Against the board result

`docs/liftoff-board-reterminal-2026-12-14.md` (board, 2026-12-14; plain run before the harness fixes): libliftoff accepted every frame except frame 29 (skipped, unsupported format); frame 25 was placed 2/2 on plane 688 by the kernel, frame 26 placed 2/2 (accept / accept). Classes there: `liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=29`.

- Frames 25 and 26: the strict fake replay (libliftoff reject, placed 1/2) **disagrees** with the board; the edge-accept replay (2/2 on 91,688) **agrees** with it (frame 25 on 688 as the board). Consistent with the earlier pages' reading that the strict result is a fake-model artefact, not a kernel behaviour (hardware part: the board page only).
- Scaling frames (`combo-upscale-2x`, `combo-downscale-2x`, `combo-nv12-upscale-2x`): the fake replay has libliftoff accept and the core refuse (topology `scaling=none`). I did not look up the board verdicts of these frames; no comparison is made.
- Frame 29 (unsupported format) is skipped on the board and is a fake-model both-reject here; the two are not comparable.
- Not measured here: the board's `liftoff-more-planes` frames (5) are a plane-count class of the `advise` tool; the fake replay has no counterpart class, so no comparison is made.

## 6. Limits

No hardware claim; fake model only; nothing about the C real driver, composition layers or `edge=clip`. The committed frame file stays `strict`; whether to add `edge=accept` to committed board files is the owner's decision (unchanged from the 2026-12-14 replay page §6).
