# i.MX95 M7 under upstream Zephyr: SCMI reach for display clocks and power domains

Source study, 2026-11-28, reconciled 2026-11-28 against the pinned NXP
imx-sm reference configuration and the dated board snapshots. No board was
accessed by this item. Every row is tagged **read from source**, **inferred**
or, where it quotes a dated snapshot, **observed 2026-11-27**.

## Question and short answer

Can upstream Zephyr on the i.MX95 M7 ask the System Manager (SM) to enable the
display power domain and set the DPU and LVDS pixel clocks?

- **Power domain and clocks, DSI path: yes, but only by SoC code, not by the
  display drivers.** With `CONFIG_MIPI_DSI_NXP_DWC` set, `soc_init()` powers
  DISPLAYMIX and CAMERAMIX over SCMI and programs VIDEOPLL1 and DISP1PIX plus
  two MIPI clocks over SCMI (read from source, `soc.c:223-361`). That path is
  written for the EVK's MIPI-DSI panel.
- **The DPU driver itself never calls SCMI.** `display_socionext_dpu.c` has no
  clock, power-domain or SCMI reference, and the `dpu` DT node has no `clocks`
  or `power-domains` (read from source). It assumes the SoC init (or the SM
  defaults) already left the display domain and clocks on.
- **LVDS: no.** The M7 dtsi has no LVDS/LDB node, no LDB clock ID in the
  binding (only `IMX95_CLK_LDBPLL`/`_VCO` PLL IDs) and no code that sets an LDB
  pixel clock (read from source). hal_nxp ships `ldb` driver sources, but the
  Zephyr tree here does not use them (read from source, see "LVDS").
- Whether any of these calls *succeed* depends on what the SM grants the M7's
  logical machine (LM). That is not in any file read here (inferred, below).

The board in the task is named `mimx95_evk/mimx9596/m7`; in v4.5.0 it is
`imx95_evk/mimx9596/m7` (`boards/nxp/imx95_evk/imx95_evk_mimx9596_m7.dts`).
There is no Verdin iMX95 board in upstream Zephyr.

## Pinned sources (2026-11-28)

| Source | Pin |
|---|---|
| Zephyr `https://github.com/zephyrproject-rtos/zephyr` | tag `v4.5.0` (`VERSION` 4.5.0), tag object `d6e5dc6ae358a6bbe05d040e0428e4161f09d006`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` |
| hal_nxp `https://github.com/zephyrproject-rtos/hal_nxp` | `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`, the revision `west.yml:215-216` of that tag pins |

Whether v4.5.0 is the newest release could not be checked: `git ls-remote`
failed on this node (credential-helper error). The checkout used is the
existing workspace under the project dependency cache, not a fresh clone.
Paths below are relative to the Zephyr tree unless prefixed `hal_nxp:`.

## SCMI protocols implemented (all read from source)

| Protocol | ID | Client code | Version constant | Used by M7 DT |
|---|---|---|---|---|
| Base | 0x10 | `drivers/firmware/scmi/base.c` | `base.h:26` 0x20001 | implicit, channel 0 |
| Power domain | 0x11 | `power.c` (`scmi_power_state_get/set`, `power.c:28,67`) | `power.h:29` 0x30001 | `scmi_devpd` `nxp_imx95_m7.dtsi:83-88` |
| System power | 0x12 | `system.c`, `reboot.c` | `system.h:32` 0x20001 | `dtsi:89-93` |
| Clock | 0x14 | `clk.c` (rate get/set, parent get/set, config get/set, attributes, `get_permissions`, `clk.c:82-397`) | `clk.h:44` 0x30000 | `scmi_clk` `dtsi:94-99` |
| Pin control | 0x19 | `pinctrl.c`, `drivers/pinctrl/pinctrl_imx_scmi.c` | `pinctrl.h:60` 0x10000 | `scmi_iomuxc` `dtsi:100-107` |
| NXP CPU domain (vendor) | 0x82 | `nxp/cpu.c` (sleep mode, LPM, IRQ mask, reset vector, info) | `nxp/cpu.h:50` 0x10000 | `dtsi:109-113`, needs `CONFIG_ARM_SCMI_NXP_VENDOR_EXTENSIONS` |

Also in the tree but not named in the M7 dtsi: reset domain (`reset.c`). Perf,
sensor, voltage and power-cap IDs exist only as constants
(`include/zephyr/drivers/firmware/scmi/util.h:439-448`). No NXP vendor protocol
for display or LDB exists in `drivers/firmware/scmi/nxp/` (only `cpu.c`,
`shmem.c`).

Error mapping: SM status `DENIED` becomes `-EACCES`, `NOT_FOUND` `-ENOENT`,
`NOT_SUPPORTED` `-EOPNOTSUPP` (`core.c:16-27`).

## Transport: MU doorbell plus shared memory (read from source)

| Item | Value | Citation |
|---|---|---|
| SCMI node | compatible `arm,scmi`, `shmem = <&scmi_shmem0>`, `mboxes = <&mu5 0>`, `mbox-names = "tx"` | `dts/arm/nxp/imx/nxp_imx95_m7.dtsi:74-79` |
| Shared memory | `arm,scmi-shmem` at `0x44611000`, size `0x80` | `dtsi:67-70` |
| MU | `mu5` = `nxp,mbox-imx-mu` at `0x44610000`, IRQ 205 | `dtsi:869-874` |
| Second MU | `mu7` at `0x42440000`, IRQ 207, `status = "disabled"` (not used for SCMI) | `dtsi:876-882` |
| Mailbox transport | message written to shmem, then `mbox_send_dt()` rings the MU general-interrupt doorbell; reply arrives by MU callback | `drivers/firmware/scmi/mailbox.c:34-57,13-32,133-135` |
| MU doorbell | channel to GenInt trigger mask | `drivers/mbox/mbox_nxp_imx_mu.c:34-39,60-70` |
| NXP shmem vendor hook | optional CRC32 over the message (`res1[0]==3`) | `drivers/firmware/scmi/nxp/shmem.c:17-50` |
| Init order | `CONFIG_MBOX_INIT_PRIORITY=0`; SCMI protocols at `PRE_KERNEL_1`; `soc_init` at `PRE_KERNEL_2` | `boards/nxp/imx95_evk/imx95_evk_mimx9596_m7_defconfig:11-16`, `drivers/firmware/scmi/mailbox.c:133`, `soc.c:500` |
| Reply wait | semaphore timeout default 500 us (`ARM_SCMI_CHAN_SEM_TIMEOUT_USEC`), polling optional | `drivers/firmware/scmi/Kconfig` (read from source) |

One channel (MU5 ch 0, shmem `0x44611000`) serves all protocols; there are no
per-protocol channels in this DT. The addresses are upstream's EVK defaults
for the M7 agent. That the SM of the Toradex image assigns the same MU
instance and shared-memory window to the M7 LM is **inferred** and unchecked:
on a Verdin image, SCMI would not reach the SM at all if the SM configuration
differs (inferred).

## IDs the display nodes name

| Node (M7 dtsi) | `clocks` | `power-domains` | Tag |
|---|---|---|---|
| `dpu` (`socionext,dpu`, `0x4b400000`, IRQ 215, disabled) `dtsi:1054-1061` | none | none | read from source |
| `mipi_dsi` (`nxp,mipi-dsi-dwc`, `0x4acf0000`, disabled) `dtsi:1063-1073` | `<&scmi_clk 0>` | none | read from source |
| `disp_irqsteer` (`0x4b0b0000`, disabled) `dtsi:983-991` | none | `<&disp_mix>` | read from source |
| `disp_mix` power-domain node `dtsi:116-122` | n/a | SCMI domain `0xd` = 13 = `IMX95_PD_DISPLAY` (`dt-bindings/power/imx95_power.h:23`) | read from source |
| LVDS / LDB | no node | no node | read from source |

Board file: `imx95_evk_mimx9596_m7.dts:302-304` only attaches the labels
`zephyr_dpu: &dpu {}` and `zephyr_mipi_dsi: &mipi_dsi {}`; it does not set
`status = "okay"`, width/height or display timings. Display is therefore off in
the board's default M7 build; an application overlay must enable both nodes
and supply timings (read from source).

Clock IDs the SoC code uses for display (`include/zephyr/dt-bindings/clock/imx95_clock.h`):
`IMX95_CLK_VIDEOPLL1_VCO` 18 (`:27`), `IMX95_CLK_VIDEOPLL1` 19 (`:28`),
`IMX95_CLK_DISP1PIX` 41+39 = 80 (`:92`), `IMX95_CLK_MIPIPHYPLLBYPASS` 41+26 = 67
(`:79`), `IMX95_CLK_MIPITESTBYTE` 41+28 = 69 (`:81`). Also defined and unused by
any M7 display code: `DISPAPB/AXI/DP/OCRAM` (`:87-90`), `DISP2PIX`, `DISP3PIX`
(`:93-94`), `LDBPLL_VCO` 37, `LDBPLL` 38 (`:46-47`). `IMX95_CLK_MIPIPHYCFG`
(`:78`) is what the DSI driver is supposed to be given; the node uses literal
`0` instead (see next section). (All read from source.)

## Does the M7 path call SCMI for display, or assume "on"?

| Step | What the code does | Tag |
|---|---|---|
| Power DISPLAYMIX | `soc_init()` sets `IMX95_PD_DISPLAY` ON via `scmi_power_state_set`, then polls `scmi_power_state_get` until ON, aborting `soc_init` on error. Only `#if defined(CONFIG_MIPI_DSI_NXP_DWC)` (`soc.c:223,236-250`) | read from source |
| Power CAMERAMIX | same for `IMX95_PD_CAMERA` (13 is display, 3 is camera) because the DSI pixel-link CSR sits in CAMERAMIX (`soc.c:252-266,270-271`) | read from source |
| Pixel-link registers | direct MMIO writes to `DISPLAY__BLK_CTRL_DISPLAYMIX->PIXEL_LINK_CTRL`, `CAMERA__DSI_MASTER_CSR`, `DPU_IRQSTEER->CHN_MASK[13]` (`soc.c:268-274`); these need the domains on and MMIO access to the blocks | read from source |
| VIDEOPLL1 | rate set to 4008 MHz VCO then 446.333 MHz, each followed by `scmi_clock_config_set` enable (`soc.c:276-312`) | read from source |
| DISP1PIX | parent set to VIDEOPLL1, rate 148.444 MHz (`soc.c:314-328`); no explicit enable call | read from source |
| MIPI PHY clocks | MIPIPHYPLLBYPASS and MIPITESTBYTE: parent VIDEOPLL1, rate 446.333 MHz (`soc.c:330-360`) | read from source |
| DSI driver init | `dwc_mipi_dsi_init` calls `clock_control_set_rate(scmi_clk, 0, &dphy_ref_frequency)` (`drivers/mipi_dsi/dsi_nxp_dwc.c:224-232`). The SCMI clock driver turns `rate` into `cfg.rate[0] = (uintptr_t)rate` (`clock_control_arm_scmi.c:110`), so the value passed is the pointer, not the frequency, and clock ID 0 is not defined in the binding (first ID is 1). Looks like an upstream defect; I did not test it | read from source, interpretation inferred |
| DPU driver | `dpu_init` configures the IRQ, formats and framebuffers and calls `DPU_Init`/`DPU_PreparePathConfig` (`display_socionext_dpu.c:209-257`); no clock/power/SCMI call anywhere in the file | read from source |
| `dpu` DT node | no `clocks`, no `power-domains`, so even generic PM-domain handling cannot power it | read from source |
| LVDS | nothing: no node, no driver, no clock set; hal_nxp has `mcux/mcux-sdk-ng/drivers/ldb`, `ldb_1`, `ldb_combo_phy` sources but no Zephyr driver or SoC code references them | read from source |
| Clock on/off helper | `scmi_clock_on_off` queries clock attributes; if the clock has restrictions and state control is **not** allowed it returns 0 without doing anything (`clock_control_arm_scmi.c:50-60`). A denied enable is silent success | read from source |
| `disp_mix` as a PM domain | `power_domain_arm_scmi.c:21-63` would issue SCMI power set on resume/suspend, but only `disp_irqsteer` (disabled) names `disp_mix` and `scmi_pd` needs `PM_DEVICE`; nothing display-related that is enabled uses it | read from source |
| Wiring is board-specific | the whole DSI block is guarded by the Kconfig symbol, which depends on a DT node being enabled (`drivers/mipi_dsi/Kconfig.mcux:47-52`); with no overlay enabling `mipi_dsi`, none of these SCMI calls run | read from source |

Conclusion for the question: on the M7, **display power and clocks are
requested through SCMI by `soc_init()` for the DSI configuration**. The DPU
driver and the LVDS route assume the domains and clocks are already on. A
Verdin LVDS panel path would need new SoC-init code (LDB clock/parent/rate,
LDB and DISPLAYMIX blk-ctrl register writes) that upstream does not have. This
is a gap in upstream, not something this study found working.

## Agents, channels and rights the SM actually records

Reconciliation, 2026-11-28. The pinned SM source is NXP imx-sm
<https://github.com/nxp-imx/imx-sm/tree/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec>
(tag `rel_imx_sm_2025q3` = `lf-6.6.52-2.2.2`, commit
`af1e37026c6ba19cdca98fd6e91494efd3e7b5ec`). This item could not re-fetch it
(network fetches were refused on the node), so the line numbers below are
quoted from the notes that read it on 2026-11-28
([imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md) §2.3 and §3,
[imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §3-§4,
[imx95-sm-display-lm.md](imx95-sm-display-lm.md)); they were not re-checked
here. Everything from `mx95evk` is NXP's reference configuration, **not** the
Verdin's: Toradex builds `configs/verdin-imx95.cfg` from its own fork. That
file was read on 2026-11-29 at Toradex `imx-sm-toradex` commit
`9e5555333eb27c75dc670945443a13dfc2760f16` (read from source;
[imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.1). Its diff against
`mx95evk.cfg` in the same tree touches no display, `CPU_M7P`, `M7P` or `LMM_*`
line (§9.2), so the `mx95evk` rights below hold for the Verdin file too, with
the Verdin line numbers in §9.3-§9.4 of that doc. Whether that SM build is the
one in the board's BSP 7.8.0 image is not shown (inferred, §9.1).

The fork's SCMI-ID headers (`dev_sm_clock.h`, `dev_sm_power.h`, `dev_sm_perf.h`)
are not unread: they were read on 2026-11-30 at Toradex `imx-sm-toradex` commit
`9e5555333eb27c75dc670945443a13dfc2760f16`, and every display clock and
power-domain ID the SM defines there equals NXP's `af1e370` value (read from
source; [imx95-display-scmi-ids.md](imx95-display-scmi-ids.md) §3.1). The
IDs below therefore hold for the Toradex SM; the per-agent rights still come
from NXP's `mx95evk` and are not the Verdin's.

| Statement | Value | Source | Tag |
|---|---|---|---|
| Agents in `mx95evk` | LM1 `M7` has `SCMI_AGENT0 "M7"`; LM2 has `SCMI_AGENT1 "AP-S"` (secure, TF-A) and `SCMI_AGENT2 "AP-NS"` (Linux) | imx-sm `configs/mx95evk.cfg` @ `af1e370` l. 358, 483, 552 (via imx95-verdin-sm-config.md §3) | read from source (NXP reference); same agents in `verdin-imx95.cfg` @ `9e55553` l. 334, 432, 556 (imx95-verdin-sm-config.md §9.3), read from source |
| Per-agent SCMI permission tables | agent 0 "M7" `config_scmi.h:57-63`, agent 1 "AP-S" `:150-156`, agent 2 "AP-NS" `:220-226` | imx-sm `configs/mx95evk/config_scmi.h` @ `af1e370` (via imx95-dpu-scmi-ids.md §2.3) | read from source |
| M7 agent's channel | the M7 LM owns `MU5_A` (and `MU7_B`, `MU8_B`), consistent with this file's MU5 channel 0 | imx-sm `configs/mx95evk.cfg` @ `af1e370` l. 397-399 (via imx95-sm-display-lm.md) | read from source (NXP reference); the shmem window `0x44611000` is Zephyr's EVK value and is in no SM source read, so it stays inferred |
| Display clock rights, M7 agent | none: no clock permission for any display clock | `config_scmi.h:57-63` region (via imx95-dpu-scmi-ids.md §2.3) | read from source (NXP reference) |
| Display clock rights, AP-NS | `SM_SCMI_PERM_ALL` on DISP1PIX/DISP2PIX/DISP3PIX `:244-246`, LDBPLL and LDBPLL_VCO `:264-265`, MIPIPHY clocks `:287-290`, VIDEOPLL1 and VIDEOPLL1_VCO `:308-309` | `config_scmi.h` @ `af1e370` (via imx95-dpu-scmi-ids.md §2.3) | read from source (NXP reference) |
| `DISPAPB`/`DISPAXI`/`DISPOCRAM` rights | no `clkPerms` entry for any agent | `config_scmi.h` @ `af1e370`, re-read 2026-11-28 by imx95-dpu-scmi-ids.md §2.3 | read from source (NXP reference) |
| Power-domain rights, DISPLAY (13) and CAMERA (3) | AP-NS `SM_SCMI_PERM_ALL` (`config_scmi.h:452-453`); M7 agent none | `config_scmi.h` @ `af1e370` (via imx95-dpu-scmi-ids.md §3) | read from source (NXP reference) |
| Linux's own SCMI view | protocol v2.1 vendor `NXP:IMX`, SM firmware version `0x23e`; the Linux SCMI node lists protocols `0x11`, `0x12`, `0x13`, `0x14`, `0x15`, `0x19`, `0x81`, `0x84`, and no `0x82` (CPU) or `0x80` (LMM) node | `docs/imx95-zephyr/observed-2026-11-28.txt` section (d), and `docs/imx95-zephyr/observed-2026-11-27.txt` (`/proc/device-tree/firmware/scmi`) | observed 2026-11-27 |
| Which agent holds `CPU_M7P` rights | Nobody but LM1 itself (candidate A). In `verdin-imx95.cfg` @ `9e55553` the only `CPU_M7P` lines are LM1's own (l. 347, 354, 359); AP-S and AP-NS have none; AP-NS has only `LMM_1 NOTIFY` (l. 585). Candidate B (AP-S or AP-NS granted, as NXP's `configs/other/mx95evkrpmsg.cfg` does) is not what the Toradex file says. The SM's `CpuStart`/`CpuStop` need `EXCLUSIVE` and `LmmBoot`/`LmmShutdown` need `PRIV` (`rpc_scmi_cpu.c`, `rpc_scmi_lmm.c`). That the generated `cpuPerms` of the agents are `NONE`, and that the board runs this SM build, are not settled: the configtool mapping was not read and the 7.8.0 pin of the SM is not shown | imx95-verdin-sm-config.md §9.4-§9.5 (`mx95evk.cfg` @ `af1e370` l. 342-354, 587 gives the same shape) | read from source (cfg lines and checks); inferred (generated `cpuPerms`, same SM as the board). Nothing was run on a board, so no denial is observed |

The observed absence of the vendor CPU/LMM protocols in Linux's SCMI node does
not settle `CPU_M7P`: it only says Linux does not bind those protocols
(observed 2026-11-27); it is not an SM rights list.

## What the M7's logical machine would need (inferred)

Nothing in the Zephyr tree states these; they follow from the SCMI calls above.
They are untested. Where the `mx95evk` reference configuration (table above)
speaks, it is noted; the Verdin configuration is unread.

1. **A channel.** An SCMI agent for the M7 LM wired to MU5 channel 0 and a
   shared-memory window at `0x44611000` (size 0x80), reachable from the M7 MPU
   map. Otherwise `scmi_protocol` init fails at boot. `mx95evk` gives the M7 LM
   `MU5_A` (read from source, table above); the window is open.
2. **Protocol visibility.** Base, power (0x11), clock (0x14) and, for
   `soc_init`'s CPU call, the NXP CPU protocol (0x82). Pin control (0x19) only
   if pinctrl is used. The CPU-domain call (`soc.c:369-377`) comes after the
   display block, so a missing 0x82 would fail `soc_init` only after the
   display clocks were already programmed.
3. **Power-domain permission on DISPLAY (13) and CAMERA (3).** The M7 LM needs
   power-state set/get rights on both, or `soc_init` returns `-EACCES` and
   stops. Under `mx95evk` the M7 agent has none and only AP-NS holds them (read
   from source, table above), so the DSI `soc_init` path would be denied there
   (inferred from that table; Verdin open). OFF must not be requested from the
   M7 while Linux uses the display.
4. **Clock permissions** on VIDEOPLL1_VCO (18), VIDEOPLL1 (19), DISP1PIX (80),
   MIPIPHYPLLBYPASS (67), MIPITESTBYTE (69), plus parent-set and rate-set
   rights. Under `mx95evk` only AP-NS holds them (read from source, table
   above). Shared PLLs mean Linux and the M7 would fight over rates, so a
   split-ownership display is not expressible by SCMI alone (inferred). For an
   LVDS panel the list is `LDBPLL_VCO` (37), `LDBPLL` (38) and the DISP pixel
   clock (IDs in `imx95-dpu-scmi-ids.md` §2, `dev_sm_clock.h` `:105-106`,
   `:149` per that note; not re-fetched here). The LDB pixel clock itself is
   the fixed-factor `ldb_pll_div7` on the Linux side, not an SCMI clock ID.
5. **MMIO access to the display blocks.** SCMI does not grant register access.
   The resource-protection configuration (TRDC-style domain assignment in the
   SM's board configuration) must give the M7's domain access to the DPU
   (`0x4b400000`), DISPLAYMIX blk-ctrl, DPU IRQSTEER (`0x4b0b0000`), and the
   scanout memory, and route the DPU interrupt (NVIC 215 via the M7 DT) to the
   M7. Under `mx95evk` the DC, DISPLAYMIX, LVDS, MIPI and VIDEO_PLL1 resources
   are `OWNER` in AP-NS and the M7 LM lists none (read from source,
   imx95-sm-display-lm.md, `mx95evk.cfg` @ `af1e370` l. 599, 616-632, 790-794, 878).
6. **Linux must not own the same resources.** If the A55 LM's DPU/DISPLAYMIX
   and clocks are not released, the SM will deny the M7 (`SCMI_DENIED` =
   `-EACCES`; for clock enable the Zephyr helper then silently returns 0, see
   above).

`verdin-imx95.cfg` has been read (imx95-verdin-sm-config.md §9, 2026-11-29,
read from source): the M7 LM holds no display, DPU, LDB or display-clock line,
and AP-NS owns them (§9.4). So items 5 and 6 are met by the file in the
negative: the display is Linux's under the shipped config. Items 1 to 4 and the
shmem window stay hypotheses (inferred); no board run exercised them.

## Gaps and risks for the Verdin iMX95 (inferred)

- No upstream Verdin board: `imx95_evk` DT values (MU, shmem, IRQs) are the EVK
  defaults and must be reconciled with the Toradex SM configuration.
- The upstream display SCMI path targets MIPI-DSI; the Verdin/Mallow panel is
  LVDS, so VIDEOPLL1/DSI settings do not apply and no LDB support exists.
- `dwc_mipi_dsi_init` passes a pointer as the rate and uses clock ID 0; do not
  rely on it for anything.
- `scmi_power_state_set` is followed by an unbounded poll loop in `soc_init`
  (`soc.c:245-250`): a power domain that stays off hangs boot rather than
  failing.

## Not done

- No board access. The Toradex SM configuration (`verdin-imx95.cfg`) was not
  re-read here; its content is quoted from
  [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9 (read from source,
  2026-11-29, fork commit `9e5555333eb27c75dc670945443a13dfc2760f16`). The
  imx-sm facts in the reconciliation table are quoted from the other notes'
  reads at the pin, not re-fetched here. Open: whether that fork commit is the
  SM in the BSP 7.8.0 image, and the generated `cpuPerms`.
- Nothing built or run; the SCMI calls were not exercised.
- Linux-side SCMI use of the same clock and power IDs was not compared here;
  see [imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md).
