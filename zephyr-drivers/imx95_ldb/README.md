# i.MX95 LDB / LVDS driver skeleton for Zephyr on the M7 (out-of-tree module)

An out-of-tree Zephyr module with a driver skeleton for the LVDS display
bridge (LDB) of the i.MX95, for Zephyr on the Cortex-M7. It implements part
of the design note [docs/imx95-m7-ldb-driver.md](../../docs/imx95-m7-ldb-driver.md)
(open issue M2-10). The panel values of the sample come from
[docs/imx95-verdin-lvds-panel.md](../../docs/imx95-verdin-lvds-panel.md).

Status (host builds 2026-11-29 and 2026-12-15, latest section below): **built on the host only. This module was not run on
hardware**: not on an EVK, not on the Verdin iMX95, not in an emulator. No
register word below was checked against a device or against the i.MX95
reference manual. Nothing here is a claim that the M7 can own or drive the
display on any board.

It uses upstream Zephyr only. It contains no code from any private or
showcase repository, and no copied Linux code: the register offsets and bit
positions are facts read from the Linux sources named below.

## Layout

| Path | Content |
|---|---|
| `zephyr/module.yml` | module description (name `imx95_ldb`; the module root is this directory, not the repository root) |
| `Kconfig`, `CMakeLists.txt` | `CONFIG_IMX95_LDB`, `CONFIG_IMX95_LDB_HW_ACCESS`, `CONFIG_IMX95_LDB_INIT_PRIORITY` |
| `dts/bindings/display/nxp,imx95-ldb.yaml` | devicetree binding |
| `include/imx95_ldb.h` | API: plan, word builders, prepare / enable / disable |
| `drivers/imx95_ldb.c`, `drivers/imx95_ldb_regs.h` | driver and register definitions |
| `samples/probe/` | sample application with overlays for `imx95_evk/mimx9596/m7` and `verdin_imx95/mimx9596/m7` (the Verdin one is a build aid only) |

The repository's own Zephyr module (`zephyr/` at the repository root, the
composition engine) is separate and is not needed by this one.

## Pinned versions

The same pin as the `tests/board` applications (`scripts/prepare-zephyr.sh`):

| Item | Value |
|---|---|
| Zephyr | `https://github.com/zephyrproject-rtos/zephyr`, tag `v4.5.0`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` |
| Modules | `cmsis`, `cmsis_6`, `hal_nxp` at the revisions of `west.yml` in that tag |
| Zephyr SDK | 1.0.1, toolchain `arm-zephyr-eabi` |
| Register source | NXP linux-imx, `https://github.com/nxp-imx/linux-imx`, tag `lf-6.6.52-2.2.2`, commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` |

The design note cites upstream main commit `e53873cbd0ef45d63ef9ded1a45d10717e7c71d7`
for some Zephyr-side facts. This module was built at `v4.5.0` only.

## Build

Prepare the workspace and SDK as [docs/zephyr-workspace.md](../../docs/zephyr-workspace.md)
describes, with `ZEPHYR_BASE` pointing at the `zephyr` directory of that
workspace. Then, from the repository root:

```sh
west build -b imx95_evk/mimx9596/m7 zephyr-drivers/imx95_ldb/samples/probe \
    -- -DZEPHYR_EXTRA_MODULES=$PWD/zephyr-drivers/imx95_ldb
```

Add `-d <build-dir>` to keep the build tree out of the repository, and
`-DZEPHYR_SDK_INSTALL_DIR=<sdk>` after `--` if the SDK is not registered.
To compile the register-writing path as well (compile check only), add
`-DCONFIG_IMX95_LDB_HW_ACCESS=y` after `--`.

`imx95_evk/mimx9596/m7` is the only i.MX95 M7 board target in upstream
Zephyr at the pin. The Verdin target `verdin_imx95/mimx9596/m7` comes from this
repository (`-DBOARD_ROOT=$PWD/tests/board`); see "Host build 2026-12-15"
below for its command. Its sample overlay is a build aid only: Linux drives
the panel on the Verdin.

Host build results, EVK (2026-11-29, history; pinned versions above, both without compiler
warnings from this module):

| Configuration | Result | FLASH (ITCM) | RAM (DTCM) |
|---|---|---|---|
| default (`CONFIG_IMX95_LDB_HW_ACCESS=n`) | builds | 28,668 B of 256 KiB | 5,224 B of 256 KiB |
| `-DCONFIG_IMX95_LDB_HW_ACCESS=y` | builds | 28,968 B of 256 KiB | 5,224 B of 256 KiB |

CI does not build this module.

## Host build 2026-12-15 (Zephyr v4.5.0, host build, not run on any board)

Host build only. Nothing was run on any board or emulator; no hardware result.

| Item | Value |
|---|---|
| Zephyr | `git -C /opt/zephyrproject/zephyr describe --long`: `v4.5.0-0-g41d10b59730` (VERSION 4.5.0) |
| Zephyr SDK | Zephyr SDK 1.0.1 (`/opt/zephyr-sdk-1.0.1`), west `/opt/zephyr-venv/bin/west` |

Verdin command (run from the workspace, `/opt/zephyrproject`; `<repo>` is the
repository, `<build-dir>` a directory outside the tracked tree):

```sh
west build -p always -b verdin_imx95/mimx9596/m7 -d <build-dir> \
    <repo>/zephyr-drivers/imx95_ldb/samples/probe -- \
    -DBOARD_ROOT=<repo>/tests/board \
    -DZEPHYR_EXTRA_MODULES=<repo>/zephyr-drivers/imx95_ldb \
    -DZEPHYR_SDK_INSTALL_DIR=$ZEPHYR_SDK_INSTALL_DIR
```

The EVK command is the one under "Build" above (with `-p always -d <build-dir>`).

| Target | Configuration | Exit | FLASH | RAM |
|---|---|---|---|---|
| `verdin_imx95/mimx9596/m7` | default | 0 | 27,592 B | 5,224 B |
| `verdin_imx95/mimx9596/m7` | `-DCONFIG_IMX95_LDB_HW_ACCESS=y` | 0 | 27,888 B | 5,224 B |
| `imx95_evk/mimx9596/m7` | default | 0 | 28,668 B | 5,224 B |
| `imx95_evk/mimx9596/m7` | `-DCONFIG_IMX95_LDB_HW_ACCESS=y` | 0 | 28,968 B | 5,224 B |

No compiler warnings in any of the four builds. In each, `drivers/imx95_ldb.c`
was compiled from the module (`modules/imx95_ldb/.../drivers/imx95_ldb.c.obj`
in the build tree); the sample links against it. The EVK results equal the
2026-11-29 record above, byte for byte.

Verdin: without an LDB node `CONFIG_IMX95_LDB` is off, the module is not
compiled and the sample fails on `#include <imx95_ldb.h>`. The sample
therefore has `samples/probe/boards/verdin_imx95_mimx9596_m7.overlay`, which
includes the EVK overlay: that overlay uses only the SoC dtsi nodes (`dpu`,
`scmi_clk`, `disp_mix`), none a board label, so no display label was added to
the Verdin board. The Verdin overlay only makes the sample compile; it makes
no claim that the M7 may own the display on the Verdin (Linux drives it).
FLASH is smaller than on the EVK because the Verdin board has fewer
peripherals.

## What the driver does

At init it reads the devicetree instance and computes a *plan*: the register
words of the LVDS route for one single-link channel. Init touches no
hardware. `imx95_ldb_get_plan()` returns the plan.

With `CONFIG_IMX95_LDB_HW_ACCESS=n` (the default, and what the sample uses)
the driver contains no register access and no SCMI call;
`imx95_ldb_prepare()`, `imx95_ldb_enable()` and `imx95_ldb_disable()` return
`-ENOTSUP`.

With `CONFIG_IMX95_LDB_HW_ACCESS=y` the three calls are compiled. They follow
the order of the design note, section 5.3:

1. `imx95_ldb_prepare()` (before the display controller starts): enable the
   `apb` clock; read the `ldbpll` rate and return `-ERANGE` unless it is
   7 x the pixel clock; write the LDB control word 0; write the PHY control
   word; open the clock gates of the channel; select the LDB PLL as the
   display engine clock; put the pixel interleaver in bypass.
2. `imx95_ldb_enable()` (after the display controller runs): pixel link
   `VALID`, then `ENABLE`; PHY power-on (bandgap, 20 us, channel enable,
   10 us); write the LDB control word once.
3. `imx95_ldb_disable()`: the reverse, following the Linux disable functions.

The caller decides when to call them. The driver is not hooked into Zephyr's
display API or into the `socionext,dpu` driver.

### Devicetree

One node, compatible `nxp,imx95-ldb`, with two `reg` blocks named `lvds` (the
LVDS CSR) and `dispmix` (the display-mix CSR), a phandle `nxp,dc` to the
display controller, and one enabled channel child (`data-mapping`,
`data-width`, optional PHY tuning). Timings and sync polarity are read from
the `display-timings` child of the `nxp,dc` node, as `nxp,mipi-dsi-dwc` does.
See the binding for every property.

### Sample

`samples/probe` instantiates the driver on `imx95_evk/mimx9596/m7` with the
typical timings of the Toradex 10.1" LVDS panel, original revision
(1280 x 800, 71.1 MHz, both syncs active low, 24-bit SPWG, channel 0). It
prints the plan, checks the word builders against words computed by hand from
the Linux bit positions, and prints the result of `imx95_ldb_prepare()`
(`-ENOTSUP`). It reads and writes no display register. The `dpu` node stays
disabled.

For that overlay the plan is (computed by hand from the definitions, **not**
captured from a run):

| Word | Value |
|---|---|
| LDB PLL rate needed | 497 700 000 Hz (7 x 71 100 000) |
| LVDS CSR + 0x0, bits to clear | `0x0000000b` (PHY divide-by-2, channel 0 gate, DI0 gate) |
| LVDS CSR + 0x4, LDB control | `0x00082221` |
| LVDS CSR + 0x8, PHY control before power-on | `0x00001070` |
| display-mix CSR + 0x0, mask / value | `0x00000003` / `0x00000002` |
| display-mix CSR + 0x8, pixel link `VALID` / `ENABLE` | `0x00000002` / `0x00000001` |

497.7 MHz is also the `ldbpll` rate recorded on the board under Linux on
2026-11-27 (design note, section 3.5); that is a statement about Linux, not
about this driver.

The sample overlay does not disable the other EVK peripherals. Before any
board run it would need the same peripheral disables as
`tests/board/imx95_m7/boards/imx95_evk_mimx9596_m7.overlay`.

## Implemented versus the design note

| Design note item | State here |
|---|---|
| L2 binding (`nxp,imx95-ldb`, channel child-binding) | implemented, as one node with two `reg` blocks instead of a separate `nxp,imx95-dispmix-csr` node. No node was added to any dtsi; the sample overlay defines it |
| L3 control word builder (mode, width, JEIDA/SPWG, polarity) | implemented for a single link; checked by the sample against hand-computed words. No host unit test with a mock MMIO |
| L3 PHY sequence, clock-gate bits | implemented behind `CONFIG_IMX95_LDB_HW_ACCESS`; compiled, never run |
| L4 pixel link, `CLOCK_CTRL`, interleaver bypass | implemented behind `CONFIG_IMX95_LDB_HW_ACCESS`; compiled, never run. The interleaver's own register block (reset, polarity) is not touched |
| L5 SCMI clocks | partly: `apb` is enabled and the `ldbpll` rate is read back and compared. **The PLL rate is not set**, and `LDBPLL_VCO` is not handled |
| L5 `PD_DISPLAY` power-on | not implemented. The overlay carries `power-domains = <&disp_mix>`; the driver does not act on it |
| L6 chaining with the DPU | only the `nxp,dc` phandle and the timing/polarity read. No init ordering, no hook in the DPU driver, no display API |
| L7 panel and backlight overlay for the Verdin | not implemented (the sample has the panel timings only; no backlight. The Verdin sample overlay is a build aid, not a panel overlay) |
| L8 dual-link (split) mode | not implemented; a second enabled channel is a build error |
| L9 board-test app under `tests/board/` | not implemented; `samples/probe` is a plan printer inside this module |
| L1 reference-manual check, L10 bring-up, L11 upstreaming | not done |

Re-applying the configuration after a `PD_DISPLAY` power cycle (design note,
section 4.2) is left to the caller: call `imx95_ldb_prepare()` and
`imx95_ldb_enable()` again.

## TODOs and their open questions

| TODO | Open question |
|---|---|
| PHY channel-enable bit (`nxp,phy-ch-en-bit`, no default) | Linux uses `BIT(id)` with `id` from a child of the PHY node; which `id` the i.MX95 uses was not read, and bit 1 is `DISABLE_LVDS`. Without the property `imx95_ldb_enable()` returns `-ENOTSUP` |
| DPU stream feeding the LDB (`nxp,dpu-stream`, default 0) | Linux routes stream 0 to channel 0; the MCUX example uses display index 1 for LVDS; the Zephyr DPU driver hard-codes one base. Design note, section 3.4 |
| Setting the LDB PLL | the form of the `set_rate` argument of Zephyr's SCMI clock driver must be checked first, and the VCO/PLL pair for a pixel clock was not read. Design note, section 4.1 and 3.5 |
| Who may switch `PD_DISPLAY`, the display clocks and the CSR registers from the M7 | the System Manager and TRDC question of the design note, section 4 and 6; it gates everything |
| Enable order against the DPU | whether the hardware accepts the order of section 5.3 is not known |
| PHY wait times | Linux waits 15-20 us and 5-10 us, the MCUX driver 100 ms; which the PHY needs was not read |
| Interleaver reset | Linux resets the interleaver channel at probe and in `mode_set`; whether that is required in bypass was not read |
| 18-bit panels | which block truncates the bits was not read; only the width bit is set |
| `PIXEL_INTERLEAVER_CTRL` offset 0x4 | taken from the design note's reading; `imx95-pixel-interleaver.c` was not re-read for this module |
| Position of the pixel-link disable in `imx95_ldb_disable()` | Linux's bridge-chain order was not read |

## Register sources

Every offset and bit in `drivers/imx95_ldb_regs.h` names the Linux file it
was read from, at the linux-imx pin above: `drivers/gpu/drm/bridge/imx/imx95-ldb.c`,
`imx-ldb-helper.h`, `imx95-pixel-link.c`, `drivers/phy/freescale/phy-fsl-imx8mp-lvds.c`
and `drivers/clk/imx/imx95-blk-ctrl.c`. The block base addresses in the
sample overlay are those of the design note (section 3). The SCMI clock IDs
come from Zephyr's `include/zephyr/dt-bindings/clock/imx95_clock.h` at the
Zephyr pin.

The board runs a Toradex 6.6.157 kernel; that its tree has the same register
layout as `lf-6.6.52-2.2.2` is inferred in the design note, not read.

## Licence

Apache-2.0, as the repository's `LICENSE`.
