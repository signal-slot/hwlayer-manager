# PowerVR (imagination) job fences, read from source

Scope: how the mainline `imagination` DRM driver (PowerVR Rogue, the GPU
family of the AM62P) produces job-completion fences that a display commit
could wait on as an acquire fence, for `docs/sync-fences.md`. Host reading
only. Nothing was run on a board, so this makes no hardware, M1, M2 or M3
claim, and it does not touch the AM62P board work (issue #12).

Every claim carries one tag: `read from source (<tag>, <file>:<line>)` or
`inferred`. The tag is the Linux tag below; `<file>` is the basename under
`drivers/gpu/drm/imagination/`.

## Pinned ref

Fetched on 2026-11-29, one file per request, nothing else from the tree:

| File | Tag | Lines |
| --- | --- | --- |
| `drivers/gpu/drm/imagination/pvr_job.c` | v6.12 | 786 |
| `drivers/gpu/drm/imagination/pvr_sync.c` | v6.12 | 289 |
| `drivers/gpu/drm/imagination/pvr_queue.c` | v6.12 | 1432 |

URL form: `https://raw.githubusercontent.com/torvalds/linux/v6.12/<path>`
(mainline Linux v6.12). The driver first appears in v6.8; v6.12 is one pinned
tag used for every line number below. Other kernels may differ.

## Not read

- `include/uapi/drm/pvr_drm.h`: the fetch was rate-limited (HTTP 429) on every
  retry. The flag names and the ioctl argument layout below are therefore known
  only from their use in `pvr_sync.c` and `pvr_job.c`, not from the uapi header.
- The DRM core: `drm_syncobj.c`, `drm_gem_atomic_helper.c`, the GPU scheduler.
  Statements about them are `inferred`.
- `pvr_context.c`, the firmware interface and fault handling beyond the three
  files above.
- The vendor TI BSP GPU driver. It may differ from mainline (it may be the
  out-of-tree PowerVR kernel driver, not `imagination`). It is not read, and
  nothing here applies to it.

## 1. Submit ioctl: syncobj sync ops

- Each job in a submit carries an array of sync ops. An op is validated for
  unknown flags, then its handle type must be a plain syncobj or a timeline
  syncobj; a plain syncobj must have `value == 0`. Read from source (v6.12,
  pvr_sync.c:15-33).
- An op is either a signal op or a wait op, chosen by the `SIGNAL` flag.
  Read from source (v6.12, pvr_sync.c:142 and pvr_sync.c:262).
- Wait op: the fence is looked up with `drm_syncobj_find_fence()` with flags 0
  at the op's handle and point, unless an earlier signal op of the same submit
  (same handle and point) already holds one, in which case that fence is used.
  Read from source (v6.12, pvr_sync.c:269-281).
- Flags 0 means the lookup does not ask to wait for a fence to be submitted, so
  a wait on a syncobj that has no fence yet fails the submit with the lookup's
  error. Inferred (the flag semantics are in `drm_syncobj.c`, not read).
- The wait fence becomes a scheduler dependency of the job. Fences that belong
  to this driver's own queues are replaced by their `scheduled` fence, so the
  firmware does the wait; all other fences (for example a fence from another
  device) are added as they are, and the scheduler waits on the CPU side.
  Read from source (v6.12, pvr_sync.c:205-245). Inferred consequence: an
  acquire fence from a different driver is a plain scheduler dependency, so it
  delays the job's start, not the display commit.
- Signal op: the syncobj, and for a timeline point a preallocated fence chain
  node, are found at submit time. Read from source (v6.12, pvr_sync.c:59-104).
- The job's done fence is `s_fence->finished`, returned by arming the job.
  Read from source (v6.12, pvr_queue.c:1116-1121). Every signal op of the job
  is updated to hold it. Read from source (v6.12, pvr_job.c:369-375 and
  pvr_sync.c:159-186).
- The syncobjs are updated only after every job of the submit is prepared:
  the comment says anything after that point must succeed because job finished
  fences start being exposed. A plain syncobj gets `drm_syncobj_replace_fence()`,
  a timeline syncobj `drm_syncobj_add_point()`. Read from source
  (v6.12, pvr_job.c:766-771 and pvr_sync.c:188-203).

## 2. sync_file export through syncobj

- None of the three files mentions `sync_file`. Within the files read, the
  driver only attaches the done fence to a syncobj. Read from source (v6.12,
  pvr_sync.c, whole file, no `sync_file`).
- So the fd a display commit takes as `IN_FENCE_FD` would be made by userspace
  from the syncobj: `DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD` with the sync_file flag
  exports the syncobj's current fence as a sync_file. Inferred (core ioctl, not
  read). For a timeline syncobj the point must first be moved to a binary
  syncobj (transfer ioctl). Inferred.
- Ordering that follows from the previous section: the syncobj holds the fence
  only after the submit ioctl returns, so the export has to come after submit.
  Inferred from pvr_job.c:766-771.

## 3. Implicit dma-buf fences

- The only reservation-object (`dma_resv`) use in `pvr_job.c` is for the
  hardware render target object of a job: the job adds that object's fences as
  dependencies (read usage for fragment, write for geometry), and after submit
  the job's finished fence is added to it. Read from source (v6.12,
  pvr_job.c:351-367 and pvr_job.c:585-595).
- Within the files read there is no import of fences from, and no export of the
  job fence into, the reservation object of a user buffer. Read from source
  (v6.12, pvr_job.c, whole file: the only `dma_resv_*` calls are those above).
- Inferred: scanout of a buffer the GPU rendered through this driver does not
  get an implicit fence from the driver. A display commit that must not scan out
  a partial frame has to take the explicit path of section 2. Whether another
  path (a Mesa or userspace step) sets implicit fences is not read.

## 4. Timeouts and errors

- The queue's scheduler is created with a 500 ms value (read from source), `msecs_to_jiffies(500)`,
  at the timeout position of `drm_sched_init()`. Read from source (v6.12,
  pvr_queue.c:1285-1290). That it is the job timeout is inferred (argument
  order of `drm_sched_init()` not read).
- The timeout handler logs "Job timeout", stops the scheduler, re-assigns the
  parent fences of pending jobs from their done fences, requeues, restarts the
  scheduler and returns `DRM_GPU_SCHED_STAT_NOMINAL`. Its comment says it does
  nothing to unblock the situation. Read from source (v6.12,
  pvr_queue.c:788-848).
- The file contains no `dma_fence_set_error()` call. Read from source (v6.12,
  pvr_queue.c, whole file). A done fence is signalled, without error, once the
  queue's timeline value reaches its sequence number. Read from source
  (v6.12, pvr_queue.c:901-919).
- Inferred for the engine: a done fence of this driver does not carry a failure
  status in the files read, so the display side can see only "signalled" or
  "not signalled yet". A hung job leaves its fence pending, and the bound on the
  wait is the engine's own readiness timeout (`docs/sync-fences.md`), not a
  property of this driver.
- A comment on `pvr_submit_jobs()` says the implementation is entirely
  synchronous and the GPU idle on return. Read from source (v6.12,
  pvr_job.c:700-702). The code after it pushes jobs and publishes fences
  (pvr_job.c:766-771), so the comment and the code do not obviously agree;
  which one holds is not resolved here.

## What this means for hwlayer-manager

Inferred, all of it, from the above and not tested:

- The producer-side acquire fence for a PowerVR-rendered buffer is a syncobj
  fence exported to a sync_file after submit; it is a normal `dma_fence`, so
  the `IN_FENCE_FD` path of section 3.2 needs nothing PowerVR-specific.
- No implicit fallback should be assumed for these buffers (section 3).
- A timeout or error has to be produced by the engine, since the fence itself
  does not report failure (section 4).

Open: the uapi header, the DRM core syncobj code, and the TI BSP driver are not
read; the AM62P tidss side is covered separately and not here.
