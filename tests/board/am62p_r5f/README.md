# AM62P MCU R5F board test (Zephyr)

A Zephyr application for the MCU Cortex-R5F of a Verdin AM62P. It runs the
engine's C API and `backends/twoplane` through eight scenes and prints one
`SCENE` line per scene and a final `RESULT` line.

Latest status, Recheck 6 (observed 2026-12-19, yakogl `main` at `b3d5a3c0877b`;
[../../../docs/am62p-r5f-yakogl-recheck-6-2026-12-19.md](../../../docs/am62p-r5f-yakogl-recheck-6-2026-12-19.md)):
still does not build. With no build guard in this app, configuration reaches
yakogl's module and stops on B2 (`driver/zephyr/CMakeLists.txt:185`,
"libyakogl_drivers.a is built for aarch64 only"); B1 to B5 are all present and
B5 (the TISCI client) is not settled in yakogl. No board session ran.

Status (2026-12-11): **the image does not build from this repository, upstream
Zephyr and yakogl.** The configuration stops in yakogl's `driver/` module,
whose display drivers are built for the Cortex-A53 only (see
[What does not build](#what-does-not-build-2026-12-11)). The application's own
sources compile for the R5F against yakogl's header (a diagnostic, below).
The scene sequence runs on the host behind a fake panel
(`scripts/check-am62p-r5f-c.sh`, `cargo test --workspace`).

History: an image of this application was built on 2026-11-28 and run on a
Verdin AM62P on 2026-11-30 (`RESULT PASS`,
[docs/m3-am62p-report.md](../../../docs/m3-am62p-report.md)). That image took
the board target, the DSS, DSI and panel drivers and the TISCI client from the
showcase, a private repository this repository no longer refers to (the
owner, 2026-12-11). It says nothing about the present sources: `src/hw_am62p.c`
has been rewritten for yakogl's driver since and has not run anywhere.

The scenes, the run procedure and the earlier records are in
[docs/board-test-am62p-r5f.md](../../../docs/board-test-am62p-r5f.md).

## What it is built from

- This repository: the application, the engine, the backend, and the R5F
  target's files under the board root [`tests/board`](../boards/README.md).
- yakogl (public, <https://github.com/signal-slot/yakogl>), its `driver/`
  Zephyr module: the Verdin AM62P board and the AM62P54 SoC that those files
  extend, and the display path's bindings, header and drivers
  (`yakogl,am62p-dss`, `yakogl,cdns-dsi-j721e`, `yakogl,sn65dsi8x`,
  `<yakogl_drv/am62p_dss.h>`). `YAKOGL_DIR` is a checkout of its `main`.
- Upstream Zephyr and the Zephyr SDK
  ([docs/zephyr-workspace.md](../../../docs/zephyr-workspace.md)), and Rust
  with the `armv7r-none-eabihf` target for the engine.

`boards/verdin_am62p_am62p54_mcu_r5f0_0.overlay` enables the display path,
which the board leaves disabled.

## Build

```sh
cd "$ZEPHYR_WORKSPACE"
west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d <build-dir> <repo>/tests/board/am62p_r5f \
    -- -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=<repo>/tests/board -DDTS_ROOT=<repo>/tests/board \
       -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver" -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

## What does not build (2026-12-11)

Zephyr `v4.5.0` (`41d10b597304`), Zephyr SDK 1.0.1, yakogl `31531fb448ba`,
rustc 1.100.1. The command above ends at the CMake configuration:

```
CMake Error at <yakogl>/driver/zephyr/CMakeLists.txt:185 (message):
  yakogl-drivers: libyakogl_drivers.a is built for aarch64 only

-- Configuring incomplete, errors occurred!
```

What stands between yakogl's display drivers and this core, each with where
it is in yakogl at that commit:

1. `driver/zephyr/Kconfig.am62p`: `YAKOGL_DRV_DSS_AM62P` and
   `YAKOGL_DRV_DSI_CDNS_J721E` have `depends on ARM64`. With the nodes
   enabled, the failed build's `.config` has
   `CONFIG_DT_HAS_YAKOGL_AM62P_DSS_ENABLED=y` and
   `CONFIG_DT_HAS_YAKOGL_CDNS_DSI_J721E_ENABLED=y` but neither driver symbol.
   The bridge (`YAKOGL_DRV_SN65DSI8X`) has no such line and is `y`; it selects
   `YAKOGL_DRV_DISPLAY_RUST`, which leads to the error above.
2. `driver/zephyr/CMakeLists.txt:184`: `if(NOT CONFIG_ARM64)
   message(FATAL_ERROR ...)`, and the Rust target of `libyakogl_drivers.a`
   defaults to `aarch64-unknown-none-softfloat`.
3. `driver/rust` (the register logic of all three drivers) does not compile
   for a 32-bit target: `cargo build --locked --release -p yakogl-drivers
   --features am62p --target armv7r-none-eabihf` ends with 31 errors, all
   `error[E0080]: evaluation panicked: assertion failed`, the layout
   assertions of the structures it shares with C (1 in `src/env.rs`:
   `size_of::<YdEnv>() == 56`; 26 in `src/ffi/am62p.rs`, for example
   `size_of::<DssData>() == 184` and `size_of::<YdCdnsDsiData>() == 64`; 4 in
   `src/ffi/board.rs`). No other error is reported.
4. `driver/rust/include/yakogl_drivers.h:3059`: `#error "yakogl_drivers.h:
   LP64 targets only"`, with four static assertions before it. Every C shim
   includes it (`drivers/common/yd_zephyr.c`,
   `drivers/display/display_am62p_dss_rust.c`,
   `drivers/display/bridge_sn65dsi8x.c`, `drivers/mipi_dsi/dsi_cdns_rust.c`).
5. No TISCI client for this core. `include/yakogl_drv/tisci_poll.h` describes
   a polling client for the MCU R5F (its VIM has no secure proxy RX
   interrupt), but yakogl implements that API only on Zephyr's
   interrupt-driven TISCI driver (`lib/tisci_zephyr/tisci_zephyr.c`,
   `YAKOGL_DRV_TISCI_ZEPHYR`, `depends on TISCI`). The DSS and DSI shims
   accept a node without a `tisci` phandle and then take the hardware as
   already powered and clocked; the board's nodes are written that way.
   Whether that holds on the remoteproc route is not measured.

Items 3 and 4 were seen with a scratch copy of yakogl in which the lines of
items 1 and 2 were removed and `-DYAKOGL_DRIVERS_RUST_TARGET=armv7r-none-eabihf`
was passed; yakogl itself was not changed. In that tree `src/main.c`,
`src/scenes.c`, `src/hw_am62p.c` and `backends/twoplane/ce_twoplane.c` compile
for the R5F with no warning (compiled one by one from the build's
`compile_commands.json`, with `offsets.h` and `heap_constants.h` taken from
the hello app's build, because the build stops at the Rust library before it
generates them). Nothing was linked.

Nothing of this is worked around here: this repository carries no DSS, DSI,
bridge or TISCI driver.

## What `src/hw_am62p.c` takes from yakogl's driver, and what it lacks

`struct ce_twoplane_hw` needs three things `<yakogl_drv/am62p_dss.h>` does
not have. The binding gets them from what the header has:

| The backend needs | In yakogl's header | What `hw_am62p.c` does |
|---|---|---|
| `commit_count` | absent | counts one per successful `am62p_dss_set_app_buffer`, `am62p_dss_enable_app_plane` and `am62p_dss_safety_flip` |
| `latched_count` | absent | application buffer: the commit's number is passed as the frame's `seq`, and `am62p_dss_app_seq_shown()` returns it once latched (exact). Safety flip: `am62p_dss_safety_back_free()` (exact). A commit that only switches the application plane has no such answer: it is taken as latched at the second vsync after its write, which is never early and can be one frame late |
| `safety_front` | absent (only the back buffer, `am62p_dss_safety_buffer`) | flips once at the first call and waits for the latch; the buffer handed out afterwards is the other one. Both are clear then. Not counted as a commit |

The one-frame lateness matters for scenes that time a plane switch (scene 5
here; scenes 9 to 12 of `../am62p_r5f_m3_03`). An exact answer needs a
latched count, or the state of the GO bit at each vsync, from the driver.

The backlight call is gone: yakogl's bridge node starts the DSI link, the
output and the backlight itself at init.
