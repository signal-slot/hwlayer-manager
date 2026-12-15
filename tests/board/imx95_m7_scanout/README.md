# imx95_m7_scanout

Zephyr test application for the first hardware step of SoW milestone M2
(§5.1, WP3): framebuffer scanout from the i.MX95 Cortex-M7 through upstream
Zephyr's generic display API, with per-frame timing of `display_write`.

**Status: nothing here has been run on hardware. All timing and scanout
results are not measured.** Only host builds were done. Current build state
(observed, 2026-12-15, host build, not run on any board): Zephyr v4.5.0,
SDK 1.0.1; the default config builds for `verdin_imx95/mimx9596/m7`, and the
DPU option builds on the EVK DDR target only (see "Host build 2026-12-15").
An earlier host build (2026-11-28, on a Zephyr `main` checkout, through
`ZEPHYR_TOOLCHAIN_VARIANT=cross-compile`) is kept below as history; its linked
images were not loaded anywhere.

## Who owns the DPU

Do not run this image on a board where Linux owns the DPU, for example the
Verdin iMX95 under its Linux BSP, unless the DPU has been shown to belong to
the M7 (see the ownership question in `docs/platform-capabilities.md`). The
application therefore refuses to touch the DPU unless
`CONFIG_IMX95_M7_SCANOUT_ENABLE_DPU=y` (default `n`). With the option off the
`Kconfig` file also turns the upstream driver symbol
`DISPLAY_SOCIONEXT_DPU` off, so the driver is not built and the DPU is not
programmed at boot; `main()` only prints a refusal.

## What it does

With the option on: it reads the capabilities (`display_get_capabilities`),
calls `display_blanking_off`, and then writes full 640x480 ARGB8888 frames
with `display_write`, alternating two buffers. Each frame has a white bar
whose x position is `frame * BAR_STEP` modulo the width, and a strip along
the top that shows the low 16 bits of the frame counter. Each `display_write`
is timestamped with `k_cycle_get_32` before and after, and a CSV line is
printed per frame: frame number, the two cycle stamps, the duration of the
write in microseconds, and the time since the previous write returned.

Kconfig options: `IMX95_M7_SCANOUT_FRAMES` (default 600, 0 = forever),
`IMX95_M7_SCANOUT_BAR_WIDTH`, `IMX95_M7_SCANOUT_BAR_STEP`.

## Latch / VSYNC reporting

Read from source (Zephyr commit below, `drivers/display/display_socionext_dpu.c`):

- The driver has **no VSYNC or frame-done callback** and no API through which
  the application can ask for one.
- It implements `write`, `get_capabilities`, `set_pixel_format` and
  `get_framebuffer`. It has no `blanking_off`, so `display_blanking_off`
  returns `-ENOSYS`; the application accepts that.
- Internally `display_write` points the fetch unit at the buffer, triggers the
  ExtDst0 pipeline shadow load and then blocks on a semaphore that the DPU
  interrupt gives on the ExtDst0 shadow-load interrupt, so it has no timeout.
  The application therefore treats the return of `display_write` as the
  nearest available latch signal. That the interval between returns equals
  the refresh period is inferred, not measured. A real latch/VSYNC report
  would need driver changes, which are out of scope here.
- A full-frame, 32-byte aligned, pitch-matching write uses the caller's buffer
  as the scanout buffer without a copy; this is why the application uses
  full-frame writes.

Also noted for whoever runs this: the driver hard-codes the DPU base address
`0x4B780000` in its interrupt handler and interrupt enable, while the devicetree
node `reg` is `0x4b400000` (read from source, unexplained). The node has no
`clocks` or `power-domains`, so clock and power setup is not done by the
driver. Neither point has been tested.

## Pinned upstream

The pin comes from `scripts/prepare-zephyr.sh`: Zephyr `v4.5.0`
(<https://github.com/zephyrproject-rtos/zephyr>), Zephyr SDK 1.0.1. The source
facts above were read on a Zephyr `main` checkout (2026-11) and not re-read at
this tag; the DPU driver was merged in May 2026. It builds on `v4.5.0`
(host build 2026-12-15, below).

## Overlay

`boards/imx95_evk_mimx9596_m7_ddr.overlay` is picked up automatically by the
board `imx95_evk/mimx9596/m7/ddr` (the DDR variant is used because the frame
buffers need more than the TCM). Upstream only labels the `dpu` node; the
overlay enables it and supplies what the driver needs and the dtsi lacks:
`width`, `height`, `pixel-format` (ARGB8888) and a `display-timings` child, and
sets it as `zephyr,display`. The timing is a placeholder 640x480@60 (VESA), not
the timing of the Verdin panel or of any EVK panel, and no pin, clock or DSI
path is configured. The overlay is for the 19x19 EVK target only; the 15x15 EVK
has no display nodes upstream.

## Build

```sh
# Verdin iMX95 M7 (board root tests/board; no DDR variant, no display labels)
west build -p always -b verdin_imx95/mimx9596/m7 tests/board/imx95_m7_scanout -- \
    -DBOARD_ROOT=$PWD/tests/board
# EVK DDR target (upstream board)
west build -p -b imx95_evk/mimx9596/m7/ddr tests/board/imx95_m7_scanout
# DPU enabled (EVK only: needs the DPU node and DDR)
west build -p -b imx95_evk/mimx9596/m7/ddr tests/board/imx95_m7_scanout -- \
    -DCONFIG_IMX95_M7_SCANOUT_ENABLE_DPU=y
```

Requires a Zephyr workspace at the pin above, v4.5.0 (`scripts/prepare-zephyr.sh`) and the Zephyr SDK
(`ZEPHYR_BASE`, `ZEPHYR_SDK_INSTALL_DIR`).

History, build result on a Zephyr `main` checkout (observed, 2026-11-28; superseded by the v4.5.0 host build below): default config links with the DPU driver
not built (RAM use 37904 B); `CONFIG_IMX95_M7_SCANOUT_ENABLE_DPU=y` builds
`display_socionext_dpu.c` and links (RAM use 4953280 B of 42 MB, mostly the
frame buffers). This confirms the Kconfig default override keeps the driver
out of the default image. Whether the image works on hardware is not measured.

## Host build 2026-12-15 (Zephyr v4.5.0, host build, not run on any board)

Host builds only; nothing was loaded or run on any board. Observed 2026-12-15.

- Zephyr: `git -C /opt/zephyrproject/zephyr describe --long` = `v4.5.0-0-g41d10b59730`
  (VERSION 4.5.0), workspace `/opt/zephyrproject`.
- SDK 1.0.1 (`/opt/zephyr-sdk-1.0.1`), west `/opt/zephyr-venv/bin/west`.
- All builds were run from the Zephyr workspace with `-p always` and a build
  directory under `<repo>/target/` (untracked); `$R` = repository root.

| # | Board | Options | Result |
|---|-------|---------|--------|
| 1 | `verdin_imx95/mimx9596/m7` | default | exit 0; FLASH 23396 B (8.92%), RAM 5160 B (1.97%) of 256 KB; no warnings |
| 2 | `verdin_imx95/mimx9596/m7` | `-DCONFIG_IMX95_M7_SCANOUT_ENABLE_DPU=y` | exit 1: **not buildable on verdin_imx95 by design** (the board has no DPU/display labels and no `zephyr,display` chosen node, so `main.c` fails with `DT_CHOSEN_zephyr_display_*` undeclared). Not a v4.5.0 incompatibility; no DPU was added to the board. |
| 3 | `imx95_evk/mimx9596/m7/ddr` | default | exit 0; RAM 37928 B of 42 MB (0.09%), DPU driver not built |
| 4 | `imx95_evk/mimx9596/m7/ddr` | `-DCONFIG_IMX95_M7_SCANOUT_ENABLE_DPU=y` | exit 0; RAM 4953296 B of 42 MB (11.25%), builds `display_socionext_dpu.c` |

Commands (3 and 4 use the upstream EVK board and the app's
`boards/imx95_evk_mimx9596_m7_ddr.overlay`):

```sh
cd /opt/zephyrproject
west build -p always -b verdin_imx95/mimx9596/m7 -d $R/target/hb-scanout/verdin \
    $R/tests/board/imx95_m7_scanout -- -DBOARD_ROOT=$R/tests/board \
    -DZEPHYR_SDK_INSTALL_DIR=$ZEPHYR_SDK_INSTALL_DIR
# same plus -DCONFIG_IMX95_M7_SCANOUT_ENABLE_DPU=y              (config 2)
west build -p always -b imx95_evk/mimx9596/m7/ddr -d $R/target/hb-scanout/evk \
    $R/tests/board/imx95_m7_scanout -- -DZEPHYR_SDK_INSTALL_DIR=$ZEPHYR_SDK_INSTALL_DIR
# same plus -DCONFIG_IMX95_M7_SCANOUT_ENABLE_DPU=y              (config 4)
```

No source or board change was needed. The 2026-11-28 records above are kept
(upstream main, an earlier checkout); on v4.5.0 the image sizes match them
(37904 B vs 37928 B, 4953280 B vs 4953296 B RAM).
