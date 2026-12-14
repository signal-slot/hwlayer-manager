# libliftoff cross-check: RK3572, STM32MP257F-DK and Verdin AM62P added to the 2026-12-13 comparison (pre-fix harness), note of 2026-12-14

Extends [`liftoff-board-comparison-2026-12-13.md`](liftoff-board-comparison-2026-12-13.md) (RK3588, BCM2711, BCM2712, i.MX95) with three runs that were made after it, and with the NanoPC-T6 repeated-timing page where it updates the RK3588 timings. It adds no run and no measurement: every figure below is copied from a cited report (report and section given), with that report's board and date. Nothing here touched a board. The three older comparison notes ([`liftoff-board-comparison-2026-12-03.md`](liftoff-board-comparison-2026-12-03.md), [`liftoff-board-comparison-bcm2711-2026-12-08.md`](liftoff-board-comparison-bcm2711-2026-12-08.md), [`liftoff-board-comparison-2026-12-13.md`](liftoff-board-comparison-2026-12-13.md)) are not changed.

Reports cited (all in this repository):
- Forlinx OK3572-C (RK3572 / VOP2), run of 2026-12-13: [`liftoff-board-ok3572-c-2026-12-13.md`](liftoff-board-ok3572-c-2026-12-13.md) (cited "OK3572-C §n").
- STM32MP257F-DK (ST LTDC), run of 2026-12-13: [`liftoff-board-stm32mp257f-dk-2026-12-13.md`](liftoff-board-stm32mp257f-dk-2026-12-13.md) ("DK §n").
- Verdin AM62P (TI tidss, A53 Linux path), run of 2026-12-14: [`liftoff-board-verdin-am62p-2026-12-14.md`](liftoff-board-verdin-am62p-2026-12-14.md) ("AM62P §n").
- NanoPC-T6 (RK3588), lead L-a and repeated timings of 2026-12-14: [`liftoff-board-nanopc-t6-2026-12-14.md`](liftoff-board-nanopc-t6-2026-12-14.md) ("T6-b §n"); first run of 2026-12-13: [`liftoff-board-nanopc-t6-2026-12-13.md`](liftoff-board-nanopc-t6-2026-12-13.md) (as cited by the 2026-12-13 comparison, "T6-a").
- Older four boards: as cited by the 2026-12-13 comparison ("cmp-12-13 §n"): Pi 4 [`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md), Pi 5 [`liftoff-board-rpi5-2026-11-29.md`](liftoff-board-rpi5-2026-11-29.md) and [`liftoff-board-rpi5-rerun-2026-12-03.md`](liftoff-board-rpi5-rerun-2026-12-03.md), Verdin iMX95 [`liftoff-board-imx95-2026-12-03.md`](liftoff-board-imx95-2026-12-03.md).

**All results here are portability evidence outside milestones M1-M3. They are never claimed for a milestone, and no hardware milestone is claimed.** The Verdin AM62P run is the A53 Linux path only; it is not M3 evidence (the R5F path was not used, AM62P §intro). Each board run is `TEST_ONLY` only, on synthetic frame shapes, one board, one kernel, one boot. No advantage of either planner is claimed, and no cross-board speed statement is made.

Tags on every figure: **observed (board, date)**, **read from source**, **inferred**, **not measured**. A figure keeps the tag, board and date of the report it comes from. A count or comparison derived on this page from cited cells is labelled **inferred** (derived here). The three planners are libliftoff's own allocation through `TEST_ONLY`, `composition_core::advise`, and `Engine::plan` + `validate`. Classes compare `advise` with libliftoff.

## 0. The harness used for every run on this page

**Every run on this page used the harness as it was before the 2026-12-14 fixes.** Three gaps are known from the OK3572-C report (OK3572-C §5.4, leads L-a to L-c, each read from source in that report):

- **No composition layer.** `driver_real` never calls `liftoff_output_set_composition_layer` (`c/real/PROTOCOL-real.md`). A frame with more layers than planes is a split for `advise` and a partial placement for libliftoff, and the two answers are not comparable pictures (OK3572-C §5.1; AM62P and the older reports say the same for their plane-count frames).
- **Strict edge rule in the fake model.** The fake model refuses fully and partly off-screen destinations that the VOP2 driver accepts (frames 25 and 26; OK3572-C §5.2, fake replay of 2026-12-13, host).
- **First-plane scaling for every plane.** `real` takes the first `scaling=` of the frame file and applies it to every plane, the cursor included (OK3572-C §5.4 L-c). The `real` headers of the runs show it: OK3572-C `up:0x80000/down:0x80000` (plane 59's 8x), DK `up:0xffffffff/down:0x10000`, AM62P `up:0x100000/down:0x40000` (from plane 41's line), RK3588 `up:0x40000/down:0x40000` (OK3572-C §1; DK §1; AM62P §1; cmp-12-13 §1).

Build commits as stated by the reports (read from source, the reports' version tables): OK3572-C `a3f124fea0ec` (OK3572-C §1), DK `82d7e0eb4a01` (DK §1), AM62P and NanoPC-T6 2026-12-14 `a5dd97cf72c1` (AM62P §1; T6-b §1, which also states no change in `tools/liftoff-crosscheck/src` or `c` against the 2026-12-13 build). That none of these builds contains the fixes follows from the fixes being dated 2026-12-14 after them; the older boards' builds are earlier still (**inferred**). The effect of each gap on each board is stated where it matters below; where it is not stated in a cited report it is **not measured**.

The runs made with the fixed harness are not on this page yet: see §7.

## 1. Kernel and driver per board

| Item | OK3572-C, RK3572 | STM32MP257F-DK | Verdin AM62P | NanoPC-T6, RK3588 (repeat) |
| --- | --- | --- | --- | --- |
| Run date | 2026-12-13 | 2026-12-13 (board clock 2026-12-10) | 2026-12-14 | 2026-12-14 (first run 2026-12-13) |
| Kernel | `6.12.58` (Forlinx vendor kernel) | `6.6.129` | `6.6.138-7.6.1` (Toradex vendor kernel, Torizon OS 7.6.1) | `6.18.55-current-rockchip64`, as on 2026-12-13 |
| KMS driver, node | `rockchip` 4.0.0, `/dev/dri/card0` | `stm` 1.0.0, `/dev/dri/card0` | `tidss` 1.0.0, `/dev/dri/card0` | `rockchip` 1.0.0, `/dev/dri/card0` |
| Frame file | `ok3572-c-rk3572.xcheck`, 35 frames, `output=94` | `stm32mp257f-dk.xcheck`, 35 frames, `output=41` | `verdin-am62p.xcheck`, 35 frames, `output=38`, rebuilt at 1024x600 | `nanopc-t6-rk3588.xcheck`, 35 frames, `output=81` |
| Output used | CRTC 94, HDMI-A-1, 1920x1080 @ 60 Hz | CRTC 41, HDMI-A-1 (via DSI and ADV7535), 1920x1080 | CRTC 38, LVDS-1, 1024x600 @ 58.843 Hz | CRTC 81, HDMI-A-1, 1920x1080 |
| `real` options | `profile=Generic scaling=up:0x80000/down:0x80000` | `profile=Generic scaling=up:0xffffffff/down:0x10000` | `profile=Generic scaling=up:0x100000/down:0x40000` | as 2026-12-13 (`up:0x40000/down:0x40000`) |
| Planes the device lists | 8 (59, 106, 149, 167, 184, 203, 77, 124); 5 on CRTC 94: primary 59, overlays 149, 167, 184, cursor 77 | 3 (34, 42, 49), all on CRTC 41 | 2 (31 primary, 41 overlay), both on CRTC 38 | 8; 7 reach CRTC 81 |
| libliftoff pin | `c4226a7` (v0.5.0) | `c4226a7` | `c4226a7` | `c4226a7` |
| Blend enum from the device | `opaque=2 premul=0 coverage=1` | same numbers; no plane has the property, kernel numbering used | same numbers; the enum has premul and coverage only, so `opaque=2` is outside it | `opaque=2 premul=0 coverage=1` |
| Governor | `schedutil`, not pinned, 8 CPUs | `schedutil`, not pinned, 2 cores | `schedutil`, not pinned, 4 cores | `ondemand`, not pinned, 8 cores (4 A55 + 4 A76) |
| Display state at the run | no compositor running; nothing stopped | Weston stopped by `display-guard.sh`, restored (`restore exit 0`) | container `slint-fx-demo` stopped and started again; Torizon boot chain kept, one boot | no compositor, `DISPLAY-GUARD none` |
| Verdict lines | `restore: ok`, `run: ok` | `restore: ok`, `run: ok` | `restore: ok`, `run: ok` | `restore: ok`, `run: ok` on 21 of 21 runner runs |
| Tag | observed (ok3572-c, 2026-12-13); OK3572-C §1, §3 | observed (stm32mp257f-dk, 2026-12-13); DK §1, §3 | observed (verdin-am62p, 2026-12-14); AM62P §1, §3 | observed (nanopc-t6, 2026-12-14); T6-b §1, §2 |

For the four boards of the 2026-12-13 comparison (kernels `6.18.55-current-rockchip64`, `6.12.62+rpt-rpi-v8`, `6.18.50+rpt-rpi-2712`, `6.6.157-7.8.0`; drivers `rockchip`, `vc4`, `vc4`, `imx95-dpu`) see cmp-12-13 §1, copied unchanged.

Notes:
- OK3572-C: DSI-1 (CRTC 141, 1024x600) was connected too and used by no frame; no Cluster sub-window plane is registered (OK3572-C §1, §5.3; the reason was not read). Window names for plane ids are **inferred** in that report (OK3572-C §2).
- DK: the `stm` run had no libliftoff result at all (§2, §3). Every Rust `TEST_ONLY` there also enabled CRTC 41 at 1920x1080 with `ALLOW_MODESET`, because real mode never sets `modeset_done` without a real commit (read from source, `crates/composition-drm/src/lib.rs:1206-1234`; DK §4). On the AM62P the CRTC was already lit at the same mode, so the same writes ask for no change (AM62P §4; that they cost nothing measurable is inferred there).
- AM62P: a Verdin AM62P was used by the cited run only; this note uses no board. Its prediction page matched on 35 of 35 frame verdicts; the mechanism of core's zpos writes, the blend numbering note and the kernel version of the prediction were wrong (observed (verdin-am62p, 2026-12-14); AM62P §5.0, §5.5).
- NanoPC-T6 2026-12-14: same unit, kernel and frame file as 2026-12-13; 21 runner runs gave the same verdicts, assignments and classes (observed (nanopc-t6, 2026-12-14); T6-b §2, §4.1).

## 2. Class counts per board

| Class (`advise` against libliftoff) | RK3588 (observed (nanopc-t6, 2026-12-13); same in 21 runs on 2026-12-14) | Pi 4 (observed (rpi4, 2026-12-08)) | Pi 5 (observed (rpi5, 2026-11-29)) | iMX95 (observed (verdin-imx95, 2026-12-03)) | RK3572 (observed (ok3572-c, 2026-12-13)) | STM32MP257F-DK (observed (stm32mp257f-dk, 2026-12-13)) | AM62P (observed (verdin-am62p, 2026-12-14)) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Frames | 35 | 35 | 35 | 34 | 35 | 35 | 35 |
| `same-split` | 28 | 30 | 30 | 32 | 30 | 0 | 0 |
| `liftoff-more-planes` | 5 (14, 15, 16, 25, 34) | 4 (22, 23, 25, 28) | 4 (22, 23, 25, 28) | 1 (16) | 4 (15, 16, 25, 34) | 0 | 0 |
| `advise-more-planes` | 1 (24) | 0 | 0 | 0 | 0 | 0 | 34 |
| `not-compared(liftoff-skipped)` | 1 (29) | 1 (29) | 1 (29) | 1 (29) | 1 (29) | 35 (34 `skipped:crtc-inactive`, frame 29 `skipped:unsupported-format`) | 1 (29) |
| Kernel refusal of a final Rust-planner request | 0 | 0 | 0 | 0 | 0 | 0 on 33 of 34 compared frames; the only kernel `EINVAL`s are on frame 28 (4 in `advise`'s tries, 2 in the engine's) | 0 |
| Final libliftoff verdict | `accept` on all 34 compared frames | `accept` on all compared | `accept` on all 34 compared | `accept` on all 33 compared | `accept` on all 34 compared; 13 of its trial commits were refused (§4) | not run | `accept` on all 34 it ran; placed 0 layers on 31 frames, 1 layer on frames 9, 20, 21 |
| `*_stable` | 1 on every frame | 1 on every compared | 1 on every frame | 1 on every frame | 1 on all 68 Rust timing lines | 1 on every frame | 1 on every frame |
| Engine refuses (`Engine::validate`) | 14, 15, 16, 24, 34 (5, `NoPlane`) | 22, 23, 28 (static) | 22, 23, 24, 28 | 16, 23, 24 | 15, 16, 24, 34 (4; static, `NoPlane`) | 10: 13-16, 34 (`NoPlane{IN_USE}`), 19, 21 (`BLEND`), 23 (`SCALING`), 24 (`TRANSFORM`), 28 (`BackendRejected`, after two kernel `EINVAL`) | 11: 12-16, 30, 31, 32, 34 (`NoPlane{IN_USE}`), 19 (`BLEND`), 24 (`TRANSFORM`); all static |
| Tag | cmp-12-13 §2 | cmp-12-13 §2 | cmp-12-13 §2 | cmp-12-13 §2 | OK3572-C §4 | DK §4 | AM62P §4, §5.1 |

The older four columns are copied unchanged from cmp-12-13 §2 (its Pi 4 engine row was not re-read there and is copied as it stands). The Pi 4 and Pi 5 frame lists come from the same table.

Reading, with tags:
- **The three new boards fall into three different shapes, and none of the shapes is a planner result.** RK3572: the same counts as BCM2711 and BCM2712 (30 / 4 / 0 / 1) on other frames, because it has 5 planes on the output, so the plane-count frames 15, 16, 34 move to `liftoff-more-planes` (observed (ok3572-c, 2026-12-13); OK3572-C §4). DK: libliftoff did not run on any frame, because `driver_real` skips a frame on an inactive CRTC and the CRTC had no mode once Weston was stopped (observed (stm32mp257f-dk, 2026-12-13); DK intro, §5.2; the cause of the missing mode is inferred there). AM62P: 34 `advise-more-planes` is the encoding effect of `driver_real` asking for blend value 2, which the tidss enum lacks, so libliftoff placed no opaque layer (observed (verdin-am62p, 2026-12-14); AM62P §5.2; mechanism read from source, no libliftoff log captured). The AM62P and DK counts therefore say nothing about libliftoff's allocation on those drivers (AM62P §7; DK §7).
- **RK3572 is the first board where the cursor plane takes ordinary layers and the kernel limit is observed**: frame 14 was accepted 5/5 by all three planners on 59, 149, 167, 184 and 77 (observed (ok3572-c, 2026-12-13); OK3572-C §4).
- Derived here (**inferred**): of the 5 boards on which libliftoff ran on 34 or 33 frames (RK3588, Pi 4, Pi 5, iMX95, RK3572), no kernel refusal of a Rust planner's final request was observed on any; on the two boards where libliftoff did not run (DK) or could place no opaque layer (AM62P) the only Rust-side kernel refusals are the six `EINVAL`s of DK frame 28. Equal counts say nothing about frames not run.

## 3. Per-frame verdict matrix (class per frame)

Class of each frame as printed or listed in the cited reports (observed (board, date) as in the column heads of §2). Frame numbers and names are those of the OK3572-C and NanoPC-T6 files (OK3572-C §4). The DK and AM62P files differ in the plane-count frames: DK frames 13-16 are `combo-4-layers` to `combo-7-layers` and frame 34 `combo-4-layers-beyond-planes`; AM62P frames 12-16 are `combo-3-layers` to `combo-7-layers` and frame 34 `combo-3-layers-beyond-planes` (DK §4, §5.1; AM62P §4, §5.1). The Pi 4 and Pi 5 files name frame 34 `combo-16-layers-beyond-planes` and `combo-14-layers-beyond-planes` (cmp-12-13 §3.4). Class abbreviations: `liftoff-more` = `liftoff-more-planes`, `advise-more` = `advise-more-planes`.

| # | Frame | RK3588 | Pi 4 | Pi 5 | iMX95 | RK3572 | STM32MP257F-DK | AM62P |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | `two-planes` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 1 | `rotate` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 2 | `move-0` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 3 | `move-900` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 4 | `move-1800` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 5 | `move-2700` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 6 | `a-over-b` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 7 | `b-over-a` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 8 | `alpha-plane` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 9 | `alpha-pixel` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 10 | `combo-1-layer-full` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 11 | `combo-2-layers` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 12 | `combo-3-layers` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 13 | `combo-4-layers` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 14 | `combo-5-layers` | liftoff-more | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 15 | `combo-6-layers` | liftoff-more | same-split | same-split | same-split† | liftoff-more | not-compared | advise-more |
| 16 | `combo-7-layers` | liftoff-more | same-split | same-split | liftoff-more | liftoff-more | not-compared | advise-more |
| 17 | `combo-1-layer-partial` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 18 | `combo-plane-alpha-50` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 19 | `combo-argb-opaque` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 20 | `combo-blend-premultiplied` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 21 | `combo-blend-coverage` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 22 | `combo-upscale-2x` | same-split | liftoff-more | liftoff-more | same-split† | same-split | not-compared | advise-more |
| 23 | `combo-downscale-2x` | same-split | liftoff-more | liftoff-more | same-split† | same-split | not-compared | advise-more |
| 24 | `combo-rotate-90` | advise-more | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 25 | `combo-off-screen` | liftoff-more | liftoff-more | liftoff-more | same-split† | liftoff-more | not-compared | advise-more |
| 26 | `combo-partly-off-screen` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 27 | `combo-nv12` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 28 | `combo-nv12-upscale-2x` | same-split | liftoff-more | liftoff-more | same-split† | same-split | not-compared | advise-more |
| 29 | `combo-unsupported-format-HWLX` | not-compared | not-compared | not-compared | not-compared | not-compared | not-compared | not-compared |
| 30 | `zpos-distinct-3` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 31 | `zpos-inverted-3` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 32 | `zpos-sparse-3` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 33 | `zpos-bg-on-top-2` | same-split | same-split | same-split | same-split† | same-split | not-compared | advise-more |
| 34 | `combo-8-layers-beyond-planes` | liftoff-more | same-split | same-split | same-split† | liftoff-more | not-compared | advise-more |

† iMX95: the cited report has 34 frames and lists only frames 16 (`liftoff-more-planes`) and 29 (`not-compared`) outside `same-split` (cmp-12-13 §2). The `same-split†` cells are the complement over this page's 35 numbers (**inferred**, derived here). Which number is absent from the 34-frame file was not re-read (**not measured** here), so one cell of that column is not a frame.

Rust-planner outcome on the three new boards, per frame family (observed on each board and date; DK §4; AM62P §4; OK3572-C §4):

| Frames | RK3572 (ok3572-c, 2026-12-13) | STM32MP257F-DK (stm32mp257f-dk, 2026-12-13) | AM62P (verdin-am62p, 2026-12-14) |
| --- | --- | --- | --- |
| All layers placed by `advise`, engine the same assignment | 30 frames, every frame except 15, 16, 24, 34 and the skipped 29; on frame 25 `advise` placed 1/1 and left the invisible layer out | 24 frames (DK §4) | 23 frames, frame 25 among them (background placed, off-screen layer dropped, 1/1) |
| `advise` splits, engine refuses | 15, 16, 34 (composition target on 59, top four layers on 149, 167, 184, 77; engine `NoPlane{layer:5;OUTPUT\|IN_USE}`), 24 (`TRANSFORM`) | 13-16 and 34 (target on 34, two layers on 42 and 49), 19, 21 (`Static(BLEND)`), 23 (`Static(SCALING)`), 24 (`Static(TRANSFORM)`), 28 (NV12 composed after four `EINVAL`, engine `BackendRejected`) | 12-16, 34, 30, 31, 32 (target on 31, one layer on 41, `Combination`), 19 (`Static(BLEND)`), 24 (`Static(TRANSFORM)`) |
| Scaled frames 22, 23, 28 | accepted by all three planners (Cluster 149 for the Rust planners, Msmart 184 for libliftoff) | 22 accepted on 42; 23 and 28 composed (see left) | all three accepted on overlay 41; plane 31 never offered a scaled layer |
| NV12 (27) | accepted on 149 (Rust) and 184 (libliftoff) | accepted on 42 | accepted on 41 |
| Frame 24 `combo-rotate-90` | all three compose layer 1 | `advise` and engine compose (real mode reports no rotation) | all compose (no rotation property on either plane) |

Derived here (**inferred**, from the table above and §2): the engine refuses 4 frames on RK3572, 10 on the DK and 11 on the AM62P, against 5 on RK3588 (cmp-12-13 §2).

## 4. Kernel refusals

| Board, date | Refusals seen | Tag |
| --- | --- | --- |
| RK3572, 2026-12-13 | The kernel refused none of the final requests. dmesg grew by 16 `vop2_plane_atomic_check` lines at `*ERROR*` level during `TEST_ONLY` requests: 13 `Invalid source: WxH. max input: 256x256 at Cursor0` (960x540 six times, 480x270 four, 1920x1080 three) and 3 `... is invisible(...)` for the off-screen layer of frame 25 (once `Esmart0-win0`, twice `Cursor0`). Every `advise_refusals` and `engine_refusals` is `-`, so these are libliftoff's trial commits (inferred from the refusal lists and from libliftoff trying the highest-zpos plane, the cursor 77, first). The cursor's 256x256 limit read from source is confirmed; libliftoff then fell back to overlay 184. The kernel accepted the invisible layer's final request, so the driver logs an invisible plane and does not refuse it (inferred from the log plus the accept) | observed (ok3572-c, 2026-12-13); OK3572-C §3, §4, §5.1 |
| STM32MP257F-DK, 2026-12-13 | One frame only: `combo-nv12-upscale-2x` (28). `advise` met `EINVAL` four times and composed the NV12 layer (`Backend`); the engine met two and refused (`BackendRejected{candidates:2}`). This is the prediction's YUV size-change refusal on 42 and the format on 34 and 49 (read from source in the prediction page). No other kernel refusal. libliftoff asked nothing | observed (stm32mp257f-dk, 2026-12-13); DK §4, §5.1 |
| AM62P, 2026-12-14 | None reached any planner: every `advise_checks` is 1, no `TEST_ONLY` was refused, no retry. A 2x upscale, a 2x downscale and an NV12 2x upscale on overlay 41 were accepted; a Coverage blend was accepted on 31 and on 41. libliftoff's refusal of every opaque layer is **not** a kernel refusal: libliftoff's own enum check refuses value 2 before any `TEST_ONLY` (read from source, `plane.c`, `alloc.c`; the log was not captured, so that no request was sent is inferred) | observed (verdin-am62p, 2026-12-14); AM62P §4, §5.2 |
| RK3588, 2026-12-13 and 2026-12-14 | None for either Rust planner in the first run; the 21 repeat runs gave the same verdicts. libliftoff took no Cluster plane: its 2026-12-14 log shows no `TEST_ONLY` for plane 33 (`tests: 1`, the success on plane 75), so there is no errno for it; the cause is a false return of `plane_check_layer_fb` before any commit (read from source and inferred, T6-b §3.3) | observed (nanopc-t6, 2026-12-14) for the log; cause read from source and inferred; T6-b §3 |
| Older boards | None for a Rust planner's request on RK3588, Pi 4, Pi 5, iMX95 (cmp-12-13 §2) | observed, as cited |

## 5. Timings side by side

Wall time around one call including its `TEST_ONLY` checks, release builds. Rust planners: medians over 100 iterations (RK3588 2026-12-14: median over 21 runner runs of each run's 100-iteration median). libliftoff: the driver's own `apply` figure, one sample per frame on the three first-run boards; medians over 121 runs on the NanoPC-T6 2026-12-14 (21 runner + 100 driver-only runs). Every cell carries its board and date in its column head. Boards differ in CPU, clock policy, kernel, frame set, plane count and what each call asks the kernel, so **no cross-board speed statement is made**. The four boards of the 2026-12-13 comparison keep their column in cmp-12-13 §4 and are not repeated.

| Quantity | RK3572, observed (ok3572-c, 2026-12-13); OK3572-C §4 | STM32MP257F-DK, observed (stm32mp257f-dk, 2026-12-13); DK §4 | AM62P, observed (verdin-am62p, 2026-12-14); AM62P §4 | RK3588, observed (nanopc-t6, 2026-12-14); T6-b §4.3, §5 |
| --- | --- | --- | --- | --- |
| `advise` median, 1 layer | 25.2-25.6 µs | 437.0-438.5 µs (modeset included) | 36.8-37.4 µs | 11.7 µs |
| `advise` median, 2 layers | 31.3-32.3 µs; frames 0, 1, 28: 41.3, 56.1, 48.9 µs | 448.9-530.1 µs | 48.8-88.0 µs (two groups, 48.8-54.7 and 80.8-88.0; frame 25 69.9 µs) | 14.3-14.6 µs; frame 25 11.7 µs; frames 0, 20, 21, 26, 28 22.5-23.0 µs; frame 24 22.3 µs |
| `advise` median, 3 layers | 36.9-37.9 µs; frame 31 54.1 µs | 462.5-465.2 µs | 65.9 µs (`combo-3-layers`, one placed, rest composed) | 16.9-17.2 µs |
| `advise` median, 4 / 5 / 6 / 7 / 8 layers | 61.9 / 68.2 / 74.5 / 96.6 / 142.7 µs (6-8 are splits) | 488.2 / 554.5 / 602.5 / 650.8 µs (4-7 layers); 8: not in the cited line | 80.3 / 102.8 / 134.7 / 213.9 µs (4-7 layers, one placed); 8: not in the cited line | 20.1 / 58.8 / 94.8 / 140.0 / 153.4 µs |
| `Engine::plan+validate` median, accepted frames | 25.7-26.5 µs (1), 32.2-33.4 µs (2; frame 0 42.5), 38.2-39.2 µs (3), 43.8 / 86.5 µs (4 / 5) | 438.1-440.4 µs (1), 451.2-506.2 µs (2), 465.2-468.1 µs (3) | 37.4-89.7 µs over 23 frames | 12.0 µs (1), 14.9-15.2 µs (2; frames 20, 21 23.3 µs), 17.8 µs (3), 20.7 µs (4) |
| Engine refuses, no `TEST_ONLY` | 4.1-8.2 µs (frames 15, 16, 24, 34) | 5.0-10.3 µs (frames 13-16, 19, 21, 23, 24, 34); frame 28, after two checks: 897.3 µs | 4.0-10.2 µs (11 frames) | 2.0 µs (frame 24), 5.8 µs (34), 9.3-11.7 µs (14-16) |
| Highest p99 | 283.8 µs (`advise`, frame 1); every other at most 178.6 µs | 4958.3 µs (`advise`, frame 16) and 4092.5 µs (frame 15); every other at most 700.6 µs | 287.3 µs (`advise`, frame 16); engine 240.8 µs (frame 3) | not stated per board in the cited sections; p99 of the libliftoff driver-only runs below |
| libliftoff `apply`, 1 layer | 0.074-0.077 ms | not measured (libliftoff did not run) | single samples 20.3-75.5 µs over the 34 frames it ran (median 32.6 µs); 31 of them placed nothing | 15.5 µs (frame 17), 28.9 µs (frame 10) |
| libliftoff `apply`, 2 layers | 0.123-0.289 ms | not measured | (as above) | 37.3-47.8 µs; frame 0 125.1 µs |
| libliftoff `apply`, 3 / 4 layers | 0.240-0.339 ms / 0.541 ms | not measured | (as above) | 54.5-55.7 µs / 70.9 µs |
| libliftoff `apply`, 5 / 6 / 7 / 8 layers | 1.049 ms / 1.016 ms / 1.031 ms / 0.593 ms (5 planes on the output) | not measured | (as above) | 246.4 µs / 369.5 µs / 541.3 µs (4 placed) / 92.5 µs (8 layers, 4 placed) |
| libliftoff last `TEST_ONLY` alone | 17.9-33.8 µs | not measured | 22.4-74.2 µs (`test_ns`, single samples) | 7.9-12.8 µs; frame 0 42.3 µs, frame 24 17.8 µs |
| libliftoff `apply` p99 (driver-only runs) | not measured (one sample per frame) | not measured | not measured (one sample per frame) | up to 1.955 ms (frame 16); 43.5-213.8 µs on frames other than 0, 14, 15, 16; frame 0 476.9 µs, 14 860.1 µs, 15 1.307 ms |

Reading, with tags:
- **RK3588 timings updated by the repeat (observed (nanopc-t6, 2026-12-14); T6-b §4.2, §4.3).** The Rust medians agree with the 2026-12-13 single-run medians: every `advise` frame within 1.1 µs, engine within 0.3 µs (T6-b §4.3). The libliftoff single samples of 2026-12-13 for 5, 6, 7 layers (1.68, 4.63, 11.02 ms, cmp-12-13 §4) **are not reproduced**: the medians over 121 runs are 0.246, 0.370, 0.541 ms, and the largest of 121 samples 1.297, 1.967, 2.926 ms; pinned to an A55 the medians are 0.923, 1.434, 2.091 ms (T6-b §4.2, §4.4). Why the 2026-12-13 samples were higher is **not measured** (T6-b §4.2). The 2026-12-13 comparison's reading that the RK3588 7-layer frame took longer than the 8-layer frame is a reading of one sample per frame; the medians (541.3 µs at 7 layers, 92.5 µs at 8) still show the order. The cause of that order stays inferred as in cmp-12-13 §4.
- The 22-23 µs `advise` medians on RK3588 frames 0, 20, 21, 24, 26, 28 were slow in 21 of 21 runs, pinned or not; the T6-b reading (**inferred**, not instrumented) is a position effect of the harness in the 35-frame run rather than a property of the frame, and it proposes reading the 2-layer cost as 14.3-14.6 µs (T6-b §4.4). The per-run spikes at the start of a run (7 of 21 runs) are attributed there, by inference, to the first frames running on a small core (T6-b §4.3). The 2026-12-13 comparison's "cause not checked" is now "inferred, not instrumented".
- The 2026-12-13 comparison named `ondemand` and no pin for RK3588; the repeat did not change it (observed (nanopc-t6, 2026-12-14); T6-b §1). The RK3572, DK and AM62P governors are `schedutil`, not pinned (observed on each board and date, §1). Whether clock policy explains any difference between boards is **not measured**.
- **The DK Rust times are not comparable with any other board's**: every check included a CRTC enable at 1920x1080 with `ALLOW_MODESET`. That the modeset explains the difference is **inferred**, not measured (DK §4).
- **The AM62P libliftoff times are not a like-for-like figure**: on 31 of the 34 frames libliftoff placed nothing, so its time is mostly trying and refusing every layer-plane pair in user space (inferred, AM62P §4). They are single samples, not medians over iterations.
- The RK3572 plane count (5 on the output) is the reason given for libliftoff's search staying near 1 ms at most on 2026-12-13; the multi-second figures of BCM2711 (16 planes) did not appear. That the plane count is the reason is **inferred** in the cited report (OK3572-C §4); the same inference is made for RK3588 in cmp-12-13 §4.
- Rust-planner times are of one call in a `TEST_ONLY`-only session; they are not the M1 `Engine::validate` figure of a committing harness. Planner time inside a compositor, CPU, memory and power: **not measured**. These times were made with the pre-fix harness (§0); whether the fixes change them is **not measured**.

## 6. Open leads

All leads are as the cited reports state them; none is done here. The first three are the harness gaps of §0, which plan #450 fixes; the fixed-harness runs are in §7 when they exist.

| Lead | Source | State at this note |
| --- | --- | --- |
| Composition layer in `driver_real` (`liftoff_output_set_composition_layer`) | OK3572-C §5.4 L-a | open here (fix pending, §7); affects every frame with more layers than planes, on every board |
| Edge rule for off-screen destinations in the fake model (frames 25, 26) | OK3572-C §5.4 L-b; §5.2 | open here (fix pending, §7) |
| `real` applies the first plane's scaling to every plane, the cursor included | OK3572-C §5.4 L-c | open here (fix pending, §7); no verdict is stated to have changed on RK3572 (no scaled layer on cursor 77) |
| Cluster AFBC-decoder sharing needs AFBC buffers, which `real` does not make | OK3572-C §5.4 L-d | open; not measured |
| DK: the libliftoff leg needs a lit CRTC (`driver_real` skipped 34 frames as `crtc-inactive`) | DK §5.3 L-a | open; needs a tool or rule change (a `TEST_ONLY \| ALLOW_MODESET` request, or a real modeset outside the `TEST_ONLY`-only rule); L-1 (the blend question) is not settled by the run |
| DK: the Rust side always includes a modeset in real mode (`lib.rs:1217`) | DK §5.3 L-b | open |
| AM62P: `driver_real` should map `opaque` to `Pre-multiplied` when the enum has no `None`, or leave the property unset; or an AM62P frame file with `blend=premul` | AM62P §5.4 L-a | open; this is why 34 frames read `advise-more-planes` |
| AM62P: composition-drm reads a two-plane 0..1 zpos range as fixed (the `drm` crate types it Boolean) | AM62P §5.3, §5.4 L-b | open; a composition-drm defect, not fixed there |
| AM62P: the lite pipe's scaling refusal is untested | AM62P §5.4 L-c | open; not measured |
| Runner writes its verdict lines to stdout only; AM62P also needs a Docker-aware display option | DK §5.3 L-c; AM62P §5.4 L-d, L-e | open |
| NanoPC-T6: why libliftoff takes no Cluster plane | T6-b §3, §6 | **settled there as read from source and inferred**: libliftoff passes over the Cluster planes for a linear buffer in `plane_check_layer_fb`, before any `TEST_ONLY`, because `drmModeGetFB2` reports the modifiers flag and the Cluster `IN_FORMATS` has no linear pair. The 2026-12-13 comparison's open lead L-a and its reading of B4 are updated by it; that note is not edited. The 4-plane ceiling stays open (no planner sent a 5-plane request) |
| NanoPC-T6: allow LINEAR on RK3588 Cluster planes in core; AFBC buffers for a fifth plane | T6-b §6 (L-b, L-d) | open; a design question |
| NanoPC-T6: instrument `advise` timing (2026-12-14) to explain the position-dependent 22-23 µs frames | T6-b §6 L-e | open; tooling change |

## 7. Fixed-harness runs (pending)

**Pending. This section is empty on purpose.** A later item of plan #450 fills it, after the three harness fixes (composition layer, edge rule, per-plane scaling limits) have merged and the two RK boards have been run again. It is to hold, each tagged observed (board, date) or host, and each citing its own page or note:

- the new OK3572-C page (`liftoff-board-ok3572-c-<date>.md`) and the new NanoPC-T6 page (`liftoff-board-nanopc-t6-<date>.md`), each frame-by-frame against that board's earlier run, with and without the composition-layer opt-in;
- the fake-replay note with the edge rule (RK3572, RK3588, BCM2711, BCM2712) and how each calibration file's verdict stayed or was explained.

Until then every figure above was made with the pre-fix harness (§0). Nothing in this section is measured.

## 8. What this note does not claim

- **Portability evidence only. No M1, M2 or M3 claim and no hardware milestone.** The Verdin AM62P run is A53 Linux evidence, never M3 evidence. `TEST_ONLY` answers are not the SoW §10 hardware tests.
- No picture was checked on any board of the three new runs or the RK3588 repeat; a `TEST_ONLY` accept is not a picture (OK3572-C §6; DK §7; AM62P §7; T6-b §7).
- No speed or quality advantage of either planner, and no cross-board speed ranking.
- No statement about libliftoff's allocation on the STM32MP257F-DK (it did not run) or on tidss for opaque layers (it could not place any); the planners were not compared on equal terms on those two boards.
- No generalisation beyond the frames run: one board, kernel and boot per column; synthetic frame shapes, not a compositor workload.
- No run and no board access for this page. No address, host name, serial number, UART path or credential is in it.
