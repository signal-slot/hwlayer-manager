# etnaviv job-completion fences on i.MX8MP, read from source (partial)

Scope: what the etnaviv DRM driver (Vivante GPU) offers as fences that a
display commit could wait on, for the acquire-fence design in
`docs/sync-fences.md`. Host reading only. Nothing was run on a board and
nothing was measured, so this note makes no M1 to M3 and no hardware claim.

**Status: partial.** Three of four files were read in full. The fourth,
`etnaviv_gem_submit.c`, could not be fetched (see "Not read"), so the
ioctl-side handling of the in-fence, the out-fence fd and implicit sync is
not read and is only inferred from the uapi header and the scheduler file.

## Pinned tag

Tag: mainline Linux `v6.6`. One file per fetch, each in its own directory,
form `https://raw.githubusercontent.com/torvalds/linux/v6.6/<path>`.

| File | Lines | State |
| --- | --- | --- |
| `include/uapi/drm/etnaviv_drm.h` | 300 | read |
| `drivers/gpu/drm/etnaviv/etnaviv_sched.c` | 150 | read |
| `drivers/gpu/drm/etnaviv/etnaviv_gpu.c` | 1975 | read, relevant parts |
| `drivers/gpu/drm/etnaviv/etnaviv_gem_submit.c` | n/a | not read, fetch failed (HTTP error, curl exit 22, repeated) |

Line numbers below are v6.6 and were taken from the fetched files.

## 1. Submit ioctl flags

Read from source (v6.6, include/uapi/drm/etnaviv_drm.h:186-193): flags
`ETNA_SUBMIT_NO_IMPLICIT` 0x0001, `ETNA_SUBMIT_FENCE_FD_IN` 0x0002,
`ETNA_SUBMIT_FENCE_FD_OUT` 0x0004, `ETNA_SUBMIT_SOFTPIN` 0x0008.

Read from source (v6.6, include/uapi/drm/etnaviv_drm.h:197-212):
`struct drm_etnaviv_gem_submit` has `__u32 fence` (out, line 198), `__u32 flags`
(207) and `__s32 fence_fd` (in/out, 208). One field is the in-fence fd on the
way in and the out-fence fd on the way out. `fence` is a driver seqno-like id,
not an fd.

Read from source (v6.6, include/uapi/drm/etnaviv_drm.h:161-167): each buffer
carries `ETNA_SUBMIT_BO_READ` (0x1) or `ETNA_SUBMIT_BO_WRITE` (0x2).

Inferred: with `ETNA_SUBMIT_FENCE_FD_IN` the job waits on a sync_file fd, and
with `ETNA_SUBMIT_FENCE_FD_OUT` a sync_file fd for job completion is returned
in `fence_fd`. The creating and importing code (`etnaviv_gem_submit.c`) was
not read.

## 2. What the out-fence is

Read from source (v6.6, etnaviv_sched.c:111-113): `etnaviv_sched_push_job`
arms the scheduler job and sets
`submit->out_fence = dma_fence_get(&submit->sched_job.s_fence->finished)`.
So the submit's out-fence is the scheduler's *finished* fence, not the
hardware fence.

Read from source (v6.6, etnaviv_sched.c:114-120): the same function stores
that fence in the xarray `gpu->user_fences` under `out_fence_id` with
`xa_alloc_cyclic`. This id is what the plain `fence` field and
`ETNAVIV_WAIT_FENCE` use (see section 4); a failed allocation cleans up the
job and returns the error.

Read from source (v6.6, etnaviv_sched.c:20-31): `etnaviv_sched_run_job`
returns `etnaviv_gpu_submit(submit)` only if
`sched_job->s_fence->finished.error` is 0; otherwise it logs "skipping bad
job" and returns NULL.

Read from source (v6.6, etnaviv_gpu.c:1121-1141,1352-1405):
`etnaviv_gpu_fence_alloc` makes the hardware fence, an `etnaviv_fence` with
`dma_fence_init(..., gpu->fence_context, ++gpu->next_fence)` (line 1137), so one
timeline per GPU with a 32-bit seqno. `etnaviv_gpu_submit` stores it in
`gpu->event[event[0]].fence` (line 1400) and returns it to the scheduler.

Read from source (v6.6, etnaviv_gpu.c:1088-1098): driver name is
`"etnaviv"`, timeline name is `dev_name(gpu->dev)`.

Inferred: the DRM scheduler signals the *finished* fence when the hardware
fence returned by `run_job` signals, so an exported sync_file signals at job
completion. That part is in `drm_sched` core, not read.

## 3. How the hardware fence signals

Read from source (v6.6, etnaviv_gpu.c:1100-1105): `etnaviv_fence_signaled`
returns true when `(s32)(gpu->completed_fence - seqno) >= 0`.

Read from source (v6.6, etnaviv_gpu.c:1548-1580): in the interrupt handler,
each event bit looks up `gpu->event[event].fence`, advances
`gpu->completed_fence` if the fence is newer (line 1577) and calls
`dma_fence_signal(fence)` (line 1578), then frees the event. A comment says
events can complete out of order.

Read from source (v6.6, etnaviv_gpu.c:1535-1546): an MMU exception sets
`gpu->state = ETNA_GPU_STATE_FAULT` and calls `drm_sched_fault`; it does not
signal the fence itself.

## 4. Waiting and timeout behaviour

Read from source (v6.6, etnaviv_sched.c:133-145): the scheduler is created with
`msecs_to_jiffies(500)` as job timeout, hang limit
`etnaviv_job_hang_limit` (module param, default 0, line 15) and
`etnaviv_hw_jobs_limit` (default 4, line 17).

Read from source (v6.6, etnaviv_sched.c:33-82): `etnaviv_sched_timedout_job`
stops the scheduler, then:
1. If `dma_fence_is_signaled(submit->out_fence)` the timeout is spurious: bail
   out (line 48).
2. If the GPU state is running and the completed fence or the front-end DMA
   address advanced (`change < 0 || change > 16`, lines 56-60), it updates the
   hangcheck values and bails out without recovery, which gives the job
   another 500 ms.
3. Otherwise it calls `drm_sched_increase_karma`, `etnaviv_core_dump`,
   `etnaviv_gpu_recover_hang`, `drm_sched_resubmit_jobs` and
   `drm_sched_start`. It returns `DRM_GPU_SCHED_STAT_NOMINAL`.

Read from source (v6.6, etnaviv_gpu.c:1433-1472): `etnaviv_gpu_recover_hang`
resets the hardware (line 1460), frees all events (lines 1462-1466,
`event_free`) and re-initialises. Within this function and in the timeout
handler there is no `dma_fence_set_error` and no direct `dma_fence_signal`.
`event_free` (lines 1206-1217) clears the event bit only.

Consequence, inferred: after a hang the job is resubmitted, so its fences
stay pending until the resubmitted job completes. A consumer of the exported
fence sees a late signal, not an error, in this path. Whether a job that is
eventually dropped gets an error on its finished fence depends on drm_sched
(`drm_sched_increase_karma`, hang limit 0) and was not read. A display commit
that waits on such a fence with no timeout of its own could wait through a
GPU reset, so the engine's readiness timeout (`docs/sync-fences.md` §3.1) has to
bound it.

Read from source (v6.6, etnaviv_gpu.c:1222-1257):
`etnaviv_gpu_wait_fence_interruptible` looks up the id in `user_fences`; with
no timeout it returns 0 if signalled, else `-EBUSY`; with a timeout it calls
`dma_fence_wait_timeout(fence, true, remaining)` (line 1248) and maps 0 to
`-ETIMEDOUT`. If the id is not found it returns 0, which means a fence that
already retired reads as complete.

Read from source (v6.6, include/uapi/drm/etnaviv_drm.h:221-228,44-47):
`drm_etnaviv_wait_fence` takes a pipe, the id, `ETNA_WAIT_NONBLOCK` and a
`drm_etnaviv_timespec`.

## 5. Implicit sync

Read from source (v6.6, include/uapi/drm/etnaviv_drm.h:186): implicit sync is
the default and `ETNA_SUBMIT_NO_IMPLICIT` opts out.

Inferred: the per-buffer READ/WRITE flags decide which `dma_resv` fences the
job waits on and which fence it adds to each buffer. The code that does this
is in `etnaviv_gem_submit.c` and was not read. Whether a display driver's
`prepare_fb` then waits on that reservation fence is a property of the display
driver (see the LCDIF note owned by another item).

## 6. What this means for the engine, inferred

A buffer rendered by etnaviv can be handed to a display commit as an acquire
fence only if the producer set `ETNA_SUBMIT_FENCE_FD_OUT`; that fd, a
sync_file of the scheduler finished fence (section 2), is what would go to
`IN_FENCE_FD`. Without it readiness stays the caller's promise or implicit
sync. The fence never reports an error on a hang in the read code (section 4),
so a hung GPU shows up as a long wait, and the timeout must come from the
consumer.

## Not read

- `etnaviv_gem_submit.c` (fetch failed repeatedly): how the in-fence becomes a
  scheduler dependency, creation and install of the out-fence fd and its
  ordering against push, error paths, flag validation, what `args->fence` is
  set to, the implicit dependency and reservation code.
- `drm_sched` core and sync_file code: when the finished fence signals, what
  error it gets on a dropped job.
- The rest of `etnaviv_gpu.c` (power management, hardware init).

A follow-up should fetch `etnaviv_gem_submit.c` at v6.6 and fill sections 1, 2
and 5.
