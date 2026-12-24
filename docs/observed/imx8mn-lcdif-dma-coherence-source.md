# i.MX 8M Nano LCDIF: DMA coherence and CPU access to dumb buffers, read from source

Date: 2026-12-24. **Nothing here is measured. No board, no VM and no running kernel was used.**
This is **portability evidence only**; it is not an M1-M3 result.

Tags: `read from source` (the cited file and line say it), `inferred` (a conclusion drawn
from what was read), `not measured` (only the board can say).

## Tree

| Item | Value |
|---|---|
| Vendor tree | NXP `linux-imx`, tag `lf-6.18.20-2.0.0`, commit `b096ce610e956cc2596006343df8a2a26ed6e019` (shallow, blobless, sparse clone; `git rev-parse HEAD` agrees). The board reports `6.18.20-2.0.0-gb096ce610e95` (`imx8mn-board-facts-2026-12-24.md`) |
| Mainline for comparison | `v6.18` `imx8mn.dtsi` (raw file); the mainline `mxsfb` driver is covered in `imx8mn-mxsfb-mainline-source.md` and is not what the board runs |
| Not read | the board's compiled DTB (a bootloader or overlay could add properties), the kernel config of the board image, `drivers/dma-buf/heaps`, `gpu-viv` |

Paths are relative to the tree root. `dts/` is `arch/arm64/boot/dts/freescale/`. The sparse
checkout held only the `imx8mn*`/`imx8mm*` device trees, so "no `dma-coherent`" below is
for those files only.

## 1. Is the LCDIF DMA-coherent in the device tree?

| Fact | Where (`lf-6.18.20-2.0.0`) | Tag |
|---|---|---|
| `grep dma-coherent` over `dts/imx8mn*.dtsi` and `dts/imx8mn-evk*.dts*` (including `imx8mn.dtsi`, `imx8mn-nxp-display.dtsi`, `imx8mn-evk.dtsi`, `imx8mn-evk.dts`) finds nothing | those files | read from source |
| The SoC node `soc: soc@0` is a `simple-bus` with `dma-ranges = <0x40000000 0x0 0x40000000 0xc0000000>` (address translation only) and no `dma-coherent` | `dts/imx8mn.dtsi:310-315` | read from source |
| The stock `lcdif: lcdif@32e00000` node (under `aips`, a child of `soc`) has no `dma-coherent` | `dts/imx8mn.dtsi:1125` ff. | read from source |
| The NXP display include deletes it and recreates `lcdif: lcd-controller@32e00000` (`compatible = "fsl,imx8mn-lcdif"`) with no `dma-coherent`; the `display-subsystem` node (`fsl,imx-display-subsystem`) that becomes the DRM parent device also has none | `dts/imx8mn-nxp-display.dtsi:6-18` | read from source |
| Mainline `v6.18` `imx8mn.dtsi` has zero `dma-coherent` matches; the LCDIF node is at line 1066 and `soc` `dma-ranges` at line 274 | mainline `v6.18` `imx8mn.dtsi` | read from source |
| `of_dma_configure_id` takes `coherent = of_dma_is_coherent(np)` and calls `arch_setup_dma_ops(dev, coherent)`; arm64 stores it as `dev->dma_coherent` | `drivers/of/device.c:148`, `:164`; `arch/arm64/mm/dma-mapping.c:41-51` | read from source |
| The vendor drivers (`drivers/gpu/imx/lcdif`, `drivers/gpu/drm/imx`) do not set `dma_coherent` anywhere (`grep` empty) | those directories | read from source |
| **Consequence:** LCDIF, its bus and the DRM parent device are all configured **non-coherent** (`dev->dma_coherent = false`) | rows above | inferred (compiled DTB not read; `not measured` on the board) |

The one DMA mask call in the DRM path is `dma_set_coherent_mask(&pdev->dev, DMA_BIT_MASK(32))`
on the `display-subsystem` platform device (`drivers/gpu/drm/imx/imx-drm-core.c:383`). It sets
an address mask; the name "coherent mask" refers to the allocation mask and does not mark
the device cache-coherent. (read from source; the reading of the name is inferred.)
This is the "coherent mask" the GPU pages mention, so it is not evidence of coherence.

## 2. Which allocation and mapping a dumb buffer gets

| Fact | Where | Tag |
|---|---|---|
| `imx_drm_bind` picks `imx_drm_ipu_driver`, `imx_drm_dpu_driver` or plain `imx_drm_driver`; on the Nano (no IPU, no DPU) it is `imx_drm_driver`, with `DRM_GEM_DMA_DRIVER_OPS` | `imx-drm-core.c:282-286`, `:83-86` | read from source (the "no IPU/DPU" choice is inferred from the DT) |
| `DRM_GEM_DMA_DRIVER_OPS` sets `.dumb_create = drm_gem_dma_dumb_create` and the DMA PRIME import | `include/drm/drm_gem_dma_helper.h:184-185`, `:168-170` | read from source |
| The file operations are `DEFINE_DRM_GEM_DMA_FOPS` | `imx-drm-core.c:37` | read from source |
| The LCDIF DRM component uses `drm_gem_fb_create` and reads the scanout address from `gem_obj->dma_addr` (`drm_fb_dma_get_gem_obj`); it adds no sync or cache call | `lcdif-kms.c:40`; `lcdif-plane.c:134-137` (`drivers/gpu/drm/imx/lcdif/`) | read from source |
| `drm_gem_dma_create` allocates with `dma_alloc_wc(drm->dev, ...)` unless `map_noncoherent`; `drm->dev` is the `display-subsystem` device | `drivers/gpu/drm/drm_gem_dma_helper.c:146-153` | read from source |
| `map_noncoherent` is set `false` in `__drm_gem_dma_create` and no imx code sets it | `drm_gem_dma_helper.c:96` | read from source |
| No CMA heap choice by the driver: `dma_alloc_wc` on a device with no `memory-region` uses the default pool, which the DT defines as `linux,cma` (`shared-dma-pool`, `reusable`, 0x28000000 bytes in `0x40000000-0x80000000`, `linux,cma-default`) | `dts/imx8mn.dtsi:180-186` | read from source (that the default pool is used is inferred) |
| Userspace `mmap` goes `drm_gem_mmap` -> `drm_gem_dma_mmap` -> `dma_mmap_wc(dma_obj->base.dev->dev, ...)` | `drm_gem_dma_helper.c:535-546` | read from source |
| `dma_direct_mmap` sets `vm_page_prot = dma_pgprot(dev, ..., attrs)` | `kernel/dma/direct.c:529` | read from source |
| `dma_pgprot` returns the prot unchanged (cached) only if `dev_is_dma_coherent(dev)`; otherwise `pgprot_writecombine` if `ARCH_HAS_DMA_WRITE_COMBINE`, else `pgprot_dmacoherent` | `kernel/dma/mapping.c:545-554` | read from source |
| arm64 does not select `ARCH_HAS_DMA_WRITE_COMBINE` (`kernel/dma/Kconfig:47` defines it; no select in `arch/arm64/Kconfig`; arm64 does select `ARCH_HAS_DMA_PREP_COHERENT`, line 28) | those files | read from source |
| arm64 `pgprot_writecombine` and `pgprot_dmacoherent` both use `MT_NORMAL_NC | PTE_PXN | PTE_UXN` (Normal non-cacheable) | `arch/arm64/include/asm/pgtable.h:786-787`, `:806-808` | read from source |
| **Consequence:** the userspace mapping of a dumb buffer is Normal non-cacheable (write-combine class). The kernel mapping from `dma_alloc_wc` on a non-coherent device is also non-cacheable (`direct.c` remaps with `dma_pgprot` when the device is not coherent, lines 218 ff.) | rows above | inferred |

## 3. What a CPU writer into a scanned-out dumb buffer needs

| Statement | Tag |
|---|---|
| The CPU's writes go through a non-cacheable mapping, so no dirty cache line holds the data; **no cache clean is needed for the LCDIF to see them**. A write barrier (the write-combine buffer drains on its own or at a `dsb`) is the only ordering concern. | inferred |
| The CPU's **reads** of the destination (the blend reads `D`) are also non-cacheable accesses, so each read goes to DRAM. No cache hit serves them, and no invalidate is needed. | inferred |
| `drm_prime.c` defines no `begin_cpu_access`/`end_cpu_access` for `drm_gem_prime_dmabuf_ops` (`grep` empty), so `DMA_BUF_IOCTL_SYNC` on a dma-buf exported from the dumb buffer does no cache maintenance and waits only on fences | read from source (grep result); the behaviour is inferred (`dma_buf_begin_cpu_access` itself in `drivers/dma-buf/dma-buf.c` was not re-read here; the X2 page `../imx8mp-dumb-buffer-cpu-access-source.md` §3 reads it at `v6.12`) |
| So for a blend into the LCDIF dumb buffer, **blend + sync reduces to the sync ioctl's fence wait**; "blend+sync" costs no cache work on this mapping. It would matter only for a buffer from another exporter (a cached heap or the GPU) that the CPU maps cached. | inferred |
| A cached mapping of this buffer is not offered by the helpers, so a CPU that blends in cacheable memory and copies to scanout needs a clean of the source and a non-cacheable write to the dumb buffer. | inferred |
| Observed copy/blend cost, write-combine merge behaviour on the A53, `dev->dma_coherent` at runtime | **not measured** |

Wording check for the plan's phrase "the LCDIF is not DMA-coherent": the DT says so only by
absence of `dma-coherent` (read from source); it is not a statement about the hardware
documentation (the reference manual was not read).

## 4. Comparison with the i.MX 8M Plus reading

`../imx8mp-dumb-buffer-cpu-access-source.md` reads mainline `v6.12`, not the vendor tree.

| Point | i.MX 8M Nano (`lf-6.18.20-2.0.0`, this page) | i.MX 8M Plus (`v6.12`, that page) |
|---|---|---|
| `dma-coherent` in the SoC dtsi | none in `imx8mn*.dtsi` (read from source) | none in `imx8mp*.dtsi` (read from source) |
| Dumb-buffer helper | `drm_gem_dma_dumb_create` via `DRM_GEM_DMA_DRIVER_OPS` | same helper via `lcdif_driver` |
| Allocation | `dma_alloc_wc` on the `display-subsystem` device | `dma_alloc_wc` on the LCDIF DRM device |
| Userspace mapping | `dma_mmap_wc` -> `MT_NORMAL_NC` | same |
| Cache work for CPU writer | none needed (inferred) | none needed (inferred) |
| Sync ioctl | no exporter hook, fence wait only | same |
| DRM driver | NXP `imx-drm` + `imx8mm-lcdif` component | mainline `mxsfb` `lcdif_drv.c` |

Both readings reach the same conclusion by the same helper path. The differences are the driver
and the DMA device (here the `display-subsystem` node, there the LCDIF device); neither affects
the mapping type. The reading is `inferred` for both because neither compiled DTB was read.

## 5. What would settle it on a board (not done)

- `/proc/device-tree/.../lcd-controller@32e00000` and `display-subsystem` have no `dma-coherent` property.
- A mapped dumb buffer shows as non-cacheable: compare a CPU read of the destination
  from the dumb buffer with a read of an ordinary cached buffer in `precompose-bench`.
- `precompose-bench --soc fsl,imx8mn` blend+sync against blend alone (expected equal apart
  from the fence wait). All of this is **not measured**.
