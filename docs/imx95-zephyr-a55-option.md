# i.MX95: Zephyr on an A55 logical machine as the display owner

Date of this note: 2026-11-29. Scope: SoW §5.1 / §9 M2 (WP3), the question
"which core owns the DPU". The repository has studied the M7 path
([imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md),
[imx95-sm-display-lm.md](imx95-sm-display-lm.md),
[imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md)). This note examines the
alternative: Zephyr running on a Cortex-A55 of the i.MX95 instead of Linux.
It is a source read only. No board was accessed, nothing was built or run,
and nothing here is a hardware result. It makes no claim from another SoC.

Tags: **read from source** (the file at the pin, seen on 2026-11-29, or a row
that a repository doc already read at the pin named there) and **inferred**
(my deduction; no source states it). Rows about the Verdin that rest on NXP's
`mx95evk` configuration are inferred for the Verdin, as in
[imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §5: Toradex's
`verdin-imx95.cfg` has not been read.

## 1. Sources and pins

| Id | Source | Pin |
|---|---|---|
| Z | Zephyr, <https://github.com/zephyrproject-rtos/zephyr/tree/v4.5.0> | tag `v4.5.0`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` (the pin of [zephyr-workspace.md](zephyr-workspace.md)). Files read from a checkout at that commit, for example <https://github.com/zephyrproject-rtos/zephyr/blob/41d10b59730406bbab4ca9f1fbbe9e96aafb4966/boards/nxp/imx95_evk/imx95_evk_mimx9596_a55.dts> |
| S | NXP imx-sm, <https://github.com/nxp-imx/imx-sm/tree/lf-6.6.52-2.2.2> | tag `lf-6.6.52-2.2.2`, commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec`. `configs/mx95evk.cfg` and `devices/MIMX95/configtool/displaymix.cfg` were read by [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) at this commit; the line numbers below are theirs. I did not re-fetch imx-sm for this note |
| T | Toradex `imx-sm-toradex`, `configs/verdin-imx95.cfg`, commit `9e5555333eb27c75dc670945443a13dfc2760f16` (wanted pin, see the SM-config doc §6) | **not read** |

## 2. What upstream Zephyr has for the i.MX95 A55 (Z)

| Finding | Where (Z) | Tag |
|---|---|---|
| A board target exists: `imx95_evk/mimx9596/a55` and an SMP variant, in `boards/nxp/imx95_evk/` (`imx95_evk_mimx9596_a55.dts`, `_a55_smp.dts`, with defconfigs) next to the M7 targets. SoC symbol `SOC_MIMX9596_A55` (`CPU_CORTEX_A55`). There is no board for the Verdin. | `boards/nxp/imx95_evk/`, `soc/nxp/imx/imx9/imx95/Kconfig` | read from source |
| The board DTS includes `nxp_mimx95_19x19_a55.dtsi` (and so `nxp_mimx95_a55.dtsi`). Console and shell are `lpuart1`; `zephyr,sram = &dram`, a `memory@d0000000` node of 10 MiB ("sram node actually locates at DDR DRAM"); watchdog `wdog4`; Ethernet, I2C, CAN and a PWM are enabled. **No display, DPU, DSI or LDB node is enabled or referenced in the board file.** | `imx95_evk_mimx9596_a55.dts:9-62,122-144` | read from source |
| The A55 SoC dtsi has GIC-v3 (+ITS), the timer, an `arm,scmi` node over MU2 (`mboxes = <&mu2 0>`, shared memory `0x445b1000`, size `0x80`) with only the power (0x11), clock (0x14) and pin-control (0x19) protocols, and the UARTs, I2C and so on. **A search of the A55 dtsi for dpu, ldb, lvds, dsi and display finds nothing.** | `dts/arm64/nxp/nxp_mimx95_a55.dtsi:76-133,487-493` | read from source |
| The only `socionext,dpu` and `nxp,mipi-dsi-dwc` nodes are in the **M7** SoC dtsi, both `status = "disabled"`: `dpu@4b400000` with `interrupts = <215 0>` and `mipi-dsi@4acf0000` behind `disp_irqsteer_master0`. No LDB node exists at all. | `dts/arm/nxp/imx/nxp_imx95_m7.dtsi:1054-1073` | read from source |
| The DPU driver is `drivers/display/display_socionext_dpu.c`, gated by `DT_HAS_SOCIONEXT_DPU_ENABLED`. The compatible is not arch-specific, so the C file is not tied to the M7 by its Kconfig, but nothing in the A55 tree instantiates it. Whether it compiles and works under AArch64 was not checked. | `drivers/display/Kconfig.socionext_dpu`, `drivers/display/CMakeLists.txt:24` | read from source (gating); AArch64 behaviour unknown (inferred) |
| Boot methods in the board documentation: (1) the SPSDK runner builds a `flash.bin` with ELE/V2X firmware, System Manager, TCM OEI and TF-A, and "as no U-Boot image is available, TF-A will boot up Zephyr on the first Cortex-A55 core directly"; (2) U-Boot `go 0xd0000000` (core 0) or the `cpu N release` command (secondary cores, only in NXP's Real-Time Edge U-Boot); (3) "remoteproc under Linux"; (4) the J-Link runner with U-Boot stopped. The image is `zephyr.bin`, an AArch64 image header (`CONFIG_AARCH64_IMAGE_HEADER=y`), non-secure (`CONFIG_ARMV8_A_NS=y`), loaded at `0xd0000000`. | `boards/nxp/imx95_evk/doc/index.rst` (A55 section), `imx95_evk_mimx9596_a55_defconfig` | read from source |
| The board doc names only the NXP EVK. Which of the four methods works on the Verdin's boot chain was not tested. | same | inferred |
| A55 SoC defaults: `GIC_SAFE_CONFIG=y` "to run multiple OSes on Cortex-A cores", non-coherent GIC redistributor and ITS, boot with the data cache disabled when entering from EL2. The target expects a second OS on other A55 cores, but no source says Zephyr and Linux are tested together on this SoC. | `soc/nxp/imx/imx9/imx95/Kconfig.defconfig.mimx95.a55` | read from source (the options); the co-existence reading is inferred |
| Display is **not** among the A55 board's listed features, and no sample is documented for a display on the A55. Zephyr has no i.MX95 LDB/LVDS driver for any core (the repository's own design is [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md)). | board doc, `nxp_mimx95_a55.dtsi` | read from source |

Consequence: on the A55, upstream Zephyr gives a running core, console, SCMI
clock/power/pinctrl client and GIC, and nothing for the display. A display
driver set (DPU instance, LDB, power and clock wiring, IRQ routing through the
GIC rather than the M7's IRQSTEER) would be new work, as on the M7
(inferred).

## 3. What the SM would have to assign (S, inferred for the Verdin)

NXP's `mx95evk.cfg` has three LMs: `SM` (LM0), `M7` (LM1) and `AP` (LM2, the
A55s), with SCMI agents `M7`, `AP-S` and `AP-NS`. Every display resource is
in the AP LM's non-secure agent: `CLOCK_DISP1PIX..3PIX`, `LDB_PLL` (API
entries, lines 572-574, 586); `BLK_CTRL_DISPLAYMIX`, `DC`, `DC0`, `DC1`, the
`DC_*` sub-blocks, `LVDS`, `MIPI_DSI`, `MIPI_PHY`, `VIDEO_PLL1` (`OWNER`,
lines 599, 616-632, 790, 793-794, 878); `PD_DISPLAY` follows those resources
through `displaymix.cfg` lines 39-66; `CLK_DISPAPB/AXI/OCRAM` belong to LM0
`SM` (read from source, imx-sm@af1e3702, via
[imx95-sm-display-lm.md](imx95-sm-display-lm.md) §2 and
[imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §4).

What a Zephyr A55 option needs from that file:

| Need | Under the stock cfg | Change needed | Tag |
|---|---|---|---|
| Display resources owned by the agent that Zephyr talks through | Owned by AP-NS, the agent Linux uses | **None, if Zephyr takes the place of Linux as the AP LM's non-secure OS**: same agent, same rights. This is the one attraction of the A55 option: the SM needs no display edit | inferred |
| Which MU and shared memory belong to which agent | Zephyr's A55 dtsi uses MU2 and shmem `0x445b1000`. Which agent (AP-S or AP-NS) the SM binds to MU2 was not read | Confirm the binding in the cfg. If MU2 is the AP-S agent, a non-secure Zephyr would need the AP-NS channel, with a different MU and shmem than the board file hard-codes | inferred, open |
| Zephyr alongside Linux on other A55 cores | `mx95evk.cfg` has **one** AP LM. A second OS on another A55 core inside that LM shares all its rights: no isolation, no per-OS display ownership | A new LM with its own A55 core, DDR window, agent and the display lines moved from LM2 to it, plus a Linux LM without them: a cfg rebuild of the same kind as the M7 design | inferred |
| DDR for Zephyr and for scanout | AP-NS has `DDR EXEC 0x8800_0000-0x89FF_FFFF` and `0x8E00_0000-…` (lines 1017-1018). Zephyr's board file uses `0xd0000000` + 10 MiB, which lies in the second range if its end address is as intended (the file writes it `0x87FFFFFFF`) | none for a replace-Linux build; the framebuffer size and carve-out must be placed by hand | inferred |
| TRDC domains for DPU, LVDS and display memory | `displaymix.cfg` lines 39-65 name the MBC/MDAC entries | same domain as Linux when replacing it; a new LM needs its own DID and TRDC entries | inferred |
| Start and stop | The AP LM is booted by the container's boot list | a Zephyr LM is started by the container, not by a running Linux | inferred |

## 4. What the option costs

| Cost | Detail | Tag |
|---|---|---|
| Linux loses the display, or the whole board | Replacing Linux on the AP LM means no Linux on the board: no Weston, no ssh, no remoteproc, no other plan's M1 runs. Splitting the A55s into two LMs keeps Linux but the display lines move to the Zephyr LM, so Linux loses the display. Either way the DPU has one owner | inferred |
| A boot-chain change is mandatory | The Verdin container target is `flash_a55` (`IMXBOOT_TARGETS`, read by the SM-config doc) and U-Boot loads the Linux kernel. Zephyr on the A55 needs one of: a different `flash.bin` (TF-A boots Zephyr directly), U-Boot `go` with a changed boot command, or a rebuilt System Manager image with a new LM table | inferred for the Verdin; the methods themselves are read from source (§2) |
| The board rules forbid each of them here | [imx95-board.md](imx95-board.md) allows writes only under `/tmp`, no `fw_setenv`/`saveenv`, and never `mmcblk0boot*`. A new container goes to the boot partitions, a `go`-based boot needs a changed U-Boot environment or an interactive U-Boot session on a shared board, and USB download boot needs the boot-mode switches and a power cycle that leave the board off Linux for other plans | inferred |
| No safe, reversible runtime variant | Starting Zephyr on an A55 from running Linux needs SM rights over the CPU lifecycle that the stock AP agents do not show (the SM-config doc's `CPU_*` rows cover the M7 only); the `cpu release` command exists only in NXP's Real-Time Edge U-Boot, and the Toradex U-Boot was not read | inferred |
| No display code to reuse | §2: the A55 tree has no DPU, LDB or DSI instance. Everything the M7 driver work needs (SM-rights audit, LDB driver, clock and power sequence, vblank) is needed here too, and the DPU interrupt would have to be routed to the GIC (the M7's `<215 0>` is an M7 line) | read from source (absence); inferred (the rest) |
| Weakens the WP3 comparison | WP3 compares Linux and Zephyr on the same scene on the same board. With Zephyr on an A55 there is no Linux in the loop without a second boot chain, and the numbers say nothing about the real-time Cortex-M7 that the SoW's second step targets | inferred |

## 5. Comparison with the M7 path

| Aspect | Zephyr on the M7 | Zephyr on an A55 LM |
|---|---|---|
| Upstream board and SoC files | `imx95_evk/mimx9596/m7` (+ `/ddr`), and the repository's out-of-tree Verdin board (read from source) | `imx95_evk/mimx9596/a55` (+ SMP); none for the Verdin (read from source) |
| DPU/DSI nodes in the SoC dtsi | Yes, disabled (read from source) | No (read from source) |
| LDB/LVDS driver | None upstream; repository design only | None upstream |
| SM display rights as shipped | M7 LM has none; the cfg must be rebuilt, which the board rules forbid here (inferred for the Verdin) | Held by AP-NS; no display edit if Zephyr replaces Linux (inferred) |
| How it starts on this board | Linux remoteproc, expected to be refused unless the Verdin cfg grants `CPU_M7P` (open); no boot-area write if granted | Container, U-Boot or SM changes, all forbidden by the board rules (inferred) |
| Effect on Linux | With a handover, Linux loses the display only; Linux, ssh and remoteproc stay | Linux gone, or the display moved off it, and the boot chain changed |
| Fit with the SoW's M2 comparison | The SoW's real-time core; Linux stays as comparator on the same board | Needs a reboot into another chain per run |
| Runnable on the shared board without a forbidden write | Reduced scope only ([imx95-m7-reduced-scope.md](imx95-m7-reduced-scope.md)) | No (inferred) |

## 6. Recommendation (inferred)

Keep the M7 as M2's primary path. The A55 option's one advantage, no SM
display edit when Zephyr replaces Linux, is bought with the loss of Linux on
the board and a boot-chain change, and every route to it is excluded by the
board rules on the shared board. Upstream also offers no more display support
on the A55 than on the M7. Treat the A55 LM as a fallback to cost out only if a
dedicated, re-flashable Verdin becomes available and the Toradex
`verdin-imx95.cfg` (pin T) shows that the M7 cannot be given the display.
Before that decision, read pin T and the MU2 agent binding of §3; neither was
read here.
