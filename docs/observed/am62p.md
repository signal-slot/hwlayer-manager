# Verdin AM62P: observed (M3 board run, 2026-11-30)

What was observed on one Toradex Verdin AM62P by the first M3 board run, and nothing else. Every row cites [`docs/m3-am62p-report.md`](../m3-am62p-report.md) and the date of the run. A row the run did not measure says `not observed` and why. A source reading or an SoW statement is not carried over here; the matrix [`am62p-imx95-matrix.md`](../am62p-imx95-matrix.md) holds those, tagged as source.

Tags: **observed (2026-11-30)** is a value read on the board in the session of 2026-11-30 JST (the board's clock is UTC: 2026-11-29T21:16Z to 21:43Z). **observed (2026-12-03)** is a read-only recheck of that date (Torizon up). **inferred** is a conclusion drawn from observed rows, not itself measured. **observed (2026-12-14)** is a value read from Linux `tidss` on `/dev/dri/card0` in the later Linux capability session, cited to [`docs/am62p-tidss-capabilities-2026-12-14.md`](../am62p-tidss-capabilities-2026-12-14.md) (the page) and its section; it is not an R5F row and **nothing in it counts toward M3**. **not observed** is a gap.

How it was run (report §Run, §Firmware image, observed 2026-11-30): the board test `tests/board/am62p_r5f` was built as a Zephyr image for the MCU R5F, installed through remoteproc (`remoteproc0`, core `79000000.r5f`), started from Torizon with I2C1 unbound, and its console was read from the remoteproc trace buffer over ssh. The same image ran twice (a second stop fails on this BSP, so each run needed a reboot). The serial console was not used. The photographs are of the second run.

Result (report §Console (trace buffer), observed 2026-11-30): `RESULT PASS (8 scenes, vsyncs 14156)` in both runs; the eight photographs pass `camera-check` (report §Photographs and camera-check, observed 2026-11-30); the board was put back on Torizon (report §Restore and Torizon confirmation, observed 2026-11-30, rechecked 2026-12-03).

## Session

| Item | Value | Tag | Report |
|---|---|---|---|
| Date of the run | 2026-11-30 JST; board clock 2026-11-29T21:16Z to 21:43Z | observed (2026-11-30) | §Date |
| Board | Toradex Verdin AM62P WB on Dahlia Board; compatible `toradex,verdin-am62p-wifi-dahlia`, `ti,am62p5`. Module and carrier revisions, silicon revision: not read | observed (2026-11-30) | §Board |
| BSP | Torizon OS 7.6.1+build.38 (scarthgap), variant Docker; OSTree deployment `7.6.1+build.38-tcbuilder.20260708041001` | observed (2026-11-30) | §BSP |
| Kernel | `6.6.138-7.6.1`, `#1-Torizon SMP PREEMPT Fri May  8 07:27:41 UTC 2026` | observed (2026-11-30) | §Kernel |
| Panel | 7 inch capacitive-touch DSI display (overlay `verdin-am62p_panel-cap-touch-7inch-dsi_overlay.dtbo`, panel node `panel-rvt70hslnwca0`, driver `panel-lvds`), SN65DSI83 DSI-to-LVDS bridge at I2C address 0x2c on `20010000.i2c`; connector `LVDS-1`, mode 1024x600, 59 Hz class (pixel clock 51200 kHz, totals 1349 x 645) | observed (2026-11-30) | §Panel |
| Display route | `dss@30220000` (`ti,am62p52-dss`) okay with one output port; `dss@30200000` (`ti,am62p51-dss`) disabled; the output is the second video port (hardware index 1), `TIMING_H` 0x09f09f04, `TIMING_V` 0x01700c09 | observed (2026-11-30) | §Panel |
| Firmware image | `zephyr.elf`, 1308480 bytes, Zephyr v4.5.0 banner, built with `-DTEST_HOLD_MS=30000`; loaded through `firmware_class` from a directory under `/tmp`; resource table has one `trace` entry at 0x9b910000, length 0x10000 | observed (2026-11-30) | §Firmware image |
| Console | remoteproc `trace0` over ssh; second run's buffer whole; first run's byte-identical | observed (2026-11-30) | §Console (trace buffer) |
| Torizon after the run | `TORIZON UP`, `SYSTEMD running`, `remoteproc0` offline | observed (2026-11-30); rechecked observed (2026-12-03) | §Restore and Torizon confirmation |

## Boot chain and memory

| Item | AM62P | Tag | Report |
|---|---|---|---|
| R5F instances | One remoteproc (`79000000.r5f`, `remoteproc0`); the other R5F cluster (`r5fss@78000000`) fails to probe in this BSP (`mbox_request_channel failed`) | observed (2026-11-30) | §State before anything was changed |
| Carve-outs | `memory@9b800000` 1 MiB and `memory@9b900000` 15 MiB; the ELF's load segments (ATCM, resource table, 64 KiB RAM console, 0x9ba00000 to 0x9c2b8180) lie in them | observed (2026-11-30) | §State before anything was changed, §Firmware image |
| U-Boot | `m4boot` empty; the R5F was offline after boot; `bootcmd` looks for bare-metal images on the eMMC first and falls back to the Torizon flow (read-only `fw_printenv`) | observed (2026-11-30) | §State before anything was changed |
| Start and stop | `echo start` to `state`: `remote processor 79000000.r5f is now up`. The image has no mailbox shutdown handler: `echo stop` waited under 10 s, then stopped the core with `k3_r5_rproc_stop: timeout waiting for rproc completion event`. A second stop fails on this BSP, so each run needs a reboot | observed (2026-11-30) | §Run, §Fixes and repeat runs |
| I2C1 unbind | Unbinding `20010000.i2c` logged a kernel `WARNING` in `_regulator_put` in both runs. After a rebind the touch controller returned but the bridge did not (`sn65dsi83 ... failed to attach DSI host: -16`); only a reboot restored Linux's display | observed (2026-11-30) | §Run, §Fixes and repeat runs |
| Linux's display before the run | CRTC active with one plane (`plane-0`, XR24 1024x600, an `fbcon` framebuffer); `fbcon=map:3` | observed (2026-11-30) | §State before anything was changed |

## Two planes and their formats

| Item | AM62P | Tag | Report |
|---|---|---|---|
| Planes used at once | Two hardware planes in scenes 2 to 4: the application plane on the full pipeline (`vid`, `VID0`) on overlay layer 0, the safety plane on the lite pipeline (`vidl1`, `VID1`) on overlay layer 1, both on the second overlay (`OVR1`) | observed (2026-11-30) | §Two-plane composition |
| Formats | Application RGB565, whole panel (1280x800 test buffers); safety ARGB8888 with the premultiplied bit (28) set | observed (2026-11-30) | §Two-plane composition |
| Composition | Photographs show the application colour everywhere except in the safety plane's rectangle, which is red: the safety plane is on top and its transparent pixels show the application plane. Scene 5, application plane off: black around the rectangle (`OVR1 DEFAULT_COLOR` 0x00000000) | observed (2026-11-30) | §Two-plane composition, §Photographs and camera-check |
| Register dumps in each hold | Application plane enable and overlay layer set from scene 2, cleared in scene 5; the safety plane's address alternates between the driver's two buffers at each flip; the application plane's addresses are the test buffers' addresses, so the addresses the R5F sees are the ones the DSS reads | observed (2026-11-30) | §Two-plane composition |
| Z-order | Safety plane above application plane in every composed scene. Whether the order can be changed: not observed (the test never tried) | observed (2026-11-30); rest not observed (Linux: observed 2026-12-14, page §6) | §Two-plane composition |
| Scaling, rotation, other formats | not observed (the scenes use full-output planes, normal orientation, two formats). Linux `tidss` answered on 2026-12-14: 29 formats, no rotation, scaling by `TEST_ONLY` (section "Linux `tidss` capabilities", page §4, §8) | not observed (R5F, 2026-11-30); observed (2026-12-14) for Linux | §Not done, not measured |
| Panel colours | With exposure locked, red, green, blue and black fills shown from Linux measured (230, 5, 2), (125, 231, 3), (4, 60, 232), (3, 3, 1); the EXPECT files use these. The camera views the panel obliquely and the corners were pinned by eye, so panel-fraction expectations fail on scenes 2 to 8 | observed (2026-11-30) | §Photographs and camera-check |

## Latch (GO bit): commits against latched

Commits and latched are the R5F driver's counters as the firmware printed them (report §Console (trace buffer), observed 2026-11-30):

| Scene | Name | Status | Commits | Latched | Released | GO bit in the hold |
|---|---|---|---|---|---|---|
| 1 | safety-only | 0 | 1 | 1 | 0 | clear |
| 2 | app-under-safety | 0 | 4 | 4 | 1 | clear |
| 3 | app-replaced | 0 | 5 | 5 | 1 | clear |
| 4 | safety-flipped | 0 | 6 | 6 | 1 | clear |
| 5 | app-off | 0 | 7 | 7 | 1 | clear |
| 6 | refused-no-safety | -16 | 7 | 7 | 0 | clear |
| 7 | refused-blank | -16 | 7 | 7 | 0 | clear |
| 8 | refused-foreign-safety | -16 | 7 | 7 | 0 | clear |

All rows observed (2026-11-30), report §Commits vs latched (GO bit), §Releases.

| Item | AM62P | Tag | Report |
|---|---|---|---|
| Latched against commits | Equal in every scene; scene 2, three commits in one frame (buffer, enable, flip), latched all three. The commit count did not move during a hold | observed (2026-11-30) | §Commits vs latched (GO bit) |
| GO bit | `DISPC_VP_CONTROL` of the second video port read 0x00000341 (GO, bit 5, clear; enable set) in every dump, about 3 s after each `SCENE` line and after `RESULT`. Conclusion: no commit was still waiting in those holds (inferred from the observed registers) | observed (2026-11-30); conclusion inferred | §Commits vs latched (GO bit) |
| GO bit right after a write or at a VSYNC | not observed (the dumps were taken seconds later); how long GO stays set is unknown | not observed | §Not done, not measured |
| Commit-to-latch latency | not observed | not observed | §Not done, not measured |
| VSYNCs | The firmware counted 14156 by `RESULT` in both runs, over eight holds of 30 s plus the latch waits: about 59 per second, as the mode says (51200 kHz / (1349 x 645) = 58.8 Hz) | observed (2026-11-30) | §Commits vs latched (GO bit) |
| IRQ status (SYNC_LOST, FIFO underflow) | `DISPC_VP_IRQSTATUS` and both `DISPC_VID_IRQSTATUS` read 0 in every dump; the kernel log has no `sync lost` and no `underflow` line. This is weak evidence: Linux's `tidss` handler acknowledges the same registers (its interrupt count rose from 629 to 3699 in the second run). The firmware's own counters are not printed: SYNC_LOST and underflow counts from the R5F side not observed | observed (2026-11-30) for the zero reads; counts not observed | §Commits vs latched (GO bit) |

## Releases and refusals

| Item | AM62P | Tag | Report |
|---|---|---|---|
| Releases | One per superseded buffer: 0, 1, 1, 1, 1, 0, 0, 0 in scenes 1 to 8, equal to the expected counts; none missing, none extra. The firmware prints counts, not buffer ids; which buffer was given back is what the scene sequence implies (inferred) | observed (2026-11-30); buffer identity inferred | §Releases |
| Refusals | Scenes 6 (application layer alone), 7 (no layer) and 8 (an ARGB8888 buffer that is not the driver's own) each returned -16 (`CE_ERR_BACKEND_REJECTED`), left the commit count at 7, wrote no register of the dump, and left the panel as in scene 5 (`camera-check --compare` says `same` for all three regions, largest distance 0.2, threshold 30) | observed (2026-11-30) | §Refused scenes |
| Fixes | None: no file of `tests/board/am62p_r5f` or `backends/twoplane` was changed after the run | observed (2026-11-30) | §Fixes and repeat runs |

## Photographs and camera-check

Second run, camera-check verdicts (report §Photographs and camera-check, observed 2026-11-30; recomputed from the committed files on 2026-12-03, same verdicts): scenes 1 to 8 `PASS`; scenes 6, 7 and 8 compared with scene 5 `same`. The first run's photographs were blown out by automatic exposure and judge nothing. `scripts/scenario-expect.py` was not used (it judges Linux KMS logs).

## Linux `tidss` capabilities (observed 2026-12-14)

Added after the 2026-11-30 run. Source: [`docs/am62p-tidss-capabilities-2026-12-14.md`](../am62p-tidss-capabilities-2026-12-14.md), Verdin AM62P on Torizon (same kernel `6.6.138-7.6.1`), A53 Linux, `/dev/dri/card0`. The old `not observed` rows above stay as written for the 2026-11-30 run; this section answers them for Linux. Nothing here counts toward M3.

| Item | AM62P | Tag | Page |
|---|---|---|---|
| Planes | 2 in total: plane 31 Primary, plane 41 Overlay; no cursor plane; one CRTC, one connector `LVDS-1` 1024x600 | observed (2026-12-14) | §3 |
| Plane to CRTC | both planes `possible_crtcs 0b1` (the one CRTC); primary may be smaller than the CRTC; partly off-screen overlays accepted. A second CRTC: not observed | observed (2026-12-14); rest not observed | §5, §10 |
| Formats | the same 29 formats on both planes (ARGB/XRGB/ABGR/XBGR/RGBA/RGBX/BGRA/BGRX in 4444, 1555, 8888, 2101010 forms, RGB565/BGR565, RGB888/BGR888, YUYV, UYVY, NV12) | observed (2026-12-14) | §4 |
| Modifiers | linear only; all 58 pairs pass `ADDFB2` and `TEST_ONLY`; AFBC refused at `ADDFB2` | observed (2026-12-14) | §4 |
| zpos | mutable 0..1 on both planes (2 refused); swapped and equal values accepted by `TEST_ONLY`; overlay at zpos 1 shown above the primary. Swapped order on screen: not observed | observed (2026-12-14); rest not observed | §6, §9, §10 |
| Alpha and blend | `alpha` 0..65535 on both planes, 50 % on the overlay seen as a mix by the camera; `pixel blend mode` Pre-multiplied and Coverage, no None, both accepted by `TEST_ONLY`. Coverage on screen: not observed | observed (2026-12-14); rest not observed | §7, §9.2, §10 |
| Scaling | primary 31 refuses every scale; overlay 41 accepted up to 16x upscale and 64x downscale with decimation (`TEST_ONLY` only); framebuffers below 8x8 refused. No scaled picture | observed (2026-12-14), `TEST_ONLY` | §8, §10 |
| Rotation | no `rotation` property on either plane | observed (2026-12-14) | §4 |
| Two planes on screen | opaque XR24 primary plus AR24 overlay, overlay above: camera-check and log `PASS`; with overlay alpha 50 %: `PASS` | observed (2026-12-14) | §9 |
| Display client and restore | `slint-fx-demo` container holds the display, Weston inactive; Torizon up before and after (`am62p-torizon-check.sh`) | observed (2026-12-14) | §2 |
| Still not observed | second CRTC or DSS instance, leases, commit-to-flip latency, vblank timing, underflow, `drm.debug`, GO bit under Linux | not observed | §10 |

## Not observed

All from report §Not done, not measured, or never touched by the run:

- Linux's own atomic commits on the AM62P DSS (the tidss side of GO and latching), plane to CRTC binding, Linux z-order and scaling limits, DSS clocks and power domains. Update: Linux plane list, binding, zpos, scaling limits and two-plane commits were observed on 2026-12-14 (see the section above); the GO and latching side and DSS clocks and power remain not observed.
- Lease and Weston use on the AM62P (section 3 of the matrix).
- Safety flip and producer failure under real concurrency of the R5F and Linux (M3-03); Linux and R5F drawing at the same time.
- TI system firmware (TISCI) resource ownership and interrupt ownership; cache and DMA visibility.
- The serial console; the default 5000 ms hold (built, not run; not measured); `scripts/am62p-r5f-run.sh`, `am62p-dss-regdump.sh` and `check-am62p-fw-elf.sh` on the board (merged after the session).
- Module, carrier and silicon revision.
