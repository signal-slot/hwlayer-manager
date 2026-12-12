# dma_fence and DRM vblank tracepoints, read from source

Scope: which kernel tracepoints a later fence measurement (plan #453) could
use. Host reading only. Nothing was run, nothing measured, and this note makes <!-- claims-ok -->
no hardware claim and no M1 to M3 claim.

## Pinned source

Read from source (v6.12), 2026-11-29, whole files, raw, from the GitHub mirror
tag `v6.12` (no clone):

| File | Status |
| --- | --- |
| `include/trace/events/dma_fence.h` (89 lines) | read |
| `drivers/gpu/drm/drm_trace.h` (74 lines) | read |
| `include/uapi/linux/sync_file.h` (113 lines) | read |

URL form: `https://raw.githubusercontent.com/torvalds/linux/v6.12/<path>`.

Not read: the call sites of the tracepoints (`drivers/dma-buf/dma-fence.c`,
`drivers/gpu/drm/drm_vblank.c`, `drm_atomic_helper.c`) and any driver. Every
statement about when a tracepoint fires is therefore *not read*, and is marked
inferred where made below. Other kernel versions: not read.

## 1. dma_fence tracepoints (`dma_fence.h`)

Read from source (v6.12): `TRACE_SYSTEM` is `dma_fence`. One event class
`dma_fence` with seven events that share it, all with
`TP_PROTO(struct dma_fence *fence)`:

| Event | Fields |
| --- | --- |
| `dma_fence_init` | driver, timeline, context, seqno |
| `dma_fence_emit` | same |
| `dma_fence_enable_signal` | same |
| `dma_fence_signaled` | same |
| `dma_fence_wait_start` | same |
| `dma_fence_wait_end` | same |
| `dma_fence_destroy` | same |

Read from source (v6.12): the class records `driver` (string, from
`fence->ops->get_driver_name`), `timeline` (string, from
`get_timeline_name`), `context` (unsigned int, `fence->context`) and `seqno`
(unsigned int, `fence->seqno`). The format line is
`driver=%s timeline=%s context=%u seqno=%u`.

Read from source (v6.12): the header has no field for a fence status, an error
code, a file descriptor or a sync_file. A fence is identified only by the
tuple (driver, timeline, context, seqno).

Read from source (v6.12): there is no dma_fence tracepoint with a "deadline"
or "error set" event in this header.

## 2. DRM vblank tracepoints (`drm_trace.h`)

Read from source (v6.12): `TRACE_SYSTEM` is `drm`, `TRACE_INCLUDE_FILE` is
`drm_trace`. Three events, all `TRACE_EVENT`:

| Event | Proto | Printed format |
| --- | --- | --- |
| `drm_vblank_event` | `int crtc, unsigned int seq, ktime_t time, bool high_prec` | `crtc=%d, seq=%u, time=%lld, high-prec=%s` |
| `drm_vblank_event_queued` | `struct drm_file *file, int crtc, unsigned int seq` | `file=%p, crtc=%d, seq=%u` |
| `drm_vblank_event_delivered` | same | `file=%p, crtc=%d, seq=%u` |

Read from source (v6.12): `crtc` is an int (the CRTC index as passed by the
caller, inferred to be the pipe number, not the object id: the call site was
not read). `time` is a `ktime_t` carried in the event, so it is a value the
kernel computed, separate from the trace buffer timestamp. `high_prec` is a
bool.

Read from source (v6.12): this header has no page-flip-complete event, no
atomic-commit event and no plane or CRTC property event. There is no
tracepoint here that names `IN_FENCE_FD` or `OUT_FENCE_PTR`.

## 3. Timebase facts (`sync_file.h`)

Read from source (v6.12): `struct sync_file_info` carries `status`
(1 signaled, 0 active, <0 error) and `num_fences`; `struct sync_fence_info`
carries per-fence `obj_name`, `driver_name`, `status` and `timestamp_ns`
("timestamp of status change in nanoseconds"). The ioctls are
`SYNC_IOC_MERGE` (3), `SYNC_IOC_FILE_INFO` (4) and `SYNC_IOC_SET_DEADLINE`
(5).

Read from source (v6.12): the deadline struct comment says the timebase of
`deadline_ns` is `CLOCK_MONOTONIC`, "same as vblank".

Read from source (v6.12): the header does not say which clock `timestamp_ns`
uses. Not read.

## 4. How a board run could time acquire-fence signal to latch

Everything in this section is inferred: it is a plan, not a result. No run was
made.

- Inferred: enable the events `dma_fence:dma_fence_signaled`,
  `dma_fence:dma_fence_init`, `drm:drm_vblank_event` through tracefs, and
  record them with a monotonic trace clock so that they share a base with
  `CLOCK_MONOTONIC` and with the engine's own timestamps. The clock names
  available in tracefs were not read.
- Inferred: the acquire-fence signal time is the `dma_fence_signaled` event
  whose (driver, timeline, context, seqno) equals the producer's fence. The fd
  given to `IN_FENCE_FD` does not appear in any event, so the tuple must come
  from outside: `SYNC_IOC_FILE_INFO` on the fd (driver_name, obj_name) gives
  driver and timeline names, but not `context` or `seqno`. A way to get those
  numbers is not established by these three files. Open question for plan #453.
- Inferred: a fence may signal before any waiter exists. `dma_fence_signaled`
  would still appear only if the signal path calls it with the tracepoint
  compiled in; the call site was not read, so absence of the event must not be
  read as "not signalled". `sync_fence_info.status` and `timestamp_ns` from
  `SYNC_IOC_FILE_INFO` is the second source for the signal time.
- Inferred: the latch moment is the first `drm_vblank_event` after the commit
  for the CRTC of the plane, taking `time` as the vblank timestamp and
  comparing `seq` with the sequence read before the commit. Whether the
  event fires for the commit's own flip, or for every vblank, was not read.
- Inferred: `drm_vblank_event_queued` and `drm_vblank_event_delivered` carry
  a `file` pointer, so they can be matched to the committing process's
  `drm_file`. They would bracket the user-space delivery of the page-flip
  event; the delay between "latched" and "event read by the caller" is
  `delivered` time minus `drm_vblank_event` time.
- Inferred: the interval of interest is `drm_vblank_event.time` minus the
  `dma_fence_signaled` trace timestamp (after converting both to one clock).
  The `OUT_FENCE_PTR` fence gives a cross-check: its `timestamp_ns` is the
  release time to compare with the vblank time.
- Inferred: tracepoints are driver-agnostic, so the same recipe could apply to
  any driver that uses `dma_fence`; whether a given driver's flip path emits
  `drm_vblank_event` is a per-driver fact that none of the three files shows.
- Inferred: cost and ordering limits of tracing (buffer size, overhead on a
  small board, events lost) are not known from source and must be stated in
  the run's own record.

## 5. What this note does not say

- No claim about any board, driver or kernel version other than the v6.12
  headers above.
- No measured latency, jitter or event rate. <!-- claims-ok -->
- No M1, M2 or M3 claim. A run under plan #453 would be its own record.
