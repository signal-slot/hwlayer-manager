# AM62P display drivers for Zephyr on the MCU R5F (out-of-tree module)

The display path of the TI AM62P as Zephyr drivers: DSS1 (`hwlayer,am62p-dss`,
the safety layer and the application plane), the Cadence DSI host and D-PHY
(`hwlayer,cdns-dsi-j721e`) and the TI SN65DSI83/84 DSI-to-LVDS bridge
(`hwlayer,sn65dsi8x`). The register logic is Rust (`rust/`, crate
`am62p-display`) behind C shims (`drivers/`).

Everything here is a copy of yakogl's driver module
(<https://github.com/signal-slot/yakogl>, Apache-2.0) at commit
`9975f36e754cb2c6b72e099084afe3f0b758c1ef`, made 32-bit so that it builds
for the MCU Cortex-R5F (`armv7r-none-eabihf`). yakogl builds the same drivers
for the Cortex-A53 only. A path in a copied comment that is not in this
repository (`driver/docs/am62p-display-cold.md`, `tools/check.sh`,
`third_party/…`, `docs/notes/…`) names a file of yakogl at that commit.

Status (2026-12-13): see [Verification](#verification). Nothing of this
module has run on a board.

## Layout

| Path | Content | Copied from (yakogl, `driver/`) |
|---|---|---|
| `zephyr/module.yml`, `Kconfig`, `CMakeLists.txt` | the module; name `hwlayer_am62p_display`, root this directory, selected through `ZEPHYR_EXTRA_MODULES` | written here, from `zephyr/Kconfig.am62p` and `zephyr/Kconfig` |
| `dts/bindings/display/hwlayer,am62p-dss.yaml` | DSS1 binding | `dts/bindings/display/yakogl,am62p-dss.yaml` |
| `dts/bindings/display/hwlayer,sn65dsi8x.yaml` | bridge binding | `dts/bindings/display/yakogl,sn65dsi8x.yaml` |
| `dts/bindings/mipi-dsi/hwlayer,cdns-dsi-j721e.yaml` | DSI host binding | `dts/bindings/mipi-dsi/yakogl,cdns-dsi-j721e.yaml` |
| `include/hwlayer_am62p/am62p_dss.h` | DSS API for applications (`am62p_dss_*`) | `include/yakogl_drv/am62p_dss.h` |
| `include/hwlayer_am62p/sn65dsi8x.h` | bridge API | `include/yakogl_drv/sn65dsi8x.h` |
| `include/hwlayer_am62p/tisci.h` | the drivers' power and clock requests | `include/yakogl_drv/tisci_poll.h` |
| `include/hwlayer_am62p/yd_env.h` | the Zephyr side of `struct yd_env` | `include/yakogl_drv/yd_env.h` |
| `include/hwlayer_am62p/am62p_display.h` | the C view of the Rust crate | the AM62P sections of `rust/include/yakogl_drivers.h` |
| `drivers/display_am62p_dss.c` | DSS shim | `drivers/display/display_am62p_dss_rust.c` |
| `drivers/dsi_cdns.c` | DSI shim | `drivers/mipi_dsi/dsi_cdns_rust.c` |
| `drivers/bridge_sn65dsi8x.c` | bridge shim | `drivers/display/bridge_sn65dsi8x.c` |
| `drivers/yd_zephyr.c` | `struct yd_env` on Zephyr | `drivers/common/yd_zephyr.c` |
| `drivers/tisci_zephyr.c` | `tisci.h` on Zephyr's TISCI driver | `lib/tisci_zephyr/tisci_zephyr.c` |
| `rust/` | crate `am62p-display` | the AM62P parts of `rust/` (crate `yakogl-drivers`) |
| `docs/am62p-display-dump-linux.txt`, `docs/am62p-display-allow.txt` | the register dump of Linux's display and the allow list the golden test reads | `docs/` of the same names |
| `docs/sn65dsi83-golden-linux-2026-09-21.txt` | the SN65DSI83 section of `src/display/golden-linux-2026-09-21.txt` | that file, the bridge's section only |

## How an image links it

The crate is an rlib with no panic handler, and this module does not build
it. An image links it through `libcomposition_engine.a` of
`crates/composition-ffi-staticlib` with the `am62p-display` feature:

```sh
cargo build --locked --release -p composition-ffi-staticlib \
    --no-default-features --features panic-handler,am62p-display \
    --target armv7r-none-eabihf
```

Two Rust static libraries in one image would bring two copies of `core` and
two panic handlers; one library that carries both crates does not.
`tests/board/am62p_r5f` builds it this way.

## What was changed from yakogl

Names, so that the module can sit next to yakogl's in one build (the R5F
board target of this repository extends yakogl's board and SoC, so yakogl's
module is loaded too):

- compatibles `yakogl,*` → `hwlayer,*`;
- Kconfig `YAKOGL_DRV_DSS_AM62P*` → `HWLAYER_AM62P_DSS*`,
  `YAKOGL_DRV_DSI_CDNS_J721E*` → `HWLAYER_AM62P_DSI*`,
  `YAKOGL_DRV_SN65DSI8X*` → `HWLAYER_AM62P_SN65DSI8X*`, the log level of
  `yd_zephyr.c` → `HWLAYER_AM62P_DISPLAY_LOG_LEVEL` (log module
  `am62p_display`);
- headers `<yakogl_drv/…>` → `<hwlayer_am62p/…>`, `tisci_poll.h` →
  `tisci.h`, the functions `yakogl_drv_tisci_*` → `hwlayer_am62p_tisci_*`.
  The applications' API (`am62p_dss_*`, `sn65dsi8x_*`) and the Rust entry
  points (`yd_*`) keep their names.

32-bit:

- Kconfig: no `depends on ARM64`; CMake: no Rust build and no 64-bit check
  (the library comes from `composition-ffi-staticlib`, above).
- `rust/src/ffi/am62p.rs` and `rust/src/env.rs`: the layout assertions of the
  structures that hold pointers (`DssData`, `YdCdnsDsiData`, `YdEnv`) are
  `#[cfg(target_pointer_width = "64")]` with yakogl's values, and a
  `#[cfg(target_pointer_width = "32")]` set was added with the values the
  compiler gives for `armv7r-none-eabihf`: `DssData` 168 bytes,
  `YdCdnsDsiData` 56, `YdEnv` 28 (every offset in the source). The
  structures themselves are unchanged. The pointer-free structures have the
  same layout on both and keep one set of assertions.
- `include/hwlayer_am62p/am62p_display.h`: yakogl's header ends in
  `#error "LP64 targets only"`. This one has the LP64 assertions and an
  ILP32 set with the numbers above, and stops at any other width.

Taken out:

- the panic handler (`rust/src/lib.rs`) and its C hook `yd_panic`
  (`drivers/yd_zephyr.c`): the image's one handler is
  `composition-ffi-staticlib`'s;
- everything of yakogl's crate and header that is not the AM62P display
  path (other SoCs, the GPU, the board record writer); `rust/src/ffi.rs`,
  `ip/mod.rs`, `soc/mod.rs` list only the modules copied;
- yakogl's TISCI power-on list and its secure proxy patch
  (`YAKOGL_DRV_TISCI_POWER_ON`, `YAKOGL_DRV_MBOX_TI_SECURE_PROXY_TAIL_FIX`).

Added:

- `CONFIG_HWLAYER_AM62P_DISPLAY_TISCI` (`depends on TISCI`): without it the
  DSS and DSI shims compile no TISCI call and take the hardware as already
  powered and clocked, as they already did for a node without a `tisci`
  phandle. yakogl's shims always called the `tisci` functions, whose only
  implementation needs Zephyr's TISCI driver.
- `rust/Cargo.toml` is new (crate `am62p-display`, no dependencies,
  `unsafe_op_in_unsafe_fn = "deny"`), with the workspace's version, license
  and minimum Rust version (1.83, `docs/msrv.md`; yakogl's is 1.88). For
  that, the five calls of `is_multiple_of` (stable since 1.87) are written
  as `%` tests: `ip/ti_dss7.rs` (two; the divisor is 2 or 4, never 0),
  `ip/cdns_dsi.rs`, `model.rs`, `model_am62p.rs`.
- A line in each copied file's header comment naming its source and this
  README.
- `docs/am62p-display-dump-linux.txt`: the host name in the comment that
  records the kernel (`uname -a`) reads `verdin-am62p-<serial>` (yakogl's
  copy has the serial zeroed), because this repository keeps no board host
  names. Only a comment line changed; the golden test reads the same data.

## TISCI

On the MCU R5F, Zephyr's TISCI driver gets no answer: the response thread of
the secure proxy has no interrupt on that core, and Zephyr's secure proxy
driver (v4.5.0) waits for one. The R5F board target of this repository has
no TISCI node, so `CONFIG_HWLAYER_AM62P_DISPLAY_TISCI` is off there and the
drivers rely on Linux having powered and clocked the display path. Whether
that holds on the remoteproc route has not been measured.

## Verification

Host (2026-12-13): `cargo test -p am62p-display` (74 tests, yakogl's),
`cargo clippy -p am62p-display --all-targets -- -D warnings` on the host and
for `armv7r-none-eabihf`, `cargo fmt --check`. The C header's assertions
compile with clang for `armv7r-none-eabihf` and `aarch64-none-elf`.

Not done: no board run. The 32-bit numbers are what the compiler lays out,
and the C header agrees with them; that the drivers then behave on the R5F as
on the A53 is not shown by anything here.
