# libliftoff cross-check on a real kernel: Raspberry Pi 5 (BCM2712 / HVS6), 2026-11-29

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

The first real-kernel run of the WP5-04/WP5-06 cross-check
(docs/wp5-04-crosscheck-plan.md §5 items 2-4). It ran on one Raspberry Pi 5 under vc4 KMS on 2026-11-29 (UTC).
One frame file was used, `tools/liftoff-crosscheck/frames/board/rpi5-bcm2712.xcheck`, with 35 frames.
Three planners ran on every frame: libliftoff's own allocation through `TEST_ONLY`
(`c/real/driver_real.c`), `composition_core::advise` with the device's `TEST_ONLY`
check, and `planner::plan` followed by `Engine::validate`.
Only `TEST_ONLY` commits were sent and nothing was committed to the display.
The result describes one device, kernel and boot. **No hardware milestone is claimed.**

Raw files, scrubbed with `scripts/redact-board-log.sh` (it found nothing to change), are in
`liftoff-board-rpi5-2026-11-29/`:
`result.txt` (the `real` result file), `liftoff.out` (driver output as printed),
`liftoff.join.out` (the copy that was joined, see H1), `driver.err`, `crosscheck.err` (empty),
`session.txt` (session log with the verdict lines), `versions.txt`, and
`host-fake-run.txt` (`cargo run -- run` on the same file on the host, fake model), and
`script-summary.txt`, `script-crosscheck.err`, `script-liftoff.out` (the output of `scripts/liftoff-board-run.sh`'s own run, §3).

## 1. Versions and setup (2026-11-29)

| Item | Value |
| --- | --- |
| Board | Raspberry Pi 5 Model B Rev 1.1 (BCM2712, HVS6), Raspberry Pi OS Lite arm64 (Debian 13 trixie) |
| Kernel | `6.18.50+rpt-rpi-2712` (package `linux-image-rpi-2712 1:6.18.50-1+rpt1`) |
| DRM driver | `vc4` 0.0.0, `/dev/dri/card1` |
| Firmware | `vcgencmd version`: 2025/06/13, version `5855b10b` (release, embedded); package `raspi-firmware 1:1.20260915-1` |
| libdrm in the driver | `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver. The board's own `libdrm2 2.4.134` is installed but was not used. |
| libliftoff | pin `c4226a7` (v0.5.0), `docs/libliftoff-tests-source.md` |
| Driver build | `build-liftoff-aarch64.sh`, cross mode, clang 23.1.6 + ld.lld, Debian arm64 glibc 2.41 sysroot, static aarch64 |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release |
| Repository commit | `9a719732307b` (integration tip this run was built from) |
| Driver options | `--register crtc` (the default; the script passes no `--register`) |
| `real` options | `--iterations 100`. The header records `profile=Generic scaling=none` (the frame file's first explicit `scaling=`). |
| Blend enum from the device | `opaque=2 premul=0 coverage=1` (`driver.err`) |
| Output | CRTC 94 (HDMI-A-1, connector 35), 1920x1080@60. It is the only active CRTC and matches the frames' `output=94`. |
| Planes the kernel offers on CRTC 94 | 18: primary 83, overlays 107, 118, ..., 261, 272 (16 overlays, possible CRTCs 1-3) and cursor 657. `kmsprint -l -p`, read only. |
| Planes `real` saw (`device-planes`) | 16: 83, 107-250 (14 overlays) and 657. `composition-drm` keeps `MAX_PLANES` = 16, so 261 and 272 are left out. libliftoff used them. |

## 2. Origin labels

| Data | Origin label |
| --- | --- |
| Frame shapes | **synthetic shape**, adapted from the i.MX95 M1 frames (frames/board/README.md). No frame is a log line of this board. |
| Topology lines of the frame file | **observed 2026-11-28** (probe cut view of 16 planes; `topologies/bcm2712.xcheck`). `real` does not use them: its capabilities are the device's. Only the `scaling=` and `profile` lines are taken from the file. |
| Assignments, verdicts, refusals, times in `result.txt` | **observed (rpi5, 2026-11-29)** |
| Plane list, plane types, display state before and after | **observed (rpi5, 2026-11-29)**, read only (`kmsprint`, debugfs `state`, sysfs) |
| Host fake-model answers | **model** (`cargo run --release -- run`, fake libdrm and `model.rs`, host, 2026-11-29 UTC), from `host-fake-run.txt` |
| Rule names R1-R14 | `docs/liftoff-board-model-rule-map.md` |

## 3. Session, display state and verdict lines (2026-11-29)

**Display as found** (2026-11-29 20:15Z, observed (rpi5, 2026-11-29)):
- No compositor or display manager unit is active. The default target is `multi-user.target`.
- `scripts/display-guard.sh detect` reports no unit.
- The console (fbcon) holds the display: plane 83 on CRTC 94 shows an fb "allocated by [fbcon]", RG16 1920x1080.
- `getty@tty1.service` is active.
- Mode: `card1-HDMI-A-1 1920x1080`.
- KVM screenshot (the board's HDMI capture): the tty1 login prompt at 1920x1080. The image is not committed because it shows the board's address.

The run used no `--display-unit`: nothing holds DRM master, so the harness became master without any unit being stopped.

**How the run was done.** At first `scripts/liftoff-board-run.sh` could not be started.
The agent's command permission layer refused every invocation, `--help` included. The script's own later run is described below.
Every step of the script was run by hand over ssh/scp, in its order and with its commands:
1. `mktemp -d /tmp/liftoff-board.XXXXXX`, then copy the two binaries, `frames.xcheck` and `display-guard.sh`.
2. Record `uname -r`, the guard's `detect` and the mode.
3. `sudo -n ./driver_real --device /dev/dri/card1 frames.xcheck`.
4. `sudo -n ./liftoff-crosscheck real frames.xcheck --device /dev/dri/card1 --liftoff ... --iterations 100 --out result.txt`.
5. Fetch the files, `rm -rf` the work directory, check that it is gone.

So the verdict lines below were **written by hand by the script's own criteria; the script did not print them**.
The first `real` attempt failed at the join (H1 in §5) and was repeated on `liftoff.join.out`.

```
STEP driver_real exit=0
STEP liftoff-crosscheck exit=1   (join refused liftoff.out line 30, H1)
STEP liftoff-crosscheck exit=0   (on liftoff.join.out)
classes: liftoff-more-planes=4 not-compared(liftoff-skipped)=1 same-split=30
CLEANUP: board work directory removed
restore: ok
run: ok
```

**The script's own run** (2026-11-29 22:41Z, host UTC). Later the same day the permission was granted, and
`scripts/liftoff-board-run.sh` ran unchanged with `BOARD_SUDO="sudo -n"`, `--device /dev/dri/card1`,
`--iterations 100` and no `--display-unit`. These are the lines it printed (`script-summary.txt`, `script-crosscheck.err`):

```
SESSION start=2026-11-29 22:41Z (host UTC) kernel=6.18.50+rpt-rpi-2712 device=/dev/dri/card1 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card1-HDMI-A-1 1920x1080;
STEP driver_real exit=0
STEP liftoff-crosscheck exit=1
WARN: result.txt or liftoff.out was not fetched
CLEANUP: board work directory removed
restore: ok
run: FAILED
```

- `run: FAILED` is harness defect H1: `liftoff-crosscheck: liftoff.out: line 30: bad verdict "skipped:unsupported-format"`. The script has no way to join a frame file that contains a skipped frame.
- Its driver output (`script-liftoff.out`) has the same libliftoff verdict, `placed=` count and plane assignment as `liftoff.out` on all 35 frames. Only the times differ.
- The tables in §7 come from the step-by-step run above.
- After the script's run, the KVM screenshot shows the same tty1 login prompt (JPEG 47105 bytes again).

**Post-run state** (2026-11-29 20:18Z, observed (rpi5, 2026-11-29)):
- `systemctl is-active getty@tty1.service` returns `active`. No other display unit existed before or after.
- Mode `card1-HDMI-A-1 1920x1080`. CRTC 94 is `enable=1 active=1`, mode "1920x1080" 60 Hz.
- Plane 83 still shows the fbcon fb, RG16 1920x1080. Plane 657 has `crtc=(null) fb=0`, as before.
- `/tmp` holds no work directory.
- The kernel log has no new lines since the run. Its last trace, at 23981 s, is a `vc4_write_tpz` warning from an earlier session's `downscale_probe` process, about 21 hours before this run.
- KVM screenshot: the same tty1 login prompt. The JPEG is the same size as before, 47105 bytes.

The display is restored as found; it was never changed.

**Topology compared with the recorded one.**
- CRTC 94 / HDMI-A-1, the 1920x1080@60 mode, primary 83 with `zpos` immutable 0 and overlays with `zpos` 1..17 match `topologies/bcm2712.xcheck` and `docs/vc4-hvs-session-rpi5-modes-2026-11-28.md`.
- The planes reachable from CRTC 94 differ: 18 (primary, 16 overlays, cursor 657), where the probe's cut view records 13 (primary + 12 overlays) and no cursor plane. The topology file's own comment says the cut view leaves out 40 of the 56 planes. This run confirms the gap, and it matters for frame 34 (§5).
- `topologies/bcm2712.xcheck` is owned by the rpi5-precheck item and is not changed here.

## 4. Summary (observed 2026-11-29)

| Class (`advise` against libliftoff) | Frames |
| --- | --- |
| `same-split`: same layers on planes and composed | 30 |
| `liftoff-more-planes`: libliftoff placed a layer that `advise` composed or dropped | 4 (frames 22, 23, 25, 28) |
| `not-compared(liftoff-skipped)` | 1 (frame 29) |

Results across the three planners:
- No kernel refusal of any planner's request. Every `advise_refusals` and `engine_refusals` is `-`, and every libliftoff verdict is `accept`.
- No instability: `*_stable=1` on every frame.
- No invalid assignment.
- `advise` and `Engine::validate` gave the same assignment on every frame where both placed all layers.
- Plane choice differs between the planners, though the split is the same:
  - The Rust planners take the lowest overlays first (107, 118, ...).
  - libliftoff takes the plane with the highest `zpos` first: the cursor plane 657 (`zpos` 17), then 272, 261, ....

Timings, observed (rpi5, 2026-11-29):
- **Rust planners, 100 iterations each, medians:**
  - `advise`: 11.8-29.1 µs for 1-7 layers, 57.8 µs for 14 layers.
  - `Engine::plan+validate`: 12.2-30.9 µs for 1-7 layers, 61.7 µs for 14 layers.
  - Static refusals with no `TEST_ONLY`: 3.4-3.9 µs.
  - p99 is at most 70.8 µs.
- **libliftoff, one run per frame** (the driver times `liftoff_output_apply` once, so there is no median or p99):
  - 30-144 µs for 1-2 layers, 0.37-0.56 ms for 3 layers, 8.3 ms for 4 layers, 91.4 ms for 5 layers, 1.35 s for 6 layers, 18.87 s for 7 layers, 4.00 s for 14 layers.
  - Its last `TEST_ONLY` alone took 17.8-44.5 µs.
  - Single measurements; a median over repeated runs is not measured.

## 5. Triage (run of 2026-11-29)

### 5.1 Disagreements between the planners (2026-11-29)

| Frame | What differs | Triage |
| --- | --- | --- |
| 22 `combo-upscale-2x`, 23 `combo-downscale-2x`, 28 `combo-nv12-upscale-2x` | libliftoff put the scaled layer on cursor plane 657 and the kernel accepted it. `advise` composed it (`Static(SCALING)`). `plan` and `Engine::validate` refused with `NoPlane{SCALING}`. | **Input constraint, not a planner fault.** `real` takes the scaling limits of every plane from the frame file's first `scaling=`, which is `none` (the topology comment: KMS exposes no scaling property, no value invented). So the Rust planners never offered the layer to a plane and never asked the kernel. libliftoff has no static scaling rule and asked. The kernel accepted 2x up- and downscale of XR24 and the 2x NV12 upscale on 657. Whether the overlays accept the same was not asked (§6). Planner lead: `scaling=none` should not be the BCM2712 default for `real` runs. Let `TEST_ONLY` decide, or record limits from `docs/vc4-hvs-scaling-source.md`. |
| 25 `combo-off-screen` | libliftoff placed the fully off-screen layer 1 on 657 (kernel accepted). `advise` and the engine left it out as invisible (`advise_placed=1/1`). | **Accounting, not a disagreement on validity.** The Rust core drops layers with no visible area. libliftoff gives them a plane, and vc4 accepts a plane with no visible area. Both outputs show the same picture. libliftoff spends one plane on nothing. |
| 24 `combo-rotate-90` | All three compose layer 1 (libliftoff `placed=1/2`, `advise` `Static(TRANSFORM)`, engine `NoPlane{TRANSFORM}`) | Agreement, listed only because it is a partial result: no plane offers `rotate-90` (the planes list rotate-0/180 and reflect-x/y). |
| 29 `combo-unsupported-format-HWLX` | Not compared: `real` could not make buffer 14 (unknown fourcc), and the driver reports `skipped:unsupported-format` | Expected. This frame tests the harness, not the kernel. |
| All `same-split` frames | Different plane ids (107 against 657 for the top layer, and so on) | Plane order policy only. Both are valid for the kernel, which accepted both. |

### 5.2 Where the real kernel disagrees with the host fake model (2026-11-29)

Same file, `cargo run --release -- run frames/board/rpi5-bcm2712.xcheck` on the host (`host-fake-run.txt`, model).
On the host:
- `model=structural`: 27 both-accept, 3 both-reject, 2 core-only, 3 liftoff-only.
- `model=full`: 27 both-accept, 6 both-reject, 2 core-only.

The 27 frames that both settings accept were also accepted by the real kernel, for all three planners.
The table lists every frame where the host answer and the real one differ:

| Frame | Fake model (host) | Real kernel (`TEST_ONLY`) | Rule contradicted (rule map) |
| --- | --- | --- | --- |
| 22 `combo-upscale-2x`, 23 `combo-downscale-2x`, 28 `combo-nv12-upscale-2x` | `full`: both-reject. libliftoff's requests are refused with `ERANGE` "scaling beyond the plane's limits" on every overlay. `structural`: liftoff-only. | libliftoff's scaled layer is accepted on 657 | **R8 scaling (M-ref/K-ok)**, on plane 657, which the fake topology does not have (R1/R3 dump gap: no cursor plane in the cut view). The rule map expected this contradiction for vc4. |
| 25 `combo-off-screen` | core-only in both settings. libliftoff's request with the off-screen layer gets `EINVAL` "destination outside the 1920x1080 output", so libliftoff composes it (`placed=1/2`). | libliftoff's request with a fully off-screen destination on 657 is accepted (`placed=2/2`) | **R7 geometry (M-ref/K-ok)**: vc4 accepts a destination entirely outside the output |
| 26 `combo-partly-off-screen` | core-only in both settings: libliftoff's request with `dst=1800,540,240,135` gets `EINVAL` "destination outside the 1920x1080 output" on every plane | Accepted on 657 for libliftoff (`placed=2/2`) and on 107 for the Rust planners. Class `same-split`. | **R7 geometry (M-ref/K-ok)**: vc4 clips a partly-outside destination, as the rule map expected for HVS-style planes. On the host the core was accepted by the fake (planes 83, 107), so the core's request passes R7 there. |
| 34 `combo-14-layers-beyond-planes` | both-reject in both settings (`NoPlane layer=13`): the file has 13 planes that reach the output | All three placed 14/14, kernel accepted | No model rule. **Dump gap (R1)**: 18 planes reach CRTC 94 (§3), so 14 layers are not beyond the planes on this kernel. R14 (count/bandwidth, not modelled) was not hit: 14 enabled planes at 1920x1080 were accepted. |
| 24 `combo-rotate-90`, 29 HWLX | both-reject | Composed or not made, as on the host | None (R9(c) and R5 agree with the kernel) |

Rules this run could not test:
- R6(c) zpos uniqueness: the Rust side writes distinct zpos values.
- R9(a) alpha: every plane has `alpha`.
- R13 groups: there is no group line.
- `findings/L1-opaque-blend-without-blend-property.xcheck` is **not settled**: every plane on CRTC 94 has a `pixel blend mode` property, so no plane without one was exercised.

`findings/` has no core-only or liftoff-only file with topology `bcm2712`, so there were no extra finding frames to run.

## 6. Limits of this run (2026-11-29)

- One run on one boot. Assignments and verdicts are observations of this kernel only.
- The Rust planners never asked the kernel about scaled layers, because of `scaling=none` from the file. Neither planner asked about overlays 261 and 272, nor did `real` offer them (`MAX_PLANES`).
  So "overlays accept 2x scaling" is **inferred** from the shared HVS6 plane code (`vc6_plane_mode_set`), not observed.
- libliftoff's times are single runs per frame. The 7-layer frame took longer (18.87 s) than the 14-layer frame (4.00 s), observed (rpi5, 2026-11-29).
  This is read as libliftoff's search ending early once every layer is placed, which is **inferred**, not checked in the source here.
- The run is synthetic frame shapes on an observed device. It is not a compositor workload.

## 7. Per-frame tables (observed 2026-11-29)

How to read the tables:
- An assignment is `layer:plane` (`-` means no plane); "composed" lists the layers left to composition.
- `advise` and `Engine::plan+validate` times are the median and p99 over 100 iterations, wall time around one call including its `TEST_ONLY` checks, release build.
- For the engine, `reject:NoPlane{...}` is the static planner's refusal: no `TEST_ONLY` was sent (refusals `-`).
- libliftoff's verdict is that of its last `TEST_ONLY` after `liftoff_output_apply`. Its times are the driver's own single measurement.
- All values are observed (rpi5, 2026-11-29).

#### Frame 0 `two-planes` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107`, placed 2/2 | accept, refusals - | 24.2 µs / 40.1 µs |
| Engine::plan+validate | `0:83, 1:107` (plan `accept`) | `accept`, refusals - | 25.4 µs / 26.5 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 143.6 µs, last test 32.0 µs |

#### Frame 1 `rotate` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107`, placed 2/2 | accept, refusals - | 24.2 µs / 25.9 µs |
| Engine::plan+validate | `0:83, 1:107` (plan `accept`) | `accept`, refusals - | 25.1 µs / 26.9 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 134.4 µs, last test 30.3 µs |

#### Frame 2 `move-0` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107`, placed 2/2 | accept, refusals - | 24.1 µs / 24.5 µs |
| Engine::plan+validate | `0:83, 1:107` (plan `accept`) | `accept`, refusals - | 25.0 µs / 27.1 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 95.7 µs, last test 29.8 µs |

#### Frame 3 `move-900` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107`, placed 2/2 | accept, refusals - | 24.1 µs / 25.1 µs |
| Engine::plan+validate | `0:83, 1:107` (plan `accept`) | `accept`, refusals - | 24.9 µs / 25.1 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 89.0 µs, last test 29.2 µs |

#### Frame 4 `move-1800` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107`, placed 2/2 | accept, refusals - | 24.1 µs / 25.2 µs |
| Engine::plan+validate | `0:83, 1:107` (plan `accept`) | `accept`, refusals - | 25.0 µs / 25.3 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 94.4 µs, last test 29.0 µs |

#### Frame 5 `move-2700` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107`, placed 2/2 | accept, refusals - | 24.1 µs / 24.7 µs |
| Engine::plan+validate | `0:83, 1:107` (plan `accept`) | `accept`, refusals - | 25.0 µs / 26.2 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 88.5 µs, last test 28.9 µs |

#### Frame 6 `a-over-b` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:107, 1:83`, placed 2/2 | accept, refusals - | 23.8 µs / 24.4 µs |
| Engine::plan+validate | `0:107, 1:83` (plan `accept`) | `accept`, refusals - | 24.7 µs / 25.5 µs |
| libliftoff | `0:657, 1:83`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 87.9 µs, last test 28.4 µs |

#### Frame 7 `b-over-a` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107`, placed 2/2 | accept, refusals - | 23.7 µs / 25.2 µs |
| Engine::plan+validate | `0:83, 1:107` (plan `accept`) | `accept`, refusals - | 24.7 µs / 24.9 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 83.8 µs, last test 28.2 µs |

#### Frame 8 `alpha-plane` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:107, 1:83`, placed 2/2 | accept, refusals - | 14.7 µs / 23.8 µs |
| Engine::plan+validate | `0:107, 1:83` (plan `accept`) | `accept`, refusals - | 15.3 µs / 15.4 µs |
| libliftoff | `0:657, 1:83`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 84.3 µs, last test 28.2 µs |

#### Frame 9 `alpha-pixel` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:107, 1:83`, placed 2/2 | accept, refusals - | 14.7 µs / 15.0 µs |
| Engine::plan+validate | `0:107, 1:83` (plan `accept`) | `accept`, refusals - | 15.3 µs / 16.0 µs |
| libliftoff | `0:657, 1:83`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 83.1 µs, last test 28.0 µs |

#### Frame 10 `combo-1-layer-full` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83`, placed 1/1 | accept, refusals - | 12.0 µs / 12.7 µs |
| Engine::plan+validate | `0:83` (plan `accept`) | `accept`, refusals - | 12.2 µs / 22.3 µs |
| libliftoff | `0:83`, placed 1/1 | accept (last TEST_ONLY) | one run: apply 35.1 µs, last test 26.7 µs |

#### Frame 11 `combo-2-layers` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107`, placed 2/2 | accept, refusals - | 15.0 µs / 15.6 µs |
| Engine::plan+validate | `0:83, 1:107` (plan `accept`) | `accept`, refusals - | 15.7 µs / 15.9 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 85.9 µs, last test 28.4 µs |

#### Frame 12 `combo-3-layers` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107, 2:118`, placed 3/3 | accept, refusals - | 18.4 µs / 21.5 µs |
| Engine::plan+validate | `0:83, 1:107, 2:118` (plan `accept`) | `accept`, refusals - | 19.1 µs / 19.5 µs |
| libliftoff | `0:83, 1:272, 2:657`, placed 3/3 | accept (last TEST_ONLY) | one run: apply 563.1 µs, last test 33.7 µs |

#### Frame 13 `combo-4-layers` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107, 2:118, 3:129`, placed 4/4 | accept, refusals - | 20.9 µs / 23.2 µs |
| Engine::plan+validate | `0:83, 1:107, 2:118, 3:129` (plan `accept`) | `accept`, refusals - | 21.8 µs / 22.3 µs |
| libliftoff | `0:83, 1:261, 2:272, 3:657`, placed 4/4 | accept (last TEST_ONLY) | one run: apply 8.3 ms, last test 37.4 µs |

#### Frame 14 `combo-5-layers` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107, 2:118, 3:129, 4:140`, placed 5/5 | accept, refusals - | 23.7 µs / 26.9 µs |
| Engine::plan+validate | `0:83, 1:107, 2:118, 3:129, 4:140` (plan `accept`) | `accept`, refusals - | 25.0 µs / 26.1 µs |
| libliftoff | `0:83, 1:250, 2:261, 3:272, 4:657`, placed 5/5 | accept (last TEST_ONLY) | one run: apply 91.4 ms, last test 26.4 µs |

#### Frame 15 `combo-6-layers` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107, 2:118, 3:129, 4:140, 5:151`, placed 6/6 | accept, refusals - | 26.4 µs / 27.6 µs |
| Engine::plan+validate | `0:83, 1:107, 2:118, 3:129, 4:140, 5:151` (plan `accept`) | `accept`, refusals - | 28.1 µs / 29.1 µs |
| libliftoff | `0:83, 1:239, 2:250, 3:261, 4:272, 5:657`, placed 6/6 | accept (last TEST_ONLY) | one run: apply 1.35 s, last test 28.7 µs |

#### Frame 16 `combo-7-layers` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107, 2:118, 3:129, 4:140, 5:151, 6:162`, placed 7/7 | accept, refusals - | 29.1 µs / 31.0 µs |
| Engine::plan+validate | `0:83, 1:107, 2:118, 3:129, 4:140, 5:151, 6:162` (plan `accept`) | `accept`, refusals - | 30.9 µs / 32.2 µs |
| libliftoff | `0:83, 1:228, 2:239, 3:250, 4:261, 5:272, 6:657`, placed 7/7 | accept (last TEST_ONLY) | one run: apply 18.87 s, last test 31.0 µs |

#### Frame 17 `combo-1-layer-partial` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83`, placed 1/1 | accept, refusals - | 11.8 µs / 12.6 µs |
| Engine::plan+validate | `0:83` (plan `accept`) | `accept`, refusals - | 12.2 µs / 12.4 µs |
| libliftoff | `0:83`, placed 1/1 | accept (last TEST_ONLY) | one run: apply 30.3 µs, last test 18.5 µs |

#### Frame 18 `combo-plane-alpha-50` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107`, placed 2/2 | accept, refusals - | 15.1 µs / 16.3 µs |
| Engine::plan+validate | `0:83, 1:107` (plan `accept`) | `accept`, refusals - | 15.6 µs / 15.9 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 71.9 µs, last test 19.6 µs |

#### Frame 19 `combo-argb-opaque` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107`, placed 2/2 | accept, refusals - | 15.1 µs / 15.6 µs |
| Engine::plan+validate | `0:83, 1:107` (plan `accept`) | `accept`, refusals - | 15.7 µs / 16.4 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 62.7 µs, last test 19.6 µs |

#### Frame 20 `combo-blend-premultiplied` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107`, placed 2/2 | accept, refusals - | 15.1 µs / 15.3 µs |
| Engine::plan+validate | `0:83, 1:107` (plan `accept`) | `accept`, refusals - | 15.7 µs / 16.4 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 59.8 µs, last test 19.1 µs |

#### Frame 21 `combo-blend-coverage` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107`, placed 2/2 | accept, refusals - | 15.1 µs / 15.3 µs |
| Engine::plan+validate | `0:83, 1:107` (plan `accept`) | `accept`, refusals - | 15.7 µs / 15.9 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 58.4 µs, last test 19.2 µs |

#### Frame 22 `combo-upscale-2x` (class `liftoff-more-planes`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:-; composed 1`, placed 1/2 (blocker `1:Static(SCALING)`, target on 107) | accept, refusals - | 16.2 µs / 20.0 µs |
| Engine::plan+validate | - (plan `reject:NoPlane{layer:1;reasons:SCALING}`) | `reject:NoPlane{layer:1;reasons:SCALING}`, refusals - | 3.4 µs / 3.6 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 60.7 µs, last test 19.7 µs |

#### Frame 23 `combo-downscale-2x` (class `liftoff-more-planes`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:-; composed 1`, placed 1/2 (blocker `1:Static(SCALING)`, target on 107) | accept, refusals - | 16.4 µs / 16.8 µs |
| Engine::plan+validate | - (plan `reject:NoPlane{layer:1;reasons:SCALING}`) | `reject:NoPlane{layer:1;reasons:SCALING}`, refusals - | 3.4 µs / 3.4 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 61.4 µs, last test 19.7 µs |

#### Frame 24 `combo-rotate-90` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:-; composed 1`, placed 1/2 (blocker `1:Static(TRANSFORM)`, target on 107) | accept, refusals - | 16.4 µs / 16.9 µs |
| Engine::plan+validate | - (plan `reject:NoPlane{layer:1;reasons:TRANSFORM}`) | `reject:NoPlane{layer:1;reasons:TRANSFORM}`, refusals - | 3.4 µs / 3.5 µs |
| libliftoff | `0:83, 1:-; composed 1`, placed 1/2 | accept (last TEST_ONLY) | one run: apply 38.5 µs, last test 17.8 µs |

#### Frame 25 `combo-off-screen` (class `liftoff-more-planes`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83`, placed 1/1 | accept, refusals - | 12.1 µs / 12.8 µs |
| Engine::plan+validate | `0:83` (plan `accept`) | `accept`, refusals - | 12.6 µs / 13.0 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 57.0 µs, last test 18.5 µs |

#### Frame 26 `combo-partly-off-screen` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107`, placed 2/2 | accept, refusals - | 15.2 µs / 15.6 µs |
| Engine::plan+validate | `0:83, 1:107` (plan `accept`) | `accept`, refusals - | 15.8 µs / 16.4 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 57.1 µs, last test 19.2 µs |

#### Frame 27 `combo-nv12` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107`, placed 2/2 | accept, refusals - | 16.2 µs / 17.2 µs |
| Engine::plan+validate | `0:83, 1:107` (plan `accept`) | `accept`, refusals - | 17.2 µs / 17.4 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 60.9 µs, last test 20.1 µs |

#### Frame 28 `combo-nv12-upscale-2x` (class `liftoff-more-planes`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:-; composed 1`, placed 1/2 (blocker `1:Static(SCALING)`, target on 107) | accept, refusals - | 16.6 µs / 18.1 µs |
| Engine::plan+validate | - (plan `reject:NoPlane{layer:1;reasons:SCALING}`) | `reject:NoPlane{layer:1;reasons:SCALING}`, refusals - | 3.9 µs / 3.9 µs |
| libliftoff | `0:83, 1:657`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 59.8 µs, last test 20.0 µs |

#### Frame 29 `combo-unsupported-format-HWLX` (class `not-compared(liftoff-skipped)`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | not run (`skipped=buffer-14-not-made`) | not sent | not measured |
| Engine::plan+validate | not run (`skipped=buffer-14-not-made`) | not sent | not measured |
| libliftoff | not run (`skipped:unsupported-format`) | not sent | not measured |

#### Frame 30 `zpos-distinct-3` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107, 2:118`, placed 3/3 | accept, refusals - | 18.1 µs / 18.9 µs |
| Engine::plan+validate | `0:83, 1:107, 2:118` (plan `accept`) | `accept`, refusals - | 18.8 µs / 20.1 µs |
| libliftoff | `0:83, 1:272, 2:657`, placed 3/3 | accept (last TEST_ONLY) | one run: apply 374.6 µs, last test 22.1 µs |

#### Frame 31 `zpos-inverted-3` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:118, 1:107, 2:83`, placed 3/3 | accept, refusals - | 18.1 µs / 18.3 µs |
| Engine::plan+validate | `0:118, 1:107, 2:83` (plan `accept`) | `accept`, refusals - | 18.9 µs / 19.5 µs |
| libliftoff | `0:657, 1:272, 2:83`, placed 3/3 | accept (last TEST_ONLY) | one run: apply 372.8 µs, last test 21.9 µs |

#### Frame 32 `zpos-sparse-3` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107, 2:118`, placed 3/3 | accept, refusals - | 18.0 µs / 18.3 µs |
| Engine::plan+validate | `0:83, 1:107, 2:118` (plan `accept`) | `accept`, refusals - | 18.8 µs / 19.5 µs |
| libliftoff | `0:83, 1:272, 2:657`, placed 3/3 | accept (last TEST_ONLY) | one run: apply 373.0 µs, last test 21.7 µs |

#### Frame 33 `zpos-bg-on-top-2` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:107, 1:83`, placed 2/2 | accept, refusals - | 14.7 µs / 15.4 µs |
| Engine::plan+validate | `0:107, 1:83` (plan `accept`) | `accept`, refusals - | 15.5 µs / 16.8 µs |
| libliftoff | `0:657, 1:83`, placed 2/2 | accept (last TEST_ONLY) | one run: apply 66.9 µs, last test 19.0 µs |

#### Frame 34 `combo-14-layers-beyond-planes` (class `same-split`) (observed 2026-11-29)

| Planner | Assignment (layer:plane) | TEST_ONLY verdict | Wall time, median / p99, observed (rpi5, 2026-11-29) |
| --- | --- | --- | --- |
| advise | `0:83, 1:107, 2:118, 3:129, 4:140, 5:151, 6:162, 7:173, 8:184, 9:195, 10:206, 11:217, 12:228, 13:239`, placed 14/14 | accept, refusals - | 57.8 µs / 69.1 µs |
| Engine::plan+validate | `0:83, 1:107, 2:118, 3:129, 4:140, 5:151, 6:162, 7:173, 8:184, 9:195, 10:206, 11:217, 12:228, 13:239` (plan `accept`) | `accept`, refusals - | 61.7 µs / 70.8 µs |
| libliftoff | `0:83, 1:151, 2:162, 3:173, 4:184, 5:195, 6:206, 7:217, 8:228, 9:239, 10:250, 11:261, 12:272, 13:657`, placed 14/14 | accept (last TEST_ONLY) | one run: apply 4.00 s, last test 44.5 µs |

