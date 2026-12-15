# Zephyr main `e53873cbd0ef` vs `v4.5.0`: what the i.MX95 M7 programs use

Status: **read from source (v4.5.0 / e53873cbd0ef, read 2026-12-15)**. Nothing
here was run on a board; no board was used. Only `git diff` between the two
Zephyr commits (and between the two `hal_nxp` pins) was read.

## Why

The i.MX95 M7 programs were built on 2026-11-28 to 11-30 against Zephyr `main`
`e53873cbd0ef45d63ef9ded1a45d10717e7c71d7` (committed 2026-11-27, `VERSION`
4.5.99, `git describe`: `v4.5.0-5218-ge53873cbd0ef`). The image now carries
`v4.5.0` (`41d10b59730406bbab4ca9f1fbbe9e96aafb4966`, 2026-12-11 workspace at
`/opt/zephyrproject`). `v4.5.0` is an ancestor of `e53873cbd0ef`, 5218 commits
behind it, so every difference below is something v4.5.0 **lacks**, not
something it adds.

## Commits compared

| Name | Commit |
|---|---|
| Zephyr main (old build and doc source) | `e53873cbd0ef45d63ef9ded1a45d10717e7c71d7` |
| Zephyr v4.5.0 (image, host builds) | `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` |
| hal_nxp pinned by main's `west.yml` | `1a8937f3f8dfe5c68f59cc2a0c0c0fccdb096650` |
| hal_nxp pinned by v4.5.0 (image) | `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` (ancestor of the main pin, 41 commits behind) |

Method: Zephyr cloned blobless into `$CONNECTED_DEPS_DIR/zephyr-git`, hal_nxp
into `$CONNECTED_DEPS_DIR/hal_nxp-git`; `git diff v4.5.0 e53873cbd0ef -- <path>`
per path. For the SoC dtsi the diff is large, so its nodes were parsed per label
and compared node by node. "same" means an empty diff for that path.

## Paths the programs depend on

How the paths were found: `prj.conf`, `boards/*.conf|overlay`, sources and
includes of `tests/board/imx95_m7*`, `tests/board/boards/toradex/verdin_imx95`,
and `zephyr-drivers/imx95_ldb` (module and `samples/probe`).

| # | Path (in Zephyr) | v4.5.0 vs main | Summary of the change | Used by an app or the board? | Effect |
|---|---|---|---|---|---|
| 1 | `soc/nxp/imx/imx9/imx95/` (soc.c, m7/linker, Kconfig.defconfig.mimx95.m7) | **same** | none | all M7 apps (board selects SoC) | none |
| 2 | `soc/nxp/imx/imx9/` (rest) | differs | only `imx943/` (m7_0 cache, multi-level IRQ, NETC power/clock) | not i.MX95 | none |
| 3 | `boards/nxp/imx95_evk/` `imx95_evk_mimx9596_m7.dts`, `_m7_ddr.dts` | differs, **no functional change** | the "sort properties/nodes" style commits (28 Oct) reorder properties and nodes; the `wm8962` codec node moves; text only | the EVK overlays of all apps include these dts; Verdin board is a copy of an older reading of it | none; the board dts is the same hardware description |
| 4 | `boards/nxp/imx95_evk/Kconfig.defconfig` | differs | a comment only (GIC ITS heap default wording, commit `06eadb3517a`); the `imx95_evk_mimx9596_a55*.dts` files also reordered | EVK apps | none |
| 5 | `dts/arm/nxp/imx/nxp_imx95_m7.dtsi` | differs, **no functional change for the apps** | 71 labelled nodes on both sides, none added or removed. 32 nodes only reorder properties (e.g. `reg` moved first). Node order in the file changed (commits `988d2b3fb61`, `c85db27d189`). One content change: `edma1` gains interrupt `<95 0>` (second `interrupts` tuple at the end of its list) | `&dpu` (`reg` 0x4b400000, irq 215 identical), `&mu7`, `&lpuart3`, `&scmi_clk`, `&disp_mix`, `&itcm`, `&dtcm`, `&lptmr1`; `&edma1`/`&edma2` only appear in EVK overlays that disable them | none for the apps. **Line numbers differ**: see "Statements that do not hold" |
| 6 | `dts/arm/nxp/imx/nxp_imx952_m7.dtsi` | differs | same style reorder | not i.MX95 | none |
| 7 | `drivers/display/display_socionext_dpu.c`, `Kconfig.socionext_dpu` | **same** | none (387 lines in both) | scanout, scene (`CONFIG_DISPLAY=y`), samples/probe | none; the single-framebuffer behaviour in M2-03 holds at v4.5.0 |
| 8 | `dts/bindings/display/socionext,dpu.yaml` | **same** | none | overlays set `width`, `height`, `pixel-format`, `display-timings` | none |
| 9 | `dts/bindings/display/` (rest) | differs | new `nxp,dcif.yaml` and other panels (i.MX93 DCIF etc.) | no app | none |
| 10 | `drivers/display/` (rest) | differs | `display_nxp_dcif.c`, new panels, Kconfig entries | no app | none |
| 11 | `drivers/mipi_dsi/dsi_nxp_dwc.c` | **same** | none | the DSI node `&mipi_dsi` stays disabled in all apps; read for the docs only | none |
| 12 | `dts/bindings/mipi-dsi/` | differs | 2 new bindings (+102 lines) | no app | none |
| 13 | `include/zephyr/drivers/display.h` | differs, additive | version 0.10.0 → 0.11.0; adds `PIXEL_FORMAT_NV12` (bit 16, the `PIXEL_FORMAT_BPP` macro gains an NV12 term) and `struct display_timing` plus a timings set/get API (`91c478c02e1`, `1733a31d860`) | scanout and scene call `display_get_capabilities`, `display_write`, `display_blanking_off`, `display_readable`; none uses NV12 or the timing API (no match in the apps' sources) | none. A source that used the main-only timing API would not build on v4.5.0; none does |
| 14 | `include/zephyr/dt-bindings/display/panel.h` | differs, additive | adds `PANEL_PIXEL_FORMAT_NV12` (`0x1 << 16`) | the overlays use `PANEL_PIXEL_FORMAT_ARGB_8888` only | none |
| 15 | `drivers/mbox/mbox_nxp_imx_mu.c`, `Kconfig.nxp_imx`, `dts/bindings/mbox/nxp,mbox-imx-mu.yaml` | **same** | none | `&mu7` (rpmsg echo, engine/latch via `zephyr,mbox-ipm`), MU5 for SCMI | none |
| 16 | `drivers/mbox/` (rest) | differs | esp32, nrf, renesas ra, ti omap, ivshmem | no app | none |
| 17 | `drivers/ipm/` | differs | adds `ipm_ti_k3_rproc.c` and `CONFIG_IPM_TI_K3_RPROC`; `ipm_mbox.c` (the `zephyr,mbox-ipm` wrapper) **same** | `CONFIG_IPM=y`, `zephyr,mbox-ipm` node `mailbox0` in the rpmsg echo overlay; `ipm_send/ipm_register_callback/ipm_set_enabled` | none |
| 18 | `include/zephyr/drivers/ipm.h`, `mbox.h` | same | none (no diff in the compared list) | rpmsg echo | none |
| 19 | `drivers/firmware/scmi/base.c` | differs | `scmi_base_xfer_no_tx()` now returns the SCMI status of the reply as an errno (`586f78339d2`); v4.5.0 returns 0 whatever the status | scmi_probe: `scmi_base_get_platform_info`, `scmi_base_discover_agent` | **behaviour**: on v4.5.0 a refused or unsupported Base request is not reported through the return code; the probe's `err=`/`denied` classification of Base queries may read differently. Builds on both. Not checked on a board |
| 20 | `drivers/firmware/scmi/shmem.c` | differs | main accepts replies shorter than the receive buffer, truncates longer ones, requires at least header + status; v4.5.0 rejects any length mismatch with `-EINVAL` (`59c09ed5526`) | scmi_probe, board SCMI (clock, power) | **behaviour**: replies of a different length than the caller's buffer give `-EINVAL` on v4.5.0. Not checked on a board |
| 21 | `drivers/firmware/scmi/core.c` | differs | main uses `CONFIG_ARM_SCMI_CHAN_SEM_TIMEOUT_USEC` also for the channel-mutex wait (`154ccdce1e7`), and resets the channel semaphore before sending (`0047c805f53`); v4.5.0 keeps a hard-coded 500 us mutex wait and no reset | scmi_probe sets `CONFIG_ARM_SCMI_CHAN_SEM_TIMEOUT_USEC=10000` | the Kconfig symbol **exists** at v4.5.0 (default 500, "wait for a reply"), so the build is unaffected. At v4.5.0 it covers the reply wait only; the 500 us channel-lock wait stays |
| 22 | `drivers/firmware/scmi/Kconfig`, `include/.../scmi/{protocol,util,shmem}.h`, `dts/bindings/firmware/linaro,scmi-optee.yaml`, `scmi/optee.c` | differs, additive | OP-TEE SCMI transport and `SCMI_PROTOCOL_INIT_LEVEL` | none (the i.MX95 transport is `arm,scmi-shmem`) | none |
| 23 | `drivers/firmware/scmi/nxp/` (`cpu.c`, `CMakeLists.txt`, Kconfig) | differs, small | `cpu.c` checks the reply status before reading values; `ALLOW_EMPTY` property dropped (`e8cca8af3cb`). The symbols `ARM_SCMI_NXP_VENDOR_EXTENSIONS`, `NXP_SCMI_CPU_DOMAIN_HELPERS`, `ARM_SCMI_BASE_HELPERS` exist in both | board defconfig, dpu_probe, scmi_probe set them | none for the build |
| 24 | `drivers/clock_control/clock_control_mcux_scmi.c`, `include/zephyr/dt-bindings/clock/imx95_clock.h`, `.../power/imx95_power.h` | **same** | none | `scmi_clk`, `IMX95_CLK_*`, `IMX95_PD_*` in latch, overlay, probe, LDB | none |
| 25 | `dts/bindings/clock/` | differs | unrelated NXP bindings (mcg-lite, sirc, imxrt11xx enet timer, mcxw7x) | none for i.MX95 | none |
| 26 | `drivers/serial/uart_mcux_lpuart.c`, `Kconfig.mcux_lpuart` | differs | async path work (TX_DONE, async RX errors, idle-line config; five commits); `dts/bindings/serial/nxp,lpuart.yaml` **same** | `&lpuart3` as console; the apps use `CONFIG_UART_INTERRUPT_DRIVEN` console, not the async API (`CONFIG_UART_ASYNC_API` is in no conf) | none expected; the interrupt-driven path is not what changed |
| 27 | `subsys/ipc/open-amp/resource_table.{c,h}` | differs | RAM-console trace entry on 64-bit (`280b4de7820`); table marked `__used` against LTO (`d76617107d4`) | rpmsg echo, engine/scanout rpmsg log (`<resource_table.h>`, `rsc_table_get`) | none: the 32-bit M7 and `CONFIG_RAM_CONSOLE` off take the unchanged branch |
| 28 | `modules/openamp`, `modules/Kconfig.open-amp`, `subsys/ipc/open-amp/Kconfig` | **same** | none; `OPENAMP_MASTER`, `OPENAMP_WITH_DCACHE`, `OPENAMP_COPY_RSC_TABLE`, `OPENAMP_RSC_TABLE_NUM_RPMSG_BUFF` exist in both | rpmsg echo and `imx95_m7` conf | none |
| 29 | `subsys/ipc/rpmsg_service/rpmsg_backend.c` | differs, small | `K_THREAD_STACK_*` → `K_KERNEL_STACK_*` for the IPM work-queue stack (`300a4393b7a`) | engine/imx95_m7 with the rpmsg log through the service | none |
| 30 | `samples/subsys/ipc/openamp_rsc_table/boards/imx95_evk_mimx9596_m7.{overlay,conf}` | differs (overlay), conf same | the `mailbox0` node moves above its neighbour in the overlay; content (`&mu7 1` tx and rx) unchanged | the rpmsg overlays in the repository follow it | none |
| 31 | `include/zephyr/cache.h` | **same** | `include/zephyr/arch/cache.h` differs in doc comments only (`f36db1a0ed7`) | `sys_cache_data_flush_range` in latch, overlay, scene | none |
| 32 | `arch/arm/core/cortex_m/` | differs | new context-switch code (`arm-m-switch.c`), `fault.c`, `fpu.c`, `Kconfig` | all M7 apps; scene and engine set `CONFIG_FPU`/`FP_HARDABI`; dpu_probe and scmi_probe use `CONFIG_EXTRA_EXCEPTION_INFO` | no source or Kconfig symbol the apps set is gone; code size and the fault dump text may differ (not measured) |
| 33 | `drivers/pinctrl/pinctrl_imx.c` | **same** | none | `lpuart3_default` in the Verdin board | none |
| 34 | `west.yml` | differs | module pins: hal_nxp `a8b437ef` → `1a8937f3`; every other module moves too | all apps (HAL); the Verdin board's pinctrl and `fsl_dpu.h` readers | see next table |

## hal_nxp (pinned by west.yml)

| Path in hal_nxp | v4.5.0 pin (`a8b437ef`) vs main pin (`1a8937f3`) | Used by |
|---|---|---|
| `dts/nxp/imx/pinctrl/mimx9596avzxn-pinctrl.dtsi` | **same** | Verdin board (`mimx9596avzxn-pinctrl.dtsi`, `lpuart3_default`) |
| `mcux/mcux-sdk-ng/drivers/dpu/`, `dpu_1/`, `dpu_irqsteer/`, `mu/`, `devices/i.MX/i.MX95/` | **same** (empty diff) | dpu_probe, latch, overlay (`fsl_dpu.h` register types), MU; docs cite `drivers/dpu_1/fsl_dpu.{c,h}` at `1a8937f3`: the file is present and identical at `a8b437ef` |
| the rest of hal_nxp | differs (1546 files, other families) | no i.MX95 M7 program |

Note: the v4.5.0 image carries a `drivers/dpu/` directory next to `dpu_1/`; the
Zephyr module build selects the one the SoC needs, and the diff for both is empty.

## Result for the apps

- **Build-relevant (read from source):** every Kconfig symbol, devicetree label
  and header that the ten programs, the Verdin board and `imx95_ldb` name
  exists at v4.5.0. The only deltas an app could trip over are additive
  APIs in main that no app uses (NV12, display timing API, OP-TEE SCMI).
- **Behaviour-relevant (not checked on a board):** the SCMI reply handling in
  `base.c`, `shmem.c`, `core.c` differs. scmi_probe and any app that issues SCMI
  requests through those paths (clock and power queries of latch, overlay, LDB
  probe) get the v4.5.0 handling when built on the image. The probe's output
  classification (`ok/denied/err=`) was designed against the main handling.
- **Unchanged and therefore valid at both:** the `socionext,dpu` driver and
  binding, the DSI driver, the MU mbox driver, `ipm_mbox`, the SCMI clock
  driver, the `imx95_clock.h`/`imx95_power.h` headers, the open-amp module, the
  i.MX95 SoC directory and the hal_nxp DPU/MU/pinctrl files.

## Statements that do not hold at v4.5.0

Docs are not edited here.

1. **Line numbers of `nxp_imx95_m7.dtsi` in docs.** At `e53873cbd0ef`, `mu7` is
   at line 178, `mipi_dsi` at 1010 and `dpu` at 1093. At v4.5.0 they are at 876,
   1063 and 1054. Docs that cite `nxp_imx95_m7.dtsi:1054-1061` (for example
   `docs/imx95-m7-dpu-driver.md`, `imx95-dpu-blit.md`, `imx95-display-resets.md`,
   `imx95-dpu-signature.md`) and `:876-882` (`imx95-m7-mu.md`) match the
   **v4.5.0 layout**, not the file at `e53873cbd0ef` that they name as the source. A reader
   opening the main file at the quoted lines finds other nodes. At v4.5.0 the
   citations are correct. (The properties inside `dpu` are the same in both.)
2. **`docs/imx95-m7-dpu-driver.md` and M2-03 (`docs/open-issues.md`).** The
   claims about the `socionext,dpu` driver (single framebuffer, blocking commit,
   hard-coded base in the ISR, no stop or error path, RGB565/RGB888/ARGB8888 only)
   **hold at v4.5.0**: driver, Kconfig and binding are identical. The wording
   "Zephyr `main` at `e53873cbd0ef`" is true of the source read, but the image
   builds on v4.5.0. Those docs say `VERSION` 4.5.99; the image's is 4.5.0.
3. **Anything that quotes the main-only display API** (version 0.11.0, NV12,
   `struct display_timing`) as available to the apps: it does not exist at v4.5.0.
   The docs read in this item do not make the apps depend on it.
4. **M2-03's note "scanout first ... host-built app"** and the README of
   `tests/board/boards` ("pinned commit `e53873cbd0ef`, `VERSION` 4.5.99") describe
   the old build; builds of 2026-12-15 use v4.5.0, and the Verdin board's
   comment "same as upstream imx95_evk_mimx9596_m7_defconfig" still holds (the
   EVK M7 defconfig is the same at both commits).

No statement about hardware is made.

## Not compared

Zephyr modules other than `hal_nxp` (open-amp, libmetal, cmsis). Their pins
move in `west.yml`; the `modules/openamp` glue in Zephyr is the same, but the
libmetal/open-amp sources behind it were not diffed here. A full v4.5.0 host
build is the other items' evidence, not this document's.
