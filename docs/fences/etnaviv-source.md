# etnaviv job-completion fences on i.MX8MP, read from source (partial)

Scope: what the etnaviv DRM driver (Vivante GPU) offers as fences that a
display commit could wait on, for the acquire-fence design in
`docs/sync-fences.md`. Host reading only. Nothing was run on a board and
nothing was measured, so this note makes no M1 to M3 and no hardware claim.

**Status: partial.** Only the uapi header was read. The three `.c` files were
not read, because their fetches were refused by the host (HTTP 429) and no
retry was possible in the time box. Everything about the driver internals is
listed under "Not read" and is not claimed.

## Pinned tag

Tag: mainline Linux `v6.6`. URL form (one file per fetch):
`https://raw.githubusercontent.com/torvalds/linux/v6.6/<path>`.

| File | State |
| --- | --- |
| `include/uapi/drm/etnaviv_drm.h` | read (300 lines) |
| `drivers/gpu/drm/etnaviv/etnaviv_gem_submit.c` | not read (HTTP 429) |
| `drivers/gpu/drm/etnaviv/etnaviv_gpu.c` | not read (HTTP 429) |
| `drivers/gpu/drm/etnaviv/etnaviv_sched.c` | not read (HTTP 429) |

Caveat on line numbers: the fetch tool does not number lines, so the line
numbers below were counted by hand from the fetched text by the reading
helper. Treat them as approximate, within a few lines.

## 1. Submit ioctl flags: in-fence and out-fence

Read from source (v6.6, include/uapi/drm/etnaviv_drm.h:186-193): the submit
flags are `ETNA_SUBMIT_NO_IMPLICIT` (0x0001), `ETNA_SUBMIT_FENCE_FD_IN`
(0x0002), `ETNA_SUBMIT_FENCE_FD_OUT` (0x0004) and `ETNA_SUBMIT_SOFTPIN`
(0x0008). `ETNA_SUBMIT_FLAGS` is the OR of all four.

Read from source (v6.6, include/uapi/drm/etnaviv_drm.h:197-212):
`struct drm_etnaviv_gem_submit` has `__u32 fence` marked `/* out */` (line
198), `__u32 flags` marked `in, mask of ETNA_SUBMIT_x` (207) and
`__s32 fence_fd` marked `in/out, fence fd (see ETNA_SUBMIT_FENCE_FD_x)` (208).
So one field carries the in-fence fd on the way in and the out-fence fd on the
way out. Separately, `fence` is a driver-private seqno, not an fd.

Read from source (v6.6, include/uapi/drm/etnaviv_drm.h:163-167,161-162): each
buffer in the submit has `ETNA_SUBMIT_BO_READ` (0x0001) or
`ETNA_SUBMIT_BO_WRITE` (0x0002) in `drm_etnaviv_gem_submit_bo.flags`.

Inferred: `ETNA_SUBMIT_FENCE_FD_IN` makes the job wait on a sync_file fd before
running, and `ETNA_SUBMIT_FENCE_FD_OUT` returns a sync_file fd for job
completion in `fence_fd`. The header only names the flags; the code that
implements them was not read.

## 2. Implicit sync

Read from source (v6.6, include/uapi/drm/etnaviv_drm.h:186):
`ETNA_SUBMIT_NO_IMPLICIT` exists, so implicit dma-buf sync is the default and
a submit has to opt out of it.

Inferred: the per-buffer READ/WRITE flags are the input to the reservation
(`dma_resv`) fences that a display driver's `prepare_fb` could pick up. Which
fence usage etnaviv attaches to each buffer was not read.

## 3. Waiting and timeouts, uapi only

Read from source (v6.6, include/uapi/drm/etnaviv_drm.h:221-228):
`struct drm_etnaviv_wait_fence` takes `pipe`, `fence` (the seqno), `flags`
(`ETNA_WAIT_NONBLOCK`, 0x01) and a `struct drm_etnaviv_timespec timeout`
(lines 44-47: `tv_sec`, `tv_nsec`, both `__s64`).

Read from source (v6.6, include/uapi/drm/etnaviv_drm.h:113-121,239-245):
`drm_etnaviv_gem_cpu_prep` and `drm_etnaviv_gem_wait` also carry a timeout.
`ETNA_PREP_READ`, `_WRITE` and `_NOSYNC` are 0x01, 0x02, 0x04.

The header does not say what a timed-out job does to its fence. The GPU hang
timeout and its effect on the out-fence (error set or not, signalled or not)
are in `etnaviv_sched.c` and `etnaviv_gpu.c`, which were not read.

## 4. What this means for the engine, inferred

Inferred: a GPU-rendered buffer from etnaviv can be handed over as an acquire
fence only if the producer requested `ETNA_SUBMIT_FENCE_FD_OUT`; that fd is
what would go to `IN_FENCE_FD`. If the producer does not, readiness stays a
promise from the caller (`docs/sync-fences.md` §3.1), or implicit sync via the
buffer's reservation object, depending on the display driver (see
`docs/fences/imx8mp-lcdif-source.md`, owned by another item). A fence that
errors on a GPU hang would have to become an observable drop or refusal. That
last point cannot be confirmed without the timeout code.

## Not read

- `etnaviv_gem_submit.c`: how the in-fence is turned into a scheduler
  dependency, how the out-fence fd is created and installed, ordering against
  submit, error paths, which fence usage is attached to buffers, flag
  validation, what `args->fence` is set to.
- `etnaviv_sched.c`: the scheduler timeout value, the timed-out-job path, what
  happens to the fence on a hang, the dependency callback.
- `etnaviv_gpu.c`: the hardware fence ops (driver and timeline names), event
  and IRQ completion that signals the fence, hang recovery.
- The DRM core and sync_file code.

Everything in those files is unclaimed here. A follow-up should fetch the
three files after the rate limit clears and fill sections 1 to 3 with
function-level tags.
