# libliftoff cross-check of the `premul` frame variant with `liftoff-modeset on`: STM32MP257F-DK (ST LTDC), 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page runs the libliftoff cross-check on the STM32MP257F-DK with a copy of `tools/liftoff-crosscheck/frames/board/stm32mp257f-dk.xcheck` in which **every layer has `blend=premul`**, with `liftoff-modeset on`.
It follows the procedure of [`liftoff-board-stm32mp257f-dk-2026-12-15.md`](liftoff-board-stm32mp257f-dk-2026-12-15.md) (cited below as "the modeset page"; it is not edited here): same board, same kernel, same build steps, `scripts/liftoff-board-run.sh` inside one `scripts/display-guard.sh` stop and restore of Weston.
The modeset page found that libliftoff placed no `opaque` or `coverage` layer, because LTDC has no `pixel blend mode` property and libliftoff only skips a missing property for value 0 (`premul`). With that mask, libliftoff placed at most 1 layer, and its multi-plane `TEST_ONLY` answers on LTDC were "not settled". This run lifts the mask.

Two runner runs were made, `TEST_ONLY` only, `--iterations 100`:
(1) `premul`, the copy written by `scripts/liftoff-frame-variant.sh --blend premul --modeset`;
(2) `premul+comp`, the copy written by `scripts/liftoff-frame-variant.sh --blend premul --modeset --comp` (adds `liftoff-composition-layer on`).
Both copies are kept in the raw directory.

**`scripts/liftoff-board-run.sh` printed `restore: ok` and `run: ok` on both runs** (§3), and the `display-guard.sh` restore printed `restore exit 0` with all three Weston units `restored ... active`; the CRTC was active again afterwards (debugfs `crtc[41] ... active=1`).
Only `TEST_ONLY` requests were sent, and nothing was committed to the display by the two programs.

**The main result: libliftoff places more than one layer on LTDC, and the kernel accepted every such `TEST_ONLY` request.** In the `premul` run libliftoff answered 34 of 35 frames `accept` (frame 29 `skipped:unsupported-format`, as before). It placed 3 layers on 9 frames (12-16, 30-32, 34), 2 layers on 20 frames and 1 layer on 5 frames (10, 17, 23, 24, 28); no asked frame placed 0 (the modeset page: 32 frames placed 0). Classes: `same-split=28`, `liftoff-more-planes=6`, `not-compared(liftoff-skipped)=1`; `advise-more-planes` fell from 34 to 0.
`premul+comp`: `same-split=30`, `advise-more-planes=3`, `liftoff-more-planes=1`, `not-compared(liftoff-skipped)=1`; the composition layer is on plane 34 on 8 frames (13-16, 23, 24, 28, 34).
No libliftoff `reject` and no `skipped:crtc-inactive` in either run.
Both runs match, frame by frame, the read-from-source prediction written for this run before it (§5).

The result describes one device, one kernel and one boot. **It is portability evidence outside milestones M1-M3. It is never claimed for M1, M2 or M3, and no hardware milestone is claimed.** It makes no picture claim: the screen was not captured or looked at, and every request was `TEST_ONLY`.
The variant's verdicts are not comparable one to one with the committed frame file's: every layer is `premul`, so the Rust-side blend answers change too (frames 19 and 21, §4).

Raw files are in `liftoff-board-stm32mp257f-dk-premul-2026-12-15/`:
- `premul/`, `premul-comp/`: the runner's fetched files `result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt`, `summary.txt`;
- `premul-script-stdout.txt`, `premul-comp-script-stdout.txt` (everything the runner printed on stdout) and the two `*-script-stderr.txt` (empty: on this run the four `tar ... time stamp ... in the future` lines went to the runner's `header.txt`);
- `stm32mp257f-dk-premul-modeset.xcheck` and `stm32mp257f-dk-premul-modeset-comp.xcheck`, the two frame-file copies;
- `display-stop.txt`, `display-restore.txt`, `conditions.sh` (the modeset page's read-only script, unchanged), `conditions-before.txt`, `conditions-after.txt`, `binaries.sha256.txt`;
- `compare-modeset-vs-premul.md` (modeset page `modeset` against `premul`), `compare-modeset-comp-vs-premul-comp.md` (modeset page `modeset+comp` against `premul+comp`), `compare-premul-vs-premul-comp.md`, the output of `scripts/liftoff-real-compare.py`.

All fetched files went through the runner's own `scripts/redact-board-log.sh` pass; `scripts/check-no-board-secrets.sh` was run over the page and the raw directory afterwards (§8).

## 1. Versions and setup (observed (stm32mp257f-dk, 2026-12-15) unless tagged)

| Item | Value |
| --- | --- |
| Board | STM32MP257F-DK, OpenSTLinux Starter Package (st-image-weston) on the microSD, as leased |
| Kernel | `6.6.129` (`uname -r`), the kernel of the modeset page |
| DRM driver | `stm` 1.0.0 on `/dev/dri/card0` (`driver.err`) |
| Display | `card0-HDMI-A-1` connected, first mode `1920x1080`; `enabled=disabled` while Weston was stopped, `enabled` again after the restore (sysfs) |
| libdrm in the driver | `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver |
| libliftoff | pin `c4226a7` (commit `c4226a79b7a5`) |
| Driver build | `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64; clang 18.1.3 (1ubuntu1), GNU ld 2.44 from `binutils-aarch64-linux-gnu` (bootstrapped into the dependency cache), Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19` |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static |
| Binary hashes | `binaries.sha256.txt`: `driver_real` `1a6a7fdb91bb...`, `liftoff-crosscheck` `556d4a3e4d50...`: **byte-identical to the binaries of the modeset page** (same hashes there) |
| Repository commit | `01f49aaec36c` (both binaries were built from it; the files they are built from did not change since the modeset page's `cd0ec411a73d`, as the identical hashes show) |
| Frame file | the copies of `tools/liftoff-crosscheck/frames/board/stm32mp257f-dk.xcheck` (35 frames, `output=41`): every `layer` line `blend=premul` (91 layers: 85 `opaque`, 1 `coverage` and 5 `premul` in the committed file), plus `liftoff-modeset on` (and `liftoff-composition-layer on`); frames and topology unchanged |
| Runner options | `BOARD_SSH` given as `-o User=<user> <host>` from the lease environment (the lease login has full rights, so no `BOARD_SUDO`), `--device /dev/dri/card0`, `--iterations 100`, `--display-unit display-manager` |
| Blend enum in the driver | `pixel blend mode values kernel defaults: opaque=2 premul=0 coverage=1` (`driver.err`): no plane has the property, as on the modeset page |
| `real` header | `profile=Generic`, `scaling=34=up:0xffffffff/down:0x10000,42=up:0xffffffff/down:0x10000,49=none`; `device-outputs: 41`; `device-planes: 34,42,49` (the same as the modeset page) |
| Board clock | 2026-12-11 19:36Z when the host read 2026-12-15 07:55Z: about three and a half days behind, so the `date:` lines of `result.txt` read 2026-12-11 |
| Boot | uptime 1809 s at the start: a later boot than the modeset page's (that page read 539 s at a board clock about 70 minutes earlier). The board was not rebooted by this task |
| Timing conditions | 2 cores; cpufreq governor `schedutil`, not pinned, 1.2 GHz at the read; load average 0.00 0.05 0.07 before the runs and 0.29 0.15 0.10 after. Weston stopped for the runs. Other board processes not listed (see §7) |
| Board reset / console | **not used.** The board answered over ssh all session |

## 2. Origin labels

| Data | Origin label |
| --- | --- |
| Frame shapes | **synthetic shape**, as in the 2026-12-13 page §2; blend rewritten to `premul` by the variant script |
| Assignments, verdicts, refusals and times in `result.txt` / `liftoff.out` | **observed (stm32mp257f-dk, 2026-12-15 host UTC; board clock 2026-12-11)** |
| Display state before and after, unit states, versions | **observed (stm32mp257f-dk, 2026-12-15)**, read only (systemd, sysfs, debugfs) |
| Prediction | **read from source** / **inferred**, from the prediction page of §5 (no board when it was written) |
| Modeset page figures | **comparison** (observed there, not claimed again here) |

## 3. Session, display state and verdict lines (2026-12-15)

**Display as found** (board clock 2026-12-11 19:36Z; observed, read only, `conditions-before.txt`): `display-manager`, `weston-graphical-session` and `seatd-weston` `active`; `card0-HDMI-A-1` `connected`, `enabled`, first mode `1920x1080`; no `liftoff-board.*` directory in `/tmp`; 663 dmesg lines.

**display-guard around the DRM-master runs.** `scripts/display-guard.sh` was copied to its own `mktemp -d` directory under `/tmp` on the board; `stop` ran before the first runner run and `restore` after the second. `display-stop.txt`:

```
detect exit 0     (display-manager, weston-graphical-session, seatd-weston)
DISPLAY-GUARD stopped display-manager.service
DISPLAY-GUARD stopped weston-graphical-session.service
DISPLAY-GUARD stopped seatd-weston.service
stop exit 0
(all three units inactive; no weston process; card0-HDMI-A-1 connected enabled=disabled)
```

`--display-unit display-manager` was passed to the runner as well; the guard had already stopped it, so each run printed `UNIT display-manager.service: inactive before the run` and stopped and started nothing.

**The runner's own output** (`premul-script-stdout.txt`; exit status 0; host 2026-12-15 07:55Z):

```
SESSION start=2026-12-15 07:55Z (host UTC) kernel=6.6.129 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
UNIT display-manager.service: inactive before the run
mode card0-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver stm, result in result.txt
classes: liftoff-more-planes=6 not-compared(liftoff-skipped)=1 same-split=28
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

`premul-comp-script-stdout.txt` (exit status 0; host 2026-12-15 07:55Z) is the same except its class line:

```
classes: advise-more-planes=3 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=30
```

The verdict lines, as printed by `scripts/liftoff-board-run.sh` (twice, once per run):

```
restore: ok
run: ok
```

**The guard's restore** (`display-restore.txt`, board clock 2026-12-11 19:37Z): `DISPLAY-GUARD restored seatd-weston.service active`, `DISPLAY-GUARD restored weston-graphical-session.service active`, `DISPLAY-GUARD restored display-manager.service active`, `restore exit 0`; `systemctl is-active` printed `active` three times; `card0-HDMI-A-1 connected`; 5 weston processes; neither `/tmp/guard.*` nor `/tmp/liftoff-board.*` left.
Read again 30 s later (`conditions-after.txt`): connector `enabled`, first mode `1920x1080`, debugfs `dri/0/state` `crtc[41]: crtc-0 enable=1 active=1`, 664 dmesg lines (663 before; the one new line is a network message, not from the display stack), no `liftoff-board` directory, same `/tmp` entries as before.
The board was not rebooted and no module was loaded. Nothing was installed on the board and no DRM, udev, seat or boot configuration was changed. Weston is back and the board is on its normal boot.

## 4. Summary (observed (stm32mp257f-dk, 2026-12-15))

| Class (`advise` against libliftoff) | modeset page `modeset` (comparison) | `premul` | modeset page `modeset+comp` (comparison) | `premul+comp` |
| --- | --- | --- | --- | --- |
| `same-split` | 0 | 28 | 0 | 30 |
| `liftoff-more-planes` | 0 | 6 | 0 | 1 |
| `advise-more-planes` | 34 | 0 | 34 | 3 |
| `not-compared(liftoff-skipped)` | 1 | 1 | 1 | 1 |

libliftoff column:

| Verdict / placement | `premul` | `premul+comp` |
| --- | --- | --- |
| `accept` | 34 | 34 |
| `skipped:unsupported-format` (frame 29) | 1 | 1 |
| `reject:*`, `skipped:crtc-inactive`, `skipped:no-mode`, `modeset-*` | 0 | 0 |
| frames with 3 layers placed | 9 (12-16, 30-32, 34) | 4 (12, 30-32) |
| frames with 2 layers placed | 20 | 25 |
| frames with 1 layer placed | 5 (10, 17, 23, 24, 28) | 2 (10, 17) |
| frames with 0 layers placed | 0 | 3 (23, 24, 28) |
| `comp=34` (composition layer on plane 34) | n/a | 8 (13-16, 23, 24, 28, 34) |
| planes enabled in the request: 3 / 2 / 1 | 9 / 20 / 5 | 9 / 20 / 5 (13-16 and 34: 2 layers + comp) |

**What the option did** (`driver.err` of both runs, observed): `TEST_ONLY modeset of CRTC 41 to connector 32 mode 1920x1080 (1920x1080)` on each of the 34 frames except 29, and no other line besides the device and blend-enum lines.

**Rust planners** (observed, both runs, 34 frames, frame 29 `buffer-14-not-made`): `advise` accepted 34 and placed every layer on 26 frames (the modeset page: 24). The engine accepted 26 and refused 8 (7 `NoPlane`, 1 `BackendRejected`; the modeset page: 24 and 10). The difference is frames 19 (`combo-argb-opaque`) and 21 (`combo-blend-coverage`): their second layer, `opaque` and `coverage` on the modeset page and refused with `BLEND`, is `premul` here and is placed on 42 by both `advise` and the engine. Every other Rust cell is the same as the modeset page's. The kernel refused only `combo-nv12-upscale-2x` (frame 28): 4 `EINVAL` for `advise` and 2 for the engine, as before.

## 5. Triage against the prediction

The prediction is `docs/liftoff-board-expect-stm32mp257-premul-source.md` (item `expect-dk-premul`, written read-from-source before this run; at the time of this run it was on its review branch and not yet on `main`, so it is cited by path, not linked). Its §4 (plain) and §5 (`--comp`) predict, per frame, the libliftoff verdict, the layer-to-plane map, the `advise` count and the class.

| Prediction row | Observed (stm32mp257f-dk, 2026-12-15) | Held? |
| --- | --- | --- |
| Plane order 34, 49, 42 (S1): 2-layer frames on 34 and 49, not 42 | frames 0-9, 11, 18-21, 25, 26, 33 on 34 and 49 | **yes** |
| 3 layers on 9 frames (12-16, 30-32, 34) | the same 9 | **yes** |
| 2 layers on 20 frames, 1 on 5 (10, 17, 23, 24, 28), none on 0 | the same | **yes** |
| Frame 22 (upscale): layer 1 on 42, not 49 (K1) | `0:34,1:42` | **yes** |
| Frame 23 (downscale): layer 1 composed (K1) | `0:34,1:-` | **yes** |
| Frame 24 (`rot90`): layer 1 composed (K1, K5) | `0:34,1:-` | **yes** |
| Frame 27 (NV12): layer 1 on 42 (K2) | `0:34,1:42` | **yes** |
| Frame 28 (NV12 upscale): layer 1 composed (K1, K2) | `0:34,1:-` | **yes** |
| Frame 31 (`zpos-inverted-3`): full-screen layer 0 on overlay 49 (K4) | `0:49,1:42,2:34` | **yes** |
| Frames 25, 26 (off-screen, partly off-screen) not refused (K3) | both `accept 2/2` | **yes** |
| Multi-plane requests accepted by the kernel (K4) | all 29 accepted | **yes** |
| `advise` 19 and 21 go from 1/2 to 2/2 (P5) | 2/2 on both | **yes** |
| Classes `same-split` 28, `liftoff-more-planes` 6 (13-16, 25, 34), skipped 1, `advise-more-planes` 0 | the same | **yes** |
| `--comp`: `comp=34` on 13-16, 34 (2 layers on 42 and 49) and 23, 24, 28 (0 placed) | the same | **yes** |
| `--comp` classes `same-split` 30, `advise-more-planes` 3 (23, 24, 28), `liftoff-more-planes` 1 (25), skipped 1 | the same | **yes** |
| "If it does not hold" rows (§6 there) | none applies | not triggered |

The prediction held on all 35 frames of both runs, in the libliftoff column (verdict, count and planes) and in the class column.
The per-frame count of refused candidate tests (the kernel `EINVAL`s inside libliftoff's search, S8 there) was not predicted and is not printed by `driver_real`, so it is not compared.

## 6. Per-frame results (observed (stm32mp257f-dk, 2026-12-15))

`placed` is `m/n`; planes are `layer:plane`, `-` = composed. The `advise` column is the same in both runs. Modeset page column: comparison.

| Frame | Modeset page `modeset` | `premul` libliftoff | `premul+comp` libliftoff | `advise` | Class `premul` / `premul+comp` |
| --- | --- | --- | --- | --- | --- |
| 0-5 `two-planes`, `rotate`, `move-*` | `accept 0/2` | `accept 2/2` 0:34,1:49 | the same, `comp=-` | 2/2 0:34,1:42 | `same-split` / `same-split` |
| 6 `a-over-b` | `accept 0/2` | `accept 2/2` 0:49,1:34 | the same | 2/2 0:42,1:34 | `same-split` / `same-split` |
| 7 `b-over-a` | `accept 0/2` | `accept 2/2` 0:34,1:49 | the same | 2/2 0:34,1:42 | `same-split` / `same-split` |
| 8 `alpha-plane` | `accept 0/2` | `accept 2/2` 0:49,1:34 | the same | 2/2 0:42,1:34 | `same-split` / `same-split` |
| 9 `alpha-pixel` | `accept 1/2` 0:34 | `accept 2/2` 0:49,1:34 | the same | 2/2 0:42,1:34 | `same-split` / `same-split` |
| 10 `combo-1-layer-full` | `accept 0/1` | `accept 1/1` 0:34 | the same | 1/1 0:34 | `same-split` / `same-split` |
| 11 `combo-2-layers` | `accept 0/2` | `accept 2/2` 0:34,1:49 | the same | 2/2 0:34,1:42 | `same-split` / `same-split` |
| 12 `combo-3-layers` | `accept 0/3` | `accept 3/3` 0:34,1:42,2:49 | the same | 3/3 0:34,1:42,2:49 | `same-split` / `same-split` |
| 13 `combo-4-layers` | `accept 0/4` | `accept 3/4` 1:34,2:42,3:49 | `accept 2/4` 2:42,3:49, `comp=34` | 2/4 2:42,3:49 (target 34) | `liftoff-more-planes` / `same-split` |
| 14 `combo-5-layers` | `accept 0/5` | `accept 3/5` 2:34,3:42,4:49 | `accept 2/5` 3:42,4:49, `comp=34` | 2/5 3:42,4:49 | `liftoff-more-planes` / `same-split` |
| 15 `combo-6-layers` | `accept 0/6` | `accept 3/6` 3:34,4:42,5:49 | `accept 2/6` 4:42,5:49, `comp=34` | 2/6 4:42,5:49 | `liftoff-more-planes` / `same-split` |
| 16 `combo-7-layers` | `accept 0/7` | `accept 3/7` 4:34,5:42,6:49 | `accept 2/7` 5:42,6:49, `comp=34` | 2/7 5:42,6:49 | `liftoff-more-planes` / `same-split` |
| 17 `combo-1-layer-partial` | `accept 0/1` | `accept 1/1` 0:34 | the same | 1/1 0:34 | `same-split` / `same-split` |
| 18 `combo-plane-alpha-50` | `accept 0/2` | `accept 2/2` 0:34,1:49 | the same | 2/2 0:34,1:42 | `same-split` / `same-split` |
| 19 `combo-argb-opaque` | `accept 0/2` | `accept 2/2` 0:34,1:49 | the same | 2/2 0:34,1:42 (modeset page 1/2, `BLEND`) | `same-split` / `same-split` |
| 20 `combo-blend-premultiplied` | `accept 1/2` 1:34 | `accept 2/2` 0:34,1:49 | the same | 2/2 0:34,1:42 | `same-split` / `same-split` |
| 21 `combo-blend-coverage` | `accept 0/2` | `accept 2/2` 0:34,1:49 | the same | 2/2 0:34,1:42 (modeset page 1/2, `BLEND`) | `same-split` / `same-split` |
| 22 `combo-upscale-2x` | `accept 0/2` | `accept 2/2` 0:34,1:42 | the same | 2/2 0:34,1:42 | `same-split` / `same-split` |
| 23 `combo-downscale-2x` | `accept 0/2` | `accept 1/2` 0:34 | `accept 0/2`, `comp=34` | 1/2 0:34 | `same-split` / `advise-more-planes` |
| 24 `combo-rotate-90` | `accept 0/2` | `accept 1/2` 0:34 | `accept 0/2`, `comp=34` | 1/2 0:34 | `same-split` / `advise-more-planes` |
| 25 `combo-off-screen` | `accept 0/2` | `accept 2/2` 0:34,1:49 | the same | 1/1 0:34 (off-screen layer dropped) | `liftoff-more-planes` / `liftoff-more-planes` |
| 26 `combo-partly-off-screen` | `accept 0/2` | `accept 2/2` 0:34,1:49 | the same | 2/2 0:34,1:42 | `same-split` / `same-split` |
| 27 `combo-nv12` | `accept 0/2` | `accept 2/2` 0:34,1:42 | the same | 2/2 0:34,1:42 | `same-split` / `same-split` |
| 28 `combo-nv12-upscale-2x` | `accept 0/2` | `accept 1/2` 0:34 | `accept 0/2`, `comp=34` | 1/2 0:34 (4 `EINVAL`) | `same-split` / `advise-more-planes` |
| 29 `combo-unsupported-format-HWLX` | `skipped:unsupported-format` | the same | the same | skipped | `not-compared(liftoff-skipped)` |
| 30 `zpos-distinct-3` | `accept 0/3` | `accept 3/3` 0:34,1:42,2:49 | the same | 3/3 0:34,1:42,2:49 | `same-split` / `same-split` |
| 31 `zpos-inverted-3` | `accept 0/3` | `accept 3/3` 0:49,1:42,2:34 | the same | 3/3 0:49,1:42,2:34 | `same-split` / `same-split` |
| 32 `zpos-sparse-3` | `accept 0/3` | `accept 3/3` 0:34,1:42,2:49 | the same | 3/3 0:34,1:42,2:49 | `same-split` / `same-split` |
| 33 `zpos-bg-on-top-2` | `accept 0/2` | `accept 2/2` 0:49,1:34 | the same | 2/2 0:42,1:34 | `same-split` / `same-split` |
| 34 `combo-4-layers-beyond-planes` | `accept 0/4` | `accept 3/4` 1:34,2:42,3:49 | `accept 2/4` 2:42,3:49, `comp=34` | 2/4 2:42,3:49 | `liftoff-more-planes` / `same-split` |

Where libliftoff and `advise` place the same number of layers, they agree on plane 34 and differ on the overlay used by a 2-layer frame: libliftoff takes 49, `advise` takes 42 (the prediction's S1 plane order). `same-split` compares counts only, so the classes do not show this.
On frames 13-16 and 34, `advise` keeps plane 34 as its composition target and places 2 layers, while plain libliftoff places 3 and composes only the bottom layer(s): the `liftoff-more-planes` rows. With the composition layer on, libliftoff makes the same choice as `advise`.

`compare-modeset-vs-premul.md`: 34 `changed`, 1 `same` (frame 29). `compare-modeset-comp-vs-premul-comp.md`: 31 `changed`, 4 `same` (frames 23, 24, 28 stay `0/2` with the composition layer, and 29). `compare-premul-vs-premul-comp.md`: 27 `same`, 8 `changed` (13-16, 23, 24, 28, 34).

## 7. Timings (observed (stm32mp257f-dk, 2026-12-15); no speed claim)

Conditions: governor `schedutil` not pinned, 2 cores, Weston stopped, one boot, release builds, 100 iterations. Other board processes were not listed (the `ps` read in `conditions.sh` showed none, as on the modeset page, so that line is not reliable on this board).

| Figure (2026-12-15) | `premul` | `premul+comp` |
| --- | --- | --- |
| libliftoff `apply`, median over the 34 asked frames | 1801.3 µs (range 667.2-3507.1 µs; 1-layer frames lowest, 3-layer frames highest) | 3486.9 µs (range 1799.8-51013.5 µs; the highest are 13-16 and 34, rising with the layer count, 51.0 ms on frame 16) |
| libliftoff last `TEST_ONLY` alone, median over the 34 frames | 535.0 µs (range 524.5-590.3 µs) | 533.3 µs (range 449.9-582.1 µs) |
| `advise` per-frame medians | 437.6-2273.8 µs | 438.1-2282.5 µs |

`apply` includes the work libliftoff does around its `TEST_ONLY` attempts; with layers now placeable it makes more attempts than on the modeset page (2026-12-15 there: 51.4 µs median `modeset`), so the columns are not a like-for-like repeat of that page. A single `TEST_ONLY` costs about the same (535.0 µs here against 631.7 µs there, a different boot).
No figure is compared with another board and no speed advantage is claimed.

## 8. Checks run on this page (2026-12-15)

- `bash scripts/check-no-board-secrets.sh -- <this page> <raw directory files>`: `clean (files)`.
- `scripts/liftoff-report-lint.sh` over this page: exit 0.
- Nothing in these files is a board address, host name, serial number, user name, UART path or credential. Object ids such as `CRTC 41` and `connector 32` are kernel ids, not addresses.

## 9. What this run settles, and what it does not (2026-12-15)

**Settled** (observed (stm32mp257f-dk, 2026-12-15)):
1. **libliftoff's multi-plane `TEST_ONLY` answers on LTDC:** with the blend mask lifted, libliftoff asked 2-plane requests on 20 frames and 3-plane requests on 9, and the kernel accepted every one. This answers the "not settled" item of the modeset page §5.
2. **The modeset page's 0-placements were the blend encoding of the harness**, not a limit of libliftoff or LTDC: with every layer `premul`, no asked frame places 0 layers in the plain run.
3. **libliftoff's search on this board follows the order 34, 49, 42** for its candidates (2-layer frames use 34 and 49), and moves a scaled or NV12 layer to 42 (frames 22, 27), as read from source in the prediction.
4. **The kernel's scaling, YUV and rotation refusals reach libliftoff** as composed layers (frames 23, 24, 28), consistent with the Rust side's refusals on the same frames.
5. **With the composition layer, libliftoff and `advise` agree on the count on 30 of 34 asked frames.** The differences are frame 25 (libliftoff keeps the off-screen layer on a plane, `advise` drops it) and frames 23, 24, 28 (libliftoff composes both layers into plane 34; `advise` keeps layer 0 on 34 and composes layer 1).

**Not settled:**
- Which candidate tests the kernel refused inside libliftoff's search (the `EINVAL` count per frame): `driver_real` prints only the final assignment.
- Why plain libliftoff keeps the off-screen layer of frame 25 on a plane: the kernel accepts it (the driver has no position check, per the prediction's K3, read from source); whether that is wanted is a planner policy question.
- Anything about the committed frame file's blend values: this is a variant, and its verdicts are not those of the committed file.
- Any commit path: the post-`TEST_ONLY` failure paths of `ltdc_plane_update` (and the `rot90` defect of `stm32mp257-plane34-rotation-defect.md`) were not exercised.
- Any picture: none was captured or checked.

## 10. Method (2026-12-15)

1. Cross-built the driver and the harness (§1). Wrote the two frame-file copies with `scripts/liftoff-frame-variant.sh --blend premul --modeset` and `--blend premul --modeset --comp`.
2. `--dry-run` of the runner with the `premul` copy.
3. Read the board state (`conditions.sh`), `display-guard.sh stop`, then two runner runs in the order `premul`, `premul+comp`, then `display-guard.sh restore`, a debugfs read of the CRTC state and `conditions.sh` again.
4. `scripts/liftoff-real-compare.py` between the runs and against the modeset page's runs (the `compare-*.md` files).

## 11. Limits of this run (2026-12-15)

- One board, one kernel (`6.6.129`), one boot, synthetic frames rewritten to `premul`. `TEST_ONLY` only. This is portability evidence only; no M1, M2 or M3 claim is made.
- No picture was captured or checked, and none is claimed.
- The board clock was about three and a half days behind the host.
- The two runs share one display-guard stop, so they were made one after the other in the same Weston-off state; their order was fixed (`premul`, `premul+comp`).
- The plain committed-file run was not repeated here; the modeset page's runs are used for comparison.
