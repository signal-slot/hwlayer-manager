# panthor `cpu-release`: why a CPU write can leave the wait job pending (source reading)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Plan #469, item `cpu-release-source`, 2026-12-19. Host-only. Nothing was run on a board for this
page. It traces the `cpu-release` check of `drm-harness panthor-probe` through this repository and
through the panthor driver, then ranks the possible reasons for `signalled=no`. For each reason it
names the board observation that would confirm or refute it, using the panthor pages already in
`docs/fences/`. The dated board page that matches this reading against new T6 runs belongs to the
item `cpu-release-investigation`, not to this page.
This is portability evidence only. It makes no M1, M2 or M3 claim.

Tags:

- `read from source (repo)`: this repository at commit `8747f677`. `probe` =
  `tools/drm-harness/src/panthor_probe.rs`, `dev` = `crates/composition-fd/src/panthor.rs`.
- `read from source (v6.18.55)`: Linux stable tag **`v6.18.55`**, the first NanoPC-T6's kernel.
  Single files fetched on 2026-12-19 from the stable tree's `plain/` view at that tag. `PT` =
  `drivers/gpu/drm/panthor/`, `sched` = `drivers/gpu/drm/scheduler/`. Line numbers are those of
  `v6.18.55` unless a row says otherwise.
- `read from source (v6.18)`: mainline tag `v6.18`, fetched from
  `raw.githubusercontent.com/torvalds/linux/v6.18/...`. Section 4 maps its line numbers.
- `observed`: quoted from a dated board page (the page and its date are named). Nothing new was
  observed for this page.
- `inferred`: not shown directly by a source line. This covers firmware behaviour, GPU cache
  behaviour, and conclusions drawn from several lines.

## 1. Short answer

- **Most likely cause (H1):** the GPU reads the sync word through its own L2 cache. With the
  default `VM_BIND` the GPU maps the buffer write-back and the device is not coherent, so its L2
  does not snoop the CPU. The CPU writes the word through a write-combined mapping straight to
  memory.
  - The CPU write is lost when the GPU still holds the word, either as a dirty line from the
    previous `SYNC_SET64` or as a clean copy that went stale.
  - The attributes are read from source. The cache behaviour is inferred.
  - The board record fits this:
    - `signalled=no` only ever happened with the cached mapping, after the GPU had written the
      word earlier in the same process.
    - With `--uncached-sync` the CPU write ended the wait 5 times in 5.
    - As the first check of a process it ended the wait 2 times in 2.
- **Second cause, which cannot be decided yet (H2):** nothing wakes a queue that is already
  blocked when the CPU writes.
  - Read from source: the kernel has no hook for a CPU write.
  - Inferred: whether the CSF firmware polls the address again is not in any source.
  - Every `signalled=yes` so far came within 1.006 ms of the write. That is within the
    submit-to-run time of a job, so none of them shows the firmware noticing a write that came
    *after* the queue had blocked.
- **Something that adds to H1 and H2 (H3):** within the 2000 ms window the GPU can runtime-suspend
  (50 ms autosuspend).
  - Read from source: once suspended, the kernel moves an unblocked MEDIUM-priority group to the
    runnable list without a tick, so nothing starts it again before the next submit.
- **Refuted by the record or by the source:**
  - a group that timed out (H5);
  - the harness sampling too early (H6).
- **Possible, but argued against by the uncached runs (H4):** the previous check's cleanup GPU
  release lands after the CPU write and overwrites it.

## 2. The `cpu-release` path in this repository

### 2.1 Setup that decides the mapping (`Producer::open_with`)

| Step | What the code does | Where | Tag |
|---|---|---|---|
| Buffer | One 4096-byte BO (`BO_CREATE`, no flags). The sync object is at offset 0 (`u64 seqno`, `u32 status`, pad). The stream slots (64 bytes each) follow in the **same page** | `dev`:1159-1164 (`BO_CREATE`); layout constants `dev`:139-155 | read from source (repo) |
| GPU mapping | One synchronous `VM_BIND` of the whole page at `BO_GPU_VA`. Flags: `MAP` alone by default, or `MAP \| DRM_PANTHOR_VM_BIND_OP_MAP_UNCACHED` with `--uncached-sync` (`ProducerOptions::uncached_sync`) | `dev`:1166-1186; option parsed at `probe`:230 | read from source (repo) |
| CPU mapping | `BO_MMAP_OFFSET`, then `mmap(NULL, 4096, PROT_READ \| PROT_WRITE, MAP_SHARED, fd, offset)`. The option does not change the CPU mapping | `dev`:1188-1193, `Mapping::new` `dev`:1001-1027 | read from source (repo) |
| Initial value | Volatile stores of 0 to the seqno and the status word, with no fence or flush after them | `dev`:1194-1195 | read from source (repo) |
| Group | Two queues: queue 0 takes wait jobs and queue 1 takes release jobs. Priority `MEDIUM` | `dev`:1237-1262, `GROUP_PRIORITY_MEDIUM` `dev`:129 | read from source (repo) |

### 2.2 The wait job

| Step | What the code does | Where | Tag |
|---|---|---|---|
| Point | `run_check` takes `dev.next_point()`. Since commit `4c765bd5` (2026-12-15) that is the `Recorded` wrapper's highest submitted or released value + 1, not the CPU read | `probe`:513, `Recorded` `probe`:300-349 | read from source (repo) |
| Stream | `MOVE48 r0, sync_va`, `MOVE64 r2, point-1`, `SYNC_WAIT64` with condition `Greater` and no error reject. The stream is written into a wait slot of the same BO by volatile stores, followed by `fence(SeqCst)` | `cs::wait_stream` `dev`:831-837; `write_slot` `dev`:1264-1273 | read from source (repo) |
| Submit | `GROUP_SUBMIT` on queue 0 with `latest_flush: 0`, so the kernel's start-of-job flush is never skipped (`include/uapi/drm/panthor_drm.h`:857-863: "If you want the cache flush to happen unconditionally, pass a zero here"). The signal op goes to a new syncobj, which is exported as a `sync_file` and then destroyed | `dev`:1277-1309, `wait_job` `dev`:1356-1382 | read from source (repo); uapi read from source (v6.18.55) |

### 2.3 The `cpu-release` check itself

| Step | What the code does | Where | Tag |
|---|---|---|---|
| Pending check | `pending_first`: one `SYNC_IOC_FILE_INFO` with zero wait. If the fence has already ended, the check stops with `ended_before_release=yes` | `probe`:539-555, `probe`:625-627 | read from source (repo) |
| The write | `release_cpu(point)`: one `write_volatile` of the 64-bit value at offset 0, then `std::sync::atomic::fence(SeqCst)` (a `dmb ish` on arm64). There is no `msync`, no cache maintenance, no ioctl and no GPU job. The CPU side has nothing to flush anyway: the CPU mapping is write-combined on this board (section 3.6) | `dev`:1399-1402, `Mapping::write_u64` `dev`:1044-1049 | read from source (repo); the arm64 barrier choice is inferred |
| The printed `value` | `read_value()` (a volatile load) runs **right after** the write and before any wait. Normally a load that follows the store returns the stored value, so `value=3` says nothing about what memory or the GPU holds later | `probe`:630 | read from source (repo); the load-after-store reading is inferred |
| Wait and sampling | `wait(fence, CPU_RELEASE_BOUND)` with a bound of **2000 ms**. The loop reads the status with `SYNC_IOC_FILE_INFO` and, while it is pending, `poll(POLLIN)` on the `sync_file` for the time left; it reads the status again after every wake (EINTR included). A signal at any moment in the 2000 ms ends the wait. It is not sampled once at the end | `probe`:73, `probe`:377-396, `probe`:631 | read from source (repo) |
| Result words | Status 1 gives `signalled=yes signal_ms=<from the write> value=<read after write>`. Status 0 after 2000 ms gives `signalled=no within_ms=2000 value=<read after write>`. A GPU `SYNC_SET64` release of the same point on queue 1 then follows, waited up to `RELEASE_WAIT` = 1000 ms: status 1 prints `then_gpu_signal_ms=<from that submit> status=1`. Both outcomes are `PASS` (the result is data, not a failure) | `probe`:631-683, `RELEASE_WAIT` `probe`:69 | read from source (repo) |
| After the check | `finish()`: if the group is usable, **another** `release_gpu(point)` (a `SYNC_SET64` job with no fence, not waited for). Then it waits for the check's fence, destroys and recreates the group if that fence is still pending, and recreates it if it is unusable | `probe`:449-471 | read from source (repo) |

### 2.4 What runs before `cpu-release` in `--checks all`

The order is `hold`, `gpu-release`, `cpu-release`, ... (`CHECKS`, `probe`:38-61).

| Before `cpu-release` | GPU writes to the sync word | Where | Tag |
|---|---|---|---|
| `hold` (point 1) | the cleanup `SYNC_SET64(1)` from `finish` | `probe`:449-455 | read from source (repo) |
| `gpu-release` (point 2) | `SYNC_SET64(2)` (the check), then the cleanup `SYNC_SET64(2)` from `finish`. The cleanup job is queued with no fence and the probe does not wait for it to run | `probe`:582-622, :452 | read from source (repo) |
| `cpu-release` (point 3) | the wait job is submitted and the CPU writes 3, a few ioctls after the cleanup `SYNC_SET64(2)` was submitted on queue 1 | as above | read from source (repo); "a few ioctls" is inferred |

When `cpu-release` is the first check of a process (`--checks cpu-release` or
`--checks cpu-release,timeout-hold`), the GPU has written nothing to the word before it. The
harness's own fence source (`--fence-source panthor`) never uses the CPU write: it releases with
`release_gpu` only (`tools/drm-harness/src/fence_source.rs`:560-569).

## 3. Kernel side at v6.18.55

### 3.1 How a job's commands reach the firmware

| Point | Source | Where | Tag |
|---|---|---|---|
| The kernel wraps every job in its ring buffer, in this order: `MOV32` of `latest_flush`; `FLUSH_CACHE2` clean+invalidate of all caches (kernel comment "clean_inv_all", immediate 0x233); `WAIT` for that flush; `CALL` of the user stream; `SYNC_ADD64` (system scope, error propagation) of 1 on the group's kernel syncobj for this queue; `ERROR_BARRIER` | `prepare_job_instrs` | `PT`panthor_sched.c:3103-3160 | read from source (v6.18.55) |
| So the only GPU cache maintenance tied to a job is at its **start**, before its `CALL`. Nothing cleans or invalidates after the `CALL` or after a user `SYNC_SET64` | the sequence above | `PT`panthor_sched.c:3106-3155 | read from source (v6.18.55) |
| The kernel's own syncobjs (whose seqno ends the job fence) and the ring buffers are mapped `MAP_NOEXEC \| MAP_UNCACHED` | `group_create_queue`, `panthor_group_create` | `PT`panthor_sched.c:3427-3431 (ring), :3457-3462, :3599-3606 (syncobjs) | read from source (v6.18.55) |
| `queue_run_job`: write the ring, `wmb()`, advance `insert`. For a resident group, ring the queue doorbell (:3285). For a group without a CSG slot, call `group_schedule_locked` (:3271), which queues a tick. In both cases this runs in the drm_sched work item after `GROUP_SUBMIT` has returned | `queue_run_job` | `PT`panthor_sched.c:3197-3306; `group_schedule_locked` :2608-2659 | read from source (v6.18.55) |

### 3.2 How a blocked `SYNC_WAIT` becomes visible to the kernel

| Point | Source | Where | Tag |
|---|---|---|---|
| When a queue is programmed on a slot, the kernel sets `CS_IDLE_SYNC_WAIT` among its requests. Reading the flag name: a stream blocked on `SYNC_WAIT` counts as idle for the CSG's idle state | `cs_slot_prog_locked` | `PT`panthor_sched.c:1066-1096 (:1083-1091) | read from source (v6.18.55); the meaning of the bit is inferred from its name and `PT`panthor_fw.h:41 |
| The kernel learns that a queue is blocked only from a `CSG_STATUS_UPDATE`. The tick requests one for every resident group, and a group suspend also produces one. `cs_slot_sync_queue_state_locked` then, for `CS_STATUS_BLOCKED_REASON_SYNC_WAIT`: puts the group on `sched->groups.waiting`; sets `blocked_queues` only if no scoreboard entry is pending; copies the wait pointer, the reference and the condition (`GT`, 64-bit) | tick request; status processing | `PT`panthor_sched.c:2068-2070, :1890-1893, :1164-1212 | read from source (v6.18.55) |
| `CSG_SYNC_UPDATE`, `CSG_IDLE` and `CSG_PROGRESS_TIMER_EVENT` arrive as CSG interrupts. `CSG_IDLE` queues an immediate tick. `CSG_SYNC_UPDATE` calls `csg_slot_sync_update_locked`, which queues the group's `sync_upd` work (job fences) **and** the scheduler's `sync_upd_work` (wait evaluation) | `sched_process_csg_irq_locked` | `PT`panthor_sched.c:1680-1737 (:1715-1716 idle, :1731-1732 sync update), :1629-1642, :1644-1656 | read from source (v6.18.55) |
| Which firmware actions raise `CSG_SYNC_UPDATE` (a user `SYNC_SET64`, the kernel's job-final `SYNC_ADD64`, both) is decided by firmware, and there is no firmware source here | | | inferred |

### 3.3 The sync update path (`sync_upd`)

| Point | Source | Where | Tag |
|---|---|---|---|
| **Job fences** are signalled by `group_sync_upd_work`. It compares each in-flight job's fence seqno with the seqno that the job-final `SYNC_ADD64` wrote into the group's kernel syncobj (uncached kernel BO, `kmap`). The user's sync word is never read here | `group_sync_upd_work` | `PT`panthor_sched.c:2975-3014 | read from source (v6.18.55) |
| The user's wait word is read by the kernel only in `panthor_queue_eval_syncwait`, from the BO found by GPU VA and vmapped once. Its only caller is `sync_upd_work` | `panthor_queue_eval_syncwait`, `panthor_queue_get_syncwait_obj` | `PT`panthor_sched.c:2506-2533, :868-898 | read from source (v6.18.55) |
| `sync_upd_work` walks `groups.waiting`. For each blocked queue it evaluates `value > ref` (`GT`). It clears the satisfied queues from `blocked_queues`. **Only for a group with no CSG slot** does it move the group to `runnable[prio]`, and only for `PANTHOR_CSG_PRIORITY_RT` does it queue an immediate tick. For a resident group it changes bookkeeping only: no doorbell, no firmware request, no fence | `sync_upd_work` | `PT`panthor_sched.c:2535-2578 (:2560-2569, :2576-2577) | read from source (v6.18.55) |
| `sync_upd_work` is queued from exactly four places: a `CSG_SYNC_UPDATE` (:1655), a slot suspended by `panthor_sched_suspend` (:2837), the end of group termination (:2119) and after a GPU reset (:2935). No CPU write, ioctl, timer or tick queues it | call sites | `PT`panthor_sched.c:1655, :2837, :2119, :2935 | read from source (v6.18.55) |
| While a reset is pending or in progress, `sched_queue_work` and `sched_queue_delayed_work` do nothing | macros | `PT`panthor_sched.c:741-768 | read from source (v6.18.55) |
| **Conclusion for a CPU write:** the kernel has no path that notices it. With the group resident, the wait ends only if the firmware re-reads the address by itself. With the group off its slot, it ends only after an unrelated `sync_upd_work`, and then a tick or event that starts the group again | the rows above | | read from source (v6.18.55) for the kernel; firmware inferred |

### 3.4 Tick, idle, runtime PM and rescheduling

| Point | Source | Where | Tag |
|---|---|---|---|
| Tick period 10 ms. With one active group the tick stops (`stop_tick`, `resched_target = U64_MAX`). Ticks then come only from events (CSG idle, submit, destroy, timeout, resume, reset) | scheduler init, `tick_ctx_update_resched_target` | `PT`panthor_sched.c:4024, :2354-2373, :1986-1990 | read from source (v6.18.55) |
| A resident group counts as idle when its slot's `idle` bit (from firmware status) is set. A blocked group is therefore idle, and the tick keeps it on its slot only through the "pick idle groups" pass, which runs when slots are free | `group_is_idle`, `tick_work` | `PT`panthor_sched.c:1928-1938, :2457-2465 | read from source (v6.18.55) |
| When every picked group is idle, the tick drops the scheduler's runtime-PM reference (`pm_runtime_put_autosuspend`). `queue_run_job` takes one again only for a queue that is not blocked. The autosuspend delay is **50 ms** | `tick_work`, `queue_run_job`, device init | `PT`panthor_sched.c:2472-2476, :3286-3290; `PT`panthor_device.c:276-277 | read from source (v6.18.55) |
| `panthor_sched_suspend` (runtime suspend) does the following: asks every resident group to `CSG_STATE_SUSPEND`; **cleans** L2 and LSC (`panthor_gpu_flush_caches(ptdev, CACHE_CLEAN, CACHE_CLEAN, 0)`, which writes dirty lines back to memory); calls `csg_slot_sync_update_locked` for each suspended slot (so `sync_upd_work` runs); unbinds the group and puts it on `groups.idle` | `panthor_sched_suspend` | `PT`panthor_sched.c:2751-2872 (:2827 clean, :2837 sync update) | read from source (v6.18.55) |
| Runtime resume calls `panthor_sched_resume`, which queues an immediate tick. Resume needs a runtime-PM get, for example from `queue_run_job` or `tick_work`. Polling a `sync_file` or `GROUP_GET_STATE` do not take one | `panthor_sched_resume` | `PT`panthor_sched.c:2745-2749; `queue_run_job` :3219 | read from source (v6.18.55); "the ioctls named take no PM reference" is from the files read, not a full survey |
| **So**, if the GPU suspended during the 2000 ms: a CPU value that the kernel can see in memory would unblock the group at suspend time (`sync_upd_work`), but a MEDIUM group would then wait on `runnable` with no tick and no device resume until the next submit | the rows above | | read from source (v6.18.55); that the board suspended is inferred |

### 3.5 drm_sched job timeout

| Point | Source | Where | Tag |
|---|---|---|---|
| Each panthor queue has its own `drm_gpu_scheduler` with `.timeout = msecs_to_jiffies(JOB_TIMEOUT_MS)`, where `JOB_TIMEOUT_MS` = 5000 | `group_create_queue` | `PT`panthor_sched.c:91, :3398 | read from source (v6.18.55) |
| The timer starts or restarts in `drm_sched_job_begin` when a job is popped to run (`mod_delayed_work`). It is suspended and resumed around slot waits, but **a blocked queue keeps its timer running**, on or off its slot | `sched_main.c`, `cs_slot_reset_locked`, `queue_run_job` | `sched`sched_main.c:403-410, :461-499, :501-509; `PT`panthor_sched.c:1122-1129, :3265-3269, :1092-1095 | read from source (v6.18.55) |
| On expiry, `queue_timedout_job` logs `job timeout`, sets `group->timedout` and terminates the group. Its fences end with `-ETIMEDOUT`, and `GROUP_SUBMIT` on the group is then refused | `queue_timedout_job` | `PT`panthor_sched.c:3309-3341; error choice :2097-2102 | read from source (v6.18.55) |
| The 2000 ms `cpu-release` bound is under the 5000 ms timer of the wait job, which started no earlier than its own submit | the rows above | | inferred from the source |

### 3.6 Cacheability of the BO, CPU side and GPU side

| Point | Source | Where | Tag |
|---|---|---|---|
| `ptdev->coherent` comes from the device's DMA attribute (`dma-coherent` in the device tree). Without it, the GPU coherency protocol is set to `NONE` | `panthor_gpu_coherency_init`, `panthor_gpu_coherency_set` | `PT`panthor_device.c:26-42; `PT`panthor_gpu.c:48-52 | read from source (v6.18.55) |
| The upstream RK3588 `gpu` node (`compatible = "rockchip,rk3588-mali", "arm,mali-valhall-csf"`) has no `dma-coherent` property | device tree | `arch/arm64/boot/dts/rockchip/rk3588-base.dtsi`:449-465 | read from source (v6.18.55); the board's own DT (Armbian) was not read |
| **CPU:** every panthor BO has `map_wc = !coherent`. A user `mmap` goes through `drm_gem_shmem_object_mmap` → `drm_gem_shmem_mmap`, which sets `pgprot_writecombine` when `map_wc`. The kernel's `vmap` (used by `panthor_queue_eval_syncwait`) is write-combined too. On a non-coherent device, the CPU reads and writes the sync word as Normal non-cacheable memory: no CPU cache, only the write buffer | `panthor_gem_create_object`, shmem helper | `PT`panthor_gem.c:239, :215; `drivers/gpu/drm/drm_gem_shmem_helper.c`:622-659 (:656-657), :371-372 | read from source (v6.18.55); the Normal-NC behaviour on arm64 is inferred |
| **GPU:** `flags_to_prot` adds `IOMMU_CACHE` unless `MAP_UNCACHED`. `mair_to_memattr` turns the cacheable attribute into write-back with `SH_MIDGARD_INNER` (Mali-internal shareability) when the device is not coherent. The kernel comment: inner/outer shareable "aren't allowed for WB memory when coherency is disabled". So by default the GPU caches the sync word in its L2 and does not snoop the CPU | `flags_to_prot`, `mair_to_memattr` | `PT`panthor_mmu.c:1005-1021, :2005-2044 (:2026-2036) | read from source (v6.18.55); "does not snoop" is inferred from coherency `NONE` |
| With `MAP_UNCACHED` the GPU attribute is non-cacheable. What Mali does internally for NC accesses is not in source | `flags_to_prot` | `PT`panthor_mmu.c:1012-1013 | read from source (v6.18.55); hardware inferred ([`panthor-uncached-source.md`](panthor-uncached-source.md) §2) |
| The `latest_flush: 0` in `dev`:1299 makes the start-of-job `FLUSH_CACHE2` unconditional, so every job (wait or release) starts by writing back dirty lines and invalidating L2 and LSC | uapi doc, `prepare_job_instrs` | `include/uapi/drm/panthor_drm.h`:857-863; `PT`panthor_sched.c:3106-3130 | read from source (v6.18.55) |

### 3.7 The cached-mapping timeline that follows (inferred)

This applies to `--checks all` with the default cached mapping and the group resident.

1. During `gpu-release`, the GPU executes `SYNC_SET64(2)`, and then the cleanup `SYNC_SET64(2)`.
   These are cacheable stores, so a dirty L2 line may hold 2. Nothing after the `CALL` cleans it
   (3.1).
2. `cpu-release` submits the wait job for point 3 and writes 3 to memory through the WC mapping
   (2.3). This is microseconds after `GROUP_SUBMIT` returns, while `queue_run_job` (a work item)
   may not yet have rung the doorbell (3.1).
3. The wait job starts with a clean+invalidate (3.1, 3.6). If a dirty line holding 2 is still in
   L2 at that moment, its write-back **overwrites the CPU's 3 in memory** (H1b). If the clean
   comes first, the next step decides.
4. The `SYNC_WAIT64` loads the word into L2. If the CPU's 3 is already in memory, the wait passes
   and the fence signals within the submit-to-run time (the `signalled=yes` lines, 0.025 to
   1.006 ms). If the 3 arrives after this load, the GPU keeps comparing against its own L2 copy
   (H1a). It sees the new value only after an invalidate, which comes with the next job's start
   (the `then` GPU release) or a power-down.
5. With the queue blocked and the CSG idle, the tick drops the PM reference. After 50 ms the GPU
   may suspend: L2 clean, CSG suspend, `sync_upd_work` (3.4). This happens either way:
   - If memory holds 2 (H1b), the group stays blocked.
   - If memory holds 3 (H1a), the group is unblocked but parked on `runnable` with no tick (H3).
6. After 2000 ms the probe's GPU release (`SYNC_SET64(3)` on queue 1) needs a resume, a tick and
   a CSG resume, plus that job's own start-of-job flush. Only then does the wait end:
   `then_gpu_signal_ms` 1.492 to 2.163 ms, against 0.223 to 0.710 ms for the `gpu-release`
   check of the same runs ([`panthor-probe-rerun-nanopc-t6-2-2026-12-15.md`](panthor-probe-rerun-nanopc-t6-2-2026-12-15.md)
   §2-§3, observed 2026-12-15). That the difference is resume time is inferred.

## 4. v6.18 (mainline) against v6.18.55 and v6.18.65

| Point | Detail | Tag |
|---|---|---|
| Line numbers in mainline `v6.18` | `JOB_TIMEOUT_MS` 90; `panthor_queue_get_syncwait_obj` 861; `cs_slot_reset_locked` 1098; `cs_slot_sync_queue_state_locked` 1152; `csg_slot_process_idle_event_locked` 1614; `csg_slot_sync_update_locked` 1629; `sched_process_csg_irq_locked` 1665; `group_is_idle` 1913; `tick_work` 2374 (PM put at 2443-2446); `panthor_queue_eval_syncwait` 2477; `sync_upd_work` 2506; `group_schedule_locked` 2551; `panthor_sched_resume` 2682; `panthor_sched_suspend` 2688; `group_sync_upd_work` 2912; `prepare_job_instrs` 3040; `queue_run_job` 3134; `queue_timedout_job` 3234; group syncobjs `MAP_UNCACHED` 3527; tick period 3941 (all `PT`panthor_sched.c). `flags_to_prot` 1008 and `mair_to_memattr` 1990 (`PT`panthor_mmu.c); `map_wc` 247 (`PT`panthor_gem.c); coherency 28 and autosuspend 50 ms at 273 (`PT`panthor_device.c); `drm_sched_job_begin` 500 (`sched`sched_main.c) | read from source (v6.18) |
| What `v6.18.55` changes in the paths above | `panthor_sched.c`: tick rotation rewritten around `stop_tick`; `sched_resume_tick()` added, and `queue_run_job` calls it for a resident idle group whose tick had stopped; `GROUP_REGISTERED` xarray marks; `panthor_sched_prepare_for_vm_destruction`. `panthor_queue_eval_syncwait`, `sync_upd_work`, `csg_slot_sync_update_locked`, `cs_slot_sync_queue_state_locked`, `prepare_job_instrs`, `flags_to_prot`, `mair_to_memattr` and the `map_wc` rule are the same. `sched_main.c` differs by one line | read from source (v6.18 vs v6.18.55, `diff` of the fetched files) |
| `v6.18.65` (the NanoPC-T6-2, where every `cpu-release` line so far came from) against `v6.18.55` | `panthor_sched.c`: `spinlock_irqsave` guards in the fence paths (`group_sync_upd_work` included, same logic); `queues.count > cs_slot_count` refused; atomic mark-check-and-erase in `GROUP_DESTROY`. `panthor_mmu.c`: `VM_BIND` above `user_va_range` refused. `panthor_gem.c`, `panthor_device.c` and `panthor_fw.c` are unchanged. Nothing in sections 3.1-3.6 changes | read from source (v6.18.55 vs v6.18.65, `diff` of the fetched files) |
| Armbian patches on the boards | Not read | inferred |

## 5. The board record (all `cpu-release` lines so far)

All lines are from the NanoPC-T6-2 (kernel `6.18.65-current-rockchip64`, observed 2026-12-15).
None is from the first NanoPC-T6 (`6.18.55`). "GPU wrote the word before" means a `SYNC_SET64`
on the word ran earlier in the same process.

| # | Log | Probe | Mapping | GPU wrote the word before | Line | Counts as a CPU release? | Tag |
|---|---|---|---|---|---|---|---|
| 1 | `panthor-producer-run-nanopc-t6-2-2026-12-15/attempt1/` | before `4c765bd5` (point = CPU read + 1) | cached | yes | `signalled=yes signal_ms=0.025 value=2` | no: `gpu-release` printed `value=1` just before, so the point came from a lagging read; the GPU had probably already set 2, and the wait was met by the GPU's own value | observed 2026-12-15; the reading is inferred |
| 2 | `.../attempt2/` | before `4c765bd5` | cached | yes | `signalled=no ... value=3 then_gpu_signal_ms=2.145` | — | observed 2026-12-15 |
| 3 | `.../panthor-probe.txt` (final) | before `4c765bd5` | cached | yes | `signalled=yes signal_ms=0.222 value=3` | yes | observed 2026-12-15 |
| 4 | `.../probe-extra/cpu-release.txt` | before `4c765bd5` | cached | **no** (first check) | `signalled=yes signal_ms=1.006 value=1` | yes | observed 2026-12-15 |
| 5 | `.../probe-extra/cpu-release_timeout-hold.txt` | before `4c765bd5` | cached | **no** (first check) | `signalled=yes signal_ms=0.164 value=1` | yes | observed 2026-12-15 |
| 6 | `panthor-producer-run-nanopc-t6-2-display-2026-12-15/` | as run that day | cached | yes | `signalled=no ... value=3 then_gpu_signal_ms=2.118` | — | observed 2026-12-15 |
| 7-11 | `panthor-probe-rerun-nanopc-t6-2-2026-12-15/probe-cached-1..5` | `6033f0b8` | cached | yes | `no`, `no`, `no`, `no`, `yes` (0.278 ms); `then_gpu_signal_ms` 1.492, 2.163, 1.693, 1.916 | — | observed 2026-12-15 |
| 12-16 | `.../probe-uncached-1..5` | `6033f0b8` | **uncached** | yes | `yes` ×5 (0.054 to 0.536 ms) | yes | observed 2026-12-15 |

Lines 1-6 are the "2 of 6" in the plan's goal.

| Group | `signalled=yes` / runs | Tag |
|---|---|---|
| Cached, GPU wrote the word before (line 1 left out) | 2 / 9 | observed 2026-12-15 |
| Cached, first check of the process | 2 / 2 | observed 2026-12-15 |
| Uncached, GPU wrote the word before | 5 / 5 | observed 2026-12-15 |
| All 14 runs after a GPU write (rows 1 and 2 of this table): odds that the 5 uncached runs are all `yes` if the mapping did not matter | hypergeometric, 7 `yes` in 14 runs: C(7,5) / C(14,5) = 21 / 2002 ≈ 1 % | inferred |
| Every `signalled=yes` came within 0.025 to 1.006 ms of the write. The `gpu-release` signal times of the same sessions were 0.223 to 0.710 ms | — | observed 2026-12-15 |
| Earlier sessions: `gpu-release` printed `value=1` where the GPU had set 2, in 2 of 4 runs. The CPU's WC read found memory older than a GPU store whose job had already ended. This matches a dirty GPU L2 line ([`panthor-timeout-hold-source.md`](panthor-timeout-hold-source.md) §2) | — | observed 2026-12-15; the cache reading is inferred |

## 6. Ranked hypotheses for `signalled=no`

Rank 1 is the most likely given sections 3 and 5. "Confirm" and "refute" name a board observation.
Where the data already exist, the row says so. Where a new run is needed, it says which.

| Rank | Hypothesis | Tag | What the existing record says | Board observation that would confirm | Board observation that would refute |
|---|---|---|---|---|---|
| **H1** | **The GPU's L2 hides the CPU write.** With the default mapping the GPU caches the word write-back without snooping (3.6). The CPU write goes to memory. (a) **Stale copy**: the `SYNC_WAIT` keeps reading an L2 line loaded before the CPU's 3 reached memory; nothing invalidates it until the next job starts. (b) **Lost write**: a dirty L2 line from the previous `SYNC_SET64(2)` is written back by the wait job's start-of-job clean (or the suspend-time clean) after the CPU's 3, so memory goes back to 2 | attributes and flush points read from source (v6.18.55); GPU cache behaviour inferred | Supports it, with no counter-example: `no` only cached after a GPU write (7 of 9); `yes` 5/5 uncached and 2/2 as the first check; the earlier `gpu-release value=1` lines show GPU stores held back from memory (section 5) | More uncached runs stay `yes` while cached runs keep giving `no`. The board's `/proc/device-tree` GPU node has no `dma-coherent` (read-only check). To split (a) from (b): print `read_value()` at the **end** of the 2000 ms window, before the GPU release. `2` confirms (b); `3` with the wait still pending confirms (a) or H2 | Any `signalled=no` with `--uncached-sync`. A `signalled=no` as the first check of a process. A `dma-coherent` GPU node on the board (then `map_wc` is off and the GPU snoops) |
| **H2** | **Nothing wakes a queue that is already blocked.** The kernel has no hook for a CPU write and re-reads the word only in `sync_upd_work`, which a CPU write never queues; for a resident group that work only edits bookkeeping (3.3). Whether the CSF firmware polls the address by itself is not in any source. If it does not, a CPU write that lands after the queue blocked never ends the wait, whatever the mapping | kernel read from source (v6.18.55); firmware inferred | Undecided. Every `yes` (0.025 to 1.006 ms) is within the submit-to-run time (`gpu-release` 0.223 to 0.710 ms), so in each the write may have reached memory before the first `SYNC_WAIT` read. No run wrote **after** the queue was known to be blocked | Needs a probe change (an item after this one): with `--uncached-sync`, write the value only after the queue has blocked, about 20 ms after the submit (under the 50 ms autosuspend, group resident). `signalled=no` in such runs confirms H2 | `signalled=yes` in that delayed-write uncached run shows that the firmware polls a resident queue's wait |
| **H3** | **Runtime suspend parks the group.** A blocked group is idle (3.2), and the tick drops the PM reference (3.4). After 50 ms the GPU may suspend: L2 clean, `sync_upd_work`. An unblocked MEDIUM group goes to `runnable` with no tick and no resume until the next submit. This keeps a wait pending for the whole 2000 ms even when memory holds 3. It also gives H1b a second moment (the suspend clean) | path read from source (v6.18.55); that the board suspended is inferred | Fits: `then_gpu_signal_ms` 1.49 to 2.16 ms against 0.22 to 0.71 ms for `gpu-release`, consistent with a resume before the release ran. It cannot be the only cause: the uncached `yes` lines ended in under 1 ms, long before any autosuspend | Read the GPU device's `power/runtime_status` (and `runtime_suspended_time`) in sysfs during the 2000 ms window, read-only. `suspended` confirms the path. A delayed-write run at about 200 ms (past the autosuspend) giving `no` where the 20 ms run gives `yes` confirms H3 as a separate cause | `runtime_status` `active` for the whole window of a `signalled=no` run |
| **H4** | **The previous check's cleanup release overwrites the CPU value.** `finish()` of `gpu-release` queues a `SYNC_SET64(2)` on queue 1, with no fence and not waited for (2.3). If the GPU runs it after the CPU's 3 reached memory, memory holds 2 again in either mapping (the two queues are not ordered against each other) | the ordering read from source (repo); the timing inferred | Argued against: the uncached runs had the same check order and gave `yes` 5/5, while this cause does not depend on the mapping. Not excluded for the cached runs, where it would look the same as H1b | End-of-window `read_value()` = `2` in a **uncached** `signalled=no` run (H1b cannot explain that). Or: `no` disappears in cached runs when the probe waits for the cleanup release (or sleeps a few ms) before `cpu-release` | No uncached `no` in a larger sample, and cached `no` persisting with the cleanup release known to be complete |
| **H5** | **The group timed out, faulted or was destroyed.** | read from source (v6.18.55) | Refuted. The 5000 ms timer of the wait job cannot fire within the 2000 ms window (3.5). After every `signalled=no` the GPU release was accepted (a timed-out group refuses `GROUP_SUBMIT`) and ended the fence with `status=1`, not `-110`, `-125` or `-22`. The next check, `destroy-status`, passed in every such run. No `job timeout` line fits a `cpu-release` window ([`panthor-probe-rerun-nanopc-t6-2-2026-12-15.md`](panthor-probe-rerun-nanopc-t6-2-2026-12-15.md) §4: one timeout per run, from `timeout-hold`) | A `then_gpu_status=-110`, or a `then_release_gpu=failed-22` line, or a `job timeout` within the window | Already refuted by the lines quoted |
| **H6** | **The harness samples too early or misses the signal.** | read from source (repo, v6.18.55) | Refuted. The wait polls the `sync_file` for the whole 2000 ms and re-reads the status after each wake (2.3). Job fences are signalled from `group_sync_upd_work` on an interrupt, not on the 10 ms tick (3.3, 3.4). The later GPU release took 1.5 to 2.2 ms to end the fence, so it was still pending at 2000 ms; a fence already signalled would end at about 0 ms | `then_gpu_signal_ms` near 0 in a `signalled=no` run | Already refuted by the lines quoted |

## 7. What the next items can take from this

For `cpu-release-investigation` (the dated page, after `t6-panthor-run`):

1. Classify the new T6 lines as in section 5: mapping, whether the GPU wrote the word before, and
   the probe commit. A `signalled=no` on `6.18.55` with the cached mapping after `gpu-release`
   fits H1. A `no` with `--uncached-sync` contradicts H1 and points at H2 or H4.
2. The data that would split the hypotheses need a probe change, and this item makes none:
   - an end-of-window `read_value()` (H1a vs H1b, H4);
   - a delayed CPU write after the queue has blocked, at about 20 ms and about 200 ms, uncached
     (H2, H3);
   - a sysfs `runtime_status` sample during the window (H3).
3. Until H2 is decided, the CPU write is not a release path that a scenario can count on. The
   harness's fence source already uses only the GPU release (section 2.4).

## 8. Not read, not claimed

- The Mali CSF firmware: whether it polls a blocked `SYNC_WAIT` address, which operations raise
  `CSG_SYNC_UPDATE`, what system-scope `SYNC_SET64` does to L2, and what Mali does for
  non-cacheable accesses.
- The device tree and kernel patches the boards actually run (Armbian). The coherency reading
  relies on the upstream `rk3588-base.dtsi`.
- Whether `SYNC_IOC_FILE_INFO`, `poll` or `GROUP_GET_STATE` take a runtime-PM reference was read
  only as far as the files listed. No full survey was done.
- No board run, no timing and no new observation. Every number in sections 3.7, 5 and 6 is quoted
  from the dated pages named there.
