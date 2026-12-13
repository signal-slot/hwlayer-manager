# Verdin AM62P: what arm64 Linux `/dev/mem` does for a `no-map` carve-out (source study)

Source study for open questions 1 and 2 of [`m3-03-a53-producer-design.md`](m3-03-a53-producer-design.md) §9. No code was changed and no device was used. Written 2026-12-13.

## Tags

- **read from source**: the line was read in the kernel file named, at the version named.
- **observed**: seen on the board in an earlier dated report (not seen again here).
- **inferred**: a conclusion from the above, not tested. The board item `devmem-check` tests the predictions in this file.

## Which kernel tree

The Torizon kernel for the Verdin AM62P is the Toradex TI kernel (`linux-toradex-ti`, `TI_PREFERRED_BSP = "ti-6_6"`; read from source in [`am62p-torizon-boot-source.md`](am62p-torizon-boot-source.md), `meta-toradex-ti@fe6bdf3:conf/machine/verdin-am62p.conf`). That is a TI 6.6 fork with Toradex patches.

**That tree could not be fetched here.** The TI cgit URL answered 503 and the Toradex GitHub path answered 404 on 2026-12-13. Every line below is therefore from **mainline Linux v6.6** (`raw.githubusercontent.com/torvalds/linux/v6.6/...`), with line shifts also checked against **mainline v6.12**. That the TI/Toradex 6.6 tree has the same code in these files is **inferred**. The code is core `/dev/mem` and arm64 memory management, which vendor trees rarely touch. A vendor patch could still change it. The board's own `/proc/config.gz` and the mmap test decide.

Line numbers are v6.6, with v6.12 in brackets where it differs.

## What the board is known to have

- **observed** 2026-12-11 ([`m3-03-am62p-report-2026-12-11.md`](m3-03-am62p-report-2026-12-11.md)): `CONFIG_STRICT_DEVMEM=y`, `IO_STRICT_DEVMEM` unset, `/dev/mem` is `root:kmem` mode 0640. A read-only `mmap` of `/dev/mem` on the DSS register page (an MMIO range) worked as root with `python3`.
- **read from source** ([`m3-03-cache-coherency-source.md`](m3-03-cache-coherency-source.md) (d)): the MCU R5F firmware carve-out (`0x9b900000`, 15 MiB) is `no-map` in the Verdin `reserved-memory` node. The K3 R5 remoteproc driver maps it with `ioremap_wc` while it loads firmware.

## The path of a `/dev/mem` mmap, step by step (read from source)

1. **Open.** `open_port()`, `drivers/char/mem.c:615` [605]: needs `CAP_SYS_RAWIO` (root has it), then `security_locked_down(LOCKDOWN_DEV_MEM)`: refuses only if the kernel is in lockdown mode. Then it sets `f_mapping = iomem_get_mapping()` (mem.c:636). Whether Torizon boots with lockdown on: not known (inferred: no, since the 2026-12-11 observation opened `/dev/mem` and mapped it).
2. **mmap.** `mmap_mem()`, mem.c:355 [343], in this order:
   - the end of the range must fit in `PHYS_MASK`: `valid_mmap_phys_addr_range()`, `arch/arm64/mm/mmap.c:60`. A carve-out at `0x9b900000` is far inside;
   - `private_mapping_ok()`, mem.c:343 (MMU case): always 1;
   - `range_is_allowed()`, mem.c:68 [64], present because `CONFIG_STRICT_DEVMEM=y`: for each page of the range it calls `devmem_is_allowed(pfn)`. One refusal returns `-EPERM` (mem.c:374);
   - `phys_mem_access_prot_allowed()`, mem.c:264: a weak function that returns 1; arm64 does not override it;
   - `phys_mem_access_prot()` sets the attribute, then `remap_pfn_range()` (mem.c:~388).
3. **`devmem_is_allowed()` on arm64.** arm64 selects `GENERIC_LIB_DEVMEM_IS_ALLOWED` (`arch/arm64/Kconfig:143`), so the function is `lib/devmem_is_allowed.c:21` (identical in v6.12):
   - `iomem_is_exclusive(PFN_PHYS(pfn))` true: refuse;
   - `page_is_ram(pfn)` false: **allow**;
   - otherwise (it is RAM): refuse.
4. **`page_is_ram()`**, `kernel/resource.c:486`: true only if the page lies in an `IORESOURCE_SYSTEM_RAM` resource of `iomem_resource` (`walk_system_ram_range`).
5. **`iomem_is_exclusive()`**, `kernel/resource.c:1740` [near 1780 for `resource_is_exclusive`], and `resource_is_exclusive()`, resource.c:1693: walks the resources that overlap the page. A resource blocks the mapping only if it is `SYSTEM_RAM | EXCLUSIVE`, or it is `BUSY` and either `CONFIG_IO_STRICT_DEVMEM` is set or the resource has `IORESOURCE_EXCLUSIVE` (resource.c:1727-1735). `strict_iomem_checks` is 1 when `CONFIG_STRICT_DEVMEM=y` (resource.c:1681).

## How a `no-map` region shows in `/proc/iomem` (read from source)

- The device-tree scan of `reserved-memory` calls `early_init_dt_reserve_memory()` (`drivers/of/fdt.c:479`). With `no-map` it calls `memblock_mark_nomap()` (fdt.c:492). The range stays in `memblock.memory` with the `MEMBLOCK_NOMAP` flag (it is not removed).
- `request_standard_resources()`, `arch/arm64/kernel/setup.c:220` [~205; the nomap branch is at 242 in v6.6, 227 in v6.12]: for every memblock memory region that is nomap it creates a resource named **`reserved`** with flags **`IORESOURCE_MEM` only** (setup.c:242-246). Other regions get `System RAM` with `IORESOURCE_SYSTEM_RAM | IORESOURCE_BUSY` (setup.c:248-250).
- So `/proc/iomem` shows the carve-out as `9b900000-9c7fffff : reserved` (inferred form; not read from the board), without `System RAM`, without `BUSY` and without `EXCLUSIVE`.
- `ioremap_wc` creates no resource. The arm64 `ioremap_wc` is `ioremap_prot(..., PROT_NORMAL_NC)` (`arch/arm64/include/asm/io.h:146`). The K3 R5 driver's own claim (`devm_ioremap_wc`, no `request_mem_region`) is read in [`am62p-r5f-remoteproc-source.md`](am62p-r5f-remoteproc-source.md), not re-read here, so it adds no `BUSY` flag (inferred). Even if it did, `IO_STRICT_DEVMEM` is unset (observed), and `EXCLUSIVE` is not set by remoteproc (inferred).

## The attribute (read from source)

`phys_mem_access_prot()`, `arch/arm64/mm/mmu.c:95` [99], the arm64 version (so the generic one in mem.c:299 is compiled out by `__HAVE_PHYS_MEM_ACCESS_PROT`):

```
if (!pfn_is_map_memory(pfn))        -> pgprot_noncached(vma_prot)
else if (file->f_flags & O_SYNC)    -> pgprot_writecombine(vma_prot)
else                                -> vma_prot (Normal write-back)
```

- `pfn_is_map_memory()`, `arch/arm64/mm/init.c:283` [158] calls `memblock_is_map_memory()`, `mm/memblock.c:1820`, which returns false for a `MEMBLOCK_NOMAP` region. For the carve-out this is **false**, so the first branch is taken and **`O_SYNC` is never looked at**.
- `pgprot_noncached` is `PTE_ATTRINDX(MT_DEVICE_nGnRnE) | PTE_PXN | PTE_UXN` (`arch/arm64/include/asm/pgtable.h:563`). `pgprot_writecombine` is `MT_NORMAL_NC` (pgtable.h:565). `MT_NORMAL_NC` is 2 and `MT_DEVICE_nGnRnE` is 3 (`arch/arm64/include/asm/memory.h:142-143`).

## Prediction (all **inferred** from the source above; the kernel is mainline v6.6 standing in for the TI/Toradex 6.6 tree)

| Question | Prediction | Based on |
|---|---|---|
| Does root's `open("/dev/mem")` succeed? | Yes, unless the kernel is in lockdown or `CONFIG_DEVMEM` is off. Opened on 2026-12-11 (observed), so `CONFIG_DEVMEM=y` holds | mem.c:615; observed 2026-12-11 |
| Is `mmap` of one page of the MCU R5F carve-out **allowed**, no image running? | **Allowed.** `page_is_ram` is false (the region is `reserved`, not System RAM) and `iomem_is_exclusive` is false (no `BUSY`, no `EXCLUSIVE`) | lib/devmem_is_allowed.c:21-27; resource.c:486, 1693-1735; setup.c:242-246 |
| Same while the R5F image runs and remoteproc holds its `ioremap_wc` mapping? | **Allowed**, same reasoning. Only a `request_mem_region` by a driver would change it, and then only with `IO_STRICT_DEVMEM` (unset, observed 2026-12-11) | resource.c:1727-1735 |
| Attribute **with** `O_SYNC` | **Device-nGnRnE** (not Normal-NC) | mmu.c:98-99, init.c:283, memblock.c:1820, pgtable.h:563 |
| Attribute **without** `O_SYNC` | **Device-nGnRnE**, the same. `O_SYNC` has no effect on a `no-map` page | mmu.c:98-101 |
| Is the page executable? | No (`PTE_PXN`, `PTE_UXN`) | pgtable.h:564 |
| An **aligned** 32- or 64-bit load/store on that mapping | Works | Device memory allows aligned accesses (Arm ARM, not read: inferred) |
| An **unaligned** access, or a libc `memcpy` that does one | **Faults**: alignment fault, `SIGBUS` in userspace. On Device memory an unaligned access faults whatever `SCTLR_EL1.A` says. A glibc/musl aarch64 `memcpy` or `memset` can issue overlapping unaligned `ldp`/`stp`, and `memset` of zeros may use `DC ZVA`, which also faults on Device memory. So a `memcpy` into the mapping is **not safe**; use a loop of aligned 32/64-bit volatile stores, or `memcpy` into a normal buffer first | Arm ARM for Device alignment and `DC ZVA` (**not read**, from general knowledge: inferred); libc internals (not read) |
| Is the A53 mapping coherent with the R5F? | Not a caches question for the A53 side: Device-nGnRnE is never cached, so A53 stores go to DDR in order, with no write combining. The R5F-side cache state is a separate matter (design §4) | inferred |
| Does the Device-nGnRnE mapping alias with remoteproc's Normal-NC `ioremap_wc` mapping of the same memory? | Yes: two attributes for one physical page, "mismatched memory attributes" in the Arm ARM. arm64 Linux does not forbid this. For a page the R5F also writes it is within what the design already accepts, but the A53 reads can differ from the program order the R5F saw (for loads/stores to the same location from the same observer the order is kept). Not tested | inferred; Arm ARM not read |

What this means for the design: §5's wish for `O_SYNC` does not change the result. The mapping will be Device-nGnRnE, so the producer must use **aligned** accesses only (open question 2, answer predicted: Device, not Normal non-cacheable). Device-nGnRnE is also slow (every access is a separate bus transaction), which bears on open question 6.

## What the board check should read to confirm or refute

- `/proc/config.gz` if it exists: `CONFIG_DEVMEM`, `CONFIG_STRICT_DEVMEM`, `CONFIG_IO_STRICT_DEVMEM`. A refused mmap with `EPERM` while `STRICT_DEVMEM=y` would point at `range_is_allowed` (page RAM or exclusive); `EINVAL` at `valid_mmap_phys_addr_range` or `phys_mem_access_prot_allowed`; an open error at lockdown or `CONFIG_DEVMEM`.
- `/proc/iomem`: the carve-out should appear as `reserved`, not `System RAM`, and carry no `BUSY` marker.
- The attribute cannot be read from userspace directly. Evidence available to the check: an aligned 32-bit read and write works; an unaligned 32-bit access (`ptr + 1`) gets `SIGBUS` if the page is Device and works if Normal-NC. That is a test of the prediction "unaligned access faults".
- If the page can be read while an image runs, any read must be an aligned 32-bit load; start with reads only.

## Not read or not answered

- The TI/Toradex 6.6 tree itself (unreachable, see above). Toradex patches to `/dev/mem`, `mem.c` or arm64 `mmu.c`: unknown.
- Whether the Torizon kernel runs with lockdown (`security_locked_down`).
- The Arm ARM rules for Device alignment, `DC ZVA` and mismatched attributes: stated from general knowledge only, tagged inferred.
- The K3 R5 remoteproc driver's resource handling was not re-read in this item.
