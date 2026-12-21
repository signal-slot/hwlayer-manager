# libliftoff cross-check: BCM2711 against BCM2712 and i.MX95, comparison note of 2026-12-08

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Compares the Raspberry Pi 4 real-device run with the earlier board reports. It adds no run and no measurement: every number below is copied from a cited report, with that report's date and board.

- Raspberry Pi 4 (BCM2711 / HVS5), run of 2026-12-08: [`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md), raw files in `liftoff-board-rpi4-2026-12-08/`.
- Raspberry Pi 5 (BCM2712 / HVS6), runs of 2026-11-29 and 2026-12-03: [`liftoff-board-rpi5-2026-11-29.md`](liftoff-board-rpi5-2026-11-29.md), [`liftoff-board-rpi5-rerun-2026-12-03.md`](liftoff-board-rpi5-rerun-2026-12-03.md).
- Verdin iMX95 (i.MX95 DPU), run of 2026-12-03: [`liftoff-board-imx95-2026-12-03.md`](liftoff-board-imx95-2026-12-03.md).
- Offline BCM2711 sweep (host, fake kernel), 2026-12-08: [`liftoff-crosscheck-bcm2711-2026-12-08.md`](liftoff-crosscheck-bcm2711-2026-12-08.md).
- Earlier two-board note, not changed: [`liftoff-board-comparison-2026-12-03.md`](liftoff-board-comparison-2026-12-03.md). Prediction for BCM2711, read from source: [`liftoff-board-expect-bcm2711-source.md`](liftoff-board-expect-bcm2711-source.md).

**All results here are portability evidence outside milestones M1-M3. They are never claimed for a milestone, and no hardware milestone is claimed.** Each board run is `TEST_ONLY` only, on synthetic frame shapes, one board, one kernel, one boot. No advantage of either planner is claimed.

Tags on every row: **observed (board, date)**, **read from source**, **inferred**, **not measured**. A figure keeps the tag, board and date of the report it comes from. The offline sweep is host evidence (fake kernel, 2026-12-08) and says nothing about a board.

## 1. Kernel and driver per board (dates as in the table)

| Item | Pi 4, BCM2711 | Pi 5, BCM2712 | Verdin iMX95 |
| --- | --- | --- | --- |
| Run date | 2026-12-08 | 2026-11-29, rerun 2026-12-03 | 2026-12-03 |
| Kernel | `6.12.62+rpt-rpi-v8` | `6.18.50+rpt-rpi-2712` (same on the rerun) | `6.6.157-7.8.0` |
| KMS driver, node | `vc4` 0.0.0, `/dev/dri/card1` | `vc4` 0.0.0, `/dev/dri/card1` | `imx95-dpu` 1.0.0, `/dev/dri/card0` |
| Frame file | `rpi4-bcm2711.xcheck`, 35 frames | `rpi5-bcm2712.xcheck`, 35 frames | `imx95-m1.xcheck`, 34 frames (read from source) |
| `real` options | `profile=Generic scaling=none` | `profile=Generic scaling=none` | not taken from this row (Imx95Dpu profile, see its report) |
| Planes offered to `real` | 16 (`MAX_PLANES`): primary 89, overlays 125-268, cursor 686 | 16: primary 83, overlays 107-250, cursor 657 | 6 reach the output |
| Planes libliftoff used beyond that | overlays 279 and 290 | overlays 261 and 272 | none |
| Tag | observed (rpi4, 2026-12-08) | observed (rpi5, 2026-11-29) and (rpi5, 2026-12-03) | observed (verdin-imx95, 2026-12-03) |

Notes:
- The libdrm linked into the driver is `libdrm-2.4.123` on the two Raspberry Pi runs (observed (rpi4, 2026-12-08); observed (rpi5, 2026-12-03)). The same libliftoff pin `c4226a7` (v0.5.0) is used on all three.
- The Pi 4 kernel is a 6.12 tree and the Pi 5 kernel a 6.18 tree. The HVS5 rules in the prediction were read at `rpi-6.18.y`. No observed verdict contradicts a 6.18 rule, and Q7 stays open (**inferred**, observed (rpi4, 2026-12-08)).
- CRTC 100 reaches primary, 16 overlays and the cursor: 18 planes (observed (rpi4, 2026-12-08), through libliftoff's assignments). The same count holds for CRTC 94 on the Pi 5 (**observed (rpi5, 2026-11-29)**, [`platform-capabilities.md`](platform-capabilities.md) BCM2712 table).

## 2. Class counts per board (dates as in the table)

| Class (`advise` against libliftoff) | Pi 4 (observed (rpi4, 2026-12-08)) | Pi 5 (observed (rpi5, 2026-11-29); same on 2026-12-03) | iMX95 (observed (verdin-imx95, 2026-12-03)) |
| --- | --- | --- | --- |
| Frames | 35 | 35 | 34 |
| `same-split` | 30 | 30 | 32 |
| `liftoff-more-planes` | 4 (22, 23, 25, 28) | 4 (22, 23, 25, 28) | 1 (16) |
| `not-compared(liftoff-skipped)` | 1 (29) | 1 (29) | 1 (29) |
| Kernel refusal of a Rust planner's request | 0 | 0 | 0 |
| Final libliftoff verdict | `accept` on all compared frames | `accept` on all 34 compared frames | `accept` on all 33 compared frames |
| `*_stable` | 1 on every compared frame | 1 on every frame | 1 on every frame |

The Pi 4 class counts and frame numbers are identical to the Pi 5's (observed (rpi4, 2026-12-08) against observed (rpi5, 2026-11-29) and (rpi5, 2026-12-03)). The Pi 5 rerun changed no frame. Both are the same frame shapes (frames/board/README.md), so equal counts say the two Broadcom parts and the Rust planners' input constraint behave alike on these frames. They say nothing about frames that were not run (**inferred**).

## 3. Disagreements

### 3.1 Recurring across boards

| Frame | What differs | Boards | Triage as written in each report | Tag |
| --- | --- | --- | --- | --- |
| 22 `combo-upscale-2x`, 23 `combo-downscale-2x`, 28 `combo-nv12-upscale-2x` | libliftoff put the scaled layer on the cursor plane and the kernel accepted it. `advise` composed it (`Static(SCALING)`), the engine refused statically (`NoPlane{SCALING}`), no `TEST_ONLY` was sent | Pi 4 (cursor 686), Pi 5 (cursor 657) | **Harness artefact** (input constraint: `scaling=none` from the frame file) on the Rust side, expected model difference between `advise` and the engine | observed (rpi4, 2026-12-08); observed (rpi5, 2026-11-29) |
| 25 `combo-off-screen` | libliftoff placed the fully off-screen layer on the cursor plane (`placed=2/2`); the Rust planners dropped it as invisible | Pi 4, Pi 5 | Expected model difference (accounting): vc4 accepts a plane with no visible area | observed (rpi4, 2026-12-08); observed (rpi5, 2026-11-29) |
| 24 `combo-rotate-90` | All three planners compose the layer | all three boards | Hardware rule, agreement | observed (rpi4, 2026-12-08); observed (rpi5, 2026-11-29); observed (verdin-imx95, 2026-12-03) |
| 29 `combo-unsupported-format-HWLX` | Not compared (`skipped:unsupported-format`) | all three boards | Harness artefact by design | same three tags |
| Plane choice on every `same-split` frame | The Rust planners take the lowest overlays; libliftoff the highest `zpos` or the cursor plane first. Both valid for the kernel | all three boards | Expected model difference (plane order policy) | same three tags |
| Overlays not visible to the Rust planners | `MAX_PLANES` = 16 hides two overlays on the Pi 4 (279, 290) and on the Pi 5 (261, 272). libliftoff used them and the kernel accepted | Pi 4, Pi 5 | Lead (L-b); no verdict changes because no frame needs them | observed (rpi4, 2026-12-08); observed (rpi5, 2026-11-29) |

In the shared 22, 23, 25 and 28 rows the kernel's answer for the scaled layer is known only for the cursor plane (**observed**, both Pi boards). That the overlays accept 2x is **inferred** from shared HVS code, not asked.

### 3.2 Specific to BCM2711 (Pi 4)

| Item | Pi 4 result | Tag |
| --- | --- | --- |
| Prediction vs run | The prediction (written before the run) held for 35 of 35 `advise` / `Engine` rows and for 32 of 35 libliftoff rows. Frames 22, 23 and 28 (predicted libliftoff reject SCALING, observed accept on cursor 686) and the wording of frame 24 differ. The report puts the error in the prediction, not in the kernel or a planner | observed (rpi4, 2026-12-08), read from source (prediction) |
| Frame 34 `combo-16-layers-beyond-planes` | 16 of 16 layers accepted by all three planners, layer 15 on cursor 686; no plane-count, UPM or dlist refusal. The Pi 5's frame 34 is a 14-layer frame (14 of 14 accepted), so the two frames differ in size | observed (rpi4, 2026-12-08); observed (rpi5, 2026-11-29) |
| Frame 27 `combo-nv12` | Accepted with NV12 on overlay 125 (Rust) and cursor 686 (libliftoff). Whether the plane took LBM was not read | observed (rpi4, 2026-12-08); LBM: not measured |
| Frame 26 `combo-partly-off-screen` | Same-split, kernel accepted the unclipped destination (hardware rule H4 confirmed) | observed (rpi4, 2026-12-08) |
| Rust planners ask the kernel about scaling | They did not (`scaling=none`); the kernel accepts 2x on the cursor plane. Leads L-a, L-b, L-c of the Pi 4 report (L-c: NV12 line buffer, open) | observed (rpi4, 2026-12-08) |

### 3.3 Specific to the i.MX95 (for contrast)

- Frame 16 (7 layers): libliftoff placed 6 of 7 and left layer 0 out because the driver sets no composition layer; `advise` reserves plane 31 for the composed buffer. Harness asymmetry (**observed (verdin-imx95, 2026-12-03)**).
- Frames 22 and 28: all three planners placed the scaled layer on an overlay. Frame 23 and 25: all composed the layer (DPU refusal **inferred** from libliftoff's result, no errno logged). Fully off-screen: accepted on vc4 (both Pi boards), composed on the DPU (observed (verdin-imx95, 2026-12-03); refusal inferred).

### 3.4 Offline BCM2711 sweep, host, fake kernel (2026-12-08)

Source: [`liftoff-crosscheck-bcm2711-2026-12-08.md`](liftoff-crosscheck-bcm2711-2026-12-08.md). Host evidence, not a board result. A budget of 1000 ms per frame and side applied.

| Input (host sweep, 2026-12-08) | Setting | both-accept | both-reject | core-only | liftoff-only | `not-compared(timeout:liftoff)` | total |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `bcm2711` (CM4 view) | structural | 302 | 55 | 0 | 56 | 315 | 728 |
| `bcm2711` (CM4 view) | full | 307 | 125 | 0 | 0 | 296 | 728 |
| `bcm2711-rpi4` (Pi 4 view) | structural | 200 | 0 | 0 | 34 | 618 | 852 |
| `bcm2711-rpi4` (Pi 4 view) | full | 210 | 41 | 0 | 0 | 601 | 852 |

- No `core-only` frame; all structural `liftoff-only` frames are the S7-10 row (the generic profile has no scaler; gone under `full`). Read from source / **host** (2026-12-08).
- About 41-73 % of the frames are incomparable under the 1000 ms budget, all on the libliftoff side. The compared classes are a sample, and a different budget or host changes the counts (the sweep report's own statement). The Pi 4's `zperm` family was thinned to 500 of 568 frames.
- This agrees in direction with the board runs: no case where the Rust planners proposed something that was refused. It does not test the board's `liftoff-more-planes` frames, which come from the kernel's answers, not from the fake model. A BCM2712 sweep is **not measured** (not reported yet), so there is no offline BCM2712 count to put beside these.

## 4. Timings side by side

Wall time around one call including its `TEST_ONLY` checks, release builds, medians over 100 iterations for the Rust planners; libliftoff is the driver's single run per frame (no median, no p99). Every cell carries its board and date. Boards differ in CPU, clock policy, kernel, frame set and plane count, so **no cross-board speed statement is made**; the "about 5x" below is a plain ratio of two reported ranges (**inferred**).

| Quantity | Pi 4, observed (rpi4, 2026-12-08) | Pi 5, observed (rpi5, 2026-11-29) and (rpi5, 2026-12-03) | iMX95, observed (verdin-imx95, 2026-12-03) |
| --- | --- | --- | --- |
| `advise` median, 1-7 layers | 74.0-109.7 µs | 11.8-29.1 µs (2026-11-29); 12.2-29.7 µs (2026-12-03) | 32.3-121.2 µs |
| `advise` median, 2 layers | 80.7-85.5 µs | frames 0-7: 23.7-24.2 µs (2026-11-29), 15.0-15.6 µs (2026-12-03) | 41.5-55.1 µs (one outlier 80.9 µs) |
| `advise` median, many layers | 163.9 µs at 16 layers | 57.8 µs at 14 layers (2026-11-29 and 2026-12-03) | frame set has none |
| `Engine::plan+validate` median, 1-7 layers | 74.4-113.7 µs | 12.2-30.9 µs (2026-11-29); 12.5-31.6 µs (2026-12-03) | 33.0-105.3 µs (up to 6 layers placed) |
| `Engine::plan+validate` median, many layers | 174.1 µs at 16 layers | 61.7 µs at 14 layers (2026-11-29); 60.7 µs (2026-12-03) | not measured |
| Static refusals (no `TEST_ONLY`) | 4.7-5.7 µs | 3.4-3.9 µs (2026-11-29); 3.4-4.1 µs (2026-12-03) | 5.7-9.0 µs |
| Highest p99 | 202.3 µs (`advise`, frame 0) | 70.8 µs (2026-11-29) | 169.2 µs (`advise`, frame 16) |
| libliftoff `apply`, 1-2 layers | 0.11-0.39 ms, frame 5 1.88 ms | 30-144 µs (2026-11-29) | 59-305 µs |
| libliftoff `apply`, 3 layers | 0.99-1.75 ms | 0.37-0.56 ms (2026-11-29); up to 0.61 ms (2026-12-03) | 325-334 µs |
| libliftoff `apply`, 4 layers | 15.7 ms | 8.3 ms (2026-11-29); 8.7 ms (2026-12-03) | 1.07 ms |
| libliftoff `apply`, 5 layers | 227.7 ms | 91.4 ms (2026-11-29); 107.6 ms (2026-12-03) | 3.40 ms |
| libliftoff `apply`, 6 layers | 3.28 s | 1.35 s (2026-11-29); 1.39 s (2026-12-03) | 6.38 ms |
| libliftoff `apply`, 7 layers | 44.84 s | 18.87 s (2026-11-29); 19.43 s (2026-12-03) | 6.30 ms |
| libliftoff `apply`, many layers | 9.49 s at 16 layers | 4.00 s at 14 layers (2026-11-29); 4.10 s (2026-12-03) | not measured |
| libliftoff last `TEST_ONLY` alone | 46.5-104.0 µs | 17.8-44.5 µs (2026-11-29); 18.4-45.4 µs (2026-12-03) | 26.4-80.2 µs |

Reading, with tags:
- On the Pi 4 the Rust planners' medians are about 5 times those on the Pi 5 for 2 layers (80.7-85.5 µs, observed (rpi4, 2026-12-08), against 15.0-15.6 µs, observed (rpi5, 2026-12-03)): **inferred** ratio. A single `TEST_ONLY` alone also costs more there (46.5-104.0 µs against 18.4-45.4 µs). The cause was not checked. The Pi 4 governor was `ondemand` and not pinned (observed (rpi4, 2026-12-08)); that it explains the gap is **not measured**. The Pi 5 report's CPU state is not recorded in the cited lines (not measured).
- libliftoff's search time grows steeply with layer count on both Broadcom boards: 7 layers took 44.84 s on the Pi 4 (2026-12-08) and 19.43 s on the Pi 5 (2026-12-03). On the i.MX95 the same frame shapes took milliseconds (6.30 ms, 2026-12-03), where only 6 planes reach the output, and libliftoff left a layer to composition. Different numbers of reachable planes make the search spaces different (**inferred**).
- On both Broadcom boards the 7-layer frame took longer than the larger frame (Pi 4: 44.84 s against 9.49 s at 16 layers, 2026-12-08; Pi 5: 19.43 s against 4.10 s at 14 layers, 2026-12-03). The reports read this as libliftoff's search ending early once every layer is placed: **inferred**, not checked in the source.
- Rust-planner times are of one call in a `TEST_ONLY`-only session; they are not the M1 `Engine::validate` figure of a committing harness. libliftoff has no median: a median over repeated libliftoff runs is **not measured**. Planner time inside a compositor, CPU, memory, power: **not measured**.
- The offline sweep's wall times (1397 s and 2490 s, host, 2026-12-08) are host time of a fake kernel and are not compared with any board time.

## 5. What this note does not claim

- No milestone claim. M1, M2 and M3 are untouched, and `TEST_ONLY` answers are not the SoW §10 hardware tests.
- No picture was checked on the Pi 4: no camera or KVM is attached (observed (rpi4, 2026-12-08)).
- No speed or quality advantage of either planner, and no cross-board speed ranking.
- No generalisation beyond the frames run. One board, kernel and boot per column; the Pi 5 and iMX95 kernels, libdrm and compilers differ from the Pi 4's.
- Not done, for a later item: a BCM2712 offline sweep, a sweep with a larger budget, a `zpos`-pinned replay, the CM4 on a real device, a repeated libliftoff timing, an LBM read for NV12 on HVS5.

## 6. Draft row for docs/platform-capabilities.md (BCM2711)

A draft only. `docs/platform-capabilities.md`, `docs/open-issues.md` and `docs/sow-traceability.md` are owned by open plans and are not edited by this note. A later item may add the rows below to the section "BCM2711, Raspberry Pi 4", in its `Item | Finding | Basis` format.

```markdown
| `TEST_ONLY` cross-check against libliftoff (35 frames) | `scripts/liftoff-board-run.sh` on the Raspberry Pi 4, kernel `6.12.62+rpt-rpi-v8`, `card1` = `vc4`, libliftoff `c4226a7`: `same-split` 30, `liftoff-more-planes` 4 (frames 22, 23, 25, 28, as on the Pi 5), `not-compared` 1 (frame 29). No request sent by `advise` or `Engine` was refused by the kernel; libliftoff's final verdict `accept` on every compared frame. A 2x up- or downscaled layer, a 2x NV12 upscale and a fully off-screen destination were accepted on cursor 686; overlays were not asked about scaling (`scaling=none` in the frame file). 16 layers accepted at once on 16 planes including cursor 686 (frame 34); CRTC 100 reaches at least 18 planes (primary, 16 overlays 125-290, cursor). Picture: not measured (no camera or KVM). Portability evidence outside M1-M3, counts toward no milestone | observed (rpi4, 2026-12-08) (`docs/liftoff-board-rpi4-2026-12-08.md`, raw files in `docs/liftoff-board-rpi4-2026-12-08/`); comparison `docs/liftoff-board-comparison-bcm2711-2026-12-08.md` |
| Planner and libliftoff wall time on the Pi 4 | `advise` median 74.0-109.7 µs for 1-7 layers, 163.9 µs at 16; `Engine::plan+validate` 74.4-113.7 µs and 174.1 µs; libliftoff `apply` once per frame: 3.28 s at 6 layers, 44.84 s at 7, 9.49 s at 16. Governor `ondemand`, not pinned; one boot; no median for libliftoff; the gap to the Pi 5's figures is not explained and no advantage is claimed | observed (rpi4, 2026-12-08) (`docs/liftoff-board-rpi4-2026-12-08.md` §4); cause not measured |
| Offline sweep of the BCM2711 topologies (host, fake kernel) | 1000 ms budget per frame: no `core-only` frame; structural `liftoff-only` frames all the S7-10 row (no scaler in the generic profile); 41-73 % of the frames `not-compared(timeout:liftoff)`; not a board result | host, 2026-12-08 (`docs/liftoff-crosscheck-bcm2711-2026-12-08.md`) |
```

Open points for that row: NV12 line-buffer use on HVS5 (**not measured**), 2x scaling on the overlays (**not measured**; inferred from shared HVS code), a BCM2712 offline sweep (**not measured**).
