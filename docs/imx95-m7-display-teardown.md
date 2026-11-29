# i.MX95 M7 display teardown: ordered disable sequence before remoteproc stops the core

Date of this note: 2026-11-29.

Question: when a Zephyr driver on the i.MX95 Cortex-M7 has driven the display
(DPU + LDB/LVDS), what must it do, in what order, before remoteproc stops the
core, so that nothing keeps scanning memory the M7 no longer owns and Linux
`imx-drm` can later bring the display up again?

This is a **source reading only**. No board was accessed and nothing was built
or run, so **no timing here is measured** (every timing is *not measured*).
Findings carry one of two tags: **read from source** (the cited file and line at
the cited pin) or **inferred** (reasoned from those reads). Nothing in this
file is *observed*.

The enable order is in `docs/imx95-m7-bringup-ldb.md` and
`docs/imx95-m7-bringup-dpu.md` (neither is on this branch yet, so they are not
linked; this note derives its order from the pinned source below, not from
them). Recovery from a stopped or crashed M7 is in
[imx95-m7-recovery.md](imx95-m7-recovery.md); the stop procedure is in
[imx95-m7-runbook.md](imx95-m7-runbook.md) and
[../scripts/imx95-m7-rproc.sh](../scripts/imx95-m7-rproc.sh).

## 0. Scope caveat

On the shipped Verdin SM configuration the M7 owns no display resource: it has
no power-domain or clock permission for the display path (verdict recorded in
[imx95-verdin-sm-config.md](imx95-verdin-sm-config.md),
[imx95-display-power.md](imx95-display-power.md) and
[imx95-display-clocks.md](imx95-display-clocks.md); those notes' `mx95evk`
permissions are NXP's reference). The sequence below therefore applies only to
a configuration in which the M7 has been given the display; it is the reverse
of an enable sequence that is itself not runnable on the shared board today.
Nothing here is a claim that it runs on the Verdin.

## 1. Sources and pins

| Id | Source | URL | Pin |
|---|---|---|---|
| Z | upstream Zephyr | <https://github.com/zephyrproject-rtos/zephyr/tree/41d10b59730406bbab4ca9f1fbbe9e96aafb4966> | tag `v4.5.0`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` (checkout VERSION 4.5.0 and HEAD checked 2026-11-29) |
| H | Zephyr module `hal_nxp` (MCUX `fsl_dpu`, `fsl_ldb`) | <https://github.com/zephyrproject-rtos/hal_nxp/tree/a8b437ef366ff9a6f9bee3377dc189c4d2623f5b> | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`, the `west.yml` revision of Z (checkout HEAD checked 2026-11-29) |
| L | NXP linux-imx | <https://github.com/nxp-imx/linux-imx/tree/5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc> | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (checkout HEAD checked 2026-11-29) |
| S | NXP imx-sm (System Manager) | <https://github.com/nxp-imx/imx-sm/tree/af1e37026c6ba19cdca98fd6e91494efd3e7b5ec> | tag `rel_imx_sm_2025q3` = commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` (the pin of [imx95-source-pins.md](imx95-source-pins.md)) |

**S was not re-read for this note.** The checkout directory for S in the
dependency cache was empty and a fresh `git clone` was refused in this
environment. Every S statement below is therefore a quotation of what an
earlier note recorded from S at the same commit (the note and section are named
in each row). They are tagged *read from source (recorded in ...; not re-read
here)*. File:line anchors for S are those the earlier note gives.

Line numbers for Z, H and L were read in the checkouts on 2026-11-29. URL form
for a line: the tree URL above with `/blob/<commit>/<file>#L<line>`; the rows
give the path and line, and the commit is the pin in this table.

## 2. Ordered teardown table

Order is that of Linux `imx-drm` where Linux has one (L, which the DRM core
runs as: bridge chain disable, encoder disable, bridge post-disable, then CRTC
disable, then plane disable), and then the Zephyr/HAL call that does the same
job, if any. "M7 call" is the call the Zephyr driver would make. Where Zephyr
has no such call the row says so.

| # | Step | Register or SCMI call (M7 call) | Source `file:line` at the pin | Tag |
|---|---|---|---|---|
| 0 | Stop submitting commits and let the last latch finish | Zephyr's `dpu_write()` blocks on a semaphore given by the ExtDst0 shadow-load interrupt, so a synchronous caller has no commit in flight when it returns. A driver that commits asynchronously must wait for that interrupt itself | Z `drivers/display/display_socionext_dpu.c:127-134` (trigger, then `k_sem_take`), `:197-207` (ISR gives on `kDPU_Group0ExtDst0ShadowLoadInterrupt`) | read from source (the blocking); inferred (the need for the async case) |
| 1 | Stop the LDB channel output | Clear the channel-mode-enable bits and write the LDB control register: `ldb_ctrl &= ~CHn_MODE_EN_MASK` for the used channel (both for split link), then `regmap_write(ctrl_reg, ldb_ctrl)`. M7 call: a driver write of the same register (the Zephyr tree has no LDB driver) | L `drivers/gpu/drm/bridge/imx/imx-ldb-helper.c:92-104`; called from L `imx95-ldb.c:198` | read from source (L); inferred (that the M7 driver repeats it) |
| 2 | Power off the LVDS PHY | `phy_power_off()` on channel 0 and 1 (split link) or on the one channel; for split link then clear the PHY clock divider: `regmap_update_bits(LVDS_PHY_CLK_CTRL, LVDS_PHY_DIV2, 0)`. HAL variant that does this in one call: `LDB_DeinitChannel()` clears `LVDS_PHY_CTRL.LVDS_EN`, sets `ULPS_CTRL.TX_ULPS`, sets `PD_TX` and `PD_PLL` of the PHY | L `imx95-ldb.c:200-217`; H `drivers/ldb_combo_phy/fsl_ldb.c:260-270` (`LDB_DeinitChannel`) | read from source. Whether the `ldb_combo_phy` HAL variant matches the i.MX95 LVDS block, rather than `ldb_1`, is **inferred**; `ldb_1` has no deinit at all (`fsl_ldb.c` has only `LDB_Init` at :33 in that directory) |
| 3 | Gate the LDB channel and DI clocks | Linux: `clk_disable_unprepare` of `clk_di[ch]` then `clk_ch[ch]` (and the other channel for split link). These are the block-control gates of `lvds_csr` (MMIO, not SCMI) | L `imx95-ldb.c:219-224`; gate identity: [imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md) section on `IMX95_CLK_DISPMIX_LVDS_CH*_GATE` / `PIX_DI*_GATE` | read from source (L); gate identity read from source (recorded in imx95-dpu-scmi-ids.md; not re-read here) |
| 4 | Put the LDB runtime-PM reference back | Linux `pm_runtime_put(dev)`. No M7 equivalent exists; the M7 releases its own votes in steps 10-12 | L `imx95-ldb.c:226` | read from source (L); the absence of an M7 equivalent is inferred |
| 5 | Arm the sequence-complete wait, then disable the DisEngCfg frame generator | Linux: `enable_irq(dec_seq_complete_irq)`; `dpu95_fg_disable()` = write `FGENABLE = 0`; wait for the completion (`wait_for_completion_timeout(..., HZ)`, a 1 s code constant, **not a measured time**); `disable_irq`. M7 call: `DPU_StopDisplay(base, 0)`, which writes `FGENABLE = 0` and, despite its doc comment ("waits the sequence complete"), **does not wait** | L `drivers/gpu/drm/imx/dpu95/dpu95-crtc.c:446-456`, `:28-31` (timeout macro); L `dpu95-framegen.c:246-249`; H `drivers/dpu_1/fsl_dpu.c:2475-2490` (`DPU_StopDisplay`, comment :2476-2478, body :2489); sequence-complete bit names `kDPU_Group0DiSengcfgSeqComplete0Interrupt` at H `drivers/dpu_1/fsl_dpu.h:345` (group 0, bit 19 in one enum variant; other variants at :415, bit 20, so use the macro) | read from source. That the M7 driver must add the wait Linux does is **inferred** (Z's `dpu_isr` handles only the ExtDst0 shadow-load bit, `display_socionext_dpu.c:204`) |
| 6 | Gate the DPU pixel/LDB clocks the frame generator needed | Linux `dpu95_fg_disable_clock()`: for LVDS `clk_disable_unprepare(clk_ldb)` then `clk_disable_unprepare(clk_ldb_vco)` (for DSI, `clk_pix`). SCMI mapping: `CLOCK_CONFIG_SET` with enable = 0 on `LDBPLL` (38) then `LDBPLL_VCO` (37). M7 call: `scmi_clock_config_set()` with `cfg.attributes = 0` (or `clock_control_off()`; see the rights row in section 3) | L `dpu95-framegen.c:346-354`, called at L `dpu95-crtc.c:458`; Z `drivers/firmware/scmi/clk.c:226-271` (`scmi_clock_config_set`); Z `drivers/clock_control/clock_control_arm_scmi.c:32-68,75-78`; clock IDs: [imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md) | read from source (L, Z); IDs read from source (recorded in imx95-dpu-scmi-ids.md; not re-read here) |
| 7 | Take the plane sources out of the pipeline | Per fetch unit: `LAYERPROPERTY.SOURCEBUFFERENABLE = 0`, the pipeline-engine-configuration dynamic source select set to none (`DPU95_LINK_ID_NONE`), fetch-eco, scalers and layer-blend disabled/neutral; ExtDst's `pec_src_sel` set to none for the top layer. M7 call: `DPU_EnableFetchUnitSrcBuffer(base, unit, 0, false)` for each unit (the Zephyr driver enables `kDPU_FetchYuv0` sublayer 0 only), and re-point the ExtDst and layer-blend source registers away from the unit | L `dpu95-fetchunit.c:246-274` (`dpu95_fu_disable_src_buf`), `dpu95-crtc.c:284-302`; H `drivers/dpu_1/fsl_dpu.c:2080-2092` (`DPU_EnableFetchUnitSrcBuffer`); Z `display_socionext_dpu.c:263-297` (what the driver set up, the things to unset) | read from source (L, H, Z); that these registers are the ones to unset for Z's single-unit setup is **inferred** |
| 8 | Latch the disabled configuration | `DPU_TriggerPipelineShadowLoad(base, kDPU_PipelineExtDst0)` and the display and domain-blend shadow-load triggers, then wait for the shadow-load interrupts. Linux latches plane disable the same way (`ed_pec_sync_trigger` and the ExtDst shadow-load wait). If the frame generator is already stopped (step 5), the shadow-load completes only if the DPU still runs its units, so a stopped-first order is **inferred** safe; Linux does it in that order for a full CRTC disable | L `dpu95-crtc.c:324-408` (flush, :387-391 the wait), `:401-402` (flush for an inactive CRTC "hope that any update takes effect"); H `drivers/dpu_1/fsl_dpu.c:1311` (`DPU_TriggerPipelineShadowLoad`), `:2501` (`DPU_TriggerDisplayShadowLoad`), `:2555` (`DPU_TriggerDisplayDbShadowLoad`); Z `display_socionext_dpu.c:59-64,327` | read from source (Linux behaviour and call names); inferred (the order and the completion for an M7 driver) |
| 9 | Power the pipelines down and clear the DPU interrupts | `DPU_Deinit(base)`: `DPU_StopDisplay` for every display, `DPU_DeinitPipeline` for ExtDst0, 1, 4, 5 and Store9 (sets `PIPELINE STATIC.POWERDOWN`), then for each interrupt group `DPU_DisableInterrupts(base, group, 0xFFFFFFFF)` and `DPU_ClearInterruptsPendingFlags(base, group, 0xFFFFFFFF)`. Linux's counterpart on every runtime resume is `dpu95_irq_hw_init()`: write 0 to every `INTERRUPTENABLE` and `~unused` to every `INTERRUPTCLEAR` of the three IRQ blocks | H `drivers/dpu_1/fsl_dpu.c:1104-1126` (`DPU_Deinit`), `:1293-1301`, `:2212-2217`, `:2253-2258`; L `dpu95-core.c:553-566` | read from source. **Z's driver has no deinit and registers `NULL` as its device deinit** (`DEVICE_DT_INST_DEFINE(..., &dpu_init, NULL, ...)`): nothing in Z calls `DPU_Deinit`, `DPU_StopDisplay` or `DPU_DisableInterrupts` (Z `display_socionext_dpu.c:384-385`; `grep` of that file for `Stop`, `Deinit` and `Disable` found no call, 2026-11-29). Calling it from the M7 side before the stop is **inferred** |
| 10 | Disable the CPU-side interrupt line | `irq_disable(DT_INST_IRQN(id))` for the DPU interrupt (and the irqsteer channel the SoC init unmasked: `DPU_IRQSTEER->CHN_MASK[13] = 0x10249U`, to be written back to 0). Z enables the line in `dpu_config_func` and never disables it | Z `display_socionext_dpu.c:347-353`; Z `soc/nxp/imx/imx9/imx95/m7/soc.c:268` | read from source (the enable); inferred (that the disable belongs here) |
| 11 | Release the M7's clock votes | `CLOCK_CONFIG_SET` enable = 0 for each clock the M7 enabled: in Z's SoC init that is `VIDEOPLL1_VCO` and `VIDEOPLL1` (the DSI path), which a LVDS design would replace with `LDBPLL_VCO` / `LDBPLL` (step 6). The `DISP1PIX` parent and rate set and the `MIPIPHYPLLBYPASS` parent are set but not enabled by Z, and are not undone by a disable | Z `soc/nxp/imx/imx9/imx95/m7/soc.c:276-334` (enable calls :287-293, :306-312; rate/parent calls :315-337) | read from source (what Z enabled); inferred (that these are the ones to release; a LVDS design is not in Z at the pin) |
| 12 | Release the M7's power-domain vote | `POWER_STATE_SET` for `IMX95_PD_DISPLAY` (13) with `SCMI_POWER_STATE_GENERIC_OFF`, via `scmi_power_state_set()`, then poll `scmi_power_state_get()` as Z does for power-on. Z powers `IMX95_PD_DISPLAY` and `IMX95_PD_CAMERA` **on** and never powers either off | Z `drivers/firmware/scmi/power.c:67-102`; Z `soc.c:236-266` (power-on and the poll loop at :245-250) | read from source (the call and what Z does at power-on); inferred (the OFF form, which Z has no code for) |

### 2.1 Why this order (inferred)

Everything in this paragraph is **inferred** from the rows above. The outputs
are stopped first (LDB then PHY, row 1-3) so the panel is not driven by a
half-torn-down pipeline, as Linux does by DRM-core order
(L `drivers/gpu/drm/drm_atomic_helper.c:1173` bridge-chain disable,
`:1177-1182` encoder, `:1187` post-disable, `:1210-1213` CRTC disable; all read
from source). Then the frame generator stops at a frame boundary, which the
sequence-complete interrupt reports (row 5). Only then are the clocks, fetch
sources, pipeline power and interrupts released (rows 6-10), and last the SCMI
votes (rows 11-12), because a power-domain or clock release can remove the
registers from under the earlier steps. Linux's own order for planes is later
still: it disables the fetch units in the plane commit that follows the CRTC
disable (row 7). A driver may swap rows 7 and 8 relative to 5-6 only if it
keeps the frame generator stopped while it does.

## 3. SCMI release from a non-owner, and what the SM does

All rows in this section quote S as recorded by the note named; S was not
re-read here (section 1).

| Finding | Source (as recorded) | Tag |
|---|---|---|
| `POWER_STATE_SET` needs `pdPerms[domain] >= SM_SCMI_PERM_SET`; below that the SM **refuses** with `SM_ERR_DENIED`. It is not silently ignored | S `sm/rpc/scmi/rpc_scmi_power.c:563,606-611,617-618`, via [imx95-display-power.md](imx95-display-power.md) section 4 | read from source (recorded in imx95-display-power.md; not re-read here) |
| Power votes are aggregated: per agent (`s_powerState[domain][agent]`) and per LM (`s_powerState[domain][lm]`); the domain goes off only when every LM votes off. So an M7 OFF vote that is permitted cannot switch the mix off under Linux | S `rpc_scmi_power.c:300,796-828`; `sm/lmm/lmm_power.c:52,77-108`, via imx95-display-power.md section 4 | read from source (same) |
| Under the `mx95evk` reference the M7 agent has `pdPerms` only for its own `PD_M7`, so a display-domain release (or power-on) from the M7 gets `SM_ERR_DENIED`; Zephyr maps it to `-EACCES`. The Verdin file's display assignment for the M7 is the verdict in imx95-verdin-sm-config.md | S `configs/mx95evk/config_scmi.h:94,452-453`, via imx95-display-power.md section 4; Z error mapping `scmi_status_to_errno` | read from source (reference); the same for the Verdin is **inferred** where the Verdin note does not state it |
| `CLOCK_CONFIG_SET` enable/disable needs `clkPerms >= SET`; below that the SM returns `SM_ERR_DENIED`. Enable is aggregated per agent and per LM and the device is touched only on a change, so one side's disable cannot gate a clock the other side has enabled | S `sm/rpc/scmi/rpc_scmi_clock.c`, `sm/lmm/lmm_clock.c`, via [imx95-display-clocks.md](imx95-display-clocks.md) sections 4.2 and 4.3 | read from source (recorded in imx95-display-clocks.md; not re-read here) |
| The Zephyr clock-control wrapper **returns 0 without sending the request** when the SM reports a clock's state control as not allowed (`CLOCK_GET_PERMISSIONS`), so a disable from a non-owner can look like success in Zephyr while nothing happened | Z `drivers/clock_control/clock_control_arm_scmi.c:50-60` | read from source (Z); the "looks like success" consequence is inferred |
| `CLOCK_RATE_SET` and `CLOCK_PARENT_SET` need `EXCLUSIVE` and are last-writer-wins, with no in-use check. A teardown that restores a rate or parent therefore changes it for Linux too; it needs `EXCLUSIVE`, which `mx95evk` gives only to AP-NS | S `rpc_scmi_clock.c`, via imx95-display-clocks.md section 4.3 | read from source (recorded; not re-read here) |
| Neither SM note found code that hands M7-owned display resources to another LM when the M7 stops. Ownership is static in the configuration | S `configs/mx95evk.cfg` and handlers, via [imx95-m7-recovery.md](imx95-m7-recovery.md) (negative result, not a whole-tree search) | read from source (recorded; not re-read here), negative result |
| The MMIO-only parts of the pipeline (steps 1-3's `lvds_csr` gates and the LDB control register, DPU registers) are not reachable by any SCMI request; they are gated by resource assignment and TRDC, not by a release call | imx95-dpu-scmi-ids.md (the `lvds_csr`/`dispmix_csr` rows) | read from source (recorded; not re-read here) |

Summary (**inferred**): a release from a non-owner LM is **refused** by the SM
with `SM_ERR_DENIED` for power and for clock enable/disable, never silently
accepted at the SM. Silence arises only in Zephyr's clock wrapper (row above).
A permitted release (the M7 holds `SET`) removes only the M7's vote; Linux's
vote keeps the domain and the clock on.

## 4. Leaving state for Linux to probe again

Findings that decide what the M7 must leave behind (L unless noted):

| Finding | Source | Tag |
|---|---|---|
| Linux re-initialises the DPU on every runtime resume: AXI, APB and OCRAM clocks on, `dpu95_set_qos()`, `dpu95_irq_hw_init()` (mask and clear all interrupts), `dpu95_submodules_hw_init()` (domain-mask `ALLOW_ALL` and `MASTER` for ExtDst 0, 1, 4, 5, then every unit's `hw_init`) | `dpu95-drv.c:141-188`; `dpu95-core.c:553-566,869-900,902-915` | read from source |
| The Linux LDB driver's runtime resume writes the LDB control register to 0 ("POR default"), and its runtime suspend does nothing | `drivers/gpu/drm/bridge/imx/imx95-ldb.c:501-515` | read from source |
| Linux's CRTC mode set starts by clearing pipeline sync and the frame-generator sync mode (`dpu95_disable_display_pipeline_sync`, `fg_syncmode OFF`) and reprograms the video timings and the clock-select bit, so it does not rely on left-over timing registers | `dpu95-crtc.c:179-199`; `dpu95-framegen.c:166-229`; `dpu95-core.c:340-343` | read from source |
| Linux's plane commit assumes fetch units it believes disabled are disabled, and sets only software "no stream id" for them; their `PLANE_ASSOCIATION` bit is written only when a stream id is set | `dpu95-fetchunit.c:312-346`; `dpu95-crtc.c:348-364` | read from source |
| The DRM objects themselves, and Linux's belief that its CRTC is active, live in kernel memory; the M7 cannot update them | (kernel design) | inferred |

Conclusions (**inferred** from the table):

1. The hardware state the M7 should leave is the state of rows 1-12: LDB control
   0 and PHY off, `FGENABLE` 0, fetch sources disabled and unlinked, DPU
   interrupts masked and cleared, and no pending shadow-load token. Linux's
   resume path then rewrites the rest.
2. If Linux's `imx-drm` stayed loaded the whole time, its software state still
   says "CRTC active". The M7's teardown puts the hardware *off* while DRM
   thinks it is *on*. Linux recovers only by a modeset that forces a full
   re-enable (`dpu95_crtc_atomic_check` forces `mode_changed` when `active`
   changes, `dpu95-crtc.c:231-244`), for example a DPMS off/on or a suspend and
   resume cycle, which calls `dpu95_runtime_resume`. Which of these a given
   compositor does after the M7 has stopped was not examined here.
3. If the display power domain was powered off by the M7's SCMI release and
   Linux holds no vote, the SM turns it off; Linux's resume path above
   re-enables it through runtime PM. That a probe or resume then succeeds on
   this SoC was not tested.

## 5. If the M7 is stopped without this teardown

Everything here is **inferred** unless a row names a source. No effect below
was observed or timed (*not measured*).

| Case | What happens | Basis | Tag |
|---|---|---|---|
| The M7 stops with the frame generator still enabled | `FGENABLE` is a register in the DPU; nothing in the stop path touches it. The DPU keeps generating timing and keeps fetching from the framebuffer address last latched, with the M7 gone. The panel keeps showing that image while the memory still holds it. Whether the DPU keeps running depends on the display power domain and its clocks staying on, which Linux's own votes can provide (section 3) | The stop is `CPU_STOP` on the M7, which the SM runs without a display step (recorded in imx95-m7-recovery.md); no S code that releases display resources was found (section 3) | inferred (the DPU register claim: Z/H set `FGENABLE` only by `DPU_StartDisplay`/`Stop`, H `fsl_dpu.c:2466-2490`, read from source) |
| The framebuffer lives in memory the M7 owned (its TCM or a carve-out the M7 image owns) | After the stop that memory can be reloaded by the next image or reused by Linux. The DPU then scans whatever is there: garbage, or the next image's data. The scanout reads memory over AXI and is not stopped by the M7's absence | Fetch unit source address latched by `DPU_SetFetchUnitSrcBufferAddr` (H `fsl_dpu.c:2518`) and Z `display_socionext_dpu.c:125-127`; memory ownership per [imx95-m7-memory-map.md](imx95-m7-memory-map.md) | inferred (the memory reuse); the register facts read from source |
| The frame generator runs on while Linux is not yet at a known state | Linux's mode set clears sync modes and reprograms timings (section 4), so a re-enable by Linux works from a running generator in principle. The first Linux commit may nevertheless race a generator that is mid-frame with shadow registers the M7 left pending; Linux's own shadow-load waits time out at 1 s and only log an error (L `dpu95-crtc.c:28-31`) | L sources in section 4 | inferred |
| Clocks left on (LDB PLL, `VIDEOPLL1`, LDB gates) | The M7's enable votes stay in the SM tables: the SM aggregates per agent and per LM and only gates a clock when every vote is off (section 3). After a CPU_STOP the SM has no code to withdraw an agent's votes that was found (section 3, negative result). The clocks therefore stay on, which costs power and, for the PLLs, keeps the old rate for Linux's next enable (rate set is last-writer-wins) | imx95-display-clocks.md section 4.3, as recorded | inferred |
| The power-domain vote left on | The display domain cannot go off while the M7's vote stays; Linux's runtime-PM put alone does not power the mix down | imx95-display-power.md section 4, as recorded | inferred |
| LDB PHY left powered with an enabled channel | The PHY keeps driving the LVDS pairs from whatever pixel stream arrives. If the DPU is also left running the panel keeps its image; if the DPU is stopped later by Linux's reset or power-off, the panel loses a valid stream and Linux's LDB resume write (control register to 0, section 4) only resets the control register, not the PHY power state it does not own in that function | L `imx95-ldb.c:501-515` | inferred |
| Pending interrupts left unmasked | The DPU interrupt line stays routed through irqsteer to the M7 only; with the M7 stopped nobody services it, and Linux's interrupt path (a different irqsteer channel mask) is untouched. Whether a stuck level interrupt on that line blocks anything for Linux was not read | Z `soc.c:268`; [imx95-m7-dpu-irq.md](imx95-m7-dpu-irq.md) | inferred |

## 6. Not read

- **imx-sm itself** at the pin (section 1): every S row repeats an earlier
  note. In particular the CPU-stop path (`rpc_scmi_cpu.c`, `LMM_CpuStop`), and
  whether it releases any clock or power vote, was taken from
  imx95-m7-recovery.md and not re-read.
- The Toradex Verdin SM configuration was not read in this item; whether the
  Verdin M7 holds display clock or power permissions comes from
  imx95-verdin-sm-config.md.
- Linux `phy-fsl-imx8-...` / the i.MX95 LVDS PHY driver behind `phy_power_off`
  (row 2), the pixel interleaver and pixel link bridges
  (`imx95-pixel-interleaver.c`, `imx95-pixel-link.c`), and the display
  block-control register writes outside `lvds_csr` and the DPU.
- The i.MX95 reference manual: no register description for `FGENABLE`,
  `SEQCOMPLETE`, `LVDS_PHY_CTRL` or the `PLANE_ASSOCIATION` bits was read;
  only the drivers' use of them.
- Whether the `ldb_combo_phy` or the `ldb_1` HAL variant is the one for the
  i.MX95 LVDS block (row 2).
- `drivers/dpu_1/fsl_dpu.c` units other than the ones named (Store9, warp,
  scaler teardown, blit).
- DSI teardown (`mipi_dsi`, `dsi_nxp_dwc.c`): the LVDS route only.
- Behaviour of an M7 access to a display register after the display mix is
  powered off (bus error, hang or zeros): not read in any source (also noted in
  imx95-display-power.md section 7).
- TRDC effects of stopping the M7 on the display domain assignment (a stop
  does not reassign resources, section 3; TRDC itself not read here).
- Linux DRM/Weston behaviour after the hardware is turned off underneath
  `imx-drm` (section 4, conclusion 2).
- Any measurement: every timing in this file is *not measured*, and no board
  was accessed.
