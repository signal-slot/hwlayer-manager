# i.MX95 DPU blit engine: can it precompose layers for the M7?

Source reading, 2026-11-28. **Nothing here is observed on a board and no
board was touched.** Every row is tagged *read from source* or *inferred*.
Nothing is taken from an i.MX8 part: the NXP kernel tree also holds an older
`drivers/gpu/drm/imx/dpu` driver for other SoCs, and it is not used as
evidence anywhere below.

Why this matters: when the overlay plan
([imx95-m7-overlay-design.md](imx95-m7-overlay-design.md)) cannot give a layer
its own DPU plane, the fallback is precomposition into one buffer (the concept
is in [imx8mp-route3-precomposition.md](imx8mp-route3-precomposition.md)). The
question is whether the i.MX95 DPU can do that composition itself, so that the
M7 does not have to blend in software.

## 1. Short answer

| Question | Answer | Tag |
| --- | --- | --- |
| Does the i.MX95 DPU have a blit engine? | **Yes.** It is a second pixel pipeline, "unit 9", separate from the display pipelines: FetchDecode9, FetchRot9, FetchEco9, HScaler9, VScaler9, Rop9, BlitBlend9 and Store9 (the kernel also lists Matrix9). Its end point is Store9, which writes to memory. | read from source (rows 3.1 to 3.3) |
| Does Linux use it? | In the NXP 6.6 tree, yes: a render-node ioctl interface that hands raw command words to the DPU's command sequencer. The KMS planes do not use it. | read from source (3.1; function anchors, no line numbers, see section 6) |
| Does the Zephyr DPU driver use it? | **No.** It builds one fixed display path FetchYUV0 to LayerBlend1 to ExtDst0 and never calls a Rop, BlitBlend, FetchRot or Store function. | read from source (3.4) |
| Does the NXP MCUXpresso SDK driver support it? | **Partly.** `dpu_1` has init, source selection, enable and frame-complete interrupt for these units, but only five pixel formats and no setter for the BlitBlend blend functions. | read from source (3.3) |
| Could an M7 use it without Linux? | Not on this board as configured, and not today from Zephyr. The unit lives in the same DPU, power domain and register window that the System Manager (SM) gives to Linux. The Zephyr driver would also need new code. | read from source for the resource sharing and the driver gap; inferred for the conclusion (section 4) |

## 2. Sources and pins

| Short name | Source | Pin |
| --- | --- | --- |
| `NXP` | NXP linux-imx, `drivers/gpu/drm/imx/dpu95/`, `include/uapi/drm/imx_drm.h`, `arch/arm64/boot/dts/freescale/imx95.dtsi` | tag `lf-6.6.52-2.2.2` (annotated tag object `f9a8e33f5cde3e96a57569e9dfa70481fe688943`, tagger date 2025-12-10) = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`, which is also the head of branch `lf-6.6.y` on 2026-11-28. https://github.com/nxp-imx/linux-imx/tree/5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc/drivers/gpu/drm/imx/dpu95 |
| `MCUX` | `hal_nxp` module, `mcux/mcux-sdk-ng/drivers/dpu_1/fsl_dpu.h` and `fsl_dpu.c` (driver version 2.5.1, `fsl_dpu.h:21`) | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b`, the revision the Zephyr v4.5.0 `west.yml` pins (`west.yml:215-216`). https://github.com/zephyrproject-rtos/hal_nxp/tree/a8b437ef366ff9a6f9bee3377dc189c4d2623f5b/mcux/mcux-sdk-ng/drivers/dpu_1 |
| `ZEPH` | Zephyr `drivers/display/display_socionext_dpu.c`, `Kconfig.socionext_dpu`, `dts/arm/nxp/imx/nxp_imx95_m7.dtsi` | tag `v4.5.0`, the tag `scripts/prepare-zephyr.sh` fetches (`ZEPHYR_TAG=v4.5.0`, line 17). The workspace checkout is commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`. https://github.com/zephyrproject-rtos/zephyr/tree/v4.5.0 |
| `SM` | this repository's record of the Verdin SM configuration | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) section 4 and 5; its own pins apply |

`MCUX` and `ZEPH` were read from a local checkout on this host, with real line
numbers. `NXP` was read as raw text through a web fetch; see section 6 for
what that means for the citations.

Which kernel the board runs: `6.6.157-7.8.0`, a Toradex tree
(`64f85d65c112c45ceb6c7e0566885afc62b1a551`, see
[imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md)). The pinned `NXP` tag is an
older NXP base, `6.6.52`. The Toradex tree could not be fetched in this
session (its git host refuses automated fetches and the GitHub path tried
returned 404). That the Toradex kernel carries the same `dpu95-blit.c` is
therefore **inferred**, from the plane code of the two trees listing the same
13 formats (this file for `NXP`; the earlier doc for the Toradex commit) and
from the shared `dpu95-` file naming. It is not read.

## 3. What the sources show

Tag column: `src` = *read from source* at the pin named in the "Where" column;
`inf` = *inferred*.

### 3.1 Linux (NXP `lf-6.6.52-2.2.2`), the blit engine

| Item | Finding | Where | Tag |
| --- | --- | --- | --- |
| Files | The directory has `dpu95-blit.c`, `dpu95-blit.h`, `dpu95-blit-registers.h` next to the KMS files. The Makefile lists `dpu95-blit.o` unconditionally in `imx95-dpu-drm-objs`; Kconfig has the single symbol `DRM_IMX95_DPU`, so the blit engine is not optional in this tree | `NXP` `dpu95/Makefile`, `dpu95/Kconfig`, directory listing | src |
| Units driven | `dpu95_be_init_units()` writes `*_STATICCONTROL` (shadow enable) and the `PIXENGCFG_*_DYNAMIC` source registers for FETCHDECODE9, FETCHROT9, FETCHECO9, HSCALER9, VSCALER9, ROP9, MATRIX9, BLITBLEND9 and STORE9 | `NXP` `dpu95/dpu95-blit.c`, function `dpu95_be_init_units` | src |
| Register offsets inside the DPU window | ROP9 `0x40008`, MATRIX9 `0x60008`, BLITBLEND9 `0x70008`, FETCHROT9 `0x80008`, FETCHDECODE9 `0x90008`, FETCHECO9 `0xa0008`, HSCALER9 `0xb0008`, VSCALER9 `0xc0008`, STORE9 `0xe0008` (all `*_STATICCONTROL`); `STORE9_START` `0xe0068`; command sequencer `CMDSEQ_HIF` `0x10000` | `NXP` `dpu95/dpu95-blit-registers.h` | src |
| What the kernel does with a blit | Nothing format-specific. The ioctl copies a userspace array of command words and `dpu95_be_blit()` writes each word to `CMDSEQ_HIF`; more than 192 words (`CMDSEQ_FIFO_SPACE_THRESHOLD`) is `-EINVAL`. The kernel code has no copy, fill, blend, rotate or scale routine and no pixel-format handling: what runs is whatever the command list encodes | `NXP` `dpu95/dpu95-blit.c`, functions `dpu95_be_blit` and the set-cmdlist ioctl handler | src |
| uAPI | Four render-node ioctls, each `DRM_RENDER_ALLOW`: `IMX_DPU_SET_CMDLIST`, `IMX_DPU_WAIT`, `IMX_DPU_GET_PARAM`, `IMX_DPU_SYNC_DMABUF`. The driver is `DRIVER_MODESET \| DRIVER_GEM \| DRIVER_ATOMIC \| DRIVER_RENDER`. Parameters: `DRM_IMX_MAX_DPUS`, `DRM_IMX_GET_FENCE` (a `sync_file` for completion) | `NXP` `dpu95/dpu95-blit.c` (`imx_drm_dpu95_ioctls`), `dpu95/dpu95-drv.c` (driver features and `.ioctls`), `include/uapi/drm/imx_drm.h` | src |
| Command buffer | 16 KiB in the DPU's OCRAM, `CMDSEQ_OCRAM_D_ADDR 0x300000`; this is why the `ocram` clock is required | `NXP` `dpu95/dpu95-blit.h` (`COMMAND_BUFFER_SIZE`, `CMDSEQ_OCRAM_D_ADDR`) | src |
| Completion and interrupts | The command sequence triggers STORE9, waits for `CMDSEQ_SEQCOMPLETE_SYNC` (`0x20000102`, with `STORE9_SEQCOMPLETE_IRQ` = 2), then presets a COMCTRL software interrupt. The blit engine maps COMCTRL software interrupts `DPU95_IRQ_COMCTRL_SW0` to `SW3` (enum values 54 to 57) and requests them with names `blit_ctrl%d-%s`. STORE9 has three interrupts in the enum: shadow load 0, frame complete 1, sequence complete 2 | `NXP` `dpu95/dpu95-blit.c` (`dpu95_bliteng_load`, the COMCTRL handler), `dpu95/dpu95.h` (`DPU95_IRQ_*`), `dpu95/dpu95-core.c` (`dpu95_irq_init`, `dpu95_map_comctrl_irq`) | src |
| Sharing with display | Same device, same DRM driver (`dpu95_load()` calls core init, KMS prepare, then `dpu95_bliteng_load`), but separate unit instances (index 9). The scalers are two instances each, display `4` and blit `9` (HScaler at `0x270000` / `0xb0000`, VScaler at `0x280000` / `0xc0000`). Rev 1.0/1.1 silicon drops the display VScaler4 only; VScaler9 stays. One `struct mutex` in a global `dpu_bliteng` serialises blits (global: a second DPU instance would overwrite it). It takes no KMS locks. Runtime PM is shared: suspend drains the blit queue, resume re-inits the units | `NXP` `dpu95/dpu95-drv.c` (`dpu95_load`), `dpu95/dpu95-core.c` (unit tables), `dpu95/dpu95-blit.c` (mutex, `pm_runtime_*`) | src |
| KMS code does not use it | `dpu95-kms.c`, `dpu95-plane.c` and `dpu95-crtc.c` contain no `blit`, `bliteng` or `STORE9`; the planes use LayerBlend, FetchLayer, FetchYUV and the display-side scalers only; the CRTC interrupts are DISENGCFG, DOMAINBLEND and EXTDST only. The three files were read in full | `NXP` `dpu95/dpu95-kms.c`, `dpu95-plane.c`, `dpu95-crtc.c` | src |
| Is there a writeback connector? | Not found in the three KMS files or the parts of `dpu95-drv.c`, `dpu95-core.c`, `dpu95.h`, `dpu95-blit.c` that were read; the other unit files of the directory were not searched, and a code-search query could not be run. **Not established** | `NXP` as listed | src (absence in the files read only) |
| Blit units absent from the KMS-side struct | `dpu95.h` has no `dpu95_store` struct and no Store, Rop, FetchRot or FetchDecode instances; `struct dpu95_soc` has arrays for `cf db dt ed fe fg fl fy hs lb vs` only. The blit engine reaches its units by raw register offsets, not through unit objects | `NXP` `dpu95/dpu95.h` | src |

### 3.2 Linux, resources the DPU node asks for

| Item | Finding | Where | Tag |
| --- | --- | --- | --- |
| Register window | `display-controller@4b400000`, compatible `nxp,imx95-dpu`, `reg = <0x0 0x4b400000 0x0 0x400000>`: one 4 MiB window that holds display and blit units alike; the blit code maps `4096*SZ_1K` of it | `NXP` `imx95.dtsi` (node `dpu:`); `dpu95/dpu95-blit.c` (`devm_ioremap`) | src (the dtsi page was truncated and the node was relayed as a summary, not verbatim; see section 6) |
| Power domain | `power-domains = <&scmi_devpd IMX95_PD_DISPLAY>`; the blit engine takes runtime PM references around each submission | `NXP` `imx95.dtsi`; `dpu95/dpu95-blit.c` (`pm_runtime_resume_and_get`) | src (dtsi: as above) |
| Clocks | `clock-names = "pix", "apb", "axi", "ocram", "ldb", "ldb_vco"`; the `ocram` clock is the one the command buffer needs; the driver requests all six whether or not a display is on | `NXP` `imx95.dtsi`; `dpu95/dpu95-core.c`; `dpu95/dpu95-blit.h` | src (dtsi: as above) |
| Interrupts | 86 `interrupt-names`, indexed by the `DPU95_IRQ_*` enum value, not looked up by name; the parent is `displaymix_irqsteer` | `NXP` `imx95.dtsi`; `dpu95/dpu95-core.c` | src (dtsi: as above) |
| Does the blit path need the pixel clock, LDB or a panel? | Nothing in the blit code touches `pix`, `ldb` or `ldb_vco`, or any display unit. That a pure memory-to-memory blit therefore needs only the display power domain, the `axi`, `apb` and `ocram` clocks and its own interrupt is **inferred**: the Linux driver enables all six clocks regardless | `NXP` `dpu95/dpu95-blit.c` (no reference to those clocks) | inf |

### 3.3 NXP MCUXpresso SDK (`MCUX`, `dpu_1`)

| Item | Finding | Where | Tag |
| --- | --- | --- | --- |
| Which driver | `dpu_1` is the driver Zephyr builds for the Socionext DPU: `set_variable_ifdef(CONFIG_DISPLAY_SOCIONEXT_DPU CONFIG_MCUX_COMPONENT_driver.dpu_1)` | `ZEPH` `modules/hal_nxp/mcux/mcux-sdk-ng/drivers/drivers.cmake:116` | src |
| Units defined | FetchDecode9, FetchEco9, Hscaler9, Vscaler9, FetchRot9, Rop9, BlitBlend9, Store9 (plus the display units). Offsets (no-generated-header branch): Rop9 `0x40000`, BlitBlend9 `0x70000`, FetchRot9 `0x80000`, FetchDecode9 `0x90000`, FetchEco9 `0xa0000`, Hscaler9 `0xb0000`, Vscaler9 `0xc0000`, Store9 `0xE0000`. These agree with the kernel offsets above | `MCUX` `fsl_dpu.h:101-105`, `144-148`, `273-283` | src |
| No Matrix9 unit | The kernel drives MATRIX9; `dpu_1` has no Matrix9 unit (only a `kDPU_UnitSrcMatrix9` mention in a doc comment, and `kDPU_UnitSrcMatrix4`) | `MCUX` `fsl_dpu.h:514`, `525`, `1606` | src |
| Source selection for the blit path | Unit inputs are chosen with the `kDPU_UnitSrc*` values: Rop9 1, BlitBlend9 4, FetchRot9 5, FetchDecode9 6, FetchEco9 7, Hscaler9 8, Vscaler9 9, Filter9 10. BlitBlend primary input: none, HScaler9, VScaler9, Filter9 or Rop9. Secondary: none, FetchDecode9 or FetchRot9. Store9 can take FetchDecode9 directly (the documented example) | `MCUX` `fsl_dpu.h:484-496`, `1047-1061`, `1004-1030` | src |
| BlitBlend control | `DPU_InitBlitBlend()` sets shadow enable and the source; `DPU_EnableBlitBlend()` writes `CONTROL` mode bit 0: "when disabled, the primary input is output directly". There is **no** function that sets the BlitBlend alpha/colour blend functions (the kernel header names `BLITBLEND9_COLORREDBLENDFUNCTION` and related registers, but their values and reset state were not read). Whether the blend is alpha blending after reset is **not established** | `MCUX` `fsl_dpu.c:1705-1737`; `fsl_dpu.h:1068-1077` | src (blend function registers: not read) |
| Rop | `DPU_InitRop`, `DPU_SetRopConfig` (per-channel raster-operation index or "add" mode, with divide-by-2 flags), `DPU_EnableRop` | `MCUX` `fsl_dpu.c:1761-1830`; `fsl_dpu.h:770-777`, `803-816` | src |
| Store unit | `DPU_InitStore`, `DPU_SetStoreDstBufferConfig`, `DPU_StartStore`. The base address is written to `BASEADDRESS0` with `BASEADDRESSMSB0 = 0`: **a 32-bit destination address only**. Alignment is checked per bits-per-pixel (32 bpp: 4 bytes; 16 bpp: 2 bytes) | `MCUX` `fsl_dpu.c:1362-1380`, `1395-1415`, `1484-1487`, `754`; `fsl_dpu.h:640-648`, `785-790` | src |
| Pixel formats | Five: Gray8, RGB565, ARGB8888, RGB888, ARGB1555 (`dpu_pixel_format_t`; the header says "to support more pixel format, enhance this enum and the array `s_dpuColorComponentFormats`"). Store and fetch both go through this table. That the hardware supports more is **inferred** from that comment and from the Linux plane code's 13 formats, which belong to the display fetch units, not unit 9 | `MCUX` `fsl_dpu.h:555-562`; `fsl_dpu.c:845-870` | src; hardware beyond five: inf |
| Completion interrupts | `kDPU_Group0Store9ShadowLoadInterrupt` (bit 0), `Store9FrameComplete` (bit 1), `Store9SeqComplete` (bit 2); the Store9 example polls the frame-complete flag | `MCUX` `fsl_dpu.h:325-327`, `1004-1033` | src |
| Clock and domain handling | `DPU_Init` makes **no clock call**: its comment says the root clocks "were enabled in dpu_board.c". It ORs `DOMAINMASK_ENABLE` into the Store9 domain-mask register (and ExtDst0/1/4/5) | `MCUX` `fsl_dpu.c:1074-1095` (MDR7 branch `1082-1086`, MDR5 branch `1089-1093`) | src |
| Examples | The MCUX examples repository has a `blitblend` DPU example and uses blit base `0x4B430000`, with IRQSTEER channel 1 mask `0x7` for the blit interrupts and `Store9FrameComplete` (interrupt id 326). This repository's [imx95-mcux-display.md](imx95-mcux-display.md) records it at its own pin (rows at lines 67, 103-106); it was **not re-read here** | [imx95-mcux-display.md](imx95-mcux-display.md) | src (second-hand, via that doc) |

### 3.4 Upstream Zephyr (`ZEPH`, v4.5.0)

| Item | Finding | Where | Tag |
| --- | --- | --- | --- |
| Blit units used | None. The only unit programming in the driver is Pipeline ExtDst0, ExtDst0 from LayerBlend1, LayerBlend1 from ConstFrame0 and FetchYUV0, DomainBlend0, ConstFrame0, FetchYuv0 and the display timing. A grep of the file for `blit`, `store`, `rop`, `fetchrot`, `fetchdecode` finds only macro names (`DPU_FB_...`, `DT_INST_PROP`) | `ZEPH` `drivers/display/display_socionext_dpu.c:256-327` | src |
| What it touches of unit 9 | Indirectly only: `DPU_Init` ORs the Store9 domain mask (`display_socionext_dpu.c:256`; `MCUX` `fsl_dpu.c:1082`/`1089`) and `DPU_PreparePathConfig` clears the source of Rop9, BlitBlend9, Store9 and FetchRot9 (`display_socionext_dpu.c:257`; `MCUX` `fsl_dpu.c:1139-1161`) | as listed | src |
| Interrupt | One interrupt, `interrupts = <215 0>`, wired directly with `IRQ_CONNECT`; the ISR reads group 0 and only reacts to `kDPU_Group0ExtDst0ShadowLoadInterrupt`. No Store9 or COMCTRL handling. (How the display IRQSTEER fits is in [imx95-m7-dpu-irq.md](imx95-m7-dpu-irq.md)) | `ZEPH` `dts/arm/nxp/imx/nxp_imx95_m7.dtsi:1054-1061`; `display_socionext_dpu.c:196-206`, `344-353` | src |
| DT node | `socionext,dpu` at `0x4b400000`, size `0x1000`, `status = "disabled"`; the node has no clock, power-domain or blit property | `ZEPH` `nxp_imx95_m7.dtsi:1054-1061` | src |
| Display API | The driver is a `display_driver_api` with `write`, `get_capabilities`, `get_framebuffer` (see [imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md)). The Zephyr display API has no blit or compose call, so even a working unit-9 path would be a driver-private extension | `ZEPH` `display_socionext_dpu.c:335-338` (ops struct) | src (conclusion about the API: inf) |

## 4. What an M7 would need, and whether it can have it

| Need | Status | Tag |
| --- | --- | --- |
| The DPU to be reachable from the M7's SM logical machine: power domain `DISPLAY` (SCMI power domain 13), the `axi`, `apb`, `ocram` clocks, TRDC access to the DPU window | `SM` records that the display resources, `PD_DISPLAY` and the display bus clocks belong to the Linux side (AP-NS) in the Verdin configuration as far as it could be read, and that the M7 has none of the display rights; the same record's verdict is that M7 display scanout is blocked by SM resource assignment. Unit 9 sits in the same 4 MiB window and the same power domain as the display units, so it is blocked the same way | read from source ([imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) section 4 and 5); that blit has no separate assignment: inferred from the single DT window and power domain (3.2) |
| An interrupt route | Store9 and the COMCTRL software interrupts are DPU interrupts routed through the display-mix IRQSTEER. The SM record has no entry for that IRQSTEER for the M7 (only `IRQSTEER_M7`). MCUX sets an M7 route for blit through channel 1 | read from source (`SM`; 3.3); route usable on this board: inferred as **not available** |
| Coexistence with Linux's blit user | The Linux driver owns the unit-9 registers (static config in `dpu95_be_init_units`, a global mutex, runtime-PM re-init on resume). A second owner writing the same `PIXENGCFG_*9_DYNAMIC` and `STORE9_*` registers would corrupt either side. There is no arbitration in the hardware or the kernel that the sources show | read from source (3.1); conclusion: inferred |
| Driver code | New code in the Zephyr driver or a separate module: source selection and Store setup exist in `MCUX`, but BlitBlend blend functions, formats beyond five, a Store interrupt handler and any API are not there | read from source (3.3, 3.4) |
| A destination buffer the DPU can write | Store9 takes a 32-bit address (3.3). The destination must be in memory the DPU and the M7's TRDC domain both reach, with the M7's cache maintained around the write (the M7 sees a Store9 write only after cache invalidation). The exact carve-out and TRDC rule are not read here | `MCUX`: read from source; cache and TRDC rules: inferred |

## 5. Verdict for the precomposition fallback

- **Hardware exists** (read from source). Unit 9 can fetch, scale, blend one
  secondary layer onto a primary and store the result to memory. Per the
  `MCUX` source-selection comments the BlitBlend takes one primary and one
  secondary input, so composing N layers needs N-1 passes through memory
  (inferred; a pass count was not checked against the reference manual, which
  this repository does not hold).
- **Linux can use it today** through the DRM render node, but with raw command
  lists. The engine's Linux backend does not (and this document does not say
  it should): the evidence here is only that the path exists in the NXP tree.
- **Zephyr cannot use it today**: no upstream driver code for it (read from
  source).
- **The M7 cannot use it on this board without Linux or SM changes**:
  inferred from the ownership verdict in [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md).
  If the M7 were given the DPU (the reduced-scope alternatives are in
  [imx95-m7-reduced-scope.md](imx95-m7-reduced-scope.md)), the blit engine
  would come with it and would need the driver work in section 4.
- Until then the overlay plan's precomposition fallback for the M7 is a
  software blend by the M7 into its own scanout buffer (inferred). Nothing
  here has been measured, and no speed or bandwidth claim is made.

## 6. Limits of this reading

- **Line numbers.** `MCUX` and `ZEPH` citations are file:line from a local
  checkout. The `NXP` kernel files could only be fetched as raw text through
  a web fetch tool; line numbers could not be obtained from it, and a git
  clone of the kernel was not possible in this session (network git was not
  permitted). `NXP` citations therefore name the file and the function or
  symbol; the quoted constants (offsets, sizes, IDs) come from that text. A
  reader with a clone can add line numbers with
  `git show 5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc:<path> | nl -ba`.
- **`imx95.dtsi`.** The page was truncated and the DPU node was relayed as a
  summary with relative line numbers, so section 3.2's dtsi facts (register
  window size, clock names, power domain, parent interrupt controller) are
  not verbatim reads. They should be re-read from a clone before being relied
  on.
- **Toradex kernel.** Not read at its own pin (section 2).
- **Register contents.** No register map from the reference manual was
  available, so the formats unit 9 accepts, the reset state of BlitBlend and
  the pass limits are not established beyond what the three code bases show.
- **Not done.** No board access, no code, no existing doc changed.
