# i.MX95 DPU, LDB and display-CSR workarounds an M7 driver must repeat

Date of this reading: 2026-11-29. Nothing here is measured. No board was
accessed, and no hardware behaviour is claimed. Every row is tagged
`read from source` (the quoted code does this) or `inferred` (my reading of
why, or what it means for the M7). Line numbers are those of the pinned
commits below.

## 1. Pinned sources

| Source | URL | Pin |
|---|---|---|
| NXP linux-imx | https://github.com/nxp-imx/linux-imx | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (the tag `docs/imx95-source-pins.md` uses; the `2.2.0` tag named in the task was not read) |
| Upstream Zephyr | https://github.com/zephyrproject-rtos/zephyr | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` |
| Zephyr module `hal_nxp` (as fixed by `v4.5.0` `west.yml`) | https://github.com/zephyrproject-rtos/hal_nxp | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` |

Linux paths below are relative to `drivers/` of linux-imx; Zephyr paths are
relative to the Zephyr tree, and `hal:` paths to
`mcux/mcux-sdk-ng/drivers/` of hal_nxp.

## 2. What was searched, and what was not found

- **No erratum is named in the code.** Searching the Linux files
  `gpu/drm/imx/dpu95/*`, `gpu/drm/bridge/imx/imx95-{ldb,pixel-link,pixel-interleaver,mipi-dsi}.c`,
  `gpu/drm/bridge/imx/imx-ldb-helper.c` and `clk/imx/imx95-blk-ctrl.c` for
  `errata`, `ERR0`, `workaround`, `quirk`, `hw bug`, `erratum`, `FIXME`, `XXX`
  and `hack` found **no hit** (the only matches were the label `err0:` at
  `dpu95-core.c:641`/`:776` and delay calls). `read from source`.
- **No erratum number can be given.** No public NXP errata document was
  fetched, so no erratum number is cited and none is guessed. Whether any row
  below corresponds to a published erratum is unknown.
- **Zephyr v4.5.0:** the words `errata`, `workaround`, `quirk`, `erratum` do not
  occur in `drivers/display/display_socionext_dpu.c`, `drivers/mipi_dsi/dsi_nxp_dwc.c`,
  `soc/nxp/imx/imx9/imx95/` (only unrelated "Workaround for not being able to
  have commas" Kconfig comments, `Kconfig.defconfig.mimx95.a55:6`), or
  `hal:dpu_1/`. `read from source`.
- **Zephyr v4.5.0 has no LDB/LVDS driver for the i.MX95.** `hal:ldb_1/fsl_ldb.c`
  exists in the HAL, but no file under Zephyr's `drivers/`, `soc/nxp/imx/imx9/`
  or `boards/nxp/imx95_evk/` references it. `read from source` (grep for
  `fsl_ldb`, `nxp,ldb`).
- The Linux driver comments are mostly terse; the "why" column below is
  `inferred` unless the code states it.

## 3. Workarounds and quirks in the Linux drivers, and their status in Zephyr v4.5.0

Base URLs for the Linux column: `https://github.com/nxp-imx/linux-imx/blob/5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc/<path>#L<line>`.

| # | Linux file:line (lf-6.6.52-2.2.2) | What it does | In Zephyr v4.5.0? | Matters for M7 scanout/latch? | Tag |
|---|---|---|---|---|---|
| 1 | `gpu/drm/imx/dpu95/dpu95-core.c:35-39`, `:1084-1087` | Matches the SoC revision strings `1.0` and `1.1` and, if matched, leaves `use_vs4` false (debug text "VScaler4 is disabled for i.MX95 rev1.x SoC"). Without VScaler4 the unit tables `dpu_all_units_no_vs4` are used (`:876`, `:925`), the plane group gets no vertical scaler (`dpu95-crtc.c:674`), and the FetchYUV capability mask drops the VScaler4 bit (`dpu95-fetchyuv.c:187`, `:236`). | No. Zephyr's driver uses one FetchYUV0 -> LayerBlend1 -> ExtDst0 path (`drivers/display/display_socionext_dpu.c:260-270`) and no scaler at all. The HAL does list `kDPU_Vscaler4` (`hal:dpu_1/fsl_dpu.c:912`) but the driver never configures it. | Only if an M7 driver scales vertically: it must not use VScaler4 on a rev 1.0/1.1 part. Not needed for 1:1 scanout. The silicon revision of the target board is not known from source. | read from source (code); why = inferred (a VScaler4 defect or absence on rev 1.x; the commit message was not read) |
| 2 | `gpu/drm/imx/dpu95/dpu95-framegen.c:181-190` (`dpu95_fg_cfg_videomode`, `enc_is_dsi`) | For a DSI encoder only, shifts the vsync window one line earlier (`crtc_vsync_start - 1`, `crtc_vsync_end - 1`); LVDS uses the unmodified timings. The comment says "add one pixel to vfp and reduce one from vbp", but the code lowers `vsync_start`, which as written shortens VFP and lengthens VBP by one. | Partly: Zephyr applies `vfp - 1` and `vbp + 1` unconditionally (`display_socionext_dpu.c:316-317`), i.e. the same direction as the Linux code, and for every output, not only DSI. | Yes for a latch/blank-position comparison: the M7 line counts of blanking differ by one line from the DT timing. For the LVDS route Linux does **not** do this, so a Zephyr driver driving LVDS would differ from Linux by one line in VFP/VBP. | read from source; the DSI-only reason = inferred; whether the one line matters on LVDS = inferred (not measured) |
| 3 | `gpu/drm/imx/dpu95/dpu95-framegen.c:196-209` | Programs the FrameGen kick (`PKICKCONFIG`) to column `hact + 1`, row `vact`, enabled; sets `FGPFIFOTRES` to 0 with the comment "disable panic mechanism". | Different. The HAL sets the kick to row `vtotal + 1`, column `width + hfp + hbp + hsw`, "start of last vertical blanking line" (`hal:dpu_1/fsl_dpu.c:2352-2358`) and never writes `FGPFIFOTRES` (no hit in `fsl_dpu.c` beyond the struct member at `:311`). | Yes: the kick position decides when the pipeline is told to start fetching for the next frame, hence latch timing. A different kick row is a different shadow-load window. Which is right on this part is not established from source. | read from source; relevance = inferred |
| 4 | `gpu/drm/imx/dpu95/dpu95-framegen.c:211-212` | Primary area start `STARTX(0)`, `STARTY(0)`. | Different. Zephyr/HAL default and use `primAreaStartX/Y = 1` (`display_socionext_dpu.c:323-324`, `hal:dpu_1/fsl_dpu.c:2376-2377`). | Yes: an off-by-one origin of the active area. Whether it is compensated by the `vfp`/`vbp` change in row 2 is inferred, not verified. | read from source; compensation = inferred |
| 5 | `gpu/drm/imx/dpu95/dpu95-framegen.c:221-227` | After setting the pixel clock for DSI only, writes the display CSR (`blk-ctrl`) `CLOCK_CTRL` field `DSIP_CLK_SEL(fg->id)` (definitions at `:114-119`) to `CCM` for DSI or `LVDS_PLL_7` for LVDS. The write is in `dpu95_fg_cfg_videomode`, so it happens at every mode set. | No. Nothing in Zephyr's `drivers/display/`, `soc/nxp/imx/imx9/imx95/m7/soc.c` or `boards/nxp/imx95_evk` writes `CLOCK_CTRL`; the SoC init only writes `PIXEL_LINK_CTRL` (`soc/nxp/imx/imx9/imx95/m7/soc.c:272-274`) and sets SCMI clocks (`:276-`). | Yes for the LVDS route: the DPU display clock source mux must select the LDB PLL/7 for an LVDS panel. An M7 driver must write it (through the CSR or the SCMI mux clock, whichever the SM grants). Whether the M7 may write that CSR is a TRDC/SM question this item did not answer. | read from source (absent in Zephyr); necessity for LVDS = inferred |
| 6 | `clk/imx/imx95-blk-ctrl.c:222-243` (`dispmix_csr_clk_dev_data`) | The display CSR registers `disp_engine0_sel`/`disp_engine1_sel` as 2-bit muxes with parent list `videopll1`, `dsi_pll`, `ldb_pll_div7`, `dummy`, flags `CLK_SET_RATE_NO_REPARENT \| CLK_SET_RATE_PARENT`. The fourth input is a placeholder parent, so selector value 3 maps to no real clock. | No equivalent: Zephyr has no model of these muxes. | Yes, as a constraint: the selector must be written 0, 1 or 2 only; the rate request propagates to the selected parent but never re-parents. | read from source; "value 3 unusable" = inferred from the `dummy` name |
| 7 | `gpu/drm/imx/dpu95/dpu95-core.c:28-33`, `:902-915`; called at `dpu95-drv.c:169` | Writes display-CSR `QOS_SETTING` (offset `0x1c`) panic QoS and AR QoS fields to 3 before the units are initialised. | No. A grep of the Zephyr driver, `hal:dpu_1/` and the M7 SoC init finds no `QOS_SETTING` write. | Possibly: it sets AXI QoS of DPU reads. Whether the default QoS starves scanout under M7/A55 memory load is not established by source; underrun risk is `inferred`, not measured. | read from source (write present in Linux, absent in Zephyr); impact = inferred |
| 8 | `gpu/drm/imx/dpu95/dpu95-core.c:551-566` | Masks and clears every interrupt bit of the three IRQ groups at init, excluding the bits in `unused_irq = {0, 0, 0xffc00000}`, which are not touched. | Partly: Zephyr enables only `kDPU_Group0ExtDst0ShadowLoadInterrupt` (`display_socionext_dpu.c:302`); it does not clear the other groups first. | Yes for latch counting: stale pending bits left by an earlier owner (Linux, U-Boot) could be seen by the M7 as a first interrupt. That scenario is `inferred`; the code only shows Linux clears first. | read from source; consequence = inferred |
| 9 | `gpu/drm/imx/dpu95/dpu95-crtc.c:438-441`; `dpu95-framegen.c:298-314` | After enable, waits for the primary channel to report sync (`PRIMSYNCSTAT` in `FGCHSTAT`, poll every 5 us, timeout 100 ms), then clears the "primary FIFO read empty" status with the comment "ignore initial empty primary pixel FIFO read status, just clear it". | No. Zephyr waits only on the ExtDst0 shadow-load semaphore (`display_socionext_dpu.c:134`) and never reads `FGCHSTAT`. | Yes: the first status after enable contains an empty-FIFO flag that Linux discards. An M7 that treats that flag as an underrun would report a false one. | read from source; consequence = inferred |
| 10 | `gpu/drm/imx/dpu95/dpu95-crtc.c:425-441` | Enable order: FrameGen clocks on, `ed_cont` pixel-engine sync trigger, `db` shadow-load, FrameGen shadow-load, FrameGen enable, then wait for the three shadow-load completions (each up to 1 s, `:25-33`), then primary sync-up (row 9). | Different order: `DPU_StartDisplay` is called on the first write, after the shadow loads of init (`display_socionext_dpu.c:300-327`, `:119-121`). | Yes: ordering of shadow loads vs. FrameGen enable. | read from source; relevance = inferred |
| 11 | `gpu/drm/imx/dpu95/dpu95-crtc.c:451-458` | Disable: enables the sequence-complete IRQ, disables FrameGen, waits for `dec_seq_complete` (1 s), only then gates the clocks. | No disable path in the Zephyr driver. | Only for stopping/restarting the M7 app. | read from source |
| 12 | `gpu/drm/bridge/imx/imx95-ldb.c:104` | Always sets `LDB_VSYNC_ADJ_EN` (bit 19 of the LDB control) at mode set, for single and split links. | No: no Zephyr LDB driver exists in v4.5.0. | Yes for the LVDS route; an M7 LDB driver must set it, unless the register definition shows otherwise. The bit's meaning is not stated in the code (`inferred`: it adjusts vsync alignment, which interacts with row 2). | read from source (setting); effect = inferred |
| 13 | `gpu/drm/bridge/imx/imx95-ldb.c:162-166`, `:210-211` | In split (dual) link, sets `LVDS_PHY_DIV2` in `LVDS_PHY_CLK_CTRL` before powering both PHYs and clears it after power-off. | No LDB driver. | Only for a dual-link panel. The 10.1" panel route is documented elsewhere; this row does not decide which mode it uses. | read from source |
| 14 | `gpu/drm/bridge/imx/imx95-ldb.c:85-129` (mode set), `:145-182` (enable) | Order at mode set / enable: runtime PM resume, `phy_init`, set the LDB DI clock rate to the pixel clock, set VS/HS polarity bits from the mode flags, then at enable: ch/di clocks on, channel-mode enable bits, PHY power-on, then the control register is written by the helper (`imx-ldb-helper.c:88`). | No LDB driver. | Yes: the order PHY init, DI clock, polarity, then control write is the sequence an M7 driver would repeat. | read from source |
| 15 | `gpu/drm/bridge/imx/imx95-ldb.c:506-512` | On runtime resume, writes the LDB control register to 0 ("disable LDB by resetting the control register to POR default"). | No LDB driver. | Yes after any power-off of DISPLAYMIX: control state is not assumed to survive. Inferred from the comment. | read from source; implication = inferred |
| 16 | `gpu/drm/bridge/imx/imx95-ldb.c:330-334` | Rejects modes above 330000 kHz, and above 165000 kHz for a single link. | No LDB driver. | Not an erratum; the single-link limit applies to any panel. The Toradex panel pixel clock is far below it (see the panel docs). | read from source |
| 17 | `gpu/drm/bridge/imx/imx95-pixel-interleaver.c:76-84` | Pulses the pixel-interleaver software reset (`SW_RST` then 0) with `usleep_range(10, 20)` between, with the bus clock enabled for the duration. | No pixel-interleaver driver (grep of `drivers/` in Zephyr for `interleaver`, `pinter` found none; only the pixel-link CSR write exists). | Only if the pixel interleaver is on the route (it serves the DSI/other path; its role in the LVDS route was not established here). | read from source; route relevance = inferred |
| 18 | `gpu/drm/bridge/imx/imx95-pixel-link.c:62-80` | Enable sets `PL_VALID` first and then `PL_ENABLE`; disable clears `PL_ENABLE` first, then `PL_VALID`. | Partly: Zephyr's SoC init writes `PL0_enable` and `PL0_valid` in one register write (`soc.c:272-274`), with no ordering. | Possibly: if the DPU-to-LDB pixel link is used, the two-step order is what Linux does; whether one write is equivalent is not shown by source (`inferred`, unknown). | read from source |
| 19 | `gpu/drm/imx/dpu95/dpu95-kms.c:88-91`, `:121-124`, `:226-229` | The plane allocator refuses to move a HScaler, VScaler or fetch unit that is already bound to another stream ("avoid ... hot migration"). | Not applicable: Zephyr's driver is single-stream and fixed-path. | Yes for an overlay or two-stream design: a unit's stream must not be re-assigned while bound. The reason is not given; `inferred` that a live reassignment is unsafe. | read from source; reason = inferred |
| 20 | `gpu/drm/imx/dpu95/dpu95-plane.c:257-300`, `:25` | Framebuffer checks: 32 bpp base address and pitch must be 4-byte aligned (`:271`, `:277`, `:298`); 16 bpp base address is checked 2-byte aligned at `:272` and 8-byte aligned at `:283`, pitch 2-byte at `:299`; pitch at most `0x10000` (`:292`). The two 16 bpp base checks differ, so the stricter applies. | Different: Zephyr requires a 32-byte aligned buffer for the zero-copy path and 32-byte pitch alignment (`display_socionext_dpu.c:21`, `:74`, `:84`; `:343`). | Yes: an M7 framebuffer should meet the stricter of both. Stated as a driver check, not as a measured hardware limit. | read from source; "hardware limit" = inferred |

## 4. Workarounds that Zephyr v4.5.0 already carries

These are in the Zephyr driver or HAL and mirror or complement Linux. `read from source`.

| Zephyr / HAL file:line | What it does | Linux counterpart |
|---|---|---|
| `drivers/display/display_socionext_dpu.c:316-317` | `vfp - 1`, `vbp + 1` on the display timing. | Row 2 (DSI only in Linux). |
| `hal:dpu_1/fsl_dpu.c:2342-2347` | Sets `VsAlign` in `VTCFG2` only when `FSL_FEATURE_DISPLAY_SEERIS_MDR7` is defined. A grep of the HAL's `devices/i.MX/i.MX95` finds no definition of it; it is defined for the i.MX 93-family M7 features headers (for example `MIMX9371_cm7_features.h:256`). Inferred consequence: the i.MX95 build does not set `VsAlign`. | No Linux setting of this bit in `dpu95-framegen.c`. |
| `hal:dpu_1/fsl_dpu.c:951`, `:1080-1083` | MDR7-only differences in the unit table and domain mask; not active for i.MX95 for the same reason. | None. |
| `soc/nxp/imx/imx9/imx95/m7/soc.c:236-250` | Powers DISPLAYMIX over SCMI and busy-waits until the state reads ON before touching display registers. | Linux does this through genpd/runtime PM (not a workaround). |
| `soc/nxp/imx/imx9/imx95/m7/soc.c:268` | Writes `DPU_IRQSTEER->CHN_MASK[13] = 0x10249U` to route the DPU interrupts to the M7. | None (the Linux DPU uses the `imx-irqsteer` driver). |

## 5. What an M7 driver would have to repeat or decide

Ranked by relevance to scanout and latch. All entries are `inferred` from the table rows named, not measured.

1. Display clock mux to LDB PLL/7 for LVDS (rows 5, 6) and the SM's permission to do so.
2. Vsync/blanking line adjustment: pick the Linux LVDS timings (no shift) or the Zephyr shift, and state which was used (rows 2, 4).
3. Kick position and primary area start (rows 3, 4): the HAL and Linux disagree.
4. Clear interrupt state and the initial FIFO-empty flag before counting latches or underruns (rows 8, 9).
5. `LDB_VSYNC_ADJ_EN`, polarity bits, PHY order and control reset (rows 12-15), none of which Zephyr v4.5.0 implements.
6. QoS setting (row 7): decide explicitly whether to write it.
7. Scaler restrictions and stream-binding rules only once an overlay or scaling is added (rows 1, 19).
8. Buffer alignment (row 20).

## 6. Limits of this reading

- Linux commit messages (`git log` of the cited lines) were not read; the "why" of every row is inferred.
- No NXP reference manual or errata sheet was consulted; no erratum number is asserted.
- The silicon revision of the Verdin iMX95 board was not looked up, so row 1 may or may not apply.
- Rows with `different` in the Zephyr column do not say which setting is correct for the i.MX95; both are what the respective code does.
