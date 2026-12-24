# i.MX8M Plus: CPU access to dumb buffers and DMA-BUFs, read from source

Date: 2026-12-24. **Nothing here is measured. No board and no VM was used.**
Every row is tagged `read from source` (the cited file and function say it) or
`inferred` (a conclusion drawn from what was read).

Why: `precomposition-design.md` §2 and §6.2 blend with the CPU, in place, into
the scanned-out buffer, and the blend **reads** the destination pixels. How a
dumb buffer is mapped for the CPU (write-combine or cached) decides what that
read costs. §9 lists the blend time as not measured.

## Tree read

| Item | Value |
|---|---|
| Tree | mainline Linux, tag `v6.12`, commit `adc218676eef25575469234709c2d87185ca223a` (shallow fetch of the tag, files read in the checkout) |
| Not the board's tree | The board kernel is Atmark `6.12.105-0-at` (`board-regression-armadillo-x2-2026-12-20.md`). Its tag `6.12.105-r0` (commit `c81457c34d65`, `imx8mp-lcdif-source.md`) was **not** read here. Whether Atmark patches the files below is **not checked**. |
| Not read | The X2 board `.dts` (not in the tag, `imx8mp-lcdif-source.md` §12), NXP `linux-imx` `gpu-viv`/`lcdifv3` (the vendor driver is not what `imx8mp-lcdif-source.md` reads for the mainline path), the kernel config of the board image |

Context pages read: `imx8mp-lcdif-source.md` (one primary plane per CRTC,
`lcdif_kms.c`) and `imx95-m7-fb-cache.md` (the M7 side: attributes and
cache maintenance chosen by the app, not by a kernel helper).

## 1. What the LCDIFv3 driver uses

| Fact | Where (v6.12) | Tag |
|---|---|---|
| `lcdif_driver` sets `DRM_GEM_DMA_DRIVER_OPS`, so `dumb_create` is `drm_gem_dma_dumb_create` and `gem_prime_import_sg_table` is `drm_gem_dma_prime_import_sg_table` | `drivers/gpu/drm/mxsfb/lcdif_drv.c`: `lcdif_driver`; `include/drm/drm_gem_dma_helper.h`: `DRM_GEM_DMA_DRIVER_OPS` | read from source |
| The driver's `file_operations` come from `DEFINE_DRM_GEM_DMA_FOPS`, whose `.mmap` is `drm_gem_mmap` | `lcdif_drv.c`: `fops`; `drm_gem_dma_helper.h`: `DEFINE_DRM_GEM_DMA_FOPS` | read from source |
| Framebuffers are created with `drm_gem_fb_create`; scanout addresses come from `drm_fb_dma_get_gem_addr` | `lcdif_drv.c`: `lcdif_mode_config_funcs`; `lcdif_kms.c`: `lcdif_plane_primary_atomic_update` area | read from source |
| `lcdif_probe` sets the DMA mask with `dma_set_mask_and_coherent(…, DMA_BIT_MASK(36))`. This sets mask bits only; it does not mark the device cache-coherent | `lcdif_drv.c`: `lcdif_load` (the call) | read from source |
| No `lcdif_*` file calls `drm_fb_dma_sync_non_coherent` or any `begin_cpu_access`/`end_cpu_access` | `grep` over `drivers/gpu/drm/mxsfb/` | read from source |
| `imx8mp.dtsi` has no `dma-coherent` property (zero matches in `imx8mp*.dtsi`), and no IOMMU node is referenced by the LCDIF nodes | `arch/arm64/boot/dts/freescale/imx8mp.dtsi` | read from source |
| So the LCDIF device is treated as **not** DMA-coherent on arm64 (`dev->dma_coherent` is set from the DT by `arch_setup_dma_ops`) | `arch/arm64/mm/dma-mapping.c`: `arch_setup_dma_ops`; `include/linux/dma-map-ops.h`: `dev_is_dma_coherent` | inferred (the board `.dts` is not read; a board overlay could add the property) |

## 2. How a dumb buffer is allocated and mapped (drm_gem_dma_helper)

| Fact | Where (v6.12) | Tag |
|---|---|---|
| `drm_gem_dma_dumb_create` calls `drm_gem_dma_create_with_handle`, which calls `drm_gem_dma_create` | `drivers/gpu/drm/drm_gem_dma_helper.c`: `drm_gem_dma_dumb_create`, `drm_gem_dma_create_with_handle` | read from source |
| `drm_gem_dma_create` allocates with `dma_alloc_wc` unless `dma_obj->map_noncoherent` is set, in which case with `dma_alloc_noncoherent` | `drm_gem_dma_helper.c`: `drm_gem_dma_create` | read from source |
| `map_noncoherent` is never set by the helper for a normal (non-private) object: the object is `kzalloc`ed, so it is `false`. Only a driver's `gem_create_object` could set it; `lcdif_driver` has none | `drm_gem_dma_helper.c`: `__drm_gem_dma_create`; `lcdif_drv.c`: `lcdif_driver` | read from source |
| For imported (private) objects the helper states "Always use writecombine for dma-buf mappings" and sets `map_noncoherent = false` | `drm_gem_dma_helper.c`: `__drm_gem_dma_create` | read from source |
| The userspace mapping of a dumb buffer goes `drm_gem_mmap` → `obj->funcs->mmap` = `drm_gem_dma_object_mmap` → `drm_gem_dma_mmap`, which calls `dma_mmap_wc` (or `dma_mmap_pages` with `vm_get_page_prot` when `map_noncoherent`) | `drm_gem_dma_helper.c`: `drm_gem_dma_default_funcs`, `drm_gem_dma_mmap` | read from source |
| `dma_mmap_wc` is `dma_mmap_attrs(…, DMA_ATTR_WRITE_COMBINE)` | `include/linux/dma-mapping.h`: `dma_mmap_wc` | read from source |
| `dma_direct_mmap` sets `vma->vm_page_prot = dma_pgprot(dev, vma->vm_page_prot, attrs)` | `kernel/dma/direct.c`: `dma_direct_mmap` | read from source |
| `dma_pgprot` returns the prot unchanged (cached) **if the device is DMA-coherent**; otherwise `pgprot_writecombine` when `CONFIG_ARCH_HAS_DMA_WRITE_COMBINE`, else `pgprot_dmacoherent` | `kernel/dma/mapping.c`: `dma_pgprot` | read from source |
| arm64 does not select `ARCH_HAS_DMA_WRITE_COMBINE` (it selects `ARCH_HAS_DMA_PREP_COHERENT` and `DMA_DIRECT_REMAP`) | `arch/arm64/Kconfig` | read from source |
| arm64 `pgprot_dmacoherent` and `pgprot_writecombine` both use `MT_NORMAL_NC` (Normal non-cacheable, with PXN/UXN); the comment says non-coherent DMA allocations use this type, which allows speculation, unaligned access and write merging, unlike Device-nGnR* | `arch/arm64/include/asm/pgtable.h`: `pgprot_dmacoherent`, `pgprot_writecombine` | read from source |
| The kernel-side allocation of a non-coherent device goes through `dma_direct_alloc`, which remaps the pages (`dma_common_contiguous_remap` with `dma_pgprot`) after `arch_dma_prep_coherent`, so the kernel mapping is also Normal-NC | `kernel/dma/direct.c`: `dma_direct_alloc` | read from source |
| **Consequence:** the CPU mapping of an LCDIF dumb buffer, both userspace and kernel (`vmap`), is Normal non-cacheable (write-combine class); it is not a cached mapping, and there is no cache line to clean or invalidate for it | the rows above | inferred (depends on the board not marking LCDIF `dma-coherent`, row 6 of §1) |

## 3. What DMA_BUF_IOCTL_SYNC does for these buffers

| Fact | Where (v6.12) | Tag |
|---|---|---|
| `dma_buf_ioctl` with `DMA_BUF_IOCTL_SYNC` calls `dma_buf_begin_cpu_access` (no `END` flag) or `dma_buf_end_cpu_access` (`END`) | `drivers/dma-buf/dma-buf.c`: `dma_buf_ioctl` | read from source |
| `dma_buf_begin_cpu_access` calls `ops->begin_cpu_access` only if the exporter defines it, then `__dma_buf_begin_cpu_access`, which waits on the buffer's `dma_resv` fences (read or read+write by the direction) | `dma-buf.c`: `dma_buf_begin_cpu_access`, `__dma_buf_begin_cpu_access` | read from source |
| `dma_buf_end_cpu_access` calls `ops->end_cpu_access` only if defined; otherwise it does nothing | `dma-buf.c`: `dma_buf_end_cpu_access` | read from source |
| The DRM PRIME exporter's `drm_gem_prime_dmabuf_ops` defines `attach`, `detach`, `map_dma_buf`, `unmap_dma_buf`, `release`, `mmap`, `vmap`, `vunmap`, and **no** `begin_cpu_access`/`end_cpu_access` | `drivers/gpu/drm/drm_prime.c`: `drm_gem_prime_dmabuf_ops` | read from source |
| `drm_gem_dmabuf_mmap` maps through the GEM object's `mmap`, so a DMA-BUF exported by LCDIF gets the same `dma_mmap_wc` mapping as the dumb buffer | `drm_prime.c`: `drm_gem_dmabuf_mmap`; `drm_gem_dma_helper.c`: `drm_gem_dma_mmap` | read from source |
| **Consequence:** for an LCDIF dumb buffer exported as a DMA-BUF, `DMA_BUF_IOCTL_SYNC` does **no cache maintenance** and only waits for fences (begin). The end call is a no-op. | the rows above | inferred |
| The sync is still required by the contract and is the only place a fence wait happens for a CPU writer, so the blender should keep the brackets even where they cost nothing here. Whether they stay cheap on other exporters (a GPU or CMA heap export that does maintenance) is not read here. | `dma-buf.c`: `dma_buf_begin_cpu_access` | inferred |
| A buffer **imported** into LCDIF from another exporter (`drm_gem_dma_prime_import_sg_table`) is mapped by the LCDIF GEM mmap as write-combine ("always use writecombine for dma-buf mappings"); the CPU mapping the blender holds is then the other exporter's, not LCDIF's, and its attributes are that exporter's. A heap exporter (for example the system or CMA heap) was **not read** | `drm_gem_dma_helper.c`: `__drm_gem_dma_create`; `dma-buf.c` | read from source (first part); open (heap exporters) |

## 4. vkms (shmem helpers), for the VM test

| Fact | Where (v6.12) | Tag |
|---|---|---|
| vkms uses `DRM_GEM_SHMEM_DRIVER_OPS` (`dumb_create` = `drm_gem_shmem_dumb_create`) and `DEFINE_DRM_GEM_FOPS` | `drivers/gpu/drm/vkms/vkms_drv.c`: `vkms_driver`, `vkms_driver_fops` | read from source |
| `__drm_gem_shmem_create` leaves `map_wc` false for normal objects; for imported ones it sets `shmem->map_wc = false` with the comment that dma-buf mappings use always writecombine (the code and the comment disagree; only the code was read) | `drivers/gpu/drm/drm_gem_shmem_helper.c`: `__drm_gem_shmem_create` | read from source |
| `drm_gem_shmem_mmap` uses `vm_get_page_prot` (cached) and applies `pgprot_writecombine` only if `map_wc`; `drm_gem_shmem_vmap` likewise | `drm_gem_shmem_helper.c`: `drm_gem_shmem_mmap`, `drm_gem_shmem_vmap` | read from source |
| No vkms file and no shmem helper function provides `begin_cpu_access`/`end_cpu_access`; the export uses `drm_gem_prime_dmabuf_ops` as above, so `DMA_BUF_IOCTL_SYNC` only waits on fences | `grep` over `drivers/gpu/drm/vkms`, `drm_gem_shmem_helper.c`; `drm_prime.c` | read from source |
| **Consequence:** a vkms dumb buffer is a cached mapping of normal pages, with no cache effect from the sync. That differs from the X2's write-combine mapping, so the vkms CRC test checks the blend's **result**, not its cost | the rows above | inferred |

## 5. Consequence for the blend

| Statement | Tag |
|---|---|
| On the Armadillo-X2 the blend's reads of the destination `D` and its writes go to a Normal non-cacheable mapping, every access to which is a memory access. No cache hit can serve a read of `D`. | inferred (§2 and the open board `.dts`) |
| Reads from Normal-NC memory on a Cortex-A53 are expected to be much slower per byte than cached reads and than the writes, which can be merged; so the read of `D` is expected to dominate the blend's time per covered pixel, more so for a blend that reads `D` pixel by pixel in small accesses. No ratio is claimed. | inferred; **not measured** |
| An alternative that avoids the slow read is to read `D` through a cached mapping of the same pages (not offered by the helpers read here) or to have the producer's buffer in cached memory and clean it. Whether a cached mapping of LCDIF scanout memory is possible and coherent was **not read**. | inferred (open) |
| The cost of cache maintenance in `precomposition-design.md` §2 (clean the covered ranges) does not arise on this mapping, because the mapping is non-cacheable. On a DMA-BUF from another exporter it may. | inferred |
| The design's statement that the in-place form beats a separate output buffer on cost depends on this read cost. If reading `D` is slow, a separate cached output buffer (one write-combine copy per frame) may compare differently from §2's table. | inferred; **not measured** |

## 6. Which §9 measurement settles it

| §9 item | What it would show here |
|---|---|
| Blend time per covered pixel and per frame, on the A53 | The blend over the X2's dumb buffer against the same blend over an ordinary cached buffer (a heap `malloc` buffer, same pixel counts and rectangles). The ratio is the cost of reading `D` from the write-combine mapping, with the per-pixel cost for both. Also the same blend with a destination read replaced by a write-only fill (opaque source), to separate read cost from write cost. |
| Cache maintenance cost against the blend | Zero expected on the LCDIF mapping (§3); it needs a cached exporter to be non-zero. Measure the sync ioctl pair alone on the LCDIF buffer. |
| Fit before the next latch | Needs the first row's numbers. |

The first row is the one that settles whether reading `D` from the
write-combine mapping dominates. Nothing in this page replaces it.

## 7. Not read

- The Atmark `6.12.105-r0` tree, the X2 board `.dts` and the image's kernel config (does any of them make LCDIF `dma-coherent`, or change `drm_gem_dma_helper`).
- DMA-BUF heaps (`drivers/dma-buf/heaps/`) as exporters for a producer's buffer.
- The vendor (NXP `linux-imx`) driver's mapping, if the board image uses it instead of mainline `mxsfb`.
- Any behaviour of a running kernel: no `/proc/<pid>/smaps` or `pagemap` check, no timing.
