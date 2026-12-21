# Fake replay with the edge rule, Verdin AM62P frame file, 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Status: **host fake-device results only**. Portability evidence only; no hardware claim, no M1, M2 or M3 claim. Tags: **host (2026-12-15)** = a figure this page's replay printed; **read from <page>** = a figure taken from that page, not measured here.

Raw files: `docs/liftoff-fake-replay-edge-rule-verdin-am62p-2026-12-15/` (`commands.sh`, `control/`, `edge-accept/`, `frames-edge-accept/`). This extends `docs/liftoff-fake-replay-edge-rule-2026-12-14.md`, which did not replay this file (`docs/liftoff-board-comparison-2026-12-14.md` §7.2).

## 1. What was run

- Commands: `commands.sh`, the 2026-12-14 commands for one file (`liftoff-crosscheck run <frames> --driver <fake driver>`). The driver path is replaced by `<driver>` in the outputs.
- Commit: `940ecbfa` (tip of `main` at the start of this item; host, 2026-12-15). The 2026-12-14 replay used tip `3dcb3ceb`. Between the two, `tools/liftoff-crosscheck/src` changed by 81 added lines in 3 files (`git diff --stat`); whether any of it touches this file's result was not checked, so the build is not identical to the earlier one. Driver: `build-liftoff.sh`, libliftoff `c4226a7`, fake libdrm 2.4.124 (host, 2026-12-15).
- **control**: `frames/board/verdin-am62p.xcheck` unchanged (`profile generic`, no `edge=`, so rule `strict`). **edge-accept**: a copy whose only change is `profile generic` -> `profile generic edge=accept` (`sed`; `diff` shows that one line). `frames/board/` was not edited.
- 35 frames and 70 result lines in each run; exit status 0, empty stderr (host, 2026-12-15).

## 2. Class counts

| Run | `structural` | `full` |
| --- | --- | --- |
| control (strict) | both-reject 12, invalid-assignment(core) 23, both-accept 0, core-only 0, liftoff-only 0 | both-reject 12, core-error(BackendRejected) 23, both-accept 0, core-only 0, liftoff-only 0 |
| edge-accept | identical | identical |

All host (2026-12-15). Total 35 per cell. **There is no both-accept frame in either run.** The 23 frames that are not both-reject have a core accept and a libliftoff reject with `placed=0/2` (or `0/1`; a few `placed=1/2`), but are classed `invalid-assignment(core)` (structural) or `core-error` (full), not `core-only`.

## 3. Which frames change between strict and edge=accept

**None.** A `diff` of the two outputs, with the `file=` path and the `input:` line removed, differs in nothing (host, 2026-12-15). The expected change at frames 25 `combo-off-screen` and 26 `combo-partly-off-screen` did **not** occur. Their lines are identical in both runs:

- 25 `combo-off-screen`: core accept (plane 31), libliftoff reject `placed=0/2`, `tests=0`, class `invalid-assignment(core)`, detail `plane 31: blend mode Opaque not listed`.
- 26 `combo-partly-off-screen`: core accept (planes 31, 41), libliftoff reject `placed=0/2`, `tests=0`, same class and detail.

The both-reject frames (structural) are `combo-3-layers` to `combo-7-layers`, `combo-argb-opaque`, `combo-rotate-90`, `combo-unsupported-format-HWLX`, `zpos-distinct-3`, `zpos-inverted-3`, `zpos-sparse-3`, `combo-3-layers-beyond-planes`, in both runs (host, 2026-12-15).

Reading (inferred, not tested by a further run): the edge rule is not what decides these frames. On the AM62P topology, libliftoff placed no layer on 0/2 for every frame with an XR24 opaque layer, and the core's own check lists `blend mode Opaque not listed` for plane 31. The same mechanism is what `docs/liftoff-board-verdin-am62p-2026-12-14.md` gives for the board run (blend value 2 outside the tidss enum, read from that page, §5.2 and §5.5). Since libliftoff sends no `TEST_ONLY` for those layers (`tests=0`), the destination rectangle never gets checked, so `edge=accept` has nothing to change. Frames 25 and 26 would show the rule only with a blend value the topology lists (for example `blend=premul` layers), which is a different frame file; not done here.

## 4. Against earlier AM62P figures

Cited only; nothing was re-derived.

| Source | Figure read from it | Relation to today's replay |
| --- | --- | --- |
| `docs/liftoff-board-verdin-am62p-2026-12-14.md` (board, `driver_real`) | class counts `advise-more-planes=34 not-compared(liftoff-skipped)=1` (35 frames); libliftoff placed 0 layers on 31 frames and 1 layer on 3 frames (read from that page) | Different class set (board classes, not the fake model's); not comparable by count. Shared feature: libliftoff places nothing for the opaque layers, with the same stated cause (blend enum without `None`). Host figures are different tool output on a fake device |
| `docs/liftoff-board-expect-am62p-source.md` | prediction that `opaque` layers meet an enum without `None` (T5, L5, §3.1) and that libliftoff stays at 0/n for them (read from that page) | The replay agrees in direction: libliftoff `placed=0/2` on the opaque frames in both runs (host). The prediction page did not predict the fake model's class names |
| `docs/liftoff-fake-replay-edge-rule-2026-12-14.md` | frames 25 and 26 move from core-only to both-accept on four other boards (read from that page, §3) | **Not repeated here**: on this file both frames are `invalid-assignment(core)` / `core-error` before and after |

## 5. Limits

- Host fake model only. It says nothing about the tidss driver, the kernel or the board, and makes no M1, M2 or M3 claim.
- The result does not show whether `edge=accept` would matter on an AM62P with the blend problem removed; no such file was replayed.
- Build differs from the 2026-12-14 replay by the commits since `3dcb3ceb` (§1).
- `frames/board/*.xcheck`, the 2026-12-14 notes and every `docs/am62p-*` and tidss page are unchanged.
