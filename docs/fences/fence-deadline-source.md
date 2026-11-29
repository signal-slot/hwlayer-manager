# dma_fence deadline hints and the readiness token's timeout policy

Status: **partial.** Pinned tag: Linux v6.6. One of the five planned files was read
(`drivers/dma-buf/dma-fence.c`, fetched whole from `raw.githubusercontent.com` at tag v6.6,
1024 lines). The other four were not fetched because the fetch commands needed an approval
that was not given: `drivers/dma-buf/sync_file.c`, `include/uapi/linux/sync_file.h`,
`drivers/gpu/drm/drm_atomic_helper.c`, `drivers/gpu/drm/drm_vblank.c`.
No hardware and no measured claim is made.

## What was to be answered

1. Does the atomic commit path set a deadline on plane in-fences, and where? **Not answered**
   (needs `drm_atomic_helper.c`, `drm_vblank.c`).
2. Can userspace set a deadline on a sync_file fd (`SYNC_IOC_SET_DEADLINE`)? **Not answered**
   (needs `sync_file.h`, `sync_file.c`).
3. What does a deadline hint mean for the readiness token's timeout policy (sync-fences §3.1)?
   Answered in part from `dma-fence.c`, see below.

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
- read from source (v6.6, drivers/dma-buf/dma-fence.c:968-972): `dma_fence_set_deadline()`
  calls `fence->ops->set_deadline` only if the op is set and the fence is not yet signaled.
  A fence whose producer has no such op ignores the hint.

## Claims not read from source (all inferred)

- inferred: the DRM atomic helper sets the deadline on plane in-fences from the next vblank
  time while it waits for fences (`drm_atomic_helper_wait_for_fences()`). Not checked in
  `drm_atomic_helper.c` or `drm_vblank.c` at v6.6.
- inferred: `SYNC_IOC_SET_DEADLINE` is a sync_file ioctl that forwards a deadline to the
  fences inside. Not checked in `sync_file.h` or `sync_file.c` at v6.6.

## Implication for the timeout policy

- inferred (from the dma-fence.c:950-953 and :968-972 lines above): a deadline hint does not
  make a fence signal and does not bound how long it stays pending. The hint may be ignored
  and the fence may stay pending forever, so the token's own timeout stays necessary.
- inferred: the token's timeout should not be derived from the kernel deadline. The engine owns
  "give up and drop" (an observable drop per §3.1); the kernel deadline only helps a
  producer finish early.
- inferred: if the DRM glue hands the in-fence to the kernel in an atomic commit and the
  kernel sets the deadline itself, the engine does not need to set one. An engine that waits
  on the fence itself before commit would give the producer no hint unless it calls the
  ioctl, which needs `unsafe` or a dependency and so sits outside `composition-core`
  (forbid(unsafe_code), no dependencies).

## What `timeout-policy.md` could cite

From this file as source evidence: the five `read from source (v6.6, dma-fence.c:...)` claims
above, in particular that a hint may be ignored (:950-953, :968-972). The "inferred" claims are
design input only and unverified.

## Not read

`drivers/dma-buf/sync_file.c`, `include/uapi/linux/sync_file.h`,
`drivers/gpu/drm/drm_atomic_helper.c`, `drivers/gpu/drm/drm_vblank.c`, and
`include/linux/dma-fence.h` (where the `set_deadline` op is documented; it was not on the file list).
