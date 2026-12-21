# libliftoff cross-check: RK3588 added to BCM2712, i.MX95 and BCM2711, comparison note of 2026-12-13

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Compares the NanoPC-T6 (RK3588 / VOP2) real-device run with the earlier board reports. It adds no run and no measurement: every figure below is copied from a cited report, with that report's board and date. Nothing here touched a board.

- NanoPC-T6 (RK3588 / VOP2), run of 2026-12-13: [`liftoff-board-nanopc-t6-2026-12-13.md`](liftoff-board-nanopc-t6-2026-12-13.md), raw files in `liftoff-board-nanopc-t6-2026-12-13/`. Prediction, read from source and written before the run: [`liftoff-board-expect-rk3588-source.md`](liftoff-board-expect-rk3588-source.md).
- Raspberry Pi 4 (BCM2711 / HVS5), run of 2026-12-08: [`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md).
- Raspberry Pi 5 (BCM2712 / HVS6), runs of 2026-11-29 and 2026-12-03: [`liftoff-board-rpi5-2026-11-29.md`](liftoff-board-rpi5-2026-11-29.md), [`liftoff-board-rpi5-rerun-2026-12-03.md`](liftoff-board-rpi5-rerun-2026-12-03.md).
- Verdin iMX95 (i.MX95 DPU), run of 2026-12-03: [`liftoff-board-imx95-2026-12-03.md`](liftoff-board-imx95-2026-12-03.md).
- Earlier notes, not changed: [`liftoff-board-comparison-2026-12-03.md`](liftoff-board-comparison-2026-12-03.md) (Pi 5 and i.MX95) and [`liftoff-board-comparison-bcm2711-2026-12-08.md`](liftoff-board-comparison-bcm2711-2026-12-08.md) (Pi 4 added). Host results for RK3588 (fake kernel): [`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md).

**All results here are portability evidence outside milestones M1-M3. They are never claimed for a milestone, and no hardware milestone is claimed.** Each board run is `TEST_ONLY` only, on synthetic frame shapes, one board, one kernel, one boot. No advantage of either planner is claimed.

Tags on every figure: **observed (board, date)**, **read from source**, **inferred**, **not measured**. A figure keeps the tag, board and date of the report it comes from. The three planners are libliftoff's own allocation through `TEST_ONLY`, `composition_core::advise`, and `Engine::plan` + `validate`. Classes compare `advise` with libliftoff.

## 1. Kernel and driver per board

| Item | NanoPC-T6, RK3588 | Pi 4, BCM2711 | Pi 5, BCM2712 | Verdin iMX95 |
| --- | --- | --- | --- | --- |
| Run date | 2026-12-13 | 2026-12-08 | 2026-11-29, rerun 2026-12-03 | 2026-12-03 |
| Kernel | `6.18.55-current-rockchip64` | `6.12.62+rpt-rpi-v8` | `6.18.50+rpt-rpi-2712` (same on the rerun) | `6.6.157-7.8.0` |
| KMS driver, node | `rockchip` 1.0.0, `/dev/dri/card0` | `vc4` 0.0.0, `/dev/dri/card1` | `vc4` 0.0.0, `/dev/dri/card1` | `imx95-dpu` 1.0.0, `/dev/dri/card0` |
| Frame file | `nanopc-t6-rk3588.xcheck`, 35 frames | `rpi4-bcm2711.xcheck`, 35 frames | `rpi5-bcm2712.xcheck`, 35 frames | `imx95-m1.xcheck`, 34 frames (read from source) |
| `real` options | `profile=Generic scaling=up:0x40000/down:0x40000` | `profile=Generic scaling=none` | `profile=Generic scaling=none` | `profile=Imx95Dpu scaling=none` |
| Planes the device lists | 8 (33, 45, 51, 57, 63, 69, 75, 39); plane 39 reaches no output; 7 reach CRTC 81 | 16 offered (`MAX_PLANES`): primary 89, overlays 125-268, cursor 686 | 16 offered: primary 83, overlays 107-250, cursor 657 | 6 reach the output |
| Planes libliftoff used beyond the Rust planners' view | none (only Esmart 57, 63, 69, 75 used by any planner) | overlays 279 and 290 | overlays 261 and 272 | none |
| libliftoff pin | `c4226a7` (v0.5.0) | `c4226a7` | `c4226a7` | `c4226a7` |
| Tag | observed (nanopc-t6, 2026-12-13) | observed (rpi4, 2026-12-08) | observed (rpi5, 2026-11-29) and (rpi5, 2026-12-03) | observed (verdin-imx95, 2026-12-03) |

Notes:
- Every run was started by `scripts/liftoff-board-run.sh` and ended with `restore: ok` and `run: ok` (observed (nanopc-t6, 2026-12-13); the Pi 5 rerun of 2026-12-03 as stated in the 2026-12-03 note; the i.MX95 was not rerun and its report records a hand-repeat). The Pi 4 and Pi 5 2026-11-29 verdict lines are as written in their reports and are not restated here.
- The RK3588 board had no compositor running, no display unit active, and the display-guard found nothing to stop (`DISPLAY-GUARD none`, observed (nanopc-t6, 2026-12-13)).
- The RK3588 and Pi 5 kernels are both 6.18 trees; the Pi 4 kernel is 6.12 and the i.MX95 kernel 6.6. No observed verdict contradicts the 6.18 rules read from source on either 6.18 board (observed (nanopc-t6, 2026-12-13); observed (rpi4, 2026-12-08) for the Pi 4 reading).

## 2. Class counts per board

| Class (`advise` against libliftoff) | RK3588 (observed (nanopc-t6, 2026-12-13)) | Pi 4 (observed (rpi4, 2026-12-08)) | Pi 5 (observed (rpi5, 2026-11-29); same on 2026-12-03) | iMX95 (observed (verdin-imx95, 2026-12-03)) |
| --- | --- | --- | --- | --- |
| Frames | 35 | 35 | 35 | 34 |
| `same-split` | 28 | 30 | 30 | 32 |
| `liftoff-more-planes` | 5 (14, 15, 16, 25, 34) | 4 (22, 23, 25, 28) | 4 (22, 23, 25, 28) | 1 (16) |
| `advise-more-planes` | 1 (24) | 0 | 0 | 0 |
| `not-compared(liftoff-skipped)` | 1 (29) | 1 (29) | 1 (29) | 1 (29) |
| Kernel refusal of a Rust planner's request | 0 | 0 | 0 | 0 |
| Final libliftoff verdict | `accept` on all 34 compared frames (placement partial on 14, 15, 16, 24, 34) | `accept` on all compared frames | `accept` on all 34 compared frames | `accept` on all 33 compared frames |
| `*_stable` | 1 on every frame | 1 on every compared frame | 1 on every frame | 1 on every frame |
| Engine refuses statically (no `TEST_ONLY`) | frames 14, 15, 16, 24, 34 (5, with `NoPlane`) | 22, 23, 28 are the `Static(SCALING)` / `NoPlane{SCALING}` input-constraint frames per the 2026-12-08 note; the full list was not re-read for this page (not measured here) | 22, 23, 24, 28 (4) | 16, 23, 24 (3) |

Reading, with tags:
- RK3588 is the only board with an `advise-more-planes` frame (24, `combo-rotate-90`) and the only one whose `liftoff-more-planes` frames come from the plane count (14, 15, 16, 34) rather than from scaling on a cursor plane. Frame 25 recurs on RK3588, Pi 4 and Pi 5.
- The Pi 4 and Pi 5 counts are identical (observed (rpi4, 2026-12-08); observed (rpi5, 2026-11-29)). The RK3588 counts differ because its linear-buffer planes are four Esmart planes, not 7 (observed (nanopc-t6, 2026-12-13)). Equal or unequal counts say nothing about frames that were not run (**inferred**).

## 3. Disagreements

### 3.1 Per planner pair, per frame family

| Frame family | RK3588 (observed (nanopc-t6, 2026-12-13)) | BCM2711 (observed (rpi4, 2026-12-08)) | BCM2712 (observed (rpi5, 2026-11-29)) | i.MX95 (observed (verdin-imx95, 2026-12-03)) |
| --- | --- | --- | --- | --- |
| `advise` against `Engine` | Same assignment on every frame where both placed all layers (28 frames, plus frame 25 where both dropped the invisible layer). They differ on 14, 15, 16, 24, 34: `advise` accepts with composition, the engine rejects with `NoPlane` | Same on every frame where both placed all layers; differ on the scaling frames 22, 23, 28 (`advise` composes, engine `NoPlane{SCALING}`, input constraint `scaling=none`) | Same as Pi 4 | Same where both placed all layers; engine refuses 16, 23, 24 (observed 2026-12-13) |
| `advise` against libliftoff | Differ on 14, 15, 16, 34 (libliftoff 4 placed, `advise` 3 direct plus target); 24 (`advise` 1 of 2, libliftoff 0 of 2); 25 (libliftoff placed a fully off-screen layer) | Differ on 22, 23, 25, 28 (libliftoff put the layer on cursor 686) | Differ on 22, 23, 25, 28 (cursor 657) | Differ on 16 (libliftoff 6 of 7, no composition layer in the driver) |
| Engine against libliftoff | Engine rejects 14, 15, 16, 24, 34, libliftoff accepts a partial placement | Engine refuses 22, 23, 28 statically; libliftoff accepts | Engine refuses 22, 23, 24, 28 statically | Engine refuses 16, 23, 24 statically |
| Kernel against a Rust planner | no refusal | no refusal | no refusal | no refusal |
| `combo-rotate-90` (24) | `advise` 1 of 2 (layer 1 composed, `TRANSFORM`), engine `NoPlane{TRANSFORM}`, libliftoff 0 of 2. The prediction expected libliftoff to use a Cluster plane: **prediction wrong** for libliftoff | All three compose the layer | All three compose the layer (engine static refusal) | All three compose the layer |
| `combo-off-screen` (25) | libliftoff `placed=2/2` on 75, kernel accepted; Rust planners drop the layer | libliftoff `placed=2/2` on cursor 686 | libliftoff on cursor 657 | All composed the layer (DPU refusal inferred) |
| `combo-unsupported-format-HWLX` (29) | not compared (`skipped:unsupported-format`) | same | same | same |
| Plane choice on `same-split` frames | Rust: lowest Esmart first (57, 63, ...); libliftoff: highest-zpos Esmart first (75, 69, ...). Kernel accepted both | Rust: lowest overlays; libliftoff: cursor 686 / highest zpos first | same (cursor 657 first) | Rust: id order (51, 59, ...); libliftoff: 59 (zpos 2) then 83, 75, 67, 51 |

### 3.2 zpos (S7-3) outcome per board

| Board, date | What the planners wrote and what the kernel did | Tag |
| --- | --- | --- |
| RK3588, 2026-12-13 | Core wrote zpos 0, 1, 2, 3 on Esmart planes whose current zpos is 4 to 7; the kernel accepted every such request. All four `zpos-*` frames and `a-over-b` / `b-over-a` are `same-split`. libliftoff never writes zpos and placed every zpos frame on the Esmarts in their current order. **No frame was core-only**, so the host's S7-3 core-only frames did not recur. A restack inverting the Esmarts' relative order was not exercised. The frame file's `zpos-sparse-3` uses z 0/4/7, all inside 0..7, so G4 (raw values above 7) is not exercised. On-screen order not observed by this run | observed (nanopc-t6, 2026-12-13), `TEST_ONLY`; picture not measured |
| i.MX95, 2026-12-03 | `TEST_ONLY` accepted a client-written zpos on the primary and on the overlays, with the primary above an overlay, and duplicate zpos values on enabled planes (libliftoff 13-16 sent two to five overlays at zpos 1). Out-of-range zpos not sent. On-screen order not observed | observed (verdin-imx95, 2026-12-03) |
| Pi 5, 2026-11-29 | Frames 30-33 `same-split`, 3 of 3 / 2 of 2 accepted by all three planners (the Rust side writes distinct zpos) | observed (rpi5, 2026-11-29) |
| Pi 4, 2026-12-08 | Frames 30-33 `same-split`, 3 of 3 / 2 of 2 accepted by all three planners | observed (rpi4, 2026-12-08) |

### 3.3 Scaling outcome per board (S7-10)

| Board, date | Outcome | Tag |
| --- | --- | --- |
| RK3588, 2026-12-13 | With `scaling=up:0x40000/down:0x40000`, all three planners placed the scaled layer of frames 22 (`combo-upscale-2x`), 23 (`combo-downscale-2x`, 240x135 to 120x67) and 28 (`combo-nv12-upscale-2x`) on an Esmart plane (Rust 63, libliftoff 75), and the kernel accepted each. Cluster scaling not asked: no planner offered a Cluster plane. The host fake-model replay was not rerun for this page | observed (nanopc-t6, 2026-12-13); Cluster scaling not measured |
| Pi 4, 2026-12-08 | The Rust planners did not ask (`scaling=none`); libliftoff put the scaled layer on cursor 686 and the kernel accepted. 2x on the overlays is inferred, not asked | observed (rpi4, 2026-12-08); overlays inferred |
| Pi 5, 2026-11-29 | Same on cursor 657 | observed (rpi5, 2026-11-29); overlays inferred |
| i.MX95, 2026-12-03 | Frames 22 and 28: all three planners placed the scaled layer on an overlay (Rust 51, libliftoff 59), accepted. Frame 23: all composed (refusal inferred from libliftoff's result, no errno logged) | observed (verdin-imx95, 2026-12-03); refusal inferred |

The RK3588 row is the first where the Rust planners themselves asked the kernel about scaling and got an accept; on the other three boards the scaling frames were an input-constraint or profile question.

### 3.4 The plane-count case

| Board, date | Frame and result | Tag |
| --- | --- | --- |
| RK3588, 2026-12-13 | Frames 14-16 (5, 6, 7 layers) and 34 `combo-8-layers-beyond-planes`: `advise` 3 direct planes plus the composition target on 57; engine `NoPlane` (`OUTPUT\|FORMAT\|IN_USE` on 14-16, `OUTPUT\|IN_USE` on 34); libliftoff `accept` with `placed=4/5`, `4/6`, `4/7`, `4/8`, all on Esmart 57-75. 7 planes reach CRTC 81. No accepted request had more than 4 planes; the 4-plane ceiling (B2 / R1) is **consistent but not discriminated**, because no planner reached a fifth plane. Why libliftoff took no Cluster plane is open (report §5.2 row B4) | observed (nanopc-t6, 2026-12-13); ceiling open |
| Pi 4, 2026-12-08 | Frame 34 `combo-16-layers-beyond-planes`: 16 of 16 layers accepted by all three planners, layer 15 on cursor 686; no plane-count, UPM or dlist refusal | observed (rpi4, 2026-12-08) |
| Pi 5, 2026-11-29 | Frame 34 `combo-14-layers-beyond-planes`: 14 of 14 accepted. The frames differ in size from the Pi 4's | observed (rpi5, 2026-11-29) |
| i.MX95, 2026-12-03 | Frame 16 `combo-7-layers-beyond-planes`: libliftoff placed 6 of 7 and left layer 0 out (no composition layer in the driver); `advise` reserves plane 31 for the composed buffer; engine refuses statically | observed (verdin-imx95, 2026-12-03) |

### 3.5 No-primary CRTC state (RK3588 only)

On every all-Esmart frame the Rust request turns off the Cluster primary 33 and the kernel accepted it, e.g. frame 10 `combo-1-layer-full` on Esmart 57 alone (observed (nanopc-t6, 2026-12-13)). So VOP2 on `6.18.55` accepted a CRTC state with planes and no primary plane in `TEST_ONLY`. No picture was checked. No other board's report states this case (not measured in those runs).

### 3.6 Prediction against run (RK3588)

The prediction held for every `advise` row and every engine row, and for the libliftoff placement counts of 33 of 34 compared frames. It was wrong for `combo-rotate-90`, and its reason B4 (libliftoff may use Cluster planes) did not show. `zpos-sparse-3` used another shape than assumed (observed (nanopc-t6, 2026-12-13); report §5.2). For libliftoff's partial placements the prediction counted a reject and the runner prints `accept` with `placed=4/n`: a wording difference, as in the Pi 4 report (observed (nanopc-t6, 2026-12-13); observed (rpi4, 2026-12-08)).

## 4. Timings side by side

Wall time around one call including its `TEST_ONLY` checks, release builds; medians over 100 iterations for the Rust planners; libliftoff is the driver's single run per frame (no median, no p99). Every cell carries its board and date. Boards differ in CPU, clock policy, kernel, frame set and plane count, so **no cross-board speed statement is made**.

| Quantity | RK3588, observed (nanopc-t6, 2026-12-13) | Pi 4, observed (rpi4, 2026-12-08) | Pi 5, observed (rpi5, 2026-11-29) and (rpi5, 2026-12-03) | iMX95, observed (verdin-imx95, 2026-12-03) |
| --- | --- | --- | --- | --- |
| `advise` median, 1 layer | 11.4-11.7 µs | within 74.0-109.7 µs (1-7 layers) | within 11.8-29.1 µs (2026-11-29) | 32.3-33.2 µs |
| `advise` median, 2 layers | 14.3-23.3 µs (frames 0, 20, 21, 24, 26, 28: 22.2-23.3 µs, cause not checked) | 80.7-85.5 µs | frames 0-7: 23.7-24.2 µs (2026-11-29), 15.0-15.6 µs (2026-12-03) | 41.5-55.1 µs (one outlier 80.9 µs) |
| `advise` median, 3 / 4 layers | 16.9-17.2 µs / 19.8 µs | within 74.0-109.7 µs (1-7 layers) | within 11.8-29.1 µs (2026-11-29) | within 32.3-121.2 µs (1-7 layers) |
| `advise` median, 5 / 6 / 7 / 8 layers (with composition) | 58.3 / 94.5 / 139.7 / 153.1 µs | frame set has 16 layers: 163.9 µs | 14 layers: 57.8 µs (2026-11-29 and 2026-12-03) | 7 layers: up to 121.2 µs (frame 16) |
| `Engine::plan+validate` median, 1-4 layers | 11.7-12.0 µs (1), 14.9-23.3 µs (2), 17.6-17.8 µs (3), 20.7 µs (4) | 74.4-113.7 µs (1-7 layers) | 12.2-30.9 µs (2026-11-29); 12.5-31.6 µs (2026-12-03) | 33.0-105.3 µs |
| Engine rejects (static, no accepted `TEST_ONLY`) | 2.0-11.7 µs (frames 14, 15, 16, 24, 34; frames 14-16 engine validate 9.3, 10.5, 11.7 µs) | 4.7-5.7 µs | 3.4-3.9 µs (2026-11-29); 3.4-4.1 µs (2026-12-03) | 5.7-9.0 µs |
| Highest p99 | 158.1 µs (`advise`, frame 34) | 202.3 µs (`advise`, frame 0) | 70.8 µs (2026-11-29) | 169.2 µs (`advise`, frame 16) |
| libliftoff `apply`, 1 layer | 0.016-0.028 ms | not measured in the cited line (1-2 layers: 0.11-0.39 ms) | 30-144 µs (1-2 layers, 2026-11-29) | 59 µs |
| libliftoff `apply`, 2 layers | 0.12-0.19 ms (frames 0-9, first of the run); 0.037-0.042 ms (later) | 0.11-0.39 ms, frame 5 1.88 ms | 30-144 µs (2026-11-29) | 59-305 µs |
| libliftoff `apply`, 3 / 4 layers | 0.052-0.053 ms / 0.068 ms | 0.99-1.75 ms / 15.7 ms | 0.37-0.56 ms, up to 0.61 ms (2026-12-03) / 8.3 ms (2026-11-29), 8.7 ms (2026-12-03) | 325-334 µs / 1.07 ms |
| libliftoff `apply`, 5 layers | 1.68 ms | 227.7 ms | 91.4 ms (2026-11-29); 107.6 ms (2026-12-03) | 3.40 ms |
| libliftoff `apply`, 6 layers | 4.63 ms | 3.28 s | 1.35 s (2026-11-29); 1.39 s (2026-12-03) | 6.38 ms |
| libliftoff `apply`, 7 layers | 11.02 ms | 44.84 s | 18.87 s (2026-11-29); 19.43 s (2026-12-03) | 6.30 ms |
| libliftoff `apply`, many layers | 0.141 ms at 8 layers | 9.49 s at 16 layers | 4.00 s at 14 layers (2026-11-29); 4.10 s (2026-12-03) | not measured |
| libliftoff last `TEST_ONLY` alone | 48.4-56.0 µs (frames 0-9); 7.6-17.8 µs (rest) | 46.5-104.0 µs | 17.8-44.5 µs (2026-11-29); 18.4-45.4 µs (2026-12-03) | 26.4-80.2 µs |

Reading, with tags:
- The RK3588 board's CPU governor was `ondemand`, not pinned, on a 4+4 big.LITTLE part, and the board had been up 7 min (observed (nanopc-t6, 2026-12-13)). The Pi 4 governor was also `ondemand` (observed (rpi4, 2026-12-08)). The Pi 5 and i.MX95 CPU state is not recorded in the cited lines (not measured). Whether clock policy explains any difference is **not measured**.
- libliftoff's search time grows steeply with layer count on both Broadcom boards (7 layers: 44.84 s on the Pi 4, 2026-12-08; 19.43 s on the Pi 5, 2026-12-03). On the RK3588 the same shapes took milliseconds (7 layers: 11.02 ms, 2026-12-13), and on the i.MX95 6.30 ms (2026-12-03). On RK3588 only 4 Esmart planes were usable by libliftoff in this run and the search ended at 4 placed; different usable plane counts make the search spaces different (**inferred**).
- On RK3588, the Pi 4 and the Pi 5 the 7-layer frame took longer than the largest frame (RK3588: 11.02 ms against 0.141 ms at 8 layers, 2026-12-13). The RK3588 report reads this as libliftoff's search stopping once every plane it can use is taken (**inferred**, not checked); the other reports read it as early exit once every layer is placed (**inferred**).
- Rust-planner times are of one call in a `TEST_ONLY`-only session; they are not the M1 `Engine::validate` figure of a committing harness. A libliftoff median over repeated runs is **not measured**. Planner time inside a compositor, CPU, memory and power: **not measured**.
- The RK3588 timings of frames 0-9 for libliftoff are higher than for later two-layer frames; this is the first part of one run (observed (nanopc-t6, 2026-12-13)); the cause was not investigated.

## 5. Proposed status changes

**Proposed only. This page edits neither `docs/open-issues.md` nor `docs/platform-capabilities.md`.** The planner decides afterwards, and checks first that no open plan is changing those files. Current text is quoted from the tip this page was written against (`58d63c66`). Tags: **observed**, **read-from-source**, **inferred**. Every proposed figure is observed (nanopc-t6, 2026-12-13) unless marked.

### 5.1 docs/open-issues.md

**Row WP5-04** (line 68). Current text:

> `| WP5-04 | No cross-check of the planner against libliftoff on a shared topology; the observed i.MX95 topology (M1 WP0) is the natural input (W5-05, W5-06) | same, sections 4, 6 | Dev-only test harness over capability dumps; compare accepted frames |`

The current row predates every board report. The earlier draft in `liftoff-board-comparison-2026-12-03.md` §6 was not applied. Proposed text, covering the four boards (tag: observed for the board counts, host for the fake-model results):

> `| WP5-04 | **Host done; board `TEST_ONLY` runs done on four boards.** The cross-check against libliftoff `c4226a7` runs on a host ([report](liftoff-crosscheck-report.md); observed host) and on four real devices, every one `TEST_ONLY` only: Pi 5 35 frames, observed (rpi5, 2026-11-29) and rerun (rpi5, 2026-12-03); Verdin iMX95 34 frames, observed (verdin-imx95, 2026-12-03); Pi 4 35 frames, observed (rpi4, 2026-12-08); NanoPC-T6 (RK3588) 35 frames, observed (nanopc-t6, 2026-12-13): `same-split` 28, `liftoff-more-planes` 5, `advise-more-planes` 1, `not-compared` 1. No request a Rust planner sent was refused by the kernel on any board. RK3588 answers: VOP2 accepted a CRTC state with no primary plane, core-written zpos 0-3 on the Esmart planes, and 2x up, 2x down and NV12 2x up on an Esmart plane; the 4-plane ceiling and Cluster-plane use by libliftoff are not settled. See [`liftoff-board-comparison-2026-12-13.md`](liftoff-board-comparison-2026-12-13.md). Not in CI; portability evidence outside M1-M3, counts toward no milestone | [`liftoff-board-comparison-2026-12-13.md`](liftoff-board-comparison-2026-12-13.md) | The 450 generated frames on a board; why libliftoff takes no Cluster plane on RK3588 (`driver_real --verbose`, report §5.3 L-a); the same cross-check on the OK3572-C (RK3572) once plan #429 releases it; a frame that can reach a fifth plane on RK3588 (AFBC buffers, L-d); fair repeated timing |`

Tag: observed (the four board runs); the "not settled" items are open.

**Row WP5-06** (line 70). Current text:

> `| WP5-06 | The SoW §4.1 justification for not reusing libliftoff is a desk argument, with no measurement of either planner on hardware (W5-08). No measured advantage is claimed | same, section 7 | Benchmarks from the M1 board runs plus the cross-check in WP5-04 |`

Proposed: keep the current text and append to the first cell, after "No measured advantage is claimed":

> `Observed single-run wall times per frame on four boards, with the Rust planners' medians over 100 iterations and libliftoff's `apply` once per frame (no median): Pi 5 (rpi5, 2026-11-29 and 2026-12-03), Verdin iMX95 (verdin-imx95, 2026-12-03), Pi 4 (rpi4, 2026-12-08), NanoPC-T6 (nanopc-t6, 2026-12-13); [comparison](liftoff-board-comparison-2026-12-13.md) §4. Governor `ondemand`, not pinned, on the two boards that record it; no cross-board speed statement; no advantage claimed. A repeated libliftoff timing, a compositor workload, CPU, memory and power: not measured.`

and in the last cell append `; benchmark evidence for the proposal after the OK3572-C cross-check`. Tag: observed (the times); not measured (the rest).

### 5.2 docs/platform-capabilities.md, section "Rockchip RK3588 (VOP2, NanoPC-T6)" (starts at line 885)

Each item gives the current text, the proposed text and the tag. Line numbers are those at `58d63c66`.

| Line | Current text | Proposed text | Tag |
| --- | --- | --- | --- |
| After the "Display client" / "Board state afterwards" rows of "RK3588, observed" (lines 922-923); new row | none | `\| `TEST_ONLY` cross-check against libliftoff (35 frames) \| `scripts/liftoff-board-run.sh` on the NanoPC-T6, kernel `6.18.55-current-rockchip64`, `card0` = `rockchip`, libliftoff `c4226a7`: `same-split` 28, `liftoff-more-planes` 5 (frames 14, 15, 16, 25, 34), `advise-more-planes` 1 (frame 24), `not-compared` 1 (frame 29). No request sent by `advise` or `Engine` was refused by the kernel; libliftoff's final verdict `accept` on all 34 compared frames. Only the four Esmart planes 57, 63, 69, 75 were used by any planner; the Rust planners could not use the Cluster planes (`FORMAT`, no linear pair in `IN_FORMATS`) and libliftoff did not (cause not established). Picture: not measured. Portability evidence outside M1-M3, counts toward no milestone \| observed 2026-12-13 (`docs/liftoff-board-nanopc-t6-2026-12-13.md`, raw files in `docs/liftoff-board-nanopc-t6-2026-12-13/`); comparison `docs/liftoff-board-comparison-2026-12-13.md` \|` | observed |
| New row, same place | none | `\| CRTC with no primary plane, `TEST_ONLY` \| Requests that turn off Cluster primary 33 and place layers on Esmart planes only (e.g. one layer on 57) were accepted on every all-Esmart frame (frames 0-13, 17-23, 25-28, 30-33). No picture checked \| observed 2026-12-13 (`docs/liftoff-board-nanopc-t6-2026-12-13.md` §4, §5.2 row G1/NP) \|` | observed |
| New row, same place | none | `\| zpos written by core, `TEST_ONLY` \| Core wrote zpos 0, 1, 2, 3 on Esmart planes whose current zpos was 4 to 7 (up to 4 planes on CRTC 81); every request accepted. No frame inverted the Esmarts' relative order; the on-screen order was not observed \| observed 2026-12-13 (`docs/liftoff-board-nanopc-t6-2026-12-13.md` §5.2 row S7-3) \|` | observed; on-screen order not measured |
| New row, same place | none | `\| 2x scaling on Esmart planes, `TEST_ONLY`, by the planners \| 2x up (XR24), 2x down (240x135 to 120x67) and 2x NV12 up placed on Esmart 63 (Rust) and 75 (libliftoff) with `scaling=up:0x40000/down:0x40000`; all accepted. Cluster scaling in a planner frame: not measured \| observed 2026-12-13 (`docs/liftoff-board-nanopc-t6-2026-12-13.md` §4, §5.2) \|` | observed |
| New row, same place | none | `\| Planner and libliftoff wall time on the NanoPC-T6 \| `advise` median 11.4-11.7 µs for 1 layer, 14.3-23.3 µs for 2, 58.3 / 94.5 / 139.7 / 153.1 µs for 5 / 6 / 7 / 8 layers (with composition); `Engine::plan+validate` 11.7-23.3 µs for 1-2 layers; libliftoff `apply` once per frame 0.016-0.19 ms for 1-2 layers, 4.63 ms at 6, 11.02 ms at 7, 0.141 ms at 8. Governor `ondemand`, not pinned; one boot; no median for libliftoff; no advantage claimed \| observed 2026-12-13 (`docs/liftoff-board-nanopc-t6-2026-12-13.md` §4); cause of the slower frames not measured \|` | observed |
| 915, row "Simultaneous windows on one CRTC (`TEST_ONLY`)" | `...every sampled set of k = 5 and 6 (five per k) and the single k = 7 set refused with `EINVAL`...  The cause of the k = 5 refusal is not identified...` | Append: `The 2026-12-13 cross-check accepted no request with more than 4 planes, and no planner reached a fifth plane (the Rust planners cannot use Cluster planes for linear buffers; libliftoff stopped at 4 placed), so it neither confirms nor contradicts the refusal at 5.` | observed 2026-12-13 for the accepted counts; the refusal cause stays open |
| 1034, row "Per-CRTC layer budget" (read from source) | `...which fits the refusal at 5; whether the board counts two ports with one output connected was not read from its device tree...` | No text change. The 2026-12-13 run is consistent with a 4-plane budget but does not discriminate (no 5-plane request). Add `Not discriminated by the 2026-12-13 cross-check (observed 2026-12-13).` | read-from-source (unchanged); observed (consistency only) |
| 1043, "RK3588, inferred", bullet "Consequence. With the generic profile no plane the planner sees as Primary has a linear format..." | `...a frame of dumb buffers placed by the planner can use only the four Esmart windows. inferred ...` | Change the tag to `observed 2026-12-13 for the planners` and add: `On 2026-12-13 every plane used by `advise`, `Engine` and libliftoff on 35 synthetic dumb-buffer frames was an Esmart plane (57, 63, 69, 75); the Rust planners named `FORMAT` for the Cluster planes. Why libliftoff took no Cluster plane is not established.` | observed (planner side); the libliftoff cause open |
| 1049, "RK3588, not measured", first bullet | `A second active output ..., AFBC buffers (dumb buffers are linear), YUV formats, scaling on a committed frame (every scale request was `TEST_ONLY`), and the visible effect of rotation: not measured.` | Append: `Also not measured after the 2026-12-13 cross-check: Cluster-plane use by libliftoff (cause open), a 5-plane request, Cluster scaling in a planner frame, the picture of a no-primary CRTC state, and the on-screen order of core-written zpos values.` | not measured |
| 1038-1047, "RK3588, inferred" | none | New bullet: `A rerun of `driver_real --verbose` on `combo-1-layer-full` would show why libliftoff placed that frame on Esmart 75 and not on primary 33. inferred (lead L-a, `docs/liftoff-board-nanopc-t6-2026-12-13.md` §5.3)` | inferred |

No change is proposed to the read-from-source rows of the RK3588 section except the one tag note above.

## 6. Next steps

1. The same cross-check on the OK3572-C (RK3572) once plan #429 releases it. This note does not use that board, the Armadillo X2 or the Verdin AM62P.
2. Benchmark evidence for WP5-06: repeated libliftoff timing with a median, the same time budget on both planners, and a compositor workload. No such figure exists yet; every libliftoff time above is one run per frame (**not measured**).
3. Leads from the RK3588 report §5.3 (not done here): L-a rerun `driver_real --verbose` on `combo-1-layer-full` (`TEST_ONLY` only) to see why libliftoff skips the Cluster planes; L-b whether core should treat LINEAR as allowed on RK3588 Cluster planes; L-c `real.rs` has no RK3588 profile; L-d a frame with AFBC buffers to test the 4-plane limit.
4. The planner applies or defers the edits of §5 after checking that no open plan changes `docs/open-issues.md` or `docs/platform-capabilities.md`.

## 7. What this note does not claim

- **Portability evidence only. No M1, M2 or M3 claim and no hardware milestone.** `TEST_ONLY` answers are not the SoW §10 hardware tests.
- No picture was checked on the NanoPC-T6 (observed (nanopc-t6, 2026-12-13)); a `TEST_ONLY` accept is not a picture.
- No speed or quality advantage of either planner, and no cross-board speed ranking.
- No generalisation beyond the frames run: one board, kernel and boot per column; every RK3588 buffer was linear.
- No run and no board access for this page. No address, host name, serial number or credential is in it.
