# CPU cache attributes of dumb-buffer mappings, per board driver (read from kernel source)

Plan #492, item `dumb-map-source`. Scope: how each board's DRM driver gives the CPU a mapping
of a dumb buffer (`DRM_IOCTL_MODE_MAP_DUMB` + `mmap` on the DRM fd, which is how
`drm-harness precompose-bench` maps its buffers), and what `DMA_BUF_IOCTL_SYNC` does on a
dma-buf exported from that buffer. No board was accessed; nothing here is a measurement.
Tags: **read from source** = read in the kernel file and line named; **inferred** = follows
from source plus a board fact that is not in that source (device tree of a vendor kernel,
the bench numbers); **not measured**.

## Sources

Shallow fetch of mainline stable (`git.kernel.org/.../stable/linux.git`) at these tags, kept in
the dependency cache. Line numbers below are for the tag in the "Tag read" column.

| Board page names | Kernel on the board page | Tag read | Is it the board's tree? |
| --- | --- | --- | --- |
| Armadillo-X2 (i.MX8M Plus) | `6.12.105-0-at` | `v6.12.105` | vendor suffix `-at` (Atmark Techno) not fetched; mainline tag with the same base version used. Vendor patches to the display path: not read. |
| NanoPC-T6 (RK3588) | `6.18.55-current-rockchip64` | `v6.18.55` | Armbian `current-rockchip64` is a mainline-based tree; mainline tag of the same version used. Armbian patches: not read. |
| OK3572-C (RK3572) | `6.12.58` (Forlinx vendor kernel) | `v6.12.58` | vendor tree not fetched; mainline `v6.12.58` used for the `rockchip` DRM driver files. RK3572 has no device tree in mainline; none was read. |
| STM32MP257F-DK | `6.6.129` | `v6.6.129` | ST OpenSTLinux kernel not fetched; mainline `v6.6.129` used. |
| Raspberry Pi 4 | `6.12.62+rpt-rpi-v8` | `v6.12.62` | Raspberry Pi tree (`rpt`) not fetched; mainline `v6.12.62` used. Raspberry Pi patches to `vc4`: not read. |

Common files (line numbers per tag are given in the table; they differ between tags):

- `drivers/gpu/drm/drm_gem_dma_helper.c`: `dma_alloc_wc` at line 152, `drm_gem_dma_mmap()` at
  522, `dma_mmap_wc` at 542, `map_noncoherent = false` for imported objects at 96 (same
  numbers in `v6.6.129`, `v6.12.58`, `v6.12.62`, `v6.12.105`, `v6.18.55`). The helper uses
  `dma_alloc_noncoherent` / `dma_mmap_pages` only when `dma_obj->map_noncoherent` is set
  (lines 146 to 150 and 535 to 540); in these trees only `ingenic` and `rcar-du` assign that
  field (`grep map_noncoherent drivers/gpu/drm`, `v6.12.105`), none of the five boards'
  drivers do (read from source). So every `drm_gem_dma` dumb buffer here is allocated and
  mapped with `DMA_ATTR_WRITE_COMBINE`.
- `kernel/dma/mapping.c` `dma_pgprot()` (`v6.6.129` 419, `v6.12.x` 505, `v6.18.55` 541): returns
  the protection unchanged if `dev_is_dma_coherent(dev)`, otherwise `pgprot_writecombine()`
  for `DMA_ATTR_WRITE_COMBINE`, else `pgprot_dmacoherent()` (read from source). `dma_direct_mmap()`
  (`v6.6.129` 555, `v6.12.x` 540, `v6.18.55` 522) calls it on the user VMA (`v6.6.129` 564,
  `v6.12.x` 549, `v6.18.55` 531).
- `arch/arm64/include/asm/pgtable.h`: `pgprot_writecombine` = `MT_NORMAL_NC` (`v6.6.129` 566,
  `v6.12.105` 679, `v6.12.58` and `v6.12.62` 681, `v6.18.55` 791); `pgprot_dmacoherent` is
  also `MT_NORMAL_NC` on arm64 (`v6.6.129` 581, `v6.12.105` 694, `v6.18.55` 806). So on arm64
  a write-combine mapping of a non-coherent device is **Normal non-cacheable**, not Device
  memory (read from source).
- DMA-BUF sync: `DMA_BUF_IOCTL_SYNC` is handled at `drivers/dma-buf/dma-buf.c` (`v6.6.129` 451,
  `v6.12.x` 467, `v6.18.55` 526) and calls `dma_buf_begin_cpu_access()` / `_end_cpu_access()`.
  Those call `dmabuf->ops->begin_cpu_access` only if the exporter sets it (`v6.6.129` 1401,
  `v6.12.x` 1415, `v6.18.55` 1411) and in any case wait on the dma-buf's reservation object
  (`__dma_buf_begin_cpu_access`, `v6.12.105` 1369 to 1384). The exporter used for DRM GEM
  objects, `drm_gem_prime_dmabuf_ops` in `drivers/gpu/drm/drm_prime.c` (`v6.6.129` 788,
  `v6.12.x` 812, `v6.18.55` 826), sets `attach`, `detach`, `map_dma_buf`, `unmap_dma_buf`,
  `release`, `mmap`, `vmap`, `vunmap` and **no** `begin_cpu_access` / `end_cpu_access`
  (`v6.12.105` 812 to 822). None of the five drivers installs its own dma-buf ops
  (`grep begin_cpu_access` over `drivers/gpu/drm/{mxsfb,rockchip,vc4}` in `v6.12.105` and
  `drivers/gpu/drm/stm` in `v6.6.129` finds nothing). So `DMA_BUF_IOCTL_SYNC` does **no
  cache maintenance** on these buffers: it waits for fences and returns (read from source).

## Table

| Board | Kernel (tag read) | Driver | GEM helper | CPU mapping attribute of the dumb-buffer mmap | What `DMA_BUF_IOCTL_SYNC` does | File:line (tag) | Tag |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Armadillo-X2 (i.MX8M Plus) | `6.12.105-0-at` (`v6.12.105`) | `mxsfb` / `lcdif` (`fsl,imx8mp-lcdif`) | `drm_gem_dma` (`DRM_GEM_DMA_DRIVER_OPS`, default dumb create) | allocated with `dma_alloc_wc`, mapped with `dma_mmap_wc`. If the LCDIF device is non-coherent (no `dma-coherent` in `imx8mp.dtsi`): arm64 `MT_NORMAL_NC`, i.e. uncached for reads, write-combined for writes. | no cache maintenance; fence wait only | `drivers/gpu/drm/mxsfb/lcdif_drv.c:241,245` (fops, `DRM_GEM_DMA_DRIVER_OPS`); `drm_gem_dma_helper.c:152,522,542`; `kernel/dma/mapping.c:505-513`; `kernel/dma/direct.c:549`; `arch/arm64/include/asm/pgtable.h:679`; `drm_prime.c:812-822`; `dma-buf.c:1415` | helper, `dma_alloc_wc`/`dma_mmap_wc`, sync no-op: **read from source**. Non-coherent device (`imx8mp.dtsi` has no `dma-coherent`, `grep` over `arch/arm64/boot/dts/freescale/imx8mp*.dtsi`, `v6.12.105`): **read from source for mainline, inferred for the vendor `-at` tree and its device tree**. Resulting `Normal-NC`: **inferred** |
| NanoPC-T6 (RK3588) | `6.18.55-current-rockchip64` (`v6.18.55`) | `rockchip` (VOP2) | `rockchip_drm_gem` (own helper, not `drm_gem_dma`) | `vma->vm_page_prot = pgprot_writecombine(...)` set unconditionally in the mmap; with an IOMMU domain the object is shmem pages (`drm_gem_get_pages`) mapped by `vm_map_pages`, without it `dma_alloc_attrs(..., DMA_ATTR_WRITE_COMBINE)` / `dma_mmap_attrs`. Either way user mapping is **write-combine = `MT_NORMAL_NC`** on arm64. | no cache maintenance; fence wait only. (The only explicit cache maintenance is once at allocation, `dma_sync_sgtable_for_device` on the shmem pages.) | `rockchip_drm_gem.c:84,107` (get pages and one-time flush), `:162-167` (`dma_alloc_attrs`, `DMA_ATTR_WRITE_COMBINE`), `:185-188` (iommu vs dma choice), `:225,234` (`vm_map_pages`, `dma_mmap_attrs`), `:256` (`pgprot_writecombine`); `rockchip_drm_drv.c:111-114` (domain only if an IOMMU device was found); `arch/arm64/boot/dts/rockchip/rk3588-base.dtsi:1390` (`vop` has `iommus = <&vop_mmu>`); `drm_prime.c:826`; `dma-buf.c:1411` | WC attribute, helper, sync no-op: **read from source**. Which of the two allocation paths this board takes (IOMMU present at probe): **inferred** from the mainline device tree, not read from the board; irrelevant to the attribute, which is the same on both. |
| OK3572-C (RK3572) | `6.12.58` Forlinx vendor (`v6.12.58` mainline read) | `rockchip` (VOP2) | `rockchip_drm_gem` | same code as the RK3588 row: `pgprot_writecombine` set unconditionally, `MT_NORMAL_NC` on arm64 | no cache maintenance; fence wait only | `rockchip_drm_gem.c:162-167,185-188,225,234,256` (identical line numbers in `v6.12.58` and `v6.18.55`); `drm_prime.c:812`; `dma-buf.c:1415`; `pgtable.h:681` | `rockchip_drm_gem.c` in `v6.12.58`: **read from source**. That the Forlinx vendor tree has the same file: **inferred** (vendor tree not fetched). RK3572 device tree (IOMMU, `dma-coherent`): **not read**, no RK3572 in mainline. |
| STM32MP257F-DK (Cortex-A35) | `6.6.129` (`v6.6.129`) | `stm` (`ltdc`) | `drm_gem_dma` (`DRM_GEM_DMA_DRIVER_OPS_WITH_DUMB_CREATE`, own dumb create that only aligns pitch to 128 bytes and height to 4) | `dma_alloc_wc` / `dma_mmap_wc`; on a non-coherent device arm64 `MT_NORMAL_NC` | no cache maintenance; fence wait only | `drivers/gpu/drm/stm/drv.c:41-55` (dumb create), `:57` (fops), `:68` (ops); `drm_gem_dma_helper.c:152,522,542`; `kernel/dma/mapping.c:419-427` (`dma_pgprot`), `direct.c:564`; `pgtable.h:566`; `drm_prime.c:788-798`; `dma-buf.c:1401` | helper, allocation, sync no-op: **read from source**. Non-coherent device: mainline `stm32mp251.dtsi` (`v6.6.129`) has no `dma-coherent` and no `ltdc` node (grep), so for the ST tree and its device tree this is **inferred**. Resulting `Normal-NC`: **inferred** |
| Raspberry Pi 4 (Cortex-A72, BCM2711) | `6.12.62+rpt-rpi-v8` (`v6.12.62`) | `vc4` (generation 5 / `vc5_drm_driver`, HVS6) | `drm_gem_dma` through `vc5_dumb_create` -> `drm_gem_dma_dumb_create_internal`; `vc4_bo_create` and the `vc4_gem_object_funcs` BO cache are not used on this generation (they return `-ENODEV` at `vc4_bo.c:430`, `:254`, `:399`) | `dma_alloc_wc` / `dma_mmap_wc`; on a non-coherent device arm64 `MT_NORMAL_NC`. The mmap on a `vc4` BO of an older generation goes through `drm_gem_dma_mmap` as well (`vc4_bo.c:748`). | no cache maintenance; fence wait only | `drivers/gpu/drm/vc4/vc4_drv.c:78-88` (`vc5_dumb_create`), `:228-239` (`vc5_drm_driver`, `DRM_GEM_DMA_DRIVER_OPS_WITH_DUMB_CREATE`); `vc4_bo.c:422-444,732-748`; `drm_gem_dma_helper.c:152,522,542`; `drm_prime.c:812`; `dma-buf.c:1415` | helper and sync no-op: **read from source**. Non-coherent: `bcm2711.dtsi` (`v6.12.62`) has no `dma-coherent` (grep), so **read from source for mainline**; the Raspberry Pi tree is **inferred**. That the `vc5` path is the one a Pi 4 uses: **inferred** from the `BCM2711` HVS generation, not from the board page. |

The Armadillo-X2 and the Raspberry Pi 4 rows share the same helper code; the Rockchip rows are a
different helper but the same resulting attribute; the STM32MP257 row also shares it.

## What this predicts for the bench (inferred)

All of the following is **inferred** from the source above and has to be checked against the
board pages that plan #492's bench items write; none of it is measured.

1. **The mapped dumb buffer is Normal non-cacheable on all five boards.** If each board's device
   is non-coherent (the mainline device trees above say so for the X2, STM32MP257 and Pi 4;
   the Rockchip driver sets it regardless of coherence at `rockchip_drm_gem.c:256`),
   then every read of the destination through the mapping goes to memory, with no allocation in
   the CPU caches; a write is merged in a write buffer. The Rockchip mapping is write-combine
   even for a coherent device, because `pgprot_writecombine` is set there directly.
2. **`path=blend` and `path=blend+sync` should be about equal**, because `DMA_BUF_IOCTL_SYNC`
   performs no cache maintenance on any of these exporters. This matches the Armadillo-X2
   page, where blend and blend+sync were almost equal (the page's observation, not
   re-checked here). An observed gap between those two paths would contradict this and would
   point to the vendor tree's exporter, which was not read.
3. **A heap (cached) control should be clearly faster than the mapped paths**, on every board:
   the blend reads the destination for each covered pixel, and reads of non-cacheable memory
   cost a full memory round trip each, unless the CPU or the interconnect combines adjacent
   loads. A heap/mapped ratio far above 1 would support the suspicion in the plan that the
   several hundred ns per pixel on the i.MX8M Plus is the mapping, not the arithmetic. A ratio
   near 1 would say the arithmetic is the cost and make plan step 4 relevant.
4. **The size of the gap should not be the same on every board**: it depends on the CPU's
   handling of Normal-NC loads (Cortex-A53, A35, A55, A72, A76 differ), memory latency and
   whether the loop reads sequentially. That dependence is not in the kernel source (not
   measured).
5. **Cache-maintenance cost against the blend (plan #492 step 3)**: for these five drivers the
   kernel does none in the sync path, so the predicted cost of the sync brackets is the ioctl
   overhead and the fence wait only. If a board's driver is ever changed to set
   `map_noncoherent` (the `ingenic` and `rcar-du` pattern, `drm_gem_dma_helper.c:535`), the
   mapping becomes cacheable and `drm_fb_dma_sync_non_coherent()` would be needed on the
   display side, which is not the case for the drivers read here.
6. **Not covered:** Verdin AM62P (`tidss`), RPi 5, i.MX 8M Nano and the Q7 boards; the vendor
   trees named in the "Sources" table; any CPU-side effect of the GPU or display engine reading
   the same memory; any measured latency.
