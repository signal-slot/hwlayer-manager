# libliftoff cross-check on a real kernel: Seeed reTerminal (CM4, BCM2711 / HVS5), 2026-12-14

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is the first real-kernel run of the WP5-04 / WP5-06 cross-check on the Seeed reTerminal (`docs/wp5-04-crosscheck-plan.md` §5 items 2-4). It is the second BCM2711 board after the Raspberry Pi 4 ([`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md)), and it follows that page's method.
It ran on one reTerminal (Compute Module 4 Rev 1.0) under vc4 KMS on 2026-12-14 (UTC). The frame file was the new `tools/liftoff-crosscheck/frames/board/reterminal-cm4.xcheck` (35 frames, the Pi 4 frame names in the Pi 4 order), on the topology of the new `tools/liftoff-crosscheck/topologies/bcm2711-reterminal.xcheck`.
Three planners ran on every frame:
- libliftoff's own allocation through `TEST_ONLY` (`c/real/driver_real.c`);
- `composition_core::advise`, with the device's `TEST_ONLY` check as its callback;
- `planner::plan`, followed by `Engine::validate`.

The run was in plain mode: no composition-layer opt-in, the same runner options as the Pi 4 run.
**`scripts/liftoff-board-run.sh` itself printed `restore: ok` and `run: ok`** (§3).
Only `TEST_ONLY` commits were sent, and nothing was committed to the display. No display unit was stopped, because none was active.

The result describes one device, one kernel and one boot. **It is portability evidence only, outside milestones M1-M3. It is never claimed for a milestone. No M1, M2 or M3 claim is made, and no hardware milestone is claimed.**

Raw files are in `liftoff-board-reterminal-2026-12-14/`:
- the runner's fetched files: `result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt` and `summary.txt`;
- `script-stdout.txt` (everything the runner printed on stdout) and `script-stderr.txt` (empty);
- `display-stop.txt` and `display-restore.txt`, the `display-guard.sh` stop and restore around the run;
- `probe.txt` and `probe-raw.txt`: the composition-drm `probe` and `probe --raw` text of the preflight. They were taken read-only, with nothing committed, and are the source of the new topology file.

Every file went through `scripts/redact-board-log.sh`, which changed nothing.
`scripts/check-no-board-secrets.sh -- docs/liftoff-board-reterminal-2026-12-14` (path form) reports `clean (files)`.

## 1. Versions and setup (2026-12-14)

| Item | Value |
| --- | --- |
| Board | Seeed reTerminal, Raspberry Pi Compute Module 4 Rev 1.0 (BCM2711, HVS5), Debian 13 trixie arm64 (Raspberry Pi OS packages); observed (reterminal, 2026-12-14) |
| Kernel | `6.12.47+rpt-rpi-v8`, `#1 SMP PREEMPT Debian 1:6.12.47-1+rpt1 (2025-09-16)` (package `linux-image-rpi-v8 1:6.12.47-1+rpt1`), the same as the 2026-12-14 regression page; observed (reterminal, 2026-12-14) |
| DRM driver | `vc4` 0.0.0 on `/dev/dri/card0` (`driver.err`; `by-path` `platform-gpu-card`). `card1` and `renderD128` are `v3d`. On the Pi 4 the order was the other way round (vc4 = `card1`). |
| Firmware | `vcgencmd version`: Aug 20 2025, version `cd866525` (release, start); package `raspi-firmware 1:1.20250915-1`. Both are the same as on the Pi 4 on 2026-12-08. |
| libdrm in the driver | `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver. The board's own `libdrm2 2.4.124-2` is installed but not used. |
| libliftoff | pin `c4226a7` (v0.5.0, commit `c4226a79b7a5`) |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64. Compiler: Ubuntu clang 18.1.3. Linker: the bootstrapped GNU ld 2.44 (`binutils-aarch64-linux-gnu 2.44-3`). Debian arm64 sysroot: `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`. These are the same versions as the Pi 4 build. |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static, rustc 1.100.1 |
| Repository commit | `0d7aba9f3132` plus the two new xcheck files of this item. Both binaries were built from that tree; the harness does not compile the frame files in. |
| Frame file | `tools/liftoff-crosscheck/frames/board/reterminal-cm4.xcheck`, 35 frames, all on `output=102` |
| Runner options | `BOARD_SUDO="sudo -n"`, `--device /dev/dri/card0`, `--iterations 100`, no `--display-unit` (no display unit was active, §3). No opt-in flag. |
| Blend enum from the device | `opaque=2 premul=0 coverage=1` (`driver.err`), the same as on the Pi 4 |
| `real` header | `options: profile=Generic scaling=79=none,...,688=none` (every plane `none`); `device-outputs: 102,90`; `device-planes: 79,91,127-248 (12 overlays),677,688` (16, `MAX_PLANES`) |
| Output used | CRTC 102 (`pixelvalve-2`, HDMI-A-1), 1920x1080 @ 60 Hz. It was active before the run and matches the frames' `output=102`. |
| Timing conditions | 4 cores; cpufreq governor `ondemand` (600 MHz min, 1.5 GHz max), not pinned; load average 0.30 just before the run; the board had been up 16 minutes. No compositor was running. Other board processes were not checked. |

## 2. Origin labels

| Data | Origin label |
| --- | --- |
| Frame shapes | **synthetic shape**, the rectangles of `frames/board/rpi5-bcm2712.xcheck` unchanged (same 1920x1080 output), adapted from the i.MX95 M1 frames. Frame 34 is the Pi 4's 16-layer frame rebuilt for 1920x1080 (synthetic). See `frames/board/README.md`. |
| Topology lines of the frame file | **observed (reterminal, 2026-12-14)** fresh read-only probe (`probe.txt`, `probe-raw.txt`). Transforms and `max_source` are **read from source**. `real` does not use the topology lines; its capabilities come from the device. Only the `scaling=` and `profile` lines are taken from the file. |
| Assignments, verdicts, refusals and times in `result.txt` / `liftoff.out` | **observed (reterminal, 2026-12-14)** |
| Display state before and after, plane list, versions | **observed (reterminal, 2026-12-14)**, read only (systemd, sysfs, debugfs `state`, `dpkg-query`, `vcgencmd`) |
| Pi 4 figures quoted for comparison | **observed (rpi4, 2026-12-08)**, from `liftoff-board-rpi4-2026-12-08/result.txt` |
| Readings of why something happened | **inferred** where marked; not checked in the kernel source in this item |
| Host fake-model answers | **not measured**: the fake replay was not run for the new frame file (not in this item's contract) |

## 3. Preflight, session, display state and verdict lines (2026-12-14)

### 3.1 Read-only preflight (2026-12-14 20:21Z)

All of this was observed (reterminal, 2026-12-14), read only:
- **Card node.** `/dev/dri/card0` is `vc4-drm` (`by-path/platform-gpu-card`). `card1` is `v3d`.
- **Connectors** (sysfs `status` / `enabled` / first mode):
  - `card0-DSI-1` is `connected enabled 720x1280` (the built-in panel).
  - `card0-HDMI-A-1` is `connected enabled 1920x1080`.
  - `card0-HDMI-A-2` is `disconnected disabled`, and `card0-Writeback-1` is `unknown disabled`.
  - The earlier lease description said both HDMI connectors were unconnected (2026-11-27). On 2026-12-14 HDMI-A-1 had a sink. What is attached to it was not checked.
- **CRTCs** (debugfs `dri/0/state`, read with `sudo -n cat`):
  - `pixelvalve-1` (CRTC 90) is `enable=1 active=1`, mode `720x1280` 60 Hz, DSI-1.
  - `pixelvalve-2` (CRTC 102) is `enable=1 active=1`, mode `1920x1080` 60 Hz (148.5 MHz), HDMI-A-1.
  - `txp` (59), `pixelvalve-0` (78) and `pixelvalve-4` (114) are inactive.
  - Primary plane 79 (on CRTC 90) and primary plane 91 (on CRTC 102) both show one fb "allocated by [fbcon]", 1920x1280.
  - The atomic state holds 60 planes, as on the Pi 4 and on the CM4 on 2026-11-28.
- **Display holder.**
  - No compositor or display manager is active. `slint-launcher` is `inactive` and `disabled`. `display-manager`, `lightdm`, `gdm`, `sddm`, `greetd` and `weston` are all `inactive`.
  - The default target is `multi-user.target`.
  - No weston, labwc, wayfire, Xorg, sway, cage or slint process is running. The active display-related units are `getty@tty1.service` and a serial getty.
  - `fuser` listed no process on `/dev/dri/card0` (observed). The regression page of the same date read `HOLDER none` with `scripts/drm-holders.sh`. Only fbcon owns the primaries.
- **sudo -n** works for the login user.
- **Free space.** `/tmp` is a 1.9 GB tmpfs with 0 used, and `/` has 20 GB free. `/tmp` held 11 entries (with `.` and `..`). dmesg had 676 lines.
- **Plane reach** (composition-drm `probe`, read-only, nothing committed; `probe.txt`, `probe-raw.txt`):
  - CRTC 102 reaches 18 planes: primary 91, overlays 127-292 (16, shared) and cursor 688.
  - CRTC 90 reaches primary 79, the same 16 overlays and cursor 677.
  - This matches prediction row PC1 of [`liftoff-board-expect-bcm2711-source.md`](liftoff-board-expect-bcm2711-source.md) (1 + 16 + 1).
  - The probe's `MAX_PLANES` = 16 cut is taken over **both** outputs. It keeps 91, 79, overlays 127-248 (12), 688 and 677, and its `KEPT` lines name `dropped_reachable=259,270,281,292`.
  - So `real` offers the Rust planners 14 planes on CRTC 102 (13 of them for layers in cross-check v1). The Pi 4 had 16 on one output. This is why the topology is a new file and not `bcm2711-rpi4.xcheck`.
  - The overlays' current zpos are 1..12 for 127..248 and 17 for the cursors (raw view).
- **Choice of CRTC.** CRTC 102 / HDMI-A-1 was chosen because it was already active and it is the same pipe (`pixelvalve-2`, HDMI-A-1) as the Pi 4 run's CRTC 100. Its 1920x1080 mode also lets the rpi5 rectangles be reused unchanged. CRTC 90 (DSI) stayed as it was and no frame names it. A DSI run was not made (not measured).

### 3.2 display-guard around the run (2026-12-14)

`scripts/display-guard.sh` was copied to its own `mktemp -d` directory under `/tmp` on the board and run with `sudo -n` before and after the runner, as on the Pi 4.
`display-stop.txt`, verbatim (20:29:11Z; the `uptime` clock is the board's local time zone):

```
Mon 14 Dec 20:29:11 UTC 2026
tmp entries: 12
dmesg lines: 676
 05:29:11 up 16 min,  2 users,  load average: 0.30, 0.23, 0.15
detect exit 0
DISPLAY-GUARD none
stop exit 0
state file bytes: 0
```

`tmp entries: 12` counts the guard's own directory.
`display-restore.txt`, verbatim (20:30:33Z, after the runner had exited):

```
Mon 14 Dec 20:30:33 UTC 2026
DISPLAY-GUARD none
restore exit 0
after: slint-launcher inactive
after: display-manager inactive
after: lightdm inactive
after: gdm inactive
after: sddm inactive
after: greetd inactive
after: weston inactive
getty tty1: active
card0-DSI-1 connected 720x1280
card0-HDMI-A-1 connected 1920x1080
card0-HDMI-A-2 disconnected
card0-Writeback-1 unknown
exact-name harness processes: 0 0
dmesg lines: 676
```

The display-guard verdict is **`DISPLAY-GUARD none`, `restore exit 0`**. Nothing held the device, so nothing was stopped and nothing had to be restarted. The guard's directory was removed afterwards and checked to be gone.

### 3.3 The runner's own output (2026-12-14)

`script-stdout.txt`, verbatim; exit status 0:

```
SESSION start=2026-12-14 20:29Z (host UTC) kernel=6.12.47+rpt-rpi-v8 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card0-DSI-1 720x1280;mode card0-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver vc4, result in result.txt
classes: liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=29
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

The verdict lines, as printed by `scripts/liftoff-board-run.sh`:

```
restore: ok
run: ok
```

`script-stderr.txt` and `crosscheck.err` are empty. Frame 29's `skipped:unsupported-format` line was joined unchanged, as on the Pi 4.

**A first run was discarded (2026-12-14 20:26Z), for a redaction artefact and not for a board reason.**
- That first run was started with `BOARD_SSH` set to the full `user@host` login of the lease. The runner's `scrub` replaces the user part too, and the user name here is two letters that also occur in ordinary words. So `<board>` replaced them inside the frame name `alpha-pixel`, the kernel string `rpt-rpi-v8`, the driver line `pixel blend mode` and the board word in the frame file's origin path.
- That run's verdict lines were also `restore: ok` and `run: ok`, with the same classes (`liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=29`, observed (reterminal, 2026-12-14)). Its files were not kept.
- The kept run (20:29Z) passed `BOARD_SSH` as the host word only. The ssh configuration of the session supplies the same user, so it reached the same board as the same user.
- Before that rerun, the frame file's `origin` line was reworded so that it does not contain the board word. Nothing in the fetched files was then scrubbed.
- The runner and its scrub were not changed (outside this item). See §5.3 L-d.
- The board was the same in both runs, and both were `TEST_ONLY` only.

### 3.4 Post-run state (2026-12-14 20:30Z, read only)

Observed (reterminal, 2026-12-14):
- `/tmp` on the board holds 11 entries, as before the session, with no `liftoff-board.*`, guard or probe directory.
- CRTCs 90 and 102 are still `enable=1 active=1`, and primaries 79 and 91 still show the fbcon fb.
- The connector modes are the same as before.
- dmesg has 676 lines, as before, so neither run nor the probe added a kernel log line.
- `slint-launcher` is still `inactive` and `disabled`, as found.

The display is restored as found; it was never changed. Nothing was installed on the board. The board was not rebooted, no module was loaded, and no DRM, udev, seat or boot configuration was changed.

## 4. Summary (observed 2026-12-14)

| Class (`advise` against libliftoff) | Frames |
| --- | --- |
| `same-split`: the same layers on planes and composed | 29 |
| `liftoff-more-planes`: libliftoff placed a layer that `advise` composed or dropped | 5 (frames 22, 23, 25, 28, 34) |
| `not-compared(liftoff-skipped)` | 1 (frame 29) |

The class counts as printed are `liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=29` (35 frames).
Compared with the Pi 4 on 2026-12-08, the one extra `liftoff-more-planes` frame is frame 34 (§5 and §6).

Results across the three planners, observed (reterminal, 2026-12-14):
- **The kernel refused none of the requests.** Every `advise_refusals` and `engine_refusals` is `-`, and every libliftoff verdict is `accept`, except frame 29, which is skipped.
- No instability: `*_stable=1` on every compared frame.
- `advise` and `Engine::validate` gave the same assignment on every frame where both placed all layers (29 frames).
- Plane choice differs between the planners, as on the Pi 4, though the split is the same:
  - The Rust planners take the lowest overlays first (127, 138, ...) within the 14 planes `real` offers on CRTC 102.
  - libliftoff takes the cursor first (688), then the highest overlays: 292, 281, 270, 259, ....
  - Overlays 259-292 are not in `device-planes` (cut by `MAX_PLANES`, §3.1). libliftoff used all four and the kernel accepted them.
- **Frame 34 (`combo-16-layers-beyond-planes`, 16 layers)** split the planners. This is the one verdict that differs from the Pi 4:
  - libliftoff placed 16/16 on primary 91, overlays 149-292 and cursor 688, and the kernel accepted it under `TEST_ONLY`. CRTC 90 (DSI) stayed active with its own primary meanwhile.
  - `advise` placed 13/16. It put layers 0-2 into the composition target on primary 91, layers 3-14 on overlays 127-248 and layer 15 on cursor 688. Its blockers are `Combination` for layers 0-2, and it made 33 candidates and 1 check.
  - `plan` and `Engine::validate` refused it, `NoPlane{layer:14;reasons:OUTPUT|IN_USE}`, and sent no `TEST_ONLY`.
  - The triage is in §5.1.
- **Frame 27 (`combo-nv12`)** was accepted with NV12 on overlay 127 (Rust) and on cursor 688 (libliftoff). The LBM use was **not measured**.

Timings, observed (reterminal, 2026-12-14). Conditions: governor `ondemand` (max 1.5 GHz), not pinned; no compositor; single boot; two CRTCs active; release builds as in §1.
- **Rust planners, 100 iterations each, medians:**
  - `advise`:
    - 1 layer: 38.0-63.0 µs (frames 10, 17, 25).
    - 2 layers: 46.8-74.5 µs. The upper end is frames 3, 4, 24 and 28.
    - 3 layers: 54.6-77.2 µs.
    - 4 / 5 / 6 / 7 layers: 61.0 / 66.7 / 73.7 / 80.1 µs.
    - 16 layers: 458.8 µs, with a composition of three layers.
  - `Engine::plan+validate`:
    - 1 layer: 38.3-38.7 µs.
    - 2 layers: 47.8-72.6 µs.
    - 3 layers: 55.9-56.9 µs.
    - 4 / 5 / 6 / 7 layers: 63.2 / 69.8 / 77.4 / 110.3 µs.
  - Static refusals with no `TEST_ONLY`: 5.5-6.6 µs (frames 22, 23, 24, 28) and 20.8 µs (frame 34).
  - p99:
    - `advise`: at most 638.9 µs (frame 34); without frame 34, at most 169.8 µs (frame 0).
    - Engine: at most 127.7 µs (frame 16).
  - Two-layer medians fall into two groups. Most are about 47-51 µs; `advise` on frames 3, 4, 24 and 28 and the engine on frames 2-4 are about 71-75 µs. `advise` was also slower than the engine on frames 17 (63.0 against 38.3 µs) and 31 (77.2 against 56.3 µs), and the engine slower on frame 16 (110.3 against 80.1 µs). The cause was not investigated; the `ondemand` clock is a candidate, **not checked**.
- **libliftoff, one run per frame** (the driver times `liftoff_output_apply` once, so there is no median or p99):
  - `apply`: 86.6-107.5 µs for 1 layer; 137.5-271.5 µs for 2 layers; 1.21-1.22 ms for 3 layers; 17.26 ms for 4 layers; 269.1 ms for 5; 4.05 s for 6; 55.60 s for 7; and 11.71 s for 16 layers.
  - The last `TEST_ONLY` alone took 54.7-127.9 µs.
  - Single measurements; a median over repeated libliftoff runs is **not measured**.
- As on the Pi 4 and on BCM2712, the 7-layer frame took longer (55.60 s) than the 16-layer frame (11.71 s), observed (reterminal, 2026-12-14). The reading that the search ends early once every layer is placed is **inferred**, not checked in the source.
- The whole runner session took about 80 s (20:29:11Z guard stop to 20:30:33Z guard restore), observed (reterminal, 2026-12-14).

## 5. Triage (run of 2026-12-14)

Every frame where `advise`, `Engine::plan` + `validate` and libliftoff disagree with each other, or with the kernel's `TEST_ONLY` answer, has a row below.
Classes used: **expected model difference**, **hardware rule**, **harness artefact**, **lead**.

### 5.1 Disagreements between the planners (2026-12-14)

| Frame | What differs (observed (reterminal, 2026-12-14)) | Class | Triage and evidence |
| --- | --- | --- | --- |
| 22 `combo-upscale-2x`, 23 `combo-downscale-2x`, 28 `combo-nv12-upscale-2x` | libliftoff put the scaled layer on cursor 688 (`placed=2/2`), and the kernel accepted it. `advise` composed it (`advise_placed=1/2`, blocker `1:Static(SCALING)`, `advise_target=127`). `plan` and `Engine::validate` refused with `NoPlane{layer:1;reasons:OUTPUT\|SCALING}`, and no `TEST_ONLY` was sent. | **harness artefact** (input constraint) for the Rust side; **expected model difference** between `advise` and the engine | This is the same as on the Pi 4 (2026-12-08 §5.1) and on BCM2712. The frame file says `scaling=none`, so the Rust planners never offer a scaled layer to a plane. libliftoff has no static scaling rule and asks the kernel. The HVS5 scaler accepted 2x up and down of XR24 and 2x NV12 up on the cursor plane (prediction SC1). The extra `OUTPUT` bit, which the Pi 4 did not print: `device-planes` now include 79 and 677, which reach only CRTC 90, so those planes fail on output and the reason union carries it (**inferred** from the device-plane list, not traced). |
| 25 `combo-off-screen` | libliftoff placed the fully off-screen layer 1 on 688 (`placed=2/2`), and the kernel accepted it. `advise` and the engine left the layer out as invisible (`advise_placed=1/1`, engine `0:91`). | **expected model difference** | This is the same as on the Pi 4. The Rust core drops layers with no visible area, while libliftoff gives them a plane. vc4 accepts it (prediction H4). |
| 24 `combo-rotate-90` | All three compose layer 1: libliftoff `placed=1/2 composed=1`, `advise` `Static(TRANSFORM)`, engine `NoPlane{OUTPUT\|TRANSFORM}`. | **hardware rule** (agreement) | Listed because it is a partial result. No plane offers rotate-90 (prediction H3); libliftoff asked and was refused inside its search, as on the Pi 4. |
| 29 `combo-unsupported-format-HWLX` | Not compared: `real` could not make buffer 14 (`note: buffer 14 not made: unknown fourcc`), and the driver reports `skipped:unsupported-format`. | **harness artefact** (by design) | Expected. The frame tests the harness, not the kernel. |
| 34 `combo-16-layers-beyond-planes` | libliftoff 16/16 on 91, 149-292 and 688, accepted. `advise` 13/16: layers 0-2 composed into a target on 91, 3-14 on 127-248, 15 on 688, accepted. `plan` / `Engine::validate` refused `NoPlane{layer:14;reasons:OUTPUT\|IN_USE}` with no `TEST_ONLY`. On the Pi 4 all three accepted it 16/16. | **harness artefact** (the `MAX_PLANES` cut) for the Rust side; **expected model difference** between `advise` (it composes) and the engine (binding, no compose path); **hardware rule** observed for libliftoff; **lead** | The Rust planners see the device through composition-drm's cut view: 16 planes over **all active outputs**. With CRTC 90 active, two of the 16 slots go to its primary 79 and cursor 677. Two more (79, 677) do not reach CRTC 102 at all, so CRTC 102 gets 14 planes and 13 for layers. Overlays 259, 270, 281 and 292 are dropped (`probe.txt` `KEPT ... dropped_reachable=259,270,281,292`). Sixteen layers on 14 planes cannot be placed, so the engine refuses and `advise` composes the three bottom layers into one target. libliftoff enumerates the device's planes itself, reaches all 18 of CRTC 102, and the kernel accepted 16 active planes on CRTC 102 while CRTC 90 was active too. Through libliftoff's assignment, that is prediction PC3 ("no plane-count refusal reachable") holding with a second CRTC active, observed (reterminal, 2026-12-14). This `TEST_ONLY` accept is not a scan-out. On the Pi 4 the single active output gave the cut 16 planes on CRTC 100 and the frame fit. So the verdict change is caused by the board's display state (two active CRTCs) through the cut, not by a kernel difference (**inferred** from the two device-plane lists). |
| All 29 `same-split` frames | Different plane ids: the Rust side uses 127, 138, ... for the upper layers, and libliftoff uses 688, 292, 281, .... | **expected model difference** (plane order policy) | Both choices are valid for the kernel, which accepted both, as on the Pi 4. |

### 5.2 Where the run differs from the Pi 4 run and the prediction (2026-12-14)

The prediction is [`liftoff-board-expect-bcm2711-source.md`](liftoff-board-expect-bcm2711-source.md) §4. It was read from source and written for the Pi 4 topology (one output, 16 planes in the cut).
On this board it holds for the libliftoff column in the same way as the Pi 4 run (frames 22, 23, 24 and 28 as corrected on the Pi 4 page §5.2). It holds for every Rust row except frame 34.

| Frame | Predicted (for the Pi 4 topology) | Observed (reterminal, 2026-12-14) | Class | Triage |
| --- | --- | --- | --- | --- |
| 34 | accept / accept, cursor used for the last layer | libliftoff accept 16/16; `advise` accept 13/16 with composition; engine reject `NoPlane` | **harness artefact** (cut view with two outputs) | The prediction assumed `real` offers 16 planes on the output (one active CRTC). With two active CRTCs it offers 14 (§5.1). The kernel side of the prediction (PC3) holds through libliftoff. |
| 22, 23, 28 | libliftoff: reject SCALING (the Pi 4 page corrected this) | libliftoff accept, the scaled layer on cursor 688 | **expected model difference** | As on the Pi 4 page §5.2. |
| 26 `combo-partly-off-screen` | accept / accept | accept / accept, `same-split` | **hardware rule** confirmed | The kernel clips a partly outside destination (H4), as on the Pi 4. |

**Build question.** The board ran `6.12.47+rpt-rpi-v8`, older than the Pi 4's `6.12.62`. No verdict differs between the two kernels on frames 0-33. No frame scales past 2x, so the `6.18`-only TPZ check of the prediction (G1 / Q7) could not bind any frame (inferred, as on the Pi 4).

### 5.3 Leads for the planner (not done here)

- **L-a** (as on the Pi 4) The BCM2711 board topologies use `scaling=none`, so the Rust planners never ask the kernel about a scaled layer.
- **L-b** The Pi 4 page's lead L-b ("the `MAX_PLANES` = 16 cut shows only in plane choice") **now changes a verdict**. With two active CRTCs the cut leaves the Rust planners 14 planes on CRTC 102, and the 16-layer frame is refused by the engine and partly composed by `advise`, while the device reaches 18 planes. A per-output cut (16 planes reachable from the chosen output) would remove this. That is a change to composition-drm / `real`, outside this item.
- **L-c** NV12 LBM on HVS5 (G2) is still open.
- **L-d** `scripts/liftoff-board-run.sh` scrubs the user part of a `user@host` `BOARD_SSH`. A short user name such as a two-letter one is replaced inside ordinary words (§3.3). Scrubbing only whole-word matches, or not scrubbing the user part when it is shorter than some length, would avoid it. That is a script change, outside this item.
- **L-e** A run on CRTC 90 (DSI-1, 720x1280 portrait) was not made. It would need its own frame file, since this one names output 102 only.

## 6. Frame-by-frame comparison with the Pi 4 run of 2026-12-08

Made with `scripts/liftoff-real-compare.py`, which matches frames by index and name. Both files have the same 35 frame names in the same order.
The rectangles differ (1080x1080 output on the Pi 4, 1920x1080 here; the same fractions), so `same` means the same libliftoff verdict, placed and composed counts and agreement class on each board's own shapes.
Command (from the repository root):

```
python3 -I scripts/liftoff-real-compare.py --old-label rpi4 --new-label reterminal docs/liftoff-board-rpi4-2026-12-08/result.txt docs/liftoff-board-reterminal-2026-12-14/result.txt
```

Output, verbatim (exit 0):

## Comparison: rpi4 -> reterminal

### Header

| key | rpi4 | reterminal |
|---|---|---|
| format | liftoff-crosscheck real 1 | liftoff-crosscheck real 1 |
| date | 2026-12-08 | 2026-12-14 |
| kernel | Linux 6.12.62+rpt-rpi-v8 aarch64 | Linux 6.12.47+rpt-rpi-v8 aarch64 |
| driver | vc4 | vc4 |
| device | /dev/dri/card1 | /dev/dri/card0 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck | frames.xcheck |
| origin | observed 2026-12-03 docs/linux-board-scenarios-rpi4-2026-12-03.md and its raw logs; constraints read from hvs-backend-design.md, bcm2711-plane-count-source.md, bcm2711-dlist-limits-source.md | observed 2026-12-14 fresh read-only probe of the Seeed CM4 board, two active CRTCs (HDMI-A-1, DSI-1); transforms and max_source read from bcm2711-plane-count-source.md and hvs-backend-design.md |
| options | profile=Generic scaling=none | profile=Generic scaling=79=none,91=none,127=none,138=none,149=none,160=none,171=none,182=none,193=none,204=none,215=none,226=none,237=none,248=none,677=none,688=none |
| compose-target | XR24 linear opaque, the size of the output | XR24 linear opaque, the size of the output |
| device-outputs | 100 | 102,90 |
| device-planes | 89,125,136,147,158,169,180,191,202,213,224,235,246,257,268,686 | 79,91,127,138,149,160,171,182,193,204,215,226,237,248,677,688 |
| iterations | 100 | 100 |

Timings are not compared. Provenance: old observed (observed 2026-12-03 docs/linux-board-scenarios-rpi4-2026-12-03.md and its raw logs; constraints read from hvs-backend-design.md, bcm2711-plane-count-source.md, bcm2711-dlist-limits-source.md, 2026-12-08), new observed (observed 2026-12-14 fresh read-only probe of the Seeed CM4 board, two active CRTCs (HDMI-A-1, DSI-1); transforms and max_source read from bcm2711-plane-count-source.md and hvs-backend-design.md, 2026-12-14).

### Frames

| frame | name | rpi4 libliftoff | rpi4 placed | rpi4 composed | reterminal libliftoff | reterminal placed | reterminal composed | rpi4 class | reterminal class | change |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | two-planes | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 1 | rotate | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 2 | move-0 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 3 | move-900 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 4 | move-1800 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 5 | move-2700 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 6 | a-over-b | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 7 | b-over-a | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 8 | alpha-plane | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 9 | alpha-pixel | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 10 | combo-1-layer-full | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | same |
| 11 | combo-2-layers | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 12 | combo-3-layers | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | same |
| 13 | combo-4-layers | accept | 4/4 | - | accept | 4/4 | - | same-split | same-split | same |
| 14 | combo-5-layers | accept | 5/5 | - | accept | 5/5 | - | same-split | same-split | same |
| 15 | combo-6-layers | accept | 6/6 | - | accept | 6/6 | - | same-split | same-split | same |
| 16 | combo-7-layers | accept | 7/7 | - | accept | 7/7 | - | same-split | same-split | same |
| 17 | combo-1-layer-partial | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | same |
| 18 | combo-plane-alpha-50 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 19 | combo-argb-opaque | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 20 | combo-blend-premultiplied | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 21 | combo-blend-coverage | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 22 | combo-upscale-2x | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | same |
| 23 | combo-downscale-2x | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | same |
| 24 | combo-rotate-90 | accept | 1/2 | 1 | accept | 1/2 | 1 | same-split | same-split | same |
| 25 | combo-off-screen | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | same |
| 26 | combo-partly-off-screen | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 27 | combo-nv12 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 28 | combo-nv12-upscale-2x | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | same |
| 29 | combo-unsupported-format-HWLX | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | same |
| 30 | zpos-distinct-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | same |
| 31 | zpos-inverted-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | same |
| 32 | zpos-sparse-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | same |
| 33 | zpos-bg-on-top-2 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 34 | combo-16-layers-beyond-planes | accept | 16/16 | - | accept | 16/16 | - | same-split | liftoff-more-planes | changed |

### Summary

| change | frames |
|---|---|
| same | 34 |
| changed | 1 |
| only-old | 0 |
| only-new | 0 |
| total | 35 |

(End of the tool's output.)

Reading:
- The 34 `same` frames show the same libliftoff verdicts and the same agreement classes on both BCM2711 boards, observed (rpi4, 2026-12-08) and (reterminal, 2026-12-14).
- Frame 34 is the only change. libliftoff gave the same 16/16 on both boards; the class changed because the Rust side had 14 planes here (§5.1).
- The tool leaves out the layer:plane assignments. On both boards libliftoff took the cursor first and then the highest overlays (686, 290, ... on the Pi 4; 688, 292, ... here).

Timings side by side (not compared by the tool; both one boot each, governor `ondemand` not pinned, the Pi 4 at up to 1.8 GHz and the reTerminal at up to 1.5 GHz). **No cross-board speed statement is made.**

| Figure | rpi4, observed 2026-12-08 | reterminal, observed 2026-12-14 |
| --- | --- | --- |
| `advise` median, 4 / 5 / 6 / 7 layers | 93.2 / 99.0 / 104.1 / 109.7 µs | 61.0 / 66.7 / 73.7 / 80.1 µs |
| `Engine::plan+validate` median, 4 / 5 / 6 / 7 layers | 95.1 / 101.8 / 107.3 / 113.7 µs | 63.2 / 69.8 / 77.4 / 110.3 µs |
| libliftoff `apply` (once), 5 / 6 / 7 layers | 227.7 ms / 3.28 s / 44.84 s | 269.1 ms / 4.05 s / 55.60 s |
| libliftoff `apply` (once), 16 layers | 9.49 s | 11.71 s |

## 7. Limits of this run (2026-12-14)

- This is one run on one boot of one board. Assignments and verdicts are observations of this kernel and this display state (two active CRTCs) only.
- The Rust planners never asked the kernel about a scaled layer, because the file says `scaling=none`.
- Every libliftoff time is a single run per frame. The Rust times are medians over 100 iterations at an unpinned `ondemand` clock.
- The frame shapes are synthetic, on an observed device. This is not a compositor workload.
- No picture was checked: nothing captures this board's screens. A `TEST_ONLY` accept is not a picture, and nothing was committed.
- The host fake-model replay of the new frame file was **not measured** (not run).
- CRTC 90 (DSI-1) was not exercised.

## 8. Draft rows for `docs/open-issues.md` (drafts only, not applied)

These are drafts for whichever item next edits `docs/open-issues.md`, which plan #450 is changing. This page does not change that file.

Draft addition to WP5-04 (append to the board part of the row):

```markdown
Seeed reTerminal (CM4, BCM2711 / HVS5, vc4, kernel 6.12.47, CRTC 102 HDMI-A-1 1920x1080 with the DSI panel's CRTC 90 also active): one run, observed 2026-12-14 ([`liftoff-board-reterminal-2026-12-14.md`](liftoff-board-reterminal-2026-12-14.md)): 35 frames, `same-split` 29, `liftoff-more-planes` 5 (the Pi 4's four, plus the 16-layer frame: with two active CRTCs the `MAX_PLANES` = 16 cut leaves the Rust planners 14 planes on CRTC 102, so the engine refuses and `advise` composes three layers, while libliftoff places 16/16 on the 18 planes the CRTC reaches and the kernel accepts), `not-compared` 1; no kernel refusal of any planner's request; 34 of 35 frames the same as the Pi 4 run of 2026-12-08 (`liftoff-real-compare.py`). Portability evidence outside M1-M3; counts toward no milestone
```

Draft addition to WP5-06 (append to the timing part of the row):

```markdown
Seeed reTerminal (CM4, BCM2711), observed 2026-12-14, governor ondemand (max 1.5 GHz), single boot, two CRTCs active: `advise` medians 38.0-80.1 µs for 1-7 layers and 458.8 µs for 16 (three layers composed); `Engine::plan+validate` 38.3-110.3 µs for 1-7 layers; libliftoff `apply` once per frame: 4.05 s for 6 layers, 55.60 s for 7, 11.71 s for 16 ([`liftoff-board-reterminal-2026-12-14.md`](liftoff-board-reterminal-2026-12-14.md) §4). One board, not a benchmark package; no cross-board speed statement, no measured advantage and no milestone is claimed
```

## 9. Method (2026-12-14)

The ssh destination is written `<board>`. `$G` is the guard's work directory, and the runner makes its own `mktemp` directory.

```
# host
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh            # cross mode; -> liftoff-real-driver
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml   # -> liftoff-crosscheck
scripts/cross-aarch64.sh -p composition-drm --example probe                    # -> probe (preflight only)
# preflight, read only: sysfs connectors, debugfs dri/0/state, systemctl, sudo -n, df, then
ssh <board> -- '$D/probe /dev/dri/card0; $D/probe --raw /dev/dri/card0'   # $D a mktemp dir, removed after
cargo run -- convert probe.txt       # (KEPT lines removed, header added) then edited by hand
#   -> topologies/bcm2711-reterminal.xcheck; frames/board/reterminal-cm4.xcheck
# bin dir: driver_real (= liftoff-real-driver), liftoff-crosscheck
ssh <board> -- mktemp -d /tmp/lg.XXXXXX                               # -> $G; display-guard.sh copied there
ssh <board> -- 'sudo -n sh $G/display-guard.sh detect; sudo -n sh $G/display-guard.sh stop $G/display.state'
BOARD_SSH=<board host word> BOARD_SUDO="sudo -n" bash scripts/liftoff-board-run.sh --bin-dir BIN \
    --frames tools/liftoff-crosscheck/frames/board/reterminal-cm4.xcheck \
    --device /dev/dri/card0 --out OUT --iterations 100
ssh <board> -- 'sudo -n sh $G/display-guard.sh restore $G/display.state; systemctl is-active ...'
ssh <board> -- 'rm -rf $G; ls -a /tmp'
# every file through scripts/redact-board-log.sh (no change)
python3 -I scripts/liftoff-real-table.py --board reterminal docs/liftoff-board-reterminal-2026-12-14/result.txt
python3 -I scripts/liftoff-real-compare.py --old-label rpi4 --new-label reterminal \
    docs/liftoff-board-rpi4-2026-12-08/result.txt docs/liftoff-board-reterminal-2026-12-14/result.txt
```

The cross build fetched libliftoff, libdrm and the Debian arm64 sysroot into the dependency cache, as the script documents. No script was changed.

## 10. Per-frame tables (observed 2026-12-14)

These tables were made with `python3 -I scripts/liftoff-real-table.py --board reterminal docs/liftoff-board-reterminal-2026-12-14/result.txt`. The output is unchanged, except that its first heading (`## result.txt`) is left out.

### Versions and run

| key | value |
|---|---|
| format | liftoff-crosscheck real 1 |
| date | 2026-12-14 |
| kernel | Linux 6.12.47+rpt-rpi-v8 aarch64 |
| driver | vc4 |
| device | /dev/dri/card0 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck |
| origin | observed 2026-12-14 fresh read-only probe of the Seeed CM4 board, two active CRTCs (HDMI-A-1, DSI-1); transforms and max_source read from bcm2711-plane-count-source.md and hvs-backend-design.md |
| options | profile=Generic scaling=79=none,91=none,127=none,138=none,149=none,160=none,171=none,182=none,193=none,204=none,215=none,226=none,237=none,248=none,677=none,688=none |
| compose-target | XR24 linear opaque, the size of the output |
| device-outputs | 102,90 |
| device-planes | 79,91,127,138,149,160,171,182,193,204,215,226,237,248,677,688 |
| iterations | 100 |
| board label | reterminal |

Timing: observed 2026-12-14; wall time (std::time::Instant) around one call with its TEST_ONLY checks, median and p99 over 100 iterations, release build; liftoff_apply_ns and liftoff_test_ns are the C driver's own figures

Claim: one device, kernel and boot; TEST_ONLY only, nothing committed; no hardware milestone is claimed

Note: buffer 14 not made: unknown fourcc

### Frame 0 `two-planes`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:91 1:127 | - | - | 48.9 us observed (reterminal, 2026-12-14) | 169.8 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 | - | - | 50.1 us observed (reterminal, 2026-12-14) | 63.8 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 64.5 us observed (reterminal, 2026-12-14) (single sample) | apply 271.5 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 1 `rotate`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:91 1:127 | - | - | 48.6 us observed (reterminal, 2026-12-14) | 51.0 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 | - | - | 50.1 us observed (reterminal, 2026-12-14) | 51.4 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 62.9 us observed (reterminal, 2026-12-14) (single sample) | apply 245.7 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 2 `move-0`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:91 1:127 | - | - | 48.6 us observed (reterminal, 2026-12-14) | 78.5 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 | - | - | 72.6 us observed (reterminal, 2026-12-14) | 95.2 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 63.0 us observed (reterminal, 2026-12-14) (single sample) | apply 252.5 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 3 `move-900`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:91 1:127 | - | - | 71.0 us observed (reterminal, 2026-12-14) | 87.9 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 | - | - | 72.1 us observed (reterminal, 2026-12-14) | 76.4 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 61.9 us observed (reterminal, 2026-12-14) (single sample) | apply 215.0 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 4 `move-1800`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:91 1:127 | - | - | 70.8 us observed (reterminal, 2026-12-14) | 132.8 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 | - | - | 72.0 us observed (reterminal, 2026-12-14) | 85.2 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 61.1 us observed (reterminal, 2026-12-14) (single sample) | apply 210.9 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 5 `move-2700`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:91 1:127 | - | - | 48.5 us observed (reterminal, 2026-12-14) | 53.0 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 | - | - | 49.7 us observed (reterminal, 2026-12-14) | 52.7 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 61.7 us observed (reterminal, 2026-12-14) (single sample) | apply 207.7 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 6 `a-over-b`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:127 1:91 | - | - | 48.7 us observed (reterminal, 2026-12-14) | 61.2 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:127 1:91 | - | - | 50.0 us observed (reterminal, 2026-12-14) | 97.2 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:688 1:91 | - | - | test 61.3 us observed (reterminal, 2026-12-14) (single sample) | apply 219.8 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 7 `b-over-a`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:91 1:127 | - | - | 48.4 us observed (reterminal, 2026-12-14) | 50.9 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 | - | - | 50.0 us observed (reterminal, 2026-12-14) | 60.6 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 61.5 us observed (reterminal, 2026-12-14) (single sample) | apply 192.8 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 8 `alpha-plane`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:127 1:91 | - | - | 48.1 us observed (reterminal, 2026-12-14) | 54.0 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:127 1:91 | - | - | 49.7 us observed (reterminal, 2026-12-14) | 52.9 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:688 1:91 | - | - | test 60.9 us observed (reterminal, 2026-12-14) (single sample) | apply 190.3 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 9 `alpha-pixel`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:127 1:91 | - | - | 48.5 us observed (reterminal, 2026-12-14) | 58.6 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:127 1:91 | - | - | 50.2 us observed (reterminal, 2026-12-14) | 64.4 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:688 1:91 | - | - | test 60.6 us observed (reterminal, 2026-12-14) (single sample) | apply 190.9 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 10 `combo-1-layer-full`

layers=1 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:91 | - | - | 38.2 us observed (reterminal, 2026-12-14) | 40.9 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 | - | - | 38.6 us observed (reterminal, 2026-12-14) | 40.6 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 1/1 | 0:91 | - | - | test 54.7 us observed (reterminal, 2026-12-14) (single sample) | apply 86.6 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 11 `combo-2-layers`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:91 1:127 | - | - | 48.4 us observed (reterminal, 2026-12-14) | 50.5 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 | - | - | 50.3 us observed (reterminal, 2026-12-14) | 59.5 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 60.9 us observed (reterminal, 2026-12-14) (single sample) | apply 210.5 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 12 `combo-3-layers`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:91 1:127 2:138 | - | - | 55.7 us observed (reterminal, 2026-12-14) | 69.4 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 2:138 | - | - | 56.9 us observed (reterminal, 2026-12-14) | 58.8 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 3/3 | 0:91 1:292 2:688 | - | - | test 66.4 us observed (reterminal, 2026-12-14) (single sample) | apply 1.222 ms observed (reterminal, 2026-12-14) (single sample) |

### Frame 13 `combo-4-layers`

layers=4 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 4/4 | 0:91 1:127 2:138 3:149 | - | - | 61.0 us observed (reterminal, 2026-12-14) | 69.6 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 2:138 3:149 | - | - | 63.2 us observed (reterminal, 2026-12-14) | 80.9 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 4/4 | 0:91 1:281 2:292 3:688 | - | - | test 71.2 us observed (reterminal, 2026-12-14) (single sample) | apply 17.258 ms observed (reterminal, 2026-12-14) (single sample) |

### Frame 14 `combo-5-layers`

layers=5 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 5/5 | 0:91 1:127 2:138 3:149 4:160 | - | - | 66.7 us observed (reterminal, 2026-12-14) | 72.4 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 2:138 3:149 4:160 | - | - | 69.8 us observed (reterminal, 2026-12-14) | 93.8 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 5/5 | 0:91 1:270 2:281 3:292 4:688 | - | - | test 76.0 us observed (reterminal, 2026-12-14) (single sample) | apply 269.125 ms observed (reterminal, 2026-12-14) (single sample) |

### Frame 15 `combo-6-layers`

layers=6 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 6/6 | 0:91 1:127 2:138 3:149 4:160 5:171 | - | - | 73.7 us observed (reterminal, 2026-12-14) | 89.3 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 2:138 3:149 4:160 5:171 | - | - | 77.4 us observed (reterminal, 2026-12-14) | 103.7 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 6/6 | 0:91 1:259 2:270 3:281 4:292 5:688 | - | - | test 80.5 us observed (reterminal, 2026-12-14) (single sample) | apply 4047.696 ms observed (reterminal, 2026-12-14) (single sample) |

### Frame 16 `combo-7-layers`

layers=7 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 7/7 | 0:91 1:127 2:138 3:149 4:160 5:171 6:182 | - | - | 80.1 us observed (reterminal, 2026-12-14) | 110.4 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 2:138 3:149 4:160 5:171 6:182 | - | - | 110.3 us observed (reterminal, 2026-12-14) | 127.7 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 7/7 | 0:91 1:248 2:259 3:270 4:281 5:292 6:688 | - | - | test 87.9 us observed (reterminal, 2026-12-14) (single sample) | apply 55601.485 ms observed (reterminal, 2026-12-14) (single sample) |

### Frame 17 `combo-1-layer-partial`

layers=1 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:91 | - | - | 63.0 us observed (reterminal, 2026-12-14) | 134.2 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 | - | - | 38.3 us observed (reterminal, 2026-12-14) | 53.3 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 1/1 | 0:91 | - | - | test 58.4 us observed (reterminal, 2026-12-14) (single sample) | apply 107.5 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 18 `combo-plane-alpha-50`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:91 1:127 | - | - | 47.5 us observed (reterminal, 2026-12-14) | 51.8 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 | - | - | 48.2 us observed (reterminal, 2026-12-14) | 50.5 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 62.8 us observed (reterminal, 2026-12-14) (single sample) | apply 215.1 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 19 `combo-argb-opaque`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:91 1:127 | - | - | 47.8 us observed (reterminal, 2026-12-14) | 57.4 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 | - | - | 48.9 us observed (reterminal, 2026-12-14) | 50.7 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 61.9 us observed (reterminal, 2026-12-14) (single sample) | apply 215.4 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 20 `combo-blend-premultiplied`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:91 1:127 | - | - | 47.8 us observed (reterminal, 2026-12-14) | 55.0 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 | - | - | 49.0 us observed (reterminal, 2026-12-14) | 58.6 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 61.4 us observed (reterminal, 2026-12-14) (single sample) | apply 216.3 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 21 `combo-blend-coverage`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:91 1:127 | - | - | 47.6 us observed (reterminal, 2026-12-14) | 49.2 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 | - | - | 49.1 us observed (reterminal, 2026-12-14) | 50.5 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 61.4 us observed (reterminal, 2026-12-14) (single sample) | apply 224.4 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 22 `combo-upscale-2x`

layers=2 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:91 1:- | 1 | - | 50.9 us observed (reterminal, 2026-12-14) | 65.9 us observed (reterminal, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:OUTPUT\|SCALING} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:OUTPUT\|SCALING} | - | none | - | - | 5.5 us observed (reterminal, 2026-12-14) | 5.8 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 63.9 us observed (reterminal, 2026-12-14) (single sample) | apply 220.2 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 23 `combo-downscale-2x`

layers=2 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:91 1:- | 1 | - | 51.5 us observed (reterminal, 2026-12-14) | 52.9 us observed (reterminal, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:OUTPUT\|SCALING} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:OUTPUT\|SCALING} | - | none | - | - | 5.5 us observed (reterminal, 2026-12-14) | 7.4 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 63.9 us observed (reterminal, 2026-12-14) (single sample) | apply 218.9 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 24 `combo-rotate-90`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:91 1:- | 1 | - | 73.9 us observed (reterminal, 2026-12-14) | 109.4 us observed (reterminal, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:OUTPUT\|TRANSFORM} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:OUTPUT\|TRANSFORM} | - | none | - | - | 5.5 us observed (reterminal, 2026-12-14) | 5.7 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 1/2 | 0:91 1:- | 1 | - | test 56.2 us observed (reterminal, 2026-12-14) (single sample) | apply 137.5 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 25 `combo-off-screen`

layers=2 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:91 | - | - | 38.0 us observed (reterminal, 2026-12-14) | 42.7 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 | - | - | 38.7 us observed (reterminal, 2026-12-14) | 40.5 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 61.3 us observed (reterminal, 2026-12-14) (single sample) | apply 224.4 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 26 `combo-partly-off-screen`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:91 1:127 | - | - | 47.6 us observed (reterminal, 2026-12-14) | 63.9 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 | - | - | 48.5 us observed (reterminal, 2026-12-14) | 91.8 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 61.8 us observed (reterminal, 2026-12-14) (single sample) | apply 210.4 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 27 `combo-nv12`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:91 1:127 | - | - | 51.0 us observed (reterminal, 2026-12-14) | 64.3 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 | - | - | 53.2 us observed (reterminal, 2026-12-14) | 72.9 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 64.7 us observed (reterminal, 2026-12-14) (single sample) | apply 235.4 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 28 `combo-nv12-upscale-2x`

layers=2 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:91 1:- | 1 | - | 74.5 us observed (reterminal, 2026-12-14) | 112.4 us observed (reterminal, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:OUTPUT\|SCALING} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:OUTPUT\|SCALING} | - | none | - | - | 6.6 us observed (reterminal, 2026-12-14) | 13.6 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:91 1:688 | - | - | test 63.6 us observed (reterminal, 2026-12-14) (single sample) | apply 223.4 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 29 `combo-unsupported-format-HWLX`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)` skipped=`buffer-14-not-made`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| libliftoff | skipped:unsupported-format | - | - | - | - | not measured | not measured |

### Frame 30 `zpos-distinct-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:91 1:127 2:138 | - | - | 55.0 us observed (reterminal, 2026-12-14) | 65.7 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 2:138 | - | - | 56.2 us observed (reterminal, 2026-12-14) | 59.0 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 3/3 | 0:91 1:292 2:688 | - | - | test 66.0 us observed (reterminal, 2026-12-14) (single sample) | apply 1.208 ms observed (reterminal, 2026-12-14) (single sample) |

### Frame 31 `zpos-inverted-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:138 1:127 2:91 | - | - | 77.2 us observed (reterminal, 2026-12-14) | 93.5 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:138 1:127 2:91 | - | - | 56.3 us observed (reterminal, 2026-12-14) | 102.6 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 3/3 | 0:688 1:292 2:91 | - | - | test 65.2 us observed (reterminal, 2026-12-14) (single sample) | apply 1.206 ms observed (reterminal, 2026-12-14) (single sample) |

### Frame 32 `zpos-sparse-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:91 1:127 2:138 | - | - | 54.6 us observed (reterminal, 2026-12-14) | 84.1 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:91 1:127 2:138 | - | - | 55.9 us observed (reterminal, 2026-12-14) | 73.2 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 3/3 | 0:91 1:292 2:688 | - | - | test 65.9 us observed (reterminal, 2026-12-14) (single sample) | apply 1.207 ms observed (reterminal, 2026-12-14) (single sample) |

### Frame 33 `zpos-bg-on-top-2`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:127 1:91 | - | - | 46.8 us observed (reterminal, 2026-12-14) | 53.4 us observed (reterminal, 2026-12-14) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:127 1:91 | - | - | 47.8 us observed (reterminal, 2026-12-14) | 50.4 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 2/2 | 0:688 1:91 | - | - | test 61.3 us observed (reterminal, 2026-12-14) (single sample) | apply 209.9 us observed (reterminal, 2026-12-14) (single sample) |

### Frame 34 `combo-16-layers-beyond-planes`

layers=16 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 13/16 | 0:- 1:- 2:- 3:127 4:138 5:149 6:160 7:171 8:182 9:193 10:204 11:215 12:226 13:237 14:248 15:688 | 0,1,2 | - | 458.8 us observed (reterminal, 2026-12-14) | 638.9 us observed (reterminal, 2026-12-14) |
| engine plan (static) | reject:NoPlane{layer:14;reasons:OUTPUT\|IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:14;reasons:OUTPUT\|IN_USE} | - | none | - | - | 20.8 us observed (reterminal, 2026-12-14) | 29.2 us observed (reterminal, 2026-12-14) |
| libliftoff | accept | 16/16 | 0:91 1:149 2:160 3:171 4:182 5:193 6:204 7:215 8:226 9:237 10:248 11:259 12:270 13:281 14:292 15:688 | - | - | test 127.9 us observed (reterminal, 2026-12-14) (single sample) | apply 11710.152 ms observed (reterminal, 2026-12-14) (single sample) |

### Summary

| class | frames |
|---|---|
| liftoff-more-planes | 5 |
| not-compared(liftoff-skipped) | 1 |
| same-split | 29 |
| total | 35 |

