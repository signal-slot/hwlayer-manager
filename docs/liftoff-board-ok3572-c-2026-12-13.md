# libliftoff cross-check on a real kernel: Forlinx OK3572-C (RK3572 / VOP2), 2026-12-13

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is the first real-kernel run of the WP5-04 / WP5-06 cross-check on RK3572 (`docs/wp5-04-crosscheck-plan.md` §5 items 2-4), and the first on any Rockchip VOP2 kernel.
The earlier board reports are BCM2712 ([`liftoff-board-rpi5-2026-11-29.md`](liftoff-board-rpi5-2026-11-29.md)), BCM2711 ([`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md)) and the i.MX95 ([`liftoff-board-imx95-2026-12-03.md`](liftoff-board-imx95-2026-12-03.md)); this page follows the BCM2711 page's layout.
It ran on one Forlinx OK3572-C under the Forlinx vendor kernel 6.12.58 (driver `rockchip`, VOP2) on 2026-12-13 (UTC), with the frame file `tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck` (35 frames).
Three planners ran on every frame:
- libliftoff's own allocation through `TEST_ONLY` (`c/real/driver_real.c`);
- `composition_core::advise`, with the device's `TEST_ONLY` check as its callback;
- `planner::plan`, followed by `Engine::validate`.

There is no written-before-the-run prediction page for RK3572. The run is compared with the host fake-driver replay of the same frame file (the Rust model as the kernel, §5.2) and with what [`rk3572-display-source.md`](rk3572-display-source.md) reads from source (§5.3).
**`scripts/liftoff-board-run.sh` itself printed `restore: ok` and `run: ok`** (§3).
Only `TEST_ONLY` commits were sent, and nothing was committed to the display.

The result describes one device, one kernel and one boot. **It is portability evidence outside milestones M1-M3. It is never claimed for M1, M2 or M3, and no hardware milestone is claimed.**

Tags used on this page: **observed 2026-12-13** (from the board, board `date -u`), **read from source** (file named), **inferred**, **not measured**.

Raw files are in `liftoff-board-ok3572-c-2026-12-13/`:
- the runner's fetched files: `result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt` and `summary.txt`;
- `script-stdout.txt` (everything the runner printed on stdout) and `script-stderr.txt` (empty);
- `probe.txt` and `probe-raw.txt`: the read-only probe of the same session (composition-drm example `probe`, with and without `--raw`);
- `dmesg-added-by-run.txt`: the 16 kernel log lines the run added (§3, §5);
- `board-after.txt`: the read-only state check after the run;
- `fake-replay.txt`: the host replay with the fake driver (§5.2), the driver's host path replaced by a placeholder;
- `binaries.sha256.txt`: sha256 of the two board binaries and the probe, and the driver's build versions.

Every file went through `scripts/redact-board-log.sh`, which changed nothing.
`scripts/check-no-board-secrets.sh -- docs/liftoff-board-ok3572-c-2026-12-13/*` (path form) reports `clean (files)`.
The runner's own scrub (it replaces every word of the ssh target with `<board>`) rewrote the board label inside the fixture file name quoted in `result.txt`'s `origin` line (`fixtures/rk3572-<board>-2026-12-13.probe.txt`); the file meant is `fixtures/rk3572-ok3572-c-2026-12-13.probe.txt`. The raw file is left as captured.

## 1. Versions and setup (observed 2026-12-13 unless tagged)

| Item | Value |
| --- | --- |
| Board | Forlinx OK3572-C (FET3572-C SoM, Rockchip RK3572), factory Buildroot 2025.02.7 image, 8 CPUs seen by Linux |
| Kernel | `6.12.58` (`Linux 6.12.58 aarch64`, Forlinx vendor kernel built 2026-06-03), the same as on 2026-12-12 |
| DRM driver | `rockchip` 4.0.0 on `/dev/dri/card0` (`driver.err`, `probe-raw.txt`); the only card |
| libdrm in the driver | `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver |
| libliftoff | pin `c4226a7` (v0.5.0, commit `c4226a79b7a5`) |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64. Compiler: Ubuntu clang 18.1.3. Linker: the bootstrapped GNU ld (`binutils-aarch64-linux-gnu 2.44-3`). Debian arm64 sysroot: `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1` (`binaries.sha256.txt`) |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, rustc 1.100.1, `aarch64-unknown-linux-musl`, release, static |
| Repository commit | `a3f124fea0ec` (both binaries and the probe were built from it, before the new frame files existed; the frame file is copied by the runner, not compiled in) |
| Frame file | `tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck`, 35 frames |
| Runner options | `BOARD_SSH=<board>` (root login, so no `BOARD_SUDO`), `--device /dev/dri/card0`, `--iterations 100`, no `--display-unit` (no compositor was running, §3) |
| Blend enum from the device | `opaque=2 premul=0 coverage=1` (`driver.err`), the same values as on BCM2712 and BCM2711 |
| `real` header | `options: profile=Generic scaling=up:0x80000/down:0x80000`; `device-outputs: 94,141`; `device-planes: 59,106,149,167,184,203,77,124` (8) |
| Output used | CRTC 94 (video port 0, `PORT_ID` 0), driving `HDMI-A-1` (connector 230), 1920x1080 @ 60 Hz. **HDMI-A-1 was `connected` at session time, so it was chosen** (the item's rule: HDMI-A-1 if connected, else DSI-1). `DSI-1` (connector 257, CRTC 141, 1024x600) was connected too and is used by no frame |
| Planes on CRTC 94 | 5: primary 59, overlays 149, 167, 184, cursor 77 (probe `KEPT output=0 crtc=94 primary=59 overlay=149,167,184 cursor=77 dropped_reachable=-`). 149 and 167 also reach CRTC 141 |
| Timing conditions | 8 CPUs; cpufreq governor `schedutil` on all 8, not pinned; load average 0.02 before the run. No compositor was running. Other board processes (Bluetooth, adbd, lighttpd, vsftpd, tailscaled) were running and not stopped |

Session times (board `date -u`, observed 2026-12-13): first read 11:14:43Z; probe 11:18:15Z; pre-run state 11:20:31Z; runner session `2026-12-13 11:20Z` (host UTC, `header.txt`); post-run state 11:20:56Z. The whole runner (copy, 35 frames with 100 iterations each, fetch, clean-up) finished inside that 25 s window.

## 2. Origin labels

| Data | Origin label |
| --- | --- |
| Frame shapes | **synthetic shape**, adapted from the i.MX95 M1 frames via `nanopc-t6-rk3588.xcheck` and `rpi5-bcm2712.xcheck` (same 1920x1080 rectangles, `output=94`); same 35 frame names as the NanoPC-T6 file (read from source) |
| Topology lines of the frame file | **observed 2026-12-13** (`topologies/rk3572-ok3572-c.xcheck`, from `fixtures/rk3572-ok3572-c-2026-12-13.probe.txt`); transforms, scaling and `max_source` **read from source** (`rk3572-display-source.md` Q1). `real` does not use the plane lines; its capabilities come from the device. Only the first `scaling=` (plane 59: 8x up, 8x down) and `profile` are taken from the file |
| Assignments, verdicts, refusals and times in `result.txt` / `liftoff.out` | **observed 2026-12-13** |
| Kernel log lines in `dmesg-added-by-run.txt` | **observed 2026-12-13** |
| Display state before and after, plane list, versions | **observed 2026-12-13**, read only (sysfs, `ps`, `dmesg | wc -l`, the probe) |
| Host fake-model answers (`fake-replay.txt`) | host replay of 2026-12-13, libliftoff `c4226a7`, fake libdrm; **no hardware claim** |
| Window names (Esmart0, Cluster0, ...) for plane ids | **inferred** from type, outputs mask and format count against the source's tables; the `NAME` bit values (1, 4, 16, 256, 64 on CRTC 94's planes) are observed, their meaning is not read |

## 3. Session, display state and verdict lines (2026-12-13)

**Display as found** (11:14-11:20Z, observed 2026-12-13, read only):
- No compositor was running: no `weston`, `weston-keyboard` or `weston-desktop-shell` process (`ps`). The 2026-12-12 sessions found weston running and restarted it after their run; the board had been up about 21 h 49 min at 11:14Z, so it booted after those sessions, and weston was not running in this boot (why was not checked; `/etc/init.d/S49weston` is present). This session did not stop or start anything.
- The image has no systemd, so `display-guard.sh detect` (run by the runner) printed nothing: `DISPLAY-ACTIVE-UNITS:` is empty.
- sysfs: `card0-DSI-1` connected (1024x600), `card0-HDMI-A-1` connected (1920x1080 first mode; the probe lists 20 modes), `card0-Writeback-1` connected.
- Probe: CRTC 94 active 1920x1080 @ 60.000 Hz, CRTC 141 active 1024x600 @ 56.059 Hz; every plane `attached to none` (`FB_ID 0`, `CRTC_ID 0`). The current zpos values are 59:0, 77:9, 106:1, 124:9, 149:1, 167:4, 184:6, 203:7.
- dmesg had 1701 lines. `/tmp` held 5 entries besides `.` and `..` (`.rkaiq_3A`, `dbus`, `fontconfig`, `lighttpd`, `resolv.conf`). `lsmod` listed 5 modules.

No display unit or compositor needed stopping, so no `--display-unit` was given and no `display-guard.sh` stop/restore was run besides the runner's own `detect`.

**The runner's own output** (`script-stdout.txt`, verbatim; exit status 0):

```
SESSION start=2026-12-13 11:20Z (host UTC) kernel=6.12.58 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card0-DSI-1 1024x600;mode card0-HDMI-A-1 1920x1080;mode card0-Writeback-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver rockchip, result in result.txt
classes: liftoff-more-planes=4 not-compared(liftoff-skipped)=1 same-split=30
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

`script-stderr.txt` is empty. No hand-repeat was needed. Frame 29's `skipped:unsupported-format` line was joined unchanged, as on BCM2712 and BCM2711.

**Kernel log during the run** (observed 2026-12-13): dmesg grew from 1701 to 1717 lines. The 16 new lines (`dmesg-added-by-run.txt`) are all `vop2_plane_atomic_check` messages at `*ERROR*` level, printed for `TEST_ONLY` requests:
- 13 × `Invalid source: WxH. max input: 256x256 at Cursor0` with W x H = 960x540 (6), 480x270 (4) and 1920x1080 (3);
- 3 × `... is invisible(src: pos[0, 0] rect[240 x 135] dst: pos[1936, 0] rect[240 x 135]` (once for `Esmart0-win0`, twice for `Cursor0`): the off-screen layer of frame 25.

Every `advise_refusals` and `engine_refusals` in `result.txt` is `-`, so the Rust planners sent none of the refused requests: the refused ones are libliftoff's trial commits inside `liftoff_output_apply` (**inferred** from the refusal lists and from libliftoff's search order, which tries the highest-zpos plane, cursor 77, first). The log confirms the name `Cursor0` for plane 77 and `Esmart0-win0` for plane 59 (observed).

**Post-run state** (11:20:56Z, observed 2026-12-13, read only, `board-after.txt`):
- No weston, `driver_real` or `liftoff-crosscheck` process.
- `/tmp` holds the same 5 entries as before, with no `liftoff-board.*` directory; the probe's own `mktemp` directory was removed at 11:18Z and checked gone.
- Connectors as before: DSI-1 1024x600, HDMI-A-1 1920x1080, Writeback-1, all `connected`.
- dmesg 1717 lines (the 16 above). Load average 0.01.

The display is as found; it was never changed. Nothing was installed on the board. The board was not rebooted, no module was loaded, and no DRM, udev, seat or boot configuration was changed. No process of this session is left on the board.

## 4. Summary (observed 2026-12-13)

| Class (`advise` against libliftoff) | Frames |
| --- | --- |
| `same-split`: the same number of layers on planes | 30 |
| `liftoff-more-planes`: libliftoff placed more layers on planes than `advise` | 4 (frames 15, 16, 25, 34) |
| `not-compared(liftoff-skipped)` | 1 (frame 29) |

Class counts as printed: **`classes: liftoff-more-planes=4 not-compared(liftoff-skipped)=1 same-split=30`** (35 frames). The counts match BCM2711 and BCM2712, but the frames do not: here the scaled frames 22, 23 and 28 are `same-split` and the plane-count frames 15, 16 and 34 are `liftoff-more-planes`.

Per-frame verdicts of all three planners (observed 2026-12-13), with the fake-replay class of the same frame (host, 2026-12-13):

| # | Frame | Layers | `advise` (placed, planes) | `plan` / `Engine::validate` | libliftoff (placed, planes) | Board class (observed 2026-12-13) | Fake replay, structural / full (host, 2026-12-13) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | `two-planes` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:184` | `same-split` | both-accept / both-accept |
| 1 | `rotate` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:184` | `same-split` | both-accept / both-accept |
| 2 | `move-0` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:184` | `same-split` | both-accept / both-accept |
| 3 | `move-900` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:184` | `same-split` | both-accept / both-accept |
| 4 | `move-1800` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:184` | `same-split` | both-accept / both-accept |
| 5 | `move-2700` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:184` | `same-split` | both-accept / both-accept |
| 6 | `a-over-b` | 2 | accept 2/2 `0:149 1:59` | accept / accept `0:149 1:59` | accept 2/2 `0:184 1:59` | `same-split` | both-accept / both-accept |
| 7 | `b-over-a` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:184` | `same-split` | both-accept / both-accept |
| 8 | `alpha-plane` | 2 | accept 2/2 `0:149 1:59` | accept / accept `0:149 1:59` | accept 2/2 `0:184 1:59` | `same-split` | both-accept / both-accept |
| 9 | `alpha-pixel` | 2 | accept 2/2 `0:149 1:59` | accept / accept `0:149 1:59` | accept 2/2 `0:184 1:59` | `same-split` | both-accept / both-accept |
| 10 | `combo-1-layer-full` | 1 | accept 1/1 `0:59` | accept / accept `0:59` | accept 1/1 `0:59` | `same-split` | both-accept / both-accept |
| 11 | `combo-2-layers` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:77` | `same-split` | both-accept / both-accept |
| 12 | `combo-3-layers` | 3 | accept 3/3 `0:59 1:149 2:167` | accept / accept `0:59 1:149 2:167` | accept 3/3 `0:59 1:184 2:77` | `same-split` | both-accept / both-accept |
| 13 | `combo-4-layers` | 4 | accept 4/4 `0:59 1:149 2:167 3:184` | accept / accept `0:59 1:149 2:167 3:184` | accept 4/4 `0:59 1:167 2:184 3:77` | `same-split` | both-accept / both-accept |
| 14 | `combo-5-layers` | 5 | accept 5/5 `0:59 1:149 2:167 3:184 4:77` | accept / accept `0:59 1:149 2:167 3:184 4:77` | accept 5/5 `0:59 1:149 2:167 3:184 4:77` | `same-split` | both-accept / both-accept |
| 15 | `combo-6-layers` | 6 | accept 4/6 `0:- 1:- 2:149 3:167 4:184 5:77` composed 0,1 (target on 59) | reject:NoPlane{layer:5;reasons:OUTPUT\|IN_USE} / same | accept 5/6 `0:- 1:59 2:149 3:167 4:184 5:77` composed 0 | `liftoff-more-planes` | both-reject / both-reject |
| 16 | `combo-7-layers` | 7 | accept 4/7 `0:- 1:- 2:- 3:149 4:167 5:184 6:77` composed 0,1,2 (target on 59) | reject:NoPlane{layer:5;reasons:OUTPUT\|IN_USE} / same | accept 5/7 `0:- 1:- 2:59 3:149 4:167 5:184 6:77` composed 0,1 | `liftoff-more-planes` | both-reject / both-reject |
| 17 | `combo-1-layer-partial` | 1 | accept 1/1 `0:59` | accept / accept `0:59` | accept 1/1 `0:59` | `same-split` | both-accept / both-accept |
| 18 | `combo-plane-alpha-50` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:77` | `same-split` | both-accept / both-accept |
| 19 | `combo-argb-opaque` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:77` | `same-split` | both-accept / both-accept |
| 20 | `combo-blend-premultiplied` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:77` | `same-split` | both-accept / both-accept |
| 21 | `combo-blend-coverage` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:77` | `same-split` | both-accept / both-accept |
| 22 | `combo-upscale-2x` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:184` | `same-split` | both-accept / both-accept |
| 23 | `combo-downscale-2x` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:184` | `same-split` | both-accept / both-accept |
| 24 | `combo-rotate-90` | 2 | accept 1/2 `0:59 1:-` composed 1 | reject:NoPlane{layer:1;reasons:OUTPUT\|TRANSFORM} / same | accept 1/2 `0:59 1:-` composed 1 | `same-split` | both-reject / both-reject |
| 25 | `combo-off-screen` | 2 | accept 1/1 `0:59` (layer 1 invisible, left out) | accept / accept `0:59` | accept 2/2 `0:59 1:77` | `liftoff-more-planes` | core-only / core-only |
| 26 | `combo-partly-off-screen` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:77` | `same-split` | core-only / core-only |
| 27 | `combo-nv12` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:184` | `same-split` | both-accept / both-accept |
| 28 | `combo-nv12-upscale-2x` | 2 | accept 2/2 `0:59 1:149` | accept / accept `0:59 1:149` | accept 2/2 `0:59 1:184` | `same-split` | both-accept / both-accept |
| 29 | `combo-unsupported-format-HWLX` | 2 | skipped (`buffer-14-not-made`) | skipped | skipped:unsupported-format | `not-compared(liftoff-skipped)` | both-reject / both-reject |
| 30 | `zpos-distinct-3` | 3 | accept 3/3 `0:59 1:149 2:167` | accept / accept `0:59 1:149 2:167` | accept 3/3 `0:59 1:184 2:77` | `same-split` | both-accept / both-accept |
| 31 | `zpos-inverted-3` | 3 | accept 3/3 `0:167 1:149 2:59` | accept / accept `0:167 1:149 2:59` | accept 3/3 `0:184 1:167 2:59` | `same-split` | both-accept / both-accept |
| 32 | `zpos-sparse-3` | 3 | accept 3/3 `0:59 1:149 2:167` | accept / accept `0:59 1:149 2:167` | accept 3/3 `0:59 1:184 2:77` | `same-split` | both-accept / both-accept |
| 33 | `zpos-bg-on-top-2` | 2 | accept 2/2 `0:149 1:59` | accept / accept `0:149 1:59` | accept 2/2 `0:184 1:59` | `same-split` | both-accept / both-accept |
| 34 | `combo-8-layers-beyond-planes` | 8 | accept 4/8 `0:- 1:- 2:- 3:- 4:149 5:167 6:184 7:77` composed 0-3 (target on 59) | reject:NoPlane{layer:5;reasons:OUTPUT\|IN_USE} / same | accept 5/8 `0:- 1:- 2:- 3:59 4:149 5:167 6:184 7:77` composed 0,1,2 | `liftoff-more-planes` | both-reject / both-reject |

Results across the three planners, observed 2026-12-13:
- **The kernel refused none of the final requests.** Every `advise_refusals` and `engine_refusals` is `-`, and every libliftoff verdict is `accept`, except frame 29, which is skipped. The kernel did refuse 13 of libliftoff's trial commits (cursor sources above 256x256, §3).
- No instability: `*_stable=1` on all 68 Rust timing lines (34 compared frames × 2).
- `advise` and `Engine::validate` gave the same assignment on every frame where both placed all visible layers (30 frames; frame 24 and the three plane-count frames aside).
- **All 5 planes of CRTC 94 take ordinary layers, the cursor plane included.** Frame 14 (`combo-5-layers`) was accepted 5/5 by all three planners on 59, 149, 167, 184 and 77, with the 240x135 XR24 layer on cursor 77. libliftoff put a 240x135 layer on 77 in 15 frames (11-16, 18-21, 25, 26, 30, 32, 34).
- **The cursor plane's 256x256 source limit is real** (read from source in `rk3572-display-source.md`, now observed): the kernel refused 960x540, 480x270 and 1920x1080 sources on `Cursor0` (`dmesg-added-by-run.txt`), and libliftoff then chose overlay 184.
- **Scaling** (frames 22, 23, 28): 2x up, 2x down and 2x NV12 up were accepted on Cluster 149 (Rust planners) and on Msmart 184 (libliftoff).
- **NV12** (frame 27) was accepted on 149 (Rust) and 184 (libliftoff); whether the kernel accepts it on 167 or 59 was not asked.
- **zpos**: frames 6, 8, 9, 31 and 33 put the primary 59 above an overlay (`0:149 1:59`, `0:167 1:149 2:59`), and the kernel accepted every such request: zpos is writable on the primary here, as the probe's mutable range 0..9 says.
- Plane choice differs, though the split is the same: the Rust planners take the lowest overlay ids first (149, 167, 184, then 77); libliftoff takes the highest-zpos planes first (77, then 184, 167, 149; current zpos 9, 6, 4, 1).

Timings, observed 2026-12-13. Conditions: governor `schedutil`, not pinned; no compositor; single boot; release builds as in §1.
- **Rust planners, 100 iterations each, medians:**
  - `advise`: 25.2-25.6 µs for 1 layer; 31.3-32.3 µs for 2 layers, except frames 0 (41.3), 1 (56.1) and 28 (48.9); 36.9-37.9 µs for 3 layers, except frame 31 (54.1); 61.9 / 68.2 µs for 4 / 5 layers; 74.5 / 96.6 / 142.7 µs for the 6 / 7 / 8-layer splits (frames 15, 16, 34, which include the second planning of the composed candidate).
  - `Engine::plan+validate`: 25.7-26.5 µs for 1 visible layer; 32.2-33.4 µs for 2 layers, except frame 0 (42.5); 38.2-39.2 µs for 3 layers; 43.8 / 86.5 µs for 4 / 5 layers.
  - Static refusals with no `TEST_ONLY` (frames 15, 16, 24, 34): 4.1-8.2 µs.
  - p99 is at most 283.8 µs (frame 1, `advise`); every other p99 is at most 178.6 µs (frame 34, `advise`).
  - `advise` was slower than the engine on frames 1 (56.1 against 32.6 µs), 13 (61.9 against 43.8), 24 (a split against a static refusal), 28 (48.9 against 33.3) and 31 (54.1 against 38.3); the engine was slower on frame 14 (86.5 against 68.2). The cause was not investigated (the `schedutil` clock is a candidate, **not checked**).
- **libliftoff, one run per frame** (the driver times `liftoff_output_apply` once, so there is no median or p99):
  - `apply`: 0.074-0.077 ms for 1 layer; 0.123-0.289 ms for 2 layers; 0.240-0.339 ms for 3 layers; 0.541 ms for 4; 1.049 ms for 5; 1.016 / 1.031 / 0.593 ms for the 6 / 7 / 8-layer frames.
  - The last `TEST_ONLY` alone took 17.9-33.8 µs.
  - Single measurements; a median over repeated libliftoff runs is not measured.
- With only 5 planes on the output, libliftoff's search stayed near 1 ms at most; the multi-second figures of BCM2711 (16 planes) did not appear (observed 2026-12-13). That the plane count is the reason is **inferred**, consistent with the README's note on the search's growth.
- Comparing these figures with other boards is left to the comparison page (plan #433 and after). No figure here is used for another board.

## 5. Triage (run of 2026-12-13)

Every frame where `advise`, `Engine::plan` + `validate` and libliftoff disagree with each other, with the kernel's `TEST_ONLY` answer, or with the fake replay, has a row below.
Triage classes (each row tagged with one or more): **model rule** (the Rust model or a topology constraint), **libliftoff behaviour**, **VOP2 driver limit**, **harness issue**; and, as on the BCM2711 page, **expected model difference** where the planners differ by design.

### 5.1 Disagreements between the planners on the board (2026-12-13)

| Frame | What differs (observed 2026-12-13) | Class | Triage and evidence |
| --- | --- | --- | --- |
| 15 `combo-6-layers`, 16 `combo-7-layers`, 34 `combo-8-layers-beyond-planes` | All have more layers than the 5 planes of CRTC 94. `advise` put its composition target on primary 59, the top 4 layers on 149, 167, 184, 77, and composed the rest (blocker `Combination`). libliftoff put the top 5 layers on all 5 planes and reported the rest as composed. `plan` and `Engine::validate` refused statically with `NoPlane{layer:5;reasons:OUTPUT\|IN_USE}`, and no `TEST_ONLY` was sent. The kernel accepted both `advise`'s and libliftoff's final requests | **harness issue** (no composition layer in the libliftoff driver) and **expected model difference** | `c/real/PROTOCOL-real.md` (read from source): the driver does not call `liftoff_output_set_composition_layer`, so libliftoff need not keep a plane for the composed result, and its composed layers are not in the request at all. Both planners therefore use all 5 planes; `advise` spends one on the composed result (target `advise_target=59`), libliftoff one more on a layer. The class `liftoff-more-planes` counts layers, not planes; the two answers are not comparable pictures (libliftoff's request lacks the bottom layers). `Engine::plan` refuses by design: it is binding and has no compose path. On BCM2711 and BCM2712 no frame here exceeded the planes (16 and 13 planes), which is why this class moved to these frames on RK3572. |
| 25 `combo-off-screen` | libliftoff placed the fully off-screen layer 1 on cursor 77 (`placed=2/2`), and the kernel accepted it. `advise` and the engine left the layer out as invisible (`advise_placed=1/1`, engine `0:59`) | **expected model difference**; **VOP2 driver limit** (driver behaviour) | The Rust core drops layers with no visible area; libliftoff gives them a plane. The vendor VOP2 driver logged `Esmart0-win0 is invisible(...)` and twice `Cursor0 is invisible(...)` at `*ERROR*` level for that layer (observed), yet the final request was accepted: the driver logs an invisible plane and does not refuse it (**inferred** from the log plus the accept; the 6.12.58 source is not public, the `develop-6.12` source was not read for this). Same picture, one plane spent on nothing, as on BCM2711 and BCM2712. |
| 24 `combo-rotate-90` | All three compose layer 1: libliftoff `placed=1/2 composed=1`, `advise` `Static(TRANSFORM)`, engine `NoPlane{OUTPUT\|TRANSFORM}` | **VOP2 driver limit** (agreement) | Listed because it is a partial result. No RK3572 window lists ROTATE_90 (read from source, `rk3572-display-source.md` Q1: Esmart, Msmart and Cursor `REFLECT_Y`, Cluster `REFLECT_X`/`REFLECT_Y`). The `real` side has no transform list of its own from KMS here; its refusal follows the composition-core static check against the device's rotation property (**inferred**, not traced). libliftoff asked and was refused inside its search, so it composed the layer. |
| 29 `combo-unsupported-format-HWLX` | Not compared. `real` could not make buffer 14 (`note: buffer 14 not made: unknown fourcc`), and the driver reports `skipped:unsupported-format` | **harness issue** (by design) | Expected. The frame tests the harness, not the kernel. |
| All 30 `same-split` frames | Different plane ids: the Rust side uses 149, 167, 184, 77 in that order for the upper layers, libliftoff 77, 184, 167, 149 | **expected model difference** (plane order policy); **libliftoff behaviour** | Both choices are valid for the kernel, which accepted both. libliftoff tries the highest current zpos first (77 at 9, 184 at 6, 167 at 4, 149 at 1; observed zpos). The kernel refused 13 of libliftoff's trial commits because the cursor's source limit is 256x256 (**VOP2 driver limit**, read from source and observed); libliftoff then fell back to 184. No verdict changes. |

### 5.2 Where the board differs from the fake replay (host, 2026-12-13)

The fake replay (`fake-replay.txt`) ran the same frame file on the host with libliftoff `c4226a7` against the Rust model as the kernel: 35 frames, 70 result lines; both model settings give **both-accept 28, both-reject 5, core-only 2** (`combo-off-screen`, `combo-partly-off-screen`), the same pattern as the NanoPC-T6 RK3588 replay of 2026-12-13 (27 / 6 / 2). The replay's `run` compares `plan` (all layers placed, or a refusal) against libliftoff's all-layers reading, so its classes are not the board's classes; the rows below compare the answers.

| Frame | Fake replay (host) | Board (observed 2026-12-13) | Class | Triage |
| --- | --- | --- | --- | --- |
| 25 `combo-off-screen` | core-only: libliftoff placed 1/2 (the model refused every plane for the off-screen layer, 15-18 tests) | libliftoff 2/2, the off-screen layer on cursor 77, accepted | **model rule** | The model refuses a plane whose destination lies wholly outside the output; the VOP2 driver accepts it (it logs `is invisible` and goes on). The model is stricter than this kernel here. Not a planner difference: core leaves the layer out on both. A finding file is not added: the frame replays as it is from `frames/board/ok3572-c-rk3572.xcheck`. |
| 26 `combo-partly-off-screen` | core-only: libliftoff placed 1/2 (the model refused the partly outside layer on every plane, 9 tests) | libliftoff 2/2 on cursor 77, `advise` and engine 2/2 on 149; the kernel accepted both | **model rule** | The model refuses a destination that crosses the output edge; the VOP2 driver clips it (no log line for this frame). The fake replay's refusal is a fake-device artefact, as on BCM2711 (H4 there) and as predicted for RK3588. |
| 15, 16, 34 (plane-count frames) | both-reject: `plan` NoPlane, libliftoff partial `placed=5/n` | the same answers on the board: `plan` NoPlane, libliftoff `placed=5/n` accepted; `advise` (not in the replay) splits | none in substance | The replay counts a partial libliftoff allocation as a rejection; the board's `real` classes compare `advise`. The model's plane count (5 on CRTC 94) is the kernel's. |
| 24 `combo-rotate-90` | both-reject (TRANSFORM, 1 test) | the same | none | The model's transform list (read from source, no ROTATE_90) agrees with the kernel. |
| 22, 23, 28 (scaled) | both-accept | accepted by all three planners | none | The model's scaling limits (read from source: 8x up on all, 4x down on Cluster, 8x down on Esmart/Msmart) allow 2x, as the kernel does. Unlike BCM2711, the Rust planners asked the kernel, because the file carries `scaling=up:0x80000/down:0x80000` rather than `none`. |
| 29 HWLX | both-reject (FORMAT) | not compared (skipped) | **harness issue** (by design) | The replay can describe an unknown fourcc; the board cannot make the buffer. |

The cursor rule is not tested by the replay: the topology gives plane 77 `max_source=256x256` (read from source), and no frame offers it a larger source in the model's accepted answers. The kernel's 13 refusals of larger cursor sources agree with that line (observed).

### 5.3 Against what was read from source (`rk3572-display-source.md`, 2026-12-12)

| Source statement | Observed 2026-12-13 | Verdict |
| --- | --- | --- |
| Two VPs, at most 7 planes per VP from the window table; actual planes depend on the board dts | 2 CRTCs (94 = `PORT_ID` 0, 141 = `PORT_ID` 1), 8 planes, 5 per CRTC; no Cluster sub-window (`win1`) plane is registered | consistent; the sub-windows are not exposed on this kernel (observed), why is **not read** |
| zpos mutable, range `0 .. registered_num_wins - 1` | `zpos` mutable 0..9 on every plane, and the primary accepted being placed above overlays | consistent (range 0..9 implies 10 registered windows, **inferred**) |
| Cursor max input 256x256, no scaling | kernel refused 960x540, 480x270, 1920x1080 sources on `Cursor0` with `max input: 256x256`; a 240x135 source was accepted | confirmed |
| Cluster down-scale 4, Esmart/Msmart 8 | 2x up / down accepted on 149 (Cluster) and 184 (Msmart) | consistent; limits themselves not reached by any frame (**not measured**) |
| No ROTATE_90 on any window | rotate-90 refused inside libliftoff's search; all planners composed | consistent |
| Linear listed on Cluster planes too (unlike RK3588's dump) | 149 and 167 list 26 linear formats before the AFBC pairs (probe); the Rust planners put linear XR24 and NV12 layers on 149 and the kernel accepted | confirmed |
| Cluster0/Cluster1 share one AFBC decoder (quirk for a later session) | no AFBC buffer in these frames | **not measured** |

### 5.4 Leads for the planner (not done here)

- **L-a** A frame with more layers than planes is a split for `advise` and libliftoff alike; comparing them needs the C driver to set a composition layer (`liftoff_output_set_composition_layer`), otherwise libliftoff's answer leaves the composed layers out of the request.
- **L-b** The model refuses fully and partly off-screen destinations that the VOP2 driver accepts (frames 25, 26). A per-profile edge rule would make the fake replay match this kernel.
- **L-c** `real` applies the first plane's scaling to every plane, so the cursor plane 77 is offered 8x scaling it does not have. No frame here put a scaled layer on 77, so no verdict changed.
- **L-d** The Cluster AFBC-decoder sharing (source Q1) needs AFBC buffers, which `real` does not make.

## 6. Limits of this run (2026-12-13)

- One run on one boot of one board. Assignments and verdicts are observations of this kernel only.
- Only CRTC 94 / HDMI-A-1 was used. DSI-1 (CRTC 141) and the writeback connector were not exercised.
- Every libliftoff time is a single run per frame. The Rust times are medians over 100 iterations at an unpinned `schedutil` clock.
- The frame shapes are synthetic, on an observed device. This is not a compositor workload.
- No picture was checked: no capture was used. A `TEST_ONLY` accept is not a picture, and nothing was committed.
- The Forlinx kernel source is not public; every read-from-source statement is from the `develop-6.12` Rockchip tree via `rk3572-display-source.md`, so its fit to 6.12.58 is **inferred**.

## 7. Draft WP5-04 / WP5-06 row text (drafts only, not applied)

These are drafts for whichever item next edits `docs/open-issues.md`; plan #433 is changing the WP5-04 / WP5-06 rows. This page does not change that file.

Draft addition to WP5-04 (append to the board part of the row):

```markdown
Forlinx OK3572-C (RK3572 / VOP2, Forlinx vendor kernel 6.12.58, HDMI-A-1 on CRTC 94, 5 planes): one run, observed 2026-12-13 ([`liftoff-board-ok3572-c-2026-12-13.md`](liftoff-board-ok3572-c-2026-12-13.md)): 35 frames, `same-split` 30, `liftoff-more-planes` 4 (three frames with more layers than planes, where libliftoff runs without a composition layer, and an off-screen layer that libliftoff places), `not-compared` 1; no kernel refusal of any planner's final request; all 5 planes, the cursor included, took ordinary layers; the fake model refused two off-screen frames the kernel accepted. Portability evidence outside M1-M3; counts toward no milestone
```

Draft addition to WP5-06 (append to the timing part of the row):

```markdown
Forlinx OK3572-C (RK3572), observed 2026-12-13, governor schedutil, single boot: `advise` medians 25.2-68.2 µs for 1-5 layers and 74.5-142.7 µs for the 6-8-layer splits; `Engine::plan+validate` 25.7-86.5 µs for 1-5 layers; libliftoff `apply` once per frame: 0.07-1.05 ms for 1-8 layers on 5 planes ([`liftoff-board-ok3572-c-2026-12-13.md`](liftoff-board-ok3572-c-2026-12-13.md) §4). One board, not a benchmark package; no measured advantage is claimed and no milestone is claimed
```

## 8. Method (2026-12-13)

The ssh destination is written `<board>`; work directories are `mktemp -d` under `/tmp` on the board.

```
# host
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh            # cross mode; -> liftoff-real-driver
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml   # -> liftoff-crosscheck
scripts/cross-aarch64.sh -p composition-drm --example probe       # -> probe
# probe (read only, no DRM master): copied to a mktemp -d directory, run with and without --raw, directory removed
ssh <board> -- '$W/probe /dev/dri/card0; $W/probe --raw /dev/dri/card0; rm -rf $W'
# fixture = probe text minus its KEPT lines; topology = `cargo run -- convert` + hand edits; frames from the NanoPC-T6 file with output=94
BOARD_SSH=<board> bash scripts/liftoff-board-run.sh --bin-dir BIN \
    --frames tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck \
    --device /dev/dri/card0 --out OUT --iterations 100
ssh <board> -- 'dmesg | tail -n 16'                                # the lines the run added
bash tools/liftoff-crosscheck/build-liftoff.sh                     # fake driver
cargo run --release -- run frames/board/ok3572-c-rk3572.xcheck --driver <fake driver>   # from tools/liftoff-crosscheck
# every file through scripts/redact-board-log.sh (no change)
python3 -I scripts/liftoff-real-table.py --board ok3572-c docs/liftoff-board-ok3572-c-2026-12-13/result.txt
```

The aarch64 musl target was added to the host toolchain with `rustup target add aarch64-unknown-linux-musl`; `build-liftoff-aarch64.sh` fetched libliftoff, libdrm and the Debian arm64 sysroot into the dependency cache itself. No script was changed.

## 9. Per-frame tables (observed 2026-12-13)

These tables were made with `python3 -I scripts/liftoff-real-table.py --board ok3572-c docs/liftoff-board-ok3572-c-2026-12-13/result.txt`. The output is unchanged, except that its first heading (`## result.txt`) is left out.

### Versions and run

| key | value |
|---|---|
| format | liftoff-crosscheck real 1 |
| date | 2026-12-13 |
| kernel | Linux 6.12.58 aarch64 |
| driver | rockchip |
| device | /dev/dri/card0 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck |
| origin | observed 2026-12-13 fresh read-only probe of the OK3572-C (fixtures/rk3572-<board>-2026-12-13.probe.txt); constraints read from rk3572-display-source.md; frame shapes synthetic |
| options | profile=Generic scaling=up:0x80000/down:0x80000 |
| compose-target | XR24 linear opaque, the size of the output |
| device-outputs | 94,141 |
| device-planes | 59,106,149,167,184,203,77,124 |
| iterations | 100 |
| board label | ok3572-c |

Timing: observed 2026-12-13; wall time (std::time::Instant) around one call with its TEST_ONLY checks, median and p99 over 100 iterations, release build; liftoff_apply_ns and liftoff_test_ns are the C driver's own figures

Claim: one device, kernel and boot; TEST_ONLY only, nothing committed; no hardware milestone is claimed

Note: buffer 14 not made: unknown fourcc

### Frame 0 `two-planes`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 41.3 us observed (ok3572-c, 2026-12-13) | 66.2 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 42.5 us observed (ok3572-c, 2026-12-13) | 56.9 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:184 | - | - | test 29.2 us observed (ok3572-c, 2026-12-13) (single sample) | apply 288.5 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 1 `rotate`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 56.1 us observed (ok3572-c, 2026-12-13) | 283.8 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 32.6 us observed (ok3572-c, 2026-12-13) | 34.1 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:184 | - | - | test 27.3 us observed (ok3572-c, 2026-12-13) (single sample) | apply 266.7 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 2 `move-0`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 31.3 us observed (ok3572-c, 2026-12-13) | 32.8 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 32.2 us observed (ok3572-c, 2026-12-13) | 33.3 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:184 | - | - | test 27.2 us observed (ok3572-c, 2026-12-13) (single sample) | apply 254.8 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 3 `move-900`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 31.4 us observed (ok3572-c, 2026-12-13) | 32.0 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 32.2 us observed (ok3572-c, 2026-12-13) | 33.5 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:184 | - | - | test 23.3 us observed (ok3572-c, 2026-12-13) (single sample) | apply 220.7 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 4 `move-1800`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 31.4 us observed (ok3572-c, 2026-12-13) | 32.3 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 32.2 us observed (ok3572-c, 2026-12-13) | 33.0 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:184 | - | - | test 21.3 us observed (ok3572-c, 2026-12-13) (single sample) | apply 216.3 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 5 `move-2700`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 31.4 us observed (ok3572-c, 2026-12-13) | 33.3 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 32.4 us observed (ok3572-c, 2026-12-13) | 33.1 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:184 | - | - | test 22.7 us observed (ok3572-c, 2026-12-13) (single sample) | apply 225.3 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 6 `a-over-b`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:149 1:59 | - | - | 31.7 us observed (ok3572-c, 2026-12-13) | 32.1 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:149 1:59 | - | - | 32.6 us observed (ok3572-c, 2026-12-13) | 33.3 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:184 1:59 | - | - | test 22.5 us observed (ok3572-c, 2026-12-13) (single sample) | apply 218.1 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 7 `b-over-a`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 31.6 us observed (ok3572-c, 2026-12-13) | 32.0 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 32.5 us observed (ok3572-c, 2026-12-13) | 48.8 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:184 | - | - | test 21.2 us observed (ok3572-c, 2026-12-13) (single sample) | apply 210.3 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 8 `alpha-plane`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:149 1:59 | - | - | 31.3 us observed (ok3572-c, 2026-12-13) | 32.2 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:149 1:59 | - | - | 32.2 us observed (ok3572-c, 2026-12-13) | 32.9 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:184 1:59 | - | - | test 21.5 us observed (ok3572-c, 2026-12-13) (single sample) | apply 206.6 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 9 `alpha-pixel`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:149 1:59 | - | - | 31.4 us observed (ok3572-c, 2026-12-13) | 34.6 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:149 1:59 | - | - | 32.6 us observed (ok3572-c, 2026-12-13) | 33.1 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:184 1:59 | - | - | test 21.8 us observed (ok3572-c, 2026-12-13) (single sample) | apply 204.8 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 10 `combo-1-layer-full`

layers=1 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:59 | - | - | 25.2 us observed (ok3572-c, 2026-12-13) | 26.8 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 | - | - | 25.7 us observed (ok3572-c, 2026-12-13) | 26.5 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 1/1 | 0:59 | - | - | test 18.4 us observed (ok3572-c, 2026-12-13) (single sample) | apply 76.7 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 11 `combo-2-layers`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 31.7 us observed (ok3572-c, 2026-12-13) | 32.6 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 32.5 us observed (ok3572-c, 2026-12-13) | 32.9 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:77 | - | - | test 20.7 us observed (ok3572-c, 2026-12-13) (single sample) | apply 132.4 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 12 `combo-3-layers`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:59 1:149 2:167 | - | - | 37.9 us observed (ok3572-c, 2026-12-13) | 40.2 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 2:167 | - | - | 39.2 us observed (ok3572-c, 2026-12-13) | 40.3 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 3/3 | 0:59 1:184 2:77 | - | - | test 24.7 us observed (ok3572-c, 2026-12-13) (single sample) | apply 242.4 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 13 `combo-4-layers`

layers=4 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 4/4 | 0:59 1:149 2:167 3:184 | - | - | 61.9 us observed (ok3572-c, 2026-12-13) | 79.5 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 2:167 3:184 | - | - | 43.8 us observed (ok3572-c, 2026-12-13) | 51.8 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 4/4 | 0:59 1:167 2:184 3:77 | - | - | test 27.8 us observed (ok3572-c, 2026-12-13) (single sample) | apply 540.8 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 14 `combo-5-layers`

layers=5 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 5/5 | 0:59 1:149 2:167 3:184 4:77 | - | - | 68.2 us observed (ok3572-c, 2026-12-13) | 80.6 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 2:167 3:184 4:77 | - | - | 86.5 us observed (ok3572-c, 2026-12-13) | 105.3 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 5/5 | 0:59 1:149 2:167 3:184 4:77 | - | - | test 30.2 us observed (ok3572-c, 2026-12-13) (single sample) | apply 1.049 ms observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 15 `combo-6-layers`

layers=6 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 4/6 | 0:- 1:- 2:149 3:167 4:184 5:77 | 0,1 | - | 74.5 us observed (ok3572-c, 2026-12-13) | 121.4 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | reject:NoPlane{layer:5;reasons:OUTPUT\|IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:5;reasons:OUTPUT\|IN_USE} | - | none | - | - | 6.6 us observed (ok3572-c, 2026-12-13) | 7.9 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 5/6 | 0:- 1:59 2:149 3:167 4:184 5:77 | 0 | - | test 30.5 us observed (ok3572-c, 2026-12-13) (single sample) | apply 1.016 ms observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 16 `combo-7-layers`

layers=7 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 4/7 | 0:- 1:- 2:- 3:149 4:167 5:184 6:77 | 0,1,2 | - | 96.6 us observed (ok3572-c, 2026-12-13) | 110.8 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | reject:NoPlane{layer:5;reasons:OUTPUT\|IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:5;reasons:OUTPUT\|IN_USE} | - | none | - | - | 7.4 us observed (ok3572-c, 2026-12-13) | 8.7 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 5/7 | 0:- 1:- 2:59 3:149 4:167 5:184 6:77 | 0,1 | - | test 30.1 us observed (ok3572-c, 2026-12-13) (single sample) | apply 1.031 ms observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 17 `combo-1-layer-partial`

layers=1 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:59 | - | - | 25.6 us observed (ok3572-c, 2026-12-13) | 26.2 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 | - | - | 26.1 us observed (ok3572-c, 2026-12-13) | 29.4 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 1/1 | 0:59 | - | - | test 17.9 us observed (ok3572-c, 2026-12-13) (single sample) | apply 73.6 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 18 `combo-plane-alpha-50`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 31.5 us observed (ok3572-c, 2026-12-13) | 36.0 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 32.3 us observed (ok3572-c, 2026-12-13) | 33.3 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:77 | - | - | test 20.6 us observed (ok3572-c, 2026-12-13) (single sample) | apply 123.3 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 19 `combo-argb-opaque`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 31.7 us observed (ok3572-c, 2026-12-13) | 33.0 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 32.5 us observed (ok3572-c, 2026-12-13) | 45.2 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:77 | - | - | test 20.3 us observed (ok3572-c, 2026-12-13) (single sample) | apply 167.6 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 20 `combo-blend-premultiplied`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 31.7 us observed (ok3572-c, 2026-12-13) | 32.7 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 32.5 us observed (ok3572-c, 2026-12-13) | 33.2 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:77 | - | - | test 20.3 us observed (ok3572-c, 2026-12-13) (single sample) | apply 126.4 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 21 `combo-blend-coverage`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 31.8 us observed (ok3572-c, 2026-12-13) | 32.3 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 32.7 us observed (ok3572-c, 2026-12-13) | 33.9 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:77 | - | - | test 20.1 us observed (ok3572-c, 2026-12-13) (single sample) | apply 124.5 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 22 `combo-upscale-2x`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 32.0 us observed (ok3572-c, 2026-12-13) | 32.4 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 33.0 us observed (ok3572-c, 2026-12-13) | 34.1 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:184 | - | - | test 21.1 us observed (ok3572-c, 2026-12-13) (single sample) | apply 154.7 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 23 `combo-downscale-2x`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 32.3 us observed (ok3572-c, 2026-12-13) | 32.8 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 33.4 us observed (ok3572-c, 2026-12-13) | 33.8 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:184 | - | - | test 21.0 us observed (ok3572-c, 2026-12-13) (single sample) | apply 153.3 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 24 `combo-rotate-90`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:59 1:- | 1 | - | 51.8 us observed (ok3572-c, 2026-12-13) | 66.8 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:OUTPUT\|TRANSFORM} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:OUTPUT\|TRANSFORM} | - | none | - | - | 4.1 us observed (ok3572-c, 2026-12-13) | 4.4 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 1/2 | 0:59 1:- | 1 | - | test 18.1 us observed (ok3572-c, 2026-12-13) (single sample) | apply 97.1 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 25 `combo-off-screen`

layers=2 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:59 | - | - | 26.2 us observed (ok3572-c, 2026-12-13) | 29.5 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 | - | - | 26.5 us observed (ok3572-c, 2026-12-13) | 28.8 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:77 | - | - | test 33.8 us observed (ok3572-c, 2026-12-13) (single sample) | apply 199.4 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 26 `combo-partly-off-screen`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 31.9 us observed (ok3572-c, 2026-12-13) | 32.3 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 32.3 us observed (ok3572-c, 2026-12-13) | 33.3 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:77 | - | - | test 20.2 us observed (ok3572-c, 2026-12-13) (single sample) | apply 124.1 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 27 `combo-nv12`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 31.9 us observed (ok3572-c, 2026-12-13) | 33.2 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 33.1 us observed (ok3572-c, 2026-12-13) | 34.1 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:184 | - | - | test 21.1 us observed (ok3572-c, 2026-12-13) (single sample) | apply 128.2 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 28 `combo-nv12-upscale-2x`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:59 1:149 | - | - | 48.9 us observed (ok3572-c, 2026-12-13) | 50.4 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 | - | - | 33.3 us observed (ok3572-c, 2026-12-13) | 37.3 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:59 1:184 | - | - | test 21.0 us observed (ok3572-c, 2026-12-13) (single sample) | apply 129.3 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 29 `combo-unsupported-format-HWLX`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)` skipped=`buffer-14-not-made`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| libliftoff | skipped:unsupported-format | - | - | - | - | not measured | not measured |

### Frame 30 `zpos-distinct-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:59 1:149 2:167 | - | - | 36.9 us observed (ok3572-c, 2026-12-13) | 40.2 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 2:167 | - | - | 38.2 us observed (ok3572-c, 2026-12-13) | 39.2 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 3/3 | 0:59 1:184 2:77 | - | - | test 24.2 us observed (ok3572-c, 2026-12-13) (single sample) | apply 240.4 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 31 `zpos-inverted-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:167 1:149 2:59 | - | - | 54.1 us observed (ok3572-c, 2026-12-13) | 69.0 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:167 1:149 2:59 | - | - | 38.3 us observed (ok3572-c, 2026-12-13) | 43.7 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 3/3 | 0:184 1:167 2:59 | - | - | test 24.6 us observed (ok3572-c, 2026-12-13) (single sample) | apply 339.4 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 32 `zpos-sparse-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:59 1:149 2:167 | - | - | 36.9 us observed (ok3572-c, 2026-12-13) | 47.5 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:59 1:149 2:167 | - | - | 38.2 us observed (ok3572-c, 2026-12-13) | 48.6 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 3/3 | 0:59 1:184 2:77 | - | - | test 24.2 us observed (ok3572-c, 2026-12-13) (single sample) | apply 241.3 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 33 `zpos-bg-on-top-2`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:149 1:59 | - | - | 31.6 us observed (ok3572-c, 2026-12-13) | 32.2 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:149 1:59 | - | - | 32.5 us observed (ok3572-c, 2026-12-13) | 34.1 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:184 1:59 | - | - | test 21.3 us observed (ok3572-c, 2026-12-13) (single sample) | apply 209.0 us observed (ok3572-c, 2026-12-13) (single sample) |

### Frame 34 `combo-8-layers-beyond-planes`

layers=8 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 4/8 | 0:- 1:- 2:- 3:- 4:149 5:167 6:184 7:77 | 0,1,2,3 | - | 142.7 us observed (ok3572-c, 2026-12-13) | 178.6 us observed (ok3572-c, 2026-12-13) |
| engine plan (static) | reject:NoPlane{layer:5;reasons:OUTPUT\|IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:5;reasons:OUTPUT\|IN_USE} | - | none | - | - | 8.2 us observed (ok3572-c, 2026-12-13) | 8.4 us observed (ok3572-c, 2026-12-13) |
| libliftoff | accept | 5/8 | 0:- 1:- 2:- 3:59 4:149 5:167 6:184 7:77 | 0,1,2 | - | test 29.8 us observed (ok3572-c, 2026-12-13) (single sample) | apply 593.3 us observed (ok3572-c, 2026-12-13) (single sample) |

### Summary

| class | frames |
|---|---|
| liftoff-more-planes | 4 |
| not-compared(liftoff-skipped) | 1 |
| same-split | 30 |
| total | 35 |

