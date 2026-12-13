# i.MX95 display clocks for an M7 display owner: sources, rates, who may set them

Source study, written 2026-11-29. Scope: SoW §5.1 / §9 M2 (WP3), the "clocks"
half of the first ownership question. **No board was accessed and nothing was
built or run for this note.** It states no hardware result. Board values that
appear below were recorded by other items; each carries its own run date.

Tags: **read from source** (file at the pin of §1), **observed** (a board value
recorded in a dated snapshot of this repository, date given), **inferred**
(my deduction, no source states it).

Reused, not repeated: the clock IDs and the SM permission model are worked out
in [imx95-display-clocks.md](imx95-display-clocks.md) (2026-11-28); the Verdin
SM config read is [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9
(2026-11-29); the Zephyr SCMI reach is [imx95-m7-scmi.md](imx95-m7-scmi.md);
the panel overlay is [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md);
the feasibility summary is [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md);
the pin index is [imx95-source-pins.md](imx95-source-pins.md). Not merged when this
was written, so not used: `docs/imx95-m7-panel-timing.md`. The SCMI IDs in this
note are checked against the Toradex fork headers in
[imx95-display-scmi-ids.md](imx95-display-scmi-ids.md#31-the-same-ids-in-the-toradex-sm-fork-read-from-source-2026-11-30) (§3.1).

## 1. Sources and pins

| Id | Source | Pin | Read for this note |
|---|---|---|---|
| K1 | NXP linux-imx, <https://github.com/nxp-imx/linux-imx/tree/lf-6.6.52-2.2.2> | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (`HEAD` of a local checkout, 2026-11-29) | `arch/arm64/boot/dts/freescale/imx95.dtsi` (`ldb_pll_div7` l. 345-352, `dpu` l. 2604 ff.), `imx95-19x19-verdin-panel-cap-touch-10inch-lvds.dts` (`&ldb` l. 43-46), `drivers/gpu/drm/bridge/imx/imx95-ldb.c`, `drivers/gpu/drm/imx/dpu95/dpu95-framegen.c`, `drivers/clk/imx/imx95-blk-ctrl.c` |
| K2 | Toradex linux-toradex, <https://git.toradex.com/linux-toradex.git> | commit `64f85d65c112c45ceb6c7e0566885afc62b1a551` (BSP 7.8.0 kernel, 6.6.157) | same commit as the Toradex 6.6.157 pin in [imx95-m7-rpmsg-log.md](imx95-m7-rpmsg-log.md) Section 0 (pin `64f85d65`; that it is the running kernel stays **inferred** from the version string). Partly re-read 2026-12-08 (**read from source**): only `imx95.dtsi:345-352` and `:2401-2408` and `imx95-19x19-verdin-panel-cap-touch-10inch-lvds.dts:43-45`, see §7 item 5. Every other K2 DT value is cited secondhand from [imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md) and [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) |
| T1 | Toradex device-tree-overlays, <https://git.toradex.com/device-tree-overlays.git> | commit `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69`, files `overlays/verdin-imx95_panel-cap-touch-10inch-lvds_overlay.dts` and `..._lvds-v2_overlay.dts` | secondhand from [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §1-§4 (read there 2026-11-28); not re-read |
| S1 | NXP imx-sm, <https://github.com/nxp-imx/imx-sm/tree/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec> | tag `rel_imx_sm_2025q3` = tag `lf-6.6.52-2.2.2` = commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` | secondhand from [imx95-display-clocks.md](imx95-display-clocks.md) §2, §4 (`dev_sm_clock.h`, `fsl_clock.c` root-mux table, `rpc_scmi_clock.c`, `fsl_fract_pll.c`, `fsl_ccm.c`) |
| S2 | Toradex imx-sm fork, <https://git.toradex.com/imx-sm-toradex.git> | commit `9e5555333eb27c75dc670945443a13dfc2760f16`, file `configs/verdin-imx95.cfg` (1025 lines) | secondhand from [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9 (read there 2026-11-29); not re-read for the `.cfg` here. The fork's header files `dev_sm_clock.h`, `dev_sm_power.h` and `dev_sm_perf.h` at this same commit were read in [imx95-display-scmi-ids.md](imx95-display-scmi-ids.md#31-the-same-ids-in-the-toradex-sm-fork-read-from-source-2026-11-30) §3.1 (read from source, 2026-11-30): every display clock, power-domain and performance-domain ID used in this note is the same value and name as in NXP imx-sm `af1e3702`, so there are no fork-specific display IDs |
| S3 | NXP `mx95evk.cfg`, same tree as S1, <https://github.com/nxp-imx/imx-sm/blob/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec/configs/mx95evk.cfg> | commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` | secondhand, same docs |
| Z1 | Upstream Zephyr, <https://github.com/zephyrproject-rtos/zephyr/tree/v4.5.0> | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`; this is `ZEPHYR_TAG` in `scripts/prepare-zephyr.sh` | `drivers/display/display_socionext_dpu.c`, `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`, `soc/nxp/imx/imx9/imx95/m7/soc.c`, `drivers/clock_control/clock_control_arm_scmi.c`, fetched 2026-11-29 at `v4.5.0` from raw.githubusercontent.com. The fetcher returned unnumbered text, so Z1 line numbers are hand-counted and ±2 except where this note says otherwise |

Pin caveats (inferred): whether `9e555533` (S2) is the System Manager inside the
board's BSP 7.8.0 image is not shown ([imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §2).
The newer NXP release `rel_imx_sm_2026q3` has a board-specific SM clock hook
for the display (listed from a compare page only, see
[imx95-display-clocks.md](imx95-display-clocks.md) §1). Whether the shipped SM has it is unknown.
The board's DT names a carrier "Verdin Development Board", not Mallow
([imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §2, observed 2026-11-27); the display clocks
below do not depend on the carrier, only the panel overlay does.

## 2. (a) Which sources and roots feed the display path

### 2.1 LVDS (the route this board uses)

| Link in the chain | Parent / source | Tag |
|---|---|---|
| `LDBPLL_VCO` (SM clock 37) → `LDBPLL` (SM clock 38) | a dedicated display-domain PLL pair; `LDBPLL` is **not an input of any CCM root** | read from source (S1, via display-clocks §2.1-§2.2) |
| `ldb_pll_div7` | fixed-factor clock, `clocks = <&scmi_clk IMX95_CLK_LDBPLL>`, `clock-div = <7>`, `clock-mult = <1>` | read from source (K1, `imx95.dtsi:345-352`) |
| `lvds_diN_gate` → LDB pixel input | gate in `lvds_csr` below `ldb_pll_div7`, `CLK_SET_RATE_PARENT` | read from source (K1 `imx95-blk-ctrl.c`, via display-clocks §2.3) |
| `ldb_phy_div` (÷1 or ÷2, 1 bit) → `lvds_chN_gate` → LVDS PHY serial clock | parent `ldbpll`; divider without `CLK_SET_RATE_PARENT` | read from source (K1, same) |
| DPU frame-generator pixel clock | `DSIP_CLK_SEL` in the DPU `CLOCK_CTRL` register is written to `LVDS_PLL_7(fg->id)`, i.e. the `LDBPLL`/7 tap; for LVDS no `clk_set_rate` of `clk_pix` is made | read from source (K1, `dpu95-framegen.c:222-226`) |
| `dispmix_csr` `disp_engineN_sel` | 2-bit mux, parents `videopll1`, `dsi_pll`, `ldb_pll_div7`, `dummy`. Linux registers it, but `dpu95_fg_cfg_videomode` writes the same register bits directly | read from source (K1); "same bits" inferred |
| The video PLL and `DISP1PIX` | `DISP1PIX` root mux: OSC24M, AUDIOPLL1, VIDEOPLL1, VIDEOPLL1; only this root can take VIDEOPLL1. The DPU DT node lists `DISP1PIX` as `pix`, but the LVDS path does not use it | read from source (S1 `g_clockRootMux`, via display-clocks §2.2); "not used by LVDS" inferred |

Answer to (a) for LVDS: the **LDB PLL** (`LDBPLL_VCO` → `LDBPLL`) feeds both the
LDB serial clock and the DPU pixel clock. The **video PLL and the audio PLL are
not in the LVDS path**. They matter only for MIPI-DSI (`VIDEOPLL1` →
`DISP1PIX`) (inferred from the rows above).

Board confirmation (observed 2026-11-27, [observed-2026-11-27.txt](imx95-zephyr/observed-2026-11-27.txt)
clk_summary, as recorded in [imx95-display-clocks.md](imx95-display-clocks.md) §3.1-§3.2):
`ldbpll_vco` 2986200000 Hz, `ldbpll` 497700000 Hz, `ldb_pll_div7` 71100000 Hz (observed 2026-11-27)
with the display controller as consumer; `disp1pix` sits at 24000000 Hz with (observed 2026-11-27)
enable count 0.

### 2.2 DPU bus clocks (not the pixel path, but needed for any DPU register access)

| Clock | SM ID | Root mux inputs | Tag |
|---|---|---|---|
| `DISPAPB` | 75 | OSC24M, SYSPLL1_PFD0_DIV2, SYSPLL1_PFD1_DIV2, FRO | read from source (S1) |
| `DISPAXI` | 76 | OSC24M, SYSPLL1_PFD0, SYSPLL1_PFD1, SYSPLL1_PFD2 | read from source (S1) |
| `DISPOCRAM` | 78 | same as `DISPAXI` | read from source (S1) |

Observed 2026-11-27: `dispapb` 133333333 Hz, `dispocram` 400000000 Hz, `dispaxi`
800000000 Hz, all enabled with the display controller as consumer (observed 2026-11-27)
([imx95-display-clocks.md](imx95-display-clocks.md) §3.2). The DT asks 400 MHz for `dispaxi` (read from source)
(K1; the BSP DT agrees, [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) §3), so the
asked rate did not take effect there. Why is open (§7).

## 3. (b) What Linux sets, and what the panel needs

### 3.1 Rates Linux assigns or requests

| Who | Call or DT property | Value | Tag |
|---|---|---|---|
| 10.1" LVDS overlay (original display), `&ldb` | `assigned-clocks = LDBPLL_VCO, LDBPLL`, `assigned-clock-rates` | 2986200000 Hz, 497700000 Hz (overlay comment: "LDBPLL_VCO = 6 * 7 * pixelclk, LDBPLL = 7 * pixelclk") | read from source (T1, secondhand; NXP's 19x19 EVK file K1 `:43-46` has the same pair) |
| same, V2 display revision | same properties | 2709000000 Hz, 451500000 Hz (64.5 MHz) | read from source (T1, secondhand) |
| the board's running DT | `ldb@4` `assigned-clock-rates` | 2986200000 and 497700000 Hz, i.e. the original set | observed 2026-11-27 |
| `imx95_ldb_bridge_mode_set` | `clk_set_rate(clk_di[ch], adjusted_mode->clock * 1000)`, return value unused | stops at the fixed-factor `ldb_pll_div7`, so no rate request reaches `LDBPLL`; the mode has to match the PLL rate set in the DT | read from source (K1 `imx95-ldb.c:94`); "stops at fixed-factor" inferred (a DT fixed-factor clock has flags 0, display-clocks §2.3) |
| `imx95-ldb.c` mode_valid / `dpu95_fg_cfg_videomode` (LVDS) | rejects > 330 MHz (> 165 MHz single link); no `clk_set_rate` on the pixel clock | | read from source (K1; see display-clocks §3.2) |
| `dpu95_fg_enable_clock` (LVDS) | `clk_prepare_enable(clk_ldb_vco)`, then `clk_ldb` | SCMI enable of `LDBPLL_VCO` and `LDBPLL` | read from source (K1 `dpu95-framegen.c:341-342`) |
| `dispmix_csr` `assigned-clocks` (bus clocks) | `DISPAXI`, `DISPOCRAM`, `DISPAPB` → 400, 400, 133.333 MHz | live values differ for `dispaxi` (§2.2) | read from source (K1); observed 2026-11-27 |

So **Linux sets the LVDS rates once**, from DT, as SCMI `CLOCK_RATE_SET` on
`LDBPLL_VCO` and `LDBPLL` when the `ldb` node probes (inferred: generic
`assigned-clocks` handling, the call path was not re-read), and never again for
a mode change (inferred from the table).

### 3.2 The pixel clock the panel needs

| Item | Value | Tag |
|---|---|---|
| Panel timing, original display (`panel-lvds-native`) | `clock-frequency` 68900000 / 71100000 / 73400000 Hz (min / typ / max); 1280 x 800; h front/back porch 23 / 60 / 71, hsync-len 15 / 40 / 47; v porch 5 / 7 / 10, vsync-len 6 / 9 / 12 | read from source (T1, [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §3) |
| Same on the board | the live `panel-lvds-native` node carries the same values | observed 2026-11-27 |
| Panel timing, V2 display | 64500000 Hz, 1280 x 800, porches 20/20 and 5/5 | read from source (T1, secondhand); not the board's set (observed 2026-11-27) |
| Typical refresh | htotal = 1280 + 60 + 40 + 60 = 1440 and vtotal = 800 + 7 + 9 + 7 = 823, so 71100000 / (1440 x 823) = 59.99 Hz | inferred (arithmetic from the typical values) |
| Required `LDBPLL` for 71.1 MHz | 7 x 71.1 MHz = 497.7 MHz (÷7 tap); the LVDS serial rate is 7 x pixel clock as well, 497.7 MHz | inferred (arithmetic; the 7x serial rate is standard single-link LVDS, not read from a file here) |
| Required `LDBPLL_VCO` | 6 x 497.7 MHz = 2986.2 MHz, matching the overlay | inferred (arithmetic) |

The pixel clock the panel needs is **71.1 MHz typical** (68.9 to 73.4 MHz (read from source)
allowed), reached as `LDBPLL` 497.7 MHz ÷ 7. An exact 71.1 MHz is reachable (read from source)
because the overlay chose the VCO rate for it. Whether the VCO of a different
pixel clock is reachable depends on the fractional-PLL constraints of
`FRACTPLL_SetRate` (floor rounding, "overclocking not supported", display-clocks §4.3),
not checked here (inferred).

## 4. (c) May the M7's logical machine change these over SCMI?

### 4.1 Rights in the shipped Toradex config

[imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.2 records that the fork's `verdin-imx95.cfg`
differs from `mx95evk.cfg` in no display, clock, PLL, `CPU_M7P`, `M7P` or `LMM_*`
line (read from source, S2, 2026-11-29). Its clock lines are therefore the
`mx95evk` ones:

| Clock / resource | Holder in `verdin-imx95.cfg` | Line(s) | Tag |
|---|---|---|---|
| `CLOCK_DISP1PIX`, `CLOCK_DISP2PIX`, `CLOCK_DISP3PIX` (`ALL`) | AP-NS API (Linux) | 570-572 | read from source (S2) |
| `LDB_PLL ALL` (`LDBPLL`, `LDBPLL_VCO`) | AP-NS API | 584 | read from source (S2) |
| `VIDEO_PLL1 OWNER` (`VIDEOPLL1`, `VIDEOPLL1_VCO`) | AP-NS | 879 | read from source (S2) |
| `CLK_DISPAPB`, `CLK_DISPAXI`, `CLK_DISPOCRAM` (`ALL`) | LM0 (SM) | 163-165 | read from source (S2) |
| Any display, pixel, LDB, DSI or display-PD entry in LM1 (the M7's LM, `SCMI_AGENT0`) | none in lines 334-428 | | read from source (S2, the absence) |
| NXP `mx95evk.cfg` for comparison | same split: AP-NS `CLOCK_DISP*PIX ALL` l. 572-574, `LDB_PLL ALL` l. 586, `VIDEO_PLL1 OWNER` l. 878; bus clocks LM0 l. 159-161; nothing in LM1 | | read from source (S3, secondhand from [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §4) |

### 4.2 What the SM does with an M7 request

Per SCMI clock message (S1 `rpc_scmi_clock.c`, via [imx95-display-clocks.md](imx95-display-clocks.md) §4.2,
read from source):

| M7 request on `LDBPLL(_VCO)`, `VIDEOPLL1(_VCO)`, `DISP1PIX`, bus clocks | Needed level | Result for the M7 (level NONE) |
|---|---|---|
| `CLOCK_RATE_GET`, `CLOCK_PARENT_GET`, `CLOCK_DESCRIBE_RATES`, `CLOCK_CONFIG_GET`, `CLOCK_ATTRIBUTES`, `CLOCK_GET_PERMISSIONS` | none | answered |
| `CLOCK_CONFIG_SET` enable or disable | `SET` | `SM_ERR_DENIED` |
| `CLOCK_RATE_SET`, `CLOCK_PARENT_SET` | `EXCLUSIVE` | `SM_ERR_DENIED` |

Answer to (c) (inferred from the config rows and the per-message table, since no
SCMI call from the M7 was observed): **the M7's logical machine may only read
these clocks. It may not set a rate or a parent, and may not enable or disable
them.** That the generated per-agent clock permissions for the M7 are `NONE` is
inferred: the configtool mapping from `.cfg` lines to permissions was not read
([imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4). Whether the board's SM build is
the S2 commit is also inferred (§1). The pending recorded probe
(`docs/imx95-zephyr/scmi-probe-2026-11-28.md`, not merged when this was written)
would show the actual grants with `CLOCK_GET_PERMISSIONS` and is the way to
turn this row into an observation.

If a different SM image gave the M7 `EXCLUSIVE` while Linux kept `ALL`, the SM
does not arbitrate: rate and parent set are last-writer-wins, and an
`LDBPLL` ODIV write changes the output live (read from source, S1, display-clocks §4.3).

## 5. (d) What Zephyr at `v4.5.0` does with these clocks

All rows are read from source at Z1 (2026-11-29).

| Item | Finding |
|---|---|
| `display_socionext_dpu.c` | no clock, clock_control, power-domain or pm_device code; the includes are `display.h`, `gpio.h`, `kernel.h`, `logging/log.h`, `irq.h`, `fsl_dpu.h`, `dt-bindings/display/panel.h` (l. 9-15). The only "pixel" hits are pixel formats. The DPU base for the interrupt registers is hard-coded `0x4B780000` (l. 17). The driver registers with a `NULL` PM slot |
| `nxp_imx95_m7.dtsi`, node `dpu@4b400000` (`socionext,dpu`) | `reg`, `interrupts = <215 0>`, `height`/`width` zero, `status = "disabled"`; **no** `clocks`, `clock-names` or `power-domains` |
| same file, `mipi-dsi@4acf0000` | `clocks = <&scmi_clk 0>` (ID 0, not a defined clock), no `clock-names`, `status = "disabled"` |
| same file, LDB / LVDS | no node at all |
| same file, SCMI | `scmi` with `scmi_clk` (`protocol@14`), `scmi_devpd` (`protocol@11`) and a `disp_mix` power-domain node (`reg = <0xd>`, 13); the display IRQ steer nodes are `disabled` |
| `soc/nxp/imx/imx9/imx95/m7/soc.c`, `soc_init` | the display block (l. 223-361) is guarded by `CONFIG_MIPI_DSI_NXP_DWC`, not by DT status. It uses `scmi_clock_rate_set`, `scmi_clock_parent_set`, `scmi_clock_config_set` and `scmi_power_state_set`, not `clock_control_*`. Sequence: power `PD_DISPLAY` and `PD_CAMERA` on; `VIDEOPLL1_VCO` 4008000000 Hz and `VIDEOPLL1` 446333333 Hz, each enabled; `DISP1PIX` parent `VIDEOPLL1`, rate 148444444 Hz (no enable call); MIPI PHY clocks parent `VIDEOPLL1`, 446333333 Hz. Every call's error is returned, so a denied clock aborts `soc_init` (read from source) |
| LDB clocks in Zephyr | none: no `LDBPLL` rate, parent or enable call anywhere in the files read |
| `clock_control_arm_scmi.c` | `scmi_clock_set_rate` sends `ROUNDS_AUTO` with only `rate[0]` set, i.e. a 32-bit value (l. 98-117), and does no permission check. `scmi_clock_get_rate` (l. 80-96) also has none. `scmi_clock_on_off` (l. 32-68) queries clock attributes and, if the clock is restricted and state control is not allowed, **returns 0 without sending anything** (l. 50-60) |

So Zephyr `v4.5.0` has, for the DSI case only, an SoC-init sequence that
**sets** `VIDEOPLL1`/`DISP1PIX`, and it would be denied on this SM config for the
M7 (inferred from §4). For LVDS the pixel path is not described in Zephyr's
DT at all, and no LDB clock code exists. 497.7 MHz and 2986.2 MHz fit in 32 bits, (inferred)
so the truncating `rate[0]` encoding is not a limit for the LVDS values
(arithmetic, inferred).

A Zephyr display app that calls `clock_control_on` on a display clock gets a
**silent success** on a restricted clock (read from source), so an enable
that was denied would look fine. Only a `CLOCK_RATE_GET` read-back or an
`CLOCK_GET_PERMISSIONS` query tells the truth (inferred).

## 6. (e) Consequences for an M7 scanout

| Case | Verdict | Tag |
|---|---|---|
| M7 sets `LDBPLL_VCO` / `LDBPLL` rate, or any display parent, on the shipped SM config | **blocked**: needs `EXCLUSIVE`, the M7 has no right | inferred (config read from source, SCMI behaviour inferred from the S1 per-message table, not observed) |
| M7 enables or disables the display PLLs or pixel clocks | **blocked**, and the Zephyr helper hides it as success | inferred (the enable denial) / read from source (the helper) |
| M7 reads the rates and the permissions | **possible** with no right. Gives the real rights and the live 497.7 MHz | read from source (S1 checks); not yet observed on the M7 |
| M7 uses rates Linux set | **inherited**: only while Linux (or whoever set them) is running and holds `LDBPLL` on. 497.7 MHz / ÷7 = 71.1 MHz is exactly the panel's typical clock (observed 2026-11-27 for the live values, arithmetic inferred) | observed 2026-11-27 / inferred |
| The M7 stopping or restarting | does not roll back the PLL rate while Linux holds `LDBPLL` on (reset returns `BUSY`) | read from source (S1, display-clocks §4.3) |
| M7 scanout through the same LVDS route while Linux owns the DPU, LDB and LDB clocks | not an M7 clock question: the DPU, `lvds_csr` and `dispmix_csr` MMIO belong to AP-NS in the config. Clock rights are the lesser blocker | read from source (S2) |
| M7 as sole display owner (a rebuilt SM, drafted in [imx95-sm-display-lm.md](imx95-sm-display-lm.md)) | the M7 would need `LDB_PLL` (rate and enable), `PD_DISPLAY` and TRDC access to `dispmix_csr` and `lvds_csr`. Not applicable to the shared board, which forbids boot-partition writes | inferred (board rules in [imx95-board.md](imx95-board.md)) |

Net for an M7 scanout on this board (inferred): rates **cannot be set from the
M7**, so an M7 driver would have to **inherit** Linux's 497.7 MHz PLL setting (inferred)
(the panel's 71.1 MHz typical) and read it back over SCMI to check, or the SM (inferred)
config must change. Because the DPU, the LDB and its clock gates are also Linux's, scanout
by the M7 is blocked first by the resource assignment
([imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.5), and the clock question only matters
after that. The `DISP1PIX` / `VIDEOPLL1` code in Zephyr's `soc_init` is the DSI
path and not what the LVDS panel needs. The upstream DPU driver has no pixel-clock
or LDB support, so an LVDS M7 driver needs new code in any case
([imx95-m7-scmi.md](imx95-m7-scmi.md), [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md)).

## 7. Open questions

1. Does the SM build in BSP 7.8.0 equal fork commit `9e555533`, and does it carry
   a board-specific clock hook as `rel_imx_sm_2026q3` does? (§1, inferred)
2. What do `CLOCK_GET_PERMISSIONS` and `CLOCK_RATE_GET` return for IDs 37, 38, 18, 19, 80, 75, 76 and 78 from the M7
   agent on the shipped SM? Needs the SCMI probe run; not observed.
3. Why does `dispaxi` run at 800 MHz when the DT asks 400 MHz? Did the SM refuse (observed 2026-11-27)
   the request or does the SM default win? No clock error was recorded in the
   snapshots, but no one looked for one specifically (observed 2026-11-27).
4. Does the generated `config_scmi.h` for the Verdin config match `mx95evk`'s? The cfg line to permission mapping was
   not read for the fork (§4.2).
5. Toradex kernel pin K2: K2 is the same commit that [imx95-m7-rpmsg-log.md](imx95-m7-rpmsg-log.md) (Section 0, read
   2026-12-07) pins for the Toradex 6.6.157 tree, `64f85d65c112c45ceb6c7e0566885afc62b1a551` (branch
   `toradex_6.6-2.2.x-imx`, BSP 7.8.0 `SRCREV_machine`); the commits do not differ. That this commit is the running
   `6.6.157-7.8.0` kernel stays **inferred** from the version string. Re-read 2026-12-08 at that commit (fetched over
   HTTPS from the K2 URL, `git fetch --depth 1 --filter=blob:none`, then `git show`; **read from source**), only the
   lines this note relies on: `imx95.dtsi:345-352` (`ldb_pll_div7`, `IMX95_CLK_LDBPLL`, `clock-div = <7>`) matches K1;
   `imx95.dtsi:2401-2408` (`dispmix_csr` `assigned-clocks` DISPAXI, DISPOCRAM, DISPAPB; rates 400000000, 400000000,
   133333333; parents SYSPLL1_PFD1, SYSPLL1_PFD1, SYSPLL1_PFD1_DIV2) confirms the 400 MHz `dispaxi` request cited in §2; (read from source)
   `imx95-19x19-verdin-panel-cap-touch-10inch-lvds.dts:43-45` (`&ldb` `assigned-clocks` LDBPLL_VCO and LDBPLL, rates
   2986200000 and 497700000). The K2 row of the pin table says the same. The
   overlays T1 (`e9a3ca6f...`) were **not** re-read and stay open. The Mallow-specific DT was not found in the overlays;
   the board's DT says Development Board (§1).
6. The fractional-PLL limits for pixel clocks other than 71.1 MHz are not (not measured)
   checked (§3.2).
7. Zephyr at a pin newer than `v4.5.0` was not read.
