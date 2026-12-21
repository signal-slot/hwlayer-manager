# panthor and the cpu-release path: Linux `v6.18.65` against `v6.18.55` (source reading)

Plan #477, item `panthor-6-18-65-source`, 2026-12-21. Host only. No board was used. This page
asks one question: does a kernel difference between the first NanoPC-T6 (`6.18.55`) and the
NanoPC-T6-2 (`6.18.65`) explain anything between their cpu-release separation pages? It reads the
stable tree at both tags. It does not edit the earlier panthor pages.
This is portability evidence only. It makes no M1, M2 or M3 claim.

Pages compared:
[`T6, 2026-12-19`](panthor-cpu-release-separation-nanopc-t6-2026-12-19.md),
[`T6-2, 2026-12-20`](panthor-cpu-release-separation-nanopc-t6-2-2026-12-20.md); the driver read
they rely on is [`panthor-cpu-release-source.md`](panthor-cpu-release-source.md) (`v6.18.55`).

Tags:

- `read from source (A)`: Linux `v6.18.55`; `read from source (B)`: Linux `v6.18.65`. Both were
  fetched on 2026-12-21 as shallow (depth 1) tags from a public mirror of the stable tree
  (kernel.org answered HTTP 502 on that day). The two tag commits are `725bd2f3c81d` (A) and
  `4700e3adf3b2` (B). A shallow fetch has no history, so **commit ids and messages of the
  individual changes are not known** (not measured); every row below is a tag-to-tag file diff
  (`git diff v6.18.55 v6.18.65`). Line numbers are given as `A:line / B:line`.
- `observed 2026-12-19` / `observed 2026-12-20`: quoted from the two board pages and their
  `environment.txt` and `dt-dma-coherent.txt`.
- `inferred`: a conclusion drawn here, not shown by a source line.

## 1. Short answer

- **Between the two board pages the results are the same, so there is almost nothing to explain**
  (observed 2026-12-20). All 12 sets give the same result on both kernels, 40 `no` and 20 `yes` in
  60 runs. The one recorded difference is a sysfs reading: `cached-gpuwrite-settle500-2` read
  `rpm_before=suspended` on `6.18.65`, where the other runs read `resuming`. The run still gave
  `yes`.
- **No hunk between the tags touches the cpu-release path** (read from source (A) and (B)): the
  panthor scheduler's wait evaluation, the GPU's cache flush in the job wrapper, the sync-word
  mapping flags, `drm_gem_shmem_helper.c`, `drm_syncobj.c`, `drivers/dma-buf`, the DRM scheduler,
  `drivers/gpu/drm/drm_gem.c` and the arm64 cache and DMA-mapping files are byte-identical
  between the tags (section 3).
- **The only hunks that sit near it** are lock-flavour changes in `panthor_sched.c` job-fence
  paths, a GPU soft-reset lock, a VM-bind range check, and generic runtime-PM, rockchip IOMMU and
  pm-domain fixes. None changes whether a CPU write to the sync word ends a `SYNC_WAIT64`
  (inferred from section 2). One of them, the runtime-PM supplier change, is the only one that
  could touch the `suspended` versus `resuming` reading; it is judged unlikely (section 2, row 9).
- **Not read:** the Armbian rockchip64 patch set on top of stable, the DT, the firmware and the
  board's userspace. Both boards run kernels named `*-current-rockchip64` (observed 2026-12-19 and
  2026-12-20 in `environment.txt`). The Armbian patches were **not fetched or read**, so a
  difference there is neither found nor excluded (not measured).

## 2. Hunks that differ between the tags

All rows: read from source (A) and (B). The last column is the verdict on whether the hunk can
explain a difference between the two pages (the verdict itself is inferred).

| # | File | Lines A / B | Change | Verdict |
|---|---|---|---|---|
| 1 | `drivers/gpu/drm/panthor/panthor_sched.c`, `group_sync_upd_work` | 2993 (A: `spin_lock`) / 2993 (B: `scoped_guard(spinlock_irqsave, ...)`) | The `fence_ctx.lock` around the walk over `in_flight_jobs` becomes `spinlock_irqsave`. The seqno compare and `dma_fence_signal_locked` are unchanged. The user's sync word is not read here | Cannot explain. Job-fence signalling only; the wait word is read only in `panthor_queue_eval_syncwait` (unchanged) |
| 2 | same file, `queue_run_job` | 3247 / 3246 | `in_flight_jobs` insertion under `spinlock_irqsave`. The ring write, `wmb()` and doorbell code are unchanged | Cannot explain. Same lock flavour change, no ordering change on the ring |
| 3 | same file, `cs_slot_process_fault_event_locked` and `group_term_post_processing` | 1430 / 1430, 2107 / 2106 | Same lock change, on fault and group-termination paths | Cannot explain. The runs had no fault (the only dmesg lines were the 5 `job timeout` lines of `timeout-hold`, observed 2026-12-20) |
| 4 | same file, `panthor_group_create` | none / 3550 | New check: `queues.count > sched->cs_slot_count` returns `-EINVAL` | Cannot explain. The probe makes a 2-queue group; `cs_slot_count` was not read from the board (not measured), so this is argued from the group being created in all 60 runs (observed 2026-12-20) |
| 5 | same file, `panthor_group_destroy` | 3671 / 3676 | The mark check and the erase of the xarray entry become atomic (`xa_lock`, `__xa_erase`) | Cannot explain. Affects racing create and destroy only. The probe's recreate in `finish()` is sequential |
| 6 | `drivers/gpu/drm/panthor/panthor_gpu.c`, `panthor_gpu_soft_reset` | 337 (B only) | `pending_reqs = 0` is now written under `reqs_lock` | Cannot explain. No GPU reset was seen in either session (the dmesg files hold only job timeouts, observed 2026-12-19 and 2026-12-20) |
| 7 | `drivers/gpu/drm/panthor/panthor_mmu.c` | new field 316 (B); set 2391 (B); check 2480 (B) | VM bind rejects a map that overlaps the reserved kernel VA range (`user_va_range`) | Cannot explain. The probe maps one page at a fixed low GPU VA; all binds succeeded (observed 2026-12-20). The map attributes (`MAP_UNCACHED` and the default write-back) are not touched |
| 8 | `drivers/gpu/drm/panthor/panthor_hw.c` | 30 (B) | Model name for product id `11,2`: `> 10` becomes `>= 10` | Cannot explain. A name string; this GPU is a G610 (`gpu_id=0xa8670005`, observed 2026-12-19 and 2026-12-20) |
| 9 | `drivers/base/power/runtime.c`, `__rpm_put_suppliers` and `rpm_suspend_suppliers` | B: 346, 367 (A: neither guard) | Suppliers are released, or asked to idle, only through links that carry `DL_FLAG_PM_RUNTIME` | Unlikely. It changes how a **supplier** of the GPU device is idled (for example a power domain or clock provider). The GPU's own 50 ms autosuspend delay is the same in both (`panthor_device.c`:276-277 in A and B, and `power/autosuspend_delay_ms=50` in both `dt-dma-coherent.txt`). Whether the GPU device has links without that flag was not read (not measured). It is the only hunk that could touch the one observed difference (`suspended` versus `resuming`), and that difference is explained more simply by the timing of the sysfs read, as the T6-2 page already says |
| 10 | `drivers/pmdomain/rockchip/pm-domains.c`, `rockchip_pd_attach_dev`, `rockchip_pm_add_one_domain`, `rockchip_pm_add_subdomain` | B: 731-745, 826, 1002 | Clock lookup errors other than "no entry" now fail attach; error paths put clocks; the sub-domain error is returned | Cannot explain on its own. It changes failure handling. Both boards got a working GPU (`status=okay`, runs passed) |
| 11 | `drivers/iommu/rockchip-iommu.c` | B: 423-436 (stale fault acknowledged before stall), 982-1070 (extra `old` argument) | Acknowledge a stale page-fault bit before `ENABLE_STALL`; API plumbing | Cannot explain. This is the SoC's IOMMU for other masters. The GPU in this SoC reaches memory through its own MMU (inferred from `panthor_mmu.c`, which owns the GPU page tables) |
| 12 | `drivers/iommu/iommu.c`, `kernel/dma/swiotlb.c` | B: attach callback gains `old`; `default_swiotlb_limit` returns the pool end unless the pool can grow | API plumbing; a limit value | Cannot explain. No bounce buffer is part of a coherent-less GPU mapping done by the panthor VM (inferred) |
| 13 | `arch/arm64/mm/mmu.c`, `contpte.c`, `mmap.c`, `proc.S`; `mm/mmap.c` | `mmu.c` B:1182-1195 | Linear-map range rounded inward at `no-map` boundaries; TLB range argument fix; contpte invalid-PTE handling; physical-address range check; SME `TPIDR2` save across suspend; `dup_mmap` locking | Cannot explain. None is a cache-maintenance or memory-attribute change for a write-combined user mapping. `mmu.c` is not the path of the CPU mapping's attributes (`pgprot_writecombine` comes from the shmem helper, unchanged) |

## 3. Files read and found identical between the tags

Read from source (A) and (B) by `git diff --stat v6.18.55 v6.18.65 -- <path>` giving no output:

- `drivers/gpu/drm/drm_gem_shmem_helper.c` and `include/drm/drm_gem_shmem_helper.h`;
- `drivers/gpu/drm/drm_syncobj.c`, `drivers/gpu/drm/drm_gem.c`, `drivers/gpu/drm/drm_gpuvm.c`;
- `drivers/dma-buf/` and `include/linux/dma-fence*.h`;
- `drivers/gpu/drm/scheduler/`;
- `include/uapi/drm/panthor_drm.h`;
- the rest of `drivers/gpu/drm/panthor/`: `panthor_device.c` (autosuspend 50 ms, lines 276-277 in
  both), `panthor_gem.c`, `panthor_fw.c`, `panthor_heap.c`, and the parts of
  `panthor_sched.c` and `panthor_mmu.c` not listed in section 2. This includes
  `prepare_job_instrs` (start-of-job `FLUSH_CACHE2` only), `panthor_queue_eval_syncwait`,
  `sync_upd_work`, `tick_work` and the `MAP_UNCACHED` handling of `VM_BIND`;
- `drivers/iommu/io-pgtable-arm.c` (the GPU's page-table attribute encoding);
- `arch/arm64/mm/cache.S`, `dma-mapping.c`, `flush.c`, `pageattr.c`, and `kernel/dma/` apart from
  the `swiotlb.c` hunk in row 12;
- `drivers/clk/rockchip/`, `drivers/devfreq/`, `drivers/soc/rockchip/`.

Consequence (inferred): the source argument of
[`panthor-cpu-release-source.md`](panthor-cpu-release-source.md) (kernel never sees a CPU write;
only a start-of-job flush; sync word mapping from `VM_BIND` flags) holds on `v6.18.65` as written,
except for the line numbers in `panthor_sched.c`, which shift by at most 1 before line 3000, 2
after (`group_sync_upd_work` 2975 to 2974, `queue_run_job` 3197 to 3196, `panthor_group_destroy`
3661 to 3662).

## 4. What a kernel difference cannot explain

| Question | Why a kernel difference does not answer it | Tag |
|---|---|---|
| Any difference in results between the pages | There is none apart from one sysfs read of the runtime status (section 1) | observed 2026-12-20 |
| Board or DT differences | `dma-coherent` is **absent** on the GPU node on both boards, with the same compatible string and the same `power/autosuspend_delay_ms=50`. So both map the sync word through the non-coherent path. A DT difference is not seen here for those properties; other DT properties (clocks, IOMMU, power domains) were not captured, so they are not measured | observed 2026-12-19 and 2026-12-20 |
| GPU and firmware | Same `gpu_id=0xa8670005` and `csf_id=0x40a0412` on both | observed 2026-12-19 and 2026-12-20 |
| Firmware behaviour on a CPU write to a blocked wait | There is no firmware source here, on either tag. A kernel diff cannot say if the CSF firmware polls the address again | inferred |
| Armbian patches | Both are `current-rockchip64` kernels. The patches are not read (section 1) | not measured |
| Harness build | The T6 run used `befc090c`, the T6-2 run `f2f5f4c5`. The T6-2 page states the `panthor-probe` paths did not change between them | observed 2026-12-20 |
| Timing readings (`signal_ms`, `then_gpu_signal_ms`) | Both pages read single-run values in the same ranges (about 0.9 to 2.3 ms). Nothing in the diff changes a delay | observed 2026-12-19 and 2026-12-20 |
| `rpm_before=suspended` against `resuming` in one run | Read from the GPU device's sysfs just before the write; whether the reading came before the resume started is a timing matter | inferred |

## 5. Verdict per difference between the T6 and T6-2 pages

| Difference between the pages | Kernel hunk that could explain it | Verdict |
|---|---|---|
| None in any `cpu-release` result (all 12 sets equal) | none | Nothing to explain (observed 2026-12-20). The `v6.18.65` source does not contradict the `v6.18.55` reading (read from source) |
| `cached-gpuwrite-settle500-2`: `suspended` instead of `resuming` | row 9 at most | Not explained by a source difference; most simply a sysfs read timing (inferred) |
| Different harness commit | not a kernel matter | Out of scope (section 4) |

## 6. Open points (none is a claim)

- Fetching the Armbian rockchip64 patch series for both kernel builds and diffing them is the one
  step that could still show a kernel-side difference. Not done (not measured).
- A full-history clone of the stable tree would give the change ids and messages for rows 1 to 13.
  Not done (not measured).
