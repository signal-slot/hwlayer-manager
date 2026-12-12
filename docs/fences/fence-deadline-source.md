# dma_fence deadline hints and the readiness token's timeout policy

Status: **read from source.** Pinned tag: Linux v6.6. Five files were fetched whole from
`git.kernel.org` (plain endpoint, `?h=v6.6`): `drivers/dma-buf/dma-fence.c` (1024 lines),
`include/linux/dma-fence.h` (669), `drivers/gpu/drm/drm_atomic_helper.c` (3761),
`drivers/dma-buf/sync_file.c` (372) and `include/uapi/linux/sync_file.h` (91). The
`drm_vblank.c` claims below come from an earlier read and were not re-fetched. No hardware and
no measured claim is made. <!-- claims-ok -->

**Answer at v6.6:** `dma_fence_set_deadline` **exists** (read from source, v6.6,
drivers/dma-buf/dma-fence.c:968-973, declared in include/linux/dma-fence.h:625).
`SYNC_IOC_SET_DEADLINE` **does not exist** (read from source, v6.6,
include/uapi/linux/sync_file.h:88-89 defines only `SYNC_IOC_MERGE` and `SYNC_IOC_FILE_INFO`;
drivers/dma-buf/sync_file.c:350-361 handles only those two).

## What was to be answered

1. Does the atomic commit path set a deadline on plane in-fences, and where? **Yes at v6.6**,
   see "Atomic commit path".
2. Can userspace set a deadline on a sync_file fd (`SYNC_IOC_SET_DEADLINE`)? **Not in the v6.6
   uapi header**, see "sync_file uapi". `sync_file.c` was not read.
3. What does a deadline hint mean for the readiness token's timeout policy (sync-fences §3.1)?
   See "Implication".

## Claims from dma-fence.c

- read from source (v6.6, drivers/dma-buf/dma-fence.c:917-952): deadline hints exist in
  v6.6. The comment block "deadline hints" says a hint is set on a `dma_fence` with
  `dma_fence_set_deadline` and conveys "an appropriate sense of urgency to the signaling driver".
- read from source (v6.6, drivers/dma-buf/dma-fence.c:941-945): a deadline is an absolute
  ktime (CLOCK_MONOTONIC for userspace facing APIs). It may be a future point such as the
  vblank deadline for page-flipping, or the current time for an immediate hint.
- read from source (v6.6, drivers/dma-buf/dma-fence.c:947-948): several deadlines may be
  set on one fence, even in parallel.
- read from source (v6.6, drivers/dma-buf/dma-fence.c:950-953): the hint is "just that, a
  hint". The driver that created the fence may raise frequency, change scheduling, "or doing
  nothing at all".
- read from source (v6.6, include/linux/dma-fence.h:262-279): the `set_deadline` op is
  documented as optional ("This callback is optional"); with several deadlines the callee is
  expected to track the soonest, and a deadline before the current time means "immediate".
- read from source (v6.6, drivers/dma-buf/dma-fence.c:968-972): `dma_fence_set_deadline()`
  calls `fence->ops->set_deadline` only if the op is set and the fence is not yet signaled.
  A fence whose producer has no such op ignores the hint.

## Atomic commit path

- read from source (v6.6, drivers/gpu/drm/drm_atomic_helper.c:1532-1571): the static helper
  `set_fence_deadline()` is for "atomic updates which touch just a single CRTC". For each CRTC
  in the state it skips CRTCs that need a modeset (:1549) or are not active (:1552), asks
  `drm_crtc_next_vblank_start()` for the next vblank start (:1555), skips the CRTC if that fails,
  and keeps the earliest time. If no CRTC gave a time it returns without setting anything
  (:1562-1564). Otherwise it calls `dma_fence_set_deadline(new_plane_state->fence, vbltime)` on
  every plane state that has a fence (:1566-1569).
- read from source (v6.6, drivers/gpu/drm/drm_atomic_helper.c:1602): the call site is the first
  statement of `drm_atomic_helper_wait_for_fences()`, before the wait loop. So a driver that
  uses this helper sets the hint on every plane in-fence before it blocks.
- read from source (v6.6, drivers/gpu/drm/drm_atomic_helper.c:1615): the wait is
  `dma_fence_wait(new_plane_state->fence, pre_swap)`, with no timeout argument; a failure is
  returned to the caller (:1616-1617). The `pre_swap` flag only makes the wait interruptible
  (:1610-1614).
- read from source (v6.6, drivers/gpu/drm/drm_vblank.c:996-1021): `drm_crtc_next_vblank_start()`
  returns an error when the device has no vblank support (:1003), when frame or line duration
  is unknown (:1009) or when the last vblank timestamp cannot be had (:1012). It otherwise adds
  the vblank-start offset to the last vblank timestamp. So the deadline is a computed estimate
  and is absent when any of these fail.
- read from source (v6.6, drivers/gpu/drm/drm_atomic_helper.c:1536-1571, :1602): the only
  caller of `set_fence_deadline()` in this file is `drm_atomic_helper_wait_for_fences()`, so a
  driver that never reaches that function does not get this hint from this helper.
- read from source (v6.6, drivers/gpu/drm/drm_atomic_helper.c:1816, :2031):
  `drm_atomic_helper_wait_for_fences()` is called from the helper's `commit_tail()` (:1816) and
  from `drm_atomic_helper_commit()` for blocking commits (:2031, `pre_swap` true). A driver
  with its own `atomic_commit` or commit tail that uses neither may skip it.
- inferred (not confirmed in v6.6): which drivers use these helpers. Only the five named files
  were fetched, so no driver source was read.

## sync_file uapi

- read from source (v6.6, include/uapi/linux/sync_file.h:88-89): the header defines only
  `SYNC_IOC_MERGE` and `SYNC_IOC_FILE_INFO` (`grep` for "deadline" in the file finds nothing).
  There is no `SYNC_IOC_SET_DEADLINE` at v6.6, so the task statement's userspace deadline ioctl
  is not in this tag's uapi header. Whether a later tag adds it was not checked.
- read from source (v6.6, drivers/dma-buf/sync_file.c:350-361): `sync_file_ioctl()` switches
  only on `SYNC_IOC_MERGE` and `SYNC_IOC_FILE_INFO`; a search for "deadline" in `sync_file.c`
  and `sync_file.h` finds nothing. So a sync_file fd at v6.6 has no way to set a deadline on
  its fence from userspace.
- inferred (not confirmed in v6.6): whether a later tag adds a deadline ioctl. Only v6.6 was
  read.

## Implication for the timeout policy

- Design reading of dma-fence.c:950-953, :968-972, dma-fence.h:262-279 and
  drm_atomic_helper.c:1615 (those lines are read from source; the conclusion is the note's
  own): a deadline hint does not make a fence signal and does not bound how long it stays
  pending. The hint may be ignored, and the helper's own wait has no timeout, so the token's
  own timeout stays necessary.
- Design reading, same lines: the token's timeout should not be derived from the kernel
  deadline. The engine owns "give up and drop" (an observable drop per §3.1); the kernel
  deadline only helps a producer finish early.
- Design reading (drm_atomic_helper.c:1602, :1816, :2031; sync_file.c:350-361): if the DRM glue hands the in-fence to the kernel with IN_FENCE_FD in an atomic
  commit on a driver that uses the helper, the kernel sets the hint itself and the engine need
  not (which drivers use it is inferred, not confirmed in v6.6). An engine that waits on the fence itself before commit gives the producer no hint, and
  at v6.6 userspace has no sync_file ioctl to add one (see above).

## What `timeout-policy.md` could cite

From this file as source evidence: the `read from source (v6.6, ...)` claims above, in
particular that a hint may be ignored (dma-fence.c:950-953, :968-972), that the helper sets it
only for single-CRTC non-modeset updates (drm_atomic_helper.c:1532-1571), that its wait has no
timeout (:1615), and that v6.6's sync_file.h has no deadline ioctl. The one claim left
unconfirmed (which drivers use the helper) is design input only.

## Not read

No driver source (the `set_deadline` implementations in GPU drivers) and no tag after v6.6.
`drivers/gpu/drm/drm_vblank.c` was not re-fetched in this pass.
