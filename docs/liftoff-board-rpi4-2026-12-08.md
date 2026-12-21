# libliftoff cross-check on a real kernel: Raspberry Pi 4 (BCM2711 / HVS5), 2026-12-08

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is the first real-kernel run of the WP5-04 / WP5-06 cross-check on BCM2711 (`docs/wp5-04-crosscheck-plan.md` §5 items 2-4).
Before it, the cross-check had board reports only for BCM2712 ([`liftoff-board-rpi5-2026-11-29.md`](liftoff-board-rpi5-2026-11-29.md),
[`liftoff-board-rpi5-rerun-2026-12-03.md`](liftoff-board-rpi5-rerun-2026-12-03.md)) and the i.MX95 ([`liftoff-board-imx95-2026-12-03.md`](liftoff-board-imx95-2026-12-03.md)).
It ran on one Raspberry Pi 4 under vc4 KMS on 2026-12-08 (UTC), with the frame file `tools/liftoff-crosscheck/frames/board/rpi4-bcm2711.xcheck` (35 frames).
Three planners ran on every frame:
- libliftoff's own allocation through `TEST_ONLY` (`c/real/driver_real.c`);
- `composition_core::advise`, with the device's `TEST_ONLY` check as its callback;
- `planner::plan`, followed by `Engine::validate`.

The predictions it is triaged against are in [`liftoff-board-expect-bcm2711-source.md`](liftoff-board-expect-bcm2711-source.md) (read from source, written before the run).
**`scripts/liftoff-board-run.sh` itself printed `restore: ok` and `run: ok`** (§3).
Only `TEST_ONLY` commits were sent, and nothing was committed to the display.

The result describes one device, one kernel and one boot. **It is portability evidence outside milestones M1-M3. It is never claimed for a milestone, and no hardware milestone is claimed.**

Raw files are in `liftoff-board-rpi4-2026-12-08/`:
- the runner's fetched files: `result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt` and `summary.txt`;
- `script-stdout.txt` (everything the runner printed on stdout) and `script-stderr.txt` (see §3);
- `display-stop.txt` and `display-restore.txt`, the `display-guard.sh` stop and restore around the run.

Every file went through `scripts/redact-board-log.sh`, which changed nothing.
`scripts/check-no-board-secrets.sh -- docs/liftoff-board-rpi4-2026-12-08/*` (path form) reports `clean (files)`.

## 1. Versions and setup (2026-12-08)

| Item | Value |
| --- | --- |
| Board | Raspberry Pi 4 Model B Rev 1.4 (BCM2711, HVS5), Debian 13 trixie arm64 (Raspberry Pi OS packages) |
| Kernel | `6.12.62+rpt-rpi-v8` (package `linux-image-rpi-v8 1:6.12.62-1+rpt1`), the same as the 2026-12-03 A1-A6 run |
| DRM driver | `vc4` 0.0.0 on `/dev/dri/card1` (`driver.err`; `card0` is `v3d`) |
| Firmware | `vcgencmd version`: Aug 20 2025, version `cd866525` (release, start); package `raspi-firmware 1:1.20250915-1` |
| libdrm in the driver | `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver. The board's own `libdrm2 2.4.134-3~bpo13+1+rpt1` is installed but not used. |
| libliftoff | pin `c4226a7` (v0.5.0, commit `c4226a79b7a5`), see `docs/libliftoff-tests-source.md` |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64. Compiler: Ubuntu clang 18.1.3. Linker: the bootstrapped GNU ld 2.44 (`binutils-aarch64-linux-gnu 2.44-3`), because the build host has no ld.lld. Debian arm64 sysroot: `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`. |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static |
| Repository commit | `7708590ca2fe` (the tip with the rpi4 frames; both binaries were built from it) |
| Frame file | `tools/liftoff-crosscheck/frames/board/rpi4-bcm2711.xcheck`, 35 frames |
| Runner options | `BOARD_SUDO="sudo -n"`, `--device /dev/dri/card1`, `--iterations 100`, no `--display-unit` (no display unit was active, §3) |
| Blend enum from the device | `opaque=2 premul=0 coverage=1` (`driver.err`), the same as on BCM2712 |
| `real` header | `options: profile=Generic scaling=none`; `device-outputs: 100`; `device-planes: 89,125-268 (14 overlays),686` (16, `MAX_PLANES`) |
| Output | CRTC 100 (`pixelvalve-2`, HDMI-A-1), 1080x1080. It is the only active CRTC and matches the frames' `output=100`. |
| Timing conditions | 4 cores; cpufreq governor `ondemand` (600 MHz idle, 1.8 GHz max), not pinned; load average 0.08 before the run. No compositor was running. Other board processes were not checked. |

## 2. Origin labels

| Data | Origin label |
| --- | --- |
| Frame shapes | **synthetic shape**, adapted from the i.MX95 M1 frames via `rpi5-bcm2712.xcheck` (`frames/board/README.md`). `two-planes` and `rotate` carry the rectangles of this board's A1 run (observed 2026-12-03). |
| Topology lines of the frame file | **observed 2026-12-03** (`topologies/bcm2711-rpi4.xcheck`). `real` does not use them; its capabilities come from the device. Only the `scaling=` and `profile` lines are taken from the file. |
| Assignments, verdicts, refusals and times in `result.txt` / `liftoff.out` | **observed (rpi4, 2026-12-08)** |
| Display state before and after, plane list, versions | **observed (rpi4, 2026-12-08)**, read only (systemd, sysfs, debugfs `state`, `dpkg-query`) |
| Predictions | **read from source** / **inferred**, from `liftoff-board-expect-bcm2711-source.md` (2026-12-08, no board) |
| Host fake-model answers | not rerun here. The fake replay of 2026-12-08 is summarised in `frames/board/README.md`: 35 frames, 70 result lines, 7 model/libliftoff divergences; it is host evidence only |

## 3. Session, display state and verdict lines (2026-12-08)

**Display as found** (2026-12-08 21:21Z, before the run, observed (rpi4, 2026-12-08), read only):
- No compositor or display manager is active: `display-manager`, `lightdm`, `gdm`, `sddm`, `greetd` and `weston` are all `inactive`. The default target is `multi-user.target`.
- No weston, labwc, wayfire, Xorg, sway or cage process is running.
- `getty@tty1.service` is active. `fuser` lists no process on `/dev/dri/card1`.
- debugfs `state`: primary plane 89 on `pixelvalve-2` (CRTC 100) shows an fb "allocated by [fbcon]", RG16 1080x1080. The kernel's atomic state holds 60 planes, as on the CM4 on 2026-11-28.
- `card1-HDMI-A-1` is `connected` with one mode, `1080x1080`. HDMI-A-2 is disconnected.
- dmesg has 509 lines. `/tmp` holds 8 entries besides `.` and `..`.

This matches the 2026-12-03 page and [`board-regression-rpi4-2026-12-08.md`](board-regression-rpi4-2026-12-08.md). So no `--display-unit` was given.

**display-guard around the DRM-master run.** `scripts/display-guard.sh` was copied to its own `mktemp -d` directory under `/tmp` on the board and run with `sudo -n` before and after the runner, as its README says.
`display-stop.txt`, verbatim (21:21:57Z):

```
Tue  8 Dec 21:21:57 UTC 2026
detect exit 0
DISPLAY-GUARD none
stop exit 0
state file bytes: 0
```

`display-restore.txt`, verbatim (21:23:24Z, after the runner had exited):

```
Tue  8 Dec 21:23:24 UTC 2026
DISPLAY-GUARD none
restore exit 0
after: display-manager inactive
after: lightdm inactive
after: gdm inactive
after: sddm inactive
after: greetd inactive
after: weston inactive
getty tty1: active
HDMI-A-1 connected
modes: 1080x1080
harness processes: 1
dmesg lines: 509
exact-name harness processes: 0 0
```

`harness processes: 1` is the `pgrep -f` pattern matching the shell that ran it, which has the pattern in its own command line.
The exact-name check in the last line (`pgrep -x driver_real`, `pgrep -x liftoff-crossch`) finds no harness process.
The display-guard restore verdict is **`DISPLAY-GUARD none`, `restore exit 0`**. Nothing held the device, so nothing was stopped. The guard's directory was then removed.

**The runner's own output** (`script-stdout.txt`, verbatim; exit status 0):

```
SESSION start=2026-12-08 21:22Z (host UTC) kernel=6.12.62+rpt-rpi-v8 device=/dev/dri/card1 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card1-HDMI-A-1 1080x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver vc4, result in result.txt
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

`script-stderr.txt` holds one line, `bash: warning: setlocale: LC_ALL: cannot change locale (ja_JP.UTF-8)`. It comes from the build host's shell locale when the runner starts, not from the board.
The runner printed nothing else on stderr.
No hand-repeat was needed. Frame 29's `skipped:unsupported-format` line was joined unchanged, as on the BCM2712 rerun of 2026-12-03.

**Post-run state** (2026-12-08 21:23Z, observed (rpi4, 2026-12-08), read only):
- `getty@tty1.service` is `active`, and the six display units are `inactive`, as before.
- `/tmp` on the board holds the same 8 entries as before the run, with no `liftoff-board.*` or guard directory.
- Mode `card1-HDMI-A-1 1080x1080`. CRTC 100 is `enable=1 active=1`.
- Plane 89 still shows the fbcon fb (RG16 1080x1080).
- dmesg has 509 lines, as before, so the run added no kernel log line.

The display is restored as found; it was never changed. Nothing was installed on the board. The board was not rebooted, no module was loaded, and no DRM, udev, seat or boot configuration was changed. vkms was not loaded.

## 4. Summary (observed 2026-12-08)

| Class (`advise` against libliftoff) | Frames |
| --- | --- |
| `same-split`: the same layers on planes and composed | 30 |
| `liftoff-more-planes`: libliftoff placed a layer that `advise` composed or dropped | 4 (frames 22, 23, 25, 28) |
| `not-compared(liftoff-skipped)` | 1 (frame 29) |

Class counts as printed: `liftoff-more-planes=4 not-compared(liftoff-skipped)=1 same-split=30` (35 frames). These are the same counts and frames as on BCM2712 on 2026-11-29 and 2026-12-03.

Results across the three planners, observed (rpi4, 2026-12-08):
- **The kernel refused none of the requests.** Every `advise_refusals` and `engine_refusals` is `-`, and every libliftoff verdict is `accept`, except frame 29, which is skipped.
- No instability: `*_stable=1` on every compared frame.
- `advise` and `Engine::validate` gave the same assignment on every frame where both placed all layers (30 frames).
- Plane choice differs between the planners, though the split is the same:
  - The Rust planners take the lowest overlays first (125, 136, ...) within the 16 planes `real` offers.
  - libliftoff takes the highest-`zpos` planes first: cursor 686, then 290, 279, 268, ....
  - **Overlays 279 and 290** are not in `device-planes` (cut by `MAX_PLANES`), but libliftoff used them and the kernel accepted them.
  - So CRTC 100 reaches at least 18 planes: primary, 16 overlays (125-290) and the cursor. This matches row PC1 of the prediction (1 + 16 + 1); observed through libliftoff's assignments.
- **Frame 34 (`combo-16-layers-beyond-planes`, 16 layers)** was accepted by all three planners, 16/16:
  - `advise` and the engine put layer 15 on cursor 686.
  - libliftoff used overlays 147-290 and 686.
  - This confirms prediction rows PC3, H8 and G4: there is no plane-count refusal, and the cursor plane takes an ordinary layer.
- **Frame 27 (`combo-nv12`)** was accepted with NV12 on overlay 125 (Rust) and 686 (libliftoff). Whether the plane took LBM (question L3 / G2 of the prediction) was **not measured**: no debugfs LBM read was taken in this run.

Timings, observed (rpi4, 2026-12-08). Conditions: governor `ondemand`, not pinned; no compositor; single boot; release builds as in §1.
- **Rust planners, 100 iterations each, medians:**
  - `advise`: 74.0-95.7 µs for 1 layer, 80.7-85.5 µs for 2 layers, 87.2-107.9 µs for 3 layers, 93.2 / 99.0 / 104.1 / 109.7 µs for 4 / 5 / 6 / 7 layers, and 163.9 µs for 16 layers.
  - `Engine::plan+validate`: 74.4-74.9 µs for 1 layer, 82.6-86.2 µs for 2 layers, 88.9-90.1 µs for 3 layers, 95.1 / 101.8 / 107.3 / 113.7 µs for 4 / 5 / 6 / 7 layers, and 174.1 µs for 16 layers.
  - Static refusals with no `TEST_ONLY` (frames 22, 23, 24, 28): 4.7-5.7 µs.
  - p99 is at most 202.3 µs (frame 0, `advise`).
  - `advise` was slower than the engine on frames 17 (95.7 against 74.4 µs), 30 (107.9 against 89.3 µs) and 32 (106.7 against 88.9 µs). The cause was not investigated (the `ondemand` clock is a candidate, **not checked**).
- **libliftoff, one run per frame** (the driver times `liftoff_output_apply` once, so there is no median or p99):
  - `apply`: 0.11-0.39 ms for 1-2 layers, except frame 5 (`move-2700`) at 1.88 ms; 0.99-1.75 ms for 3 layers; 15.7 ms for 4 layers; 227.7 ms for 5; 3.28 s for 6; 44.84 s for 7; and 9.49 s for 16 layers.
  - The last `TEST_ONLY` alone took 46.5-104.0 µs.
  - Single measurements; a median over repeated libliftoff runs is not measured.
- As on BCM2712, the 7-layer frame took longer (44.84 s) than the 16-layer frame (9.49 s), observed (rpi4, 2026-12-08). The BCM2712 report reads this as libliftoff's search ending early once every layer is placed; that reading is **inferred**, not checked in the source.
- Comparing these figures with BCM2712 and the i.MX95 is left to the comparison page (item `bcm2711-comparison`). No figure here is used for another board.

## 5. Triage (run of 2026-12-08)

Every frame where `advise`, `Engine::plan` + `validate` and libliftoff disagree with each other, or with the kernel's `TEST_ONLY` answer, or with the prediction, has a row below.
Classes used: **expected model difference**, **hardware rule**, **harness artefact**, **lead**.

### 5.1 Disagreements between the planners (2026-12-08)

| Frame | What differs (observed (rpi4, 2026-12-08)) | Class | Triage and evidence |
| --- | --- | --- | --- |
| 22 `combo-upscale-2x`, 23 `combo-downscale-2x`, 28 `combo-nv12-upscale-2x` | libliftoff put the scaled layer on cursor 686 (`placed=2/2`), and the kernel accepted it. `advise` composed it (`advise_placed=1/2`, blocker `1:Static(SCALING)`). `plan` and `Engine::validate` refused with `NoPlane{layer:1;reasons:SCALING}`, and no `TEST_ONLY` was sent. | **harness artefact** (input constraint) for the Rust side; **expected model difference** between `advise` and the engine; **lead** for the topology | `real` takes every plane's scaling limits from the frame file's first `scaling=`, which is `none` (`result.txt` header `options: profile=Generic scaling=none`; prediction SC3). So the Rust planners never offered the scaled layer to a plane. libliftoff has no static scaling rule and asked the kernel. The kernel accepted 2x up- and downscale of XR24 and 2x NV12 upscale on cursor 686 (`liftoff.out` lines 23, 24, 29). This is consistent with the HVS5 scaler of prediction SC1 (observed on the CM4 2026-11-27), now also seen on the Pi 4 for the cursor plane. `advise` composes the refused layer and `Engine::plan` refuses the frame by design: `advise` splits, while `plan` is binding and has no compose path. This is the same pattern as BCM2712 (rpi5 2026-11-29 §5.1). **Lead:** `scaling=none` hides the HVS5 scaler from the Rust planners. A BCM2711 topology with the `Vc4Hvs5` profile limits, or `TEST_ONLY` deciding, would let them ask. Whether the overlays accept the same scaling was not asked (no planner put the scaled layer on an overlay). |
| 25 `combo-off-screen` | libliftoff placed the fully off-screen layer 1 on 686 (`placed=2/2`), and the kernel accepted it. `advise` and the engine left the layer out as invisible (`advise_placed=1/1`, engine `0:89`). | **expected model difference** | The Rust core drops layers with no visible area; libliftoff gives them a plane. vc4 accepts a plane with no visible area, as prediction H4 says (the helper clips and returns success). Both outputs show the same picture; libliftoff spends one plane on nothing. This is the same as on BCM2712. |
| 24 `combo-rotate-90` | All three compose layer 1: libliftoff `placed=1/2 composed=1`, `advise` `Static(TRANSFORM)`, engine `NoPlane{TRANSFORM}`. | **hardware rule** (agreement) | Listed because it is a partial result. No plane offers rotate-90; the rotation mask is ROTATE_0, ROTATE_180, REFLECT_X and REFLECT_Y (prediction H3). libliftoff asked and was refused inside its search, so it composed the layer. |
| 29 `combo-unsupported-format-HWLX` | Not compared. `real` could not make buffer 14 (`note: buffer 14 not made: unknown fourcc`), and the driver reports `skipped:unsupported-format`. | **harness artefact** (by design) | Expected. The frame tests the harness, not the kernel. It was predicted `skip` / `skip`. |
| All 30 `same-split` frames | Different plane ids: the Rust side uses 125, 136, ... for the upper layers, and libliftoff uses 686, 290, 279, .... | **expected model difference** (plane order policy) | Both choices are valid for the kernel, which accepted both. libliftoff's use of 279 and 290 shows that the `MAX_PLANES` = 16 cut hides two overlays from the Rust planners. No frame here needs them, so no verdict changes (§4). |

### 5.2 Where the run differs from the prediction (2026-12-08)

The prediction is `liftoff-board-expect-bcm2711-source.md` §4, read from source and written before the run.
It held for every `advise` / `Engine` row (35 of 35 frames) and for 32 of the 35 libliftoff rows (frame 24 in substance, see its row).

| Frame | Predicted | Observed (rpi4, 2026-12-08) | Class | Triage |
| --- | --- | --- | --- | --- |
| 22, 23, 28 (scaled layers) | libliftoff: reject SCALING | libliftoff accept, 2/2, the scaled layer on cursor 686 | **expected model difference** (an error in the prediction) | The prediction assumed libliftoff is bound by the file's `scaling=none`. It is not: the C driver offers the device's planes to libliftoff without static limits, and only the Rust planners read `scaling=` (`real.rs:179-198`). The kernel then answered for the HVS5 scaler, which accepts 2x (SC1). The BCM2712 report saw the same thing (rpi5 2026-11-29 §5.1), so the prediction's libliftoff column should have followed it. This is not a kernel or planner fault. |
| 24 `combo-rotate-90` | libliftoff: reject TRANSFORM | libliftoff accept with `placed=1/2`, layer 1 composed | **expected model difference** (wording) | The layer was not placed, as predicted. libliftoff's frame verdict is the last `TEST_ONLY` of its chosen split, which composes the layer, so it reads `accept`. |
| 25 `combo-off-screen` | accept / accept | accept / accept; class `liftoff-more-planes` | none in verdict | As in §5.1: H4 holds, and the class comes from the accounting difference. |
| 26 `combo-partly-off-screen` | accept / accept (the fake replay refused it) | accept / accept, `same-split` | **hardware rule** confirmed | The kernel clips a partly outside destination (H4). The fake replay's refusal is a fake-device artefact, as the prediction said. |
| 34 `combo-16-layers-beyond-planes` | accept / accept, cursor used for the last layer | accept 16/16 for all three; layer 15 on cursor 686 | **hardware rule** confirmed | PC3, H8 and G4 hold on `6.12.62`: there is no plane-count, UPM or dlist refusal, and the cursor plane takes an ordinary layer. |

**Build question (prediction §0 / G1).** The board ran `6.12.62+rpt-rpi-v8`; the HVS5 rules were read at `rpi-6.18.y`.
No observed verdict contradicts a `6.18` rule. No frame scales past 2x, so the `6.18`-only TPZ check could not bind any frame here. HVS question Q7 stays open (inferred).

### 5.3 Leads for the planner (not done here)

- **L-a** The BCM2711 board topology uses `scaling=none`, so the Rust planners never ask the kernel about a scaled layer. libliftoff showed that the kernel accepts 2x on the cursor plane.
- **L-b** `MAX_PLANES` = 16 hides overlays 279 and 290 on CRTC 100. A frame that needs 17 or 18 planes cannot be written (`MAX_LAYERS` = 16), so no verdict changes here. The cut does show in plane choice.
- **L-c** NV12 LBM on HVS5 (G2) is still open; it needs a single-NV12 `TEST_ONLY` plus a debugfs LBM read.

## 6. Limits of this run (2026-12-08)

- This is one run on one boot of one board. Assignments and verdicts are observations of this kernel only.
- The Rust planners never asked the kernel about a scaled layer, because the file says `scaling=none`. The overlays' acceptance of scaled layers was not asked.
- Every libliftoff time is a single run per frame. The Rust times are medians over 100 iterations at an unpinned `ondemand` clock.
- The frame shapes are synthetic, on an observed device. This is not a compositor workload.
- No picture was checked: no camera or KVM is attached to this board. A `TEST_ONLY` accept is not a picture (prediction §1), and nothing was committed.
- The host fake-model replay was not rerun for this page: the host lacks the `python3-venv` that `build-liftoff.sh` needs for meson. §2 cites the 2026-12-08 replay summary instead.

## 7. Draft rows for `docs/open-issues.md` (drafts only, not applied)

These are drafts for whichever item next edits `docs/open-issues.md`, which other plans are changing. This page does not change that file.

Draft addition to WP5-04 (append to the board part of the row):

```markdown
Raspberry Pi 4 (BCM2711 / HVS5, vc4, kernel 6.12.62): one run, observed 2026-12-08 ([`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md)): 35 frames, `same-split` 30, `liftoff-more-planes` 4 (scaled layers refused statically by the Rust planners because the file says `scaling=none`, and an off-screen layer that libliftoff places), `not-compared` 1; no kernel refusal of any planner's request; the 16-layer frame accepted on 16 planes including the cursor. Portability evidence outside M1-M3; counts toward no milestone
```

Draft addition to WP5-06 (append to the timing part of the row):

```markdown
Raspberry Pi 4 (BCM2711), observed 2026-12-08, governor ondemand, single boot: `advise` medians 74.0-109.7 µs for 1-7 layers and 163.9 µs for 16; `Engine::plan+validate` 74.4-113.7 µs and 174.1 µs; libliftoff `apply` once per frame: 3.28 s for 6 layers, 44.84 s for 7, 9.49 s for 16 ([`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md) §4). One board, not a benchmark package; no measured advantage is claimed and no milestone is claimed
```

## 8. Method (2026-12-08)

The ssh destination is written `<board>`, and the board work directories `$G` (guard) and the runner's own `mktemp` directory.

```
# host
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh            # cross mode; -> liftoff-real-driver
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml   # -> liftoff-crosscheck
# bin dir: driver_real (= liftoff-real-driver), liftoff-crosscheck
ssh <board> -- mktemp -d /tmp/lg.XXXXXX                               # -> $G; display-guard.sh copied there
ssh <board> -- 'sudo -n sh $G/display-guard.sh detect; sudo -n sh $G/display-guard.sh stop $G/display.state'
BOARD_SSH=<board> BOARD_SUDO="sudo -n" bash scripts/liftoff-board-run.sh --bin-dir BIN \
    --frames tools/liftoff-crosscheck/frames/board/rpi4-bcm2711.xcheck \
    --device /dev/dri/card1 --out OUT --iterations 100
ssh <board> -- 'sudo -n sh $G/display-guard.sh restore $G/display.state; systemctl is-active ...'
ssh <board> -- 'rm -rf $G; ls -a /tmp'
# every file through scripts/redact-board-log.sh (no change)
python3 -I scripts/liftoff-real-table.py --board rpi4 docs/liftoff-board-rpi4-2026-12-08/result.txt
```

`build-liftoff-aarch64.sh` needs `file` and `zstd`, which this build host did not have. The Ubuntu `file`, `libmagic1t64`, `libmagic-mgc` and `zstd` packages were unpacked into the dependency cache and put on `PATH` for the build only. The script itself was not changed.

## 9. Per-frame tables (observed 2026-12-08)

These tables were made with `python3 -I scripts/liftoff-real-table.py --board rpi4 docs/liftoff-board-rpi4-2026-12-08/result.txt`. The output is unchanged, except that its first heading (`## result.txt`) is left out.

### Versions and run

| key | value |
|---|---|
| format | liftoff-crosscheck real 1 |
| date | 2026-12-08 |
| kernel | Linux 6.12.62+rpt-rpi-v8 aarch64 |
| driver | vc4 |
| device | /dev/dri/card1 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck |
| origin | observed 2026-12-03 docs/linux-board-scenarios-rpi4-2026-12-03.md and its raw logs; constraints read from hvs-backend-design.md, bcm2711-plane-count-source.md, bcm2711-dlist-limits-source.md |
| options | profile=Generic scaling=none |
| compose-target | XR24 linear opaque, the size of the output |
| device-outputs | 100 |
| device-planes | 89,125,136,147,158,169,180,191,202,213,224,235,246,257,268,686 |
| iterations | 100 |
| board label | rpi4 |

Timing: observed 2026-12-08; wall time (std::time::Instant) around one call with its TEST_ONLY checks, median and p99 over 100 iterations, release build; liftoff_apply_ns and liftoff_test_ns are the C driver's own figures

Claim: one device, kernel and boot; TEST_ONLY only, nothing committed; no hardware milestone is claimed

Note: buffer 14 not made: unknown fourcc

### Frame 0 `two-planes`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:89 1:125 | - | - | 82.0 us observed (rpi4, 2026-12-08) | 202.3 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 | - | - | 83.4 us observed (rpi4, 2026-12-08) | 96.2 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 78.7 us observed (rpi4, 2026-12-08) (single sample) | apply 388.1 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 1 `rotate`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:89 1:125 | - | - | 81.9 us observed (rpi4, 2026-12-08) | 90.4 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 | - | - | 83.0 us observed (rpi4, 2026-12-08) | 92.4 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 78.6 us observed (rpi4, 2026-12-08) (single sample) | apply 304.3 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 2 `move-0`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:89 1:125 | - | - | 81.8 us observed (rpi4, 2026-12-08) | 97.9 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 | - | - | 82.9 us observed (rpi4, 2026-12-08) | 96.5 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 77.9 us observed (rpi4, 2026-12-08) (single sample) | apply 297.0 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 3 `move-900`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:89 1:125 | - | - | 81.7 us observed (rpi4, 2026-12-08) | 92.9 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 | - | - | 82.9 us observed (rpi4, 2026-12-08) | 91.7 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 77.4 us observed (rpi4, 2026-12-08) (single sample) | apply 275.6 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 4 `move-1800`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:89 1:125 | - | - | 81.7 us observed (rpi4, 2026-12-08) | 89.8 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 | - | - | 82.8 us observed (rpi4, 2026-12-08) | 92.8 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 76.6 us observed (rpi4, 2026-12-08) (single sample) | apply 257.7 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 5 `move-2700`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:89 1:125 | - | - | 81.7 us observed (rpi4, 2026-12-08) | 92.8 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 | - | - | 82.8 us observed (rpi4, 2026-12-08) | 92.4 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 82.3 us observed (rpi4, 2026-12-08) (single sample) | apply 1.875 ms observed (rpi4, 2026-12-08) (single sample) |

### Frame 6 `a-over-b`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:125 1:89 | - | - | 81.9 us observed (rpi4, 2026-12-08) | 94.6 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:125 1:89 | - | - | 83.1 us observed (rpi4, 2026-12-08) | 91.0 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:686 1:89 | - | - | test 80.4 us observed (rpi4, 2026-12-08) (single sample) | apply 345.1 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 7 `b-over-a`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:89 1:125 | - | - | 81.8 us observed (rpi4, 2026-12-08) | 95.0 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 | - | - | 83.0 us observed (rpi4, 2026-12-08) | 87.5 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 79.1 us observed (rpi4, 2026-12-08) (single sample) | apply 332.1 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 8 `alpha-plane`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:125 1:89 | - | - | 81.4 us observed (rpi4, 2026-12-08) | 89.0 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:125 1:89 | - | - | 82.7 us observed (rpi4, 2026-12-08) | 90.5 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:686 1:89 | - | - | test 77.5 us observed (rpi4, 2026-12-08) (single sample) | apply 321.6 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 9 `alpha-pixel`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:125 1:89 | - | - | 81.8 us observed (rpi4, 2026-12-08) | 96.5 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:125 1:89 | - | - | 83.2 us observed (rpi4, 2026-12-08) | 94.6 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:686 1:89 | - | - | test 76.0 us observed (rpi4, 2026-12-08) (single sample) | apply 365.3 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 10 `combo-1-layer-full`

layers=1 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:89 | - | - | 74.0 us observed (rpi4, 2026-12-08) | 83.5 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 | - | - | 74.6 us observed (rpi4, 2026-12-08) | 82.3 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 1/1 | 0:89 | - | - | test 78.9 us observed (rpi4, 2026-12-08) (single sample) | apply 175.3 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 11 `combo-2-layers`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:89 1:125 | - | - | 81.6 us observed (rpi4, 2026-12-08) | 113.3 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 | - | - | 83.0 us observed (rpi4, 2026-12-08) | 92.2 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 79.3 us observed (rpi4, 2026-12-08) (single sample) | apply 330.7 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 12 `combo-3-layers`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:89 1:125 2:136 | - | - | 88.4 us observed (rpi4, 2026-12-08) | 98.4 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 2:136 | - | - | 90.1 us observed (rpi4, 2026-12-08) | 94.5 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 3/3 | 0:89 1:290 2:686 | - | - | test 84.3 us observed (rpi4, 2026-12-08) (single sample) | apply 1.750 ms observed (rpi4, 2026-12-08) (single sample) |

### Frame 13 `combo-4-layers`

layers=4 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 4/4 | 0:89 1:125 2:136 3:147 | - | - | 93.2 us observed (rpi4, 2026-12-08) | 100.8 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 2:136 3:147 | - | - | 95.1 us observed (rpi4, 2026-12-08) | 103.4 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 4/4 | 0:89 1:279 2:290 3:686 | - | - | test 58.3 us observed (rpi4, 2026-12-08) (single sample) | apply 15.664 ms observed (rpi4, 2026-12-08) (single sample) |

### Frame 14 `combo-5-layers`

layers=5 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 5/5 | 0:89 1:125 2:136 3:147 4:158 | - | - | 99.0 us observed (rpi4, 2026-12-08) | 105.1 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 2:136 3:147 4:158 | - | - | 101.8 us observed (rpi4, 2026-12-08) | 138.0 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 5/5 | 0:89 1:268 2:279 3:290 4:686 | - | - | test 65.9 us observed (rpi4, 2026-12-08) (single sample) | apply 227.717 ms observed (rpi4, 2026-12-08) (single sample) |

### Frame 15 `combo-6-layers`

layers=6 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 6/6 | 0:89 1:125 2:136 3:147 4:158 5:169 | - | - | 104.1 us observed (rpi4, 2026-12-08) | 124.1 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 2:136 3:147 4:158 5:169 | - | - | 107.3 us observed (rpi4, 2026-12-08) | 122.4 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 6/6 | 0:89 1:257 2:268 3:279 4:290 5:686 | - | - | test 65.7 us observed (rpi4, 2026-12-08) (single sample) | apply 3276.144 ms observed (rpi4, 2026-12-08) (single sample) |

### Frame 16 `combo-7-layers`

layers=7 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 7/7 | 0:89 1:125 2:136 3:147 4:158 5:169 6:180 | - | - | 109.7 us observed (rpi4, 2026-12-08) | 138.7 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 2:136 3:147 4:158 5:169 6:180 | - | - | 113.7 us observed (rpi4, 2026-12-08) | 150.8 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 7/7 | 0:89 1:246 2:257 3:268 4:279 5:290 6:686 | - | - | test 71.3 us observed (rpi4, 2026-12-08) (single sample) | apply 44839.873 ms observed (rpi4, 2026-12-08) (single sample) |

### Frame 17 `combo-1-layer-partial`

layers=1 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:89 | - | - | 95.7 us observed (rpi4, 2026-12-08) | 117.2 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 | - | - | 74.4 us observed (rpi4, 2026-12-08) | 92.4 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 1/1 | 0:89 | - | - | test 49.8 us observed (rpi4, 2026-12-08) (single sample) | apply 117.7 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 18 `combo-plane-alpha-50`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:89 1:125 | - | - | 81.6 us observed (rpi4, 2026-12-08) | 90.3 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 | - | - | 82.7 us observed (rpi4, 2026-12-08) | 94.6 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 52.4 us observed (rpi4, 2026-12-08) (single sample) | apply 179.7 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 19 `combo-argb-opaque`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:89 1:125 | - | - | 81.9 us observed (rpi4, 2026-12-08) | 93.6 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 | - | - | 83.4 us observed (rpi4, 2026-12-08) | 90.4 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 51.4 us observed (rpi4, 2026-12-08) (single sample) | apply 177.4 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 20 `combo-blend-premultiplied`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:89 1:125 | - | - | 82.0 us observed (rpi4, 2026-12-08) | 90.4 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 | - | - | 83.4 us observed (rpi4, 2026-12-08) | 92.1 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 51.7 us observed (rpi4, 2026-12-08) (single sample) | apply 174.1 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 21 `combo-blend-coverage`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:89 1:125 | - | - | 81.9 us observed (rpi4, 2026-12-08) | 89.6 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 | - | - | 83.3 us observed (rpi4, 2026-12-08) | 90.9 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 51.0 us observed (rpi4, 2026-12-08) (single sample) | apply 172.1 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 22 `combo-upscale-2x`

layers=2 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:89 1:- | 1 | - | 84.2 us observed (rpi4, 2026-12-08) | 100.2 us observed (rpi4, 2026-12-08) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:SCALING} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:SCALING} | - | none | - | - | 4.8 us observed (rpi4, 2026-12-08) | 5.0 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 52.3 us observed (rpi4, 2026-12-08) (single sample) | apply 178.8 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 23 `combo-downscale-2x`

layers=2 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:89 1:- | 1 | - | 84.8 us observed (rpi4, 2026-12-08) | 92.9 us observed (rpi4, 2026-12-08) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:SCALING} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:SCALING} | - | none | - | - | 4.8 us observed (rpi4, 2026-12-08) | 4.9 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 51.7 us observed (rpi4, 2026-12-08) (single sample) | apply 177.5 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 24 `combo-rotate-90`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:89 1:- | 1 | - | 84.5 us observed (rpi4, 2026-12-08) | 91.5 us observed (rpi4, 2026-12-08) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:TRANSFORM} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:TRANSFORM} | - | none | - | - | 4.7 us observed (rpi4, 2026-12-08) | 5.3 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 1/2 | 0:89 1:- | 1 | - | test 46.5 us observed (rpi4, 2026-12-08) (single sample) | apply 109.5 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 25 `combo-off-screen`

layers=2 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/1 | 0:89 | - | - | 74.3 us observed (rpi4, 2026-12-08) | 81.4 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 | - | - | 74.9 us observed (rpi4, 2026-12-08) | 76.8 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 50.3 us observed (rpi4, 2026-12-08) (single sample) | apply 172.3 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 26 `combo-partly-off-screen`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:89 1:125 | - | - | 81.7 us observed (rpi4, 2026-12-08) | 88.9 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 | - | - | 82.9 us observed (rpi4, 2026-12-08) | 93.0 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 50.6 us observed (rpi4, 2026-12-08) (single sample) | apply 168.4 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 27 `combo-nv12`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:89 1:125 | - | - | 84.3 us observed (rpi4, 2026-12-08) | 99.2 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 | - | - | 86.2 us observed (rpi4, 2026-12-08) | 98.4 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 53.9 us observed (rpi4, 2026-12-08) (single sample) | apply 180.4 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 28 `combo-nv12-upscale-2x`

layers=2 alpha0=- class=`liftoff-more-planes`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 1/2 | 0:89 1:- | 1 | - | 85.5 us observed (rpi4, 2026-12-08) | 93.0 us observed (rpi4, 2026-12-08) |
| engine plan (static) | reject:NoPlane{layer:1;reasons:SCALING} | - | - | - | - | not measured | not measured |
| engine validate | reject:NoPlane{layer:1;reasons:SCALING} | - | none | - | - | 5.7 us observed (rpi4, 2026-12-08) | 6.6 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:89 1:686 | - | - | test 53.2 us observed (rpi4, 2026-12-08) (single sample) | apply 180.3 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 29 `combo-unsupported-format-HWLX`

layers=2 alpha0=- class=`not-compared(liftoff-skipped)` skipped=`buffer-14-not-made`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| libliftoff | skipped:unsupported-format | - | - | - | - | not measured | not measured |

### Frame 30 `zpos-distinct-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:89 1:125 2:136 | - | - | 107.9 us observed (rpi4, 2026-12-08) | 123.0 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 2:136 | - | - | 89.3 us observed (rpi4, 2026-12-08) | 102.6 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 3/3 | 0:89 1:290 2:686 | - | - | test 53.9 us observed (rpi4, 2026-12-08) (single sample) | apply 993.4 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 31 `zpos-inverted-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:136 1:125 2:89 | - | - | 87.2 us observed (rpi4, 2026-12-08) | 94.9 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:136 1:125 2:89 | - | - | 88.9 us observed (rpi4, 2026-12-08) | 100.1 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 3/3 | 0:686 1:290 2:89 | - | - | test 54.0 us observed (rpi4, 2026-12-08) (single sample) | apply 988.2 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 32 `zpos-sparse-3`

layers=3 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 3/3 | 0:89 1:125 2:136 | - | - | 106.7 us observed (rpi4, 2026-12-08) | 120.6 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 2:136 | - | - | 88.9 us observed (rpi4, 2026-12-08) | 98.9 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 3/3 | 0:89 1:290 2:686 | - | - | test 54.1 us observed (rpi4, 2026-12-08) (single sample) | apply 1.014 ms observed (rpi4, 2026-12-08) (single sample) |

### Frame 33 `zpos-bg-on-top-2`

layers=2 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 2/2 | 0:125 1:89 | - | - | 80.7 us observed (rpi4, 2026-12-08) | 88.2 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:125 1:89 | - | - | 82.6 us observed (rpi4, 2026-12-08) | 94.1 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 2/2 | 0:686 1:89 | - | - | test 51.1 us observed (rpi4, 2026-12-08) (single sample) | apply 192.2 us observed (rpi4, 2026-12-08) (single sample) |

### Frame 34 `combo-16-layers-beyond-planes`

layers=16 alpha0=- class=`same-split`

| planner | verdict | placed | assignment (layer:plane) | composed | refusals | median | p99 |
|---|---|---|---|---|---|---|---|
| advise | accept | 16/16 | 0:89 1:125 2:136 3:147 4:158 5:169 6:180 7:191 8:202 9:213 10:224 11:235 12:246 13:257 14:268 15:686 | - | - | 163.9 us observed (rpi4, 2026-12-08) | 196.6 us observed (rpi4, 2026-12-08) |
| engine plan (static) | accept | - | - | - | - | not measured | not measured |
| engine validate | accept | - | 0:89 1:125 2:136 3:147 4:158 5:169 6:180 7:191 8:202 9:213 10:224 11:235 12:246 13:257 14:268 15:686 | - | - | 174.1 us observed (rpi4, 2026-12-08) | 193.6 us observed (rpi4, 2026-12-08) |
| libliftoff | accept | 16/16 | 0:89 1:147 2:158 3:169 4:180 5:191 6:202 7:213 8:224 9:235 10:246 11:257 12:268 13:279 14:290 15:686 | - | - | test 104.0 us observed (rpi4, 2026-12-08) (single sample) | apply 9491.481 ms observed (rpi4, 2026-12-08) (single sample) |

### Summary

| class | frames |
|---|---|
| liftoff-more-planes | 4 |
| not-compared(liftoff-skipped) | 1 |
| same-split | 30 |
| total | 35 |

