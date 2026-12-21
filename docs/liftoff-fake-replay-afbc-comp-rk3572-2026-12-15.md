# Fake replay of the OK3572-C (RK3572) frame file with the AFBC composition modifier and modeset opt-ins, 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Status: **host fake replay, 2026-12-15**. Tag for every figure on this page: **observed (host fake, 2026-12-15)** = a line the fake libliftoff driver or the Rust `run` printed in this replay; **read from source** = taken from the repository; **inferred** = my reading, not printed by a tool. It is the fake model's answer, not a board prediction and not a board result. No hardware claim; nothing is claimed for M1, M2 or M3. Portability evidence only.

**The fake model has no VOP2 plane-count limit.** It does not know the VOP2 rule that refuses some plane combinations (for example an AFBC Cluster plus four Esmart planes with `EINVAL`), so "accepted" below never means the kernel accepts it.

Raw files: `docs/liftoff-fake-replay-afbc-comp-rk3572-2026-12-15/` (`commands.sh` the exact commands; `frames/` the four input copies; `frames-nomodeset/` the driver inputs; `driver-accept-all/` the driver's output; `driver-reject/` its refusal of the modeset copies; `<variant>/run.out` the Rust `run` output; `table.md` and `make-table.py` the table below). Same method as `docs/liftoff-fake-replay-afbc-comp-2026-12-15.md` (NanoPC-T6).

## 1. What was run

- Tip of the replay: `8e08e170` (observed 2026-12-15). Driver from `tools/liftoff-crosscheck/build-liftoff.sh`: libliftoff `c4226a7`, libdrm 2.4.124 (built by `scripts/prepare-libdrm.sh`) with the fake libdrm. The Rust `liftoff-crosscheck` is the release build of the same tip. Nothing was missing from the image. The driver path is replaced by `<driver>` in the outputs.
- Input: `tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck`, the file `docs/liftoff-board-ok3572-c-2026-12-15.md` ran: 35 frames, output 94, primary 59 (Esmart, **linear formats only**), overlay Cluster 149 and 167, overlay Esmart 184, cursor 77 (observed in the file, probe 2026-12-13).
- **Modifier choice.** The file's planes 149 and 167 each list 6 AFBC pairs with modifier `0x0800000000000022` (probe 2026-12-13, as listed in `topologies/rk3572-ok3572-c.xcheck`; the probe stops at 32 pairs, so other AFBC values may be cut off). Primary 59 and every other plane list no AFBC value. So the variant uses **`0x0800000000000022`** (the value the RK3572 planes advertise), not the fallback `0x0800000000000041`. The `0x41` variant was run as well, as a control.
- Four copies in `frames/` made by `scripts/liftoff-frame-variant.sh` (only comment and directive lines are added after `origin`; `diff` against the committed file, observed 2026-12-15):
  - `plain`: unchanged.
  - `comp-linear-modeset`: `--comp --modeset`.
  - `comp-afbc-modeset`: `--comp --comp-modifier 0x0800000000000022 --modeset`.
  - `comp-afbc41-modeset`: `--comp --comp-modifier 0x0800000000000041 --modeset`.
- Two replays: (1) `liftoff-crosscheck run <copy> --driver <driver>` (structural and full); (2) `<driver> --accept-all <copy>`, whose `result` lines carry `comp=`.
- **`liftoff-modeset` and the fake driver.** The fake driver does not take `liftoff-modeset` (read from source, `c/PROTOCOL.md`; observed 2026-12-15: it exits 1, no stdout, `unknown record 'liftoff-modeset'`, `driver-reject/`). The Rust `run` parses the line and its `run` finished with exit 0 for all four copies. For the driver replay, copies in `frames-nomodeset/` have only that line removed. The fake has no CRTC state, so the modeset option can change nothing in this replay: it is parsed, not exercised. Whether it matters is a board question (`docs/liftoff-board-ok3572-c-2026-12-15.md`).
- 35 `result` lines in each of the four driver outputs; every driver run on the `frames-nomodeset/` copies and on `plain` exited 0 (observed host fake, 2026-12-15).

## 2. `run` classes (observed host fake, 2026-12-15)

| Copy | both-accept | both-reject | core-only | liftoff-only |
| --- | --- | --- | --- | --- |
| plain | 28 | 5 | 2 | 0 |
| comp linear + modeset | 28 | 5 | 2 | 0 |
| comp AFBC 0x...22 + modeset | 28 | 5 | 2 | 0 |
| comp AFBC 0x...41 + modeset | 28 | 5 | 2 | 0 |

Structural and full give the same counts in all four. As on the NanoPC-T6, the `run` comparison does not use the composition layer; the effect is only visible in the driver's own `result` lines (§3).

## 3. Per-frame results (driver `--accept-all`, observed host fake, 2026-12-15)

Cells: `placed/layers, planes, comp=`. `planes` is the driver's plane list (`composition` = a layer left to composition); `comp=` is the plane of the composition layer (`-` = on no plane; `n/a` = the copy has no composition layer, so the driver prints no `comp=`). Frames count from 1 in file order (the board page counts from 0: its frames 15, 16, 24, 34 are rows 16, 17, 25, 35 here). The last column is the `run` class, structural/full, plain -> AFBC `0x...22`; one value = no change.

| # | frame | plain | comp linear | comp AFBC 0x...22 | comp AFBC 0x...41 | run class (structural/full), plain -> AFBC 22 |
|---|---|---|---|---|---|---|
| 1 | two-planes | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | both-accept/both-accept |
| 2 | rotate | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | both-accept/both-accept |
| 3 | move-0 | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | both-accept/both-accept |
| 4 | move-900 | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | both-accept/both-accept |
| 5 | move-1800 | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | both-accept/both-accept |
| 6 | move-2700 | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | both-accept/both-accept |
| 7 | a-over-b | 2/2, 77,59, comp=n/a | 2/2, 77,59, comp=- | 2/2, 77,59, comp=- | 2/2, 77,59, comp=- | both-accept/both-accept |
| 8 | b-over-a | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | both-accept/both-accept |
| 9 | alpha-plane | 2/2, 77,59, comp=n/a | 2/2, 77,59, comp=- | 2/2, 77,59, comp=- | 2/2, 77,59, comp=- | both-accept/both-accept |
| 10 | alpha-pixel | 2/2, 77,59, comp=n/a | 2/2, 77,59, comp=- | 2/2, 77,59, comp=- | 2/2, 77,59, comp=- | both-accept/both-accept |
| 11 | combo-1-layer-full | 1/1, 59, comp=n/a | 1/1, 59, comp=- | 1/1, 59, comp=- | 1/1, 59, comp=- | both-accept/both-accept |
| 12 | combo-2-layers | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | both-accept/both-accept |
| 13 | combo-3-layers | 3/3, 59,184,77, comp=n/a | 3/3, 59,184,77, comp=- | 3/3, 59,184,77, comp=- | 3/3, 59,184,77, comp=- | both-accept/both-accept |
| 14 | combo-4-layers | 4/4, 59,167,184,77, comp=n/a | 4/4, 59,167,184,77, comp=- | 4/4, 59,167,184,77, comp=- | 4/4, 59,167,184,77, comp=- | both-accept/both-accept |
| 15 | combo-5-layers | 5/5, 59,149,167,184,77, comp=n/a | 5/5, 59,149,167,184,77, comp=- | 5/5, 59,149,167,184,77, comp=- | 5/5, 59,149,167,184,77, comp=- | both-accept/both-accept |
| 16 | combo-6-layers | 5/6, composition,59,149,167,184,77, comp=n/a | 4/6, composition,composition,149,167,184,77, comp=59 | 0/6, composition,composition,composition,composition,composition,composition, comp=- | 0/6, composition,composition,composition,composition,composition,composition, comp=- | both-reject/both-reject |
| 17 | combo-7-layers | 5/7, composition,composition,59,149,167,184,77, comp=n/a | 4/7, composition,composition,composition,149,167,184,77, comp=59 | 0/7, composition,composition,composition,composition,composition,composition,composition, comp=- | 0/7, composition,composition,composition,composition,composition,composition,composition, comp=- | both-reject/both-reject |
| 18 | combo-1-layer-partial | 1/1, 59, comp=n/a | 1/1, 59, comp=- | 1/1, 59, comp=- | 1/1, 59, comp=- | both-accept/both-accept |
| 19 | combo-plane-alpha-50 | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | both-accept/both-accept |
| 20 | combo-argb-opaque | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | both-accept/both-accept |
| 21 | combo-blend-premultiplied | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | both-accept/both-accept |
| 22 | combo-blend-coverage | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | both-accept/both-accept |
| 23 | combo-upscale-2x | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | both-accept/both-accept |
| 24 | combo-downscale-2x | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | both-accept/both-accept |
| 25 | combo-rotate-90 | 1/2, 59,composition, comp=n/a | 0/2, composition,composition, comp=59 | 0/2, composition,composition, comp=- | 0/2, composition,composition, comp=- | both-reject/both-reject |
| 26 | combo-off-screen | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | core-only/core-only |
| 27 | combo-partly-off-screen | 2/2, 59,77, comp=n/a | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | 2/2, 59,77, comp=- | core-only/core-only |
| 28 | combo-nv12 | 2/2, 59,184, comp=n/a | 2/2, 59,184, comp=- | 2/2, 59,184, comp=- | 2/2, 59,184, comp=- | both-accept/both-accept |
| 29 | combo-nv12-upscale-2x | 2/2, 59,184, comp=n/a | 2/2, 59,184, comp=- | 2/2, 59,184, comp=- | 2/2, 59,184, comp=- | both-accept/both-accept |
| 30 | combo-unsupported-format-HWLX | 1/2, 59,composition, comp=n/a | 0/2, composition,composition, comp=59 | 0/2, composition,composition, comp=- | 0/2, composition,composition, comp=- | both-reject/both-reject |
| 31 | zpos-distinct-3 | 3/3, 59,184,77, comp=n/a | 3/3, 59,184,77, comp=- | 3/3, 59,184,77, comp=- | 3/3, 59,184,77, comp=- | both-accept/both-accept |
| 32 | zpos-inverted-3 | 3/3, 77,184,59, comp=n/a | 3/3, 77,184,59, comp=- | 3/3, 77,184,59, comp=- | 3/3, 77,184,59, comp=- | both-accept/both-accept |
| 33 | zpos-sparse-3 | 3/3, 59,184,77, comp=n/a | 3/3, 59,184,77, comp=- | 3/3, 59,184,77, comp=- | 3/3, 59,184,77, comp=- | both-accept/both-accept |
| 34 | zpos-bg-on-top-2 | 2/2, 77,59, comp=n/a | 2/2, 77,59, comp=- | 2/2, 77,59, comp=- | 2/2, 77,59, comp=- | both-accept/both-accept |
| 35 | combo-8-layers-beyond-planes | 5/8, composition,composition,composition,59,149,167,184,77, comp=n/a | 4/8, composition,composition,composition,composition,149,167,184,77, comp=59 | 0/8, composition,composition,composition,composition,composition,composition,composition,composition, comp=- | 0/8, composition,composition,composition,composition,composition,composition,composition,composition, comp=- | both-reject/both-reject |

## 4. Reading

All of this is the fake model's answer (observed host fake, 2026-12-15) unless tagged.

- 30 of 35 frames are identical in all four copies (placed, planes; `comp=-` in the three comp copies). The 5 that differ: 16, 17, 35 (placed falls) and 25, 30 (plain 1/2, 0/2 in the three comp copies).
- **Linear comp against plain.** In 16, 17 and 35 the composition layer takes primary 59 (`comp=59`) and `placed` goes 5/6 -> 4/6, 5/7 -> 4/7, 5/8 -> 4/8, because 59 is no longer free for an application layer. In 25 and 30 `comp=59` and `placed` goes 1/2 -> 0/2.
- **AFBC comp (0x...22) against linear comp.** The composition layer lands on **no plane** (`comp=-`) in every frame, and in 16, 17, 35 `placed` falls to 0/n (all layers left to composition). The result is the reverse of the NanoPC-T6 replay, where `comp=33` returned and `placed` went back to the plain figure.
- Cause (inferred from the topology lines and libliftoff's composition-layer rule, not printed by the driver): primary 59 lists linear formats only (observed in the file), so the (XR24, AFBC) pair of the composition buffer is accepted on no plane that can take the composition layer. Cluster 149 and 167 list the AFBC pair but are overlays here, while on the NanoPC-T6 file the primary 33 is the Cluster. The comp layer is not offered an overlay in this model; the exact libliftoff rule was not read for this page.
- `0x...41` gives the same result as `0x...22` in all 35 frames (the driver outputs are equal in placed, planes and `comp=`; `diff` of the `result` lines without `origin=`, `tests=`, `deadline=`, observed 2026-12-15), because neither value is listed by a plane that can take the comp layer. This is a control only.
- **Comparison with the linear comp board run** (`docs/liftoff-board-ok3572-c-2026-12-15.md`, modeset-comp, observed (ok3572-c, 2026-12-15)): the board's libliftoff answered frames 15, 16, 34 (here rows 16, 17, 35) with `placed 4/6, 4/7, 4/8` and `comp=59`, and frame 24 (row 25) `0/2 comp=59`. The fake's linear comp column gives the same values on those four rows. That agreement is observed; it says the fake follows the board for the linear buffer. Board frame 29 (row 30, `HWLX`) was `skipped:unsupported-format` on the board; the fake answers it (0/2, `comp=59`).
- Not shown: whether a real AFBC buffer lays out, whether VOP2 accepts it (the fake has no plane-count limit and no Cluster decoder sharing), and any apply time. Those are board questions.

## 5. Limits

- Fake model with the `--accept-all` responder; `placed` counts are the model's. No board was used. The `run` classes are not a board's classes.
- No harness code, other doc or the leads status page was edited.
