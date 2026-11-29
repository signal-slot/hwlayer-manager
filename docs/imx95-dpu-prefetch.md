# i.MX95 DPU: prefetch, resolve and tiling engines in front of the fetch units?

Source reading, 2026-11-29. **Nothing here is observed on a board and no
board was touched.** Every finding is tagged *read from source* or *inferred*.
Nothing is taken from an i.MX8 part: the NXP kernel tree also holds an older
`drivers/gpu/drm/imx/dpu` driver, and it is not used as evidence. The question
comes from the i.MX8QM display path, where a prefetch/resolve pair (DPR and
PRG) sits between memory and the fetch units. This document asks only whether
the i.MX95 sources show a block of that kind. It does not assume the answer
from i.MX8.

## 1. Answer

| Question | Answer | Tag |
|---|---|---|
| Is there a prefetch, resolve or tiling block (DPR/PRG-like) in front of the i.MX95 DPU fetch units that the Linux or the Zephyr driver programs? | **No such block appears in any source read.** The DPU is one device node with one register window; the fetch units read the framebuffer from a plain base address, stride and bits per pixel. | read from source |
| Does Linux hold or configure such a block on the display path? | No. The i.MX95 device tree has no node for one, the DPU node lists no companion device, and the driver has no code for one. | read from source |
| Must the M7 configure or bypass one? | Not according to the sources: Zephyr's driver reaches scanout with fetch-unit registers only. Neither driver has a bypass step. | read from source |
| Does the DPU consume tiled or compressed framebuffers? | Linux accepts only the linear modifier. Neither driver has a tile, AFBC or compression path. | read from source |
| Is absence proved for the silicon? | No. The sources show what the drivers use, not what the chip contains; the reference manual was not read. A block that is always on and has no driver would not show up in either driver. | inferred |

For an M7 scanout this means: framebuffer address, stride and format go to the
fetch unit, within the alignment rules of section 4, and no second block is
programmed first.

## 2. Pins

| Source | Pin | Files read |
|---|---|---|
| NXP linux-imx, https://github.com/nxp-imx/linux-imx | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (the pin of [imx95-source-pins.md](imx95-source-pins.md)) | `arch/arm64/boot/dts/freescale/imx95.dtsi`, `arch/arm64/boot/dts/freescale/imx95*.dts*` (searched), `drivers/gpu/drm/imx/dpu95/*` (file list, `dpu95-core.c`, `dpu95-fetchunit.c`, `dpu95-plane.c`, `dpu95-blit*.{c,h}`) |
| Upstream Zephyr, https://github.com/zephyrproject-rtos/zephyr | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` (the checkout's HEAD) | `drivers/display/display_socionext_dpu.c`, `dts/arm/nxp/imx/nxp_imx95_m7.dtsi` |
| Zephyr module `hal_nxp`, https://github.com/zephyrproject-rtos/hal_nxp | commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` (the module checkout's HEAD, equal to the `west.yml` revision of `v4.5.0`) | `mcux/mcux-sdk-ng/drivers/dpu_1/fsl_dpu.{h,c}`, `mcux/mcux-sdk-ng/devices/i.MX/i.MX95/periph/PERI_DISPLAY_SEERIS.h` |
| NXP imx-sm configuration of the Verdin | the `verdin-imx95.cfg` as read by [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md); its pin is in [imx95-source-pins.md](imx95-source-pins.md) | resource list, lines 596-632, 791, 794 |

The local imx-sm checkout of the 2025q3 pin held no `configs/` directory, so
the System Manager side uses the Verdin file that the SM-config document
already read, and the same file was re-read here for the resource names. This
is a limit of the read, not a finding.

## 3. Evidence

### 3.1 Linux device tree (read from source)

- `imx95.dtsi` has one display-controller node,
  `dpu: display-controller@4b400000`, `compatible = "nxp,imx95-dpu"`, one
  `reg` of `0x4b400000` size `0x400000`, six clocks (`pix`, `apb`, `axi`,
  `ocram`, `ldb`, `ldb_vco`) and the single power domain `IMX95_PD_DISPLAY`
  (SCMI domain 13). Its two ports lead to the pixel interleaver nodes.
- Searching the `imx95*.dts*` files for `dpr`, `prg` and `prefetch` finds only
  the PCIe/ENETC comments "prefetchable memory" in `imx95.dtsi` and
  `imx95-19x19-evk-netc-rpmsg.dts`. None concerns display.

### 3.2 Linux driver (read from source)

- The `dpu95` directory holds: constframe, domainblend, dither, extdst,
  fetcheco, fetchlayer, fetchunit, fetchyuv, framegen, hscaler, layerblend,
  vscaler, blit, plane, crtc, kms, core, drv. No prefetch, resolve, tiler or
  decompressor unit.
- `dpu95-core.c` instantiates the units through its `.init` table (`cf`, `db`,
  `dt`, `ed`, `fe`, `fg`, `fl`, `fy`, `hs`, `lb`, `vs`). It maps the DPU window
  plus offsets for the interrupt registers and reaches `dispmix_csr` for QoS
  settings.
- `dpu95-fetchunit.c` programs a fetch unit with `BASEADDRESS`,
  `BASEADDRESSMSB`, `SOURCEBUFFERATTRIBUTES` (bits per pixel, stride) and
  `LAYERPROPERTY`, plus burst-buffer fields in `BURSTBUFFERMANAGEMENT` (line
  mode, buffer count, burst length, combiner timeout and line flush). That
  burst buffer is part of the fetch unit's own register block, not a separate
  device. The buffer's DMA address is written straight into the unit.
- `dpu95-plane.c`: `format_mod_supported` returns true only for
  `DRM_FORMAT_MOD_LINEAR`; there is no other modifier, tile or compression
  case.
- The Linux `dpu95` directory has no match for `prefetch`, `PWStart` or `dpr`.

### 3.3 Zephyr v4.5.0 and its HAL (read from source)

- `nxp_imx95_m7.dtsi`: `dpu: dpu@4b400000`, `compatible = "socionext,dpu"`,
  `reg = <0x4b400000 0x1000>`, one interrupt, `status = "disabled"`. `mipi_dsi`
  references it with `nxp,dc`. The dtsi has no other display-path node.
- `display_socionext_dpu.c` brings up scanout with `DPU_Init`,
  `DPU_PreparePathConfig`, pipeline `ExtDst0`, `LayerBlend1` (const frame 0
  plus `FetchYuv0`), `DomainBlend0`, then the fetch unit's source buffer:
  `bitsPerPixel`, `pixelFormat`, `strideBytes`, `bufferWidth/Height` and
  `baseAddr`. It configures nothing in front of the fetch unit and has no
  bypass call.
- `fsl_dpu.h` comments `DPU_FETCH_UNIT_BURST_SIZE` (`8 * DPU_FETCH_UNIT_BURST_LENGTH`,
  128 bytes with the default 16): "If prefetch is used, the frame buffer stride
  and base address should be aligned to the burst size." In `fsl_dpu.c` the
  only buffering registers are the fetch units' `BURSTBUFFER*` fields, and the
  HAL has no API for a separate block. That the comment means the fetch unit's
  burst buffering is **inferred**; the comment does not say which prefetch it
  means.
- `PERI_DISPLAY_SEERIS.h` (the i.MX95 display register map) names
  `CMDSEQ_PREFETCHWINDOWSTART/END` (and `MSB`), offsets `0x101A0` to `0x101AC`.
  By name this is a window of the command sequencer, which fetches DPU command
  words, not pixels. That scope is **inferred** from the register name.
  Neither Linux nor Zephyr writes these registers (read from source, search
  for the names in both driver trees).

### 3.4 System Manager (read from source)

The Verdin SM configuration lists the display resources `DC`, `DC0`, `DC1`,
`DC_2DBLIT`, `DC_BLITINT`, `DC_CMDSEQ`, `DC_DISPENG`, `DC_DISPENG_INT`,
`DC_FL0`, `DC_FL1`, `DC_INT_CTL`, `DC_PIXENGINE`, `DC_XPC`, `DC_YUV0` to
`DC_YUV3`, plus `BLK_CTRL_DISPLAYMIX`, `LVDS` and `MIPI_DSI`. No resource is
named prefetch, resolve, DPR, PRG or tiling, so the SM has no separate
permission object for such a block (read from source). Who owns the
sub-blocks (the AP non-secure side, that is Linux) is in
[imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) and is not repeated.

## 4. What an M7 scanout must do (inferred from the above)

- Program only the DPU fetch path as the Zephyr driver does. No prefetch or
  resolve step comes before it. (inferred)
- Use a linear buffer: no tiled or compressed source exists in either driver.
  (read from source for the drivers, inferred for the silicon)
- Respect the fetch-unit alignment Linux checks in `dpu95-plane.c`: for 32 bpp
  a 4-byte base address and pitch, for 16 bpp a 2-byte pitch and an 8-byte
  base address, and a pitch below `DPU95_PLANE_MAX_PITCH`. Zephyr's driver
  rounds its stride up itself. Aligning base and stride to 128 bytes also meets
  the HAL comment in section 3.3 at little cost (inferred; no source read
  requires it).

## 5. Open points

- The i.MX95 reference manual (display chapter) was not read. It would settle
  whether any prefetch block exists in silicon. Until then the last row of
  section 1 stays inferred.
- This document makes no hardware claim. A board check would be a read-only
  DPU register read from the M7 (the probe app under `tests/board/`).
