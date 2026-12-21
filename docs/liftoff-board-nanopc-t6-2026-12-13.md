# libliftoff cross-check on a real kernel: NanoPC-T6 (RK3588 / VOP2), 2026-12-13

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is the first real-kernel run of the WP5-04 / WP5-06 cross-check on RK3588 (`docs/wp5-04-crosscheck-plan.md` §5 items 2-4).
Before it, the cross-check had board reports only for BCM2712 ([`liftoff-board-rpi5-2026-11-29.md`](liftoff-board-rpi5-2026-11-29.md),
[`liftoff-board-rpi5-rerun-2026-12-03.md`](liftoff-board-rpi5-rerun-2026-12-03.md)), the i.MX95 ([`liftoff-board-imx95-2026-12-03.md`](liftoff-board-imx95-2026-12-03.md))
and BCM2711 ([`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md)). For RK3588 there were only host results ([`liftoff-crosscheck-report.md`](liftoff-crosscheck-report.md)).
It ran on one FriendlyElec NanoPC-T6 under the mainline `rockchip` DRM driver on 2026-12-13 (UTC), with the frame file `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck` (35 frames).
Three planners ran on every frame:
- libliftoff's own allocation through `TEST_ONLY` (`c/real/driver_real.c`);
- `composition_core::advise`, with the device's `TEST_ONLY` check as its callback;
- `planner::plan`, followed by `Engine::validate`.

The predictions it is triaged against are in [`liftoff-board-expect-rk3588-source.md`](liftoff-board-expect-rk3588-source.md) (read from source, written before the run; cited below as "the prediction", with its row and section names).
**`scripts/liftoff-board-run.sh` itself printed `restore: ok` and `run: ok`** (§3).
Only `TEST_ONLY` commits were sent, all through the runner, and nothing was committed to the display.

The result describes one device, one kernel and one boot. **It is portability evidence outside milestones M1-M3. It is never claimed for a milestone, and no hardware milestone is claimed.**

Raw files are in `liftoff-board-nanopc-t6-2026-12-13/`:
- the runner's fetched files: `result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt` and `summary.txt`;
- `script-stdout.txt` (everything the runner printed on stdout) and `script-stderr.txt` (see §3);
- `display-stop.txt` and `display-restore.txt`, the `display-guard.sh` stop and restore around the run.

Every file went through `scripts/redact-board-log.sh`, which changed nothing. The runner's own scrub had already replaced the ssh target's host word by `<board>`; because that word equals the board's product slug, it also shows in the fixture path of the `origin` header line of `result.txt` (`fixtures/rk3588-<board>-2026-12-13.probe.txt`, i.e. `tools/liftoff-crosscheck/fixtures/rk3588-nanopc-t6-2026-12-13.probe.txt`).
`scripts/check-no-board-secrets.sh -- docs/liftoff-board-nanopc-t6-2026-12-13/*` (path form) reports `clean (files)`.

## 1. Versions and setup (2026-12-13)

| Item | Value |
| --- | --- |
| Board | FriendlyElec NanoPC-T6 (RK3588, VOP2), Armbian 26.8.10 trixie (Debian 13) arm64 |
| Kernel | `6.18.55-current-rockchip64`, the same as in [`board-regression-nanopc-t6-2026-12-12.md`](board-regression-nanopc-t6-2026-12-12.md) and prediction §0 |
| DRM driver | `rockchip` 1.0.0 on `/dev/dri/card0` (`driver.err`); `card1` is `panthor` (sysfs `uevent`) |
| libdrm in the driver | `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver; the board's own libdrm is not used |
| libliftoff | pin `c4226a7` (v0.5.0, commit `c4226a79b7a5`), see `docs/libliftoff-tests-source.md` |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64. Compiler: Ubuntu clang 18.1.3. Linker: the bootstrapped GNU ld 2.44 (`binutils-aarch64-linux-gnu 2.44-3`). Debian arm64 sysroot: `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19`. Everything was fetched by the script into the dependency cache; the script was not changed. |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static, rustc 1.100.1 (`20ddd0171` 2026-11-25), linked by rust-lld |
| Repository commit | `c792348f9e67` (the tip with the NanoPC-T6 frames and the prediction page; both binaries were built from it) |
| Frame file | `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck`, 35 frames, `output=81` |
| Runner options | login as root, so no `BOARD_SUDO`; `--device /dev/dri/card0`, `--iterations 100`, no `--display-unit` (no display unit was active, §3) |
| Blend enum from the device | `opaque=2 premul=0 coverage=1` (`driver.err`), the same values as on BCM2711 and BCM2712 |
| `real` header | `options: profile=Generic scaling=up:0x40000/down:0x40000` (the first `scaling=` line of the file, plane 33's Cluster 4x; prediction SC-A); `device-outputs: 81`; `device-planes: 33,45,51,57,63,69,75,39` (8 planes, plane 39 reaches no output) |
| Output | CRTC 81 (`video_port0`, HDMI-A-1), 1920x1080 @ 60 Hz. It is the only active CRTC and matches the frames' `output=81`. HDMI-A-2 is disconnected. |
| Timing conditions | 8 cores (RK3588: 4 small, 4 big); cpufreq governor `ondemand` on every policy (408 MHz to 2.4 GHz), not pinned; load average 0.13 before the run; the board had been up 7 min. No compositor was running. Other board processes were listed (no GL client, no display server). |

## 2. Origin labels

| Data | Origin label |
| --- | --- |
| Frame shapes | **synthetic shape**, adapted from the i.MX95 M1 frames via `rpi5-bcm2712.xcheck` (frame file header) |
| Topology lines of the frame file | **observed 2026-12-13** (`topologies/rk3588-nanopc-t6.xcheck`, fresh probe); scaling and `max_source` read from source. `real` does not use the plane lines; its capabilities come from the device. Only the first `scaling=` and the `profile` lines are taken from the file. |
| Assignments, verdicts, refusals and times in `result.txt` / `liftoff.out` | **observed (nanopc-t6, 2026-12-13)** |
| Display state before and after, plane state, versions | **observed (nanopc-t6, 2026-12-13)**, read only (systemd, sysfs, debugfs `state`, `/etc/os-release`) |
| Predictions | **read from source** / **inferred**, from `liftoff-board-expect-rk3588-source.md` (2026-12-13, no board) |
| Why libliftoff took no Cluster plane, and code paths cited in §5 | **read from source** (libliftoff `c4226a7` `alloc.c`, `plane.c`; `crates/composition-drm/src/lib.rs`; `crates/composition-core/src/planner.rs`) and **inferred**; not checked on the board |
| Host fake-model answers | not rerun here; host evidence is in `liftoff-crosscheck-report.md` (S7-3, S7-10) |

## 3. Session, display state and verdict lines (2026-12-13)

**Display as found** (2026-12-13 10:12Z, before the run, observed (nanopc-t6, 2026-12-13), read only):
- No compositor or display manager is active: all sixteen units `display-guard.sh` knows (display-manager, gdm, gdm3, lightdm, sddm, lxdm, xdm, greetd, weston-graphical-session, weston, cage, cog, sway, plasma-kiosk, kiosk, seatd-weston) are `inactive`. The default target is `graphical.target`, but no display manager is installed as active.
- No weston, Xorg, sway, cage, labwc, wayfire, kmscube or glmark2 process is running. `fuser` lists no process on `/dev/dri/*`.
- `getty@tty1.service` is active.
- debugfs `state`: CRTC 81 (`video_port0`) `enable=1 active=1`, `plane_mask=1`; plane 33 (`Cluster0-win0`) holds an fb "allocated by [fbcon]", XR24, modifier `0x0` (linear), 1920x1080.
- `card0-HDMI-A-1` is `connected`, first mode `1920x1080`. HDMI-A-2 is disconnected.
- dmesg has 887 lines. `/tmp` holds 6 entries besides `.` and `..`.

So no `--display-unit` was given.

**display-guard around the DRM-master run.** `scripts/display-guard.sh` was copied to its own `mktemp -d` directory under `/tmp` on the board and run as root before and after the runner, as its README says.
`display-stop.txt`, verbatim (10:12:59Z):

```
Sun Dec 13 10:12:59 AM UTC 2026
detect exit 0
DISPLAY-GUARD none
stop exit 0
state file bytes: 0
```

`display-restore.txt`, verbatim (10:13:17Z, after the runner had exited):

```
Sun Dec 13 10:13:17 AM UTC 2026
DISPLAY-GUARD none
restore exit 0
after: display-manager inactive
after: gdm inactive
after: lightdm inactive
after: sddm inactive
after: greetd inactive
after: weston inactive
getty tty1: active
HDMI-A-1 connected
modes: 1920x1080
dmesg lines: 887
exact-name harness processes: 0 0
```

The exact-name check (`pgrep -c -x driver_real`, `pgrep -c -x liftoff-crossch`) finds no harness process.
The display-guard restore verdict is **`DISPLAY-GUARD none`, `restore exit 0`**. Nothing held the device, so nothing was stopped. The guard's directory was then removed.

**The runner's own output** (`script-stdout.txt`, verbatim; exit status 0):

```
SESSION start=2026-12-13 10:13Z (host UTC) kernel=6.18.55-current-rockchip64 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card0-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver rockchip, result in result.txt
classes: advise-more-planes=1 liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=28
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

`script-stderr.txt` holds one line, `bash: warning: setlocale: LC_ALL: cannot change locale (ja_JP.UTF-8)`. It comes from the build host's shell locale when the runner starts, not from the board.
The runner printed nothing else on stderr. No hand-repeat and no hand restore were needed. Frame 29's `skipped:unsupported-format` line was joined unchanged.

**Post-run state** (2026-12-13 10:13Z, observed (nanopc-t6, 2026-12-13), read only):
- `getty@tty1.service` is `active`, and the display units are `inactive`, as before.
- `/tmp` on the board holds the same 6 entries as before the run; `ls -d /tmp/liftoff-board.* /tmp/lg.*` finds nothing.
- Mode `card0-HDMI-A-1 1920x1080`. CRTC 81 is `enable=1 active=1`, `plane_mask=1`.
- Plane 33 still shows the fbcon fb (XR24, modifier `0x0`).
- dmesg has 887 lines, as before, so the run added no kernel log line.

The display is restored as found; it was never changed. Nothing was installed on the board. The board was not rebooted, no module was loaded, and no DRM, udev, seat or boot configuration was changed.

## 4. Summary (observed 2026-12-13)

| Class (`advise` against libliftoff) | Frames |
| --- | --- |
| `same-split`: the same layers on planes and composed | 28 |
| `liftoff-more-planes`: libliftoff placed a layer that `advise` composed or dropped | 5 (frames 14, 15, 16, 25, 34) |
| `advise-more-planes`: `advise` placed a layer that libliftoff composed | 1 (frame 24) |
| `not-compared(liftoff-skipped)` | 1 (frame 29) |

Class counts as printed: `advise-more-planes=1 liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=28` (35 frames).

Results across the three planners, observed (nanopc-t6, 2026-12-13):
- **The kernel refused none of the Rust planners' requests**: every `advise_refusals` and `engine_refusals` is `-`, and every `*_stable` is 1. libliftoff's verdict is `accept` on all 34 compared frames (its frame verdict is the last `TEST_ONLY` of its chosen split; placement is partial on frames 14, 15, 16, 24 and 34).
- **Every plane used by any planner is an Esmart plane (57, 63, 69, 75).** No planner put a layer on Cluster planes 33, 45 or 51 in any frame.
  - The Rust planners could not: `Engine::validate` names `FORMAT` for the Cluster planes (frames 14-16, 24), because the device's `IN_FORMATS` lists no linear pair for them and core matches format and modifier exactly (prediction B3, B4).
  - libliftoff did not either, although the C driver adds its buffers without the modifiers flag, so libliftoff skips the format list (prediction B4). Why is open (§5.2, row B4).
- **No-primary CRTC state accepted (prediction NP / G1 settled).** On every all-Esmart frame the Rust request turns off plane 33 (the plane the output was showing; `crates/composition-drm/src/lib.rs`, "Turn off planes this output was showing") and the kernel accepted it, e.g. frame 10 `combo-1-layer-full` on Esmart 57 alone, 1/1 for `advise` and the engine. libliftoff likewise placed frame 10 on Esmart 75 alone. So VOP2 on `6.18.55` accepts a CRTC state with planes and no primary plane in `TEST_ONLY`.
- **zpos written by core accepted (S7-3, partly settled).** Core writes each assigned plane's zpos from the bottom up (the lowest value above the layer below, `planner.rs` "The lowest position above everything already placed"), so it sent zpos 0, 1, 2, 3 on Esmart planes whose current zpos is 4 to 7, and the kernel accepted every such request. libliftoff never writes zpos (`plane.c` `plane_apply`) and placed every zpos frame on the Esmarts in their current order. No frame needed core to invert the Esmarts' relative order, so a restack against the planes' order was not exercised.
- **Scaling frames (S7-10) settled for 2x on Esmart.** With SC-A (`scaling=up:0x40000/down:0x40000`), all three planners placed the scaled layer of frames 22 (`combo-upscale-2x`), 23 (`combo-downscale-2x`, 240x135 to 120x67) and 28 (`combo-nv12-upscale-2x`) on an Esmart (Rust: 63, libliftoff: 75), and the kernel accepted each. Cluster scaling was not asked (no planner offered a Cluster plane).
- **4-plane ceiling (prediction B2 / R1) consistent but not discriminated.** No accepted request had more than 4 planes: `advise` used 3 direct planes plus the composition target on 57 for frames 14, 15, 16 and 34, and libliftoff placed 4 of 5, 6, 7 and 8 layers, all on the Esmarts. Whether 5 planes would be refused is not shown by this run, because no planner could reach a fifth plane.
- `advise` and `Engine::validate` gave the same assignment on every frame where both placed all layers (28 frames, plus frame 25 where both dropped the invisible layer).
- Plane choice differs between the planners though the split is the same: the Rust planners take the lowest Esmart first (57, 63, ...); libliftoff takes the highest-zpos Esmart first (75, 69, ...).

Timings, observed (nanopc-t6, 2026-12-13). Conditions: governor `ondemand`, not pinned; no compositor; single boot; release builds as in §1.
- **Rust planners, 100 iterations each, medians:**
  - `advise`: 11.4-11.7 µs for 1 layer, 14.3-23.3 µs for 2 layers, 16.9-17.2 µs for 3, 19.8 µs for 4; with composition 58.3 / 94.5 / 139.7 / 153.1 µs for 5 / 6 / 7 / 8 layers.
  - `Engine::plan+validate`: 11.7-12.0 µs for 1 layer, 14.9-23.3 µs for 2 layers, 17.6-17.8 µs for 3, 20.7 µs for 4.
  - Static refusals with no accepted `TEST_ONLY` (frames 14, 15, 16, 24, 34): 2.0-11.7 µs.
  - p99 is at most 158.1 µs (frame 34, `advise`).
  - Frames 0, 20, 21, 24, 26 and 28 had `advise` medians of 22.2-23.3 µs against 14.3-14.6 µs on the other 2-layer frames; the cause was not investigated (the `ondemand` clock and scheduling between small and big cores are candidates, **not checked**).
- **libliftoff, one run per frame** (the driver times `liftoff_output_apply` once, so there is no median or p99):
  - `apply`: 0.12-0.19 ms for frames 0-9 (2 layers, the first frames of the run) and 0.037-0.042 ms for the later 2-layer frames; 0.016-0.028 ms for 1 layer; 0.052-0.053 ms for 3; 0.068 ms for 4; 1.68 ms for 5; 4.63 ms for 6; 11.02 ms for 7; 0.141 ms for 8 layers.
  - The last `TEST_ONLY` alone took 48.4-56.0 µs on frames 0-9 and 7.6-17.8 µs on the rest.
  - Single measurements; a median over repeated libliftoff runs is not measured.
- The 8-layer frame took less time (0.141 ms) than the 7-layer frame (11.02 ms), observed (nanopc-t6, 2026-12-13). In frame 34 every Esmart is taken by layers 4-7 and libliftoff's search can stop once the score reaches the planes it can use; this reading is **inferred**, not checked.
- Comparing these figures with the other boards is left to the comparison page (item `t6-compare`). No figure here is used for another board.

## 5. Triage (run of 2026-12-13)

Every frame where `advise`, `Engine::plan` + `validate` and libliftoff disagree with each other or with the kernel's `TEST_ONLY` answer, and every result that differs from [`liftoff-board-expect-rk3588-source.md`](liftoff-board-expect-rk3588-source.md), has a row below.
Verdicts used: **prediction held**, **prediction wrong** (why, cited), **harness/model gap**, **open**.

### 5.1 Disagreements between the planners (2026-12-13)

| Frame | What differs (observed (nanopc-t6, 2026-12-13)) | Verdict | Triage against the prediction, with evidence |
| --- | --- | --- | --- |
| 14 `combo-5-layers`, 15 `combo-6-layers`, 16 `combo-7-layers` | `advise` accept with 3 layers on 63, 69, 75 and the lower layers composed into the target on 57 (`advise_placed=3/5`, `3/6`, `3/7`; blockers `Combination`). Engine `reject:NoPlane{layer:4;reasons:OUTPUT\|FORMAT\|IN_USE}`. libliftoff `accept` with `placed=4/5`, `4/6`, `4/7` on 57, 63, 69, 75, the lowest layers left composed. | **prediction held** (expected disagreement, prediction §5 rows `combo-5-layers` to `combo-7-layers`, §6) | The split matches the prediction: engine reject (only 4 Esmart can take linear, B4), `advise` 3 direct plus composition target, libliftoff 4 of n. The prediction counts libliftoff's partial placement as a reject; the runner prints `accept` with `placed=4/n`, the same wording difference as on BCM2711 (rpi4 2026-12-08 §5.2, frame 24). `FORMAT` in the engine's reasons is the Cluster planes and `OUTPUT` is plane 39. That libliftoff also stopped at 4 is either the kernel's 4-plane cap (B2) or libliftoff not using Cluster planes at all (§5.2 row B4); the run does not tell which. |
| 34 `combo-8-layers-beyond-planes` | `advise` accept, 3/8 on 63, 69, 75, target 57. Engine `reject:NoPlane{layer:7;reasons:OUTPUT\|IN_USE}`. libliftoff accept `placed=4/8` on 57-75. | **prediction held** (prediction §4, 7-plane row; §5 last row) | 7 planes reach CRTC 81 (B1 held: `device-planes` lists 39 too, which reaches no output). As predicted for 7 planes: libliftoff 4 placed, engine reject, `advise` accepts with at most 3 direct planes plus the target. Same wording note as above. |
| 24 `combo-rotate-90` | `advise` accept 1/2: layer 0 on 57, layer 1 composed into target 63 (blocker `1:Static(TRANSFORM)`). Engine `reject:NoPlane{layer:1;reasons:OUTPUT\|FORMAT\|TRANSFORM}`. libliftoff accept with `placed=0/2`, both layers composed. Class `advise-more-planes`. | **prediction wrong** for libliftoff; **prediction held** for `advise` and the engine | The prediction expected libliftoff to place the rotated layer on a Cluster plane (prediction §3.2 row Rotate-90, §5 row `combo-rotate-90`, G5). It took no Cluster plane, so the rotated layer had no plane (no Esmart offers ROTATE_90, R5). Layer 0 then could not go on an overlay because a composited layer lies above it, and libliftoff allows that only on the primary (`alloc.c` `check_layer_plane_compatible`, "has composited layer on top"); the primary 33 is a Cluster plane, which libliftoff did not use in any frame. The cause of that is open (§5.2 row B4). The engine's `TRANSFORM` (with `FORMAT`) is as predicted. |
| 25 `combo-off-screen` | libliftoff placed the fully off-screen layer 1 on 75 (`placed=2/2`) and the kernel accepted it. `advise` and the engine left it out as invisible (`advise_placed=1/1`, engine `0:57`). Class `liftoff-more-planes`. | **prediction held** (R9) | All three accept, as predicted. The class comes from accounting: the Rust core drops layers with no visible area, libliftoff gives them a plane and VOP2 accepts a plane with nothing visible (R9). Same as on BCM2711 and BCM2712. |
| 29 `combo-unsupported-format-HWLX` | Not compared: `note: buffer 14 not made: unknown fourcc`; libliftoff `skipped:unsupported-format`. | **harness/model gap** (by design); **prediction held** | Predicted skip / skip / skip. The frame tests the harness, not the kernel. |
| All 28 `same-split` frames | Different plane ids: the Rust side uses 57, 63, ... from the bottom, libliftoff 75, 69, ... from the top. | **harness/model gap** (plane order policy); **prediction held** in verdict | Both choices are valid for the kernel, which accepted both. No verdict changes. |

### 5.2 Where the run differs from the prediction (2026-12-13)

The prediction held for every `advise` row (34 accept, 1 skip: its tally) and every engine row (SC-A tally: 29 accept, 5 reject, 1 skip).
For libliftoff it held for the placement counts of 33 of 34 compared frames; it was wrong for `combo-rotate-90`, and its reason B4 ("libliftoff may use Cluster planes") did not show.

| Item | Predicted | Observed (nanopc-t6, 2026-12-13) | Verdict | Triage |
| --- | --- | --- | --- | --- |
| B4 / G2: libliftoff and the Cluster planes | libliftoff skips the format list for dumb buffers, so it "may use Cluster planes for the RGB frames" (prediction §1 B4, consequence (a)) | libliftoff used no Cluster plane in any of the 34 frames; in frame 10 (one layer) it chose Esmart 75, not primary 33 | **open** | The format-list skip is confirmed in source: `driver_real.c` adds buffers with `drmModeAddFB2` (no modifiers flag), and `plane_check_layer_fb` then returns true (`plane.c`). libliftoff orders primary planes first (`plane.c` `liftoff_plane_create`) and keeps the first full-score allocation (`alloc.c`, "score > best_score"), so placing frame 10 on 75 means its trial on 33 did not succeed: either the kernel refused that `TEST_ONLY`, or `plane_apply` refused a property. A kernel refusal would contradict B3 (linear accepted on Cluster in `TEST_ONLY`, observed 2026-11-28; `rockchip_vop2_mod_supported` returns true for LINEAR on RK3588, [`rk3588-vop2-formats-source.md`](rk3588-vop2-formats-source.md)) and the fbcon fb, which is linear XR24 on Cluster0 at this moment. The driver ran without `--verbose`, so libliftoff's per-plane debug lines (which name the errno) were not captured. **Not measured; open.** For the Rust planners B4 held exactly (`FORMAT` on Cluster), so G2 (core reaches 4 of 7 planes) is confirmed as a planner capability gap on this board. |
| G1 / NP: CRTC with no primary plane | Not established; the biggest risk (prediction §1 (b), §6, G1) | Accepted: every all-Esmart Rust request turns plane 33 off and passed (frames 0-13, 17-23, 25-28, 30-33) | **prediction held** (the inferred accept) | Settled for `TEST_ONLY` on `6.18.55`: VOP2 accepts a CRTC state with planes and no primary. Every engine and `advise` accept above rests on it. No picture was checked. |
| S7-3: core writes zpos | Accept expected from R7; not measured (prediction §3.1) | Every request in which core wrote zpos 0-3 on Esmarts (current zpos 4-7) was accepted; all four zpos frames and `a-over-b` / `b-over-a` are `same-split` | **prediction held** (case 1 of §3.1), partly | The kernel accepted core's written zpos values for up to 4 planes on one CRTC. On this board no frame was core-only: libliftoff found the same split using the planes' current order, so the host's S7-3 core-only frames (on the probe topology) did not recur. A restack that inverts the planes' relative order was not exercised (core assigns rising zpos to rising plane ids here). What the picture shows is not decided by `TEST_ONLY` (§3.1 item 3). |
| `zpos-sparse-3` / G4 | z 1/9/17; values above 7 may be refused if core writes them raw (prediction §5 row, G4) | The frame file uses z 0/4/7 (all inside 0..7); all three accept 3/3 | **harness/model gap** (prediction assumed another frame shape, G6) | The prediction's row was written before the frame file (G6). Core's mapping is to ranks in any case (it writes 0, 1, 2), so z above 7 would not reach the property. G4 is not exercised by this file. |
| `combo-rotate-90` (libliftoff) | accept, on a Cluster plane | accept with `placed=0/2` | **prediction wrong** | See §5.1: the prediction rested on libliftoff reaching a Cluster plane (B4, G5), which it did not. |
| `combo-5/6/7-layers`, `combo-8-layers-beyond-planes` (libliftoff) | reject (placed 4 of n) | `accept`, `placed=4/n` | **prediction held** (wording) | The prediction counts a partial placement as reject (XR S7-1); the driver's verdict is the last `TEST_ONLY` of its split. Placement count as predicted. |
| Scaling frames 22, 23, 28 (S7-10) | SC-A or SC-B unknown when written; with SC-A accept for all three | SC-A (`scaling=up:0x40000/down:0x40000`); all three planners accept on an Esmart | **prediction held** | Kernel accepts 2x up, 2x down with odd `dst_h` 67, and NV12 2x up on an Esmart in `TEST_ONLY` (prediction §3.2 rows Downscale and NV12). The Cluster-vs-Esmart limit question is not touched (no Cluster plane used); the 4x/8x difference does not show at 2x, as the prediction said. |
| `combo-off-screen`, `combo-partly-off-screen` | accept / accept / accept (R9) | as predicted; frame 25 class `liftoff-more-planes` | **prediction held** | See §5.1. Frame 26 is `same-split`. |
| B2 / R1: 4-plane ceiling | 5 or more planes on CRTC 81 refused with `EINVAL` | No request with 5 planes was accepted; the run does not show whether one was sent | **open** (consistent) | The Rust planners never reach a fifth plane (Cluster excluded by format); libliftoff stopped at 4. Not discriminated by this run. |

**Build question (prediction §0).** The board ran `6.18.55-current-rockchip64`, the kernel the prediction names. No observed verdict contradicts a `v6.18` rule cited there.

### 5.3 Leads for the planner (not done here)

- **L-a** Why libliftoff takes no Cluster plane (row B4). A one-frame rerun of `driver_real --verbose` on `combo-1-layer-full` (`TEST_ONLY` only, through the runner or an equivalent documented session) would print libliftoff's per-plane result and errno for plane 33.
- **L-b** Core cannot use the Cluster planes for linear buffers (G2): 4 of the 7 planes reaching CRTC 81 are usable for this frame set. Whether the planner should treat LINEAR as allowed on RK3588 Cluster planes (as `rockchip_vop2_mod_supported` does) is a design question.
- **L-c** `real.rs` has no RK3588 profile (G3); the scaled frames used the file's Cluster 4x for every plane. No frame scaled beyond 2x, so this did not bind here.
- **L-d** The 4-plane ceiling (R1) needs a frame that some planner can put on 5 planes, e.g. with AFBC buffers for the Cluster planes; `real` makes only dumb (linear) buffers.

## 6. Limits of this run (2026-12-13)

- This is one run on one boot of one board. Assignments and verdicts are observations of this kernel only.
- Every buffer is linear; no planner used a Cluster plane, so nothing here is about Cluster scaling, Cluster rotation or AFBC.
- Every libliftoff time is a single run per frame. The Rust times are medians over 100 iterations at an unpinned `ondemand` clock on a big.LITTLE CPU.
- The frame shapes are synthetic, on an observed device. This is not a compositor workload.
- No picture was checked: a `TEST_ONLY` accept is not a picture (prediction §1), and nothing was committed.
- The host fake-model replay was not rerun for this page.

## 7. Method (2026-12-13)

The ssh destination is written `<board>`, and the board work directories `$G` (guard) and the runner's own `mktemp` directory.

```
# host
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh            # cross mode; -> liftoff-real-driver
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml   # -> liftoff-crosscheck
# bin dir: driver_real (= liftoff-real-driver), liftoff-crosscheck
ssh <board> -- mktemp -d /tmp/lg.XXXXXX                               # -> $G; display-guard.sh copied there
ssh <board> -- 'sh $G/display-guard.sh detect; sh $G/display-guard.sh stop $G/display.state'
BOARD_SSH=<board> bash scripts/liftoff-board-run.sh --bin-dir BIN \
    --frames tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck \
    --device /dev/dri/card0 --out OUT --iterations 100
ssh <board> -- 'sh $G/display-guard.sh restore $G/display.state; systemctl is-active ...'
ssh <board> -- 'rm -rf $G; ls -a /tmp'
# every file through scripts/redact-board-log.sh (no change)
python3 -I scripts/liftoff-real-table.py --board nanopc-t6 docs/liftoff-board-nanopc-t6-2026-12-13/result.txt
```

## 8. Per-frame tables (observed 2026-12-13)

These tables were made with `python3 -I scripts/liftoff-real-table.py --board nanopc-t6 docs/liftoff-board-nanopc-t6-2026-12-13/result.txt`. The output is unchanged, except that its first heading (`## result.txt`) is left out.

### Versions and run

| key | value |
|---|---|
| format | liftoff-crosscheck real 1 |
| date | 2026-12-13 |
| kernel | Linux 6.18.55-current-rockchip64 aarch64 |
| driver | rockchip |
| device | /dev/dri/card0 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck |
| origin | observed 2026-12-13 fresh probe of the NanoPC-T6 (fixtures/rk3588-<board>-2026-12-13.probe.txt); constraints read from rk3588-backend-design.md; frame shapes synthetic |
| options | profile=Generic scaling=up:0x40000/down:0x40000 |
| compose-target | XR24 linear opaque, the size of the output |
| device-outputs | 81 |
| device-planes | 33,45,51,57,63,69,75,39 |
| iterations | 100 |
| board label | nanopc-t6 |

Timing: observed 2026-12-13; wall time (std::time::Instant) around one call with its TEST_ONLY checks, median and p99 over 100 iterations, release build; liftoff_apply_ns and liftoff_test_ns are the C driver's own figures

Claim: one device, kernel and boot; TEST_ONLY only, nothing committed; no hardware milestone is claimed

Note: buffer 14 not made: unknown fourcc

### Frame 0 `two-planes`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 22.2 us observed (nanopc-t6, 2026-12-13) | 35.9 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 20.7 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 53.1 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 122.8 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 1 `rotate`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 14.6 us observed (nanopc-t6, 2026-12-13) | 14.9 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 56.0 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 186.1 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 2 `move-0`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 14.3 us observed (nanopc-t6, 2026-12-13) | 14.9 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 50.7 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 158.1 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 3 `move-900`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 14.3 us observed (nanopc-t6, 2026-12-13) | 14.6 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 51.0 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 149.6 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 4 `move-1800`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 14.3 us observed (nanopc-t6, 2026-12-13) | 14.6 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 49.9 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 146.7 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 5 `move-2700`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 14.3 us observed (nanopc-t6, 2026-12-13) | 14.6 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.5 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 48.7 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 144.9 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 6 `a-over-b`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:63 1:57 | - | - | 14.3 us observed (nanopc-t6, 2026-12-13) | 14.6 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:63 1:57 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:75 1:69 | - | - | test 48.4 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 143.2 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 7 `b-over-a`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 14.6 us observed (nanopc-t6, 2026-12-13) | 14.9 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 48.4 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 141.7 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 8 `alpha-plane`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:63 1:57 | - | - | 14.3 us observed (nanopc-t6, 2026-12-13) | 14.9 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:63 1:57 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.5 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:75 1:69 | - | - | test 49.0 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 141.4 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 9 `alpha-pixel`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:63 1:57 | - | - | 14.6 us observed (nanopc-t6, 2026-12-13) | 14.9 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:63 1:57 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.7 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:75 1:69 | - | - | test 48.4 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 140.9 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 10 `combo-1-layer-full`

layers=1 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:57 | - | - | 11.4 us observed (nanopc-t6, 2026-12-13) | 12.2 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 | - | - | 11.7 us observed (nanopc-t6, 2026-12-13) | 12.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 1/1 | 0:75 | - | - | test 7.6 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 28.0 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 11 `combo-2-layers`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 14.6 us observed (nanopc-t6, 2026-12-13) | 15.5 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 9.0 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 40.2 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 12 `combo-3-layers`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:57 1:63 2:69 | - | - | 17.2 us observed (nanopc-t6, 2026-12-13) | 25.7 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 2:69 | - | - | 17.8 us observed (nanopc-t6, 2026-12-13) | 18.4 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 3/3 | 0:63 1:69 2:75 | - | - | test 11.4 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 53.1 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 13 `combo-4-layers`

layers=4 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 4/4 | 0:57 1:63 2:69 3:75 | - | - | 19.8 us observed (nanopc-t6, 2026-12-13) | 22.7 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 2:69 3:75 | - | - | 20.7 us observed (nanopc-t6, 2026-12-13) | 21.3 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 4/4 | 0:57 1:63 2:69 3:75 | - | - | test 12.2 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 68.2 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 14 `combo-5-layers`

layers=5 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/5 | 0:- 1:- 2:63 3:69 4:75 | 0,1 | - | 58.3 us observed (nanopc-t6, 2026-12-13) | 66.5 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | reject:NoPlane{layer:4;reasons:OUTPUT\|FORMAT\|IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:4;reasons:OUTPUT\|FORMAT\|IN_USE} | - | none | - | - | 9.3 us observed (nanopc-t6, 2026-12-13) | 10.5 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 4/5 | 0:- 1:57 2:63 3:69 4:75 | 0 | - | test 12.2 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 1.680 ms observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 15 `combo-6-layers`

layers=6 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/6 | 0:- 1:- 2:- 3:63 4:69 5:75 | 0,1,2 | - | 94.5 us observed (nanopc-t6, 2026-12-13) | 103.0 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | reject:NoPlane{layer:4;reasons:OUTPUT\|FORMAT\|IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:4;reasons:OUTPUT\|FORMAT\|IN_USE} | - | none | - | - | 10.5 us observed (nanopc-t6, 2026-12-13) | 11.7 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 4/6 | 0:- 1:- 2:57 3:63 4:69 5:75 | 0,1 | - | test 12.0 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 4.630 ms observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 16 `combo-7-layers`

layers=7 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/7 | 0:- 1:- 2:- 3:- 4:63 5:69 6:75 | 0,1,2,3 | - | 139.7 us observed (nanopc-t6, 2026-12-13) | 149.3 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | reject:NoPlane{layer:4;reasons:OUTPUT\|FORMAT\|IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:4;reasons:OUTPUT\|FORMAT\|IN_USE} | - | none | - | - | 11.7 us observed (nanopc-t6, 2026-12-13) | 12.8 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 4/7 | 0:- 1:- 2:- 3:57 4:63 5:69 6:75 | 0,1,2 | - | test 12.2 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 11.018 ms observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 17 `combo-1-layer-partial`

layers=1 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:57 | - | - | 11.7 us observed (nanopc-t6, 2026-12-13) | 12.8 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 | - | - | 12.0 us observed (nanopc-t6, 2026-12-13) | 12.8 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 1/1 | 0:75 | - | - | test 7.9 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 15.7 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 18 `combo-plane-alpha-50`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 14.3 us observed (nanopc-t6, 2026-12-13) | 15.2 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 9.3 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 37.0 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 19 `combo-argb-opaque`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 14.6 us observed (nanopc-t6, 2026-12-13) | 15.5 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 15.2 us observed (nanopc-t6, 2026-12-13) | 15.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 9.3 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 38.5 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 20 `combo-blend-premultiplied`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 22.7 us observed (nanopc-t6, 2026-12-13) | 30.6 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 23.3 us observed (nanopc-t6, 2026-12-13) | 31.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 9.3 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 39.1 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 21 `combo-blend-coverage`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 22.7 us observed (nanopc-t6, 2026-12-13) | 30.9 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 23.3 us observed (nanopc-t6, 2026-12-13) | 33.8 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 9.0 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 40.0 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 22 `combo-upscale-2x`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 14.3 us observed (nanopc-t6, 2026-12-13) | 19.2 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 15.2 us observed (nanopc-t6, 2026-12-13) | 15.5 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 9.0 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 40.5 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 23 `combo-downscale-2x`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 14.6 us observed (nanopc-t6, 2026-12-13) | 15.2 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 15.2 us observed (nanopc-t6, 2026-12-13) | 15.5 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 9.0 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 40.8 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 24 `combo-rotate-90`

layers=2 alpha0=- class=`advise-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:57 1:- | 1 | - | 23.3 us observed (nanopc-t6, 2026-12-13) | 31.8 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:OUTPUT\|FORMAT\|TRANSFORM} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:OUTPUT\|FORMAT\|TRANSFORM} | - | none | - | - | 2.0 us observed (nanopc-t6, 2026-12-13) | 2.3 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 0/2 | 0:- 1:- | 0,1 | - | test 17.8 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 13.1 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 25 `combo-off-screen`

layers=2 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:57 | - | - | 11.7 us observed (nanopc-t6, 2026-12-13) | 12.2 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 | - | - | 12.2 us observed (nanopc-t6, 2026-12-13) | 12.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 8.7 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 41.1 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 26 `combo-partly-off-screen`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 22.5 us observed (nanopc-t6, 2026-12-13) | 30.6 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 8.8 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 40.5 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 27 `combo-nv12`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 14.3 us observed (nanopc-t6, 2026-12-13) | 15.7 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 9.0 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 40.2 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 28 `combo-nv12-upscale-2x`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:57 1:63 | - | - | 22.5 us observed (nanopc-t6, 2026-12-13) | 30.6 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.2 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:69 1:75 | - | - | test 8.8 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 42.0 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 29 `combo-unsupported-format-HWLX`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)` skipped=`buffer-14-not-made`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| libliftoff | skipped:unsupported-format | - | - | - | - | not measured | not measured |

### Frame 30 `zpos-distinct-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:57 1:63 2:69 | - | - | 16.9 us observed (nanopc-t6, 2026-12-13) | 18.7 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 2:69 | - | - | 17.6 us observed (nanopc-t6, 2026-12-13) | 18.1 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 3/3 | 0:63 1:69 2:75 | - | - | test 11.1 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 52.8 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 31 `zpos-inverted-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:69 1:63 2:57 | - | - | 17.2 us observed (nanopc-t6, 2026-12-13) | 17.5 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:69 1:63 2:57 | - | - | 17.8 us observed (nanopc-t6, 2026-12-13) | 18.4 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 3/3 | 0:75 1:69 2:63 | - | - | test 10.8 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 53.1 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 32 `zpos-sparse-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:57 1:63 2:69 | - | - | 17.2 us observed (nanopc-t6, 2026-12-13) | 17.5 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:57 1:63 2:69 | - | - | 17.8 us observed (nanopc-t6, 2026-12-13) | 18.7 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 3/3 | 0:63 1:69 2:75 | - | - | test 10.5 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 52.5 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 33 `zpos-bg-on-top-2`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:63 1:57 | - | - | 14.3 us observed (nanopc-t6, 2026-12-13) | 16.0 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:63 1:57 | - | - | 14.9 us observed (nanopc-t6, 2026-12-13) | 15.7 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 2/2 | 0:75 1:69 | - | - | test 9.3 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 39.4 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Frame 34 `combo-8-layers-beyond-planes`

layers=8 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/8 | 0:- 1:- 2:- 3:- 4:- 5:63 6:69 7:75 | 0,1,2,3,4 | - | 153.1 us observed (nanopc-t6, 2026-12-13) | 158.1 us observed (nanopc-t6, 2026-12-13) |
| engine plan (static) | reject:NoPlane{layer:7;reasons:OUTPUT\|IN_USE} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:7;reasons:OUTPUT\|IN_USE} | - | none | - | - | 5.8 us observed (nanopc-t6, 2026-12-13) | 6.7 us observed (nanopc-t6, 2026-12-13) |
| libliftoff | accept | 4/8 | 0:- 1:- 2:- 3:- 4:57 5:63 6:69 7:75 | 0,1,2,3 | - | test 12.2 us observed (nanopc-t6, 2026-12-13) (single sample) | apply 141.2 us observed (nanopc-t6, 2026-12-13) (single sample) |

### Summary

| class | frames |
|---|---|
| advise-more-planes | 1 |
| liftoff-more-planes | 5 |
| not-compared(liftoff-skipped) | 1 |
| same-split | 28 |
| total | 35 |

