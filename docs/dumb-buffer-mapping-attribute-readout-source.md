# Where a running kernel shows the attribute of a dumb-buffer mapping (read from source)

Plan #495, item `mapping-readout`. Question: while `drm-harness precompose-bench` holds its
`DRM_IOCTL_MODE_MAP_DUMB` + `mmap` mapping of a dumb buffer, which interface of a running
arm64 or riscv64 kernel (no module load, no reboot) shows the page attribute (memory type) of
that **user** mapping? Companion to
[`dumb-buffer-mapping-cache-source.md`](dumb-buffer-mapping-cache-source.md), which finds what
the drivers *set*; this page finds what a board can *show*. No board was accessed; nothing here
is a measurement.

Tags: **read from source** = read in the file and function named; **inferred** = follows from
source plus a fact that is not in the source (kernel config of the board, what the bench does);
**not measured** = nothing was run.

## Source read

Mainline stable `v6.18.55` (`Makefile`: `VERSION = 6`, `PATCHLEVEL = 18`, `SUBLEVEL = 55`),
shallow fetch of `git.kernel.org/pub/scm/linux/kernel/git/stable/linux.git` into the
dependency cache, read-only. Line numbers are for that tag and move between tags. Kernels
older than 6.18, vendor trees and the board's real `.config` were **not read**; whether a
given kernel has an interface (`CONFIG_*`) is therefore **inferred** until the board says so.

## Short answer

On arm64 and riscv64 there is **no interface that shows the memory type of a given user
mapping of a dumb buffer** (read from source, table below). The only attribute-printing
walkers, `ptdump`, are built for the kernel's own page tables (`init_mm`) and print nothing
for a process. `smaps`, `pagemap` and `kpageflags` describe the VMA, the page and its
frame, not the cache attribute. The attribute the bench's mapping gets is known from the
driver and DMA code (companion page), and the only on-board evidence is indirect (the
kernel-side alias in `kernel_page_tables`, and the device's coherency in the device tree).
Where only indirect evidence exists the board item writes **not measured** for the
attribute of the mapping, with the indirect facts recorded as **inferred**.

## Per-interface table

Path is as seen on a running board (debugfs mounted at `/sys/kernel/debug`). "Shows the
user mapping's attribute?" is the question asked.

| Interface | Config and permission needed | Shows Normal-NC / write-combine of a user mapping? | What it does show | Source (v6.18.55) | Tag |
| --- | --- | --- | --- | --- | --- |
| `/proc/<pid>/maps` | none; ptrace-read access to the pid | **No** | address range, permissions, offset, the DRM node path | `fs/proc/task_mmu.c` | read from source |
| `/proc/<pid>/smaps`, `smaps_rollup`, field `VmFlags` | `CONFIG_PROC_FS`; ptrace-read access to the pid (own process or root) | **No.** `VmFlags` is a fixed list of VMA flag mnemonics (`mnemonics[]`, `task_mmu.c:1148-1217`, printed at `:1222-1227`); there is no mnemonic for the page protection or memory type. Only `io` (`VM_IO`), `pf` (`VM_PFNMAP`), `mm` (`VM_MIXEDMAP`), `de`, `dd` say how the VMA was made. | `Rss` etc.; `VmFlags`. | `fs/proc/task_mmu.c:1148-1227` (`show_smap_vma_flags`), `__show_smap` at `:1331` | read from source |
| `VmFlags` of the bench's VMA, what to expect | same | not an attribute; **expect** `io` and `de dd` for a `dma_mmap_wc` buffer, `pf` as well because `remap_pfn_range()` sets `VM_IO \| VM_PFNMAP \| VM_DONTEXPAND \| VM_DONTDUMP` after `drm_gem_dma_mmap()` cleared `VM_PFNMAP`; a Rockchip IOMMU-backed buffer is `vm_map_pages()`, so `mm` and no `pf`. A cached coherent mapping of the same driver carries the same flags, so the flags do not tell the types apart. | this is a VMA fact | `drivers/gpu/drm/drm_gem.c:1204` (set by `drm_gem_mmap_obj`), `drm_gem_dma_helper.c` `drm_gem_dma_mmap()` (`vm_flags_mod(vma, VM_DONTEXPAND, VM_PFNMAP)`), `mm/memory.c:2953` (`remap_pfn_range`), `mm/memory.c:2446-2449` (`vm_insert_pages`), `rockchip_drm_gem.c` `rockchip_drm_gem_object_mmap()` (`vm_flags_mod(vma, VM_IO \| VM_DONTEXPAND \| VM_DONTDUMP, VM_PFNMAP)`) | flag-setting: read from source; the flags on a given board: **inferred** (not read there) |
| `/proc/<pid>/pagemap` | `CONFIG_PROC_PAGE_MONITOR`; open needs ptrace-read access (`proc_mem_open(inode, PTRACE_MODE_READ)`); the PFN field is zero unless the opener has `CAP_SYS_ADMIN` (`pm.show_pfn = file_ns_capable(..., CAP_SYS_ADMIN)`) | **No.** The 64-bit entry has bits: PFN (0-54), soft-dirty 55, exclusive 56, uffd-wp 57, guard 58, file 61, swap 62, present 63. No memory-type bit. | whether a page is present and, as root, its PFN | `fs/proc/task_mmu.c:1865-1871` (bit defs), `:1935` (`pte_to_pagemap_entry`), `:2232` (`show_pfn`), `:2302` (`pagemap_open`) | read from source |
| `/proc/kpageflags` | `CONFIG_PROC_PAGE_MONITOR`; mode `S_IRUSR` (root) | **No.** Per-PFN flags copied from `struct page` (`LOCKED`, `DIRTY`, `LRU`, `SLAB`, `RESERVED`, `NOPAGE`, `ARCH`, `ARCH_2`, `ARCH_3`, ...). No cache-type flag; `KPF_ARCH*` are raw `PG_arch_*` bits whose meaning is architecture private. It can say a DMA buffer's frame is ordinary RAM with a `struct page` (or `NOPAGE`), nothing more. | page flags of a PFN found through `pagemap` | `fs/proc/page.c:261-276,294` (`proc_create("kpageflags", S_IRUSR, ...)`), flags in `:157-254`, `include/uapi/linux/kernel-page-flags.h:9-38` | read from source |
| `/sys/kernel/debug/kernel_page_tables` (arm64 `CONFIG_PTDUMP_DEBUGFS`) | `CONFIG_PTDUMP_DEBUGFS` (depends on `DEBUG_KERNEL`, `DEBUG_FS`, `ARCH_HAS_PTDUMP`; `arch/arm64/Kconfig:44` selects the last), debugfs mounted, root (file mode `0400`) | **Can show Normal-NC, but only for kernel mappings, not the user VMA.** Prints one line per range with attribute text `DEVICE/nGnRnE`, `DEVICE/nGnRE`, `MEM/NORMAL-NC`, `MEM/NORMAL`, `MEM/NORMAL-TAGGED`. The only registered `ptdump_info` has `.mm = &init_mm` and the only file is `kernel_page_tables`; there is no per-process file. | the **kernel-virtual alias** of a `dma_alloc_wc` buffer, when the DMA code created one with `dma_common_contiguous_remap(..., dma_pgprot(...))` (a vmalloc-area range that shows `MEM/NORMAL-NC` on a non-coherent device); the linear-map alias stays `MEM/NORMAL` | `arch/arm64/mm/ptdump.c:100-116` (attribute table), `:339` (`.mm = &init_mm`), `:411` (`ptdump_debugfs_register(..., "kernel_page_tables")`), `arch/arm64/mm/ptdump_debugfs.c:18` (mode `0400`), `mm/Kconfig.debug:222-227`, `mm/ptdump.c:175` (`ptdump_walk_pgd`), `kernel/dma/direct.c:262-275` (remap with `dma_pgprot`) | table and scope: read from source; that the alias attribute equals the user mapping's: **inferred** (both come from `dma_pgprot` for the same buffer, but they are different PTEs); which range is the bench's buffer: **inferred** (no address printed) |
| `/sys/kernel/debug/kernel_page_tables` (riscv `CONFIG_PTDUMP_DEBUGFS`) | same options (`arch/riscv/Kconfig:47`, `ARCH_HAS_PTDUMP if MMU`); root, `0400` | **Kernel mappings only (`init_mm`).** Prints the Svpbmt field as `MT(NC)` / `MT(IO)` / `MT(??)` (`ptdump.c:142,218-222`), only on a 64-bit kernel and only when the mask is non-zero; the T-Head variant has a different mask (`pgtable-64.h:138-141`) that this printer does not decode. A mapping with no Svpbmt bits (platform memory attribute, PMA) shows no `MT(...)`. `pgprot_writecombine` and `pgprot_dmacoherent` both set `_PAGE_NOCACHE` (`pgtable.h:652-663`). | as arm64 | `arch/riscv/mm/ptdump.c:142,218-222,455`; `arch/riscv/include/asm/pgtable-64.h:123-141`; `arch/riscv/include/asm/pgtable.h:652-663` | read from source; absence of `MT(NC)` on a CPU without Svpbmt: **inferred** |
| `/sys/kernel/debug/efi_page_tables` | riscv with `CONFIG_EFI` and EFI runtime services; root | **No:** EFI runtime mappings only | | `arch/riscv/mm/ptdump.c:457-460` | read from source |
| `/sys/kernel/debug/x86/pat_memtype_list` | x86 only (`CONFIG_X86_PAT`, `DEBUG_FS`), `S_IRUSR` | **Not applicable to arm64/riscv64** (file is created by `arch/x86/mm/pat/memtype.c`); on x86 it lists tracked UC/WC ranges by physical address, not per user VMA. Documented in `Documentation/arch/x86/pat.rst`. | | `arch/x86/mm/pat/memtype.c:1038-1046` | read from source |
| `/sys/kernel/debug/dri/<n>/gem_names` | `CONFIG_DEBUG_FS`, root; driver with `DRIVER_GEM` | **No.** One line per GEM object that has a flink name: `name size handle_count refcount`. A dumb buffer mapped through `MAP_DUMB` has no flink name unless something exported one, so it is usually absent. | | `drivers/gpu/drm/drm_debugfs.c:125-145,154` | read from source |
| `/sys/kernel/debug/dri/<n>/framebuffer` | `CONFIG_DEBUG_FS`, root; the buffer must be wrapped in a `drm_framebuffer` (the bench's scanout buffers are, **inferred**: it displays them) | **No attribute.** Per framebuffer: `allocated by`, `refcount`, `format`, `modifier`, `size`, and per plane `pitch`, `offset`, then for the GEM object `drm_gem_print_info()` (`name`, `refcount`, `start` (fake mmap offset), `size`, `imported`) and, for `drm_gem_dma` objects, `dma_addr=` and `vaddr=` (`drm_gem_dma_print_info`). `vaddr` goes through `%p` and is hashed unless the kernel was booted with `no_hash_pointers`. Useful only to confirm the buffer is a `drm_gem_dma` object and its bus address, which then locates the frame for `pagemap`. | | `drivers/gpu/drm/drm_framebuffer.c:1185-1230`, `drivers/gpu/drm/drm_gem.c:1281-1294`, `drivers/gpu/drm/drm_gem_dma_helper.c:402-408` | read from source |
| DRM driver's own debugfs | per driver | **No.** The files that the `mxsfb`/`lcdif` and `rockchip` GEM sources read for the companion page create no debugfs node (`grep debugfs_create` over `lcdif_drv.c` and `rockchip_drm_gem.c` finds nothing). | | `drivers/gpu/drm/mxsfb/lcdif_drv.c`, `drivers/gpu/drm/rockchip/rockchip_drm_gem.c` | read from source for these two files; other drivers and vendor trees: **inferred** / not read |
| `/sys/kernel/debug/dma_buf/bufinfo` | `CONFIG_DEBUG_FS` and `CONFIG_DMA_SHARED_BUFFER`; mode `0444` | **No.** Lists exported dma-bufs: size, flags, mode, count, exporter name, inode, attached device names. A plain `MAP_DUMB` + `mmap` buffer is not a dma-buf unless something exports it (PRIME), so the bench's own buffers are usually not listed. | | `drivers/dma-buf/dma-buf.c:1616-1668,1693` | read from source; "not listed" is **inferred** from what the bench does |
| `/proc/<pid>/fdinfo/<fd>` of an exported dma-buf | `CONFIG_DMA_SHARED_BUFFER` | **No:** `size`, `count`, `exp_name`, `name` | | `drivers/dma-buf/dma-buf.c:574-580` | read from source |
| Device tree, `/proc/device-tree/<display node>/dma-coherent` (also `/sys/firmware/devicetree/base/...`) | none (world-readable property file; presence is the information) | **Indirect only.** `dma_pgprot()` returns the protection **unchanged** for a device that is DMA-coherent, so a coherent display device gets a normal cacheable user mapping even through `dma_mmap_wc`; a non-coherent one gets `pgprot_writecombine` = `MT_NORMAL_NC` on arm64 and `_PAGE_NOCACHE` on riscv. (The Rockchip GEM code does not use `dma_pgprot` and sets `pgprot_writecombine` itself.) | whether the driver's `dma_mmap_wc` can produce a non-cached mapping at all | `kernel/dma/mapping.c:541-550`, `kernel/dma/direct.c:522-542`, `drivers/gpu/drm/rockchip/rockchip_drm_gem.c` `rockchip_drm_gem_object_mmap()` | read from source; the node name on the board and the result: **inferred** (board's tree not read) |
| Direct PTE read (`/proc/<pid>/mem`, `/dev/mem`, `/dev/kmem`, user page-table dump) | not available | **No interface:** there is no user-page-table debugfs file in this tree (`ptdump_walk_pgd()` has only the kernel callers above, `mm/ptdump.c:175`), and no `/proc` file exposes a PTE's attribute index. | | `mm/ptdump.c`, `arch/arm64/mm/ptdump.c`, `arch/riscv/mm/ptdump.c` | read from source (by absence in these files) |

## What follows

1. **The attribute of the bench's user mapping is not directly readable** on a stock
   arm64 or riscv64 kernel of this version. Nothing in the table prints the type of a user
   PTE or VMA. (read from source; absence claim limited to the files named.) A vendor
   kernel with an out-of-tree debug interface is **not read** here.
2. **The nearest direct evidence is `kernel_page_tables`**: if `CONFIG_PTDUMP_DEBUGFS` is
   on, a `MEM/NORMAL-NC` (arm64) or `MT(NC)` (riscv64) range of at least the buffer's size
   in the vmalloc area is the kernel alias that `dma_alloc_wc` creates for a non-coherent
   device. It does not identify the bench's buffer (no address is printed) and is not the
   user PTE. Treat it as **inferred** support, never as the mapping's attribute.
3. **`smaps` `VmFlags` is the only per-process file that identifies the mapping**, but it
   proves "this is a device/special VMA" (`io`, `pf` or `mm`), not "uncached". Record it as
   **inferred** support only.
4. A kernel with `CONFIG_PTDUMP_DEBUGFS` off (typical for distribution and vendor kernels:
   the Kconfig help text says "not a good idea to enable this feature in a production
   kernel", `mm/Kconfig.debug:222-235`) leaves the board item with the device-tree
   coherency fact plus `VmFlags`, and the attribute stays **not measured**.
5. The two timings that the plan compares (mapped blend vs heap or shadow blend) remain the
   board-side evidence; they do not read the attribute and must not be described as doing so.

## Procedure for a board item

Run as root on the board, with the bench's mapping held (the mapping exists only while the
`drm-harness` process has the buffer mapped; start `precompose-bench` in the background with
enough iterations to outlast the commands below, or wait for its first case line, **inferred**
from how the harness runs). Keep every command read-only; do not mount, load or write
anything except mounting `debugfs` if it is absent and the board item's rules allow it (then
unmount it afterwards so the board is left as found).

1. **Kernel and config.** `uname -r`; then
   `zcat /proc/config.gz 2>/dev/null | grep -E 'CONFIG_(PTDUMP_DEBUGFS|DEBUG_FS|PROC_PAGE_MONITOR|DEBUG_KERNEL)='`
   or `grep -E ... /boot/config-$(uname -r)`. If neither exists, go on and note "config not
   readable".
2. **Device coherency.** Find the display node (`ls /sys/class/drm/` then
   `readlink -f /sys/class/drm/card0/device` for the card the bench opened) and test
   `ls /sys/firmware/devicetree/base/<that node's of_node>/dma-coherent`; the path comes
   from `readlink -f /sys/class/drm/card0/device/of_node`. Record "dma-coherent present" or
   "absent". (Present means a cached user mapping is possible for the `dma_mmap_wc` drivers;
   absent supports Normal-NC; Rockchip sets write-combine regardless.)
3. **VMA of the mapping.** `PID=$(pgrep -n drm-harness)`; then
   `grep -B1 -A24 '/dev/dri/card' /proc/$PID/smaps | grep -E 'dri/card|^Size|^Rss|VmFlags'`
   (use the node path the bench opened). Record the `VmFlags` of the line whose size equals
   the dumb buffer (`io`, `pf`, `mm`, `de`, `dd` are expected, **inferred**). State that this
   does not name a memory type.
4. **Kernel page-table dump.** Only if step 1 found `CONFIG_PTDUMP_DEBUGFS=y` and debugfs is
   mounted: `grep -E 'NORMAL-NC|MT\(NC\)' /sys/kernel/debug/kernel_page_tables` (arm64 text
   `MEM/NORMAL-NC`; riscv64 text `MT(NC)`). Record the ranges that are at least the buffer
   size, and that this is a kernel alias only (**inferred**). If the file is absent: write
   "kernel_page_tables not present".
5. **DRM debugfs.** If `/sys/kernel/debug/dri/*/framebuffer` exists:
   `cat /sys/kernel/debug/dri/*/framebuffer` to confirm the buffer is a `drm_gem_dma` object
   (`dma_addr=`, `vaddr=` lines). This shows no attribute; record it only if it helps
   identify the buffer.
6. **Do not** run `pagemap`/`kpageflags`/`bufinfo` for the attribute: they cannot show it
   (table). Use them only if a later item needs a PFN.
7. **Write the result.** State in the board page, with its tag:
   - the commands run and their output (tagged observed, with the run date, on the board page);
   - the attribute of the user mapping as **not measured**, unless the kernel has an
     interface not covered here (then name it and its source);
   - the attribute the source predicts for that driver and device-tree fact, as
     **inferred**, citing the companion page.

## Expected result

On a typical board kernel the outcome is: `VmFlags` of the mapping read (a device-style
VMA, no memory type), coherency from the device tree read, and `kernel_page_tables` either
absent (`CONFIG_PTDUMP_DEBUGFS` not set, **inferred** as the common case) or present with a
`NORMAL-NC` / `MT(NC)` vmalloc-area range as indirect support. The memory type of the
user mapping itself is therefore written as **not measured** on each board, with the
driver-source prediction (Normal-NC / write-combine for a non-coherent display device)
recorded as **inferred**.

## Not covered

Kernels older than 6.18 (the interfaces above exist longer than that, but line numbers and
the `ptdump` option set differ, **not read**); vendor kernels; a perf or PMU counter
approach (cache-miss counts are an effect, not an attribute); loading a module that walks
the page tables (excluded by the task); the board's real `.config` and device tree.
