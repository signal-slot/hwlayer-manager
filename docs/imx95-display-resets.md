# i.MX95 display resets: DPU, LDB and DISPLAY block control

Source consolidation, dated 2026-11-29. Scope: SoW §5.1 / §9 M2 (WP3). Question:
which reset lines and display block-control (BLK_CTRL / CSR, display-mix)
registers hold or release the DPU and the LDB/LVDS bridge, who may toggle them
under the System Manager (SM) boot flow, and what happens to a running DPU if
Linux resets or powers down that block while the M7 scans out, or the reverse.

**How this note was made, stated plainly.** The pinned sources could not be
fetched in this session (network and fetch tools were refused). **No source was
re-read.** Every row below repeats a finding, with its file:line, from a
repository doc that read the source at the pin in §1. The tag says what that
doc established; the "Doc" column names it. Line numbers are as those docs give
them (the SM ones were checked against a clone, the Linux ones counted by hand;
see [imx95-display-power.md](imx95-display-power.md) §1). Where the sources were
never read, the row says **NOT READ**. This note makes no board observation and
no timing claim (none measured). Observations are quoted only from
[observed-2026-11-27.txt](imx95-zephyr/observed-2026-11-27.txt), run
2026-11-27.

Not repeated here, read these first:
[imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) (ownership model),
[imx95-display-power.md](imx95-display-power.md) (power domains, SM reset
domains, Linux runtime PM),
[imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) (LDB/CSR registers),
[imx95-sm-display-lm.md](imx95-sm-display-lm.md) (LM and TRDC assignment),
[imx95-m7-scmi.md](imx95-m7-scmi.md) (Zephyr SCMI and `soc_init`),
[imx95-display-handover.md](imx95-display-handover.md),
[imx95-m7-recovery.md](imx95-m7-recovery.md). Also merged:
[imx95-display-genpd.md](imx95-display-genpd.md) and
[imx95-m7-bringup-ldb.md](imx95-m7-bringup-ldb.md). The SCMI IDs doc
[imx95-display-scmi-ids.md](imx95-display-scmi-ids.md) is merged; its
[§3.1](imx95-display-scmi-ids.md#31-the-same-ids-in-the-toradex-sm-fork-read-from-source-2026-11-30)
records a read of the Toradex `imx-sm-toradex` fork headers (read from source,
2026-11-30); whether the shipped SM equals that commit is not settled there.

## 1. Pins (indexed in [imx95-source-pins.md](imx95-source-pins.md))

| Id | Source | Pin |
|---|---|---|
| SM | <https://github.com/nxp-imx/imx-sm> | tag `rel_imx_sm_2025q3` = commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` |
| LX | <https://github.com/nxp-imx/linux-imx> | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` |
| ZP | <https://github.com/zephyrproject-rtos/zephyr> | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`. Several Zephyr rows below were read by the cited docs at a development commit `e53873cbd0ef45d63ef9ded1a45d10717e7c71d7` (ZY); they are marked so |

The board runs the Toradex BSP (kernel 6.6.157-7.8.0) and a Toradex SM
(`verdin-imx95`); its config was read in later work
([imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)). Rows about SM
permissions are for NXP's `mx95evk` config unless they say otherwise. That
Toradex's config and kernel match is **inferred**.

## 2. Reset lines: what exists

| Finding | Source (file:line) | Doc | Tag |
|---|---|---|---|
| SM reset domains: `DISP0_RESETN` 20, `DISP1_RESETN` 21, `LVDS_RESETN` 22, `CAMERAMIX` 34, `DISPLAYMIX` 45. Only reset type: cold | SM `devices/MIMX95/sm/dev_sm_reset.h:58,84-86,98,109` | display-power §5 | read from source |
| DISP0, DISP1, LVDS are bits `IRST_0/1/2` of `SRC_XSPR_DISPLAYMIX->IRST_REQ_CTRL`; `DISPLAYMIX` is `SLICE_SW_CTRL` of the same block | SM `devices/MIMX95/drivers/fsl_reset.c:263,274,285,508` | display-power §5 | read from source |
| None of these lines is flagged restricted (only `AONMIX_TOP`, `AONMIX_M33` are) | SM `fsl_reset.c:371,381,660-670` | display-power §5 | read from source |
| The SM reset domains are distinct from the power domain. There is no separate LVDS or DPU power domain, only `PD_DISPLAY` 13 (and `PD_CAMERA` 3 for DSI) | SM `devices/MIMX95/sm/dev_sm_power.h:71-93` | display-power §2 | read from source |
| Inside the DISPLAYMIX, DPU/LDB/CSR blocks are not on a Linux reset controller in the DPU path: `dpu95-drv.c` was read for resets and shows runtime-PM and clock handling only; the DPU node in upstream Zephyr has no `resets` property | LX `drivers/gpu/drm/imx/dpu95/dpu95-drv.c:121-188`; ZY `dts/arm/nxp/imx/nxp_imx95_m7.dtsi:1054-1061` | display-power §6; m7-dpu-driver §6 | read from source |
| The Linux `imx95.dtsi` `resets` / `#reset-cells` properties on `dpu`, `ldb`, `ldb*_phy`, `dispmix_csr`, `lvds_csr`, `mipi_dsi` | LX `arch/arm64/boot/dts/freescale/imx95.dtsi` | none | **NOT READ** (no doc lists them) |
| Whether `imx95-blk-ctrl.c` registers a reset controller | LX `drivers/clk/imx/imx95-blk-ctrl.c` | display-power §6 (clock and PM only) | **NOT READ** for resets; the doc read it as a clock driver with the sleep save of register 0 |

Inferred: the display reset lines the SM knows (DISP0/1, LVDS, DISPLAYMIX) are
SoC-level lines. Linux and Zephyr drive the blocks through their own registers
(next section), not through reset lines. The one block-level reset the docs
found is below.

## 3. Block-control registers that gate or reset the display blocks

| Block (base) | Register | Effect | Source (file:line) | Doc | Tag |
|---|---|---|---|---|---|
| `dispmix_csr` (0x4b010000) | 0x0 `CLOCK_CTRL` | muxes `disp_engine0/1_sel`: pixel clock source of each DPU engine (the frame generator writes 2 for an LVDS encoder) | LX `drivers/clk/imx/imx95-blk-ctrl.c` (function level) | m7-ldb-driver §3.2 | read from source |
| | 0x4 `PIXEL_INTERLEAVER_CTRL` | 0 = bypass | LX `imx95-blk-ctrl.c` | m7-ldb-driver §3.2 | read from source |
| | 0x8 pixel-link `CTRL` | `PL_ENABLE(n)` bit 4n, `PL_VALID(n)` bit 4n+1; enable = VALID then ENABLE, disable = ENABLE then VALID | LX `imx95_pl_bridge_enable/disable` | m7-ldb-driver §3.2 | read from source |
| pixel interleaver (0x4b0d0000) | 0x20 + 0x10000 n `SWRST` bit 1 | the **only block-level soft reset found** in the display path. Linux pulses it for 10-20 us at probe and again in `mode_set` | LX `imx95-ldb.c` / pixel-interleaver driver, function level | m7-ldb-driver §3.2 | read from source |
| LDB / `lvds_csr` (0x4b0c0000) | LDB control register | on **runtime resume** Linux writes 0 to it ("disable LDB by resetting the control register to POR default"); `mode_set` takes a runtime-PM reference, `atomic_disable` drops it; no system-sleep ops | LX `drivers/gpu/drm/bridge/imx/imx95-ldb.c:85,226,482,501-519` | display-power §6 | read from source |
| LVDS PHY | `init` / `power_on` / `power_off` | APB clock is switched around each; no runtime-PM callbacks | LX `drivers/phy/freescale/phy-fsl-imx8mp-lvds.c:109-179,231` | display-power §6 | read from source |
| `dispmix_csr` / `lvds_csr` as a syscon driver | system sleep saves and restores register 0 only; probe leaves the APB clock on and never drops a runtime-PM reference | LX `imx95-blk-ctrl.c:298,354-355,401-425,436-445` | display-power §6 | read from source |
| Zephyr `soc_init()` (M7) | writes `DISPLAY__BLK_CTRL_DISPLAYMIX->PIXEL_LINK_CTRL`, `CAMERA__DSI_MASTER_CSR` and `DPU_IRQSTEER->CHN_MASK[13]` directly, only `#if defined(CONFIG_MIPI_DSI_NXP_DWC)` | ZP/ZY `soc/nxp/imx/imx9/imx95/soc.c:223,268-274` | m7-scmi | read from source |
| Zephyr DPU and DSI drivers | no clock, power-domain or reset call in the DPU driver; no reset or power-domain call in the DSI file | ZY `drivers/display/display_socionext_dpu.c:209-257`; `drivers/mipi_dsi/dsi_nxp_dwc.c:108-120` | m7-scmi; m7-dpu-driver §6 | read from source |
| Zephyr LVDS | no node, no driver, no write to `lvds_csr` or the interleaver | ZY (searched by the cited docs) | m7-scmi; m7-ldb-driver | read from source |

Inferred: the DISPLAY CSR has no "hold DPU in reset" bit in the registers the
docs list. What it controls is clock source, pixel-link valid/enable and
interleaver mode. A "reset" of the DPU or LDB therefore happens by (a) power
cycling `PD_DISPLAY`, (b) an SM reset line, or (c) the LDB control register
write and the interleaver `SWRST`. Whether the DPU has its own software reset
register that Linux uses was **not read**.

## 4. Who may toggle them

| Finding | Source (file:line) | Doc | Tag |
|---|---|---|---|
| SCMI `RESET` needs `rstPerms[domain] >= SM_SCMI_PERM_EXCLUSIVE`, else `SM_ERR_DENIED` | SM `sm/rpc/scmi/rpc_scmi_reset.c:503,519-520,541-546` | display-power §5 | read from source |
| `mx95evk` `config_scmi.h` has **no** `rstPerms` entry for any agent: neither Linux nor the M7 may assert or release a display reset over SCMI | SM `configs/mx95evk/config_scmi.h` (whole file) | display-power §5 | read from source (for `mx95evk`) |
| Zephyr's M7 dtsi names no SCMI reset protocol node | ZP dtsi `:73-114` (SCMI nodes) | m7-scmi; m7-dpu-driver §6 | read from source |
| `PD_DISPLAY` set needs `pdPerms >= SET`; in `mx95evk` only agent AP-NS (Linux) has it. The M7 agent has only `PD_M7` | SM `rpc_scmi_power.c:563,606-611`; `config_scmi.h:94,179,452-453` | display-power §4 | read from source (for `mx95evk`) |
| MMIO to the CSRs and DPU is gated by TRDC; `DC`, `LVDS` and `BLK_CTRL_DISPLAYMIX` are assigned to the AP-NS LM in `mx95evk.cfg`, with TRDC entries such as `LVDS MBC_D0=0.12,1.12,0.16,1.16` | SM `configs/mx95evk.cfg:599,616-632`; `devices/MIMX95/configtool/displaymix.cfg:39-41,49,50-51,64-65` | sm-display-lm §2 | read from source (for `mx95evk`) |
| On every power-up of `PD_DISPLAY` the SM reloads TRDC D, an optional board config list and the LDB PLL context; it saves/restores no DPU or BLK_CTRL state. The `mx95evk` list is empty; `SM_DISPLAY_CONFIG_FUNC` is defined nowhere in the tree | SM `devices/MIMX95/sm/dev_sm_config.c:212-248,786-803`; `configs/mx95evk/config_user.h:92-95` | display-power §3 | read from source |
| The SM has **no hard-coded write** to `BLK_CTRL_DISPLAYMIX` | SM `dev_sm_config.c`, `dev_sm_power.c` | display-power §3 | read from source |
| The Toradex `verdin-imx95` config: its assignment of the display resources, `rstPerms` and TRDC | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md), [imx95-verdin-sm-owners.md](imx95-verdin-sm-owners.md) | n/a | **NOT READ here**; follow those docs. The sm-owners doc (read from source, run 2026-11-29, §4 updated 2026-11-30) settles the display-resource and TRDC part for Toradex: every display row belongs to LM2's AP-NS agent and LM1 (M7) has no display row, the same as the `mx95evk` rows above, with no script-level diff against NXP's `mx95evk.cfg` at `af1e3702`. The `rstPerms` position in the Toradex `config_scmi.h` is not its subject; settled in §4.1 (read from source, 2026-12-08) |

Answer, inferred from the rows (for `mx95evk`; §4.1 read the Toradex `rstPerms`
position on 2026-12-08 and found no difference for it):

- **The SM** toggles the reset lines only inside power-up and power-down of
  `PD_DISPLAY` (`SRC_MixSoftPowerUp/Down`, `fsl_src.c:615-692`, per
  display-power §3).
- **A55 Linux** is the only agent with `PD_DISPLAY` rights and the only one with
  TRDC access to the CSRs. It has no SCMI reset right. It changes the blocks by
  CSR writes and by voting the power domain on or off.
- **The M7** has no SCMI reset or power right for the display and, under
  `mx95evk`, no TRDC access. Its Zephyr startup would write the pixel-link CSR,
  which needs the access the SM does not give it there.

### 4.1 Toradex `verdin-imx95` `rstPerms` for the display resets (read from source, 2026-12-08)

Route: `git clone --filter=blob:none` of
<https://git.toradex.com/imx-sm-toradex.git> into a scratch directory, then
`git show 9e5555333eb27c75dc670945443a13dfc2760f16:configs/verdin-imx95/config_scmi.h`
(698 lines) — the config named by `SYSTEM_MANAGER_CONFIG = "verdin-imx95"`, at
the `SRCREV` pin recorded in [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)
§2 P3/P4 and §9. The file names three SCMI agents — `M7` (l. 57-63), `AP-S`
(l. 147-153), `AP-NS` (l. 219-225), `SM_SCMI_NUM_AGNT 3U` (l. 655) — and
contains **no `rstPerms` line** in any agent block; its only include,
`config_user.h`, sets no reset permission either. **read from source,
2026-12-08**

Per reset domain of §2 (LM mapping: `AP-NS` = LM2 Linux, `M7` = LM1, recorded
in [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9):

| Reset domain (id) | `rstPerms` entry in `configs/verdin-imx95/config_scmi.h` at `9e5555333eb27c75dc670945443a13dfc2760f16` | Who may assert or de-assert it over SCMI | Tag |
|---|---|---|---|
| `DEV_SM_RST_DISP0_RESETN` (20) | none | no agent: neither `AP-NS` (LM2, Linux) nor `M7` (LM1) | read from source, 2026-12-08 |
| `DEV_SM_RST_DISP1_RESETN` (21) | none | no agent (same) | read from source, 2026-12-08 |
| `DEV_SM_RST_LVDS_RESETN` (22) | none | no agent (same) | read from source, 2026-12-08 |
| `DEV_SM_RST_CAMERAMIX` (34) | none | no agent (same) | read from source, 2026-12-08 |
| `DEV_SM_RST_DISPLAYMIX` (45) | none | no agent (same) | read from source, 2026-12-08 |

Supporting reads, all at the same pin, **read from source, 2026-12-08**:

- The domain ids match the ones §2 records from the NXP pin:
  `devices/MIMX95/sm/dev_sm_reset.h:84-86,98,109` give 20, 21, 22, 34, 45.
- A missing entry means no right: `RESET` returns `SM_ERR_DENIED` when
  `g_scmiAgentConfig[caller->agentId].rstPerms[in->domainId] <
  SM_SCMI_PERM_EXCLUSIVE` (`sm/rpc/scmi/rpc_scmi_reset.c:543-544,546`), and
  the omitted designated initializer is 0 = `SM_SCMI_PERM_NONE`
  (`sm/rpc/scmi/rpc_scmi_config.h:83`; field `rstPerms[SM_NUM_RESET]` `:126`).
- The only `rstPerms` lines anywhere at this pin are other SoCs':
  `configs/mx94alt/config_scmi.h:682,1345,1999,2653,3307,3961` and
  `configs/mx94evk/config_scmi.h:957` (all `DEV_SM_RST_ECAT_IP_RESETN`), and
  `configs/simu/config_scmi.h:153,198` (generic), by
  `git grep -n rstPerms 9e5555333eb27c75dc670945443a13dfc2760f16 -- configs/`.
  No i.MX95 config sets any.
- The configtool input `configs/verdin-imx95.cfg` assigns no display reset
  either; its only `reset` lines are `FAULT_*` reactions (e.g. l. 422-426).
- Comparison with `mx95evk`: NXP's
  <https://raw.githubusercontent.com/nxp-imx/imx-sm/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/configs/mx95evk/config_scmi.h>
  (690 lines, fetched 2026-12-08) has no `rstPerms` line, confirming the
  `mx95evk` row in §4. The Toradex `verdin-imx95` answer is the same.

So the §4 answer holds for the shipped Toradex config, not only for
`mx95evk`: the SM itself is the only actor that toggles the display reset
lines (inside `PD_DISPLAY` power sequencing), Linux (AP-NS, LM2) has no SCMI
reset right for them, and the M7 (LM1) has none either. **inferred** from the
rows above.

## 5. Concurrent use: what happens to a running DPU

All rows are **inferred** from §2-§4 and the SM/Linux code in
[imx95-display-power.md](imx95-display-power.md) §3 and §6-§7. None was run.

| Event | Effect on a scanning DPU |
|---|---|
| Linux votes `PD_DISPLAY` off (DPU runtime suspend, unused-off at late boot, system suspend, Linux reset) while the M7 has **no** vote | The aggregate goes off. SM runs `SRC_MixSoftPowerDown`. DPU, CSR, interleaver and irqsteer state is lost, scanout stops, VSYNC and latch interrupts stop. The SM saves only the LDB PLL. No notification reaches the M7; it can poll `POWER_STATE_GET` (no permission needed). What an M7 access to the unpowered mix returns was **not read** |
| Same event while the M7 **has** a vote | The mix stays powered, but Linux's drivers still act: DPU runtime suspend gates the DPU axi/apb/ocram clocks; runtime resume reinitialises DPU submodules and QoS and writes 0 to the LDB control register; the interleaver gets `SWRST`. A vote protects power, not the registers |
| M7 powers up `PD_DISPLAY` while Linux's display is live | A second ON vote on a powered mix does not reload anything (`SRC_MixSoftPowerUp` returns without the post-up hook, display-power §3). No reset |
| M7 writes `PIXEL_LINK_CTRL`, the clock mux or the LDB control register while Linux scans out | Both owners write the same words. This can break Linux's output at once (CSR is one set of registers). Not measured, not tried |
| M7 stops (remoteproc stop, `CPU_STOP`) or faults | Resets only the M7 core and its MIX line (`RST_LINE_M7MIX`, WDOG5). `PD_DISPLAY` is a different domain and no display reset line is in that path, so the DPU keeps fetching the last frame (recovery §2, inferred there too) |
| SM LM reset or shutdown of Linux | `PowerResetAgentConfig` turns Linux's ON votes to OFF, so `PD_DISPLAY` drops unless another LM votes on |

A safe handover therefore never relies on a reset line: it needs the display
nodes disabled in Linux (or the resources moved by TRDC/LM config, per
sm-display-lm) and an M7 `PD_DISPLAY` vote. Both change the boot chain or rootfs,
which the board rules ([imx95-board.md](imx95-board.md)) forbid on the shared
board.

## 6. Observation quoted from the repository

- 2026-11-27, `pm_genpd_summary`: `display` on, with `4b400000.display-controller`
  attached and active; `m7` on with `remoteproc-cm7` attached (display-power §6,
  [observed-2026-11-27.txt](imx95-zephyr/observed-2026-11-27.txt) lines 324-334).
  **observed** 2026-11-27 (that doc's run).
- 2026-11-27, the running DT gives power-domain index 13 to the DPU, `dispmix_csr`,
  `lvds_csr` and the LVDS `phy@8`; `ldb@4` and the pixel interleaver have no
  `power-domains` (display-power §2). **observed** 2026-11-27.
- No snapshot reads a reset line state or the CSR registers. Nothing about resets
  is observed.

## 7. Open questions

1. Which nodes of `imx95.dtsi` (linux-imx `lf-6.6.52-2.2.2` and the Toradex tree)
   carry `resets`? A `grep -n resets` on a checkout would settle it (**NOT READ**).
2. Does `imx95-blk-ctrl.c` register a reset controller, and does the DPU have a
   software-reset register that `dpu95` writes (**NOT READ**)?
3. ~~Does the Toradex `verdin-imx95` config give any agent `rstPerms` for
   DISP0/1, LVDS or DISPLAYMIX, and what TRDC rights has the M7 on the CSRs?~~
   **settled 2026-12-08**: no agent has `rstPerms` for these domains in
   `configs/verdin-imx95/config_scmi.h` (§4.1), and LM1 (M7) has no display
   TRDC row ([imx95-verdin-sm-owners.md](imx95-verdin-sm-owners.md) §4).
4. Does Zephyr `soc_init()` run for a Verdin M7 target and write
   `PIXEL_LINK_CTRL` without the DSI option? (ZY rows are at a development
   commit; re-check at `v4.5.0`.)
5. What does an M7 read or write return while `PD_DISPLAY` is off (bus error,
   hang, zeros)?
6. Is the interleaver `SWRST` needed for a single LVDS channel from the M7
   (m7-ldb-driver §3.2 leaves it **NOT READ**)?
