# libliftoff cross-check with the fixed harness and `liftoff-modeset on`: STM32MP257F-DK (ST LTDC), 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page reruns the 2026-12-13 cross-check of [`liftoff-board-stm32mp257f-dk-2026-12-13.md`](liftoff-board-stm32mp257f-dk-2026-12-13.md) (cited below as "the 2026-12-13 page"; it is not edited here) on the same STM32MP257F-DK, the same kernel and the same frame file, with the fixed harness and the new `liftoff-modeset on` directive of `driver_real` (`tools/liftoff-crosscheck/c/real/PROTOCOL-real.md`, "Modeset opt-in").
The display path is LTDC to DSI to an ADV7535 HDMI bridge (connector `HDMI-A-1`).
On 2026-12-13 libliftoff was skipped on 34 of 35 frames for `crtc-inactive` and on 1 for `unsupported-format`, because Weston had to be stopped and the CRTC then had no mode.

Three runner runs were made through `scripts/liftoff-board-run.sh`, `TEST_ONLY` only, `--iterations 100`, inside one `scripts/display-guard.sh` stop and restore of Weston:
(1) `plain`, the frame file `tools/liftoff-crosscheck/frames/board/stm32mp257f-dk.xcheck` unchanged, the fixed-harness baseline;
(2) `modeset`, a copy with `liftoff-modeset on`;
(3) `modeset+comp`, a copy with `liftoff-modeset on` and `liftoff-composition-layer on`.
The copies were written by `scripts/liftoff-frame-variant.sh` and are kept in the raw directory.
The runs are triaged against [`liftoff-board-expect-stm32mp257-modeset-source.md`](liftoff-board-expect-stm32mp257-modeset-source.md) (the modeset prediction, 2026-12-15) and [`liftoff-board-expect-stm32mp257-source.md`](liftoff-board-expect-stm32mp257-source.md) (the plane rules, 2026-12-13), both read from source before the run.

**`scripts/liftoff-board-run.sh` printed `restore: ok` and `run: ok` on all three runs** (§3), and the `display-guard.sh` restore printed `restore exit 0` with all three Weston units `restored ... active`.
Only `TEST_ONLY` requests were sent, and nothing was committed to the display by the two programs.

**The main result: with `liftoff-modeset on`, libliftoff answered 34 of 35 frames.** The `plain` run reproduces the 2026-12-13 libliftoff column (34 `skipped:crtc-inactive`, frame 29 `skipped:unsupported-format`, class `not-compared(liftoff-skipped)=35`). The `modeset` run has 34 `accept` and the same frame 29 skip, and no `skipped:crtc-inactive`. Classes: `advise-more-planes=34`, `not-compared(liftoff-skipped)=1`.
The kernel accepted libliftoff's `TEST_ONLY` request on every one of the 34 frames, including the 32 requests that place no layer on any plane (prediction R3 did not occur).
The modeset prediction held on all 35 frames of the libliftoff column and on the class column (§5).
`modeset+comp` gives the same verdicts and classes; the composition layer sits on plane 34 (§4).
The Rust-side columns (`advise`, engine, kernel refusals) are the same in all four runs, 2026-12-13 included.

The result describes one device, one kernel and one boot. **It is portability evidence outside milestones M1-M3. It is never claimed for M1, M2 or M3, and no hardware milestone is claimed.** It makes no picture claim: the screen was not captured or looked at, and every request was `TEST_ONLY`.

Raw files are in `liftoff-board-stm32mp257f-dk-2026-12-15/`:
- `plain/`, `modeset/`, `comp/` (the `modeset+comp` run): the runner's fetched files `result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt`, `summary.txt`;
- `plain-script-stdout.txt`, `modeset-script-stdout.txt`, `comp-script-stdout.txt` (everything the runner printed on stdout) and the three `*-script-stderr.txt` (only the four `tar ... time stamp ... in the future` lines each);
- `stm32mp257f-dk-modeset.xcheck` and `stm32mp257f-dk-modeset-comp.xcheck`, the two frame-file copies (the `plain` run used the committed file);
- `display-stop.txt`, `display-restore.txt`, `conditions.sh`, `conditions-before.txt`, `conditions-after.txt`, `binaries.sha256.txt`;
- `compare-1213-vs-plain.md`, `compare-1213-vs-modeset.md`, `compare-plain-vs-modeset.md`, `compare-modeset-vs-comp.md`, the output of `scripts/liftoff-real-compare.py`.

The runner prints its verdict lines on stdout only, so they are in the `*-script-stdout.txt` files.
The host shell's `setlocale` warning lines were removed from the three stderr files; nothing else was edited.
All fetched files went through the runner's own `scripts/redact-board-log.sh` pass; `scripts/check-no-board-secrets.sh` was run over the page and the raw directory afterwards (§8).

## 1. Versions and setup (observed (stm32mp257f-dk, 2026-12-15) unless tagged)

| Item | Value |
| --- | --- |
| Board | STM32MP257F-DK, OpenSTLinux Starter Package (st-image-weston) on the microSD, as leased |
| Kernel | `6.6.129` (`uname -r`), the kernel of the 2026-12-13 page and of the predictions |
| DRM driver | `stm` 1.0.0 on `/dev/dri/card0` (`driver.err`) |
| Display | `card0-HDMI-A-1` connected, first mode `1920x1080`; `enabled=disabled` while Weston was stopped, `enabled` again after the restore (sysfs) |
| libdrm in the driver | `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver |
| libliftoff | pin `c4226a7` (commit `c4226a79b7a5`) |
| Driver build | `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64. clang 18.1.3 (1ubuntu1), GNU ld 2.44 from `binutils-aarch64-linux-gnu` (no ld.lld on the build host), Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19`. `file`: ELF 64-bit aarch64, statically linked. Rebuilt for this run: the 2026-12-13 binary has no `liftoff-modeset` directive |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static |
| Binary hashes | `binaries.sha256.txt`: `driver_real` `1a6a7fdb91ba...`, `liftoff-crosscheck` `556d4a3e4d50...` (full hashes in the file) |
| Repository commit | `cd0ec411a73d` (both binaries were built from it) |
| Frame file | `tools/liftoff-crosscheck/frames/board/stm32mp257f-dk.xcheck`, 35 frames, `output=41`; the copies add `liftoff-modeset on` (and `liftoff-composition-layer on`) after the origin line and before the first `frame` |
| Runner options | `BOARD_SSH` from the lease (root login, so no `BOARD_SUDO`), `--device /dev/dri/card0`, `--iterations 100`, `--display-unit display-manager` |
| Blend enum in the driver | `pixel blend mode values kernel defaults: opaque=2 premul=0 coverage=1` (`driver.err`): no plane has the property, as on 2026-12-13 |
| `real` header | `profile=Generic`, `scaling=34=up:0xffffffff/down:0x10000,42=up:0xffffffff/down:0x10000,49=none` (the 2026-12-13 header read `scaling=up:0xffffffff/down:0x10000`; the frame file and harness have per-plane `scaling=` since); `device-outputs: 41`; `device-planes: 34,42,49` |
| Board clock | 2026-12-11 18:29Z when the host read 2026-12-15 06:35Z: four days behind, so the `date:` lines of `result.txt` read 2026-12-11 |
| Timing conditions | 2 cores; cpufreq governor `schedutil`, not pinned, 1.5 GHz at the read; load average 0.01 0.16 0.14 before the runs and 0.27 0.22 0.17 after; uptime 539 s at the start. Weston stopped for the runs. Other board processes not listed (see §7) |
| Board reset | **not used.** The board answered over ssh all session; the reset and console leases were not touched |

## 2. Origin labels

| Data | Origin label |
| --- | --- |
| Frame shapes | **synthetic shape**, as in the 2026-12-13 page §2 |
| Assignments, verdicts, refusals and times in `result.txt` / `liftoff.out` | **observed (stm32mp257f-dk, 2026-12-15 host UTC; board clock 2026-12-11)** |
| Display state before and after, unit states, versions | **observed (stm32mp257f-dk, 2026-12-15)**, read only (systemd, sysfs) |
| Predictions | **read from source** / **inferred**, from the two expectation pages (no board when they were written) |
| What the driver does with the option | **read from source** (`PROTOCOL-real.md`); its stderr lines are **observed** |

## 3. Session, display state and verdict lines (2026-12-15)

**Display as found** (board clock 2026-12-11 18:29Z; observed, read only): `display-manager`, `weston-graphical-session` and `seatd-weston` `active`; `card0-HDMI-A-1` `connected`, `enabled`, first mode `1920x1080`; no `liftoff-board.*` directory in `/tmp`; 639 dmesg lines.

**display-guard around the DRM-master runs.** `scripts/display-guard.sh` was copied to its own `mktemp -d` directory under `/tmp` on the board; `stop` ran before the first runner run and `restore` after the third. `display-stop.txt`:

```
detect exit 0     (display-manager, weston-graphical-session, seatd-weston)
DISPLAY-GUARD stopped display-manager.service
DISPLAY-GUARD stopped weston-graphical-session.service
DISPLAY-GUARD stopped seatd-weston.service
stop exit 0
(all three units inactive; no weston process; card0-HDMI-A-1 connected enabled=disabled)
```

`--display-unit display-manager` was passed to the runner as well; the guard had already stopped it, so each run printed `UNIT display-manager.service: inactive before the run` and stopped and started nothing.

**The runner's own output** (`*-script-stdout.txt`; exit status 0 on all three; host 2026-12-15 06:35Z to 06:36Z). The `plain` run:

```
SESSION start=2026-12-15 06:35Z (host UTC) kernel=6.6.129 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
UNIT display-manager.service: inactive before the run
mode card0-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver stm, result in result.txt
classes: not-compared(liftoff-skipped)=35
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

The `modeset` and `modeset+comp` runs differ only in the class line, `classes: advise-more-planes=34 not-compared(liftoff-skipped)=1`, and printed the same `STEP ... exit=0`, `restore: ok` and `run: ok`.
The verdict lines, as printed by `scripts/liftoff-board-run.sh` (three times):

```
restore: ok
run: ok
```

**The guard's restore** (`display-restore.txt`): `DISPLAY-GUARD restored seatd-weston.service active`, `DISPLAY-GUARD restored weston-graphical-session.service active`, `DISPLAY-GUARD restored display-manager.service active`, `restore exit 0`; `systemctl is-active` printed `active` three times; `card0-HDMI-A-1 connected`; 3 weston processes; neither `/tmp/guard.*` nor `/tmp/liftoff-board.*` left.
Read again 30 s later (`conditions-after.txt`): connector `enabled`, first mode `1920x1080`, 640 dmesg lines (639 before), no `liftoff-board` directory, same `/tmp` entries as before.
The board was not rebooted and no module was loaded. Nothing was installed on the board and no DRM, udev, seat or boot configuration was changed. Weston is back and the board is on its normal boot.

## 4. Summary (observed (stm32mp257f-dk, 2026-12-15))

| Class (`advise` against libliftoff) | `plain` | `modeset` | `modeset+comp` |
| --- | --- | --- | --- |
| `advise-more-planes` | 0 | 34 | 34 |
| `not-compared(liftoff-skipped)` | 35 | 1 | 1 |

libliftoff column, per run:

| Verdict | `plain` | `modeset` | `modeset+comp` |
| --- | --- | --- | --- |
| `accept` | 0 | 34 | 34 |
| `skipped:crtc-inactive` | 34 | 0 | 0 |
| `skipped:unsupported-format` (frame 29) | 1 | 1 | 1 |
| `reject:*` | 0 | 0 | 0 |
| `skipped:no-mode`, `modeset-property`, `modeset-blob-*` | 0 | 0 | 0 |

**What the option did** (`modeset/driver.err`, observed): the driver printed, for each of the 34 frames except 29, `TEST_ONLY modeset of CRTC 41 to connector 32 mode 1920x1080 (1920x1080)`. It used the one connector and its first mode. No other connector exists, so the caveat of the option (a connector moved away from an active CRTC) does not apply on this board.

**Placement** (`modeset/liftoff.out`): libliftoff placed nothing on 32 frames (`placed=0/n`, every layer composed). It placed 1 of 2 layers on two frames:
- frame 9 `alpha-pixel`: the AR24 `premul` layer 0 on plane 34;
- frame 20 `combo-blend-premultiplied`: the AR24 `premul` layer 1 on plane 34.

`modeset+comp` (`comp/liftoff.out`): the composition layer is on plane 34 on every asked frame (`comp=34`). Frames 9 and 20 place their `premul` layer on **plane 49**, not 34 (34 is taken) and not 42; why libliftoff picked 49 over 42 was not looked at. Every other frame places 0 (the 32 as before). The verdicts and classes are the same as `modeset` on all 35 frames (`compare-modeset-vs-comp.md`: 35 `same`).

**Rust planners** (observed, all four runs, 34 frames, frame 29 `buffer-14-not-made`): `advise` accepted 34 and placed every layer on 24 frames. The engine accepted 24 and refused 10. The kernel refused only `combo-nv12-upscale-2x` (frame 28): 4 `EINVAL` for `advise` and 2 for the engine. The `plain`, `modeset` and `modeset+comp` Rust columns are the same as the 2026-12-13 page's (`compare-1213-vs-plain.md`: 35 `same`).

**Change against 2026-12-13** (`compare-1213-vs-plain.md`, `compare-1213-vs-modeset.md`): `plain` is `same` on 35 of 35 frames. `modeset` is `newly-compared` on 34 frames and `same` on frame 29.

## 5. Triage against the predictions

**Modeset prediction** (`liftoff-board-expect-stm32mp257-modeset-source.md` §3, inferred): libliftoff 34 `accept`, 32 of them `placed=0/n`, frames 9 and 20 `placed=1/2` on plane 34; frame 29 `skipped:unsupported-format`; classes `advise-more-planes=34` and `not-compared(liftoff-skipped)=1`; no `skipped:crtc-inactive`.

| Prediction row | Observed (stm32mp257f-dk, 2026-12-15) | Held? |
| --- | --- | --- |
| 34 libliftoff `accept` (`modeset`) | 34 `accept` | **yes** |
| 32 frames `placed=0/n` | 32 frames `placed=0/n` | **yes** |
| Frame 9: AR24 `premul` layer on 34, `accept 1/2` | `accept placed=1/2 planes=0:34,1:-` | **yes** |
| Frame 20: AR24 `premul` layer on 34, `accept 1/2` | `accept placed=1/2 planes=0:-,1:34` | **yes** |
| Frame 29 `skipped:unsupported-format` | the same | **yes** |
| No `skipped:crtc-inactive` | none in `modeset` and `modeset+comp` | **yes** |
| Classes 34 / 1 | 34 / 1 | **yes** |
| R1 (preferred mode refused) / R2 (DSI or ADV hook refuses) | not seen: all 34 requests accepted at 1920x1080 | not triggered |
| R3 (a request with no plane refused, L9) | not seen: the 32 `placed=0/n` requests were accepted | not triggered |
| R5 (`MODE_ID` blob not accepted) | not seen: no `modeset-blob-*` skip | not triggered |
| "If it does not hold" rows | none applies | not triggered |

The prediction held for 35 of 35 frames in the libliftoff column and in the class column. Against the 2026-12-13 plane rules (`liftoff-board-expect-stm32mp257-source.md`): the Rust-side verdicts, the plane order 34, 42, 49 and the single kernel refusal on frame 28 are as before; `driver.err` shows the kernel blend numbering (`opaque=2 premul=0 coverage=1`) as predicted.
No item of that page's §7 surprise list occurred: no libliftoff placement of an `opaque` layer, no libliftoff `reject`, no plane count other than 3.

**What this run settles** (observed (stm32mp257f-dk, 2026-12-15)):
1. **Lead L-1 on a real device, libliftoff side:** with no `pixel blend mode` property on any plane, libliftoff placed no `opaque` or `coverage` layer, and placed the `premul` AR24 layer (value 0) on frames 9 and 20. This is the skip rule as read from source. It is an encoding effect of the harness, not evidence that libliftoff cannot use the LTDC planes. The planner comparison stays masked by it: a `premul` variant of the frame file would lift the mask (not done here).
2. **libliftoff's own `TEST_ONLY`** was answered by the kernel for the first time on this board: all planes disabled on 32 frames, one plane enabled on 2.
3. **The DSI host and the ADV7535 hooks accepted the connector's 1920x1080 mode** inside a libliftoff-made request.
4. **The `skipped:crtc-inactive` of 2026-12-13 was the harness gap L-e, not a kernel result.**

**Not settled:** a request that places layers on more than one plane was never asked of libliftoff (it places at most 1 layer), so libliftoff's multi-plane `TEST_ONLY` answers on LTDC are not observed. Scaled layers (frames 22, 23, 28) were not sent to a plane by libliftoff, because their `opaque` layers fail the blend rule first; the scaling rule of the kernel was answered only through the Rust planners, as on 2026-12-13.

## 6. Per-frame results (observed (stm32mp257f-dk, 2026-12-15))

Columns: libliftoff verdict and placement, in `plain` / `modeset` / `modeset+comp`; the `advise` and engine columns are the same in all runs. Frames not listed (0-8, 10-19, 21-28, 30-34) read `skipped:crtc-inactive` in `plain`, and `accept placed=0/n` in `modeset` and `modeset+comp` (n = the frame's layer count; `modeset+comp` adds `comp=34`). Full rows are in each run's `result.txt` and `liftoff.out`.

| Frame | `plain` | `modeset` | `modeset+comp` | `advise` | Class (`modeset`) |
| --- | --- | --- | --- | --- | --- |
| 9 `alpha-pixel` | `skipped:crtc-inactive` | `accept 1/2` (layer 0 on 34) | `accept 1/2` (layer 0 on 49) | `accept 2/2` | `advise-more-planes` |
| 20 `combo-blend-premultiplied` | `skipped:crtc-inactive` | `accept 1/2` (layer 1 on 34) | `accept 1/2` (layer 1 on 49) | `accept 2/2` | `advise-more-planes` |
| 29 `combo-unsupported-format-HWLX` | `skipped:unsupported-format` | the same | the same | skipped | `not-compared(liftoff-skipped)` |
| the other 32 asked frames | `skipped:crtc-inactive` | `accept 0/n` | `accept 0/n` | `accept` | `advise-more-planes` |

## 7. Timings (observed (stm32mp257f-dk, 2026-12-15); no speed claim)

Conditions: governor `schedutil` not pinned, 2 cores, Weston stopped, one boot, release builds, 100 iterations. Other board processes were not listed (the `ps` read in `conditions.sh` showed none, while `pgrep` after the restore found 3 `weston` processes, so that line is not reliable on this board).

| Figure (2026-12-15) | `modeset` | `modeset+comp` |
| --- | --- | --- |
| libliftoff `apply`, median over the 34 asked frames | 51.4 µs (range 37.4-1280.5 µs; the two frames that place a layer are the slowest) | 742.8 µs (range 706.5-2361.3 µs) |
| libliftoff last `TEST_ONLY` alone, median over the 34 frames | 631.7 µs (range 524.9-737.8 µs) | 529.3 µs (range 510.1-1877.3 µs) |

`apply` includes the work that libliftoff does around its `TEST_ONLY` attempts, and in `modeset+comp` it tries the composition layer too; the two runs ask different questions, so the columns are not a like-for-like repeat.
`advise` medians per frame: 436.8-2275.2 µs in `modeset` (median over frames 455.8 µs); engine `plan+validate` medians up to 899.5 µs. These are wall times around calls that include their `TEST_ONLY` checks; the Rust figures are of the same order in `plain` (`advise` 436.4-2262.7 µs), so the modeset option does not move them (2026-12-15).
`plain` has no libliftoff timing (skipped). The 2026-12-13 page's libliftoff times were also `not measured`.
No figure is compared with another board and no speed advantage is claimed.

## 8. Checks run on this page

- `scripts/check-no-board-secrets.sh` over this page and `liftoff-board-stm32mp257f-dk-2026-12-15/`: `clean (files)`. `scripts/redact-board-log.sh` over every raw file changes nothing.
- `scripts/liftoff-report-lint.sh` over this page: exit 0.
- Nothing in these files is a board address, host name, serial number, UART path or credential. Object ids such as `CRTC 41` and `connector 32` are kernel ids, not addresses.

## 9. Method (2026-12-15)

1. Cross-built the driver and the harness (§1). Wrote the two frame-file copies with `scripts/liftoff-frame-variant.sh --modeset` and `--modeset --comp`.
2. `--dry-run` of the runner for the three frame files.
3. Read the board state (`conditions.sh`), `display-guard.sh stop`, then three runner runs in the order `plain`, `modeset`, `modeset+comp`, then `display-guard.sh restore` and `conditions.sh` again.
4. `scripts/liftoff-real-compare.py` between the runs (the `compare-*.md` files).

## 10. Limits of this run (2026-12-15)

- One board, one kernel (`6.6.129`), one boot, synthetic frames. `TEST_ONLY` only: the post-`TEST_ONLY` failure paths of `ltdc_plane_update` were not exercised. This is portability evidence only; no M1, M2 or M3 claim is made.
- No picture was captured or checked, and none is claimed.
- The board clock was four days behind the host.
- libliftoff places at most 1 layer on this board with this frame set (§5), so the run does not compare plane placement between the two planners.
- The three runs share one display-guard stop, so they were made one after the other in the same Weston-off state; their order was fixed (`plain`, `modeset`, `modeset+comp`).
- Not measured: libliftoff timing on a `premul` frame set, scaling answers from libliftoff, and any run with Weston up.
