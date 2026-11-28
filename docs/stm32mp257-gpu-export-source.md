# STM32MP257 GPU (GCNano, galcore): dma-buf export formats and modifiers, read from one pinned source

Date of reading: 2026-11-29. **No hardware claim.** Nothing here is a board measurement, and no board was touched. Every row is tagged **read from source** (stated by the code read) or **inferred** (a conclusion drawn from it, or from a part of the source that was only read as a summary). This is the producer-side counterpart of the LTDC modifier note (`stm32mp257-ltdc-modifier-source.md`, written by another item and not edited or relied on here). All of it is portability evidence for SoW §5.4 and §10 and never counts toward M1, M2 or M3.

## 1. Which stack, and the one pinned source

| Item | Value | Tag |
| --- | --- | --- |
| Stack picked | ST's **galcore** (Vivante GCNano kernel driver `gcnano-driver-stm32mp`, plus the closed GCNano userland). Reason: ST's public repository `gcnano-binaries` ships exactly this pair for `stm32mp2` (a `gcnano-userland-multi-stm32mp2-...bin` next to the driver source), and has a platform file `gc_hal_kernel_platform_mp2.c`. Mainline etnaviv plus Mesa was **not** read and nothing below says anything about it. Whether a given ST image uses galcore, not etnaviv, was not checked against an image | read from source (repository layout); inferred (that this is what ST documents and ships for the MP25) |
| Pinned source | `STMicroelectronics/gcnano-binaries`, branch/tag `gcnano-6.4.21-binaries`, commit `c981b5605ac964e0700ca84eb379407f92f8ce6d` (the branch tip and `HEAD` on 2026-11-29). Tree: https://github.com/STMicroelectronics/gcnano-binaries/tree/c981b5605ac964e0700ca84eb379407f92f8ce6d/gcnano-driver-stm32mp . Raw base used for every file: https://raw.githubusercontent.com/STMicroelectronics/gcnano-binaries/c981b5605ac964e0700ca84eb379407f92f8ce6d/gcnano-driver-stm32mp/ | read from source |
| How it was read | First through a web-fetch helper (a `git clone` was refused at that time); later a shallow checkout of the same commit was made and used for the recheck rows marked with line numbers. The helper returns the first ~40 kB of a file verbatim and a model-made summary of the rest, and gives approximate line numbers only. So below, file names and symbol names are the anchors, no line numbers are claimed, and rows that rest on a summarised tail are tagged **inferred** | read from source (method) |
| Files read | `hal/os/linux/kernel/gc_hal_kernel_drm.c`, `gc_hal_kernel_drm_v2.c`, `gc_hal_kernel_bo.c`, `gc_hal_kernel_ttm.c`, `allocator/default/gc_hal_kernel_allocator_dmabuf.c`, `allocator/st/gc_hal_kernel_allocator_array.h`, `hal/kernel/inc/gc_hal_drm.h`, `hal/kernel/inc/gc_hal_enum.h`, and the top-level `config` and `Kbuild`. The pinned tree also holds the userland only as two prebuilt `.bin` archives (`stm32mp1`, `stm32mp2`); those are not source and were not opened | read from source |

## 2. Rows asked for

### 2.1 Is linear the only modifier the display side can take?

| Fact | Where | Tag |
| --- | --- | --- |
| The galcore DRM code has **no DRM format modifier at all**: no `DRM_FORMAT_MOD_*`, no `modifier` field, no `drm_fourcc.h` pixel-format list, no plane, CRTC or KMS code in the files read. The driver is render-only | `gc_hal_kernel_drm.c`, `gc_hal_kernel_drm_v2.c` | read from source |
| The `drm_driver` is named `"vivante"` with `driver_features = DRIVER_GEM \| DRIVER_RENDER` (and `DRIVER_PRIME` before kernel 5.4); never `DRIVER_MODESET`. So galcore exports through a render node, and scanout is a different driver's job (LTDC) | `viv_drm_driver` in `gc_hal_kernel_drm.c` and `gc_hal_kernel_drm_v2.c` | read from source |
| So the kernel side of galcore cannot say "linear" or any other modifier. Which modifier a buffer carries on the wire (EGL/GBM `DRM_FORMAT_MOD_*`, or none) is decided by the closed userland, which was not read | | inferred |
| Whether linear is the **only** modifier LTDC can take is a display-side question: not answered here (see the LTDC modifier note of the other item) | | Not reached (display side) |

### 2.2 Tiled and super-tiled layouts

| Fact | Where | Tag |
| --- | --- | --- |
| The GPU has tiling modes: `gceTILING` has `gcvLINEAR = 0x1`, `gcvTILED = 0x2` (comment: 4x4), `gcvSUPERTILED = 0x4` (comment: 64x64), `gcvMINORTILED = 0x8` (comment: 2x2), plus layout flags `SPLIT_BUFFER 0x10`, `X_MAJOR 0x20`, `Y_MAJOR 0x40`, `SWAP 0x80`, and combinations such as `gcvMULTI_TILED`, `gcvYMAJOR_SUPERTILED`, `gcvTILED_8X4`, `gcvTILED_8X8`, `gcvSUPERTILED_128B`, `gcvSUPERTILED_256B` | `hal/kernel/inc/gc_hal_enum.h` | read from source |
| The DRM UAPI mirrors the low byte as `DRM_VIV_GEM_TILING_LINEAR 0x01`, `TILED 0x02`, `SUPERTILED 0x04`, `MINORTILED 0x08` and `SPLIT 0x10`, `X_MAJOR 0x20`, `Y_MAJOR 0x40`, `SWAP 0x80`; and tile-status modes `TS_NONE/DISABLED/NORMAL/COMPRESSED` | `hal/kernel/inc/gc_hal_drm.h` | read from source |
| Tiling is **not a modifier**. `viv_ioctl_gem_set_tiling` / `get_tiling` store `tiling_mode`, `ts_mode`, `ts_cache_mode` and `clear_value` as opaque metadata on the video-memory node (`nodeObj->tilingMode` and the like). The exporter never reads them; the dma-buf carries no layout information. A consumer of the fd learns the layout only from userspace conventions | `viv_ioctl_gem_set_tiling`, `viv_ioctl_gem_get_tiling` in `gc_hal_kernel_drm.c` (verbatim) and `gc_hal_kernel_drm_v2.c` (the TTM variant; summarised tail) | read from source (non-TTM file); inferred (TTM file) |
| Compression: `gceOPTION` has `gcvOPTION_COMPRESSION_DEC400`, and `gceTILING`/tile-status enums list DEC400 and TPC compressed modes; `viv_ioctl_gem_attach_aux` fills a tile-status buffer depending on `gcvFEATURE_COMPRESSION_DEC400`. Whether the GCNano on the MP25 has DEC400, and whether it is used for a buffer shared with LTDC, is not shown | `gc_hal_enum.h`; `gc_hal_kernel_drm_v2.c` (summarised) | read from source (enum names); inferred (use) |
| `gcvOPTION_PREFER_TILED_DISPLAY_BUFFER` exists in `gceOPTION`: the GPU stack has a switch for tiled display buffers. Its default and who sets it were not read | `gc_hal_enum.h` | read from source (existence); Not reached (default) |
| Whether the MP25 GPU can **render** to a tiled layout that the LTDC scans out: LTDC has no detile path in the sources read here, so a tiled buffer would need a copy or a detile pass. This is a conclusion from "no modifier in galcore" plus the other item's LTDC note, not a statement of this source | | inferred |

### 2.3 How the allocator is chosen (GBM or dumb)

| Fact | Where | Tag |
| --- | --- | --- |
| Allocation through galcore's own DRM render node: `DRM_VIV_GEM_CREATE` (`viv_ioctl_gem_create`, `DRM_AUTH \| DRM_RENDER_ALLOW`) issues `gcvHAL_ALLOCATE_LINEAR_VIDEO_MEMORY`, size rounded, alignment 256, `type = gcvVIDMEM_TYPE_GENERIC`, pool `gcvPOOL_DEFAULT`, and every buffer gets `gcvALLOC_FLAG_DMABUF_EXPORTABLE` | `gc_hal_kernel_drm.c` | read from source |
| Flags from userspace: `DRM_VIV_GEM_CONTIGUOUS (1<<0)`, `CACHED (1<<1)`, `SECURE (1<<2)`, `CMA_LIMIT (1<<3)` map to `gcvALLOC_FLAG_CONTIGUOUS`, `CACHEABLE`, `SECURITY` | `gc_hal_drm.h`, `gc_hal_kernel_drm.c` | read from source |
| There is **no dumb-buffer path** in the files read (no `dumb_create`, `dumb_map_offset`, `dumb_destroy` in `viv_drm_driver`), and the fops have no `.mmap`: CPU mapping goes through the lock ioctl or the exported fd | `viv_drm_driver`, `viv_drm_fops` in `gc_hal_kernel_drm.c` | read from source |
| So "GBM or dumb" is not decided in the kernel driver. Dumb buffers would come from the LTDC DRM node (a different driver, not read), and GBM or EGL surface allocation sits in the closed userland, which then calls this ioctl or an internal HAL path. Which one the ST Weston / userland picks on the MP25 is not shown by this source | | inferred |
| The DRM part of galcore is **off by default** in the shipped build config: `VIVANTE_ENABLE_DRM ?= 0` and `VIVANTE_ENABLE_TTM ?= 0` in `config`; `Kbuild` compiles the DRM objects only under `CONFIG_DRM` and passes `-DgcdENABLE_DRM=$(VIVANTE_ENABLE_DRM)`. Whether ST's Yocto recipe overrides these for the MP25 was not read | `config`, `Kbuild` | read from source (defaults); Not reached (ST recipe) |
| Two variants exist: the plain GEM one (`gc_hal_kernel_drm.c`, `#if !gcdENABLE_TTM`) and a TTM one (`gc_hal_kernel_drm_v2.c`, `gc_hal_kernel_bo.c`, `gc_hal_kernel_ttm.c`, `#if gcdENABLE_TTM`). With TTM, buffers are always `DMABUF_EXPORTABLE \| CONTIGUOUS` and sit in the external VRAM pool with uncached or write-combined placement | `gc_hal_kernel_ttm.c` (`viv_visible_manager_new`, `viv_ttm_init_mem_type`) | read from source |

### 2.4 Export path and what forces a copy before scanout

| Fact | Where | Tag |
| --- | --- | --- |
| Export: the GEM object's `.export` is `viv_gem_prime_export`, which calls `gckVIDMEM_NODE_Export(...)` to make the dma-buf. So the exporter is galcore's own allocator code, not the DRM CMA or shmem GEM helper. `prime_handle_to_fd` is the core `drm_gem_prime_handle_to_fd` | `gc_hal_kernel_drm.c`, `gc_hal_kernel_drm_v2.c` | read from source |
| After the first pass, a local checkout of the pinned commit was made and `gc_hal_kernel_video_memory.c` read. `gckVIDMEM_NODE_Export` (`:4488`) builds the dma-buf with `dma_buf_export` (`:4541`) using `_dmabuf_ops` (`:4464`): `map_dma_buf`, `unmap_dma_buf`, `mmap`, `release` (plus `kmap` variants for old kernels). It refuses a node whose size is not PAGE_SIZE aligned (`:4518-4520`). `_dmabuf_map` (`:4273`) gets the sg-table from the allocator (`gckOS_MemoryGetSGT`, `:4313`) and calls `dma_map_sg_attrs`; for the VIDMEM-pool case it passes `DMA_ATTR_SKIP_CPU_SYNC` (`:4301`), i.e. no CPU cache sync on map. The sg-table's segment count therefore depends on the allocator behind the node, which was not traced | read from source (`:4273-4578`); Not reached (allocator behind the node) |
| A recheck of the checkout confirmed, by `grep` over the whole `gcnano-driver-stm32mp/hal` tree: no `DRM_FORMAT_MOD`, no `dumb_create`, and the only `dma_buf_ops` is that one; `driver_features` is at `gc_hal_kernel_drm.c:965` and `:967`, `.name = "vivante"` at `:993`, `gcvALLOC_FLAG_DMABUF_EXPORTABLE` at `:303`; the contiguity check of the import path is at `gc_hal_kernel_allocator_dmabuf.c:232-234` | read from source |
| Contiguity is the first copy risk. Without `DRM_VIV_GEM_CONTIGUOUS` (non-TTM variant) the memory may be scatter-gather. The reserved `dma` allocator (CMA) exists and a "CMA first" allocator order exists (`allocatorArray_CMA_First`), but `Kbuild` defaults to the `default/` array, whose order was not confirmed by a verbatim read | `gc_hal_kernel_allocator_array.h` (the `st/` copy, verbatim); `Kbuild` | read from source (arrays); Not reached (which order is active on an ST image) |
| Whether LTDC can scan out a non-contiguous buffer depends on LTDC's IOMMU or CMA constraints, which are display-side and not read here | | Not reached (display side) |
| Cache attributes are the second copy risk: TTM placement uses `TTM_PL_FLAG_UNCACHED`/`WC` for the VRAM and private pools and `CACHED` for the TT pool; the non-TTM path uses `DRM_VIV_GEM_CACHED` per buffer, with explicit clean/invalidate/flush ioctls (`DRM_VIV_GEM_CLEAN_CACHE` and friends). A cacheable exported buffer therefore needs those cache operations to run before the display engine reads it; whether the exporter or ST's userland does so is not shown | `gc_hal_kernel_ttm.c`, `gc_hal_kernel_drm.c`, `gc_hal_drm.h` | read from source (mechanism); inferred (consequence for scanout) |
| Import side (GPU takes a foreign dma-buf, e.g. a camera or decoder buffer): `gc_hal_kernel_allocator_dmabuf.c` attaches it and **requires a single contiguous segment** (`sgt->nents == 1`) when both the GPU MMU (`args.enableMmu == 0`) and an IOMMU are absent; with either present, scatter-gather is accepted. Import is via `gcvHAL_WRAP_USER_MEMORY` with `gcvALLOC_FLAG_DMABUF` | `_DmabufAttach`, `viv_gem_prime_import` | read from source |
| The dmabuf allocator is import-only (it advertises `gcvALLOC_FLAG_DMABUF_EXPORTABLE` in its capability mask but has no export operation) | `DmabufAllocatorOperations` | read from source |
| What forces a copy before scanout, summarised: (a) a tiled or compressed GPU layout, since LTDC has no detile path in the sources this project read and galcore has no modifier to negotiate one; (b) a non-contiguous or non-CMA buffer if LTDC needs contiguous memory; (c) cacheable memory without a cache clean. The first is the only one with a direct source basis here, and even it needs the display-side note | | inferred |
| No fence or sync-file interaction was read in the export path (`gc_hal_kernel_sync.c` exists under `CONFIG_SYNC_FILE`; not opened). Whether the GPU's rendering finishes before LTDC reads is therefore unknown | `Kbuild` | Not reached |

## 3. Not reached

- The closed userland (`gcnano-userland-multi-stm32mp2-6.4.21-20260917.bin`): EGL/GBM/`libdrm` formats and modifier advertising, the GBM backend, `eglCreateImage` with `EGL_LINUX_DMA_BUF_EXT`, `DRM_FORMAT_*` lists. This is where the real answer to "which formats and modifiers can the GPU export" lives; it is **not source** in the pinned tree.
- `gc_hal_kernel_platform_mp2.c` (MP2 platform: reserved memory, clocks, IOMMU use), and the shared `gc_hal_enum_shared.h` (surface type and format enums).
- ST's Yocto recipe and kernel configuration for the MP25 (whether `VIVANTE_ENABLE_DRM`/TTM are on, which allocator array is used).
- Mainline etnaviv and Mesa for GCNano (not picked; nothing recorded).
- GPU feature bits of the MP25's GCNano (DEC400, 128B tile) in `gc_feature_database.h`.
- Line-exact citations for the rest: the first pass gave symbol anchors only; only the rows of 2.4 and the recheck above carry line numbers from a local checkout.
- The display-side half (LTDC modifiers, `IN_FORMATS`, contiguity and pitch limits): other items.

## 4. Result in one paragraph

From the galcore source alone: the GPU driver is a render-only DRM node that exports contiguous-on-request, linear-allocated dma-bufs and has **no way to express a tiling modifier**; tiling is opaque node metadata. So no modifier negotiation with LTDC can happen at the kernel level on the producer side. Everything about formats and modifiers actually offered for scanout is in the closed userland, which this source does not include (**not reached**). No hardware claim is made.
