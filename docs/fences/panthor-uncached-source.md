# What `MAP_UNCACHED` changes on RK3588 Mali-G610: source reading

Plan #460, item `uncached-source`, 2026-12-15. `panthor-timeout-hold-source.md` proposes mapping
the panthor sync word GPU-uncached to tell H1 (stale CPU read) from H2 (stale GPU copy). This page
reads the Linux sources to say what that flag does on RK3588, so the later cached-against-uncached
probe rerun can be read correctly. Nothing was run on a board. No code and no dated page was
changed. This is portability evidence only, with no M1, M2 or M3 claim.

Tags: `read from source` (file:line, kernel below), `inferred` (reasoning from source lines, or
hardware behaviour the source does not show), `not measured` (needs the board).

Kernel: upstream stable `v6.18.65` (commit `4700e3adf3b2`), the base of the NanoPC-T6 kernel
`6.18.65-current-rockchip64`. It was fetched into the dependency cache with a partial `git fetch`
of the tag. Armbian patches and the board's own device tree were not read; claims hold for the
board only as far as its files match upstream (inferred).

Short names: `PT` = `drivers/gpu/drm/panthor/`, `IOP` = `drivers/iommu/io-pgtable-arm.c`,
`DTS` = `arch/arm64/boot/dts/rockchip/rk3588-base.dtsi`.

## Answers in short

| Question | Answer | Tag |
|---|---|---|
| Is the RK3588 GPU IO-coherent? | No, as far as upstream source goes. The `gpu` node has no `dma-coherent`, so panthor sets `coherent = false`, programs `GPU_COHERENCY_NONE`, and uses write-combined CPU maps. Whether the silicon could do ACE-Lite is not shown | read from source (node); inferred (board tree); not measured (board) |
| What does `MAP_UNCACHED` set in the GPU page tables? | It only omits `IOMMU_CACHE`. The PTE gets MAIR index 0 (non-cacheable, `0x44`) and outer-shareable instead of index 1 (write-back, `0xff`) and inner-shareable. The VM's `AS_MEMATTR` register turns index 0 into "inner and outer non-cacheable" | read from source |
| Is the CPU mmap of a panthor BO write-combined or cached? | Write-combined on RK3588, because `map_wc = !coherent`. `MAP_UNCACHED` does not touch it. On a coherent device it would be cached | read from source |
| What do H1 and H2 predict? | Section 5 | inferred |

## 1. Is the RK3588 GPU IO-coherent?

| Point | Source | Tag |
|---|---|---|
| The `gpu` node is `rockchip,rk3588-mali` / `arm,mali-valhall-csf`, `status = "disabled"` in the base file; it has no `dma-coherent` property | `DTS`:449-465 | read from source |
| `rk3588-base.dtsi` contains no `dma-coherent` at all (0 matches); no other `rk3588*` dts file in the tree has one | grep over `arch/arm64/boot/dts/rockchip/rk3588*` | read from source |
| `panthor_gpu_coherency_init()` sets `ptdev->coherent = device_get_dma_attr(dev) == DEV_DMA_COHERENT`; for an OF device that is `of_dma_is_coherent()`, which is true only for a `dma-coherent` property (or a platform default, none on arm64 here) | `PT`panthor_device.c:26-28; `drivers/base/property.c`:993-999; `drivers/of/property.c`:1032-1038; `drivers/of/address.c`:1013-1030 | read from source |
| If coherent, panthor also requires the GPU's `GPU_COHERENCY_FEATURES` ACE-Lite bit, else probe fails with "Coherency not supported by the device" | `PT`panthor_device.c:30-40 | read from source |
| The GPU coherency protocol register is written `GPU_COHERENCY_ACE_LITE` when `coherent`, else `GPU_COHERENCY_NONE` (31) | `PT`panthor_gpu.c:49-53; `PT`panthor_regs.h:113-119 | read from source |
| Page-table walks are coherent only with `coherent`: `.coherent_walk = ptdev->coherent`, and `AS_TRANSCFG_PTW_SH_OS` only if coherent | `PT`panthor_mmu.c:2407, :789-790 | read from source |
| So on the board `coherent == false` unless the Armbian tree adds `dma-coherent` | | inferred |
| Whether the board's live tree has the property, what `GPU_COHERENCY_FEATURES` reads, or whether the interconnect would honour ACE-Lite | `/proc/device-tree` and the register were not read | not measured |

## 2. What memory attribute `MAP_UNCACHED` sets

panthor builds its VM page tables with format `ARM_64_LPAE_S1`, not `ARM_MALI_LPAE`
(`PT`panthor_mmu.c:2414, `alloc_io_pgtable_ops(ARM_64_LPAE_S1, ...)`). The
`ARM_MALI_LPAE` code (`IOP`:1195-1230, its own memattr set) is therefore not used by panthor
(read from source). The Mali-specific part is panthor's own `AS_MEMATTR` translation.

| Step | Source | Tag |
|---|---|---|
| uAPI: `DRM_PANTHOR_VM_BIND_OP_MAP_UNCACHED = 1 << 2`, "Map the memory uncached", valid with `TYPE_MAP` only | `include/uapi/drm/panthor_drm.h`:496-500; accepted flags `PT`panthor_mmu.c:1217-1221, :2086-2089 | read from source |
| `flags_to_prot()` adds `IOMMU_CACHE` **unless** `MAP_UNCACHED` is set. That is the whole effect of the flag in the driver. `NOEXEC` and `READONLY` are independent | `PT`panthor_mmu.c:1008-1020 | read from source |
| io-pgtable, S1 format: with `IOMMU_CACHE` the PTE gets `AttrIndx = ARM_LPAE_MAIR_ATTR_IDX_CACHE` (1); without it no index is set, so `AttrIndx = 0` (`IDX_NC`) | `IOP`:519-526; indices `IOP`:135-138 | read from source |
| Shareability bits in the PTE: `SH_IS` with `IOMMU_CACHE` (non-Mali format, which is the case for `ARM_64_LPAE_S1`), else `SH_OS` | `IOP`:528-537 | read from source |
| MAIR content that the S1 allocator publishes: index 0 = `0x44` (inner and outer non-cacheable), index 1 = `0xff` (write-back, read/write-allocate), index 2 = device `0x04`, index 3 = `0xf4` | `IOP`:1036-1046; values `IOP`:131-134 | read from source |
| panthor does not program that MAIR. `mair_to_memattr()` converts each MAIR byte to a Mali `AS_MEMATTR` byte: if outer or inner is not write-back, the Mali attribute is `INNER_OUTER_NC` + `SH_MIDGARD_INNER` + no alloc. So index 0 (`0x44`) becomes non-cacheable | `PT`panthor_mmu.c:2008-2026 | read from source |
| Index 1 (`0xff`) becomes `INNER_OUTER_WB` + `INNER_ALLOC_EXPL(w=1,r=1)`; since `coherent` is false it gets `SH_MIDGARD_INNER` ("so SH_IS maps to Mali's internal-shareable mode"), with the comment that inner/outer-shareable WB is not allowed on Mali without coherency | `PT`panthor_mmu.c:2027-2042; field values `PT`panthor_regs.h:155-163 | read from source |
| The result is stored in `vm->memattr` at VM creation and written to `AS_MEMATTR` when the VM gets an address space | `PT`panthor_mmu.c:2430, :805, :646 | read from source |
| Net on RK3588: a plain MAP gives "GPU write-back cached, GPU-internal shareable"; with `MAP_UNCACHED` it gives "non-cacheable, outer-shareable PTE bit, Mali NC" | the rows above | read from source |
| What "Mali non-cacheable" does in the GPU L2 and load/store caches (bypass, write-through, or allocate and clean at once) is hardware behaviour. The IOP comment says Mali has "no actual notion of a non-cacheable type" for the `ARM_MALI_LPAE` format (`IOP`:1204-1206), which is a hint that the mapping is best effort | `IOP`:1204-1206 (a format panthor does not use) | inferred; not measured |
| panthor itself relies on the flag for memory the CPU must see at once: its own sync objects (`group->syncobjs`) and the CS ring buffers are created `MAP_NOEXEC | MAP_UNCACHED`; firmware sections with a non-cached mode are also mapped uncached | `PT`panthor_sched.c:3600-3606, :3424-3430, :3455-3461; `PT`panthor_fw.c:603-612 | read from source |
| The firmware code even has a TODO that coherent modes are "mapped to non-cacheable for now", meaning `UNCACHED` is the conservative choice for CPU/GPU shared words | `PT`panthor_fw.c:603-612 | read from source |

## 3. CPU mmap of a panthor BO: write-combined or cached

| Point | Source | Tag |
|---|---|---|
| A new BO is a shmem GEM object with `map_wc = !ptdev->coherent` | `PT`panthor_gem.c:239 | read from source |
| `mmap` of a BO goes through the DRM file's `panthor_mmap` to the GEM mmap, i.e. `drm_gem_shmem_object_mmap`; with `map_wc` it sets `vm_page_prot = pgprot_writecombine(...)`, otherwise leaves the default cached protection | `PT`panthor_drv.c:1473-1560 (`.mmap = panthor_mmap` at :1558); `PT`panthor_gem.c:215; `drivers/gpu/drm/drm_gem_shmem_helper.c`:654-657 | read from source |
| The kernel's own vmap follows the same flag | `drm_gem_shmem_helper.c`:371-372 | read from source |
| For a WC BO, panthor forces a CPU cache flush at creation (via the sg table) so the zeroing is visible to the uncached mapping | `PT`panthor_gem.c:283-295 | read from source |
| So the CPU mapping depends on coherency (WC non-coherent, cached coherent) and **not** on `MAP_UNCACHED`. On RK3588 the CPU view of the sync word is write-combined: a CPU read goes to memory (no CPU cache hit), a CPU write goes to memory through the write buffer | the rows above | read from source; inferred (that WC reads bypass CPU caches on arm64 follows from the Normal-NC memory type, not from a line read here) |
| `fence(SeqCst)` after CPU stream writes (`write_slot` in the harness) orders the stores but cannot clean a GPU cache | `crates/composition-fd/src/panthor.rs` at commit `f5b191bd` (`write_slot`, see the timeout-hold page §4 H2) | inferred |

## 4. What this means for the sync word

| Combination | CPU side | GPU side | Is a GPU store visible to a CPU read? | Tag |
|---|---|---|---|---|
| Cached (today's probe): non-coherent | WC | WB, Mali-internal shareable | Not guaranteed. A GPU `SYNC_SET64` may stay dirty in GPU L2 until a clean (the next job's start-of-job `FLUSH_CACHE2`, an eviction, power-down). The CPU WC read goes to DRAM | inferred (kernel flush at `PT`panthor_sched.c:3106-3130 per the timeout-hold page; cache internals not in source) |
| Cached: a CPU WC write visible to a GPU read? | | | The GPU may hold an older line until a start-of-job flush invalidates it. Matches the observed `cpu-release` non-signal in the earlier runs | inferred; the runs are observed (see the timeout-hold page §2) |
| Uncached sync word | WC (unchanged) | NC | Expected yes both ways: no dirty GPU line to hide a store, no GPU copy to go stale. Hardware behaviour of Mali NC accesses is not in the sources | inferred; not measured |
| Coherent device (not RK3588) | cached | WB with `SH_CPU_INNER`, ACE-Lite | Hardware keeps both views equal; `MAP_UNCACHED` would be unnecessary | read from source for the attribute (`PT`panthor_mmu.c:2038-2042); inferred for the effect |

One scope caveat for the item `fd-uncached-sync` (read from the repository): the probe's sync word
and its command streams share one BO (timeout-hold page §4 H1, `dev`:1136). `MAP_UNCACHED` is per
`VM_BIND` mapping, so an option on that bind makes the streams uncached as well. A separate
uncached page for the sync word would leave the streams cached. The predictions below separate the
two cases.

## 5. What H1 and H2 predict

H1 and H2 are as defined in `panthor-timeout-hold-source.md` §4: H1 = the CPU read of the sync
word is stale, so the probe picks a point the GPU already reached; H2 = the GPU runs a stale copy of
the wait stream (the CPU's WC stores had not reached memory, or an old cache line was run), reads
`NOP`s, and returns from the `CALL` at once. Both produce the same symptom: a job pending at
submit that signals with status 1 about 0.1 ms later. The earlier page names the one-run test:
after a FAIL, read the value again after one more GPU release job (its start-of-job flush cleans
L2); H1 predicts "point = value-after-flush", H2 predicts "point = value-after-flush + 1".

| Run | H1 (stale CPU read) predicts | H2 (stale GPU copy of the stream) predicts | Tag |
|---|---|---|---|
| Cached, as today | The early-FAIL race of 2 in 5 after `destroy-status` (GPU-only last release), `read_value()` lagging the GPU by one, `gpu-release` printing `value=1` where 2 is expected. The FAIL line shows point = value-after-flush | The same early signal, but the value read at the FAIL already equals the true last release, so point = value-after-flush + 1; no lagging `gpu-release` values need to be explained | inferred |
| Uncached, whole shared BO (streams and sync word) | No FAIL: the GPU store is not held in L2, the CPU read sees the latest value; `gpu-release` value is 2 every time | No FAIL: the stream slot is not cached by the GPU either, so no stale copy | inferred. Both disappear, so this run alone cannot tell them apart |
| Uncached, sync word only (streams stay cached) | No FAIL, as above | FAILs persist at about the cached rate, with point = value-after-flush + 1 | inferred. This is the run that separates H1 from H2 |
| `cpu-release` in either uncached run | Not decided by H1 or H2. A CPU write may now reach memory the GPU re-reads, but the kernel has no hook that wakes a blocked wait for a CPU write, and whether CSF re-reads the address by itself is not in the source | not measured. See `panthor-teardown-source.md` §5 for the kernel side |
| A FAIL in the uncached run with a correct point | Contradicts H1 | Supports H2, or a cause outside both (H3 in the timeout-hold page) | inferred |

How to read the rerun:

- A FAIL rate that drops from about 2 in 5 to 0 with only the sync word uncached supports H1.
- A FAIL rate that stays with only the sync word uncached, and a point of value-after-flush + 1 on
  each FAIL, supports H2.
- Because the cached FAIL rate was observed in 5 runs only (timeout-hold page §2), a clean uncached
  result needs enough runs to be significant (inferred; 5 clean runs would occur by chance about 8%
  of the time at a 40% FAIL rate, `0.6^5`).
- The new probe words (`mapping=cached|uncached`, point, value read before and after) must be
  printed, or the two hypotheses cannot be separated afterwards.

## 6. Open points

| Point | Tag |
|---|---|
| Whether the board's live device tree or `GPU_COHERENCY_FEATURES` differs from upstream | not measured |
| How the Mali-G610 L2 and firmware treat NC loads and stores of a `SYNC_SET64` or `SYNC_WAIT64` (write-through or bypass), and whether a CPU write wakes a blocked wait | not measured; no source for it here |
| Whether `SyncScope::System` on the release store already bypasses the cache | not measured |
| Armbian patches to panthor, `io-pgtable-arm.c` or the dts | not read |

No address, host name or credential is in this page.
