# Fake replay of the NanoPC-T6 frame file with the AFBC composition modifier, 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Status: **host fake-model results only**. Tag for every figure on this page: **observed (host fake, 2026-12-15)** = a line the fake libliftoff driver printed in this replay. It is the fake model's answer, not a board prediction and not a board result. No hardware claim; nothing is claimed for M1, M2 or M3.

Raw files: `docs/liftoff-fake-replay-afbc-comp-2026-12-15/` (`commands.sh` holds the exact commands; `frames/` the three input copies; `plain/`, `comp/`, `comp-afbc/` the `liftoff-crosscheck run` outputs; `driver-accept-all/` the driver's own output).

## 1. What was run

- Tip commit of the replay: `db3953f4` (observed 2026-12-15); it contains `8b18d552` (opt-in `liftoff-composition-modifier`). Driver built by `tools/liftoff-crosscheck/build-liftoff.sh`: libliftoff `c4226a7`, libdrm 2.4.124 headers, fake libdrm (observed 2026-12-15). The release binary of `liftoff-crosscheck` was built from the same tip. The driver path is replaced by a placeholder in the `run` outputs.
- Input: `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck` (35 frames, 7 planes reach output 81, primary 33 is a Cluster plane; read from source, the file's header). Three copies in `frames/`; the directive lines are inserted right after the `origin` line, nothing else is edited (the same place `scripts/liftoff-frame-variant.sh` puts them):
  - `plain.xcheck`: no directive.
  - `comp.xcheck`: `liftoff-composition-layer on`.
  - `comp-afbc.xcheck`: `liftoff-composition-layer on` and `liftoff-composition-modifier 0x0800000000000041` (Arm AFBC 16x16, as in the c/selftest.sh case).
- Two replays per copy, as in `docs/liftoff-fake-replay-edge-rule-2026-12-14.md`:
  1. `liftoff-crosscheck run <copy> --driver <driver>` (structural and full model; core planner against the fake libliftoff). That earlier note had no `advise` step, so none is run here.
  2. `<driver> --accept-all <copy>` (the way `c/selftest.sh` reads the file). This is needed because the `run` summary does not carry the driver's `comp=` field; the table below is built from the driver output.
- 35 frames and 35 `result` lines per copy in each replay; every command exited 0 (observed 2026-12-15).

## 2. `run` classes (structural and full, observed host fake 2026-12-15)

| Copy | both-accept | both-reject | core-only | liftoff-only |
| --- | --- | --- | --- | --- |
| plain | 27 | 6 | 2 | 0 |
| comp | 27 | 6 | 2 | 0 |
| comp+AFBC | 27 | 6 | 2 | 0 |

Structural and full give the same counts in all three. The `run` result lines of the three copies are identical once the copy name is normalised (`diff` of the three `run.out` files, observed 2026-12-15): the `run` comparison does not use the composition layer, so it cannot show the effect below.

## 3. Per-frame table (driver `--accept-all`, observed host fake 2026-12-15)

Columns: `apply`, `placed` (placed layers / layers), `planes` (the driver's plane list; `composition` = a layer libliftoff left to composition) and `comp=` (plane of the composition layer; `-` = on no plane). The `comp=` field exists only with the directive on. Frame numbers count from 1 in file order (the `c/selftest.sh` note counts from 0, so its frames 14-16 and 34 are rows 15-17 and 35 here). "Change" marks every frame where `comp=` or `placed=` differs between two copies.

| # | frame | plain: apply, placed, planes | comp: apply, placed, planes, comp= | comp+AFBC: apply, placed, planes, comp= | change |
|---|---|---|---|---|---|
| 1 | two-planes | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 2 | rotate | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 3 | move-0 | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 4 | move-900 | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 5 | move-1800 | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 6 | move-2700 | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 7 | a-over-b | ok, 2/2, 75,69 | ok, 2/2, 75,69, - | ok, 2/2, 75,69, - |  |
| 8 | b-over-a | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 9 | alpha-plane | ok, 2/2, 75,69 | ok, 2/2, 75,69, - | ok, 2/2, 75,69, - |  |
| 10 | alpha-pixel | ok, 2/2, 75,69 | ok, 2/2, 75,69, - | ok, 2/2, 75,69, - |  |
| 11 | combo-1-layer-full | ok, 1/1, 75 | ok, 1/1, 75, - | ok, 1/1, 75, - |  |
| 12 | combo-2-layers | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 13 | combo-3-layers | ok, 3/3, 63,69,75 | ok, 3/3, 63,69,75, - | ok, 3/3, 63,69,75, - |  |
| 14 | combo-4-layers | ok, 4/4, 57,63,69,75 | ok, 4/4, 57,63,69,75, - | ok, 4/4, 57,63,69,75, - |  |
| 15 | combo-5-layers | ok, 4/5, composition,57,63,69,75 | ok, 0/5, composition,composition,composition,composition,composition, - | ok, 4/5, composition,57,63,69,75, 33 | **comp= - -> 33; placed= 0/5 -> 4/5; placed= plain 4/5 -> comp 0/5; planes differ** |
| 16 | combo-6-layers | ok, 4/6, composition,composition,57,63,69,75 | ok, 0/6, composition,composition,composition,composition,composition,composition, - | ok, 4/6, composition,composition,57,63,69,75, 33 | **comp= - -> 33; placed= 0/6 -> 4/6; placed= plain 4/6 -> comp 0/6; planes differ** |
| 17 | combo-7-layers | ok, 4/7, composition,composition,composition,57,63,69,75 | ok, 0/7, composition,composition,composition,composition,composition,composition,composition, - | ok, 4/7, composition,composition,composition,57,63,69,75, 33 | **comp= - -> 33; placed= 0/7 -> 4/7; placed= plain 4/7 -> comp 0/7; planes differ** |
| 18 | combo-1-layer-partial | ok, 1/1, 75 | ok, 1/1, 75, - | ok, 1/1, 75, - |  |
| 19 | combo-plane-alpha-50 | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 20 | combo-argb-opaque | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 21 | combo-blend-premultiplied | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 22 | combo-blend-coverage | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 23 | combo-upscale-2x | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 24 | combo-downscale-2x | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 25 | combo-rotate-90 | ok, 0/2, composition,composition | ok, 0/2, composition,composition, - | ok, 0/2, composition,composition, 33 | **comp= - -> 33** |
| 26 | combo-off-screen | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 27 | combo-partly-off-screen | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 28 | combo-nv12 | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 29 | combo-nv12-upscale-2x | ok, 2/2, 69,75 | ok, 2/2, 69,75, - | ok, 2/2, 69,75, - |  |
| 30 | combo-unsupported-format-HWLX | ok, 0/2, composition,composition | ok, 0/2, composition,composition, - | ok, 0/2, composition,composition, 33 | **comp= - -> 33** |
| 31 | zpos-distinct-3 | ok, 3/3, 63,69,75 | ok, 3/3, 63,69,75, - | ok, 3/3, 63,69,75, - |  |
| 32 | zpos-inverted-3 | ok, 3/3, 75,69,63 | ok, 3/3, 75,69,63, - | ok, 3/3, 75,69,63, - |  |
| 33 | zpos-sparse-3 | ok, 3/3, 63,69,75 | ok, 3/3, 63,69,75, - | ok, 3/3, 63,69,75, - |  |
| 34 | zpos-bg-on-top-2 | ok, 2/2, 75,69 | ok, 2/2, 75,69, - | ok, 2/2, 75,69, - |  |
| 35 | combo-8-layers-beyond-planes | ok, 4/8, composition,composition,composition,composition,57,63,69,75 | ok, 0/8, composition,composition,composition,composition,composition,composition,composition,composition, - | ok, 4/8, composition,composition,composition,composition,57,63,69,75, 33 | **comp= - -> 33; placed= 0/8 -> 4/8; placed= plain 4/8 -> comp 0/8; planes differ** |

## 4. Reading

All of this is the fake model's answer (observed host fake, 2026-12-15), not a board prediction.

- Frames where `comp=` or `placed=` changes: 15, 16, 17 and 35 (both), 25 and 30 (`comp=` only). The 29 others are identical in all three copies.
- plain -> comp (linear composition buffer): the composition layer lands on no plane (`comp=-`) in every frame, and in frames 15, 16, 17 and 35 `placed` falls from 4 to 0 (frames 15-17: 4/5, 4/6, 4/7; frame 35: 4/8; each becomes 0/n), (inferred, not read from the driver: a composition layer that finds no plane leaves nothing placed in the fake model).
- comp -> comp+AFBC: the composition layer lands on primary Cluster 33 (`comp=33`) in all six frames above, and `placed` returns to the plain figure (4/5, 4/6, 4/7, 4/8). Frames 25 and 30 have 0/2 placed in all copies; only `comp=` goes from `-` to `33`. The 29 other frames keep `comp=-` in both directive copies.
- Cause, read from source (`c/PROTOCOL.md`, "composition modifier"): the topology's primary 33 lists XR24 with AFBC modifiers only, and the fake's `drmModeGetFB2` returns the modifier set by the directive, so libliftoff's `IN_FORMATS` check accepts the composition buffer on 33 only with an AFBC value. The fake makes no buffer and has no layout step.
- Not shown: whether the real AFBC buffer lays out, whether the board's driver accepts it, or its apply time. Those are board questions and are not answered here.

## 5. Limits

- Fake model, `--accept-all` responder; `placed=` counts are the model's. No board was used; the `run` classes are not a board's classes (same caveat as the earlier fake-replay notes).
- The two fake outputs agree with the `c/selftest.sh` statement for the same file (comp=- with linear, comp=33 with AFBC); this page adds the full 35-frame table.
- Untouched: `driver.c`, `fake_drm.c`, the selftests, the leads status page and `docs/open-issues.md`.
