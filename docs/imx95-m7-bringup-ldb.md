# i.MX95 M7: ordered bring-up before the DPU (power, clocks, display CSR, LDB, panel)

Source study, dated 2026-11-29. Scope: SoW §5.1 / §9 M2 (WP3), the display
path up to the DPU's output. **No board was accessed, nothing was built or
run, and nothing here is a hardware claim.** Every step carries one tag:

- **read from source**: a pinned file (§1) says it. The ordering is then the
  order in that code, which is Linux's, not a proven hardware requirement.
- **inferred**: concluded from what was read, or taken from kernel-core
  behaviour that was not read at the pin.

The DPU's own steps (ExtDst, FetchUnit, FrameGen, interrupts) are **not** in
this note. They are in [imx95-m7-bringup-dpu.md](imx95-m7-bringup-dpu.md),
which another item is writing (it may not exist yet).

This note builds on, and does not repeat, the following. All were read-only.

| Topic | Note |
|---|---|
| Clock IDs, CCM muxes, SM permission model, PLL write sequence | [imx95-display-clocks.md](imx95-display-clocks.md) |
| Power domain IDs, what the SM restores after power-up, reset domains | [imx95-display-power.md](imx95-display-power.md) |
| LDB / PHY / CSR register fields, Zephyr-side gaps, DT design | [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) |
| LVDS route, Linux bring-up order for one channel | [imx95-m7-lvds-route.md](imx95-m7-lvds-route.md) |
| Panel timings and overlay, backlight and PWM from the overlay | [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) |
| Zephyr's SCMI client and `soc_init()` | [imx95-m7-scmi.md](imx95-m7-scmi.md) |
| Genpd state of the display CSR nodes (`docs/imx95-display-genpd.md`) | Does not exist yet at this commit; not read |
| Panel timing for the M7 (`docs/imx95-m7-panel-timing.md`) | Does not exist yet at this commit; not read |
| Backlight PWM, panel GPIOs, pin mux (`docs/imx95-m7-panel-control.md`) | Does not exist yet at this commit; not read. Steps 15-16 below are provisional until it lands |

## 1. Sources and pins

| Id | Source | Pin | Used for |
|---|---|---|---|
| LX | NXP linux-imx, <https://github.com/nxp-imx/linux-imx> | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` | `drivers/gpu/drm/bridge/imx/imx95-ldb.c`, `imx-ldb-helper.{c,h}`, `imx95-pixel-link.c`, `imx95-pixel-interleaver.c`; `drivers/phy/freescale/phy-fsl-imx8mp-lvds.c`; `drivers/clk/imx/imx95-blk-ctrl.c`; `drivers/firmware/arm_scmi/scmi_pm_domain.c`; `drivers/clk/clk-scmi.c`; `drivers/gpu/drm/imx/dpu95/dpu95-framegen.c`; `arch/arm64/boot/dts/freescale/imx95.dtsi`; `imx95-19x19-verdin-panel-cap-touch-10inch-lvds.dts` |
| TDX | Toradex linux-toradex, <https://git.toradex.com/linux-toradex.git> | commit `64f85d65c112c45ceb6c7e0566885afc62b1a551` (the 6.6.157 kernel) | Board DT context only, via [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md). Not re-read by this item |
| TDO | Toradex device-tree-overlays, <https://git.toradex.com/device-tree-overlays.git> | commit `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69` | The 10.1" panel overlays (PLL rates, backlight, GPIO), via [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md). Not re-read by this item |
| SM | NXP imx-sm, <https://github.com/nxp-imx/imx-sm> | tag `rel_imx_sm_2025q3` = commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` | `devices/MIMX95/sm/dev_sm_power.{h,c}`, `dev_sm_config.c`, `dev_sm.c`; `sm/rpc/scmi/rpc_scmi_power.c`, `rpc_scmi_clock.c`; `devices/MIMX9/drivers/fsl_fract_pll.c`. Via the two SM notes above |
| ZP | Zephyr, <https://github.com/zephyrproject-rtos/zephyr> | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`; this is `ZEPHYR_TAG` in `scripts/prepare-zephyr.sh` (line 17) | `soc/nxp/imx/imx9/imx95/soc.c`, `drivers/clock_control/clock_control_arm_scmi.c`, `drivers/firmware/scmi/`. Via [imx95-m7-scmi.md](imx95-m7-scmi.md). The older notes also cite Zephyr `main` commit `e53873cbd0ef45d63ef9ded1a45d10717e7c71d7` for the DPU driver; nothing here depends on it |
| MCUX | NXP mcuxsdk-core, <https://github.com/nxp-mcuxpresso/mcuxsdk-core> | commit `19b4cd9c4151edd6165306c82e750b06a9a4c54b` | `drivers/ldb_1/fsl_ldb.c`: a second opinion on the LDB register writes, via [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) |

Limits, stated plainly:

- **Line numbers.** This node could not fetch raw files (network commands were
  refused and the local kernel clone holds no checked-out tree), so this item
  re-read nothing from the pins. The `file:line` column below reuses the
  hand-counted numbers the sibling notes recorded, marked "approx.", and falls
  back to the function name, which is the reliable anchor. Before quoting a
  number elsewhere, check it with `grep -n` on a checkout of the pin.
- **Kernel pin.** The board runs 6.6.157-7.8.0. No NXP tag matches it; that
  the Toradex tree carries the same drivers is **inferred** in the sibling
  notes.
- **SM config.** Every permission statement is NXP's `mx95evk` reference.
  Toradex's `verdin-imx95.cfg` was not read by this item (see the sibling
  notes; another item is on it). Under `mx95evk` the M7 agent holds **none**
  of the SCMI rights in the "SCMI" rows below, so the sequence is what an M7
  that **owns** the display would do, not something stock firmware lets an M7
  do.
- **No reference manual** was read. Bit names are the ones Linux and MCUX use.

## 2. Ownership key for the "How" column

| Value | Meaning |
|---|---|
| **SCMI** | A request to the System Manager over the M7's SCMI channel: power protocol 0x11, clock protocol 0x14 (IDs from [imx95-display-clocks.md](imx95-display-clocks.md) §2.1). Needs the matching SM permission |
| **direct MMIO** | An M7 register write to a display-mix block. The SM does not mediate these; they need TRDC access to the block ([imx95-display-clocks.md](imx95-display-clocks.md) §2.3, inferred) and the domain powered |
| **none** | Nothing to do on the M7: the SM does it, or the value is a fixed ratio |

## 3. The ordered sequence

Single LVDS link, channel 0, 24-bit SPWG, the 1280 x 800 panel of
[imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) (typical pixel clock
71.1 MHz). Offsets are within the block named in the "Register / ID" column. (read from source)
Block bases are `dispmix_csr` 0x4b010000, `lvds_csr` 0x4b0c0000, pixel
interleaver 0x4b0d0000 (SoC addresses from the DT, not board addresses).

| # | Action | Register / ID | Ordering constraint | How | file:line | Tag |
|---|---|---|---|---|---|---|
| 0 | Hold MMIO access to the three blocks and SCMI rights below | TRDC D for `dispmix_csr`, `lvds_csr`, interleaver; SCMI `pdPerms[13] >= SET`, `clkPerms` on 37/38 `EXCLUSIVE`, on 75/76/78 `SET` | Before step 1. Without TRDC the first write faults; a denied SCMI enable is a silent success in Zephyr's helper | none (a configuration, not an action) | SM `configs/mx95evk/config_scmi.h:452-453` (AP-NS has `PD_DISPLAY`; M7 line is `:94`, `PD_M7` only), approx.; ZP `clock_control_arm_scmi.c:50-60` | read from source (SM, ZP); that Verdin's cfg matches is inferred |
| 1 | Power on the display mix | SCMI power domain 13 (`IMX95_PD_DISPLAY`, `DEV_SM_PD_DISPLAY`), `POWER_STATE_SET` ON, then poll `POWER_STATE_GET` until ON, with a bound | First. Every later register or PLL step needs it (`LDBPLL` is usable only while the domain is on). There is no separate LVDS or PHY domain. `PD_CAMERA` (3) is for DSI only | **SCMI** | SM `dev_sm_power.h:84`; `rpc_scmi_power.c:606-611` (needs `>= SET`); LX `imx95.dtsi` (`dpu`, `lvds_csr`, `ldb0_phy`, `dispmix_csr` on `IMX95_PD_DISPLAY`, by node label); ZP `soc.c:236-250` (DSI-only today, unbounded poll) | read from source |
| 2 | Let the SM finish its post-power-up load | SM `DEV_SM_DisplayConfigLoad`: TRDC D reload, board `SM_DISPLAY_CONFIG` list (empty in `mx95evk`), LDB PLL context restore | Happens inside step 1 on a real off-to-on change. A second ON vote on a live domain does not repeat it. All other display registers are lost on any power cycle and must be redone from step 3 | none | SM `dev_sm_config.c:212-248`; `dev_sm.c:228-229` | read from source |
| 3 | Enable the display APB clock | SCMI clock 75 (`DISPAPB`), `CLOCK_CONFIG_SET` enable | After step 1, before any CSR, PHY or interleaver access. Linux enables it at CSR probe and around every PHY `init`/`power_on`/`power_off`. Its rate is Linux's DT-assigned 133.333 MHz (parent `SYSPLL1_PFD1_DIV2`); changing it needs `EXCLUSIVE` and belongs to LM0 under `mx95evk`, so the M7 enables only | **SCMI** | LX `imx95-blk-ctrl.c:298,354-355` (CSR probe leaves APB on), approx.; `phy-fsl-imx8mp-lvds.c:109-179` (APB around PHY ops), approx.; `imx95.dtsi` `dispmix_csr` assigned clocks | read from source |
| 4 | Enable the AXI and OCRAM clocks | SCMI clocks 76 (`DISPAXI`), 78 (`DISPOCRAM`), enable. DT-assigned 400 MHz each | After step 1. Not an LDB need: the DPU fetch path needs them, so the order against the DPU steps is in [imx95-m7-bringup-dpu.md](imx95-m7-bringup-dpu.md) | **SCMI** | LX `dpu95-drv.c:121-139` (runtime resume enables axi, apb, ocram), approx. | read from source (that they are DPU-side only is inferred) |
| 5 | Set the LDB PLL VCO rate and enable it | SCMI clock 37 (`LDBPLL_VCO`), `CLOCK_RATE_SET` 2 986 200 000 Hz, enable | After step 1. Before step 6, because the output divider (ODIV) is computed from the current VCO rate. A rate change relocks the PLL (output gated meanwhile) and a failed lock leaves it off. The M7 must be the only rate writer | **SCMI** | LX `imx95-19x19-verdin-panel-cap-touch-10inch-lvds.dts:43-46` (`assigned-clocks`, rates `<2986200000>, <497700000>`); SM `fsl_fract_pll.c:232-312,364-460` (approx., via [imx95-display-clocks.md](imx95-display-clocks.md) §4.3) | read from source (rates come from the NXP EVK overlay; the Toradex overlay value is the same, recorded in [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §4) |
| 6 | Set the LDB PLL output rate = 7 x pixel clock and enable it | SCMI clock 38 (`LDBPLL`), parent `LDBPLL_VCO`; `CLOCK_RATE_SET` 497 700 000 Hz (VCO / 6), enable | After step 5. 497.7 MHz / 7 = 71.1 MHz = the panel's typical pixel clock (arithmetic). A different panel rate means a different pair: how to derive an exact one is not read | **SCMI** | same as step 5; clock IDs SM `dev_sm_clock.h` (37, 38) | read from source (rates); arithmetic is inferred |
| 7 | Derive the LDB pixel clock | `ldb_pll_div7` = `LDBPLL` / 7, a DT `fixed-factor-clock`, no register and no SCMI ID | Follows from step 6. It does not forward rate requests, so Linux's `clk_set_rate` at mode set changes nothing in the SM | none | LX `imx95.dtsi` (`ldb_pll_div7`); `imx95-ldb.c` `imx95_ldb_bridge_mode_set` | read from source (no forwarding is inferred in [imx95-display-clocks.md](imx95-display-clocks.md) §3.2) |
| 8 | Select the DPU pixel source for the LVDS route | `dispmix_csr` `CLOCK_CTRL` (offset 0x0), bits [1:0] (display engine 0) = 2, "LDB PLL / 7". The register is the `disp_engine0_sel` mux in `imx95-blk-ctrl.c`; the frame generator writes it directly | After steps 5-6 and before the DPU frame generator is enabled. It is a mux in a display-mix CSR, not an SCMI clock | **direct MMIO** | LX `imx95-blk-ctrl.c` (`disp_engine0_sel`, parents `videopll1`, `dsi_pll`, `ldb_pll_div7`, `dummy`); `dpu95-framegen.c` `dpu95_fg_cfg_videomode` (`LVDS_PLL_7(fg->id)` for non-DSI) | read from source (that the value 2 equals parent index 2 is inferred from the bit layout) |
| 9 | Pick the PHY clock divider for a single link | `lvds_csr` offset 0x0 bit 0 (`ldb_phy_div`, `LVDS_PHY_DIV2`): clear = PHY clock `LDBPLL` / 1 = 7 x pixel clock | Before the channel gate (step 10). Set only for dual-link split mode (3.5 x). The divider has no `CLK_SET_RATE_PARENT` | **direct MMIO** | LX `imx95-blk-ctrl.c` (`ldb_phy_div`); `imx95-ldb.c` `imx95_ldb_bridge_atomic_enable` | read from source (the 7x / 3.5x ratios are inferred arithmetic) |
| 10 | Open the LVDS clock gates, channel then pixel | `lvds_csr` offset 0x0: `lvds_ch0_gate` bit 1, `lvds_di0_gate` bit 3. The gates are `CLK_GATE_SET_TO_DISABLE`: **clear** the bit to enable. Parents: `ch0` from `ldb_phy_div`, `di0` from `ldb_pll_div7` | After steps 6-7 and 9: both parents must already run. In Linux this is the first thing `atomic_enable` does (`clk_prepare_enable(clk_ch)`, then `clk_di`). Linux's SCMI enable of `LDBPLL` happens through this parent chain; an M7 does it explicitly in steps 5-6 | **direct MMIO** | LX `imx95-blk-ctrl.c` (gate bit numbers 1-4); `imx95-ldb.c` `imx95_ldb_bridge_atomic_enable` | read from source |
| 11 | Pixel interleaver: bypass | `dispmix_csr` `PIXEL_INTERLEAVER_CTRL` (offset 0x4) = 0. Optional: pulse the interleaver channel `SWRST` (offset 0x20, bit 1, 10-20 us) and write its `CTRL` polarity bits (offset 0x0: HSYNC bit 9, VSYNC bit 10, DE bit 11) as Linux does | After the display APB clock (step 3). Before the pixel link is enabled (step 12). Whether the reset is required is not read | **direct MMIO** | LX `imx95-pixel-interleaver.c` (probe reset, `mode_set`); [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) §3.2 | read from source (that a single channel may skip the interleaver block is inferred) |
| 12 | Pixel link: valid, then enable | `dispmix_csr` pixel-link `CTRL` (offset 0x8): set `PL_VALID(0)` (bit 1), then `PL_ENABLE(0)` (bit 0). Disable reverses | After steps 8 and 11. Zephyr's DSI `soc_init()` writes the same register field `PIXEL_LINK_CTRL` directly, so a register-level path exists in the M7 SoC header | **direct MMIO** | LX `imx95-pixel-link.c` `imx95_pl_bridge_enable` / `imx95_pl_bridge_disable`; ZP `soc.c:268-274` | read from source |
| 13 | LVDS PHY: enable bandgap, wait, enable the channel | `lvds_csr` PHY 0 control (offset 0x8): set `BG_EN` (bit 2), clear `DISABLE_LVDS` (bit 1); wait 15-20 us if the bandgap was off; set `CH_EN` (channel bit; its position is unresolved, see §4); wait 5-10 us. Tuning fields Linux writes: `PRE_EMPH_EN` bit 4, `PRE_EMPH_ADJ` = 3, `CC_ADJ` = 2 | After steps 3 and 10. Before the LDB control write (step 14). The MCUX driver waits 100 ms between its two PHY writes; Linux's shorter waits are the ones this board's kernel uses | **direct MMIO** | LX `phy-fsl-imx8mp-lvds.c:109-179` (approx.; `init`, `power_on`); [imx95-m7-lvds-route.md](imx95-m7-lvds-route.md) §3.3; MCUX `fsl_ldb.c` `LDB_Init` | read from source (which timing the PHY really needs: open) |
| 14 | LDB control: channel mode, width, mapping, polarity, last | `lvds_csr` offset 0x4, one write of the whole shadow word: `CH0_MODE` [1:0] = 1 (from DI0), `DATA_WIDTH_CH0_24` bit 5, `BIT_MAP_CH0_JEIDA` bit 6 clear (SPWG), VSYNC polarity bit 9 and HSYNC bit 13 per the mode's sync polarity, `VSYNC_ADJ_EN` bit 19 | After step 13. Last LDB write in Linux's `atomic_enable`. `LDB_CTRL` is reset to 0 on runtime resume, so it must be rewritten after every power cycle. The 24-bit SPWG choice follows from the panel's `data-mapping` `vesa-24` | **direct MMIO** | LX `imx95-ldb.c:482,501-519` (runtime resume zeroes the control register), approx.; `imx95_ldb_bridge_atomic_enable`; `imx-ldb-helper.h` | read from source (`vesa-24` to SPWG 24-bit is inferred, the mapping code was not read) |
| 15 | Panel supply and enable line | Overlay: `panel-lvds` node. Enable GPIO of the pwm-backlight is `gpio5` line 4 on the native overlay (active high). Panel supply: not read | Panel `prepare` in Linux runs **before** the LDB's `atomic_enable` (bridge-chain `pre_enable` runs sink-first) and its `enable` after it; the LDB has no `pre_enable`. A Zephyr driver chooses its own order, with the LVDS clock running before the panel is enabled | **direct MMIO** (GPIO) or **SCMI** (pin protocol 0x19 for pad mux); which is not read | TDO overlay (via [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §5); DRM bridge ordering not read at the pin | inferred |
| 16 | Backlight on, last | `pwm-backlight` on `&tpm5` channel 0, period 6 666 667 ns, polarity inverted on the native original overlay, default level 4 of `0 45 63 88 119 158 203 255`; enable GPIO as step 15. The TPM5 module clock and its SCMI ID were not read | After the LDB is running and the DPU is scanning real pixels (the DPU steps), so that the panel does not light on an undefined frame. Linux's backlight is switched by the panel's `enable` hook, after the LDB `atomic_enable` | **direct MMIO** (TPM, GPIO); **SCMI** for the TPM clock (inferred) | TDO overlay (via [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §5); [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) §4.3 | inferred |

Teardown is the reverse (read from source for the LDB: `atomic_disable` drops
its runtime-PM reference; the pixel link clears `ENABLE` then `VALID`). The
domain must not be switched off before the DPU is stopped; Linux itself may
power it off when its own DPU suspends ([imx95-display-power.md](imx95-display-power.md)
§6-§7, inferred).

## 4. Facts and gaps the table rests on

### 4.1 What the pinned Zephyr already has (read from source, ZP, via [imx95-m7-scmi.md](imx95-m7-scmi.md))

- An SCMI client with a power-domain protocol (`scmi_power_state_set/get`,
  `power.c:28,67`) and a clock-control driver. `clock_control_arm_scmi.c:50-60`
  makes an enable silently succeed when the clock has restrictions and state
  control is not allowed, so step 3-6 enables must be read back.
- `soc_init()` powers `IMX95_PD_DISPLAY` and `IMX95_PD_CAMERA`, writes
  `PIXEL_LINK_CTRL` and sets `VIDEOPLL1` / `DISP1PIX` / MIPI clocks, **only**
  under `CONFIG_MIPI_DSI_NXP_DWC` (`soc.c:223-361`). Steps 1, 3-6 and 8-14 are
  therefore not reachable from an LVDS-only image without new code.
- No LDB, LVDS CSR, PHY, pixel-link or interleaver node, binding or driver
  (the design for one is [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) §5).
- No `LDBPLL`, `DISPAPB`, `DISPAXI` clock-ID constants beyond the SCMI IDs the
  binding already mirrors from the SM numbering (clock IDs are the same
  numbers on both sides, read from source per
  [imx95-display-clocks.md](imx95-display-clocks.md) §2.1).

### 4.2 Resets (read from source)

No step above is an SCMI reset. The display reset domains (`DISP0_RESETN` 20,
`DISP1_RESETN` 21, `LVDS_RESETN` 22, `DISPLAYMIX` 45) need `rstPerms >=
EXCLUSIVE`, which `mx95evk` gives no agent. The mix power-up is the reset
(SM `fsl_reset.c:263-285,508`; `rpc_scmi_reset.c:541-546`; both approx., via
[imx95-display-power.md](imx95-display-power.md) §5). Block-level resets the
OS does are register writes: the interleaver `SWRST` (step 11) and the LDB
control zeroing (step 14).

### 4.3 What this note cannot say

The step order is Linux's. Linux orders blocks through DRM's atomic helpers:
CRTC enable (the DPU frame generator turns on its clocks and writes
`CLOCK_CTRL`) and then the encoder and bridge chain (pixel link, LDB). That core
ordering was not read at the pin (**inferred**), and it means steps 8-14 may
interleave with the DPU's own steps. The DPU note owns that interleaving.

## 5. Open questions

1. **Does the M7 have any of these rights on this board?** Under `mx95evk` the
   M7 has none of the SCMI rights in steps 1, 3-6 and no TRDC proof for the
   three CSR blocks. Toradex's `verdin-imx95.cfg` is unread here.
2. **Exact line numbers.** Re-count every "approx." row on a checkout of the
   pins (§1 limits). The direct-write rows quote function names.
3. **`CH_EN` bit position** in the PHY control register is unresolved
   ([imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) §3.1). A driver must take it
   from the reference manual, which was not read.
4. **Which DPU display stream feeds the LDB.** Linux sends stream 0 to LDB
   channel 0 (`CH0_MODE` = 1). The MCUX example picks display 1 for LVDS, and
   Zephyr's DPU driver hard-codes 0x4B780000. Unsettled (same note, §3.4).
5. **Exact PLL pair for another pixel clock.** Only the 2986.2 / 497.7 MHz pair (read from source)
   for 71.1 MHz is on record. Whether `LDBPLL` can hit exactly 7 x an arbitrary (read from source)
   rate is the SM's fractional-PLL code, not read.
6. **Is the interleaver reset required**, and can step 11 be skipped on one
   channel? Not read.
7. **Panel supply, enable and backlight owners.** The panel's supply, the pad
   mux for the enable line and PWM, and the TPM5 clock ID were not read; they
   wait on `docs/imx95-m7-panel-control.md`. Steps 15-16 are provisional.
8. **What an M7 access to an unpowered display mix does** (bus error, hang or
   zeros) was not read in any source. Step 1's poll must be bounded and
   checked before step 3.
9. **Bridge-chain order in the DRM core** (panel prepare before, enable after the
   LDB) was not read at the pin.
10. **Concurrent Linux.** If Linux keeps the display nodes, the two PLL writers of
    steps 5-6 collide ([imx95-display-clocks.md](imx95-display-clocks.md) §5).
    This sequence assumes the M7 is the only owner.
