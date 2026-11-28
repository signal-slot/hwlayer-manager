# STM32MP257 LTDC: framebuffer memory constraints (CMA, IOMMU, pitch, alignment), read from source

Date of reading: 2026-11-29. **Nothing here is a board measurement and no hardware claim is made.** Rows are tagged **read from source** (stated by the code or device tree read) or **inferred** (a conclusion drawn from it). Sibling baselines pin the same tree: [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md), [`stm32mp257-ltdc-transform-source.md`](stm32mp257-ltdc-transform-source.md).

## Pinned source (one only)

| Item | Value | Tag |
| --- | --- | --- |
| Tree | `STMicroelectronics/linux`, branch `v6.6-stm32mp`, commit `548f960c059bc4b9165cb69895fd67551f6061ca` (the commit the other baselines pin). Raw files: `https://raw.githubusercontent.com/STMicroelectronics/linux/548f960c059bc4b9165cb69895fd67551f6061ca/<path>` | read from source |
| Files read | `drivers/gpu/drm/stm/ltdc.c`, `drivers/gpu/drm/stm/drv.c`, `drivers/gpu/drm/stm/ltdc.h`, `arch/arm64/boot/dts/st/stm32mp257f-dk.dts`, `stm32mp257f-dk-resmem.dtsi`, `stm32mp251.dtsi`, `stm32mp255.dtsi`, `stm32mp257.dtsi` (all under `arch/arm64/boot/dts/st/`) | read from source |
| Line numbers | The files were read through a page fetcher that returns text without numbering. `drv.c:N` and `resmem.dtsi:N` numbers below are a hand count, good to about 1 or 2 lines. For `ltdc.c` no numbers are given; rows name the function. Nothing was downloaded to disk, so no line-exact check was made. | read from source |
| Not read | DRM core helpers (`drm_gem_dma_helper.c`, `drm_fb_dma_helper.c`, `drm_gem_framebuffer_helper.c`) were not read at all; what they do is stated from general knowledge and tagged inferred. The board's running kernel (6.6.129 per other baselines) was not compared to this commit. | inferred |

## 1. Allocation and import path

| Fact | Where | Tag |
| --- | --- | --- |
| The driver is a GEM DMA driver: `drv.c` includes `drm_gem_dma_helper.h`, defines `DEFINE_DRM_GEM_DMA_FOPS`, and uses `DRM_GEM_DMA_DRIVER_OPS_WITH_DUMB_CREATE(stm_gem_dma_dumb_create)` | `drv.c:24`, `62`, `73` | read from source |
| `fb_create` is `drm_gem_fb_create` (no driver-specific framebuffer validation) | `drv.c:37` | read from source |
| Plane scan-out address comes only from `drm_fb_dma_get_gem_addr(fb, state, n)` for planes 0, 1, 2, cast to `u32` | `ltdc.c`, `ltdc_plane_update` | read from source |
| No IOMMU: the `ltdc` node in `stm32mp251.dtsi` and the DK `&ltdc` override have no `iommus`; no SMMU node, `memory-region` or `dma-ranges` on `&ltdc`. The tail of `stm32mp251.dtsi` (about 53 000 of 92 000 characters) was seen only as a model-extracted summary, not verbatim, so "no SMMU node in the tail" rests on that summary | `stm32mp251.dtsi`, `stm32mp257f-dk.dts`, `stm32mp255.dtsi` | read from source (partly summarised) |
| DMA masks: `dma_set_coherent_mask(dev, DMA_BIT_MASK(32))` and `dma_set_max_seg_size(dev, DMA_BIT_MASK(32))`; the comment says this is "to make sure we get contiguous & coherent memory". No `dma_set_mask` call | `drv.c:225-234` | read from source |
| `ltdc.c` has no GEM, `dma_set_*` or IOMMU call besides `drm_fb_dma_get_gem_addr`; no `.prepare_fb` in the plane helper funcs | `ltdc.c` | read from source |
| Fbdev emulation: `drm_fbdev_dma_setup(ddev, 16)` | `drv.c:254` | read from source |
| `ltdc.c` includes `of_reserved_mem.h`; the only reserved-memory use is the `rotation-memory` phandle (`of_reserved_mem_lookup`), for the 90-degree rotation buffer, not framebuffers. If absent, `caps.crtc_rotation` is cleared | `ltdc.c`, `ltdc_load` | read from source |
| Consequence: scan-out buffers are physically contiguous GEM DMA objects below 4 GiB, with no IOMMU to remap them | | inferred |
| dma-buf import from another device goes through `drm_gem_fb_create` and the DMA helpers' PRIME import; a buffer is usable only if the importer sees it as one contiguous DMA range (the helper rejects scattered sg tables). Not read in this tree | | inferred |

## 2. Pitch and start-address alignment

| Fact | Where | Tag |
| --- | --- | --- |
| Dumb-buffer create: `min_pitch = DIV_ROUND_UP(width * bpp, 8)`, `args->pitch = roundup(min_pitch, 128)`, `args->height = roundup(args->height, 4)`; comment: "to optimize data transfer, pitch is aligned on 128 bytes, height on 4 bytes" | `drv.c:46-59` | read from source |
| Primary base address register `LTDC_L1CFBAR` is written with the full `u32` address; **no alignment is enforced** on it. With `REFLECT_X` the code adds `cpp * width - 1`; with `REFLECT_Y` it adds `pitch * (height - 1)` | `ltdc.c`, `ltdc_plane_update` | read from source |
| `LTDC_L1CFBLR` = `(pitch << 16) | line_length`, with `line_length = cpp[0] * src_width + (bus_width >> 3) - 1`; `pitch` is `fb->pitches[0]` (or `0x10000 - pitch` for `REFLECT_Y`). The driver does not check the pitch for alignment or range; fields are `LXCFBLR_CFBP = GENMASK(31,16)` (16 bits of pitch) and `LXCFBLR_CFBLL = GENMASK(12,0)` (13 bits of line length) | `ltdc.c`, `ltdc_plane_update` and register masks | read from source |
| `bus_width` comes from `GC2R_BW` as `8 << log2`, so the AXI bus is 32 or 64 bit (`ltdc.h` comment: "bus width (32 or 64 bits)") | `ltdc.c`, `ltdc.h` | read from source |
| `LTDC_L1CFBLNR` takes `drm_rect_height(&src)`; field `LXCFBLNR_CFBLN = GENMASK(10,0)` (11 bits) | `ltdc.c` | read from source |
| NV12 and NV21 (layers where YUV semi-planar is allowed): chroma address `LTDC_L1AFBA0R` from `drm_fb_dma_get_gem_addr(fb, state, 1)`; `LTDC_L1AFBLR` = `(pitches[1] << 16) | (cpp[1] * width / 2 + (bus_width >> 3) - 1)`; `LTDC_L1AFBLNR` = `height / 2`. For YUV420 and YVU420 planes 1 and 2 go to `AFBA0R`/`AFBA1R` (swapped for YVU), and only `pitches[1]` sets the pitch | `ltdc.c`, `ltdc_plane_update` | read from source |
| `atomic_check` checks scaling only: no pitch, alignment or size check | `ltdc.c`, `ltdc_plane_atomic_check` | read from source |
| Dumb buffers from this driver have 128-byte pitch; the hardware needs no such alignment per the code, so 128 is a performance choice by the driver | `drv.c:52-56` | inferred |
| Since the driver does not reject a misaligned pitch or address, a buffer from another allocator that is not 128-aligned would be accepted by `drm_gem_fb_create` and programmed as-is; whether the hardware then scans it correctly is not shown by the source | | inferred |
| Per-layer differences: the code applies the same pitch and address handling to every layer. Only the format list differs (the YUV semi-planar and planar formats are offered only on MP25 layers with `index != 0`, and the primary layer 0 does not offer them) | `ltdc.c`, `ltdc_plane_create` | read from source |

## 3. Size limits

| Fact | Where | Tag |
| --- | --- | --- |
| `STM_MAX_FB_WIDTH` = 2048 and `STM_MAX_FB_HEIGHT` = 2048 ("same as width to handle orientation"); set as `mode_config.max_width` and `max_height`, min 0 | `drv.c:33-34`, `92-95` | read from source |
| So the DRM core rejects any framebuffer wider or taller than 2048 pixels at `ADDFB` time | `drv.c:94-95` | read from source (the core check itself is inferred) |
| Window position registers: horizontal start and stop are 12-bit fields (`LXWHPCR`), vertical 11-bit (`LXWVPCR`) in the 4.x layer register layout; written through masks with no range check seen | `ltdc.c`, register masks | read from source |
| Rotation buffer (90 degrees, CRTC rotation) needs `mode->hdisplay * mode->vdisplay * 2 * 3` bytes of reserved memory, warns otherwise, and the code returns early if `mode->vdisplay > 1366` ("width of the framebuffer must not exceed 1366 pixels"); the line pitch register `LTDC_RBPR` takes `((vdisplay + 9) / 10) * 64` | `ltdc.c`, `ltdc_plane_update` | read from source |
| Largest single buffer the 2048 limit allows: 2048 x 2048 x 4 = 16 MiB at 32 bpp (plus the pitch rounding), far inside the 128 MiB default CMA | `drv.c`, `resmem.dtsi:185-193` | inferred |

## 4. CMA and reserved memory in the DK device tree

All from `stm32mp257f-dk-resmem.dtsi`, included by `stm32mp257f-dk.dts`.

| Fact | Where | Tag |
| --- | --- | --- |
| System RAM node `memory@80000000`: `reg = <0x0 0x80000000 0x1 0x0>`, so 4 GiB from `0x80000000` to `0x17fffffff` | `stm32mp257f-dk.dts:141-144` | read from source |
| Default CMA: node `linux,cma`, `compatible = "shared-dma-pool"`, `reusable`, `alloc-ranges = <0 0x80000000 0 0x80000000>`, `size = <0x0 0x8000000>` (128 MiB), `alignment = <0x0 0x2000>`, `linux,cma-default` | `resmem.dtsi:185-193` | read from source |
| The CMA alloc range is the lower 2 GiB of RAM, `0x80000000` to `0xffffffff`, so CMA lies below 4 GiB and the 32-bit address truncation in `ltdc_plane_update` loses nothing for CMA-backed buffers | `resmem.dtsi:189` | inferred |
| `gpu_reserved@fa800000`: `0xfa800000`, 64 MiB, `no-map`; `&gpu` has `contiguous-area = <&gpu_reserved>` | `resmem.dtsi:170`, `dk.dts` | read from source |
| `ltdc_sec_layer@fe800000`: `0xfe800000`, 8 MiB, `no-map`. `ltdc_sec_rotation@ff000000`: `0xff000000`, 16 MiB, `no-map`. These are the top of the 32-bit window; the source shows the regions, and which RIF-secured layer or rotation function uses them is a firewall matter not read here | `resmem.dtsi:175-180` | read from source |
| `&ltdc` in the DK dts has no `memory-region`, so neither the layer nor the rotation reserved regions are handed to the non-secure driver. Whether `caps.crtc_rotation` is therefore false is not shown, since the driver looks up `rotation-memory`, a property that the nodes read do not set | `stm32mp257f-dk.dts`, `ltdc_load` | read from source (the consequence is inferred) |
| Other `no-map` regions are firmware and remote-processor areas (TF-A, OP-TEE `0x82000000` 32 MiB, CM33 and IPC shared memory); none overlaps the CMA pool by address except as listed above | `resmem.dtsi:20-165` | read from source |
| Neither the CMA nor a framebuffer node is placed by the display driver: `chosen` carries a `simple-framebuffer` node that is `status = "disabled"` | `stm32mp257f-dk.dts` | read from source |
| The size of the free CMA at run time is not given by the device tree (a kernel command line `cma=` could override it) | | inferred |

## Inferred: what the engine's buffer allocation must respect on this SoC

All inferred; none verified on a board.

1. **Allocate scan-out buffers from the DRM device itself** (dumb buffers, or GBM/GPU buffers that the GPU driver exports contiguous), so they are CMA-backed. There is no IOMMU to rescue a scattered buffer, so a buffer that is not physically contiguous cannot be scanned out.
2. **Keep buffers below 4 GiB** and in contiguous memory. The driver truncates addresses to 32 bits; CMA is inside `0x80000000-0xffffffff` on the DK.
3. **Pitch.** Use the pitch the allocator returns (128-byte rounded for dumb buffers). Do not rely on a smaller custom stride. The 16-bit pitch field caps the stride at 65535 bytes, which the 2048-pixel width limit already stays within (2048 x 4 = 8192).
4. **Size.** Width and height at most 2048 each. Larger sources (for example a 4K client surface) must be scaled or cropped by the producer; the engine cannot present them as one framebuffer.
5. **Alignment.** The source imposes no start-address alignment for any layer, but the CMA alignment is 8 KiB (`0x2000`), so page-aligned bases are what the allocator gives. Plane crop offsets are handled by the helper, not by the engine.
6. **NV12.** Both planes must be in one contiguous buffer, and the chroma pitch is its own `pitches[1]`; use offsets and pitches as the allocator reports. Only overlay layers (not layer 0) take NV12 on MP25, per the format gating read.
7. **Budget.** The 128 MiB default CMA is shared with the GPU path and any other contiguous user; a full-size 32 bpp buffer is 16 MiB at the largest, so a triple-buffered 1080p set (about 8 MiB each) is small, while many 2048 x 2048 buffers are not.
8. **Import from the GPU.** The producer side (what the GPU exports) was not read, so whether GPU buffers are accepted here is open: see the modifier read of the same tree if it is merged. Only `DRM_FORMAT_MOD_LINEAR` is advertised by this driver (`ltdc_format_modifiers`), which is read from source, so a tiled GPU buffer is not importable.

## Not reached

- `drm_gem_dma_helper.c`, `drm_fb_dma_helper.c`, `drm_gem_framebuffer_helper.c` of this tree: what `drm_gem_fb_create` checks (pitch against width, minimum size) and the exact PRIME import contiguity rule.
- Line-exact references for `ltdc.c`: the file was read in text slices without numbering.
- The tail of `stm32mp251.dtsi` verbatim (summary only), and `stm32mp253.dtsi`.
- Whether the rotation buffer and the secure layer region are in use on the DK (RIF ownership), and whether `rotation-memory` is set anywhere.
- GPU (GCNano) allocation and export paths.
- Kernel command line `cma=` on the board, and any runtime CMA size (hardware facts, out of scope).
