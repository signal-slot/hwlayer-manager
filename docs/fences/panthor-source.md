# Mali panthor: job-completion fences read from source

Source reading, 2026-11-30, for the fence design in [`docs/sync-fences.md`](../sync-fences.md) and the M1 board check (plan #453), where the i.MX95's Mali GPU would be the producer.
It answers one question: how does the completion of a panthor GPU job reach a KMS commit?

**Nothing here was run, measured or seen on a board.** <!-- claims-ok -->
Every claim is tagged `read from source (v6.12)` or `inferred`.
There are no host, vkms or hardware claims in this file, and M1 is not claimed from it.

## Which source

- Upstream Linux, tag `v6.12`, from `https://git.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git`. Fetched 2026-11-30 with `git fetch --depth 1` of `refs/tags/v6.12`. The tag resolves to commit `adc218676eef25575469234709c2d87185ca223a`. Line numbers are those of the files at that commit.
- Short names in the tables: `PT` = `drivers/gpu/drm/panthor/`, `core` = `drivers/gpu/drm/`, `sched` = `drivers/gpu/drm/scheduler/`, `uapi` = `include/uapi/drm/`.
- **Kernel mismatch, inferred.** The i.MX95 board kernel pinned in [`imx95-dpu-source.md`](imx95-dpu-source.md) is the 6.6.157 BSP, not v6.12. This read does not show which GPU driver that BSP runs: mainline panthor, a backport of it, or a vendor Mali driver. At `v6.12` panthor matches only the device-tree compatibles `rockchip,rk3588-mali` and `arm,mali-valhall-csf` (`PT`panthor_drv.c:1443-1444, read from source (v6.12)); whether the board's device tree uses the second one was not read. Nothing below applies to the board until its GPU driver and version are recorded (first step of the last section).

## The path in one paragraph

A panthor job has two fences.
The driver's own `done_fence` signals when the firmware reports the job's command stream finished.
The DRM scheduler's `finished` fence follows it, and `finished` is the only one that leaves the driver.
Userspace receives `finished` in a DRM syncobj that it named in the submit ioctl.
Userspace then turns the syncobj into a `sync_file` fd with a generic DRM ioctl and gives that fd to KMS as `IN_FENCE_FD`.
Panthor also puts `finished` into the reservation object of every buffer mapped in the job's VM, but with the usage that takes no part in implicit sync, so a display driver's implicit-sync query does not find it.
All of this is read from source (v6.12); the rows below give the lines.

## Which fence a job signals

| Question | Answer | Where | Tag |
|---|---|---|---|
| What is the driver's completion fence? | `panthor_job::done_fence`, "signaled when the job is finished or cancelled". It is allocated at job creation for a non-empty command stream, and initialised in `queue_run_job()` with `panthor_queue_fence_ops` (driver name `panthor`, timeline name `queue-fence`), a per-queue fence context and a per-queue sequence number that increases by one per job | `PT`panthor_sched.c:776-777 (field), :3433-3439 (alloc), :2911-2915 (`dma_fence_init`), :1712-1725 (ops), :3042 (context per queue) | read from source (v6.12) |
| What makes `done_fence` signal? | The firmware, through a per-queue 64-bit sync object in a kernel buffer. The instructions the driver wraps around each job end with `SYNC_ADD64` on that object. A work item (`group_sync_upd_work`) compares the object's `seqno` with each in-flight job's fence seqno and calls `dma_fence_signal_locked()` for every job that the object has reached | `PT`panthor_sched.c:2845-2846 and :2870-2880 (sync object address, `SYNC_ADD64`), :2793-2822 (work item; compare and signal at :2814-2818), :3169-3186 (the buffer) | read from source (v6.12) |
| Which fence does the rest of the kernel see? | Not `done_fence` but the scheduler's `s_fence->finished`. `queue_run_job()` is the scheduler's `run_job` hook and returns `done_fence`. The scheduler stores it as the parent of the job's fence and adds a callback on it; the callback signals `finished`, and copies the parent's error into `finished` first | `PT`panthor_sched.c:2963-2970, :3015; `sched`sched_main.c:1199-1210 (call, `drm_sched_fence_scheduled`, callback), :431-436 and :410-424 (callback passes `f->error`); `sched`sched_fence.c:63-76 (parent), :78-83 (set error, signal `finished`) | read from source (v6.12) |
| Empty command stream? | A job with `call_info.size == 0` gets no fence of its own. It reuses the queue's last `done_fence`, so its `finished` fence signals when all earlier jobs of that queue are done | `PT`panthor_sched.c:2892-2899, :3430-3439, :2959-2961 (`last_fence`) | read from source (v6.12) |
| Can the fence signal with an error? | Yes, three ways. (a) A group that can no longer run has every in-flight job's `done_fence` set to `-EINVAL` (fatal queue), `-ETIMEDOUT` (group timed out) or `-ECANCELED`, then signalled. (b) On a fault in the command stream, the job being executed gets `-EINVAL` on its `done_fence`. (c) If the group cannot run when the scheduler calls `queue_run_job()`, the hook returns `ERR_PTR(-ECANCELED)` and the scheduler signals `finished` at once with that error. In (a) and (b) the scheduler callback carries the error to `finished` (row above) | `PT`panthor_sched.c:2011-2016 and :2024-2025 (a), :1344-1357 (b), :2906-2908 (c); `sched`sched_main.c:1213-1215 (c) | read from source (v6.12) |
| What sets "timed out"? | The scheduler's `timedout_job` hook, `queue_timedout_job()`, sets `group->timedout` and queues the group for termination; the error choice in (a) above then yields `-ETIMEDOUT`. The length of the timeout was not read | `PT`panthor_sched.c:2973-3006 (`timedout` at :2989), :3016 | read from source (v6.12) |

## How userspace gets the fence

| Question | Answer | Where | Tag |
|---|---|---|---|
| Which ioctl hands out the fence? | `DRM_IOCTL_PANTHOR_GROUP_SUBMIT`. Each `drm_panthor_queue_submit` carries an array of `drm_panthor_sync_op`. An op names a syncobj handle (plain, or timeline with `timeline_value`) and is a wait, or a signal when `DRM_PANTHOR_SYNC_OP_SIGNAL` (bit 31) is set. The driver declares `DRIVER_SYNCOBJ` and `DRIVER_SYNCOBJ_TIMELINE` | `uapi`panthor_drm.h:165-166, :212-232 (flags), :237-250 (struct), :840-841 (`syncs`); `PT`panthor_drv.c:307-316, :1339, :1401-1402 | read from source (v6.12) |
| Which fence goes into the syncobj? | The job's `s_fence->finished`. After the job is armed, each of its signal ops records `finished`. When nothing in the submit can fail any more, `panthor_submit_ctx_push_fences()` installs it: `drm_syncobj_replace_fence()` for a plain syncobj, `drm_syncobj_add_point()` for a timeline point. If two jobs of one submit signal the same syncobj, the later job's fence is the one installed | `PT`panthor_drv.c:495 and :511-513 (record), :674-676 (after `drm_sched_job_arm`), :565-579 (push), :694-702 and :970-975 (called after the jobs are pushed) | read from source (v6.12) |
| How does a syncobj become a `sync_file` fd? | Not in panthor: the string `sync_file` does not occur in `PT`. The generic ioctl `DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD` with `DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_EXPORT_SYNC_FILE` looks up the syncobj's fence at point 0, wraps it with `sync_file_create()` and installs an `O_CLOEXEC` fd | `core`drm_syncobj.c:870-892 (ioctl), :767-798 (`drm_syncobj_export_sync_file`); `include/uapi/drm/drm.h`:908; `git grep sync_file` in `PT`: no match | read from source (v6.12) |
| What if the syncobj has no fence yet? | The export fails with `-EINVAL`: the lookup is done without the wait-for-submit flag and returns `-EINVAL` for a syncobj that holds no fence. So the export must come after the `GROUP_SUBMIT` that carried the signal op has returned | `core`drm_syncobj.c:778 (flags 0), :459-477 | read from source (v6.12) |
| What does an exported fd hold? | A reference to the fence that was in the syncobj at export time (`sync_file_create()` takes its own reference). A later submit that signals the same plain syncobj replaces the syncobj's fence pointer; the fd exported earlier still holds the earlier fence | `drivers/dma-buf/sync_file.c`:65-73; `core`drm_syncobj.c:371-385 | read from source (v6.12) |
| How is a timeline point exported? | Not read. The export path always asks for point 0; what that returns for a timeline syncobj depends on `dma_fence_chain_find_seqno()`, which was not read. A plain syncobj avoids the question | `core`drm_syncobj.c:778 | inferred |

## Reservation objects (implicit sync)

| Question | Answer | Where | Tag |
|---|---|---|---|
| Does panthor add job fences to buffers' `dma_resv`? | **Yes, as `DMA_RESV_USAGE_BOOKKEEP`.** Before arming, the submit path locks the VM's resv and the resv of the objects mapped in the VM, and reserves a fence slot on each. After arming, `panthor_job_update_resvs()` adds `s_fence->finished` to every locked object, with `BOOKKEEP` for both the VM-private and the external (shareable) objects | `PT`panthor_drv.c:948-955, :695; `PT`panthor_mmu.c:2646-2657 (prepare), :2536-2542; `PT`panthor_sched.c:3454-3460; `core`drm_gpuvm.c:1439-1455 | read from source (v6.12) |
| What does `BOOKKEEP` mean for a reader of the resv? | "No implicit sync", meant for "explicit synced user submissions". Usages are ordered `KERNEL < WRITE < READ < BOOKKEEP`, and a query for one usage also returns the lower ones, not the higher ones. So a query for `WRITE` or `READ` fences does not return panthor's job fences | `include/linux/dma-resv.h`:58-64 (order), :103-116 (`BOOKKEEP`) | read from source (v6.12) |
| Does panthor wait on a buffer's resv before running a job? | No. The only dependencies a job gets come from its wait ops (`drm_sched_job_add_dependency()` on a syncobj's fence, or on the fence of an earlier job in the same submit). `drm_sched_job_add_implicit_dependencies` is not called anywhere in `PT`. Panthor is explicit-sync only in both directions: it neither publishes nor honours implicit-sync fences | `PT`panthor_drv.c:589-633 (the only dependency code), :664-682; `git grep implicit` in `PT`: no match | read from source (v6.12) |
| Is the dma-buf's resv the one panthor writes to? | Yes. Export is plain `drm_gem_prime_export()`, which builds the dma-buf with `.resv = obj->resv`. Export is refused for a buffer bound to one exclusive VM | `PT`panthor_gem.c:143-151, :162; `core`drm_prime.c:913 | read from source (v6.12) |
| Can userspace make a panthor fence count for implicit sync? | Yes, by hand. `DMA_BUF_IOCTL_IMPORT_SYNC_FILE` on the dma-buf adds the fences of a `sync_file` to the dma-buf's resv as `WRITE` (with `DMA_BUF_SYNC_WRITE`) or `READ`. The `dma-resv.h` comment names this as the way to promote an explicitly synced submission | `drivers/dma-buf/dma-buf.c`:408-453 (usage at :431-432), :502-503; `include/linux/dma-resv.h`:111-114 | read from source (v6.12) |

## What this means for IN_FENCE_FD on the i.MX95 DPU

The display side is described in [`imx95-dpu-source.md`](imx95-dpu-source.md): the DPU's `prepare_fb` is `drm_gem_plane_helper_prepare_fb`, and DRM core waits for `plane_state->fence` before it writes the hardware.
That document reads the 6.6.157 BSP; the three core facts below are read at `v6.12`, and that the two kernels agree on them is inferred.

- read from source (v6.12): the helper queries the framebuffer's resv with `DMA_RESV_USAGE_WRITE` when no explicit fence is set, and with `DMA_RESV_USAGE_KERNEL` when one is (`core`drm_gem_atomic_helper.c:159, :170).
- read from source (v6.12): `IN_FENCE_FD` is turned into `plane_state->fence` with `sync_file_get_fence()` (`core`drm_atomic_uapi.c:493).
- read from source (v6.12): `drm_atomic_helper_wait_for_fences()` waits with `dma_fence_wait()` and looks only at its return value, which is 0 once the fence has signalled and negative only when the wait is interrupted (`core`drm_atomic_helper.c:1597-1627, wait at :1618; `include/linux/dma-fence.h`:628-639). The fence's error status is not read in that function.

From these and the tables above:

1. **inferred: no implicit sync from panthor.** A client that renders with panthor into a dma-buf and commits it without `IN_FENCE_FD` gets no wait for the GPU job. The helper asks for `WRITE` fences and panthor's are `BOOKKEEP`. The commit can then scan out a buffer the GPU is still writing, which is the hazard SoW §7 names. This also qualifies the line in the DPU document that a GPU client "still gets implicit sync from the buffer's `dma_resv`": with panthor at `v6.12` as producer that holds only if userspace has promoted the fence (last row of the previous table). See also [`implicit-sync.md`](implicit-sync.md).
2. **inferred: the explicit path is the one to use.** Submit the job with a signal op on a plain syncobj, export the syncobj as a `sync_file` after the submit returns, and pass the fd as `IN_FENCE_FD` for the plane that shows the buffer. DRM core then waits for the job's `finished` fence before the hardware write. In the terms of `docs/sync-fences.md` §3.2 the fd is the in-fence the caller hands to the DRM backend; the engine itself needs no panthor-specific code. See [`syncobj-vs-syncfile.md`](syncobj-vs-syncfile.md) for the two object kinds.
3. **inferred: order matters at the producer.** The export fails with `-EINVAL` before the submit, and an fd exported before a later submit keeps the older job's fence. A producer must export after the submit of the job that draws the frame it is about to hand over, once per frame.
4. **inferred: a failed job still releases the commit.** A job that faults, times out or is cancelled signals `finished` with an error, and the wait in the commit path returns 0 for a signalled fence without reading that error. The display side would then show a buffer whose rendering failed. If the engine has to tell this case apart, the caller must check the fence status itself (for example the `sync_file` status ioctl, not read here) before it reports the buffer ready. [`errored-fence.md`](errored-fence.md) covers the DRM-core side.
5. **inferred: a hung GPU job is bounded by the GPU scheduler, not by KMS.** The commit wait has no timeout of its own (DPU document). What ends the wait for a stuck panthor job is the scheduler's job timeout, which makes the fence signal with `-ETIMEDOUT`. Its length was not read, so the engine's own readiness timeout (`docs/sync-fences.md` §3.1) should not rely on it.

## Not read, not claimed

- Which GPU driver and version the i.MX95 BSP runs, and its device-tree compatible.
- The userspace driver (Mesa panfrost / panvk, or a vendor library): whether it uses one syncobj per frame, exports a `sync_file`, or imports it into the dma-buf.
- `dma_fence_chain_find_seqno()` and so the export of timeline syncobj points; the `sync_file` status ioctl; the scheduler's timeout value and its `drm_sched_stop` / `drm_sched_start` recovery beyond the parent re-assignment at `PT`panthor_sched.c:2541-2549.
- Panthor's VM_BIND jobs. They add their own `BOOKKEEP` fences (`PT`panthor_mmu.c:2524-2533, read from source (v6.12)) and are not render jobs.
- Any timing, throughput or hardware behaviour.

## For the M1 board run (plan #453)

These are checks to make on the board. A result counts only if it was run there, and it is then recorded with its date in the board report, not in this file.

1. Record `uname -r`, the loaded GPU kernel driver and the GPU node's `compatible`. If the driver is not panthor, or its source differs from `v6.12` in the functions cited above, this file does not apply as written and needs a re-read at the board's source.
2. If it is panthor: take a fence from a GPU job through a syncobj signal op and the `sync_file` export. Check that the fd is unsignalled while the job runs and signalled after, and record the order against the commit's flip event.
3. Test inference 1 directly: commit a GPU-rendered dma-buf without `IN_FENCE_FD` and record whether the commit waited for the job. The read predicts that it does not, unless the userspace driver imports the fence into the dma-buf.
4. Test inference 4 only if a failing job can be produced safely. Otherwise leave it as inferred.
