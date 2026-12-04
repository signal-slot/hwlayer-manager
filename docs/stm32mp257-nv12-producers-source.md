# STM32MP257: which blocks produce NV12 for LTDC plane 42, read from source

Date of reading: 2026-11-28. **Nothing here is a board measurement.** No board was touched. Every row is tagged **read from source** (stated by the code or a public page) or **inferred** (a conclusion drawn from it). Plane 42 is the overlay with YUV 4:2:0 in [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc). What LTDC does with a YUV buffer (formats, `COLOR_ENCODING`, `COLOR_RANGE`, coefficients) is in [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md) and is not repeated here. This note covers the other side: who writes the buffer.

## What was read, and how good it is

| Item | Value | Tag |
| --- | --- | --- |
| ST tree | `STMicroelectronics/linux`, branch `v6.6-stm32mp`, commit `548f960c059bc4b9165cb69895fd67551f6061ca` (the commit the LTDC notes pin) | read from source |
| Mainline | `torvalds/linux`, tag `v6.17` | read from source |
| How | Pages `https://github.com/STMicroelectronics/linux/blob/548f960c059bc4b9165cb69895fd67551f6061ca/...?plain=1` and the same for `torvalds/linux` at `v6.17`, fetched on 2026-11-28 (the `raw.githubusercontent.com` host answered HTTP 429). | read from source |
| Line numbers | **None given.** The fetch tool did not give reliable line numbers, so rows name `file:function` only. Re-check with `grep -n` on the file. | read from source |
| Gaps | The tail of `dcmipp-pixelcap.c` (from `dcmipp_pixelcap_link_validate` on, including the vb2 queue set-up) was cut off by the fetch. The ST `V4L2_video_codec_overview` page was read only in part. The `STM32MP2_V4L2_camera_overview` wiki page was not fetched. Values of `MB_DIM` and `FMT_4K_*` (in `hantro_hw.h`) and the body of `v4l2_fill_pixfmt_mp()` (V4L2 core) were not read. | read from source |
| Board kernel | That the board kernel (6.6.129) matches the branch tip for these drivers is **inferred** (same assumption as [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md)). | inferred |

## Producers at a glance

| Block | Can write NV12? | Where | Tag |
| --- | --- | --- | --- |
| DCMIPP main pipe (pipe 1) | **Yes** (NV12, NV21, NV16, NV61, YUV420, YVU420, packed YUV, RGB) in the ST tree | `drivers/media/platform/st/stm32/stm32-dcmipp/dcmipp-pixelcap.c`: `dcmipp_pixelcap_pix_map_list` | read from source |
| DCMIPP aux pipe (pipe 2) | **No**, packed formats only (RGB565, YUYV family, GREY, RGB24/BGR24, ARGB32 family) | `dcmipp-pixelcap.c`: `dcmipp_pixelcap_try_fmt_vid_cap` (multi-plane on a non-main pipe is replaced by the default format), `dcmipp_pixelcap_enum_fmt_vid_cap` | read from source |
| DCMIPP in mainline 6.17 | **No.** Only the byte-capture pipe exists (packed YUV, RGB565, Y8, Bayer, JPEG); no pixel pipe, no NV12 | `torvalds/linux` `v6.17`, `dcmipp-bytecap.c`: `dcmipp_bytecap_pix_map_list` | read from source |
| VDEC (Verisilicon/Hantro decoder) | **Yes**, NV12 (and NV16) on the capture side; codecs VP8, H.264, JPEG | ST tree `drivers/media/platform/verisilicon/stm32mp25_vpu_hw.c`: `stm32mp25_vdec_fmts[]`, `stm32mp25_vdec_variant` | read from source |
| VENC (Verisilicon/Hantro encoder) | **Consumer, not producer.** It takes NV12M and others as input and writes JPEG/VP8/H.264 | `stm32mp25_vpu_hw.c`: `stm32mp25_venc_fmts[]`, `stm32mp25_venc_variant` | read from source |
| GPU, ISP, software | Not covered here (no source read). The DCMIPP ISP and statistics files exist in the ST tree (`dcmipp-isp.c`, `dcmipp-statcap.c`); their formats were not read. | file names only | read from source |

## DCMIPP main pipe (ST tree)

| Fact | Detail | Tag | Where (commit `548f960c`) |
| --- | --- | --- | --- |
| Pipes | Pipe id 1 = main, pipe id 2 = aux; `dcmipp_name_to_pipe_id` returns 1 if the entity name contains "main", 2 if "aux" | read from source | `dcmipp-pixelcap.c`: `dcmipp_name_to_pipe_id` |
| Format table | `struct dcmipp_pixelcap_pix_map { code, pixelformat, plane_nb, ppcr_fmt, swap_uv }`. Single-plane rows (both pipes): RGB565, YUYV, YVYU, UYVY, VYUY, GREY, RGB24, BGR24, ARGB32, ABGR32, RGBA32, BGRA32. Multi-plane rows (main pipe only): NV12, NV21, NV16, NV61 (`plane_nb` 2), YUV420, YVU420 (`plane_nb` 3). All rows take bus code `YUV8_1X24` or `RGB888_1X24`. | read from source | `dcmipp-pixelcap.c`: `dcmipp_pixelcap_pix_map_list` |
| NV12 packer code | NV12 is `DCMIPP_P1PPCR_FORMAT_NV21` (0x8) with `swap_uv` 0; NV21 is the same code with `swap_uv` 1 (the `SWAPRB` bit, bit 4). The names look reversed against V4L2 (NV12 = Cb first). The code reuses one "swap" bit for chroma order. Whether the bytes come out in NV12 order was **not** checked against the reference manual. | read from source (byte order: inferred) | `dcmipp-pixelcap.c`: `PIXMAP_MBUS_PFMT(YUV8_1X24, NV12, ...)`, `dcmipp_pixelcap_start_streaming` |
| Planes in one buffer | `queue_setup` always sets `*nplanes = 1`, `sizes[0] = sizeimage`: one vb2 plane (one dma-buf) holds Y and UV back to back. `frame_planes()` computes `addrs[1] = addrs[0] + sizes[0]` with `sizes[0] = strides[0] * height`, and `strides[1] = width * bpp[1] / hdiv`. No padding between the planes. | read from source | `dcmipp-pixelcap.c`: `dcmipp_pixelcap_queue_setup`, `frame_planes` |
| Capture type | Single-planar `V4L2_BUF_TYPE_VIDEO_CAPTURE` is what the mainline byte-capture node uses; the pixel-pipe node's `vdev` flags are in the cut-off part of the file. Single vb2 plane per buffer is read (row above); the buffer type is **inferred** the same. | read from source (type for pixelcap: inferred) | `dcmipp-bytecap.c` (6.17) `dcmipp_bytecap_ent_init`; `dcmipp-pixelcap.c` `dcmipp_pixelcap_queue_setup` |
| Pitch and alignment | `hdw_pixel_alignment()` rounds the **width** up to a power of two of pixels so that the pitch is a multiple of 16 bytes: 16 pixels for NV12/NV21/NV16/NV61/YUV420/YVU420/GREY, 8 for RGB565 and the YUYV family, 16 for RGB24/BGR24, 4 for the 32-bit RGB formats. `try_fmt` then calls the generic `v4l2_fill_pixfmt()`, so the luma pitch = aligned width, the chroma pitch for NV12 = aligned width, `sizeimage` = pitch x height x 3/2. No 64-byte alignment, no `ALIGN()` in the file. | read from source | `dcmipp-pixelcap.c`: `hdw_pixel_alignment`, `dcmipp_pixelcap_try_fmt_vid_cap` |
| Buffer address alignment | `buf_prepare` checks `paddrs[0..2]` and `strides[0..1]` against 16 with `WARN_ON(x & 15)` only. Nothing is corrected or rejected. A dma-buf imported with `VB2_DMABUF` that is not 16-byte aligned would warn and be programmed anyway. | read from source | `dcmipp-pixelcap.c`: `dcmipp_pixelcap_buf_prepare` |
| Size limits | Width clamped to `DCMIPP_FRAME_MIN_WIDTH`..`DCMIPP_PIXEL_FRAME_MAX_WIDTH`, height likewise. The numeric values were not read. | read from source (values not read) | `dcmipp-pixelcap.c`: `dcmipp_pixelcap_try_fmt_vid_cap` |
| Address registers | `DCMIPP_PxPPM0AR1`/`PxPPM0PR` (luma address, pitch), `DCMIPP_P1PPM1AR1`/`P1PPM1PR` (chroma address, pitch), `DCMIPP_P1PPM2AR1` (third plane). Only the main pipe has the PPM1 and PPM2 registers. Per-frame updates write the three addresses only; the strides are written once at start. | read from source | `dcmipp-pixelcap.c`: `dcmipp_start_capture`, `dcmipp_pixelcap_set_next_frame_or_stop` |
| Memory type | `buf_prepare` uses `vb2_dma_contig_plane_dma_addr()`: the buffer must be physically contiguous (CMA-like) for the DMA address. The file includes `videobuf2-dma-contig.h`. | read from source | `dcmipp-pixelcap.c`: `dcmipp_pixelcap_buf_prepare` |
| dma-buf export | `.vidioc_expbuf = vb2_ioctl_expbuf` is in the ioctl table, so a capture buffer can be exported as a dma-buf. | read from source | `dcmipp-pixelcap.c`: `dcmipp_pixelcap_ioctl_ops` |
| dma-buf import / `io_modes` | `VB2_MMAP \| VB2_DMABUF` and `vb2_dma_contig_memops` are read for the sibling mainline byte-capture node (6.17). For the ST pixelcap node the `vb2_queue` setup was in the cut-off tail, so `io_modes` is **inferred** to be the same. | read from source (bytecap); inferred (pixelcap) | `dcmipp-bytecap.c` (6.17) `dcmipp_bytecap_ent_init` |
| DMA mask | The mainline byte-capture node calls `dma_set_mask_and_coherent(dev, DMA_BIT_MASK(32))` under the comment "DCMIPP requires 16 bytes aligned buffers". For pixelcap the call was in the cut-off part. | read from source (bytecap); inferred (pixelcap) | `dcmipp-bytecap.c` (6.17) `dcmipp_bytecap_ent_init` |
| Colour space | `fmt_default` has `V4L2_COLORSPACE_REC709`, `ycbcr_enc` default, `quantization` default; `try_fmt` ends with `dcmipp_colorimetry_clamp()` (in `dcmipp-common.c`, not read). So what the sensor/ISP path labels the YUV is a V4L2 field, not a DRM property. | read from source | `dcmipp-pixelcap.c`: `fmt_default`, `dcmipp_pixelcap_try_fmt_vid_cap` |
| Modifiers | None. A V4L2 capture buffer carries no DRM modifier; the layout is linear, as above. | inferred | (absence in the code read) |
| Public description | ST wiki: pipe 1 (main) outputs "888, 565, 422-1, Y8, ARGB and RGBA (coplanar) and 422-2 / 420-2 / 420-3 (multi-planar)"; pipe 2 (ancillary) "(coplanar only)". The page does not use the word "NV12". "420-2" is the semi-planar term. | read from source (public page, not code) | `https://wiki.st.com/stm32mpu/wiki/DCMIPP_internal_peripheral` (no revision id on the page) |

## DCMIPP in mainline 6.17

| Fact | Detail | Tag | Where |
| --- | --- | --- | --- |
| Files | `dcmipp-bytecap.c`, `dcmipp-byteproc.c`, `dcmipp-common.c/.h`, `dcmipp-core.c`, `dcmipp-input.c`; no `pixelproc`, `pixelcap`, `isp`, `statcap` | read from source | `torvalds/linux` tag `v6.17`, `drivers/media/platform/st/stm32/stm32-dcmipp/` |
| Formats | Packed only: RGB565, YUYV/YVYU/UYVY/VYUY (1X16 and 2X8 bus codes), GREY, Bayer 8/10/12/14, JPEG. **No NV12.** | read from source | `dcmipp-bytecap.c`: `dcmipp_bytecap_pix_map_list` |
| Pitch | `v4l_bound_align_image()` with no alignment, then `v4l2_fill_pixfmt()`; JPEG: `bytesperline = width`. | read from source | `dcmipp-bytecap.c`: `dcmipp_bytecap_try_fmt_vid_cap` |
| Consequence | A mainline-only kernel cannot produce NV12 from DCMIPP. Only the ST tree (the board's 6.6.129 kernel, if it matches the tip) has the main pixel pipe. | inferred | the two rows above |

## VDEC (Verisilicon/Hantro) in the ST tree

| Fact | Detail | Tag | Where (commit `548f960c`) |
| --- | --- | --- | --- |
| Variant | The existing Hantro/Verisilicon driver with an STM32MP25 variant: `st,stm32mp25-vdec` (`stm32mp25_vdec_variant`) and `st,stm32mp25-venc`, behind `CONFIG_VIDEO_HANTRO_STM32MP25`. Decoder reuses G1 code (`hantro_g1_vp8_dec_run`, `hantro_g1_h264_dec_run`, `hantro_g1_jpeg_dec_run`, `hantro_g1_reset`, IRQ `hantro_g1_irq`). | read from source | `drivers/media/platform/verisilicon/stm32mp25_vpu_hw.c`; `hantro_drv.c`: `of_hantro_match` |
| API | Stateless V4L2 (`V4L2_PIX_FMT_H264_SLICE`, `V4L2_PIX_FMT_VP8_FRAME`, `supports_requests = true` on the output queue) | read from source | `stm32mp25_vpu_hw.c`: `stm32mp25_vdec_fmts[]`; `hantro_drv.c`: `queue_init` |
| Codecs | VP8, H.264, JPEG. No HEVC and no AV1 for this variant. | read from source | `stm32mp25_vdec_variant.codec` |
| Capture formats | `V4L2_PIX_FMT_NV12` and `V4L2_PIX_FMT_NV16`, `HANTRO_MODE_NONE`. NV12 is the only 4:2:0 output. | read from source | `stm32mp25_vdec_fmts[]` |
| Post-processor | **None** (`postproc_fmts` and `postproc_ops` unset), so no scaling or colour conversion in the decoder. | read from source | `stm32mp25_vdec_variant`; `hantro_postproc.c` |
| Frame size | NV12 capture: `min_width/height = FMT_MIN_*`, max `FMT_4K_WIDTH` x `FMT_4K_HEIGHT`, `step_width = step_height = MB_DIM` (macroblock, 16 in Hantro, **inferred**, the define was not read). Coded H.264 and VP8 input are capped at `FMT_FHD_*`, JPEG at 4K. | read from source (`MB_DIM` value: inferred) | `stm32mp25_vdec_fmts[]` |
| Alignment | The capture size is overwritten from the coded size, then `v4l2_apply_frmsize_constraints()` rounds width and height up to `MB_DIM`. Then `v4l2_fill_pixfmt_mp()` fills pitch and `sizeimage` (core code, not read). Visible region is returned by `vidioc_g_selection` ("visible region of video within the MB aligned frame"). So a 1080p H.264 stream gives a 1920x1088 buffer with a 1920x1080 crop. | read from source (the 1088 example: inferred) | `hantro_v4l2.c`: `hantro_try_fmt`, `vidioc_g_selection` |
| Planes | NV12 (not `NV12M`) on the decoder: one V4L2 plane, one dma-buf. The encoder takes `NV12M` (two planes). For H.264 decode without a post-processor the motion-vector buffer is **appended** to plane 0 (`sizeimage += hantro_h264_mv_size()`). | read from source | `hantro_v4l2.c`: `hantro_try_fmt`; `stm32mp25_venc_fmts[]` |
| Memory type | Both queues: `VB2_MMAP \| VB2_DMABUF`, `vb2_dma_contig_memops`. Decoder capture queue: `DMA_ATTR_ALLOC_SINGLE_PAGES \| DMA_ATTR_NO_KERNEL_MAPPING`. | read from source | `hantro_drv.c`: `queue_init` |
| Chroma offset | `hantro_rounded_luma_size`-style layout: chroma follows luma at `bytesperline * height` (the G2 post-processor code shows that formula; the G1 decoder path was not read). | read from source (G1: inferred) | `hantro_postproc.c` (G2 ops); `hantro_g1_h264_dec_run` not read |
| Modifiers | None for NV12. (Tiled `NV12_4L4` is not in the table.) | read from source | `stm32mp25_vdec_fmts[]` |
| Public description | ST wiki: the decoder gives "Y/UV 4:2:0" NV12; decoded NV16 is not supported by the display and graphic subsystem. Pipeline fragments end in `waylandsink`. The wiki gives no `kmssink` pipeline and does not say "dmabuf" or "zero-copy". | read from source (public page, partly via summary: less reliable) | `https://wiki.st.com/stm32mpu/wiki/V4L2_video_codec_overview` |

## Can the buffers go zero-copy into plane 42?

The LTDC side (`ycbcr_input`, NV12 handling in `ltdc_set_ycbcr_config`, 16-bit-aligned layer pitch handling) is in the earlier notes. The rows below are conclusions from both sides and are all **inferred**.

| Question | Answer | Tag | Basis |
| --- | --- | --- | --- |
| Is the format accepted by plane 42? | Yes for NV12 (also NV21, YU12, YV12 for the three-plane DCMIPP formats). NV16 and NV61 are **not** in plane 42's recorded format list, so a VDEC NV16 stream or a DCMIPP NV16/NV61 capture cannot be scanned out directly. | inferred | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (plane 42 formats, read 2026-11-28) against the tables above |
| Is the memory importable by DRM? | Both producers use contiguous (`vb2_dma_contig`) memory and can export a dma-buf (`expbuf`, `VB2_DMABUF`). A CMA-backed dma-buf is what a GEM CMA driver such as LTDC expects. Whether the producer's dma-buf can be imported by the LTDC driver depends on its `prime` import path and the shared DMA mask, **not read** here. | inferred | `vb2_dma_contig_memops` rows above |
| Layout match | The one-buffer layout (luma, then chroma at `pitch x height`, no padding) is what a `drm_framebuffer` with `offsets[1] = pitch * height` describes. A userspace importer has to pass the exported dma-buf twice (or once) with `offsets[1]` equal to the luma size, using the V4L2 pitch as the DRM pitch. | inferred | `frame_planes`, `hantro_try_fmt` rows |
| Pitch limit | DCMIPP main-pipe pitch is a multiple of 16 bytes. Whether LTDC accepts every such pitch was not read; see [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md) for what LTDC does with the format and the open plane-check note if present. | inferred | alignment rows above |
| VDEC height | A 1080-line stream gives a buffer 1088 lines high. Plane 42's source rectangle must use the crop (`vidioc_g_selection`), or the picture shows 8 extra lines. | inferred | `hantro_v4l2.c` rows above |
| Colour encoding | DCMIPP labels its output with a V4L2 colorspace (default Rec. 709); VDEC passes the stream's colour description into V4L2 fields. LTDC plane 42 defaults to **BT.601 limited**. So an importer must set `COLOR_ENCODING` and `COLOR_RANGE` per source or the picture will have shifted colours (BT.601 versus BT.709 coefficients differ by several levels). | inferred | `fmt_default` and the defaults in [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md) |
| Modifiers | Both producers are linear and report no modifier; the DRM side uses `DRM_FORMAT_MOD_LINEAR` (or no modifier). | inferred | modifier rows above |
| Mainline-only kernel | No NV12 from DCMIPP. VDEC upstream status in mainline was not read. | inferred | DCMIPP 6.17 table |
| Verdict | **Plausible zero-copy path, unverified:** VDEC NV12 (frame-size aligned to MB) and DCMIPP main-pipe NV12 (pitch aligned to 16 bytes) as CMA dma-bufs into plane 42. It needs a userspace that sets the pitch, offsets, crop and colour properties from the producer. Neither path has run on the board. | inferred | all rows above |

## For the hwlayer-manager side

| Point | Detail | Tag |
| --- | --- | --- |
| Test input | A V4L2 NV12 producer is not needed for session C. The session C runbook feeds NV12 from the harness with software-written buffers; the producers above only matter for a real application. | inferred |
| What to read next | The DRM prime import path of `ltdc.c`/GEM CMA in the ST tree, the LTDC pitch and clipping checks, and the ST `STM32MP2_V4L2_camera_overview` page. None was read for this note. | inferred |

## Open items (not read)

- Body of `dcmipp-pixelcap.c` after `dcmipp_pixelcap_link_validate` (vb2 queue `io_modes`, `mem_ops`, DMA mask).
- `hantro_hw.h` values `MB_DIM`, `FMT_MIN_*`, `FMT_4K_*`; V4L2 core `v4l2_fill_pixfmt_mp()`; G1 decoder chroma offset code.
- DCMIPP ISP and statistics capture formats; the reference-manual wording for the pixel packer NV12/NV21 code.
- Whether the ST `V4L2_video_codec_overview` page has a `kmssink` or dma-buf statement past offset 279832.
