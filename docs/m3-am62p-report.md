# M3 AM62P report: the engine and the two-plane backend on the Verdin AM62P's MCU R5F

First board run of SoW §9 M3 (WP4): `tests/board/am62p_r5f` ([board-test-am62p-r5f.md](board-test-am62p-r5f.md)) on a Toradex Verdin AM62P, started from Torizon through remoteproc. The console is the remoteproc trace buffer; the serial console was not used.

**Result: `RESULT PASS (8 scenes, vsyncs 14156)` in two runs of the same image; the eight photographs of the second run pass `camera-check`; the board is back on Torizon.** Nothing in `tests/board/am62p_r5f` or `backends/twoplane` needed a fix.

This file was prepared again on 2026-12-03 for the current `main`. No new image was built and no new board run was made then: the machine of that turn had no showcase checkout, Zephyr workspace or Zephyr SDK, and the showcase cannot be fetched without credentials. Everything below is the session of 2026-11-30, except the lines marked 2026-12-03: the `camera-check` verdicts were computed again from the committed photographs, and Torizon was confirmed again over ssh.

Placeholders: `$AM62P_SSH_DEST` is the board's ssh destination. No address, host name or serial number is in this file.

## Date

Date: 2026-11-30 (JST). The board's clock is UTC: the session ran from 2026-11-29T21:16Z to 2026-11-29T21:43Z. Every time and count below was read in that window.

## Board

Board: Toradex Verdin AM62P WB on Dahlia Board (`/proc/device-tree/model`); compatible `toradex,verdin-am62p-wifi-dahlia`, `toradex,verdin-am62p-wifi`, `toradex,verdin-am62p`, `ti,am62p5`. Module and carrier revisions: not read (the serial number and the EEPROM were not read).

## BSP

BSP: Torizon OS 7.6.1+build.38 (scarthgap), `VERSION_ID` 7.6.1-build.38, variant Docker; the booted OSTree deployment's version is `7.6.1+build.38-tcbuilder.20260708041001`.

## Kernel

Kernel: `6.6.138-7.6.1`, `#1-Torizon SMP PREEMPT Fri May  8 07:27:41 UTC 2026`.

## Panel

Panel: 7 inch capacitive-touch DSI display, 1024x600. `scripts/am62p-board-info.sh` printed `edid name: none`, so the rest was read by hand:

| Item | Value | Read from |
| --- | --- | --- |
| Overlay | `verdin-am62p_panel-cap-touch-7inch-dsi_overlay.dtbo` (the only one) | `overlays.txt`, `/proc/device-tree/chosen/overlays` |
| Panel node and driver | `panel-rvt70hslnwca0`, driver `panel-lvds` | `/sys/bus/platform/drivers` |
| Bridge | SN65DSI83 (DSI to LVDS) at I2C address 0x2c on `20010000.i2c`; the touch controller `ili2132` is on the same bus | sysfs |
| Connector and mode | `LVDS-1`, connected; `"1024x600": 59 51200 1024 1184 1189 1349 600 612 622 645` | sysfs, `/sys/kernel/debug/dri/0/state` |
| DSS | `dss@30220000` (`ti,am62p52-dss`) okay, one output port (`port@1`); `dss@30200000` (`ti,am62p51-dss`) disabled | `/proc/device-tree` |
| DSS output | the second video port (hardware index 1): enabled, 1024x600, `TIMING_H` 0x09f09f04, `TIMING_V` 0x01700c09 | register dump |
| Backlight | `backlight-verdin-dsi`, brightness 7 of 7; left with Linux | sysfs |

## State before anything was changed

All read-only. The raw files are in the session directory, outside the repository.

- `scripts/am62p-state-snapshot.sh snapshot BEFORE`: 18 lines. One remoteproc (`79000000.r5f`, offline, firmware `am62p-mcu-r5f0_0-fw`); `tidss`, `cdns-dsi`, `panel-lvds` and `k3_r5_rproc` bound; `docker.service` active; one container running (the VPN client); `LVDS-1` connected.
- Remoteproc: `remoteproc0`; its `of_node` is the MCU domain's `r5f@79000000` under `r5fss@79000000`. The other R5F cluster (`r5fss@78000000`) fails to probe in this BSP (`mbox_request_channel failed`), so there is no second instance. `debugfs` `carveout_memories` is empty and `resource_table` says `No resource table found` while no firmware is loaded.
- Carve-outs: `reserved-memory` has `memory@9b800000` of 0x100000 (1 MiB) and `memory@9b900000` of 0xf00000 (15 MiB), the two regions the R5F node's `memory-region` names. They agree with the 1 MiB and 15 MiB sizes in [am62p-dt-source.md](am62p-dt-source.md).
- U-Boot, read-only (`fw_printenv`, never `fw_setenv`): `m4boot` is empty, and the R5F was offline after boot, so U-Boot does not start it. `bootcmd` is not the stock one: it first looks for bare-metal images in a directory on the eMMC and falls back to the Torizon boot flow when they are absent. They were absent; the board booted Torizon each time. `/usr/lib/ostree-boot/uEnv.txt` names `k3-am62p5-verdin-wifi-dahlia.dtb`. Nothing of this was changed.
- Display: Linux's CRTC was active with one plane (`plane-0`, XR24 1024x600, a framebuffer allocated by `fbcon`); the kernel command line has `fbcon=map:3`, so no console draws on it. No display container was running (`dials`: exited, restart policy `no`).
- DSS registers (session tool: a read-only `mmap` of `/dev/mem` with the board's own `python3`; `scripts/am62p-dss-regdump.sh` was not merged on the session's commit): second video port `CONTROL` 0x00000341 (enabled, GO clear), the lite pipeline enabled on overlay layer 0 with Linux's framebuffer.

## Firmware image

- Image: `zephyr.elf`, 1308480 bytes, sha256 `f7b4a20c69e19c25…`, built in this session from hwlayer-manager `0f4cca01cfed` with the command in [board-test-am62p-r5f.md](board-test-am62p-r5f.md) plus `-DTEST_HOLD_MS=30000` (the documented option; a photograph takes about 15 s with this camera). `west build` exited 0, 157 of 157 steps. The image with the default hold of 5000 ms was built too (1308440 bytes) and was not run. (observed 2026-11-30)
- Build inputs: Zephyr `41d10b597304` (banner `v4.5.0`), Zephyr SDK 1.0.1 (`gnu/arm-zephyr-eabi`), showcase `5a1a1c941681`, yakogl `7468578be43b`, rustc 1.99.0 with `armv7r-none-eabihf`. No showcase file was copied.
- ELF against the carve-outs (`readelf -l`): load segments at 0x00000000 (ATCM, 0x120 bytes), 0x9b900000 (resource table, 0x44), 0x9b910000 (RAM console, 64 KiB) and 0x9ba00000 (0x8b8180 bytes in memory, ending at 0x9c2b8180). All of the DDR part lies inside the 15 MiB region. `scripts/check-am62p-fw-elf.sh` was not merged on the session's commit, so it was not run; the ELF was not kept, so it could not be run on 2026-12-03 either.
- Route: remoteproc, core `79000000.r5f` (`remoteproc0`), firmware name `am62p-mcu-r5f0_0-fw`. The file was put in a directory under `/tmp` on the board and `/sys/module/firmware_class/parameters/path` pointed at it; the root file system was not written. Once loaded, `resource_table` shows one entry: `trace`, device address 0x9b910000, length 0x10000, name `mcui_fw_log`. `carveout_memories` stayed empty.

## Run

Steps on the board, as root (`sudo -n`), in this order, the same in both runs:

1. `firmware_class` search path: empty before, set to the `/tmp` directory.
2. Display container: none was running, so nothing was stopped.
3. `echo 20010000.i2c > /sys/bus/platform/drivers/omap_i2c/unbind` (I2C1: the R5F drives the bridge). The kernel logged one `WARNING ... at _regulator_put+0x164/0x16c` from `i2c_device_remove` during the unbind, in both runs. `tidss` was left bound, as the bring-up document says.
4. `echo start > /sys/class/remoteproc/remoteproc0/state`: `remote processor 79000000.r5f is now up`.
5. `trace0` read over ssh every half second. When `SCENE n` appeared: wait 2 s, dump the DSS registers, take the photograph, read `trace0` again. After every photograph the trace still ended at scene n, so each photograph was taken inside its scene's hold.

`scripts/am62p-r5f-run.sh`, `am62p-trace-extract.py` and `m3-report-fill.py` were not merged on the session's commit; the session used its own scripts, which are not committed. They are merged now and have not been used on the board.

## Console (trace buffer)

`/sys/kernel/debug/remoteproc/remoteproc0/trace0`, whole and unedited, second run (2026-11-29T21:36Z to 21:41Z). The first run's buffer (21:25Z to 21:30Z) is byte-identical.

```
am62px: timer @04800000 TSICR 00000004 -> 00000000 (non-posted)
*** Booting Zephyr OS build v4.5.0 ***
board test: output enable 0
board test: backlight 0
BEGIN hwlayer-manager board test am62p_r5f
SETUP: panel 1024x600, safety stride 4096, commits 0 latched 0
SCENE 1 safety-only: status 0 (expected 0), commits 1 latched 1 (+1, expected +1), presented yes, released 0 (expected 0): ok
SCENE 2 app-under-safety: status 0 (expected 0), commits 4 latched 4 (+3, expected +3), presented yes, released 1 (expected 1): ok
SCENE 3 app-replaced: status 0 (expected 0), commits 5 latched 5 (+1, expected +1), presented yes, released 1 (expected 1): ok
SCENE 4 safety-flipped: status 0 (expected 0), commits 6 latched 6 (+1, expected +1), presented yes, released 1 (expected 1): ok
SCENE 5 app-off: status 0 (expected 0), commits 7 latched 7 (+1, expected +1), presented yes, released 1 (expected 1): ok
SCENE 6 refused-no-safety: status -16 (expected -16), commits 7 latched 7 (+0, expected +0), presented -, released 0 (expected 0): ok
SCENE 7 refused-blank: status -16 (expected -16), commits 7 latched 7 (+0, expected +0), presented -, released 0 (expected 0): ok
SCENE 8 refused-foreign-safety: status -16 (expected -16), commits 7 latched 7 (+0, expected +0), presented -, released 0 (expected 0): ok
RESULT PASS (8 scenes, vsyncs 14156)
```

`python3 -I scripts/am62p-scenes.py summary` on this text exits 0 with eight `ok` rows. The counts are the same as the host run's behind the fake panel (1, 4, 5, 6, 7, 7, 7, 7).

## Two-plane composition

Scenes 2, 3 and 4 show two hardware planes at once: the application plane (RGB565, whole panel, blue then green) under the safety plane (ARGB8888 premultiplied: transparent with an opaque red rectangle). The photographs show the application colour everywhere except in the rectangle, and the rectangle red, so the safety plane is on top and its transparent pixels let the application plane through. In scene 4 the rectangle moves to the right while the application frame stays (safety flip only); in scene 5 the application plane is off and the controller's background shows black around the rectangle.

The register dumps taken in each hold agree with that (names of the dump: `VID0` is the full pipeline `vid`, `VID1` the lite pipeline `vidl1`, `OVR1` the second overlay):

| Scene | `VID0 ATTRIBUTES` / `BA_0` (application) | `VID1 ATTRIBUTES` / `BA_0` (safety) | `OVR1` layer 0 / layer 1 |
| --- | --- | --- | --- |
| before (Linux) | 0x00000000 / 0x00000000 | 0x1000004f / Linux's framebuffer | 0x00000003 / 0x00000000 |
| 1 | 0x00000000 / 0x00000000 | 0x1000000f / 0x9be02f40 | 0x00000000 / 0x00000003 |
| 2 | 0x00000007 / 0x9ba13980 | 0x1000000f / 0x9c05af40 | 0x00000001 / 0x00000003 |
| 3 | 0x00000007 / 0x9bc07980 | 0x1000000f / 0x9c05af40 | 0x00000001 / 0x00000003 |
| 4 | 0x00000007 / 0x9bc07980 | 0x1000000f / 0x9be02f40 | 0x00000001 / 0x00000003 |
| 5 to 8 and after `RESULT` | 0x00000006 / 0x9bc07980 | 0x1000000f / 0x9be02f40 | 0x00000000 / 0x00000003 |

- The safety plane is the lite pipeline on overlay layer 1 with the premultiplied bit (28) set; the application plane is the full pipeline on layer 0. The application plane's enable bit and its overlay layer are set from scene 2 and cleared in scene 5.
- The safety plane's address alternates between the driver's two buffers at each flip (scenes 1, 2, 4). The application plane's address is the first test buffer in scene 2 (0x9ba13980, the start of the image's `.bss`) and the second in scene 3 (0x1f4000 bytes later, one 1280x800 RGB565 buffer). So the addresses the R5F sees are the addresses the DSS reads, the open point 3 of the board-test document.
- Scenes 6, 7 and 8 leave every register of the dump unchanged.

## Commits vs latched (GO bit)

| Scene | Commits | Latched | Match | GO bit in the hold | VP IRQ status | VID IRQ status (vid / vidl1) |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | 1 | yes | 0 | 0x00000000 | 0x00000000 / 0x00000000 |
| 2 | 4 | 4 | yes | 0 | 0x00000000 | 0x00000000 / 0x00000000 |
| 3 | 5 | 5 | yes | 0 | 0x00000000 | 0x00000000 / 0x00000000 |
| 4 | 6 | 6 | yes | 0 | 0x00000000 | 0x00000000 / 0x00000000 |
| 5 | 7 | 7 | yes | 0 | 0x00000000 | 0x00000000 / 0x00000000 |
| 6 | 7 | 7 | yes | 0 | 0x00000000 | 0x00000000 / 0x00000000 |
| 7 | 7 | 7 | yes | 0 | 0x00000000 | 0x00000000 / 0x00000000 |
| 8 | 7 | 7 | yes | 0 | 0x00000000 | 0x00000000 / 0x00000000 |

- Commits and latched are the driver's counters as the firmware printed them. They are equal in every scene, and the commit count did not move during any hold (the firmware checks that and printed no `commits changed while held` line). Scene 2, three commits in one frame (buffer, enable, flip), latched all three.
- GO bit: `DISPC_VP_CONTROL` of the second video port read 0x00000341 in every dump (bit 5 clear, enable set), about 3 s after each `SCENE` line and after `RESULT`. A clear GO bit there means no commit was still waiting to be latched. The GO bit was not sampled right after a write or at a VSYNC, so how long it stays set is not measured.
- IRQ status: `DISPC_VP_IRQSTATUS` of that port (SYNC_LOST is bit 4) and both `DISPC_VID_IRQSTATUS` (FIFO underflow is bit 0) read 0 in every dump. This is weak evidence on its own: the R5F's driver and Linux's `tidss` handler both acknowledge these registers (Linux's `tidss` interrupt count rose from 629 in scene 1 to 3699 after `RESULT` in the second run), so a set bit would not stay. The kernel log of both runs has no `sync lost` and no `underflow` line. The firmware's driver counts both events, but the test does not print those counters: not measured from the R5F side.
- VSYNCs: the firmware counted 14156 by `RESULT` in both runs, over eight holds of 30 s plus the latch waits: about 59 per second, as the mode says (51200 kHz / (1349 x 645) = 58.8 Hz). Commit-to-latch latency: not measured.

## Releases

| Scene | Released (expected) | Which buffer the engine gave back |
| --- | --- | --- |
| 1 | 0 (0) | none: first frame |
| 2 | 1 (1) | the safety buffer shown in scene 1 |
| 3 | 1 (1) | application frame 1 (blue) |
| 4 | 1 (1) | the safety buffer shown in scenes 2 and 3 |
| 5 | 1 (1) | application frame 2 (green), with the plane switched off |
| 6, 7, 8 | 0 (0) | none: the frame was refused |

The counts are the firmware's (`CE_EVENT_RELEASED` events until the frame was reported presented). The third column is what the scene sequence implies; the firmware prints counts, not buffer ids. No release was missing and none was extra.

## Refused scenes

Scenes 6 (`refused-no-safety`: an application layer alone), 7 (`refused-blank`: no layer) and 8 (`refused-foreign-safety`: an ARGB8888 buffer that is not one of the driver's two) each returned status -16 (`CE_ERR_BACKEND_REJECTED`), as expected. Each left the commit count at 7, wrote no register of the dump, and left the panel as in the last accepted scene (`app-off`): `camera-check --compare` of that scene's photograph against those of scenes 6, 7 and 8 says `same` for all three regions (largest distance 0.2, threshold 30).

## Photographs and camera-check

Camera: the farm's camera on the AM62P panel, through its own tool server; perspective-corrected to 1024x600 with fixed panel corners. Photographs of the second run, metadata stripped (`python3 -I scripts/check-photo-metadata.py check`: exit 0).

What the photographs can and cannot show:

- **Framing.** The camera looks at the panel from the side and the panel's bottom edge is at the edge of the camera's frame. The corners were pinned by eye on a dark panel, so the correction is approximate: the rectangle is in the right place but drawn about a third taller than it is. The EXPECT files therefore give three regions in photograph coordinates (left rectangle position, right rectangle position, a band above both) instead of the panel fractions of `scripts/am62p-scenes.py expect`.
- **Colours.** Exposure, focus and white balance were locked on a white fill, and red, green, blue and black fills were shown from Linux (`fb0`, under Torizon, before the run) and photographed; the four reference photographs and their measured colours are listed under the scene photographs. The EXPECT files use these measured colours with tolerance 60, as [camera-check-README.md](../scripts/camera-check-README.md) recommends. With the pure colours and panel fractions of `am62p-scenes.py expect`, scene 1 passes and scenes 2 to 8 fail, on the camera's green and blue (distance 64 to 166 from the pure colours) and on the "below the rectangle" region, which the stretched rectangle partly covers.
- **First run.** Its photographs were taken with automatic exposure in a dark room and are blown out to white; they judge nothing and are not committed. The run was repeated once with the same image for the photographs, after a reboot.

Verdicts: `python3 -I scripts/camera-check.py docs/m3-am62p/sceneN.jpg docs/m3-am62p/expect-N.json`, and for the refused scenes also `... scene5.jpg docs/m3-am62p/expect-unchanged.json --compare sceneN.jpg`.

- ![scene 1](m3-am62p/scene1.jpg)

  Scene 1: camera-check PASS - red in all three regions (distance 0.9, 11.5, 14.6) - sha256 `38d8ae99edf3e2e5874b7613cf5a402d09b963d60572e0bd0824922748f4f7f9`

- ![scene 2](m3-am62p/scene2.jpg)

  Scene 2: camera-check PASS - red rectangle left over blue (1.1, 5.9, 25.8) - sha256 `f2a397424f401d23e97d037d8a40fc80ad12841b227b80c80ed700a6b9c76fa3`

- ![scene 3](m3-am62p/scene3.jpg)

  Scene 3: camera-check PASS - red rectangle left over green (4.9, 7.9, 42.8) - sha256 `2784b8127d251fbf44500a87068b1202d74c79cc4284fee0a67b2cad71c68426`

- ![scene 4](m3-am62p/scene4.jpg)

  Scene 4: camera-check PASS - green left, red rectangle right (7.0, 13.2, 43.3) - sha256 `cace37ca2270b3fa7eafd6b999ecf16ec6d9d5327bbbd7aaf85e3e6239b1e416`

- ![scene 5](m3-am62p/scene5.jpg)

  Scene 5: camera-check PASS - black background, red rectangle right (3.2, 11.7, 2.5) - sha256 `9f1dc75b2dec137745a4b4fbf4c132b9f973f21ec1ab1c1a354ae27b9d90ecc5`

- ![scene 6](m3-am62p/scene6.jpg)

  Scene 6: camera-check PASS - as scene 5 (3.1, 11.7, 2.8); compare with scene 5: same - sha256 `2a1c44b5a31011b440f1cddef660410e27aa28d5b05788e21e5c91fadbdafabc`

- ![scene 7](m3-am62p/scene7.jpg)

  Scene 7: camera-check PASS - as scene 5 (3.1, 11.7, 2.6); compare with scene 5: same - sha256 `636ab2ae7e2703a61c0771d60b51ed9bc8f7b0673f539fb0fc2aa2309ae348ef`

- ![scene 8](m3-am62p/scene8.jpg)

  Scene 8: camera-check PASS - as scene 5 (3.2, 11.7, 2.6); compare with scene 5: same - sha256 `6581d57d1dbf6b746c982155424eb03cd6c0f35620f8d1bbbe76b01d4afc058c`

Reference photographs (fills shown from Linux before the run; they calibrate the EXPECT colours and are not scenes):

- [red](m3-am62p/reference-linux-red.jpg): measured (230, 5, 2); camera-check SKIP (calibration fill)
- [green](m3-am62p/reference-linux-green.jpg): measured (125, 231, 3); camera-check SKIP (calibration fill)
- [blue](m3-am62p/reference-linux-blue.jpg): measured (4, 60, 232); camera-check SKIP (calibration fill)
- [black](m3-am62p/reference-linux-black.jpg): measured (3, 3, 1); camera-check SKIP (calibration fill)

Checked again on 2026-12-03 from the committed files: the eight `camera-check` runs and the three `--compare` runs give `VERDICT: PASS` with the distances above, and the sha256 values match. That machine had no Pillow installed, so each JPEG was first converted to PPM, with a Pillow wheel unpacked outside the repository, and `python3 -I scripts/camera-check.py` read the PPM.

The background of scenes 5 to 8 is black: the controller's default colour (`OVR1 DEFAULT_COLOR` 0x00000000), as the board-test document expected.

## Fixes and repeat runs

Fixes: none. Both runs printed the same eight `ok` lines and `RESULT PASS`; no file of `tests/board/am62p_r5f` or `backends/twoplane` was changed.

Repeat: one, for the photographs only (see "First run" above). It used the same image after a reboot, because a second stop of the remote processor fails on this BSP.

Seen during the session and not fixed here:

- The image does not answer remoteproc's shutdown request (it has no mailbox handler), so `echo stop` waits a few seconds (under 10 s both times) and then stops the core: `k3_r5_rproc_stop: timeout waiting for rproc completion event`, then `stopped remote processor`. The stop succeeded both times.
- The kernel `WARNING` in `_regulator_put` at the I2C1 unbind (see [Run](#run)). It comes from Linux removing the bridge and touch devices, before the R5F starts.
- After the stop, binding `20010000.i2c` again brings the touch controller back but not the bridge (`sn65dsi83 ... failed to attach DSI host: -16`). Only the reboot restores Linux's display.
- Writing an empty string to the `firmware_class` path has no effect; the reboot clears it.

## Restore and Torizon confirmation

Date: 2026-11-30 (JST); on the board's clock 2026-11-29T21:41Z to 21:43Z (and 21:31Z to 21:33Z after the first run, with the same steps and the same result).

- Stopped or unbound before the run: `20010000.i2c` unbound from `omap_i2c`; `firmware_class` path set to a `/tmp` directory; `remoteproc0` started. No service and no container was stopped.
- Restored:
  - `remoteproc0`: `echo stop`, state `offline`.
  - `20010000.i2c`: bound to `omap_i2c` again (rc 0); the bridge came back only with the reboot.
  - Firmware file under `/tmp` removed; `firmware_class` path empty again after the reboot.
  - Camera: exposure lock released (back to automatic).
- Rebooted into the Torizon boot chain: yes, `systemctl reboot`; ssh answered 44 s later. The U-Boot environment was not written, no package was installed, the eMMC boot areas were not touched.
- Torizon up over ssh (`scripts/am62p-torizon-check.sh` with `$AM62P_SSH_DEST`, 2026-11-29T21:42:55Z): `OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)`, `KERNEL 6.6.138-7.6.1`, `SYSTEMD running`, `REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw`, `TORIZON UP`.
- Also checked by hand: `docker` active and its one container running again; `LVDS-1` connected; `20010000.i2c` bound and the bridge's driver bound to its device; same `ostree=` deployment; `m4boot` still empty.
- `scripts/am62p-state-snapshot.sh snapshot AFTER`, then `compare BEFORE AFTER`: `SAME` (exit 0), after each of the two reboots.
- Checked again at the end of the task (2026-11-30 JST, 04:22 on the board's clock, uptime 1 h 17 min, so the board had been rebooted once more after this session by someone else): `scripts/am62p-torizon-check.sh` printed the same `OS_PRETTY_NAME`, `KERNEL`, `SYSTEMD running`, `REMOTEPROC ... state offline` and `TORIZON UP`; `docker` active with its one container running; `firmware_class` path empty; same `ostree=` deployment. The snapshot compare was not repeated then (the `BEFORE` file was in the session directory, which no longer existed).
- Checked again on 2026-12-03 (18:14Z on the board's clock, uptime 39 min), read-only, with nothing started, stopped or unbound in that turn: `scripts/am62p-torizon-check.sh` printed `OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)`, `KERNEL 6.6.138-7.6.1`, the same OSTree version, `SYSTEMD running`, `REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw` and `TORIZON UP`. Also by hand: `docker` active with its one container running, `LVDS-1` connected, `20010000.i2c` bound, `firmware_class` path empty, `m4boot` still empty.

## Not done, not measured

- A run with the scripts merged since the session (`scripts/am62p-r5f-run.sh`, `am62p-state-snapshot.sh` on a kept `BEFORE`, `am62p-dss-regdump.sh`, `check-am62p-fw-elf.sh`): not done. It needs an image; as of 2026-12-11 the image is built from this repository, a Zephyr workspace, the Zephyr SDK and yakogl, and does not build yet (`tests/board/am62p_r5f/README.md`, "What does not build").

- The serial console: not used (busy).
- GO bit right after a commit and at VSYNC, commit-to-latch latency, SYNC_LOST and underflow counts from the R5F's own driver: not measured (the test prints none of them).
- The default 5000 ms hold: built, not run. (session 2026-11-30)
- `scripts/scenario-expect.py`: not used; it judges Linux KMS scenario logs, not this console.
- Safety flip and producer failure under real concurrency (M3-03): not part of this run.
