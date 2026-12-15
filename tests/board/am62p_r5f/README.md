# AM62P MCU R5F board test (Zephyr)

A Zephyr application for the MCU Cortex-R5F of a Verdin AM62P. It runs the
engine's C API and `backends/twoplane` through eight scenes and prints one
`SCENE` line per scene and a final `RESULT` line.

Status (2026-12-13): **the image builds** from this repository, upstream
Zephyr and yakogl, with the display drivers of
[`zephyr-drivers/am62p_display`](../../../zephyr-drivers/am62p_display/README.md)
(copied from yakogl and made 32-bit) ([Build record](#build-record-2026-12-13)).
The scene sequence runs on the host behind a fake panel
(`scripts/check-am62p-r5f-c.sh`, `cargo test --workspace`).

Board runs (2026-12-15): **not passed**
([report](../../../docs/am62p-display-r5f-run-report-2026-12-15.md)). Linux's
`tidss` and the R5F's driver share the DSS `common` interrupt registers, and
Linux cleared the R5F's VSYNC enable, so commits stopped latching. The panel
never showed the scenes.

History: an image of this application was built on 2026-11-28 and run on a
Verdin AM62P on 2026-11-30 (`RESULT PASS`,
[docs/m3-am62p-report.md](../../../docs/m3-am62p-report.md)). That image took
the board target, the DSS, DSI and panel drivers and the TISCI client from the
showcase, a private repository this repository no longer refers to (the
owner, 2026-12-11). It says nothing about the present sources: `src/hw_am62p.c`
has been rewritten for the present driver since and has not run anywhere.

The scenes, the run procedure and the earlier records are in
[docs/board-test-am62p-r5f.md](../../../docs/board-test-am62p-r5f.md).

## What it is built from

- This repository: the application, the engine, the backend, the R5F
  target's files under the board root [`tests/board`](../boards/README.md),
  and the display path's drivers, bindings and header
  ([`zephyr-drivers/am62p_display`](../../../zephyr-drivers/am62p_display/README.md):
  `hwlayer,am62p-dss`, `hwlayer,cdns-dsi-j721e`, `hwlayer,sn65dsi8x`,
  `<hwlayer_am62p/am62p_dss.h>`). The engine and the drivers' Rust code are
  one static library, `composition-ffi-staticlib` with the `am62p-display`
  feature, which `CMakeLists.txt` builds.
- yakogl (public, <https://github.com/signal-slot/yakogl>), its `driver/`
  Zephyr module: the Verdin AM62P board and the AM62P54 SoC that those files
  extend. `YAKOGL_DIR` is a checkout of its `main`. Its own display drivers
  stay off: no node of this image has a `yakogl,*` compatible.
- Upstream Zephyr and the Zephyr SDK
  ([docs/zephyr-workspace.md](../../../docs/zephyr-workspace.md)), and Rust
  with the `armv7r-none-eabihf` target.

`boards/verdin_am62p_am62p54_mcu_r5f0_0.overlay` enables the display path,
which the board leaves disabled.

## Build

```sh
cd "$ZEPHYR_WORKSPACE"
west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d <build-dir> <repo>/tests/board/am62p_r5f \
    -- -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=<repo>/tests/board -DDTS_ROOT=<repo>/tests/board \
       -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver;<repo>/zephyr-drivers/am62p_display" \
       -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

## Build record (2026-12-13)

Built in a VM: Zephyr `v4.5.0` (`41d10b597304`), Zephyr SDK 1.0.1
(`arm-zephyr-eabi-gcc` 14.3.0), CMake 3.28.3, west 1.5.0, rustc 1.100.1,
yakogl `9975f36e754c`, this repository's working tree of that day. The
command above finished with no warning and no error. Observed in the build:

- `.config`: `CONFIG_HWLAYER_AM62P_DSS=y`, `CONFIG_HWLAYER_AM62P_DSI=y`,
  `CONFIG_HWLAYER_AM62P_SN65DSI8X=y`, `CONFIG_CPU_AARCH32_CORTEX_R=y`; no
  `CONFIG_TISCI`, so `CONFIG_HWLAYER_AM62P_DISPLAY_TISCI` is off and the
  drivers take the display path as already powered and clocked.
- `zephyr.elf`: one Rust panic handler; the drivers' Rust entry points
  (`yd_am62p_dss_*`, `yd_cdns_dsi_*`, `yd_sn65dsi8x_*`) and `ce_present`.
- Memory: RAM 9,173,440 of 12 MiB (72.90 %). `safety_fb0` at `0x9c062780`
  and `safety_fb1` at `0x9be0a780` (0x258000 bytes each, 1024 × 600 × 4),
  `app_mem` at `0x9ba1afc0` (0x3e8000 bytes): all in the DDR carve-out
  `0x9ba00000`–`0x9c600000`, so the address the DSS is given is the one the
  R5F uses (docs/am62p-r5f-dss-address-source.md; the map was read, the
  DSS's view was not measured).

Not done: no board run. Nothing here shows the panel, the latch counts or the
register order on hardware.

`scripts/check-am62p-image-config.sh` still reports
`CONFIG FAIL CONFIG_OPENAMP_RSC_TABLE`, as before this change: the image's
resource table comes from `CONFIG_SOC_AM62PX_RSC_TABLE=y` of the SoC in
`tests/board`, which the check does not know.

## What `src/hw_am62p.c` takes from the DSS driver, and what it lacks

`struct ce_twoplane_hw` needs three things `<hwlayer_am62p/am62p_dss.h>`
(yakogl's header, copied) does not have. The binding gets them from what the
header has:

| The backend needs | In the driver's header | What `hw_am62p.c` does |
|---|---|---|
| `commit_count` | absent | counts one per successful `am62p_dss_set_app_buffer`, `am62p_dss_enable_app_plane` and `am62p_dss_safety_flip` |
| `latched_count` | absent | application buffer: the commit's number is passed as the frame's `seq`, and `am62p_dss_app_seq_shown()` returns it once latched (exact). Safety flip: `am62p_dss_safety_back_free()` (exact). A commit that only switches the application plane has no such answer: it is taken as latched at the second vsync after its write, which is never early and can be one frame late |
| `safety_front` | absent (only the back buffer, `am62p_dss_safety_buffer`) | flips once at the first call and waits for the latch; the buffer handed out afterwards is the other one. Both are clear then. Not counted as a commit |

The one-frame lateness matters for scenes that time a plane switch (scene 5
here; scenes 9 to 12 of `../am62p_r5f_m3_03`). An exact answer needs a
latched count, or the state of the GO bit at each vsync, from the driver.

The backlight call is gone: the bridge node starts the DSI link, the output
and the backlight itself at init.
