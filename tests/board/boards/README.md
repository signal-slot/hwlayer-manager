# Out-of-tree Zephyr boards

This directory is a Zephyr `BOARD_ROOT`. It holds board definitions that
upstream Zephyr does not have. It is not an application.

| Board target | Directory | What it is |
|---|---|---|
| `verdin_imx95/mimx9596/m7` | [toradex/verdin_imx95/](toradex/verdin_imx95/) | Cortex-M7 of the Toradex Verdin iMX95, running from TCM |
| `verdin_am62p/am62p54/mcu_r5f0_0` | [toradex/verdin_am62p/](toradex/verdin_am62p/), with [../dts/arm/ti/](../dts/arm/ti/) and [../soc/](../soc/) | MCU Cortex-R5F of the Toradex Verdin AM62P, loaded by Linux remoteproc. An extension of yakogl's `verdin_am62p` board: see [`verdin_am62p`](#verdin_am62p-the-mcu-r5f-target) below |

Status of `verdin_imx95` (2026-11-28): **host build only, not run on any
board.** Nothing of it has been loaded on a Verdin iMX95. Every statement
about run time below is read from source or inferred, not measured.

Status of `verdin_am62p/am62p54/mcu_r5f0_0` (2026-12-11): **host build only,
not run on any board** in its present form. Its section is at the end.

## Use

Zephyr searches `<BOARD_ROOT>/boards/<vendor>/<board>/`, so the board root
is `tests/board` (the parent of this directory), not this directory:

```sh
cd "$ZEPHYR_WORKSPACE"
west build -p always -b verdin_imx95/mimx9596/m7 -d <build-dir> <repo>/tests/board/imx95_m7 \
    -- -DBOARD_ROOT=<repo>/tests/board -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

Use a build directory outside `/tmp` and outside the tracked tree (for
example `<repo>/target/...`, which is git-ignored, or `$TMPDIR`).

The artefact for Linux remoteproc is `<build-dir>/zephyr/zephyr.elf`. There
is no `west flash` runner (see `board.cmake`).

## Pinned sources

| Item | Value |
|---|---|
| Zephyr | <https://github.com/zephyrproject-rtos/zephyr>, commit `e53873cbd0ef45d63ef9ded1a45d10717e7c71d7` (build string `v4.5.0-5218-ge53873cbd0ef`, `VERSION` 4.5.99). The same commit as [../imx95_m7/README.md](../imx95_m7/README.md) |
| Derived from | `boards/nxp/imx95_evk/` at that commit: `board.yml`, `Kconfig.imx95_evk`, `imx95_evk_mimx9596_m7.dts`, `imx95_evk-pinctrl.dtsi` (`lpuart3_default` only), `imx95_evk_mimx9596_m7_defconfig`, `imx95_evk_mimx9596_m7.yaml`, `board.cmake` |
| SoC files used unchanged | `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`, `soc/nxp/imx/imx9/imx95/` |
| hal_nxp | `1a8937f3f8dfe5c68f59cc2a0c0c0fccdb096650` (pinctrl file `dts/nxp/imx/pinctrl/mimx9596avzxn-pinctrl.dtsi`) |
| Zephyr, host build 2026-12-15 | release tag `v4.5.0` (`v4.5.0-0-g41d10b59730`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`) in the image workspace `/opt/zephyrproject`, beside the old pin above; hal_nxp `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` |
| Zephyr SDK | 1.0.1, `arm-zephyr-eabi`, GCC 14.3.0, binutils 2.43.1 |

Repository notes the choices come from (each pins its own sources):
[imx95-verdin-zephyr-board.md](../../../docs/imx95-verdin-zephyr-board.md)
(what a Verdin board needs),
[imx95-m7-console.md](../../../docs/imx95-m7-console.md) (console UART),
[imx95-verdin-bsp-src.md](../../../docs/imx95-verdin-bsp-src.md) (Toradex
kernel DT, SM logical machines),
[imx95-m7-verdin-bsp.md](../../../docs/imx95-m7-verdin-bsp.md) (M7 memory map).

## `verdin_imx95`: what differs from `imx95_evk/mimx9596/m7`, and why

Tags: **read from source** (pinned file or a repository note that tags it
so), **inferred** (my deduction).

| Item | EVK M7 target | `verdin_imx95` M7 target | Why | Tag |
|---|---|---|---|---|
| Targets | A55, A55 SMP, M7, M7 `ddr`, M7 `flash` | M7 (TCM) only | Only the M7 next to Linux is in scope. `ddr` uses `0x80000000` 42 MiB, but Linux on the Verdin reserves only 16 MiB (`m7_reserved`) there; `flash` uses the EVK NOR | read from source (Verdin DT in imx95-verdin-bsp-src.md); scope: inferred |
| Identity | `nxp,imx95_evk`, "NXP i.MX95 EVK board" | `toradex,verdin-imx95`, "Toradex Verdin iMX95 (Cortex-M7)" | own board | inferred |
| SoC part | `MIMX9596AVZXN` | same | the only i.MX95 part with a pinctrl file in hal_nxp at the pin. Whether the Verdin module uses that package is **not checked** | read from source (hal_nxp listing); fit: not checked |
| Memory | `zephyr,flash = &itcm` (`0x0`, 256 KiB), `zephyr,sram = &dtcm` (`0x20000000`, 256 KiB) | same | These are the M7-side TCM addresses that the Linux `imx_rproc` table maps for the M7, so remoteproc can load the ELF without a DDR carve-out | read from source (imx95-verdin-zephyr-board.md §3); match: inferred |
| Console | `lpuart3`, 115200, pads `GPIO_IO14` (TX) / `GPIO_IO15` (RX) | same | NXP's EVK SM config gives `LPUART3` and both pads to the M7 logical machine (LM1), and the Verdin/Mallow Linux DT does not use `lpuart3`. **Caveat:** on the Verdin these pads are UART_2 CTS/RTS (SODIMM 143/141), which Linux on Mallow muxes for `lpuart8`; whether Mallow routes them to a header is unknown; the Toradex SM config was not read. Expect no M7 UART output on Mallow until that is settled; the remoteproc trace buffer is the planned log path (imx95-m7-console.md §6) | read from source (EVK SM cfg, Verdin DT, datasheet, as cited in imx95-m7-console.md); outcome: inferred |
| `lpuart5` | enabled | disabled (SoC default) | EVK-only second UART | inferred |
| System timer | `lptmr1` (32768 Hz, clock `IMX95_CLK_LPTMR1` over SCMI), 1024 ticks/s | Cortex-M SysTick at the 800 MHz core clock, 1000 ticks/s (`zephyr,system-timer` deleted from `chosen`) | SysTick is inside the core and needs no System Manager resource; LPTMR1 needs a clock and ownership that the Verdin SM may not grant | read from source (`Kconfig.defconfig.mimx95.m7`); SM part: inferred |
| SCMI (`mu5`, `scmi_shmem0`) and defconfig | `ARM_SCMI`, `ARM_SCMI_NXP_VENDOR_EXTENSIONS`, `MBOX`, `MBOX_INIT_PRIORITY=0`, `CLOCK_CONTROL`, `SERIAL`, `UART_CONSOLE`, `UART_INTERRUPT_DRIVEN`, `CONSOLE`, `XIP` | same | The LPUART3 clock and pin mux are SCMI requests to the System Manager. That the Verdin SM exposes the same SCMI channel to the M7 is not read | read from source; Verdin SM: not read |
| `mu7` (rpmsg mailbox) | disabled | disabled | Linux on the Verdin uses `mu7` for the M7 remoteproc node; an application that wants rpmsg enables it in its own overlay, as `tests/board/imx95_m7` does for the EVK | read from source (Verdin DT) |
| Ethernet (`emdio`, `enetc_psi0`, `enetc_ptp_clock`), CAN (`flexcan1`, `can_phy1`, `zephyr,canbus`), FlexSPI NOR (`flexspi`, `ext_flash_ctrl`, `zephyr,flash-controller`), `lpi2c2/4/5/6/7` with the PCAL6408/PCAL6416 expanders and the WM8962 codec, `lpspi1`, `sai3`/`sai3_2`, PDM, `tpm2`, `tstmr2`, `edma1/2`, `gpio2..5`, `sar_adc`, `wdog5`, aliases `watchdog0`, `i2s-tx`, `i2s-codec-tx` | enabled | not present / disabled (SoC default) | EVK carrier parts. On the Verdin they are absent or owned by Linux; enabled drivers would probe at boot and ask the SM for pads and clocks the M7 may not own (upstream `soc.c` also sets the FlexCAN clock for each enabled FlexCAN node) | inferred (imx95-verdin-zephyr-board.md §5) |
| Display: `dpu`, `mipi_dsi`, `disp_irqsteer`; labels `zephyr_dpu`, `zephyr_mipi_dsi`, `display_i2c` | disabled; labels present | disabled; **no labels** | Display stays off. In NXP's EVK SM config the DPU, LVDS, DSI and DISPLAYMIX belong to the A55 machine, and Linux drives the panel on this board. Upstream Zephyr has no LVDS/LDB node. Without the labels, display samples and shields do not attach to this board by accident | read from source (imx95-verdin-bsp-src.md §2, imx95-verdin-zephyr-board.md §2) |
| `board.c` | empty `board_init()` | none | it does nothing | read from source |
| `Kconfig`, `Kconfig.defconfig` | NXP common SPSDK/DDR options; CAN/PCA init priorities | none | EVK boot-image and CAN options do not apply | read from source |
| Runner (`board.cmake`) | `spsdk` (EVK `flash.bin`), `jlink` for A55 | none | The M7 image is loaded by Linux remoteproc (`scripts/imx95-m7-rproc.sh`) | read from source |
| Twister (`.yaml`) | `supported`: adc, can, counter, dma, gpio, i2c, eth, ptp, pwm, spi, uart, watchdog | `supported`: uart | only the console is enabled | inferred |
| Resource table | linker hook only (`CONFIG_OPENAMP_RSC_TABLE`) | same, no table in the board | The table is application code; the Verdin `rsc_table` region is `0x88220000`, the same as the EVK overlay in `tests/board/imx95_m7` | read from source |

## Host build result

Built 2026-11-28 on an x86_64 Linux host with the pins above:

```sh
west build -p always -b verdin_imx95/mimx9596/m7 -d <repo>/target/zephyr-verdin-imx95-m7 \
    <repo>/tests/board/imx95_m7 \
    -- -DBOARD_ROOT=<repo>/tests/board -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

Result: builds, no compiler or devicetree warnings. CMake reports
`Board: verdin_imx95, qualifiers: mimx9596/m7` and takes the dts from this
directory. Memory report as printed by the link:

```
Memory region         Used Size  Region Size  %age Used
           FLASH:       26724 B       256 KB     10.19%
             RAM:        8324 B       256 KB      3.18%
            ITCM:           0 B       256 KB      0.00%
        IDT_LIST:           0 B        32 KB      0.00%
```

`FLASH` is the ITCM image (code, read-only data, initialised-data copy) and
`RAM` is DTCM, as for the EVK target. The `ITCM` row is the separate
`itcm` memory-region section, which this program does not use.

Configuration of that build (from the generated `.config`):
`CONFIG_CORTEX_M_SYSTICK=y`, `CONFIG_SYS_CLOCK_HW_CYCLES_PER_SEC=800000000`,
no OpenAMP (the application's rpmsg settings are in
`tests/board/imx95_m7/boards/imx95_evk_mimx9596_m7.conf`, which applies only
to the EVK target), so `CONFIG_HWLM_RPMSG` is off and the program prints its
report on the console UART only. `CONFIG_HWLM_DPU_PROBE` is off. Of the
peripherals the EVK board enables, only `lpuart3` is enabled here; the SCMI
transport nodes come from the SoC dtsi unchanged.

Cross-check, also 2026-11-28, on a second x86_64 host whose workspace is the
`v4.5.0` tag (CMake prints `build: v4.5.0`), not the pinned commit, with the
same SDK 1.0.1 and the same command: builds, no warnings, CMake again takes
the dts from this directory. Memory report:

```
Memory region         Used Size  Region Size  %age Used
           FLASH:       26380 B       256 KB     10.06%
             RAM:        8316 B       256 KB      3.17%
            ITCM:           0 B       256 KB      0.00%
        IDT_LIST:           0 B        32 KB      0.00%
```

So the board files also build at the `v4.5.0` release that
[docs/zephyr-workspace.md](../../../docs/zephyr-workspace.md) pins. The size
difference (344 B ITCM, 8 B DTCM) comes from the Zephyr revision; nobody
compared the two builds further. A third x86_64 host, also 2026-11-28, with
a fresh workspace from `scripts/prepare-zephyr.sh` (`v4.5.0`, SDK 1.0.1) and
the same command, gave the same `v4.5.0` numbers (FLASH 26380 B, RAM 8316 B),
no compiler or devicetree warnings.

For comparison, `tests/board/imx95_m7/README.md` records 27,180 B ITCM and
8,364 B DTCM for the EVK target with `CONFIG_HWLM_RPMSG=n`.

### Host build 2026-12-15 (Zephyr v4.5.0, host build, not run on any board)

Zephyr `v4.5.0` (`v4.5.0-0-g41d10b59730`), hal_nxp `a8b437ef366f`, Zephyr SDK
1.0.1, x86_64 Linux. The 2026-11-28 record above is kept. **Host build only,
not run on any board.**

```sh
cd /opt/zephyrproject
west build -p always -b verdin_imx95/mimx9596/m7 -d <build-dir> <repo>/tests/board/imx95_m7 \
    -- -DBOARD_ROOT=<repo>/tests/board -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

Result: exit 0, no warning, no change to the board definition. CMake reports
`Board: verdin_imx95, qualifiers: mimx9596/m7`. Memory report: `FLASH` 26,640 B
(10.16%), `RAM` 9,340 B (3.56%), `ITCM` 0 B, `IDT_LIST` 0 B. Other
configurations of this program (DPU probe, rpmsg off, EVK target) are in
[../imx95_m7/README.md](../imx95_m7/README.md).

## Open points

- The Toradex System Manager configuration for the Verdin iMX95: which
  LPUART, pads and SCMI channel the M7 logical machine owns. Until it is read,
  the console choice is the EVK's.
- Whether the Verdin module uses the `MIMX9596AVZXN` package.
- rpmsg for this board: `tests/board/imx95_m7` has no
  `boards/verdin_imx95_mimx9596_m7.{conf,overlay}` yet.
- Nothing here has run on a board.

## `verdin_am62p`: the MCU R5F target

`verdin_am62p/am62p54/mcu_r5f0_0` is the MCU-domain Cortex-R5F of the Toradex
Verdin AM62P (on a Dahlia carrier), started by Linux remoteproc while Linux
runs. Unlike `verdin_imx95` it is not a whole board. The board
`verdin_am62p`, its Cortex-A53 target and the AM62P54 SoC are yakogl's
(public, <https://github.com/signal-slot/yakogl>, `driver/boards/toradex/verdin_am62p`
and `driver/soc/ti/k3`), and the files here extend them (`board.yml`:
`extend: verdin_am62p`; `soc.yml`: `extend: am62p54`). So a build needs three
roots and yakogl's `driver/` Zephyr module:

```sh
cd "$ZEPHYR_WORKSPACE"
west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d <build-dir> <repo>/tests/board/am62p_r5f_hello \
    -- -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=<repo>/tests/board -DDTS_ROOT=<repo>/tests/board \
       -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver" -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

`YAKOGL_DIR` is a checkout of yakogl's `main`, outside this repository. The
board root is the same `tests/board` as for `verdin_imx95`; `SOC_ROOT` and
`DTS_ROOT` are needed in addition because the R5F cluster's SoC files and its
`ti/am62p54_mcu_r5.dtsi` are here too. yakogl's root module (`$YAKOGL_DIR`
itself) is not needed.

### Files and where they come from

| Path under `tests/board` | What it is |
|---|---|
| `boards/toradex/verdin_am62p/` | the board extension: `board.yml`, `Kconfig.verdin_am62p`, the R5F target's `.dts`, `.yaml`, `_defconfig`, `doc/index.rst` |
| `dts/arm/ti/am62p54_mcu_r5.dtsi` | the SoC's MCU R5F device tree, on top of Zephyr's `ti/j722s_mcu_r5.dtsi` |
| `soc/CMakeLists.txt`, `soc/ti/k3/soc.yml` | the cluster `mcu_r5f0_0` added to yakogl's `am62p54` |
| `soc/ti/k3/am62px/` | the R5F boot code: `boot_r5.S` (ATCM springboard that programs the MPU), `soc_r5.c`, `soc_r5_fixups.c` (VIM clean-up, timer set to non-posted mode), `rsc_table.c` (resource table with the RAM console as trace entry), `linker_r5.ld`, `arm_mpu_regions_r5.c` (the map as a table; documentation, not compiled), `boot_marker.h` |

Provenance: all of them were copied from the showcase at `f4e80ed` by #6502,
unchanged. Changed since, in this repository (2026-12-11):

| File | Change | Why |
|---|---|---|
| `dts/arm/ti/am62p54_mcu_r5.dtsi` | `dss1` and `dsi0` name `yakogl,am62p-dss` and `yakogl,cdns-dsi-j721e` (they named `mcui,am62p-dss` and `mcui,cdns-dsi-j721e`); the node `tisci` (`mcui,tisci-poll`) is removed, its numbers kept in a comment | the `mcui,*` bindings and their drivers are the showcase's and are not here; yakogl has the first two bindings and no polling TISCI client |
| `verdin_am62p_am62p54_mcu_r5f0_0.dts` | the bridge is `yakogl,sn65dsi8x` (was `mcui,sn65dsi83-lvds-panel`) with `video-source` and `lvds-termination-ohms = <100>` as in yakogl's A53 target of the same board, and is disabled; `dss1` and `dsi0` are no longer enabled and have no `tisci` phandle; `zephyr,display` is no longer chosen; the `&tisci` block (`power-on-devices = <35 244>`) and the disabled `demo_inputs` node are removed; comments no longer point at the showcase's documents | the plain board builds without a display driver; an application that drives the panel enables the three nodes and chooses the display in its overlay (`tests/board/am62p_r5f/boards/`) |
| `doc/index.rst` | rewritten for this repository | it described the showcase |
| `soc/ti/k3/am62px/rsc_table.c` | the trace entry's name is `r5f_fw_log` (was `mcui_fw_log`) | the name was the showcase's; Linux shows the entry as `trace0` whatever its name |

### What differs from the `verdin_imx95` arrangement

One way is kept: `-DBOARD_ROOT=<repo>/tests/board`. The AM62P target adds
`-DSOC_ROOT` and `-DDTS_ROOT` with the same directory and one module, because
upstream Zephyr has neither the AM62P54 SoC nor the board (yakogl has both).

### Host build result (2026-12-11)

Zephyr `v4.5.0` (`41d10b597304`, CMake prints `build: v4.5.0`), Zephyr SDK
1.0.1 (`arm-zephyr-eabi`, GCC 14.3.0), yakogl `31531fb448ba`, x86_64 Linux.
The command above, with the build directory `<repo>/target/zephyr-am62p-r5f-hello`:

Result: builds (142 of 142 steps), no compiler warning. CMake reports
`Board: verdin_am62p, qualifiers: am62p54/mcu_r5f0_0` and takes the dts from
this directory. The device tree step prints three notes, `compatible
'yakogl,...' has unknown vendor prefix 'yakogl'`, for the disabled display
nodes. Memory report as printed by the link:

```
Memory region         Used Size  Region Size  %age Used
           FLASH:           0 B          0 B
             RAM:       28984 B        12 MB      0.23%
            ATCM:         288 B        32 KB      0.88%
            BTCM:           0 B        32 KB      0.00%
       RSC_TABLE:          16 B        64 KB      0.02%
     RAM_CONSOLE:           0 B        64 KB      0.00%
            DRAM:           0 B        12 MB      0.00%
        IDT_LIST:           0 B        32 KB      0.00%
```

`RAM` is the 12 MiB DDR carve-out at `0x9ba00000` that Linux reserves for the
core; `ATCM` holds the springboard; `RSC_TABLE` is the resource table at
`0x9b900000` (16 bytes: no entry without the RAM console). With
`-DEXTRA_CONF_FILE=ram_console.conf` (the console in the remoteproc trace
buffer) the same application builds too: RAM 27216 B, RSC_TABLE 68 B,
RAM_CONSOLE 64 KB of 64 KB. Zephyr's `samples/hello_world` builds with the
same arguments (RAM 28512 B). Details:
[../am62p_r5f_hello/README.md](../am62p_r5f_hello/README.md).

Built, not run: no image of this board root has been loaded on a board. The
run of 2026-11-30 recorded in `docs/m3-am62p-report.md` used the showcase's
board files and drivers, before they were changed as above.

### Open points

- **No TISCI client for this core, so nothing switches on `MCU_TIMER0`.** The
  copied board file had `power-on-devices = <35 244>` on its TISCI node, with
  the comment "35 = MCU_TIMER0 (Linux marks it reserved and leaves it off)",
  and `soc_r5_fixups.c` says its timer fix-up runs "after the TISCI client
  has powered the timer (device 35)". The client was the showcase's
  (`mcui,tisci-poll`); yakogl has the API (`yakogl_drv/tisci_poll.h`) only on
  Zephyr's interrupt-driven TISCI driver, which this core cannot use (its VIM
  has no secure proxy RX line, by the same copied comment). Whether the
  system timer (`systick_timer`, `ti,am654-timer` at `0x04800000`) ticks
  without that request is **not measured**. If it does not, the kernel prints
  its first lines and never returns from a sleep. Where a polling client goes
  is the owner's decision; none is written here.
- The display path does not build for this core: yakogl's DSS, DSI and bridge
  drivers are built for the Cortex-A53 only
  ([../am62p_r5f/README.md](../am62p_r5f/README.md), "What does not build").
- Device 244 (the second power domain Linux lists for `dss1`) was in the same
  power-on list. yakogl's DSS binding has `tisci-aux-device-ids` for it, which
  needs a TISCI client as well.
- `CONFIG_ARM_MPU=n` in the defconfig, with the MPU programmed once by the
  springboard: read from the copied files, not measured here.
- `main_gpio0_1`, `main_gpio1_0`, `main_i2c1` and the touch controller are
  still enabled in the board file, as copied. Linux owns them on the
  remoteproc route; no driver for them is built unless an application sets
  `CONFIG_GPIO`, `CONFIG_I2C` or `CONFIG_INPUT`.

