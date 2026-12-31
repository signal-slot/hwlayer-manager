# i.MX RT1170 display path (eLCDIF, LCDIFv2, PXP), read from source (SoW §5.4)

Date: 2026-11-28. **No claim here comes from a board run.** No device was used, and none existed on the farm for
this target on that date. The farm's device list has an RT1170 board as of 2026-12-30 (the farm's record, not
observed here); its revision and panel are open until the first board session records them.
**Source reading in support of portability and timing evidence only:** it never counts toward M1 to M3, and the
choice of the M3-06 third target stays with the owner. Every row is tagged `read from source` (the cited file and
line say it) or `inferred` (a conclusion drawn from what was read, or a statement that needs a document that was not
available). Rows say what the code does, not what a running RT1170 does. This is the first step of SoW §5.4
("NXP i.MX RT1170 / LCDIFv2", subject to board availability; open-issues M3-06): the SoC's display topology, before
any backend is written. Style follows [imx8mp-lcdif-source.md](imx8mp-lcdif-source.md) and [am62p-dss-source.md](am62p-dss-source.md).

## Trees

| Tree | Ref | Commit | Status |
|---|---|---|---|
| `zephyrproject-rtos/zephyr` (shallow, depth 1) | `main` at clone time, no tag | `bc833f469ee653b7755881b8850792a4e14bacbb` | read: `drivers/display/display_mcux_elcdif.c`, `display_mcux_lcdifv2.c`, `Kconfig.mcux_elcdif`, `Kconfig.mcux_lcdifv2`, `dts/bindings/display/nxp,imx-lcdifv2.yaml`, `dts/arm/nxp/imxrt/imxrt11xx/*.dtsi`, `boards/nxp/mimxrt1170_evk/*`, `boards/shields/{rk055hdmipi4m,rk055hdmipi4ma0,rk043fn02h_ct,g1120b0mipi}`, `drivers/dma/dma_mcux_pxp.c`, `include/zephyr/drivers/display.h`, `soc/nxp/imxrt/imxrt11xx/soc.c` |
| `zephyrproject-rtos/hal_nxp` (shallow, depth 1) | `master` at clone time, no tag | `eaffbf4ea1c272988a8a4cbe5c001ad45e0965fd` | read: `mcux/mcux-sdk-ng/drivers/{lcdifv2,elcdif,pxp}/*.h`, `mcux/mcux-sdk-ng/drivers/lcdifv2/fsl_lcdifv2.c`, `mcux/mcux-sdk-ng/devices/RT/RT1170/MIMXRT1176/MIMXRT1176_cm7_features.h` |

In the tables, `Z:` means the Zephyr commit above and `H:` means the hal_nxp
commit above; paths are relative to the repository root, except that `H:` paths
drop the prefix `mcux/mcux-sdk-ng/`. `nxp-mcuxpresso/mcux-sdk` was not cloned:
hal_nxp carries the same driver sources, and one tree is enough for a desk
study.

**Pin status.** Tag: `inferred` (a statement about this study's own checks).
Of the `H:` citations, `fsl_lcdifv2.h`, `fsl_elcdif.h` and `fsl_pxp.h` lines
were re-checked against the pinned hal_nxp commit in a later audit; the one
correction found is applied below. The features header
`MIMXRT1176_cm7_features.h` was then fetched at the pin and its cited lines
(`:620`, `:629-635`, `:631`, `:973-987`) match; those rows say "features
header confirmed at the pin". The `Z:` citations were
re-read from a blobless clone of the pinned Zephyr commit (file contents read with
`git show` at `bc833f46`): the lines now cited match that commit, and rows whose
line numbers or content had drifted were corrected in this pass. `fsl_lcdifv2.c`
was read at the pinned hal_nxp commit for the CLUT row. Values taken from devicetree, Kconfig or headers
(addresses, IRQs, counts) are what the files declare and are **not measured**.

**Not available.** Tag: `inferred` (the 404 is a one-off result and the
login-gate reason is a guess). The i.MX RT1170 Reference Manual (`IMXRT1170RM`) and the
related application notes were not fetched: the one attempt, a HEAD request for
the guessed public path `/docs/en/reference-manual/IMXRT1170RM.pdf` on the NXP
host, returned HTTP 404, and NXP serves its manuals from a login-gated
download page. So no register-level fact (shadow-load timing, layer stacking
order, scaler presence, bus masters, cache attributes of OCRAM) is read from a
manual. Where a claim needs it, it is tagged `inferred` and appears again in
"Open questions". The HAL headers' own doc comments are used as the nearest
source and are cited as such.

## 1. Controllers and routing

| Fact | Where | Tag |
|---|---|---|
| The RT1176 SoC tree has two display controllers: `lcdif` (`compatible = "nxp,imx-elcdif"`, base 0x40804000, IRQ 54) and `lcdifv2` (`"nxp,imx-lcdifv2"`, base 0x40808000, IRQ 55), both `status = "disabled"` in the SoC file | Z: `dts/arm/nxp/imxrt/imxrt11xx/nxp_rt11xx.dtsi:1046-1060` | read from source (DT values, not measured) |
| The `lcdif` node links the PXP through `nxp,pxp = <&pxp>`; the PXP node is `"nxp,pxp"` at 0x40814000, IRQ 57, `#dma-cells = <0>` | Z: `dts/arm/nxp/imxrt/imxrt11xx/nxp_rt11xx.dtsi:1050`, `:1099-1104` | read from source (DT values, not measured) |
| The RT1175 variant deletes `lcdif`, `lcdifv2`, `pxp`, `mipi_dsi` (and `csi`, `mipi_csi2rx`): "the whole DISPLAY power domain is absent" | Z: `dts/arm/nxp/imxrt/imxrt11xx/nxp_rt1175_cm7.dtsi:11-21` | read from source (the node deletions also cover `csi` and `mipi_csi2rx`) |
| The MIMXRT1170-EVK (cm7) selects one controller at a time: `zephyr_lcdif: &lcdif {}` with the comment "Change to lcdifv2 to switch controller" | Z: `boards/nxp/mimxrt1170_evk/mimxrt1170_evk_mimxrt1176_cm7.dts:86-87` | read from source |
| For the MIPI DSI output the SoC code sets the video mux bit by which driver is enabled: eLCDIF clears `MIPI_DSI_SEL`, LCDIFv2 sets it | Z: `soc/nxp/imxrt/imxrt11xx/soc.c:778-783` | read from source |
| So the two controllers are alternatives for one DSI output in Zephyr's configuration; whether both can drive different outputs at once is a hardware question | Z: `soc/nxp/imxrt/imxrt11xx/soc.c:778-783` | inferred (open: needs the RM video-mux chapter; "video mux" is this doc's reading of the `MIPI_DSI_SEL` bit) |
| Each controller gets its own root clock programmed from the panel's `clock-frequency` | Z: `soc.c:629-652` | read from source |

## 2. (a) eLCDIF versus LCDIFv2: layers, formats, alpha, scaling, order

### 2.1 eLCDIF (`nxp,imx-elcdif`)

| Fact | Where | Tag |
|---|---|---|
| The HAL exposes one frame buffer: only `ELCDIF_SetNextBufferAddr` (writes `NEXT_BUF`) selects pixels; no layer index exists in the API | H: `drivers/elcdif/fsl_elcdif.h:404-409` | read from source |
| The SoC feature header says `FSL_FEATURE_LCDIF_HAS_NO_AS` (no alpha surface) for the RT1176 | H: `devices/RT/RT1170/MIMXRT1176/MIMXRT1176_cm7_features.h:620` | read from source (header value, not measured; confirmed at the pin) |
| RGB-mode pixel formats in the HAL: RAW8, RGB565, RGB666 (unpacked), XRGB8888, RGB888 | H: `fsl_elcdif.h:156-161` | read from source |
| Zephyr's eLCDIF driver advertises only RGB565, XRGB8888 (alpha byte unused), RGB888 | Z: `drivers/display/display_mcux_elcdif.c:34-35` | read from source |
| No alpha, blend, scaling or ordering control exists on this controller in the HAL or driver | H: `fsl_elcdif.h` (whole file); Z: `drivers/display/display_mcux_elcdif.c` (whole file) | read from source (absence, whole file); that the hardware lacks them is inferred (needs the RM) |
| Summary: eLCDIF is a single-buffer scan-out engine: 1 layer, opaque, no scaler | all rows above | inferred |

### 2.2 LCDIFv2 (`nxp,imx-lcdifv2`)

| Fact | Where | Tag |
|---|---|---|
| The RT1176 has 8 LCDIFv2 layers and 2 layer colour-space converters (`FSL_FEATURE_LCDIFV2_LAYER_COUNT (8)`, `..._LAYER_CSC_COUNT (2)`), 2 interrupt domains, and a CLUT RAM at offset 0x2000 | H: `MIMXRT1176_cm7_features.h:629-635` | read from source (header value, not measured; confirmed at the pin) |
| The HAL has per-layer calls: size, offset, buffer config, buffer address, enable, background colour, blend config, colour-space mode | H: `drivers/lcdifv2/fsl_lcdifv2.h:462`, `:476`, `:489`, `:500`, `:512`, `:549`, `:561`, `:572` | read from source |
| Layer pixel formats: LUT index 1/2/4/8 bpp, RGB565, ARGB1555, ARGB4444, YUV 4:2:2 packed (UYVY, VYUY, YUYV, YVYU), RGB888 (24-bit packed), ARGB8888, ABGR8888 | H: `fsl_lcdifv2.h:148-167` | read from source |
| No planar or semi-planar YUV format (NV12 and the like) is listed | H: `fsl_lcdifv2.h:148-167` | read from source |
| Per-layer alpha mode: disable, override (use global alpha), embedded (use pixel alpha), Porter-Duff | H: `fsl_lcdifv2.h:180-185` | read from source |
| The blend config holds an 8-bit `globalAlpha` and, for Porter-Duff, an alpha mode, colour mode, global-alpha mode (scaled alpha among them) and factor mode | H: `fsl_lcdifv2.h:187-245` | read from source |
| Porter-Duff operators named in the HAL: Src, Atop, Over, In, Out, Dst, DstAtop, DstOver, DstIn, DstOut, Xor, Clear, with `SrcLayer` and `DestLayer` roles | H: `fsl_lcdifv2.h:247-269` | read from source |
| Each layer has a position (offset) and a size, so layers are rectangles on the panel, not full-screen | H: `fsl_lcdifv2.h:462-480` | read from source |
| No scaler call exists in the HAL: layer size is the source size (no separate destination size), and no filter, scale or decimation control is declared | H: `fsl_lcdifv2.h` (whole file; the only match for "scal" is the Porter-Duff `kLCDIFV2_PD_ScaledAlpha` alpha mode at `:213`) | read from source |
| So LCDIFv2 does no per-layer scaling | above | inferred (RM not read) |
| The HAL header offers no explicit z-order control: layer index is the only ordering handle; which index is on top is not stated in the header | H: `drivers/lcdifv2/fsl_lcdifv2.h` (whole file) | read from source (absence, whole file); which index is on top: inferred, open |
| Colour keying: none declared in this HAL header | H: `drivers/lcdifv2/fsl_lcdifv2.h` (whole file) | read from source (absence, whole file) |

Mapping to the SoW WP0 scenes (all **inferred**): LCDIFv2's 8 rectangle layers
with per-layer global or pixel alpha could host "two UI layers" and "UI +
priority layer" without a 2D copy. "Video + UI" is limited to packed YUV 4:2:2
video (no NV12). "Unsupported geometry" cases are those that need scaling:
the planner would have to refuse them or route them through the PXP.

## 3. (b) PXP as a 2D helper

| Fact | Where | Tag |
|---|---|---|
| The PXP is a separate node (`nxp,pxp`, `#dma-cells = <0>`) and Zephyr drives it as a DMA device | Z: `dts/arm/nxp/imxrt/imxrt11xx/nxp_rt11xx.dtsi:1099-1104`; `drivers/dma/dma_mcux_pxp.c:17` (`DT_DRV_COMPAT nxp_pxp`), `:182` (`PXP_Start`) | read from source (DT value, not measured) |
| So the PXP is a memory-to-memory engine, not part of the scan-out path | the row above | inferred (the DT node and DMA binding do not by themselves show the scan-out path; RM not read) |
| The HAL enum offers rotation 0/90/180/270 with a choice to rotate the output buffer or the process surface; flips: horizontal, vertical, both | H: `drivers/pxp/fsl_pxp.h:276-296`, `:1736` | read from source |
| The RT1176 features header sets `HAS_NO_ROT_POS (1)` (`MIMXRT1176_cm7_features.h:987`), so whether the process-surface rotation position works on this SoC is unconfirmed | H: `MIMXRT1176_cm7_features.h:987`; `fsl_pxp.h:283-288` | inferred (header value confirmed at the pin; not measured) |
| Rotating the process surface "cannot be used together with flip, scale, or decimation" | H: `fsl_pxp.h:286-287` | read from source |
| Scaling of the process surface is available | H: `fsl_pxp.h:1587` (`PXP_SetProcessSurfaceScaler`) | read from source |
| Alpha-surface blending, Porter-Duff, overlay colour key, and one CSC (CSC1); the RT1176 features header says `HAS_NO_CSC2`, `HAS_NO_LUT`, no dither. The `num`-indexed overloads (`fsl_pxp.h:1443`, `:2104`) are V3/V4 only and absent on the RT1176 (`V3 (0)`, `V4 (0)`); the variants it builds are at `:1487` and `:2114` | H: `fsl_pxp.h:1417`, `:1487`, `:1917`, `:2114`; `MIMXRT1176_cm7_features.h:973-987` | read from source (header values, not measured; `fsl_pxp.h` lines and features header confirmed at the pin) |
| Input formats include ARGB8888, ARGB1555/4444, RGB565, packed and semi-planar YUV 4:2:0/4:2:2; outputs include ARGB8888, RGB888, RGB565 and YUV | H: `fsl_pxp.h:311-327`, `:348-375`, `:401-412` | read from source |
| Zephyr uses the PXP only for rotation and flip, on formats RGB565, RGB888 and ARGB8888; the DMA driver configures the process surface, the output buffer, position, `PXP_SetRotateConfig`, and starts it | Z: `dma_mcux_pxp.c:70-125`, `:145-182` | read from source |
| The eLCDIF driver calls the PXP in `display_write` only when `CONFIG_MCUX_ELCDIF_PXP` is on and the input is a full-size frame; otherwise it logs "PXP rotation/flip will not work correctly unless a full sized framebuffer is provided" | Z: `display_mcux_elcdif.c:155-224`; `Kconfig.mcux_elcdif:46-56` | read from source |
| The PXP is blocking from Zephyr's side: `display_write` waits on a semaphore given by the PXP completion callback | Z: `display_mcux_elcdif.c:219` | read from source |
| The PXP therefore substitutes for the scaling and rotation that neither controller has, at the cost of a memory pass and an extra buffer; it cannot sit between a layer and the panel | rows above | inferred |
| The LCDIFv2 driver does not use the PXP at all | Z: `drivers/display/display_mcux_lcdifv2.c` (whole file; no PXP include) | read from source (absence, whole file) |

## 4. (c) Shadow registers, latch, and VSYNC semantics

| Fact | Where | Tag |
|---|---|---|
| LCDIFv2 layer configuration is shadowed: writes go to shadow registers; `LCDIFV2_TriggerLayerShadowLoad` sets `SHADOW_LOAD_EN` in `CTRLDESCL5` of that layer. The HAL comment says the shadowed registers "are updated to the active control registers on VSYNC of next frame" | H: `fsl_lcdifv2.h:525-538` | read from source (HAL comment, not measured) |
| The trigger takes a `layerIndex` | H: `fsl_lcdifv2.h:535-538` | read from source |
| So the latch is per layer, not per frame across layers | the row above | inferred (a conclusion from the signature; cross-layer atomicity is open, see below) |
| The CLUT upload takes a `useShadowLoad` flag. The header says that with it the LUT is loaded "during next vertical blanking period" after `LCDIFV2_TriggerLayerShadowLoad`, and without it "loaded to hardware directly" | H: `fsl_lcdifv2.h:429-443` | read from source |
| The CLUT mechanism in the code is a separate register, not the layer's `CTRLDESCL5` trigger: `LCDIFV2_SetLut` returns `kStatus_Fail` if `CLUT_LOAD.CLUT_UPDATE_EN` is still set from an earlier load; otherwise it writes `CLUT_LOAD` with the layer number, adds the update-enable bit only when `useShadowLoad` is true, and then copies the entries into the CLUT RAM at a per-layer offset | H: `drivers/lcdifv2/fsl_lcdifv2.c:305-320` (copy loop `:322-325`) | read from source (HAL code, not measured; the header comment's pairing with the layer trigger is not visible in this function) |
| The HAL does not say what happens when `LCDIFV2_TriggerLayerShadowLoad` is not called, or is called after the frame boundary: whether the shadowed values wait for the next VSYNC after a later trigger, or are dropped, is not stated in the header or in `fsl_lcdifv2.c` (no occurrence of "shadow" in the `.c` file other than the `SetLut` doc comment) | H: `fsl_lcdifv2.h:525-538`; `fsl_lcdifv2.c:286-289` | inferred (absence; needs the RM) |
| The same latch moment is worded two ways in the header: "VSYNC of next frame" for the layer trigger and "next vertical blanking period" for the LUT. Whether these are the same instant is not stated; the interrupt enum names both `kLCDIFV2_VerticalBlankingInterrupt` ("Start of vertical blanking period") and `kLCDIFV2_VsyncEdgeInterrupt` ("Interrupt at VSYNC edge") | H: `fsl_lcdifv2.h:525-534`, `:429-443`, `:106-108` | read from source (the wording); that they are one instant is inferred, open |
| LCDIFv2 interrupts: vertical blanking ("start of vertical blanking period"), VSYNC edge, output underrun, and per layer FIFO-empty, DMA-done, DMA-error, over 2 domains | H: `fsl_lcdifv2.h:80-108`; features `:631` | read from source (header values, not measured; features header confirmed at the pin) |
| Zephyr's `display_write` on LCDIFv2 sets the buffer address, enables the vertical-blanking interrupt, enables the display, triggers the shadow load, and then blocks on a semaphore | Z: `display_mcux_lcdifv2.c:116-134` | read from source |
| The ISR clears the status, and on vertical blanking disables that interrupt and gives the semaphore; so Zephyr treats "shadow loaded / frame handed to scan-out" as "the vertical-blanking interrupt fired once after the trigger" | Z: `display_mcux_lcdifv2.c:226-243` | read from source |
| "Latched" for this controller therefore means: the shadow-load request was taken at a frame boundary, after which the new address is active. The driver's own proof is only the blanking interrupt, not a read-back of an active-register or a flag | Z: `drivers/display/display_mcux_lcdifv2.c:130-134`; H: `fsl_lcdifv2.h:525-535` | inferred (not measured) |
| Whether several layers' triggers apply atomically at one VSYNC (a per-layer trigger could in principle land layers on different frames) is not stated by the header | H: `fsl_lcdifv2.h:535` | inferred (open: needs the RM) |
| eLCDIF has no shadow or layer trigger: the driver writes `NEXT_BUF`; the ISR on `CurFrameDone` checks `CUR_BUF` equals the active buffer before giving the semaphore | Z: `drivers/display/display_mcux_elcdif.c:226-227`, `:412-427` | read from source |
| So for eLCDIF "latched" means the engine has started scanning the queued buffer | the row above | inferred (not measured) |
| eLCDIF interrupts: frame done, VSYNC edge, TX FIFO underflow; surfaced as display events `FRAME_DONE`, `VSYNC`, `FIFO_UNDERFLOW` | H: `fsl_elcdif.h:121-124`; Z: `display_mcux_elcdif.c:346-348`, `:428-445` | read from source |
| The LCDIFv2 driver registers no event callback and reports no supported events: its API struct has no `register_event_cb` | Z: `display_mcux_lcdifv2.c:294-301` | read from source |

### 4.1 Can `display_write` return before the new frame is latched? (2026-12-31)

**The code does not exclude it.** Nothing was built or run: how often it happens on an RT1176, or whether it does,
is **not measured**. Line numbers in this subsection are Zephyr v4.5.0 (`41d10b59730`) and its hal_nxp (`a8b437ef`).
**D** = `zephyr/drivers/display/display_mcux_lcdifv2.c`, **H** =
`modules/hal/nxp/mcux/mcux-sdk-ng/drivers/lcdifv2/fsl_lcdifv2.h`, **C** = `fsl_lcdifv2.c` beside it, **P** =
`modules/hal/nxp/mcux/mcux-sdk-ng/devices/RT/RT1170/periph/PERI_LCDIFV2.h`. "Latched" means the layer's shadow load
has taken the new address. This is source reading in support of portability and timing evidence only.

**Call order** in `display_write`:

| Step | What happens | Where | Tag |
|---|---|---|---|
| 1 | Pick the buffer (the caller's full frame, or a driver buffer after copies), then clean the D-cache | D:73-113 | read from source |
| 2 | Write the new address to the layer's shadow register `CTRLDESCL4`; advance `next_idx` | D:116-122; H:500-503 | read from source |
| 3 | **Enable** the vertical-blanking interrupt, domain 0 (`INT_ENABLE \|= mask`). No status is cleared first | D:125; H:378-381 | read from source |
| 4 | Turn the display on (`DISP_ON`) | D:128; H:352-362 | read from source |
| 5 | **Trigger** the shadow load (`CTRLDESCL5 \|= SHADOW_LOAD_EN`). The HAL comment: applied "on VSYNC of next frame" | D:131; H:524-538 | read from source |
| 6 | `k_sem_take(&sem, K_FOREVER)`, then return. Nothing is read back | D:134-136 | read from source |

Steps 2 to 6 take no lock and do not mask interrupts (D:115-136; read from source).

**Interrupt handler and semaphore:**

| Fact | Where | Tag |
|---|---|---|
| The handler reads `INT_STATUS` and writes back what it read, which clears it | D:232-233; H:402-417 | read from source |
| If the blanking bit is set, it disables the blanking interrupt and gives the semaphore. It does not look at `INT_ENABLE`, the address or `SHADOW_LOAD_EN` | D:235-242 | read from source |
| The semaphore starts at 0 with limit 1 | D:265 | read from source |
| The driver enables no other LCDIFv2 interrupt | D (whole file) | read from source (absence) |
| Init's `LCDIFV2_Init` zeroes both domains' `INT_ENABLE` and writes all ones to both `INT_STATUS`; the IRQ is connected and enabled later | D:268, D:280, D:345-350; C:82-83, C:103-104 | read from source |
| The status flag is described as "Vertical blanking period has started", the VSYNC flag as "The beginning of a frame". Neither the HAL nor this header says whether a flag sets while its interrupt is disabled | P:465-470, P:481-486; H:371-417 | read from source (wording); the absence covers these two headers only |

**Interleavings.** All verdicts are for one thread calling `display_write`.

| Case | Verdict | Reason | Tag |
|---|---|---|---|
| A. Blanking starts **between the enable (D:125) and the trigger (D:131)** | **possible** | The interrupt is enabled, so the handler can run at once, give the semaphore and disable the interrupt. The trigger comes afterwards, and `k_sem_take` returns without waiting for any boundary after it. No code prevents this. The window is two register updates long, but a higher-priority thread or interrupt can stretch it. It needs the display to be producing frames | inferred, not measured |
| B. A blanking flag is **already pending** at the enable | **undecidable from source**; the code does not exclude it | No step clears the flag before D:125; between calls only the handler clears it. If the flag sets while the interrupt is disabled, any blanking start since the last handler run leaves it pending, the handler runs as soon as D:125 enables it, and the call returns without waiting. That would hit every call made long enough after the previous one, not a narrow race. Whether the handler runs before or after D:131 makes no difference: the event it reports is old. If the flag sets only while enabled, B cannot happen | inferred, not measured |
| C. No race: the trigger is done, then blanking starts before the VSYNC edge | **undecidable from source** | The driver waits for the start of blanking, the HAL comment puts the load at "VSYNC of next frame". If that VSYNC follows the blanking start (the usual front porch then sync order), the call returns before the load by up to that interval, or longer if "next frame" means a later one. Whether the old buffer is still fetched in that interval is not stated | inferred, not measured |
| D. A **stale give** from an earlier call releases this one | **excluded** in the driver as written | Each call takes once. The only source of a give is the handler, entered for the one source the driver enables, and it disables that source before giving (D:240-241). An early give (A or B) is consumed by the same call, so it does not carry over. A second handler entry finds the flag cleared, unless a whole new frame has passed. Code that enables other LCDIFv2 domain-0 interrupts through the HAL breaks this argument, because the handler tests the blanking bit whichever source raised it | inferred |

**First call after init.** Init leaves the interrupt disabled with its status written clear (above), sets the layer
address and enables the layer without triggering a shadow load (D:282-289), and does not itself call
`LCDIFV2_EnableDisplay` (D:245-292; read from source). So unless `blanking_off` (D:139-146) came first, the display
is first turned on at step 4, after the interrupt enable. If no blanking flag can arise while `DISP_ON` is clear, B is
excluded for that call; A depends on whether a blanking can start right after step 4 (inferred, open).

**What an early return costs** (inferred): the old buffer may still be on screen when the caller, or the driver,
writes it again. That matters for a caller that alternates its own full-screen buffers, and for partial writes with
`CONFIG_MCUX_LCDIFV2_FB_NUM=2` (the next call copies or writes into the old buffer, D:84-103). With the default of 1,
a partial write that follows a driver-buffer frame already writes into the buffer being scanned (D:84, D:95-102), so
the wait does not protect it in any case.

**What a caller can do** (all inferred, not measured):

- Do not reuse the old buffer as soon as the call returns. The trigger (D:131) has been issued by then in every case,
  so under the HAL comment a wait after the return of at least one full frame period, two to allow for the wording
  "next frame", covers A, B and C. This needs no change to the driver.
- Clearing the status with `LCDIFV2_ClearInterruptStatus` before the call is not enough: it leaves A and C, and a
  blanking between the clear and D:125 brings B back.
- If the hardware clears `SHADOW_LOAD_EN` when it has loaded, reading `CTRLDESCL5` would be direct proof. The sources
  read do not say that it does.

**The same question for eLCDIF**, the controller Zephyr uses by default on this board. Its order, handler and open
points are in [rt1170-elcdif-latch-source.md](rt1170-elcdif-latch-source.md) §2; only the comparison is given here.
**E** = `zephyr/drivers/display/display_mcux_elcdif.c`.

| Case | Verdict | Reason | Tag |
|---|---|---|---|
| Interrupt between the enable and the queueing of the address | **excluded** | The address is queued first (E:227), the interrupts are enabled after it (E:241-244) | read from source |
| Flag already pending, new buffer address | **excluded** if `CUR_BUF` shows the buffer being scanned | The handler gives only when `CUR_BUF` equals the new buffer (E:420-421); otherwise the frame-done interrupt stays enabled. That `CUR_BUF` has this meaning is not measured. For an unchanged address see §2.3 of that page | inferred |
| Stale give from an earlier call | **undecidable from source**; the code does not exclude it | The underflow interrupt stays enabled after a call unless an underflow has been handled (E:428-430), and the handler tests `CurFrameDone` whatever raised it (E:420). A later underflow, with that flag pending and `CUR_BUF` matching, gives a count that nothing takes until the next call, which then returns at once. It needs an underflow and a flag that sets while disabled. The semaphore is 0 with limit 1 (E:480) and no call drains it | inferred, not measured |

**Which board app could show it:** [`rt1170_lcdifv2_latch_probe`](../tests/board/rt1170_lcdifv2_latch_probe/README.md),
a probe on the unmodified upstream driver. It has been **built on the host only** (2026-12-31) and has not run on a
board, so it has shown nothing yet. The other apps under `tests/board/rt1170_*` that call `display_write`,
[`rt1170_vsync_probe`](../tests/board/rt1170_vsync_probe/README.md) and
[`rt1170_latch_probe`](../tests/board/rt1170_latch_probe/README.md), refuse to build unless `zephyr,display` is the
**eLCDIF** (`src/main.c` of each; read from source). The new app follows this design (inferred):

- build with the display moved to `lcdifv2`, with `CONFIG_MCUX_LCDIFV2_FB_NUM=0` and two full-screen buffers in turn;
- record for each call the `CYCCNT` value at entry and return, and `INT_STATUS` of domain 0 just before entry, which
  shows directly whether the flag sets while disabled;
- space the calls by delays swept from zero to several frame periods: a correct wait lasts until the next blanking
  start, a B return takes only microseconds even when that start is far off;
- for A, sweep the entry time finely around the blanking start and count returns that are too short. A may be too rare
  to catch this way, so a run without one would not exclude it;
- record `CTRLDESCL5` just after return and again a frame later, to see whether `SHADOW_LOAD_EN` clears and when.

**Open, needs the reference manual or the board:** whether `VS_BLANK` sets while its interrupt is disabled, or while
`DISP_ON` is clear; where the shadow load happens relative to the blanking start; whether `SHADOW_LOAD_EN` clears
itself; what a second address write and trigger do while a load is still pending; how long the controller keeps
reading the old buffer.

## 5. (d) Framebuffer memory, alignment, cache, DMA visibility

| Fact | Where | Tag |
|---|---|---|
| LCDIFv2 layer buffer addresses must be 64-byte aligned (`LCDIFV2_FB_ALIGN 64U`; the comment says "Layer address shall be 64-byte aligned") | Z: `display_mcux_lcdifv2.c:30-31`, `:177` | read from source (driver comment, not a measured hardware limit) |
| eLCDIF next-buffer address must be double-word aligned (HAL assert on bits 2:1; the "double-word" reading is inferred, since 8 bytes would be bits 2:0); Zephyr's driver also allocates its own buffers 64-byte aligned | H: `fsl_elcdif.h:404-409`; Z: `display_mcux_elcdif.c:304` | read from source |
| Driver-owned frame buffers come from a `k_heap` sized by `CONFIG_MCUX_LCDIFV2_FB_NUM * CONFIG_MCUX_LCDIFV2_FB_SIZE + 512`; default FB_NUM is 1 (range 0-2) for LCDIFv2, 2 for eLCDIF; default FB_SIZE 3686400 (1280x720x4) | Z: `display_mcux_lcdifv2.c:25`; `Kconfig.mcux_lcdifv2:14-35`; `Kconfig.mcux_elcdif:16-37` | read from source |
| With 0 driver buffers the application hands `display_write` a full-panel buffer and the driver points the layer at it directly; partial updates need driver buffers | Z: `display_mcux_lcdifv2.c:73-79`, `:81-83`; `Kconfig.mcux_lcdifv2:19-25` | read from source |
| Both drivers clean the D-cache by range over the active frame buffer before pointing the controller at it, when `CONFIG_HAS_MCUX_CACHE` is set | Z: `display_mcux_lcdifv2.c:111-113`; `display_mcux_elcdif.c:151-153` | read from source |
| The RT11xx SoC selects `HAS_MCUX_CACHE` and, for the Cortex-M7, an I-cache and D-cache | Z: `soc/nxp/imxrt/imxrt11xx/Kconfig:10-14` | read from source |
| The cm7 EVK's default `zephyr,sram` is `sdram0`, an external SEMC SDRAM node of 64 MiB at 0x80000000; the board enables `NXP_IMX_EXTERNAL_SDRAM` and external memory config data for the M7 **Different in v4.5.0:** see [Checked against v4.5.0](#checked-against-v450). | Z: `mimxrt1170_evk_mimxrt1176_cm7.dts:24`; `mimxrt1170_evk.dtsi:363-367`; `Kconfig.defconfig:9-13` | read from source (DT values, not measured) |
| The EVK file warns that enabling the SEMC driver would software-reset the controller and clear the SDRAM set-up the boot ROM programmed while the kernel runs from SDRAM **Different in v4.5.0:** see [Checked against v4.5.0](#checked-against-v450). | Z: `mimxrt1170_evk.dtsi:351-359` | read from source (board-file comment, not measured) |
| Consequently, with the stock board configuration, a driver framebuffer from `k_heap` lands in whatever region the heap's section maps to; with SDRAM as the default RAM that is the cached SDRAM, which is why the D-cache clean is needed | rows above | inferred (not measured) |
| The OCRAM region at 0x20200000 exists in the board tree (`/soc/ocram@20200000` is named only in the M4 image-offset calculation of the defconfig); no display code in these trees places a frame buffer there explicitly | Z: `Kconfig.defconfig:30` | read from source (absence of explicit placement: inferred) |
| The driver only cleans the cache (CPU writes to memory); it never invalidates, which is correct for a scan-out-only buffer. After a PXP pass, the eLCDIF path cleans before the PXP and does not invalidate afterwards, because the CPU does not read the output | Z: `display_mcux_elcdif.c:151-224` | inferred (the code is read; "correct" is not measured) |
| Cache attributes of OCRAM and SDRAM (MPU regions, write-back or write-through, TCM non-cacheable), bus bandwidth between SDRAM and the controller, and whether the SEMC can sustain several full-screen layers | not read | inferred (open; needs the RM and the board MPU table) |

## 6. (e) What Zephyr exposes today

| Fact | Where | Tag |
|---|---|---|
| Three NXP display drivers for this SoC family exist: `display_mcux_elcdif.c`, `display_mcux_lcdifv2.c` (plus `display_mcux_lcdifv3.c`, `display_mcux_dcnano_lcdif.c`, `display_nxp_dcif.c` for other SoCs) **Different in v4.5.0:** see [Checked against v4.5.0](#checked-against-v450). | Z: `drivers/display/` directory listing (file names only; the `lcdifv3`, `dcnano_lcdif` and `nxp_dcif` files were not opened); `Kconfig.mcux_lcdifv2:4-10` | read from source |
| **An LCDIFv2 driver does exist**, with copyright "2026 NXP" and compatible `nxp,imx-lcdifv2`; it is small (352 lines) | Z: `display_mcux_lcdifv2.c:2`, `:7` | read from source |
| The driver is new (a 2026 copyright is the only age hint) | the row above | inferred |
| It drives layer 0 only: `LCDIFV2_LAYER_INDEX 0U`; init sets layer size to the panel size and offset (0,0) and enables that one layer | Z: `display_mcux_lcdifv2.c:27-28`, `:276-289` | read from source |
| It never calls the blend, colour-space, background, or any other layer's functions, so alpha is not configured (layer 0 uses whatever reset state gives) and layers 1-7 stay unused | Z: `drivers/display/display_mcux_lcdifv2.c` (whole file; the grep patterns were not recorded) | read from source (absence, whole file) |
| Formats exposed: RGB565, ARGB8888, RGB888 | Z: `display_mcux_lcdifv2.c:33-34`, `:191-197` | read from source |
| `set_pixel_format` frees and re-allocates the driver buffers, then sets the layer stride and format | Z: `display_mcux_lcdifv2.c:157-202` | read from source |
| `blanking_on/off` toggle the whole display output (`LCDIFV2_EnableDisplay`), not a layer and not a backlight | Z: `display_mcux_lcdifv2.c:139-155` | read from source |
| `set_orientation` only accepts NORMAL; `get_capabilities` reports the panel size, supported and current format | Z: `display_mcux_lcdifv2.c:204-224` | read from source |
| The eLCDIF driver additionally provides `get_framebuffer`, `register_event_cb`, `unregister_event_cb`; its blanking toggles the backlight GPIO and returns `-ENOSYS` without one | Z: `display_mcux_elcdif.c:250-283`, `:508-518` | read from source |
| The display API surface is one buffer per device: mandatory `write`; optional `blanking_*`, `read`, `clear`, `get_framebuffer`, brightness, contrast, `get_capabilities`, `set_pixel_format`, `set_orientation`, timing, event callbacks. There is no layer, plane, alpha, z-order, or atomic-commit call **Different in v4.5.0:** see [Checked against v4.5.0](#checked-against-v450). | Z: `include/zephyr/drivers/display.h:523-680` (`struct display_driver_api` at `:619-680`) | read from source (absence, whole header) |
| The API's pixel-format bits include `MONO01`, `MONO10`, `ARGB_8888`, `L_8`, `AL_88`, `XRGB_8888`, `BGR_888`, `ABGR_8888`, `RGBA_8888`, `BGRA_8888`, `I_4`, `L_4`, packed YUV 4:2:2 (`PIXEL_FORMAT_YUYV`, `:268`) and 2-plane `PIXEL_FORMAT_NV12` (`:296`); so the API can name video formats, but the LCDIFv2 driver exposes only RGB565, ARGB8888 and RGB888 **Different in v4.5.0:** see [Checked against v4.5.0](#checked-against-v450). | Z: `include/zephyr/drivers/display.h:77-296` | read from source (corrected: an earlier wording said the API had no YUV format) |
| DT binding `nxp,imx-lcdifv2` includes `lcd-controller.yaml` and `pinctrl-device.yaml`, with `reg`, `interrupts` required and an optional `backlight-gpios`; `width`, `height`, `pixel-format` and a `display-timings` child come from the included binding and are read by the driver | Z: `dts/bindings/display/nxp,imx-lcdifv2.yaml`; `display_mcux_lcdifv2.c:311-332`, `:340` | read from source |
| Consequence for the contract: through Zephyr's display API the RT1170 offers exactly one layer on either controller; the 8 LCDIFv2 layers, alpha and Porter-Duff are reachable only by writing to the HAL directly (a new driver or a bypass) | rows above | inferred |

## 7. (f) Board configurations

| Fact | Where | Tag |
|---|---|---|
| `mimxrt1170_evk` has a cm7 target (`mimxrt1170_evk_mimxrt1176_cm7`, plus `_A`/`_B` overlays and an `enet_qos` variant) and a cm4 target **Different in v4.5.0:** see [Checked against v4.5.0](#checked-against-v450). | Z: `boards/nxp/mimxrt1170_evk/` directory listing (file names: `mimxrt1170_evk_mimxrt1176_cm7.dts`, `..._cm7_A.overlay`, `..._cm7_B.overlay`, a cm4 `.dts`, an `enet_qos` variant) | read from source (file names only) |
| Both controllers get the same pinctrl group `pinmux_lcdif` | Z: `mimxrt1170_evk.dtsi:223-231`; `mimxrt1170_evk-pinctrl.dtsi:259` | read from source |
| The PXP is `status = "okay"` on the board | Z: `mimxrt1170_evk.dtsi:341-343` | read from source |
| The default controller is eLCDIF through the label `zephyr_lcdif`; shields refer to that label | Z: `mimxrt1170_evk_mimxrt1176_cm7.dts:86-87` | read from source |
| `rk055hdmipi4ma0` (5.5" 720x1280 MIPI DSI panel, Himax HX8394, GT911 touch): board files exist for `mimxrt1170_evk_mimxrt1176_cm7` (overlay, conf, defconfig); panel 720x1280, RGB565 default, 24-bit bus | Z: `boards/shields/rk055hdmipi4ma0/boards/` (existence of the cm7 files); `boards/shields/rk055hdmipi4ma0/rk055hdmipi4ma0.overlay:7-84` | read from source (overlay values, not measured) |
| The cm7 overlay for it raises the DSI PHY clock to 792 MHz; its conf sets `CONFIG_LV_Z_VDB_SIZE=20`, and the defconfig selects LVGL partial-refresh rendering | Z: `boards/shields/rk055hdmipi4ma0/boards/mimxrt1170_evk_mimxrt1176_cm7.overlay:7-14`; `.conf` and `.defconfig` in the same directory (no line numbers) | read from source (overlay value, not measured) |
| `rk055hdmipi4m` (same panel size, Raydium RM68200): its board directory has no `mimxrt1170_evk` file (only `mimxrt595_evk`); its overlay points `zephyr,display` at `&lcdif`; its doc page still lists `mimxrt1170_evk//cm7` as a build target | Z: `boards/shields/rk055hdmipi4m/boards/` (directory listing: file existence only); `boards/shields/rk055hdmipi4m/rk055hdmipi4m.overlay:11`; `boards/shields/rk055hdmipi4m/doc/index.rst:61` | read from source |
| `rk043fn02h_ct` (4.3" 480x272 parallel RGB panel, FT5336 touch): `zephyr,display = &zephyr_lcdif`, RGB565, 16-bit bus; the doc lists `mimxrt1060_evk` as its board | Z: `boards/shields/rk043fn02h_ct/rk043fn02h_ct.overlay:11`, `:26-31`; `boards/shields/rk043fn02h_ct/doc/index.rst:98` | read from source |
| `g1120b0mipi` (400x392 round MIPI panel, RM67162; its overlay makes the DSI panel node the display) has a cm7 `_A` and `_B` overlay for the EVK | Z: `boards/shields/g1120b0mipi/g1120b0mipi.overlay:9`, `:44-54`; `boards/shields/g1120b0mipi/boards/mimxrt1170_evk_mimxrt1176_cm7_A.overlay` (file existence; no line numbers) | read from source |
| The panel `width`/`height`/`pixel-format` are set on the LCDIF node in the shield overlay | Z: `boards/shields/rk055hdmipi4ma0/rk055hdmipi4ma0.overlay:35-38` | read from source |
| So the controller node's size is the panel's size | the row above | inferred |
| The board's parallel RGB output is wired to the MIPI DSI bridge for the MIPI panels; a LVDS or HDMI route is not configured by these shields | shield overlays | inferred |
| A board to evaluate would be the MIMXRT1170-EVK (or EVKB) with an RK055 MIPI panel on the MIPI connector; no such board was on this farm on 2026-11-28 (the farm's device list has an RT1170 board as of 2026-12-30, its revision and panel open) | rows above | inferred |

## Topology summary (for the later items)

All of the following are `inferred` from the rows above unless the row says so. Every value is what a header, comment or devicetree file declares and is **not measured**; the "next frame's VSYNC" latch timing comes from a HAL comment (`fsl_lcdifv2.h:525-538`), not from a run.

- eLCDIF: 1 layer, no alpha, no scaler, formats RGB565/RGB888/XRGB8888; latch = next-buffer address at frame done.
- LCDIFv2: 8 layers, rectangles with offset and size; formats include ARGB8888, ARGB4444, ARGB1555, RGB565, RGB888, packed YUV 4:2:2, CLUT index; no NV12.
- Alpha: per-layer disable, override (global), embedded, Porter-Duff (LCDIFv2 only).
- Scaling: none in either controller (RM unread); the PXP can scale and rotate in memory.
- Order: layer index (which index is on top is open).
- Latch: LCDIFv2 per-layer shadow load, applied at the next frame's VSYNC (the header also says "vertical blanking" for the LUT; see §4); blanking interrupt is Zephyr's completion signal.
- PXP: rotate, flip, scale, alpha blend, Porter-Duff, one CSC; memory to memory only.
- Memory: 64-byte aligned buffers; D-cache clean before scan-out; default RAM is external SDRAM on the EVK.
- Zephyr: eLCDIF driver mature (events, PXP rotate); LCDIFv2 driver exists but drives layer 0 only, no blend, no events.
- Board: MIMXRT1170-EVK cm7 plus RK055 MIPI shields; the RT1175 has no display block.

## Open questions

Each item is `inferred (open)`.

1. **Layer stacking order** of the 8 LCDIFv2 layers, and whether a higher index is on top: needs the RM.
2. **Atomicity** of per-layer shadow loads: can all layers' triggers be applied on one VSYNC, or can a pair of layers land on different frames? Needs the RM, then a board.
3. **Scaling**: confirm that LCDIFv2 has no scaler and no per-layer destination size distinct from the source size.
4. **Memory**: MPU attributes of OCRAM and SDRAM on the cm7, SEMC bandwidth for full-screen layers, whether a layer buffer in OCRAM needs no cache clean.
5. **Both controllers at once**: whether eLCDIF and LCDIFv2 can drive different outputs together (the video-mux rows suggest a shared DSI route only).
6. **Zephyr**: whether upstream will extend `display_mcux_lcdifv2.c` beyond layer 0; the contract would need a new bypass or driver otherwise.
7. **Documents**: the i.MX RT1170 Reference Manual and the LCDIFv2/PXP application notes were not reachable; this doc should be re-read against them before any backend is written.
8. **Interrupt domain selection**: the LCDIFv2 HAL takes a `domain` argument ("CPU domain the interrupt signal routed to", `fsl_lcdifv2.h:375-416`) and the features header declares 2 domains (`MIMXRT1176_cm7_features.h:631`); Zephyr's driver always passes domain 0 (`display_mcux_lcdifv2.c:125`, `:232`) and the SoC devicetree has one IRQ (55). Which domain reaches the cm7, which the cm4, and how a core selects its domain is not stated in the sources read: needs the RM.

## Checked against v4.5.0

Date: 2026-12-30. Desk check for this repository's board apps, which build on Zephyr v4.5.0. **Nothing here is
observed**; no board was used. The citations above stay pinned to their original commits.

| Tree | Ref | Commit |
|---|---|---|
| `zephyrproject-rtos/zephyr` | tag `v4.5.0` (the workspace's `VERSION` says 4.5.0) | `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` |
| `zephyrproject-rtos/hal_nxp` | the revision v4.5.0's `west.yml` names | `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` |

Method (`read from source`): each cited file was compared with the same file at `bc833f46` or `eaffbf4e`. The five
cited HAL files, both display drivers, their two Kconfig files, `dma_mcux_pxp.c` and the LCDIFv2 binding are
byte-identical. The SoC and board devicetree, `soc.c`, `display.h` and some shield overlays differ.

In the table, **same** means the statement holds at the same lines, **moved** that it holds at the lines given here,
and **different** that v4.5.0 does not bear it out as written. Every citation was checked; no row is "not checked".
The line numbers are v4.5.0's; paths are shortened as in the citations above. Bold claims are those a future backend
would depend on most. For `inferred` rows the check covers the cited lines, not the conclusion.

| § | Claim | v4.5.0 file and line | Result | Tag |
|---|---|---|---|---|
| §1 | Two controllers, `lcdif` and `lcdifv2`, with those compatibles, bases and IRQs, both disabled in the SoC file | `nxp_rt11xx.dtsi:399-412` (pinned: `:1046-1060`) | moved | read from source |
| §1 | `lcdif` links the PXP; PXP node at 0x40814000, IRQ 57, `#dma-cells = <0>` | `nxp_rt11xx.dtsi:404`, `:1117-1123` (the node is also `disabled` here; the board enables it, §7) (pinned: `:1050`, `:1099-1104`) | moved | read from source |
| §1 | RT1175 deletes `lcdif`, `lcdifv2`, `pxp`, `mipi_dsi`, `csi`, `mipi_csi2rx` | `nxp_rt1175_cm7.dtsi:11-21` | same | read from source |
| §1 | EVK cm7 selects one controller, default eLCDIF, "Change to lcdifv2 to switch controller" | `mimxrt1170_evk_mimxrt1176_cm7.dts:91-92` (pinned: `:86-87`) | moved | read from source |
| §1 | Video mux bit: eLCDIF clears `MIPI_DSI_SEL`, LCDIFv2 sets it | `soc.c:738-743` (pinned: `:778-783`) | moved | read from source |
| §1 | The controllers are alternatives for one DSI output | `soc.c:738-743` (pinned: `:778-783`) | moved | inferred (cited lines checked) |
| §1 | Each controller's root clock is programmed from the panel's `clock-frequency` | `soc.c:593-616` (pinned: `:629-652`) | moved | read from source |
| §2.1 | HAL exposes one frame buffer, no layer index | `fsl_elcdif.h:404-409` | same | read from source |
| §2.1 | `FSL_FEATURE_LCDIF_HAS_NO_AS` | `MIMXRT1176_cm7_features.h:620` | same | read from source |
| §2.1 | HAL RGB-mode pixel formats | `fsl_elcdif.h:156-161` | same | read from source |
| §2.1 | **eLCDIF driver advertises RGB565, XRGB8888, RGB888** | `display_mcux_elcdif.c:34-35` | same | read from source |
| §2.1 | No alpha, blend, scaling or ordering control in HAL or driver | `fsl_elcdif.h`, `display_mcux_elcdif.c` (whole files) | same | read from source (absence) |
| §2.2 | **8 layers**, 2 layer CSCs, 2 interrupt domains, CLUT RAM at 0x2000 | `MIMXRT1176_cm7_features.h:629-635` | same | read from source |
| §2.2 | Per-layer HAL calls | `fsl_lcdifv2.h:462`, `:476`, `:489`, `:500`, `:512`, `:549`, `:561`, `:572` | same | read from source |
| §2.2 | Layer pixel formats; no planar or semi-planar YUV | `fsl_lcdifv2.h:148-167` | same | read from source |
| §2.2 | Alpha modes: disable, override, embedded, Porter-Duff | `fsl_lcdifv2.h:180-185` | same | read from source |
| §2.2 | Blend config: 8-bit global alpha and Porter-Duff modes | `fsl_lcdifv2.h:187-245` | same | read from source |
| §2.2 | Porter-Duff operators and layer roles | `fsl_lcdifv2.h:247-269` | same | read from source |
| §2.2 | Each layer has an offset and a size | `fsl_lcdifv2.h:462-480` | same | read from source |
| §2.2 | No scaler call in the HAL | `fsl_lcdifv2.h` (whole file; `:213`) | same | read from source (absence) |
| §2.2 | No z-order control and no colour key in the HAL header | `fsl_lcdifv2.h` (whole file) | same | read from source (absence) |
| §3 | PXP is a separate node, driven by Zephyr as a DMA device | `nxp_rt11xx.dtsi:1117-1123`; `dma_mcux_pxp.c:17`, `:182` (pinned: `nxp_rt11xx.dtsi:1099-1104`) | moved | read from source |
| §3 | Rotation and flip options | `fsl_pxp.h:276-296`, `:1736` | same | read from source |
| §3 | `HAS_NO_ROT_POS (1)`, so process-surface rotation position is unconfirmed | `MIMXRT1176_cm7_features.h:987`; `fsl_pxp.h:283-288` | same | inferred (cited lines checked) |
| §3 | Process-surface rotation excludes flip, scale, decimation | `fsl_pxp.h:286-287` | same | read from source |
| §3 | Process-surface scaling exists | `fsl_pxp.h:1587` | same | read from source |
| §3 | Alpha surface, Porter-Duff, colour key, one CSC; feature flags and overloads | `fsl_pxp.h:1417`, `:1443`, `:1487`, `:1917`, `:2104`, `:2114`; `MIMXRT1176_cm7_features.h:973-987` | same | read from source |
| §3 | PXP input and output formats | `fsl_pxp.h:311-327`, `:348-375`, `:401-412` | same | read from source |
| §3 | Zephyr uses the PXP only for rotate and flip on three formats | `dma_mcux_pxp.c:70-125`, `:145-182` | same | read from source |
| §3 | eLCDIF driver uses the PXP only with `CONFIG_MCUX_ELCDIF_PXP` and a full-size frame | `display_mcux_elcdif.c:155-224`; `Kconfig.mcux_elcdif:46-56` | same | read from source |
| §3 | `display_write` blocks on the PXP callback's semaphore | `display_mcux_elcdif.c:219` | same | read from source |
| §3 | LCDIFv2 driver does not use the PXP | `display_mcux_lcdifv2.c` (whole file) | same | read from source (absence) |
| §4 | **`LCDIFV2_TriggerLayerShadowLoad` sets `SHADOW_LOAD_EN`; comment: "on VSYNC of next frame"** | `fsl_lcdifv2.h:525-538` | same | read from source |
| §4 | The trigger takes a `layerIndex` | `fsl_lcdifv2.h:535-538` | same | read from source |
| §4 | So the latch is per layer | `fsl_lcdifv2.h:535-538` | same | inferred (cited lines checked) |
| §4 | CLUT `useShadowLoad` wording | `fsl_lcdifv2.h:429-443` | same | read from source |
| §4 | `LCDIFV2_SetLut` uses `CLUT_LOAD`, not the layer trigger | `fsl_lcdifv2.c:305-325` | same | read from source |
| §4 | HAL does not say what happens without or after a late trigger | `fsl_lcdifv2.h:525-538`; `fsl_lcdifv2.c:286-289` | same | inferred (absence) |
| §4 | "VSYNC of next frame" and "vertical blanking period" wordings; both interrupt names | `fsl_lcdifv2.h:525-534`, `:429-443`, `:106-108` | same | read from source |
| §4 | LCDIFv2 interrupt sources, 2 domains | `fsl_lcdifv2.h:80-108`; `MIMXRT1176_cm7_features.h:631` | same | read from source |
| §4 | **`display_write` sets the address, enables the blanking interrupt and the display, triggers, then blocks** | `display_mcux_lcdifv2.c:116-134` | same | read from source |
| §4 | **The ISR gives the semaphore on vertical blanking** | `display_mcux_lcdifv2.c:226-243` | same | read from source |
| §4 | "Latched" is proven only by the blanking interrupt | `display_mcux_lcdifv2.c:130-134`; `fsl_lcdifv2.h:525-535` | same | inferred (cited lines checked) |
| §4 | Cross-layer atomicity is not stated | `fsl_lcdifv2.h:535` | same | inferred |
| §4 | eLCDIF: write `NEXT_BUF`, ISR checks `CUR_BUF` on `CurFrameDone` | `display_mcux_elcdif.c:226-227`, `:412-427` | same | read from source |
| §4 | So eLCDIF "latched" means scan-out of the queued buffer started | `display_mcux_elcdif.c:412-427` | same | inferred (cited lines checked) |
| §4 | eLCDIF interrupts and display events | `fsl_elcdif.h:121-124`; `display_mcux_elcdif.c:346-348`, `:428-445` | same | read from source |
| §4 | **LCDIFv2 driver registers no event callback** | `display_mcux_lcdifv2.c:294-301` | same | read from source |
| §5 | Layer addresses 64-byte aligned | `display_mcux_lcdifv2.c:30-31`, `:177` | same | read from source |
| §5 | eLCDIF next-buffer alignment; driver buffers 64-byte aligned | `fsl_elcdif.h:404-409`; `display_mcux_elcdif.c:304` | same | read from source |
| §5 | Driver buffers from a `k_heap`; FB_NUM and FB_SIZE defaults | `display_mcux_lcdifv2.c:25`; `Kconfig.mcux_lcdifv2:14-35`; `Kconfig.mcux_elcdif:16-37` | same | read from source |
| §5 | With 0 driver buffers only full-panel writes work | `display_mcux_lcdifv2.c:73-83`; `Kconfig.mcux_lcdifv2:19-25` | same | read from source |
| §5 | Both drivers clean the D-cache before scan-out | `display_mcux_lcdifv2.c:111-113`; `display_mcux_elcdif.c:151-153` | same | read from source |
| §5 | RT11xx selects `HAS_MCUX_CACHE`, I-cache and D-cache | `soc/nxp/imxrt/imxrt11xx/Kconfig:10-14` | same | read from source |
| §5 | Default `zephyr,sram` is `sdram0`, a **SEMC** SDRAM node of 64 MiB at 0x80000000, with XMCD enabled | `mimxrt1170_evk_mimxrt1176_cm7.dts:23`, `:37-41`; `Kconfig.defconfig:9-13`. v4.5.0: `sdram0` is a plain `memory@80000000` node in the cm7 board file, not a child of `&semc`; default, size, address and Kconfig are as stated (pinned: `cm7.dts:24`, `mimxrt1170_evk.dtsi:363-367`) | different | read from source |
| §5 | EVK file warns that enabling the SEMC driver would reset the controller under the running kernel | `mimxrt1170_evk.dtsi` and the other board `.dts*` files. v4.5.0: no `&semc` node and no such comment; this says nothing about what enabling it would do (pinned: `mimxrt1170_evk.dtsi:351-359`) | different | read from source (absence) |
| §5 | OCRAM at 0x20200000 named only in the M4 image offset; no explicit display placement | `Kconfig.defconfig:30` | same | read from source (absence) |
| §5 | Cache is cleaned, never invalidated | `display_mcux_elcdif.c:151-224` | same | inferred (cited lines checked) |
| §6 | Display drivers: eLCDIF, LCDIFv2, plus lcdifv3, dcnano_lcdif and **nxp_dcif** | `drivers/display/` (file names); `Kconfig.mcux_lcdifv2:4-10`. v4.5.0: no `display_nxp_dcif.c`; the other four are there | different | read from source |
| §6 | LCDIFv2 driver exists, "2026 NXP", 352 lines | `display_mcux_lcdifv2.c:2`, `:7` | same | read from source |
| §6 | **It drives layer 0 only** | `display_mcux_lcdifv2.c:27-28`, `:276-289` | same | read from source |
| §6 | **It calls no blend, CSC or background function** | `display_mcux_lcdifv2.c` (whole file; every `LCDIFV2_` call read) | same | read from source (absence) |
| §6 | **LCDIFv2 formats: RGB565, ARGB8888, RGB888** | `display_mcux_lcdifv2.c:33-34`, `:191-197` | same | read from source |
| §6 | `set_pixel_format` reallocates buffers and sets stride and format | `display_mcux_lcdifv2.c:157-202` | same | read from source |
| §6 | Blanking toggles the whole display output | `display_mcux_lcdifv2.c:139-155` | same | read from source |
| §6 | Orientation NORMAL only; capabilities | `display_mcux_lcdifv2.c:204-224` | same | read from source |
| §6 | eLCDIF driver adds framebuffer and event calls; backlight blanking | `display_mcux_elcdif.c:250-283`, `:508-518` | same | read from source |
| §6 | Display API: one buffer, no layer or atomic call; optional calls **include timing** | `display.h:548-601`. v4.5.0: no `set_timing` or `get_timing`; `get_capabilities` is mandatory, not optional (also at `bc833f46`); the rest holds (pinned: `:523-680`, struct at `:619-680`) | different | read from source |
| §6 | API pixel formats include packed YUYV and **2-plane NV12** | `display.h:77-268`. v4.5.0: the other listed formats and `PIXEL_FORMAT_YUYV` (`:268`) exist; there is no `PIXEL_FORMAT_NV12` (pinned: `:77-296`, NV12 at `:296`) | different | read from source |
| §6 | DT binding and the properties the driver reads | `nxp,imx-lcdifv2.yaml`; `display_mcux_lcdifv2.c:311-332`, `:340` | same | read from source |
| §7 | EVK has cm7, `_A`/`_B` overlays, **an `enet_qos` variant**, and cm4 | `boards/nxp/mimxrt1170_evk/` (file names). v4.5.0: no `enet_qos` variant; the rest is there | different | read from source |
| §7 | Both controllers use `pinmux_lcdif` | `mimxrt1170_evk.dtsi:223-231`; `mimxrt1170_evk-pinctrl.dtsi:195` (pinned: `-pinctrl.dtsi:259`) | moved | read from source |
| §7 | PXP is `okay` on the board | `mimxrt1170_evk.dtsi:341-343` | same | read from source |
| §7 | Default controller is eLCDIF through `zephyr_lcdif` | `mimxrt1170_evk_mimxrt1176_cm7.dts:91-92` (pinned: `:86-87`) | moved | read from source |
| §7 | **`rk055hdmipi4ma0`: cm7 files; 720x1280, RGB565, 24-bit** | `rk055hdmipi4ma0/boards/` cm7 files; `rk055hdmipi4ma0.overlay:7-85` (pinned: `:7-84`) | moved | read from source |
| §7 | **Its cm7 overlay: DSI PHY 792 MHz; conf and defconfig settings** | `boards/mimxrt1170_evk_mimxrt1176_cm7.overlay:7-14`, `.conf`, `.defconfig` of that shield | same | read from source |
| §7 | **`rk055hdmipi4m`: no 1170 board file; overlay uses `&lcdif`; doc still lists the EVK** | `rk055hdmipi4m/boards/`; `rk055hdmipi4m.overlay:11`; `rk055hdmipi4m/doc/index.rst:61` | same | read from source |
| §7 | `rk043fn02h_ct`: `zephyr_lcdif`, RGB565, 16-bit; doc lists `mimxrt1060_evk` | `rk043fn02h_ct.overlay:11`, `:46-47`; `doc/index.rst:98` (pinned: `:26-31`) | moved | read from source |
| §7 | `g1120b0mipi`: 400x392 RM67162 panel node is the display; cm7 `_A` and `_B` overlays | `g1120b0mipi.overlay:9`, `:44-55`; the two overlays (pinned: `:44-54`) | moved | read from source |
| §7 | `width`, `height`, `pixel-format` set on the LCDIF node | `rk055hdmipi4ma0.overlay:34-37`, `:59` (pinned: `:35-38`) | moved | read from source |
| §7 | So the controller node's size is the panel's size | `rk055hdmipi4ma0.overlay:36-37`, `:83-84` (pinned: `:35-38`) | moved | inferred (cited lines checked) |
| Summary | Shadow load applies at the next frame's VSYNC (HAL comment) | `fsl_lcdifv2.h:525-538` | same | read from source |
| Open 8 | HAL takes a `domain`; 2 domains; driver passes 0; one IRQ | `fsl_lcdifv2.h:375-416`; `MIMXRT1176_cm7_features.h:631`; `display_mcux_lcdifv2.c:125`, `:232`; `nxp_rt11xx.dtsi:410` | same | read from source |
