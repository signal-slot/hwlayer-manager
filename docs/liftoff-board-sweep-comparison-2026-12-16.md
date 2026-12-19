# Generated sweep frames on six boards, TEST_ONLY: cross-board comparison (WP5-04, plan page 2026-12-16, written 2026-12-18)

This page compares the six board runs of the WP5-04 item "the generated frames on a board" (`docs/open-issues.md` row WP5-04; [`liftoff-board-comparison-2026-12-03.md`](liftoff-board-comparison-2026-12-03.md) §3). Each run submitted the generated sweep frames of one committed topology under `tools/liftoff-crosscheck/topologies/` to a board, `TEST_ONLY` only, through the Rust planners (`liftoff-crosscheck real`: `advise`, and `planner::plan` + `Engine::validate`) and the C `driver_real` (libliftoff `c4226a7`). Before these runs, every board run used only the 35 hand-made frames.

The six board pages (none of them is edited here):

| board | page | raw directory |
| --- | --- | --- |
| NanoPC-T6 (RK3588, VOP2) | [`liftoff-board-sweep-nanopc-t6-2026-12-16.md`](liftoff-board-sweep-nanopc-t6-2026-12-16.md) | [`liftoff-board-sweep-nanopc-t6-2026-12-16/`](liftoff-board-sweep-nanopc-t6-2026-12-16/) |
| Forlinx OK3572-C (RK3572, VOP2) | [`liftoff-board-sweep-ok3572-c-2026-12-16.md`](liftoff-board-sweep-ok3572-c-2026-12-16.md) | [`liftoff-board-sweep-ok3572-c-2026-12-16/`](liftoff-board-sweep-ok3572-c-2026-12-16/) |
| Raspberry Pi 5 (BCM2712, vc4) | [`liftoff-board-sweep-rpi5-2026-12-16.md`](liftoff-board-sweep-rpi5-2026-12-16.md) (50 ms bound) and the 1 s rerun [`liftoff-board-sweep-rpi5-2026-12-18.md`](liftoff-board-sweep-rpi5-2026-12-18.md) | [`liftoff-board-sweep-rpi5-2026-12-16/`](liftoff-board-sweep-rpi5-2026-12-16/), [`liftoff-board-sweep-rpi5-2026-12-18/`](liftoff-board-sweep-rpi5-2026-12-18/) |
| Raspberry Pi 4 (BCM2711, vc4) | [`liftoff-board-sweep-rpi4-2026-12-16.md`](liftoff-board-sweep-rpi4-2026-12-16.md) | [`liftoff-board-sweep-rpi4-2026-12-16/`](liftoff-board-sweep-rpi4-2026-12-16/) |
| reTerminal CM4 (BCM2711, vc4) | [`liftoff-board-sweep-reterminal-2026-12-16.md`](liftoff-board-sweep-reterminal-2026-12-16.md) | [`liftoff-board-sweep-reterminal-2026-12-16/`](liftoff-board-sweep-reterminal-2026-12-16/) |
| STM32MP257F-DK (ST LTDC) | [`liftoff-board-sweep-stm32mp257f-dk-2026-12-16.md`](liftoff-board-sweep-stm32mp257f-dk-2026-12-16.md) (Part I: 1 s bound; Part II: 50 ms bound) | [`liftoff-board-sweep-stm32mp257f-dk-2026-12-16/`](liftoff-board-sweep-stm32mp257f-dk-2026-12-16/) |

Host baselines: [`liftoff-sweep-baseline-rk-stm-2026-12-16.md`](liftoff-sweep-baseline-rk-stm-2026-12-16.md) ("the RK/STM baseline") and [`liftoff-sweep-baseline-bcm-2026-12-16.md`](liftoff-sweep-baseline-bcm-2026-12-16.md) ("the BCM baseline"). Common-bound re-bucketing: [`liftoff-sweep-at-bound-2026-12-18.md`](liftoff-sweep-at-bound-2026-12-18.md) ("the at-bound page").

**This is portability evidence only. Its figures are non-milestone and say nothing about M1, M2 or M3: no M1, M2 or M3 claim is made, no hardware milestone is claimed, and no timing or speed claim is made for either planner.** libliftoff's `apply_ns` is used only against each run's bound, to set frames aside as `liftoff-timeout`.

**Tags.** **observed (board, date)**: from that board's page or raw files, dated by the board session (the page names carry the plan date 2026-12-16; the sessions ran on 2026-12-17, the Pi 5 rerun and the STM32 Part II on 2026-12-18). **read from source**: read in the named file. **inferred**: own reasoning from the two, not run on a board. **observed host (2026-12-18)**: a host script run for this page over committed files (no device). This page adds no board observation. No device was used for it.

## 1. Result in short (2026-12-18)

- **Kernel refusals of any planner's final request: none, on all six boards, in every run** (observed (nanopc-t6, 2026-12-17), (ok3572-c, 2026-12-17), (rpi5, 2026-12-17 and 2026-12-18), (rpi4, 2026-12-17), (reterminal, 2026-12-17), (stm32mp257f-dk, 2026-12-17 and 2026-12-18)). That covers libliftoff's final `TEST_ONLY` on every frame it did not skip, `advise`'s final request and every `Engine::validate` request that was sent. The `engine` rejects the table script lists are static `NoPlane` results of the planner, sent to no kernel.
- **Every chunk of every run ran to the end and printed `restore: ok` and `run: ok`.** No chunk hit a wall-clock limit and none was left unrun (observed, all six boards, dates as above).
- **Restore: ok on all six boards.** Where a compositor was running (OK3572-C Weston, STM32MP257F-DK Weston units) it was stopped for the run and is running again; the other four boards had no active display unit, and nothing was stopped (observed, dates as above; §2.6).
- **What the bound does.** On the three boards with a small plane count or a fast search (NanoPC-T6, OK3572-C, STM32MP257F-DK) no frame reached libliftoff's bound. On the vc4 boards most frames with 5 or more layers (plain) or 3 or more layers (comp) reached a 50 ms bound (Pi 5 and reTerminal, observed 2026-12-17), and at 1 s no plain `zperm` frame of 9 or more layers finished on the Pi 5 (observed (rpi5, 2026-12-18)); on the Pi 4, 455 / 468 frames of 6 to 16 layers reached 1 s (observed (rpi4, 2026-12-17)). Their class counts are only comparable at an equal bound (§4).
- **What the generated frames could not reach.** On the two Rockchip boards the Rust side ran only 9 frames each (buffer formats and modifiers it cannot make as dumb buffers); on the NanoPC-T6 the C driver also skipped 554 of 570 frames (AFBC frame-layer buffers, roadmap L-c) (observed (nanopc-t6, 2026-12-17), (ok3572-c, 2026-12-17)). So the RK3588 and RK3572 runs add format and kernel-log evidence, not a Rust-against-libliftoff comparison on multi-layer frames (inferred).
- **Against the fake model**: no frame the fake model predicts `both-accept` met a kernel refusal on any board; the board never produced a reject or verdict-disagree class (§5).
- **Equal-bound reruns**: the Pi 5 rerun at 1 s ([`liftoff-board-sweep-rpi5-2026-12-18.md`](liftoff-board-sweep-rpi5-2026-12-18.md)) and the reTerminal rerun at 1 s ([`liftoff-board-sweep-reterminal-2026-12-18.md`](liftoff-board-sweep-reterminal-2026-12-18.md)) are merged. The reTerminal rerun ran all 852 frames, `TEST_ONLY`, plain and comp, with `restore: ok` and `run: ok` in all 44 chunk runs; 458 (plain) and 468 (comp) frames reached the 1 s bound; no kernel refusal of any planner's final request (observed (reterminal, 2026-12-18); §4.3).

## 2. Per board (2026-12-17 and 2026-12-18 sessions)

### 2.1 Frames submitted and opt-ins (read from the pages; sessions 2026-12-17 and 2026-12-18)

The frame counts are the generator's set sizes for each topology (`liftoff-crosscheck sweep`, `GEN_VERSION=1 seed=0x5eed11f70ffc4226 samples=200 edge=off`). Every board page checked the sha256 of every chunk file against its baseline before the run and found them equal (observed host, 2026-12-17 and 2026-12-18, as the pages state).

| board | topology | chunk files | frames per pass (alpha0 / fill / fmt / rand / scale / tie / zperm) | passes | opt-ins (as on the latest 35-frame page) | `--iterations` |
| --- | --- | --- | --- | --- | --- | --- |
| NanoPC-T6 | `rk3588-nanopc-t6` | 14 | 570 (27 / 9 / 106 / 200 / 12 / 12 / 204) | A plain, B comp | B: `liftoff-composition-layer on` with the AFBC composition modifier `0x0800000000000001`; no modeset (CRTC 81 active) | 1 |
| OK3572-C | `rk3572-ok3572-c` | 12 | 466 (21 / 7 / 78 / 200 / 12 / 12 / 136) | one pass | `liftoff-composition-layer on` + `liftoff-modeset on` (CRTCs off while Weston is stopped); linear composition buffer | 10 |
| Pi 5 | `bcm2712` | 20 | 848 (45 / 15 / 64 / 200 / 12 / 12 / 500) | plain, comp; twice (50 ms and 1 s) | comp: `liftoff-composition-layer on`; no modeset (CRTC 94 active) | 1 |
| Pi 4 | `bcm2711-rpi4` | 22 | 852 (48 / 16 / 64 / 200 / 12 / 12 / 500) | A plain, B comp | comp: `liftoff-composition-layer on`; no modeset (CRTC 100 active) | 1 |
| reTerminal | `bcm2711-reterminal` | 22 | 852 (48 / 16 / 64 / 200 / 12 / 12 / 500) | plain, comp | comp: `liftoff-composition-layer on`; no modeset (both CRTCs active) | 10 |
| STM32MP257F-DK | `stm32mp257f-dk` | 11 | 376 (15 / 5 / 48 / 200 / 12 / 12 / 84) | Part I: A modeset, B modeset+comp; Part II: modeset+comp | `liftoff-modeset on` always (CRTC 41 has no mode while Weston is stopped); comp: `liftoff-composition-layer on` | 1 |

Frame submissions in total: 570 x 2 + 466 + 848 x 4 + 852 x 2 + 852 x 2 + 376 x 3 = 9 534 (inferred from the table; equal to the 9 534 frames that `scripts/liftoff-sweep-at-bound.py` reads in the seven committed trees, observed host 2026-12-18).

### 2.2 libliftoff bound (`timeout_ns` from `header.txt`; sessions 2026-12-17 and 2026-12-18)

| board, run | `timeout_ns` in every `header.txt` | frames with `liftoff_apply_ns >= timeout_ns` | largest `liftoff_apply_ns` below the bound, as the page gives it |
| --- | --- | --- | --- |
| NanoPC-T6 A, B (2026-12-17) | 1000000000 | 0 / 0 | 365735 ns |
| OK3572-C (2026-12-17) | 100000000 | 0 | 14683410 ns (`zperm.0108`) |
| Pi 5 plain, comp (2026-12-17) | 50000000 | 522 / 619 | 47.9 ms plain, 49.7 ms comp |
| Pi 5 plain, comp (2026-12-18) | 1000000000 | 449 / 476 | 581 ms plain, 988 ms comp |
| Pi 4 A, B (2026-12-17) | 1000000000 | 455 / 468 | not given; a 10 ms margin changes no count |
| reTerminal plain, comp (2026-12-17) | 50000000 | 514 / 594 | 17.98 ms plain, 18.62 ms comp |
| STM32MP257F-DK Part I A, B (2026-12-17) | 1000000000 | 0 / 0 | not given |
| STM32MP257F-DK Part II (2026-12-18) | 50000000 | 0 | 30932700 ns (`rand.0018`) |

All observed on the board and date of the row. Single iterations (or 10), unpinned governors: these figures say only which frames reached the bound, not how fast either planner is (no timing claim).

### 2.3 Class counts per planner pair, timeouts counted apart (2026-12-17 and 2026-12-18 sessions)

The class is `real`'s comparison of Rust `advise` with libliftoff on the device (`src/real.rs` `classify`, read from source). A frame whose `liftoff_apply_ns` reached the run's `timeout_ns` is counted as `liftoff-timeout` and not compared, as the baselines recommend (RK/STM baseline §6, BCM baseline §5). The Pi 4 page leaves frames that were already `not-compared(advise-skipped)` in that class (20 plain, 28 comp); the other pages count every frame at the bound as `liftoff-timeout` (the at-bound page §6.1). The table keeps each page's own convention.

| board, run (session date) | `same-split` | `liftoff-more-planes` | `advise-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | `liftoff-timeout` | total |
| --- | --- | --- | --- | --- | --- | --- | --- |
| NanoPC-T6 A plain (2026-12-17) | 9 | 0 | 0 | 7 | 554 | 0 | 570 |
| NanoPC-T6 B comp (2026-12-17) | 9 | 0 | 0 | 7 | 554 | 0 | 570 |
| OK3572-C modeset+comp (2026-12-17) | 9 | 0 | 0 | 336 | 121 | 0 | 466 |
| Pi 5 plain, 50 ms (2026-12-17) | 140 | 28 | 0 | 45 | 113 | 522 | 848 |
| Pi 5 comp, 50 ms (2026-12-17) | 63 | 20 | 0 | 33 | 113 | 619 | 848 |
| Pi 5 plain, 1 s (2026-12-18) | 202 | 31 | 0 | 53 | 113 | 449 | 848 |
| Pi 5 comp, 1 s (2026-12-18) | 190 | 27 | 0 | 42 | 113 | 476 | 848 |
| Pi 4 A plain, 1 s (2026-12-17) | 172 | 27 | 0 | 56 | 162 | 435 | 852 |
| Pi 4 B comp, 1 s (2026-12-17) | 169 | 25 | 0 | 56 | 162 | 440 | 852 |
| reTerminal plain, 50 ms (2026-12-17) | 123 | 26 | 0 | 189 (both skip kinds together) | | 514 | 852 |
| reTerminal comp, 50 ms (2026-12-17) | 53 | 17 | 0 | 188 (both skip kinds together) | | 594 | 852 |
| STM32 Part I A modeset, 1 s (2026-12-17) | 114 | 113 | 0 | 111 | 38 | 0 | 376 |
| STM32 Part I B modeset+comp, 1 s (2026-12-17) | 206 | 9 | 12 | 111 | 38 | 0 | 376 |
| STM32 Part II modeset+comp, 50 ms (2026-12-18) | 206 | 9 | 12 | 111 | 38 | 0 | 376 |

Sources: NanoPC-T6 page §2-§3; OK3572-C page §4; Pi 5 pages §4.1-§4.2; Pi 4 page §4.1; reTerminal page §4.2 (its §4.1 has the split of the skip kinds before the timeout split: 53 `advise-skipped`, 163 `liftoff-skipped` in both passes); STM32 page Part I §4, Part II §4.1. All observed on the board and date of the row.

Readings (inferred unless tagged):
- **`advise-more-planes` occurs only where libliftoff was cut off**, on all three vc4 boards: every `advise-more-planes` frame in `real`'s own count is a timeout frame (observed (rpi5, 2026-12-17 and 2026-12-18), (rpi4, 2026-12-17), (reterminal, 2026-12-17), as each page states). The only finished `advise-more-planes` frames of the whole sweep are the 12 STM32 frames with the composition layer, where libliftoff gave plane 34 to the composition buffer (STM32 lead L-3; observed (stm32mp257f-dk, 2026-12-17 and 2026-12-18)).
- **`liftoff-more-planes` has two causes across boards.** Scaled layers on `scaling=none` planes (all 12 `scale` frames on each vc4 board) and reflections or `rot180` that `advise` refuses as `Static(TRANSFORM)` while libliftoff places them and the kernel accepts (vc4 `rand`, STM32 `rand`) (observed, as the pages state). On the STM32 without the composition layer (Part I A), 104 more frames are `liftoff-more-planes` because libliftoff fills all 3 planes where `advise` keeps one for its composition target; with the composition layer they become `same-split` (observed (stm32mp257f-dk, 2026-12-17)).
- **The two STM32 modeset+comp runs at 1 s and 50 ms gave the same class counts** (206 / 9 / 12 / 111 / 38, no timeouts) on two days (observed (stm32mp257f-dk, 2026-12-17 and 2026-12-18)). The Pi 5 rerun found every frame compared at both bounds in the same class with the same `liftoff_placed` (observed (rpi5, 2026-12-18)). Both point to repeatable answers below the bound. The Pi 4 page found the opposite near its 1 s bound: 130 frames changed class between plain and comp, every change at the deadline (observed (rpi4, 2026-12-17)).

### 2.4 Kernel refusals: final requests and intermediate kinds (2026-12-17 and 2026-12-18 sessions)

| board | final requests refused by the kernel (libliftoff / `advise` / engine) | intermediate refusals, as the page reports them | refusals before any plane request |
| --- | --- | --- | --- |
| NanoPC-T6 (2026-12-17) | 0 of 16 / 0 of 9 / 0 of 9, per run | none recorded: `advise_refusals` and `engine_refusals` all `-`; libliftoff's trial commits not logged (no `--verbose`); no new kernel log line (1916 lines before and after) | none |
| OK3572-C (2026-12-17) | 0 of 345 / 0 of 9 / 0 of 9 | kernel log of the session, 2 322 `vop2_plane_atomic_check` lines from intermediate tests: `Invalid source … max input: 256x256 at Cursor0` 1 788; `Unsupported linear rotation(17) format` at Cluster0-win0 276 and Cluster1-win0 213 (`flip_h` on linear Cluster buffers); `Invalid size … min size is …` 45 on Esmart0, Msmart0, Cluster0, Cluster1 | none |
| Pi 5 (2026-12-17 and 2026-12-18) | 0 of 735 / 0 of 635 / 0 of 595, per pass | `advise_refusals` and `engine_refusals` all `-`; 40 static `engine` `NoPlane` (SCALING 25, TRANSFORM 13, SCALING\|TRANSFORM 2), no request sent | none |
| Pi 4 (2026-12-17) | 0 of 690 / 0 of 634 / 0 of 600, per run | `advise_refusals` and `engine_refusals` all `-`; 34 static `plan`/`engine` rejects per run; no new kernel log line (521 lines before and after) | none |
| reTerminal (2026-12-17) | 0 of 689 / 0 / 0, per pass | `advise_refusals` and `engine_refusals` all `-`; 149 static `engine` `NoPlane` (`OUTPUT\|IN_USE` 112, `OUTPUT\|SCALING` 20, `OUTPUT\|TRANSFORM` 12, `OUTPUT\|SCALING\|TRANSFORM` 5) | none |
| STM32MP257F-DK (2026-12-17 and 2026-12-18) | 0 of 338 / 0 of 227 / 0 of 95, per run | 2 `EINVAL` inside `advise`'s search on `rand.0145` (an upscaled NV12 layer), after which `advise`'s final request was accepted; 132 static `plan` refusals (`NoPlane`), no request sent | 12 `skipped:addfb-EINVAL` (buffers 2560 or more pixels wide against the 2048 framebuffer cap) and 3 `skipped:dumb-ENOMEM` (7680x4320 buffers) in `driver_real`; `real` met the same two limits |

All observed on the board and date of the row. The reTerminal's libliftoff count 689 is inferred as 852 frames less the 163 `skipped:unsupported-format` frames its page gives.

Readings (inferred):
- No board refused a planner's final request, over 9 534 frame submissions. The intermediate refusals differ in kind by driver: VOP2 logs its plane checks (cursor input size, linear rotation on Cluster planes, minimum size), LTDC refused an upscaled NV12 layer once inside `advise`'s search, and vc4 left no trace.
- On the two boards that log nothing, the absence of intermediate refusals in `real`'s fields is evidence only for the Rust planners. libliftoff's own trial commits were not logged on any board (no `--verbose` run).

### 2.5 Chunks that timed out or were not run (2026-12-17 and 2026-12-18 sessions)

| board, run | per-chunk wall-clock limit | chunks timed out | chunks not run |
| --- | --- | --- | --- |
| NanoPC-T6 A, B (2026-12-17) | none (whole sweep 08:37Z to 08:43Z) | 0 of 14, 0 of 14 | 0 |
| OK3572-C (2026-12-17) | host `timeout -k 20 600`, 90 min total cap | 0 of 12 (longest chunk 77 s, `rand.00`, cause not measured) | 0 |
| Pi 5 50 ms (2026-12-17) | host `timeout 600`, board watchdog, 5400 s cap | 0 of 20, 0 of 20 | 0 |
| Pi 5 1 s (2026-12-18) | host `timeout 900`, board watchdog, 9000 s cap | 0 of 20, 0 of 20 (longest 254 s) | 0 |
| Pi 4 A, B (2026-12-17) | none | 0 of 22, 0 of 22 | 0 |
| reTerminal plain, comp (2026-12-17) | host `timeout -k 20 600`, board `timeout` stand-ins, 90 min cap | 0 of 22, 0 of 22 | 0 |
| STM32 Part I A, B (2026-12-17) | none | 0 of 11, 0 of 11 | 0 |
| STM32 Part II (2026-12-18) | host `timeout -k 30 600`, board watchdog 570 s, 90 min cap | 0 of 11 | 0 |

All observed on the board and date of the row. Wall times are budget records, not measurements (not measured as a benchmark).

### 2.6 Restore verdict (2026-12-17 and 2026-12-18 sessions)

| board | display state as found | what the run changed | verdict |
| --- | --- | --- | --- |
| NanoPC-T6 (2026-12-17) | no display unit active, `getty@tty1` active | nothing; state diff only date, uptime, load | `restore: ok` (both sweeps, all 28 calls) |
| OK3572-C (2026-12-17) | Weston running (BusyBox `S49weston`) | Weston stopped and restarted by `scripts/display-guard.sh`; running again with DRM master, both CRTCs active; re-checked later the same day | `restore: ok` (all 12 chunks, final check) |
| Pi 5 (2026-12-17) | no display unit active, `getty@tty1` active | nothing stopped; 40 board watchdog `sleep` processes were left and removed after the run | `restore: ok` (all 40 calls, final check) |
| Pi 5 (2026-12-18) | no display unit installed; one harness directory from an earlier run, removed in step 0 | nothing stopped; 0 watchdog processes left | `restore: ok` (all 40 calls, final check) |
| Pi 4 (2026-12-17) | no display unit active | nothing | `restore: ok` (all 44 calls) |
| reTerminal (2026-12-17) | `slint-launcher` inactive and disabled by the owner | nothing | `restore: ok` |
| STM32MP257F-DK (2026-12-17) | `display-manager`, `weston-graphical-session`, `seatd-weston` active | the three units stopped by `display-guard.sh` and restored; 3 Weston processes again | `restore: ok` (all 22 calls) |
| STM32MP257F-DK (2026-12-18) | the same units active | `weston-graphical-session` stopped and restarted by the runner per chunk; active at the end | `restore: ok` (all 11 calls, final check) |

All observed on the board and date of the row. No board was rebooted, flashed or reconfigured (as the pages state).

### 2.7 Against each board's 35-frame page (2026-12-08 to 2026-12-15 against 2026-12-17 and 2026-12-18)

| board | 35-frame page (observed on its date) | what recurs (observed on both dates) | what is new with the generated frames (observed 2026-12-17 or 2026-12-18) |
| --- | --- | --- | --- |
| NanoPC-T6 | [`liftoff-board-nanopc-t6-2026-12-14-b.md`](liftoff-board-nanopc-t6-2026-12-14-b.md), [`liftoff-board-nanopc-t6-2026-12-15-afbc-nosparse.md`](liftoff-board-nanopc-t6-2026-12-15-afbc-nosparse.md) | single-layer split: Rust on Esmart 57, libliftoff on Esmart 75 (`same-split`); no final refusal; AFBC composition buffer accepted by ADDFB2 | 529 `skipped:unsupported-modifier` (AFBC frame layers, L-c) and 25 format skips on the C side, 561 Rust skips; NV21, NV16, NV61 accepted; no multi-layer generated frame ran, so the 35-frame pages stay the only multi-layer evidence for this board |
| OK3572-C | [`liftoff-board-ok3572-c-2026-12-15-afbc-comp.md`](liftoff-board-ok3572-c-2026-12-15-afbc-comp.md) (linear control `modeset-comp-linear`) | no final refusal; libliftoff accepted on every frame it ran; `Invalid source … at Cursor0` kernel lines | 345 libliftoff frames instead of 34; two new kernel refusal kinds in intermediate tests: `flip_h` on linear Cluster buffers (489 lines) and minimum size (45 lines); Rust compared 9 frames instead of 35 |
| Pi 5 | [`liftoff-board-rpi5-2026-12-15.md`](liftoff-board-rpi5-2026-12-15.md), [`liftoff-board-rpi5-comp-timeout-2026-12-15.md`](liftoff-board-rpi5-comp-timeout-2026-12-15.md) | scaled layers give `liftoff-more-planes`; unsupported formats give `liftoff-skipped`; no final refusal; every comp timeout frame carries `comp=83`, the cut-off shape of frame 16 | 522 / 619 timeouts at 50 ms and 449 / 476 at 1 s; `advise-skipped` frames from formats the Rust side cannot make (none on the 35-frame page); a `TRANSFORM` blocker on 5 `rand` frames the kernel accepted |
| Pi 4 | [`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md) | no final refusal (now over 1 704 submissions); scaled layers refused statically by the Rust side and accepted by vc4; libliftoff uses overlays 279 and 290 | 455 / 468 frames at the 1 s deadline (6 to 16 layers); 218 frames not compared from buffer formats; `advise` `Static(TRANSFORM)` on a `flip_v` NV12 layer the kernel accepted |
| reTerminal | [`liftoff-board-reterminal-2026-12-15.md`](liftoff-board-reterminal-2026-12-15.md) | `liftoff-more-planes` from scaled layers on `scaling=none` planes; `advise-more-planes` only where libliftoff stopped at its bound | engine `IN_USE` static refusals on 112 frames with more layers than the 14 planes of output 102; 216 frames not compared from buffer formats; most frames of 5 or more layers (plain) or 3 or more (comp) cut off at 50 ms |
| STM32MP257F-DK | [`liftoff-board-stm32mp257f-dk-2026-12-15.md`](liftoff-board-stm32mp257f-dk-2026-12-15.md), [`liftoff-board-stm32mp257f-dk-premul-2026-12-15.md`](liftoff-board-stm32mp257f-dk-premul-2026-12-15.md) | libliftoff's requests never refused with `liftoff-modeset on`; an upscaled NV12 layer draws `EINVAL` inside `advise`'s search; composition layer on plane 34; multi-plane libliftoff requests accepted once every layer is `premul` | the 2048 framebuffer cap (12 frames) and a memory limit (3 frames) before any planner runs; 15 formats only `driver_real` makes; reflections and `rot180` placed by libliftoff and accepted by the kernel while `advise` refuses them; the engine's final refusal of frame 28 has no counterpart |

Sources: §5.2 of the NanoPC-T6 page, §8 of the OK3572-C page, §7 of both Pi 5 pages, §6 of the Pi 4 page, §8 of the reTerminal page, Part I §9 and Part II §6 of the STM32 page.

## 3. What limits the comparison on every board (2026-12-18)

- **Buffer formats (harness gaps, not kernel answers).** `create_dumb_buffer` in `crates/composition-drm/src/lib.rs` makes only RG16, XR24, AR24, XB24 and AB24, linear only, and `src/real.rs` `add_buffer` makes the two-plane NV12, NV21, NV16, NV61 through an R8 dumb buffer (read from source, as the NanoPC-T6 and OK3572-C pages state). `driver_real` makes more formats, but no AFBC frame layers and no three-plane YUV. Frames not compared for this reason, per pass: NanoPC-T6 561, OK3572-C 457, Pi 5 158 (50 ms plain), Pi 4 218, reTerminal 216, STM32MP257F-DK 149 (observed, dates as in §2.3).
- **The libliftoff bound** (§2.2, §4).
- **No picture**: a `TEST_ONLY` accept is not a picture, and no screen was looked at on any board (as the pages state).

## 4. Boards at a common bound (inferred; 2026-12-18)

The six runs used three bounds: 1 s (NanoPC-T6, Pi 4, Pi 5 rerun, STM32 Part I), 100 ms (OK3572-C) and 50 ms (Pi 5 first run, reTerminal, STM32 Part II). The at-bound page re-buckets the five 2026-12-17 trees at three common bounds from their recorded `liftoff_apply_ns`. Every at-bound count below is **inferred** from observed apply times, not a board observation: a frame moved *down* into `liftoff-timeout` at a smaller bound only reached that apply time, and what libliftoff with a shorter deadline would have returned is not measured; a frame cut off at its own smaller bound cannot be moved *up* and is unknown at the larger bound (at-bound page, title paragraph and §5).

For this page `scripts/liftoff-sweep-at-bound.py --summary` was also run over the STM32 tree and the Pi 5 1 s tree, which the at-bound page does not cover (observed host, 2026-12-18; the command of the at-bound page §8 with `docs/liftoff-board-sweep-stm32mp257f-dk-2026-12-16` and `docs/liftoff-board-sweep-rpi5-2026-12-18` added). The script uses one convention for every tree: every frame at the bound is `liftoff-timeout`, whatever class `real` printed (at-bound page §6.1).

### 4.1 Common bound 50 ms, both passes summed (inferred, 2026-12-18)

| board | recorded bound | frames | `same-split` | `liftoff-more-planes` | `liftoff-timeout` | not compared (both skip kinds) |
| --- | --- | --- | --- | --- | --- | --- |
| NanoPC-T6 | 1 s | 1 140 | 18 | 0 | 0 | 1 122 |
| OK3572-C | 100 ms | 466 | 9 | 0 | 0 | 457 |
| Pi 5 (first run) | 50 ms (own bound) | 1 696 | 203 | 48 | 1 141 | 304 |
| Pi 4 | 1 s (re-bucketed down) | 1 704 | 199 | 46 | 1 077 | 382 |
| reTerminal | 50 ms (own bound) | 1 704 | 176 | 43 | 1 108 | 377 |
| STM32MP257F-DK (Part I A, B and Part II) | 1 s and 50 ms | 1 128 | 526 | 131 | 0 | 447 (and 24 `advise-more-planes`) |

Sources: at-bound page §2.2 to §2.6 for the first five rows; the STM32 row is this page's script run (observed host, 2026-12-18), which re-buckets nothing (0 frames reach 50 ms).

Readings (inferred):
- At 50 ms the three vc4 boards look alike: about two thirds of all submissions at the bound (1 141 / 1 696, 1 077 / 1 704, 1 108 / 1 704) and about 200 `same-split` frames. The Pi 5 rerun's own re-bucketing at 50 ms gave its first run's counts exactly in plain and within 2 frames in comp (observed (rpi5, 2026-12-18), its page §6), which supports reading a 1 s run re-bucketed down to 50 ms as a stand-in for a 50 ms run on that board.
- The Rockchip and STM32 boards reach no bound at any of the three common bounds; their counts are the same at 50 ms, 100 ms and 1 s (at-bound page §5 and this page's run).

### 4.2 Common bound 1 s, both passes summed (Pi 5, Pi 4 and reTerminal measured at 1 s; 2026-12-18)

| board | frames | `same-split` | `liftoff-more-planes` | `liftoff-timeout` | not compared | basis |
| --- | --- | --- | --- | --- | --- | --- |
| Pi 5 (rerun 2026-12-18) | 1 696 | 392 | 58 | 925 | 321 | observed (rpi5, 2026-12-18) at its own bound, counted with the script's convention |
| Pi 4 | 1 704 | 341 | 52 | 923 | 388 | observed (rpi4, 2026-12-17) at its own bound, counted with the script's convention (the page's own convention gives 875 timeouts, §2.3) |
| reTerminal (rerun 2026-12-18) | 1 704 | 282 | 116 | 926 | 380 | observed (reterminal, 2026-12-18) at its own bound; its page's per-pass tables §4.1 and §4.2 summed here (inferred sum), counted with the script's convention (§4.3) |
| NanoPC-T6, OK3572-C, STM32MP257F-DK | 1 140, 466, 1 128 | as in §4.1 | as in §4.1 | 0 | as in §4.1 | no frame reached 100 ms or more (observed, dates as in §2.2) |

Readings (inferred): at an equal 1 s bound the BCM2712 and BCM2711 boards set aside nearly the same number of frames (925 of 1 696 and 923 of 1 704), on different topologies (16 planes of different ids, outputs 94 and 100), and the reTerminal at 1 s sets aside 926 of 1 704, again close to the Pi 4's 923 of 1 704 on the same SoC family (BCM2711; inferred from the summed observed counts). This is a count of frames at a deadline, not a speed comparison.

### 4.3 Equal-bound section: boards measured at 1 s (added 2026-12-19)

This section uses only runs whose bound was 1 s when the board ran. Bound confirmed from the `timeout_ns` line of every `header.txt` in the raw directory (read from source, 2026-12-19): NanoPC-T6 2026-12-16 page 28 files `timeout_ns=1000000000`; Pi 4 2026-12-16 page 44 files `1000000000`; Pi 5 2026-12-18 rerun 40 files `1000000000`; reTerminal 2026-12-18 rerun 44 files `timeout_ns=1000000000` (its page §2). Counts are the pages' own, per pass (plain, then comp), taken from §2.3 above and checked against the Pi 5 rerun page §4.1 and §4.2 (read from source, 2026-12-19). Class counts are `real`'s class with frames at the bound counted as `liftoff-timeout`; the Pi 4 page keeps 20 (plain) and 28 (comp) `advise-skipped` frames in `liftoff-timeout`, the Pi 5 and NanoPC-T6 pages do not (§2.3). No frame of these four is moved or re-bucketed here: they are at their own bound, so no `scripts/liftoff-sweep-at-bound.py` run was needed for this table (its lower-bound re-bucketing is §4.1). Where the script is used, its convention holds: it counts every frame with `apply >= B` as a timeout.

| board (run date) | pass | frames | `same-split` | `liftoff-more-planes` | `advise-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | `liftoff-timeout` | kernel refusals of a final request |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Pi 5 (2026-12-18) | plain | 848 | 202 | 31 | 0 | 53 | 113 | 449 | none |
| Pi 5 (2026-12-18) | comp | 848 | 190 | 27 | 0 | 42 | 113 | 476 | none |
| Pi 4 (2026-12-17) | plain | 852 | 172 | 27 | 0 | 56 | 162 | 435 | none |
| Pi 4 (2026-12-17) | comp | 852 | 169 | 25 | 0 | 56 | 162 | 440 | none |
| reTerminal (2026-12-18) | plain | 852 | 171 | 32 | 0 | 28 | 163 | 458 | none |
| reTerminal (2026-12-18) | comp | 852 | 111 | 84 | 0 | 26 | 163 | 468 | none |
| NanoPC-T6 (2026-12-17) | plain | 570 | 9 | 0 | 0 | 7 | 554 | 0 | none |
| NanoPC-T6 (2026-12-17) | comp | 570 | 9 | 0 | 0 | 7 | 554 | 0 | none |

Each row: observed (rpi5, 2026-12-18), (rpi4, 2026-12-17), (reterminal, 2026-12-18), (nanopc-t6, 2026-12-17). The reTerminal rows are its page §4.1, §4.2 and §5; its `liftoff-timeout` is `liftoff_apply_ns >= 1000000000` taken out first, as on the Pi 5 page, so its 28 / 26 `advise-skipped` frames are outside the timeout column. The kernel-refusal column: observed on the same boards and dates (§2.4); no `advise-more-planes` frame outside the timeout frames on the Pi 5 (observed (rpi5, 2026-12-18)).

Both passes summed with the script's convention (every frame at the bound a timeout), for the three vc4 boards (Pi 5: 392 / 58 / 925 / 321 of 1 696; Pi 4: 341 / 52 / 923 / 388 of 1 704; reTerminal: 282 / 116 / 926 / 380 of 1 704, summed from its page's per-pass tables) are in §4.2 (`same-split` / `liftoff-more-planes` / `liftoff-timeout` / not compared; observed (rpi5, 2026-12-18), (rpi4, 2026-12-17), counted by the script, observed host 2026-12-18). The Pi 4 page's own convention gives 875 timeouts summed (435 + 440; read from source, its page).

Other boards, as their pages state:
- **reTerminal CM4**: its first sweep ran at **50 ms** (2026-12-17), 514 plain and 594 comp frames at the bound (observed (reterminal, 2026-12-17)); that run is not in the 1 s table. The 1 s rerun ([`liftoff-board-sweep-reterminal-2026-12-18.md`](liftoff-board-sweep-reterminal-2026-12-18.md)) is: 458 plain and 468 comp frames at the bound against 514 and 594 at 50 ms, and every frame compared at both bounds has the same class (338 plain, 258 comp); the bound only moved frames out of `liftoff-timeout` (observed (reterminal, 2026-12-18), its §1 and §6). Every `advise-more-planes` frame is a timeout frame, and no planner's final request was refused (its §4.3, §5). **Against the Pi 4 (BCM2711, 1 s, same frames)**: the page states that the two boards agree closely: plain 171 / 32 / 458 / 28 / 163 against 172 / 27 / 435 / 56 / 162, comp 111 / 84 / 468 / 26 / 163 against 169 / 25 / 440 / 56 / 162 (`same-split` / `liftoff-more-planes` / `liftoff-timeout` / `advise-skipped` / `liftoff-skipped`; observed (reterminal, 2026-12-18), (rpi4, 2026-12-17)). The page reads the reTerminal's roughly 5 % more timeouts as its slower CPU (4× Cortex-A72, 1.5 GHz max) and the `advise-skipped` / `liftoff-skipped` difference as the dumb-buffer and unsupported-format leads. The Pi 4 page keeps its 20 / 28 `advise-skipped` timeout frames in `liftoff-timeout`, so its `advise-skipped` and timeout cells are not the same convention as the reTerminal's (§2.3). **Inferred**: the equal bound shows the same classes on two BCM2711 boards, with the comp pass differing most in `same-split` (111 against 169) and `liftoff-more-planes` (84 against 25); the page does not explain that gap and it is not examined here. Its fake-join figures are the committed ones: 852 frames joined and 852 predicted, and the coarse group differs on 410 frames with the `full` setting and 390 with `structural` (observed host, committed `vs-fake-*` files of its 2026-12-16 raw directory; §5).
- **OK3572-C**: bound **100 ms** (observed (ok3572-c, 2026-12-17), 12 of 12 `header.txt`); no frame reached it, the largest apply time was 14.7 ms, and its page says 50 ms would have given the same result. It is not a 1 s run, so it is not in the 1 s table; since the slowest frame took 14.7 ms, no frame would be cut off at 1 s either (inferred, not measured at 1 s).
- **STM32MP257F-DK**: Part I ran at **1 s** (A modeset 114 / 113 / 0 / 111 / 38 / 0; B modeset+comp 206 / 9 / 12 / 111 / 38 / 0, in the order of §2.3; 376 frames each; observed (stm32mp257f-dk, 2026-12-17)), with no frame at the bound, and Part II at 50 ms (2026-12-18) gave the same counts as B. Its bound is 1 s and no frame reached it, so it is listed here for completeness; it adds no timeout comparison, because the bound decided nothing on this board (observed, as above). It is not in the table above, which holds the three boards named for equal-bound reading.

Readings (inferred, not a speed comparison): at the equal 1 s bound the two vc4 boards still have 449 / 476 (Pi 5) and 435 / 440 (Pi 4) frames per pass at the deadline, mostly the larger `zperm` and comp frames, while the NanoPC-T6 has none, because its C side ran only 16 of 570 frames (§3). A class count on these three is comparable between the two vc4 boards only; it makes no claim about either planner's speed.

## 5. Agreement with the fake model (observed host joins of 2026-12-17 and 2026-12-18; board observed 2026-12-17 and 2026-12-18)

Every board raw directory has per-frame joins made by `scripts/liftoff-sweep-vs-fake.py` of the board's `result.txt` with `liftoff-crosscheck run <chunk> --driver <fake driver>` on the host: NanoPC-T6 `vs-fake-{plain,comp}-{full,structural}.md` (2026-12-18), OK3572-C `sweep-vs-fake-{full,structural}.md` (2026-12-17), Pi 5 `vs-fake-{plain,comp}-{full,structural}.md` and `fake-join.md` (50 ms run, 2026-12-17), Pi 4 `vs-fake-{plain,comp}-{full,structural}.md` (2026-12-18), reTerminal `vs-fake-{full,structural}-{plain,comp}.md` (2026-12-17), STM32 `vs-fake-{full,structural}.md` (Part II, 2026-12-18). Every join matched every board frame with a prediction (observed host, as the files state).

The joins use `real`'s raw class. The table sums their per-family matrices into the script's coarse groups (accept = `same-split` or `*-more-planes`; not compared = `not-compared(*)`), setting `full` (observed host, 2026-12-18, a host sum over the committed files):

| board, run | predicted `both-accept`: board accept / not compared | predicted `both-reject`: board accept / not compared | predicted `core-only`: accept / not compared | predicted fake timeout: board accept / not compared | coarse group differs, `full` / `structural` |
| --- | --- | --- | --- | --- | --- |
| NanoPC-T6 A plain | 9 / 204 | 0 / 352 | 0 / 5 | - | 561 / 561 |
| NanoPC-T6 B comp | 9 / 204 | 0 / 352 | 0 / 5 | - | 561 / 561 |
| OK3572-C | 9 / 261 | 0 / 174 | 0 / 22 | - | 457 / 457 |
| Pi 5 plain, 50 ms | 343 / 63 | 93 / 50 | - | 199 / 100 | 405 / 398 |
| Pi 5 comp, 50 ms | 343 / 63 | 93 / 50 | - | 199 / 100 | 405 / 398 |
| Pi 4 A plain | 362 / 60 | 25 / 63 | - | 247 / 95 | 395 / 350 |
| Pi 4 B comp | 401 / 60 | 25 / 62 | - | 208 / 96 | 355 / 312 |
| reTerminal plain | 335 / 59 | 54 / 50 | - | 247 / 107 | 410 / 390 |
| reTerminal comp | 335 / 59 | 54 / 50 | - | 247 / 107 | 410 / 390 |
| STM32 Part II modeset+comp | 99 / 61 | 126 / 85 | 2 / 3 | - | 277 / 277 |

Readings:
- **No board frame is in the reject group.** No board class in any join is `both-reject` or `verdict-disagree`, so no frame the fake model predicts `both-accept` met a kernel refusal on any board (observed host, 2026-12-18, over the committed joins; matches §2.4).
- **Predicted `both-reject` frames that the board accepted** are explained on each page by composition, not by a more permissive kernel: Rust `advise` composes what it cannot place, and the comp opt-in gives libliftoff a composition layer, while the fake run has no composition layer (inferred, as the STM32 Part II §5, OK3572-C §7 and reTerminal §6 pages read it). The `scale` frames are the exception the pages name: the full model refuses the scaled layers, vc4 accepted libliftoff's placement on all three vc4 boards (observed (rpi5, 2026-12-17), (rpi4, 2026-12-17), (reterminal, 2026-12-17)), so the `structural` setting (`liftoff-only`) is the closer prediction there.
- **The accept group on the vc4 boards includes cut-off searches.** A board frame at the libliftoff bound mostly shows as `advise-more-planes` in `real`'s raw class, which the script groups as accept. The Pi 5 page's `fake-join.md` splits the timeouts out and finds every board `same-split` frame a fake `both-accept` (observed (rpi5, 2026-12-17)); the other joins are not split this way (inferred; a host script over the committed files can do it).
- **On the Rockchip boards the join is almost empty.** 9 frames per board were compared, all `same-split` against `both-accept`; everything else was skipped by the harness (observed (nanopc-t6, 2026-12-17), (ok3572-c, 2026-12-17)). The OK3572-C page joins the fake class with libliftoff's own answer instead: of 270 predicted `both-accept`, libliftoff placed every layer on 180, part on 28, none on 7, and skipped 55; the 35 with fewer layers on planes meet the kernel refusals of §2.4 (cursor size, `flip_h` on Cluster, minimum size) (observed (ok3572-c, 2026-12-17), its §7).
- **Host timeouts depend on the host.** The per-chunk fake runs of the joins give different `not-compared(timeout:liftoff)` counts from the baselines and from each other (Pi 4 plain 342 against 300 in the BCM baseline; Pi 5 299 against 275), so a cross-board comparison of fake timeouts should use each board's own join (observed host, 2026-12-18, as the Pi 4 join README and the Pi 5 page state).
- **Not joined**: the Pi 5 1 s rerun (its page lists that as a lead), and the STM32 Part I runs. Their compared frames that were also compared in a joined run have the same class (observed (rpi5, 2026-12-18); the STM32 Part I B and Part II counts are equal per family).

## 6. What is left (2026-12-18)

The generated sweep frames have now been submitted to six boards. What WP5-04 still lists as open, unchanged by this page:
- the RK3588 L-e modeset (needs a sink on HDMI-A-2);
- a Cluster 4x scaling check with AFBC frame-layer buffers (L-c); the NanoPC-T6 sweep shows that until AFBC frame-layer buffers exist, the generated frames add no multi-layer evidence on the RK3588;
- the owner's `edge=accept` decision (L-b): `edge=off` was used by every sweep, so frames 25 and 26 of the 35-frame set have no generated counterpart (RK/STM baseline §7);
- fair repeated libliftoff timing for the WP5-06 benchmarks: every sweep ran 1 or 10 iterations, unpinned, so no timing figure here is a WP5-06 measurement (not measured as a benchmark);
- the per-frame fake join of the reTerminal 1 s rerun (its page §8 and §9 name it as a follow-up item; the reTerminal 1 s rerun itself is merged, §4.3).

Leads that the board pages raised and that no item has taken (inferred, listed for the planner): the Rust dumb-buffer format list (all six boards); `advise`'s `Static(TRANSFORM)` refusal of reflections the kernel accepts (Pi 4, Pi 5, STM32); the STM32 topology's missing 2048 framebuffer cap; a per-frame fake join of the Pi 5 1 s rerun.

## 7. Method and checks (2026-12-18)

- Every number in §2 is read from the named board page and checked against its raw files only where this page says so. The per-run summaries of §2.3 and §5 were cross-read with `scripts/liftoff-sweep-at-bound.py` (§4) and with a host sum of the committed `vs-fake*.md` matrices (§5); both are host scripts over committed files and write nothing into the repository (observed host, 2026-12-18).
- The commands: `python3 -I scripts/liftoff-sweep-at-bound.py --bound-ns 50000000 --summary <seven trees>` and the same with `1000000000`, where the seven trees are the five of the at-bound page §8 plus `docs/liftoff-board-sweep-stm32mp257f-dk-2026-12-16` and `docs/liftoff-board-sweep-rpi5-2026-12-18`.
- No device was used and no board, board page or raw directory was changed for this page. The AM62P pages, the AM62P section of `docs/platform-capabilities.md` and the X-03 trace docs are not touched.
- Portability evidence only: no M1, M2 or M3 claim, no milestone is claimed, no timing claim.
