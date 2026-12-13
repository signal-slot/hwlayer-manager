# v3d job-completion fences on Raspberry Pi 4 and 5, read from source

Scope: how the v3d DRM driver (the GPU on BCM2711 and BCM2712) produces the
fences a display commit could wait on as `IN_FENCE_FD`, for the design in
`docs/sync-fences.md`. It is the producer-side companion to
`docs/fences/vc4-source.md`, which covers the display side. Host reading only.
Nothing here was run on a board, so it makes no M1 to M3 claim.

## Pinned ref

Mainline Linux tag `v6.6` (fetched 2026-11-29). The tag name is the pin; the
commit id was not resolved.

Four files were fetched one by one into a scratch directory, no clone:

| File | Lines |
| --- | --- |
| `drivers/gpu/drm/v3d/v3d_gem.c` (v3d_submit.c does not exist at v6.6) | 1080 |
| `drivers/gpu/drm/v3d/v3d_sched.c` | 448 |
| `drivers/gpu/drm/v3d/v3d_fence.c` | 49 |
| `include/uapi/drm/v3d_drm.h` | 481 |

One extra file was fetched to answer where the fence is signalled:
`drivers/gpu/drm/v3d/v3d_irq.c` (289 lines).

URL form: `https://raw.githubusercontent.com/torvalds/linux/v6.6/<path>`.

Line numbers are v6.6. The Raspberry Pi vendor kernel and newer mainline
differ in places (v3d later gained more job types and a renamed
`v3d_submit.c`), so nothing below is claimed for the recorded 6.12 and 6.18
board kernels except as inferred.

## What was not read

- `v3d_drv.h`, `v3d_mmu.c`, `v3d_bo.c`, `v3d_debugfs.c`, the trace header.
- The DRM core pieces v3d calls: `drm_syncobj.c`, `drm_gem.c`
  (`drm_gem_lock_reservations`), `drm_gem_atomic_helper.c`, the GPU scheduler
  (`sched_main.c`), `dma-resv.c`, `sync_file.c`. Statements about them are
  inferred from the call names and tagged.
- The userspace stack (Mesa v3dv, v3d gallium driver). Whether they export a
  `sync_file` for a rendered buffer is not covered.
- Raspberry Pi vendor-tree differences, and Mesa's use of the ioctls.

## 1. Submit ioctls: in_sync and out_sync

Read from source (v6.6, `v3d_drm.h:172-177`): `struct drm_v3d_submit_cl` has
`in_sync_bcl` and `in_sync_rcl` ("an optional sync object to wait on before
starting" the bin or render list) and `out_sync` ("an optional sync object to
place the completion fence in"). All three are DRM syncobj handles, not file
descriptors.

Read from source (v6.6, `v3d_drm.h:297-346`): `drm_v3d_submit_tfu` and
`drm_v3d_submit_csd` each carry one `in_sync` and one `out_sync`. The header
comment at line 310 says synchronising a TFU job against rendering "requires
using sync objects".

Read from source (v6.6, `v3d_drm.h:72-117`, `v3d_gem.c:580-610`): an optional
`DRM_V3D_EXT_ID_MULTI_SYNC` extension (`struct drm_v3d_multi_sync`) replaces
the single in/out handles with arrays of `struct drm_v3d_sem`. Each entry is a
syncobj handle; `flags` and `point` are reserved and the comment on `point`
says it is for timeline syncobjs, so only binary semaphores are used here.
`wait_stage` selects the queue whose job waits on the input array
(`v3d_gem.c:425`).

Read from source (v6.6, `v3d_gem.c:424-449`, `v3d_job_init`): the wait is
`drm_sched_job_add_syncobj_dependency(&job->base, file_priv, handle, 0)`. The
job is not handed to the hardware until the scheduler sees that dependency
fence signalled. A missing handle (`-ENOENT`) is filtered out and ignored
(lines 438-440 and 446-447, with a "TODO: Investigate why" comment). So a bad
in-sync handle is silently treated as no dependency, not an error.

Read from source (v6.6, `v3d_gem.c:497-517`,
`v3d_attach_fences_and_unlock_reservation`): after pushing the job, the driver
calls `drm_syncobj_replace_fence(sync_out, done_fence)` for `out_sync` (or for
each multisync out entry). The fence stored is the job's `done_fence`.

Read from source (v6.6, `v3d_gem.c:469`, `v3d_push_job`): `done_fence` is
`&job->base.s_fence->finished`, the scheduler's finished fence. It is armed at
push time, before the job runs. It is not the hardware fence that
`v3d_fence_create` makes at run time (section 4).

Read from source (v6.6, `v3d_gem.c:718-727, 776-781`): for a CL submit, the
out-sync fence is the finished fence of `last_job`: the render job, or the
cache-clean job when `DRM_V3D_SUBMIT_CL_FLUSH_CACHE` is set. The bin job is
chained to the render job by `drm_sched_job_add_dependency` (lines 754-755),
not by the user's syncobjs.

Consequence for the engine design, inferred: the producer's completion handle
is a syncobj, not a `sync_file` fd. The v3d ioctls never return an fd.

## 2. Export to a sync_file

Read from source (v6.6): there is no `sync_file` code in `v3d_gem.c`,
`v3d_sched.c`, `v3d_fence.c` or `v3d_drm.h`. The only fence-handle type in
the uapi is the syncobj handle. The string `sync_file` does not appear in the
files read.

Inferred: a client that needs an fd for `IN_FENCE_FD` converts the `out_sync`
syncobj with the generic DRM syncobj ioctls (handle to fd with the
export-sync-file flag), which live in `drm_syncobj.c`, not read. That ioctl
exports the fence currently held by the syncobj. Because
`drm_syncobj_replace_fence` runs inside the submit ioctl (section 1), the
export done after the submit ioctl returns sees the job's finished fence.
Exporting before the submit would see no fence.

Inferred: the exported `sync_file` wraps the scheduler's finished fence. It
signals when the scheduler marks the job finished, which follows the hardware
fence of section 4 signalling.

## 3. Implicit dma-buf reservation fences

Read from source (v6.6, `v3d_gem.c:244-275`, `v3d_lock_bo_reservations`): the
submit locks the reservation of every BO in the job
(`drm_gem_lock_reservations`), reserves one fence slot per BO
(`dma_resv_reserve_fences`), and for each BO calls
`drm_sched_job_add_implicit_dependencies(&job->base, job->bo[i], true)`. The
trailing `true` is the write flag, so the job waits on the existing fences of
that BO, which makes a v3d job wait for earlier producers of a shared
dma-buf (inferred from the helper name; the helper is not read).

Read from source (v6.6, `v3d_gem.c:489-493`): after submit, every BO of the
job gets the job's `done_fence` with `dma_resv_add_fence(..., DMA_RESV_USAGE_WRITE)`.
The adjacent comment reads "XXX: Use shared fences for read-only objects", so
every BO is marked as written, including ones the job only reads.

Read from source (v6.6, `v3d_gem.c:247-249`): driver-private BOs (RCL, tile
alloc/state, overflow memory on `unref_list`) are not locked and get no
dma-buf fences.

Read from source (v6.6, `v3d_gem.c:366-397`, `v3d_wait_bo_ioctl`): v3d has a
`WAIT_BO` ioctl that calls `drm_gem_dma_resv_wait(file_priv, handle, true,
timeout)`; the third argument is a `wait_all` flag set to `true`. A timeout
that leaves time on the user's clock is turned from `-ETIME` into `-EAGAIN`
(lines 392-394).

Consequence for a display commit, inferred: if the BO a v3d job renders into
is also the scanout framebuffer, its reservation carries the job's write fence
without any explicit fence handling by the client. Whether a display driver
turns that into a wait depends on the display side, see
`docs/fences/vc4-source.md` section 2 for vc4 (`prepare_fb` and its helper
`drm_gem_plane_helper_prepare_fb`, which the vc4 note infers installs the
reservation fence in `plane_state->fence` when none was given). The v3d side
only guarantees the fence is in the reservation.

For `docs/sync-fences.md`: an explicit `IN_FENCE_FD` overrides the implicit
fence in the core helper (inferred, core not read). When the producer is
v3d, both name the same job completion, so passing the explicit fence changes
nothing about correctness, only about who waits.

## 4. The hardware fence and how it signals

Read from source (v6.6, `v3d_fence.c:6-21`): `v3d_fence_create` makes a
`dma_fence` per run of a job, with a context per queue
(`v3d->queue[queue].fence_context`, allocated at `v3d_gem.c:1017`) and a
seqno from `++emit_seqno`. The fence uses the device-wide `v3d->job_lock` as
its spinlock.

Read from source (v6.6, `v3d_fence.c:23-49`): `v3d_fence_ops` sets only
`get_driver_name` (returns "v3d") and `get_timeline_name` ("v3d-bin",
"v3d-render", "v3d-tfu", "v3d-csd"). It sets no `enable_signaling`, `signaled`
or `wait` callback. Inferred: the fence is signalled only by an explicit
`dma_fence_signal` call and the core default wait applies.

Read from source (v6.6, `v3d_sched.c:99-105, 150-156, 182-189, 224-230`): each
`run_job` creates the fence, stores it in `job->base.irq_fence`, programs the
hardware and returns the fence to the scheduler. The scheduler's finished
fence (section 1) completes after that returned fence signals (inferred, core
scheduler not read).

Read from source (v6.6, `v3d_irq.c:100-125`): the interrupt handler signals
the fence with `dma_fence_signal` on `V3D_INT_FLDONE` (bin list done, from
`bin_job->base.irq_fence`), `V3D_INT_FRDONE` (render list done), and
`V3D_INT_CSDDONE`; `v3d_irq.c:156-159` does the same for the TFU. Signalled
in hard-IRQ context, with no error code set in these paths.

So the completion point is "the render control list finished", signalled
from the interrupt, not "the tile buffer was written back to memory", which
the driver only implies by ordering (inferred). Cache effects are handled by
`v3d_invalidate_caches` before a job (line 97, 148, 222) and by the optional
flush job after it.

## 5. Timeouts and hang recovery

Read from source (v6.6, `v3d_sched.c:385-388, 390-429`): every queue (bin,
render, TFU, and when the CSD exists, CSD and cache-clean) is created with
`hw_jobs_limit = 1`, `job_hang_limit = 0` and a `hang_limit_ms` timeout of
500 ms (read from source), so one job per queue is on the hardware and the scheduler's timeout
fires 500 ms (read from source) after it starts.

Read from source (v6.6, `v3d_sched.c:290-306`, `v3d_cl_job_timedout`): for bin
and render jobs the timeout first compares the control-list current and
return address with the values seen at the last timeout. If either moved, it
records them and returns `DRM_GPU_SCHED_STAT_NOMINAL` without a reset, so a
slow but advancing job gets another 500 ms (read from source). Only a job that made no progress
is reset. The CSD handler does the same with the batch counter
(`v3d_sched.c:334-350`). TFU and cache-clean jobs reset without a progress
check (`v3d_generic_job_timedout`, lines 326-332).

Read from source (v6.6, `v3d_sched.c:255-283`, `v3d_gpu_reset_for_timeout`):
the reset takes `reset_lock`, stops all schedulers, bumps karma of the guilty
job, calls `v3d_reset`, resubmits the jobs of every queue
(`drm_sched_resubmit_jobs`) and restarts them. It returns
`DRM_GPU_SCHED_STAT_NOMINAL`. Jobs from other clients are resubmitted too,
not dropped.

Read from source (v6.6, `v3d_sched.c:83-84, 137-138`): bin and render
`run_job` return `NULL` without touching the hardware when the job's finished
fence already carries an error. That is the path for a job whose karma marked
it as bad (inferred; the code that sets the error is in the scheduler, not
read).

What this means for a fence wait, inferred:

- A fence from a hung job does signal. It is signalled either by the reset
  and resubmit path completing the job, or with an error by the scheduler
  when karma cancels it. A waiter on the `sync_file` is woken and sees an
  error status, not a hang forever. The hang timer is 500 ms (read from source) plus one extra
  period per progress check.
- A display commit that waits on that fence is delayed by up to the GPU
  timeout, and possibly receives a fence with an error. The v3d code does not
  say what the display side does with an errored fence; for vc4 see
  `docs/fences/vc4-source.md` section 1 (it does not wait at all).
- Read from source (v6.6): there is no `dma_fence_set_error` call in the
  files read. The error on a guilty job's fence comes from the scheduler
  core, not read here.

Mapping to the engine design, inferred: a readiness token backed by a v3d
syncobj/sync_file should treat "fence signalled with error" as a failed
readiness (the `docs/sync-fences.md` refusal path), and should not rely on the
GPU's own 500 ms (read from source) limit as the engine's readiness timeout. Frame timing needs
its own timeout.

## Open points for a vkms or board check

- Which fd or syncobj handle Mesa's v3dv hands to the compositor, not read.
- Whether vc4 on BCM2711 and BCM2712 waits on a v3d-produced fence at all
  (open in `docs/fences/vc4-source.md`).
- Whether a hung v3d job's exported `sync_file` reports an error status.
  Needs a run; none was made.
- Mainline versions after v6.6 and the vendor kernel on the recorded boards.
