# dma_fence deadline hints and the readiness token's timeout policy

Status: **partial. No source file was read.** Pinned tag chosen for the read: Linux v6.6.
The fetch of the five files (`drivers/dma-buf/dma-fence.c`, `drivers/dma-buf/sync_file.c`,
`include/uapi/linux/sync_file.h`, `drivers/gpu/drm/drm_atomic_helper.c`,
`drivers/gpu/drm/drm_vblank.c`) did not happen: the sandbox refused the download commands
and the fallback web fetch of `raw.githubusercontent.com` returned HTTP 429 (inferred from
the fetch tool's report, no body received). Therefore this document has no
"read from source" claim and no line numbers. Every claim below is `inferred` from
general knowledge of the kernel and must be re-checked against v6.6 before anything cites it.
No hardware and no measured claim is made.

## What was to be answered

1. Does the atomic commit path set a deadline on plane in-fences, and where?
2. Can userspace set a deadline on a sync_file fd (`SYNC_IOC_SET_DEADLINE`)?
3. What does either mean for the readiness token's timeout policy (sync-fences §3.1)?

## Claims (all unverified)

- inferred: the kernel has a `dma_fence_set_deadline()` entry point and an optional per-fence
  `set_deadline` operation. It is a hint only; a fence implementation may ignore it.
  Re-check in `drivers/dma-buf/dma-fence.c` at v6.6.
- inferred: the DRM atomic helper sets a deadline on each plane in-fence from the next
  vblank time while it waits for fences in `drm_atomic_helper_wait_for_fences()`, using the
  vblank timestamp helper in `drm_vblank.c`. Re-check in `drivers/gpu/drm/drm_atomic_helper.c`
  and `drivers/gpu/drm/drm_vblank.c`. Whether this exists at v6.6 or only later is not known.
- inferred: `SYNC_IOC_SET_DEADLINE` is a sync_file ioctl that forwards a deadline to the
  fence. Re-check in `include/uapi/linux/sync_file.h` and `drivers/dma-buf/sync_file.c`.
  Whether it exists at v6.6 is not known.

## Implication for the timeout policy (inferred)

- inferred: a deadline hint tells the producer when the consumer wants the fence signalled;
  it does not make the fence signal and does not bound how long it stays pending. A fence
  can still stay pending forever, so the token's own timeout stays necessary.
- inferred: the token's timeout should therefore not be derived from the kernel's deadline;
  the two are separate. The engine owns "give up and drop" (an observable drop per §3.1);
  the kernel deadline only helps the producer finish early.
- inferred: if the DRM glue passes the in-fence to the kernel in an atomic commit and the
  kernel sets the deadline itself, the engine does not need to call the ioctl. An engine
  that waits on the fence itself before commit (the fence is not given to the kernel) would
  get no deadline hint unless it calls the ioctl, which needs `unsafe` or a dependency and
  so sits outside `composition-core` (forbid(unsafe_code), no dependencies).

## What `timeout-policy.md` could cite

Nothing from this file as source evidence yet. It may cite the three "inferred" implications
above as design input only, and should state that they are unverified. A later run with
network access should replace them with `read from source (v6.6, <file>:<line>)` claims.

## Not read

All five files listed at the top.
