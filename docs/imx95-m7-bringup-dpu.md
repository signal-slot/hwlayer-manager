# i.MX95 M7: ordered DPU enable sequence for one full-panel scanout layer

Source study for SoW M2 (i.MX95 M7 scanout under Zephyr). Written 2026-11-29.
**No device was touched and nothing here is a hardware claim.** It says what
the pinned Zephyr driver and its MCUX HAL do, in which order. It does not say
that the sequence works on a Verdin iMX95. Every step is tagged:

- **read from source**: the cited file and line says it. Source was read 2026-11-29.
- **inferred**: reasoning from the source; nothing in the files states it.

## Sources and pins

| What | Pin |
|---|---|
| Zephyr | tag `v4.5.0` (annotated tag object `d6e5dc6ae358a6bbe05d040e0428e4161f09d006`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`), the tag `scripts/prepare-zephyr.sh` fetches (`ZEPHYR_TAG=v4.5.0`, line 17). https://github.com/zephyrproject-rtos/zephyr/tree/v4.5.0 |
| `hal_nxp` | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`, the revision `west.yml` pins for `hal_nxp` at that Zephyr tag (`west.yml:215-216`). https://github.com/zephyrproject-rtos/hal_nxp/tree/a8b437ef366ff9a6f9bee3377dc189c4d2623f5b |
| NXP/Toradex 6.6 kernel (comparison only, **not re-read**) | commit `64f85d65c112c45ceb6c7e0566885afc62b1a551` of `git://git.toradex.com/linux-toradex.git` (https://git.toradex.com/cgit/linux-toradex.git/commit/?id=64f85d65c112c45ceb6c7e0566885afc62b1a551), as recorded in `docs/imx95-dpu-source-6.6.md` |

Method: both Zephyr trees were read from local checkouts whose `HEAD` is
exactly the two commits above (checked 2026-11-29, `HEAD` files in the
checkouts' git directories). Line numbers are exact for those commits.
`docs/imx95-m7-dpu-driver.md` was read as a cross-check only; it was written
against a Zephyr `main` commit, and every line number below was re-counted at
`v4.5.0`. The `DRV` file and the HAL functions read here match its content.

Abbreviations. **DRV**: `drivers/display/display_socionext_dpu.c`.
**HAL.c** / **HAL.h**:
`modules/hal/nxp/mcux/mcux-sdk-ng/drivers/dpu_1/fsl_dpu.c` / `fsl_dpu.h`
(the `dpu_1` directory, the one `CONFIG_DISPLAY_SOCIONEXT_DPU` builds; see
`docs/imx95-m7-dpu-driver.md`). **FEAT**:
`.../devices/i.MX/i.MX95/MIMX9596/MIMX9596_cm7_features.h`.

**Register layout selected.** For `MIMX9596` M7, `FSL_FEATURE_DISPLAY_SEERIS_MDR5`
is defined (`FEAT:262`) and `HAS_LD` is 0 (`FEAT:264`), so every `#else`
(MDR5) branch of the HAL applies below (read from source). Whether the
Verdin iMX95's SoC matches this variant is not examined.

## Prerequisites (outside this file)

Everything in this list must already be true when step 1 runs. None of it is
done by the DPU driver or the HAL (read from source: `HAL.c:1076-1077` says
the root clocks "were enabled in dpu_board.c", and `DRV` has no clock,
power-domain or reset call). The ordered sequence for them belongs to
`docs/imx95-m7-bringup-ldb.md`, which another item writes.

1. Display power domain on and the display CSR/blk-ctrl reachable by the M7.
2. DPU clocks (apb, axi, ocram, pixel) running and the pixel clock at the panel rate.
3. LDB / LVDS serializer and PHY configured for the panel, and the pixel link routed to it.
4. DPU interrupt delivered to the M7 (irqsteer routing: `docs/imx95-m7-dpu-irq.md`).
5. The scanout buffer in memory the DPU can read and the M7 can write.

Tag: **inferred** for the list itself (it is what the absence of any such code
in `DRV` and `HAL.c` implies); **read from source** for "the driver does not do it".

## The sequence

Order is the Zephyr order: the order of calls in `dpu_init` (`DRV:209-330`),
followed by what the first `display_write` does (`DRV:66-137`). Register
blocks are named as the HAL names them; offsets are not given because the
HAL header expresses them through unit macros, not fixed numbers, and no
reference manual was read.

| # | Register block / HAL call | Purpose | Ordering constraint | Source | Tag |
|---|---|---|---|---|---|
| 1 | NVIC: `irq_config_func` (`IRQ_CONNECT` + `irq_enable`) | Connect and unmask the DPU interrupt line in the M7 | Done first, before any DPU register is written, so the line is live while the DPU is still being set up. The DPU's own interrupt enable comes later (step 12). | `DRV:215`, `DRV:348-353` | read from source |
| 2 | Software: derive pixel format, stride (width x bytes, rounded up to 32), `k_sem_init(sem, 0, 1)`, `memset` of the driver framebuffers | Fix the format and pitch used by step 11; clear scanout memory | `dpu_set_pixel_format` must run before step 11 (stride and format are inputs). The `memset` must run before the DPU can fetch (step 17). | `DRV:190-192`, `218-247` | read from source |
| 3 | `DPU_Init`: domain-mask registers of Store9, ExtDst0, ExtDst4, ExtDst1, ExtDst5 (`DOMAINMASK_*_DOMAIN_MASK0 \|= DOMAINMASK_ENABLE`) | Enable the domain masks of the pipelines the HAL manages. No clock call. | First DPU register write. Needs the DPU clock and power on (prerequisites). | `DRV:256`; `HAL.c:1074-1095` (MDR5 branch `:1088-1093`) | read from source |
| 4 | `DPU_PreparePathConfig`: (a) `DPU_EnableShadowLoad(false)` on pipelines Store9, ExtDst0/1/4/5; (b) `DPU_SetUnitSrc(0)` on FetchDecode9, Hscaler9/4, Vscaler9/4, Rop9, BlitBlend9, Store9, ExtDst0/4/1/5, FetchRot9, FetchYuv0/1/3, LayerBlend1-6, FetchYuv2; (c) `FETCHLAYER0/1_SHDLDREQCONTROL \|= SHDLDREQSTICKY_ENABLE` | Break the power-on default path so no unit sits in two pipelines; sticky shadow-load request on the FetchLayers | (a) before (b): shadows are off while sources are cleared. Runs after step 3 and before any unit is wired (steps 5-10). The unit list has no ConstFrame, FetchWarp or LayerBlend0. | `DRV:257`; `HAL.c:1139-1175` (list `:1152-1161`) | read from source |
| 5 | Pipeline ExtDst0: `DPU_InitPipeline` (`STATIC &= ~POWERDOWN; STATIC \|= SHDEN`) | Power up the pipeline and turn its shadow load back on | After step 4(a), which turned it off. Before the unit configuration of steps 6-10, which relies on shadow load being enabled. Writes no clock divider. | `DRV:260`; `HAL.c:1274-1283` | read from source |
| 6 | **ExtDst0**: `DPU_InitExtDst(ExtDst0, src = LayerBlend1)`: `STATICCONTROL = KICKMODE \| SHDEN` ("external"), then `DPU_SetUnitSrc` | Make the pipeline's output unit start on an external kick, and take its input from LayerBlend1 | Kick source is the FrameGen kick of step 14, so the ExtDst0 frame cannot start until the FrameGen runs (step 17). The source code `kDPU_UnitSrcLayerBlend1` is 20 (`HAL.h:501`). | `DRV:263`; `HAL.c:2163-2176` | read from source (kick source: inferred from the comment and the `PKICKCONFIG` write in step 14) |
| 7 | **LayerBlend1**: `DPU_InitLayerBlend` (`STATICCONTROL`: ShdEn, token and load select "both"; `POSITION = 0`; sources `ConstFrame0` primary, `FetchYUV0` secondary), then `DPU_SetLayerBlendConfig(default)`, then `DPU_EnableLayerBlend(true)` | Blend unit with the black ConstFrame as primary and the fetched layer as secondary. Default config: primary blend ZERO, secondary blend ONE (colour and alpha), constant alpha 0. | Source codes: `kDPU_UnitSrcConstFrame0` = 12 (`HAL.h:497`), `kDPU_UnitSrcFetchYUV0` = 29 for MDR5 (`HAL.h:522`; 28 is the MDR7 value, `:510`). `POSITION` is left 0 on purpose: the HAL comment says a smaller, positioned foreground can tear. So the layer must cover the whole frame. Enable last: when disabled the primary is output (`HAL.c:1610`). | `DRV:266-270`; `HAL.c:1507-1521`, `1547-1576`, `1585-1605`, `1616-1628` | read from source |
| 8 | **DomainBlend0**: `DPU_InitDomainBlend`: `STATICCONTROL` = ShdEn, token select SW, load select SW; `BLENDCONTROL = 0x10` | Display-domain blend with software-generated shadow token and load | Must precede its trigger in step 13. | `DRV:273`; `HAL.c:2531-2544` | read from source |
| 9 | **ConstFrame0**: `DPU_InitConstFrame` (`STATICCONTROL = SHDEN`), `DPU_SetConstFrameConfig` (`FRAMEDIMENSIONS` = (h-1, w-1), `CONSTANTCOLOR` = 0,0,0,0) | Black background stream of panel size, the primary input of LayerBlend1 | Frame size must equal the fetched layer's size (step 10) and the FrameGen active size (step 14). | `DRV:275-280`; `HAL.c:1636-1643`, `1676-1684` | read from source (size match: inferred) |
| 10 | **FetchYUV0** ("YUV" is the unit name; programmed with an RGB format): `DPU_InitFetchUnit` (`STATICCONTROL` = SHDEN \| sticky shadow-load request if sub-layer capable; source 0; ring buffer off; burst management 16 buffers; `FRAMEDIMENSIONS`; `CONTROL`: raster normal, input inactive; resampling), then `DPU_SetFetchUnitSrcBufferConfig` (sub-layer 0: `BASEADDRESS0`, `SOURCEBUFFERATTRIBUTES0` bpp and stride, `SOURCEBUFFERDIMENSION0`, `COLORCOMPONENTBITS0`/`SHIFT0` from the format table, `CONSTANTCOLOR0`), `DPU_SetFetchUnitOffset(0, 0)` (`LAYEROFFSET0`), `DPU_EnableFetchUnitSrcBuffer(true)` (`LAYERPROPERTY0` source-buffer-enable) | Describe the one full-panel layer: size, format, stride, address, no offset; then enable the sub-layer | `DPU_InitFetchUnit` before the buffer registers. The buffer config returns `kStatus_InvalidArgument` if `DPU_CheckBufferAlignment` fails (`HAL.c:2038`); the driver ignores that return value (`DRV:295`). Enable is the last write, so the layer is not fetched half-configured (**inferred** reason). Base address is the driver's `fb[0]` (`DRV:294`). | `DRV:283-297`; `HAL.c:1841-1851`, `1873-1984`, `2028-2053`, `2064-2070`, `2080-2090` | read from source (reasons marked above: inferred) |
| 11 | Pipeline ExtDst0: `DPU_TriggerPipelineShadowLoad` (`TRIGGER = SYNC_TRIGGER`) | First request to copy the shadow set of steps 5-10 to the active set | After all unit writes of steps 5-10, so one trigger covers them. The load completes on the next ExtDst0 frame start, which needs the kick of step 14 and the FrameGen enabled (step 17); until then it stays pending (**inferred**). | `DRV:300`; `HAL.c:1311-1318` | read from source (completion timing: inferred) |
| 12 | **Interrupt enable**: `DPU_EnableInterrupts(base, group 0, kDPU_Group0ExtDst0ShadowLoadInterrupt)` (bit 3, `HAL.h:328`): `IRQ_INTERRUPTENABLE[0] \|= mask` | Unmask only the ExtDst0 shadow-load flag, the one the ISR waits for | Runs after step 11 and before the first commit; the ISR would otherwise miss the first latch. Ordering note: the call uses the hard-coded base `0x4B780000` (`DRV:17`), not the devicetree base the other calls use (`DRV:360`). See Open questions. | `DRV:302`; `HAL.c:1195-1200`; interrupt registers addressed at `base + DPU_COMCTRL_OFFSET`, `0x0000U` (`HAL.h:140`) | read from source |
| 13 | **DomainBlend0 token**: `DPU_TriggerDisplayDbShadowLoad`: `CONTROLTRIGGER = ShdTokGen` | Generate the DomainBlend shadow token (the DomainBlend uses software token and load, step 8) | After step 8. Placed after the interrupt enable in this driver. | `DRV:305`; `HAL.c:2555-2564` | read from source |
| 14 | **FrameGen0 timing**: `DPU_InitDisplayTiming(base, 0, ...)` with `vfp - 1` and `vbp + 1` (driver adjustment): `FGSTCTRL \|= SHDEN`; DISENGCONF `DITHER.POLARITYCTRL` (DE/HSYNC/VSYNC polarity); `HTCFG1` (Htotal = w+hfp+hbp+hsw-1, Hact), `HTCFG2` (Hsync, Hsbp, HsEn), `VTCFG1` (Vtotal, Vact), `VTCFG2` (Vsync, Vsbp, VsEn; MDR5 has no VsAlign), `PKICKCONFIG` and `SKICKCONFIG` (row = Vtotal+1, column = w+hfp+hbp+hsw, enable) | Program the panel timing and the kick point that starts ExtDst0 (the "start of last vertical blanking line", per the HAL comment) | FrameGen shadow enable (`FGSTCTRL`) is set first so the later writes can be latched together by step 16. Needs the panel timing from the panel/LDB docs; the pixel clock must match it (prerequisite 2). | `DRV:308-318`; `HAL.c:2303-2359` (kick `:2352-2358`) | read from source (that the `vfp-1`/`vbp+1` adjustment is a workaround for the kick row: inferred) |
| 15 | **FrameGen0 mode**: `DPU_SetDisplayConfig`: `PACFG`/`SACFG` (area start 1,1), `FGINCTRL` (`kDPU_DisplayOnlyPrim`: primary stream only), `FGINCTRLPANIC` (default mode `kDPU_DisplayTest`, set by `DPU_DisplayGetDefaultConfig`, `HAL.c:2393-2396`), `FGCCR` (constant colour, white and alpha 1 from the defaults) | Show the content stream only; define the panic/test fallback | After step 14; before the FrameGen shadow load (step 16). | `DRV:320-325`; `HAL.c:2384-2458` | read from source |
| 16 | **FrameGen0 shadow load**: `DPU_TriggerDisplayShadowLoad`: `FGSLR = ShdTokGen` | Latch the FrameGen registers of steps 14-15 "at the beginning of next frame" (HAL comment) | After steps 14-15. Last register write of `dpu_init`. | `DRV:327`; `HAL.c:2492-2508` | read from source |
| 17 | **Start**: `DPU_StartDisplay`: `FGENABLE = FgEn`, on the **first `display_write`**, not in `dpu_init` | Start the frame generator; from here the kick fires, ExtDst0 runs, pending shadow loads latch | Must come after every step above. Not in init, so the DPU is configured but idle until the application's first frame. | `DRV:55-56`, `118-122`; `HAL.c:2466-2473` | read from source |
| 18 | **First commit**: `DPU_SetFetchUnitSrcBufferAddr(FetchYuv0, sub-layer 0, addr)` (`BASEADDRESS0`) then `DPU_TriggerPipelineShadowLoad(ExtDst0)` | Point the layer at the application's buffer and request the latch | Address write before the trigger. Order versus step 17 within `dpu_write`: start first, then address, then trigger (`DRV:118-127`), so the first latch can fire before this address write is latched; this ordering is the driver's (**inferred** consequence). | `DRV:124-127`; `HAL.c:2518-2523`, `1311-1318` | read from source (consequence: inferred) |
| 19 | **Wait for latch**: `k_sem_take(sem, K_FOREVER)`, released by `dpu_isr`: reads `DPU_GetInterruptsPendingFlags(group 0)`, clears the flags (`DPU_ClearInterruptsPendingFlags`), gives the semaphore if bit 3 is set | `display_write` returns when ExtDst0 shadow load has fired | Interrupt flags are cleared with the status read (`IRQ_INTERRUPTCLEAR[0] = mask`, `HAL.c:2257`); the ISR and enable use the `APP_DPU_DC` base (`DRV:17`, `202-203`). | `DRV:134`, `197-207`; `HAL.c:2228-2233`, `2253-2258` | read from source |

## Where the Zephyr and Linux orders differ

The Linux column is **not** a read of the Linux enable path. The Linux
`dpu95-crtc.c` could not be fetched in this session (see Open questions).
What follows uses only what `docs/imx95-dpu-source-6.6.md` recorded at commit
`64f85d65c112` and is **read from source there, not re-read here**.

| Aspect | Zephyr `v4.5.0` (this file) | Linux 6.6.157 (recorded in `docs/imx95-dpu-source-6.6.md`) | Tag |
|---|---|---|---|
| Clocks and power | None in driver or HAL (steps 3, prerequisites) | Driver takes clocks `pix`, `apb`, `axi`, `ocram`, `ldb`, `ldb_vco`, power domain `IMX95_PD_DISPLAY`, writes QoS to the blk-ctrl (`dpu95-core.c:1064-1082, 902-915, 1093`) | read from source (via that doc) |
| Pipeline | Fixed: ConstFrame0 + FetchYUV0 into LayerBlend1 into ExtDst0 (steps 6-10) | Per-CRTC layers placed by zpos; first plane's primary is the stream's ConstFrame, later ones the previous LayerBlend; top plane drives ExtDst (`dpu95-kms.c:36-67, 257-273`) | read from source (via that doc) |
| Fetch unit | FetchYUV0 with an RGB format | Allocator scans FetchLayer0/1 first, then FetchYUV0-3; FetchLayer takes only unscaled RGB (`dpu95-core.c:1001-1007`, `dpu95-kms.c:213-246`) | read from source (via that doc) |
| Latch / frame event | ExtDst0 shadow-load interrupt (group 0 bit 3) wakes the writer; no frame-complete interrupt enabled (steps 12, 19) | Flip event sent from the DISENGCFG frame-complete interrupt with `drm_crtc_handle_vblank()`; `atomic_flush` waits up to 1 s for the ExtDst shadow load (`dpu95-crtc.c:78-96, 119-130, 324-408, 473-511`) | read from source (via that doc) |
| Start of FrameGen | Lazily on first `display_write` (step 17) | Not read. | open question |
| Relative order of timing, unit setup, shadow triggers, interrupt enable and FrameGen enable | As in the table: units, trigger, interrupt enable, DomainBlend token, FrameGen timing and mode, FrameGen shadow load, enable on first write | Not read. | open question |

Zephyr-specific orderings worth knowing (all **read from source**, the
consequences **inferred**): the DPU interrupt line is unmasked in the NVIC
first (step 1) and the DPU's own enable is set after the first pipeline
trigger (steps 11 then 12); the FrameGen is enabled after all programming,
on the first write (step 17); `dpu_write` starts the FrameGen before it
writes the buffer address (step 18).

## Interface to the layer's one commit (inferred)

A minimal M7 bring-up that reuses this order needs only: all of steps 1-16
once, then per frame steps 17-19 (the start in step 17 only once). Steps 7, 9 and 10 are the only ones that
carry per-layer state; an overlay (a second layer) would add units to steps
4, 7 and 10 (see `docs/imx95-m7-dpu-driver.md` section 8(b) and
`docs/imx95-m7-dpu-irq.md`; not repeated here).

## Open questions

1. **Linux enable order not read.** `drivers/gpu/drm/imx/dpu95/dpu95-crtc.c`
   at `64f85d65c112` was not reachable (the Toradex git web interface refuses
   automated fetches; no copy of the file was in the local dependency cache).
   The Zephyr/Linux order comparison in the table is therefore limited to the
   rows listed. Needed: the call order in the Linux `atomic_enable` and
   `atomic_flush`.
2. **`APP_DPU_DC` base.** The ISR and the interrupt enable use
   `0x4B780000` (`DRV:17`); everything else uses the devicetree `reg`
   (`DRV:360`). `docs/imx95-m7-dpu-driver.md` section 5 records the same
   discrepancy. Unresolved from source; the first-commit wait (step 19)
   depends on it.
3. **Does the first latch need the FrameGen running?** Steps 6, 11 and 14
   imply an external kick from the FrameGen, so the trigger of step 11
   completes only after step 17. Not confirmed by any text read.
4. **Driver ignores `DPU_SetFetchUnitSrcBufferConfig` failure** (step 10):
   a misaligned buffer would leave `BASEADDRESS0` unwritten silently.
5. **`vfp - 1` / `vbp + 1`** (step 14): no comment explains the adjustment.
6. **No TCON or signal-mixer programming in `dpu_1`** (no `TCON`/`SMX` text
   in `HAL.c`/`HAL.h`, as `docs/imx95-m7-dpu-driver.md` section 2 found):
   how the pixel stream reaches the LDB is not in the HAL; that is
   `docs/imx95-m7-bringup-ldb.md`'s side.
7. **Variant.** The MDR5 layout was selected from the Zephyr SoC header for
   `MIMX9596`; the Verdin iMX95's SoC variant was not checked.
8. **Frame-boundary interrupt.** Only the ExtDst0 shadow-load flag is
   enabled. Enabling ExtDst0 or DomainBlend0 frame-complete or FrameGen
   interrupts is not part of the driver's sequence (flags in
   `HAL.h:329` ExtDst0 frame complete, `341` DomainBlend0 frame complete,
   `416` `kDPU_Group0FrameGen0Int0Interrupt`; read from source at `hal_nxp`
   `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`, 2026-12-08). Lines 329 and
   341 are in the part common to both variants; 416 is in the non-MDR7
   `#else` branch (`#if MDR7` at 342, `#else` at 411), the branch that
   applies here (MDR5 layout, item 7). An earlier text cited `346`, which
   is the MDR7-branch FrameGen0 line and not DomainBlend0 (that is 341);
   see `docs/imx95-m7-dpu-irq.md`.
