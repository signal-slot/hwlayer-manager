# SYNC_IOC_FILE_INFO timestamp_ns of a CRTC out-fence, read from source

Scope: what `sync_fence_info.timestamp_ns`, returned by `SYNC_IOC_FILE_INFO`,
means for the fence behind an `OUT_FENCE_PTR` sync_file, and what that implies
for the planned `out-fence-timing` fields `t_fence_kernel_ns` and
`kernel_fence_minus_flip_ns` (`= t_fence_kernel_ns - t_flip_kernel_ns`). It
complements [`sync-file-uapi-source.md`](sync-file-uapi-source.md) (v6.6) for
the design in [`../sync-fences.md`](../sync-fences.md). Host reading only.
Nothing here ran on a board or in vkms and no measurement was taken, so this
note makes no M1 to M3 claim and no hardware claim. Vendor kernels (the
Forlinx 6.12.58 tree on the OK3572-C and others) were not read; what holds
for them is inferred and the board runs are to compare against it.

## Pinned tag and what was read

Pinned tag: mainline Linux **v6.12**. Each file was fetched whole (one HTTPS
GET per file, saved under a fresh directory and read from disk), no tree
clone:

| Short name | Kernel path (v6.12) | Lines |
| --- | --- | --- |
| `sync_file.c` | `drivers/dma-buf/sync_file.c` | 391 |
| `uapi/sync_file.h` | `include/uapi/linux/sync_file.h` | 113 |
| `dma-fence.c` | `drivers/dma-buf/dma-fence.c` | 1025 |
| `dma-fence.h` | `include/linux/dma-fence.h` | 685 |
| `sw_sync.c` | `drivers/dma-buf/sw_sync.c` | 494 |
| `drm_file.c` | `drivers/gpu/drm/drm_file.c` | 996 |
| `drm_vblank.c` | `drivers/gpu/drm/drm_vblank.c` | 2163 |
| `drm_atomic_uapi.c` | `drivers/gpu/drm/drm_atomic_uapi.c` | 1538 |
| `drm_crtc.c` | `drivers/gpu/drm/drm_crtc.c` | (fetched whole) |
| `drm_atomic_helper.c` | `drivers/gpu/drm/drm_atomic_helper.c` | (fetched whole) |
| `rockchip_drm_vop2.c` | `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` | 3227 |

Fetch form: `https://raw.githubusercontent.com/torvalds/linux/v6.12/<path>`.

Tag form of every claim: `read from source (v6.12, <kernel path>:<line>)` or
`inferred`. Line numbers are those of the fetched v6.12 files.

## 1. How SYNC_IOC_FILE_INFO fills timestamp_ns

- The ioctl is `SYNC_IOC_FILE_INFO`, `_IOWR('>', 4, struct sync_file_info)`;
  it fills one `struct sync_fence_info` per fence of the sync_file, each
  holding `obj_name`, `driver_name`, `status`, `flags` and `timestamp_ns`
  (documented as "timestamp of status change in nanoseconds"). read from
  source (v6.12, include/uapi/linux/sync_file.h:36-52,110).
- `sync_fill_fence_info()` sets `info->timestamp_ns` to
  `ktime_to_ns(dma_fence_timestamp(fence))` when `dma_fence_is_signaled(fence)`
  and to `ktime_set(0, 0)` (zero) otherwise. read from source (v6.12,
  drivers/dma-buf/sync_file.c:262-277, the assignment at 271-274).
- So the value is 0 when the fence has not signalled. It is not 0 for a fence
  that signalled with an error: such a fence is still signalled, `status` is
  negative and `timestamp_ns` is its signal time. read from source (v6.12,
  drivers/dma-buf/sync_file.c:268-274; include/linux/dma-fence.h:450-461).
- It is also not filled when userspace passes `num_fences = 0`: that path
  only returns the fence count and the overall status, and copies no
  `sync_fence_info`. read from source (v6.12,
  drivers/dma-buf/sync_file.c:300-318).
- The clock: `dma_fence_timestamp()` returns `fence->timestamp`, the value
  stored when the fence was signalled; the signal functions document it as
  the "fence signal timestamp in kernel's CLOCK_MONOTONIC time domain".
  read from source (v6.12, include/linux/dma-fence.h:588-604;
  drivers/dma-buf/dma-fence.c:350-359,396-405).
- `dma_fence_timestamp()` busy-waits for `DMA_FENCE_FLAG_TIMESTAMP_BIT`, which
  the signaller sets after storing the timestamp, so a reader that sees the
  fence signalled still gets the final value. If the signalled bit were
  clear it returns the current `ktime_get()` (after a `WARN_ON`), but
  `sync_fill_fence_info()` only calls it for signalled fences. read from
  source (v6.12, include/linux/dma-fence.h:595-604;
  drivers/dma-buf/dma-fence.c:382-383).
- `dma_fence_is_signaled()` can itself signal a fence: when the `signaled`
  op reports true it calls `dma_fence_signal()`, so the timestamp is then the
  time of that query. The CRTC out-fence's ops have only `get_driver_name`
  and `get_timeline_name` and no `signaled` op, so querying it never signals
  it. read from source (v6.12, include/linux/dma-fence.h:450-461;
  drivers/gpu/drm/drm_crtc.c:179-182).
- For a merged or array sync_file the ioctl iterates the contained fences
  with `dma_fence_unwrap_for_each` and fills one entry each. A CRTC out-fence
  sync_file holds the single fence from `drm_crtc_create_fence()`, so there
  is one entry. read from source (v6.12, drivers/dma-buf/sync_file.c:296-298,
  335-339; drivers/gpu/drm/drm_atomic_uapi.c:1234,1238).

## 2. Which timestamp an OUT_FENCE_PTR fence gets

- The atomic ioctl creates the fence with `drm_crtc_create_fence()`, exports
  it through `setup_out_fence()` and attaches it to the commit's pending
  event as `crtc_state->event->base.fence`. read from source (v6.12,
  drivers/gpu/drm/drm_atomic_uapi.c:1234-1244).
- When the driver delivers that event it ends in
  `drm_crtc_send_vblank_event()` (the Rockchip VOP2 driver calls it from its
  vblank interrupt once the config-done bit has cleared, and from the disable
  path). read from source (v6.12, drivers/gpu/drm/rockchip/rockchip_drm_vop2.c:2596-2603,
  1045-1048).
- `drm_crtc_send_vblank_event()` takes `seq` and `now` from
  `drm_vblank_count_and_time()` when the device has vblank support, and
  `now = ktime_get()` when it has none, then calls `send_vblank_event()`.
  read from source (v6.12, drivers/gpu/drm/drm_vblank.c:1123-1139).
- `drm_vblank_count_and_time()` returns `vblank->time`, the stored time of the
  most recent vblank, not the time of the call. `store_vblank()` writes it
  from `t_vblank`. read from source (v6.12, drivers/gpu/drm/drm_vblank.c:941-960,
  184-196).
- `send_vblank_event()` writes that same `now` into the flip-complete
  event's `tv_sec`/`tv_usec` and then calls
  `drm_send_event_timestamp_locked(dev, &e->base, now)`. The in-source
  comment says the timestamp is reused for the associated fence so that
  fence and vsync times "match exactly with HW vsync". read from source
  (v6.12, drivers/gpu/drm/drm_vblank.c:1024-1058).
- `drm_send_event_helper()` signals `e->fence` with
  `dma_fence_signal_timestamp(e->fence, timestamp)` when `timestamp` is
  non-zero and with `dma_fence_signal()` (current `ktime_get()`) when it is
  zero. read from source (v6.12, drivers/gpu/drm/drm_file.c:729-745,
  776-781; drivers/dma-buf/dma-fence.c:461-480).
- So `dma_fence_signal_timestamp` is passed the vblank timestamp, not the
  moment of signalling, on the `drm_crtc_send_vblank_event()` path above. The
  signal-moment (`ktime_get()`) timestamp arises only for events sent through
  `drm_send_event()` or `drm_send_event_locked()`, which pass 0, and for a
  device without vblank support, where `now` is itself `ktime_get()`. read
  from source (v6.12, drivers/gpu/drm/drm_file.c:797-826;
  drivers/gpu/drm/drm_vblank.c:1131-1137).
- The helper path without a hardware vblank interrupt,
  `drm_atomic_helper_fake_vblank()` for `no_vblank` CRTCs, also goes through
  `drm_crtc_send_vblank_event()`. read from source (v6.12,
  drivers/gpu/drm/drm_atomic_helper.c:2455-2472).
- Whether a given driver sends its event through this path is a driver fact.
  Only the Rockchip VOP2 driver at v6.12 was read, and it does. The Forlinx
  vendor driver and the other boards' drivers were not read. inferred.

## 3. Comparison with the flip event and the vblank clock

- The page-flip event's `tv_sec`/`tv_usec` come from the same `now` as the
  fence timestamp (section 2), but are split into whole seconds and
  microseconds: `tv_usec = tv_nsec / 1000`, which truncates the sub-microsecond
  part. The comment says the fields are unsigned 32-bit and safe "as we always
  use monotonic timestamps since linux-4.15". read from source (v6.12,
  drivers/gpu/drm/drm_vblank.c:1032-1041).
- The vblank clock is `CLOCK_MONOTONIC`: the fallback is `ktime_get()` and the
  wait-vblank reply and event code state monotonic timestamps. The precise
  timestamp of a driver with `get_vblank_timestamp` is built from `etime`,
  also `ktime_get()` based, minus the scanout offset. read from source
  (v6.12, drivers/gpu/drm/drm_vblank.c:882-887,1038-1039,1719-1720,
  734-745,784-787).
- `fence->timestamp` is therefore on the same clock as the flip event's time
  and as `Latch.timestamp`; no clock conversion is needed to subtract them.
  read from source (v6.12, drivers/dma-buf/dma-fence.c:350-359; the vblank
  lines above).
- The harness's `t_flip_kernel_ns` is documented as "the event's own timestamp
  (the kernel's vertical blank time)" and `composition-drm`'s `LatchInfo`
  stores it as the event's `tv_sec`/`tv_usec` on the DRM clock. That is the
  repository's own code, not kernel source
  (`tools/drm-harness/src/outfence_timing.rs:19-20`,
  `crates/composition-drm/src/lib.rs:182-184`). That the conversion to
  nanoseconds keeps only microsecond resolution follows from the uapi fields;
  the `drm` crate's conversion was not read. inferred.

## 4. What a sw_sync fence's timestamp is

- A sw_sync point is signalled by `sync_timeline_signal()`: it advances
  `obj->value`, and for each point now satisfied calls
  `dma_fence_signal_locked(&pt->base)` under `obj->lock`. read from source
  (v6.12, drivers/dma-buf/sw_sync.c:223-256, the call at 250).
- `dma_fence_signal_locked()` is `dma_fence_signal_timestamp_locked(fence,
  ktime_get())`, so the timestamp is the kernel time of that call, on
  `CLOCK_MONOTONIC`. It is the moment of the signalling ioctl, not a vblank.
  read from source (v6.12, drivers/dma-buf/dma-fence.c:442-446).
- The ioctl that triggers it is `sw_sync_ioctl_inc()`, which calls
  `sync_timeline_signal()`. read from source (v6.12,
  drivers/dma-buf/sw_sync.c:411-426).
- Closing the timeline fd signals every remaining point with error `-ENOENT`
  through `dma_fence_signal_locked()`, so those points are signalled
  (non-zero `timestamp_ns`, negative `status`). read from source (v6.12,
  drivers/dma-buf/sw_sync.c:347-358).
- A sw_sync point never signalled has `timestamp_ns = 0` (section 1). The
  `signaled` op of the timeline compares the point to the timeline value, so
  `dma_fence_is_signaled()` can also signal a point lazily with a
  query-time `ktime_get()`; in practice `sync_timeline_signal()` signals
  the fence first. read from source (v6.12, drivers/dma-buf/sw_sync.c:169-174,
  211-219; include/linux/dma-fence.h:450-461).

## 5. What follows for t_fence_kernel_ns and kernel_fence_minus_flip_ns

Definitions as planned: `t_fence_kernel_ns` is `timestamp_ns` of the out-fence
from `SYNC_IOC_FILE_INFO`, read after it signalled; `t_flip_kernel_ns` is the
flip event time; `kernel_fence_minus_flip_ns = t_fence_kernel_ns -
t_flip_kernel_ns`.

- Where the driver delivers the event through `drm_crtc_send_vblank_event()`
  (section 2), the fence timestamp and the event's `tv_sec`/`tv_usec` come
  from one `now`, so the fence timestamp is the exact nanosecond vblank time.
  Subtracting the event time, which carries microseconds only, gives a
  difference from **0 up to 999 ns, never negative** (read from source, not measured): it is the truncated
  sub-microsecond remainder of the vblank time. It is not a latency, and it
  is not a "small positive delta" caused by scheduling. Whether it comes out
  as 0 depends only on the vblank time falling on a whole microsecond.
  read from source (v6.12, drivers/gpu/drm/drm_vblank.c:1032-1041,1057;
  drivers/gpu/drm/drm_file.c:741-742).
- For one frame, a difference of exactly 0 on every sample is possible only
  where the driver's timestamp is already microsecond-granular. Many timed
  values with sub-microsecond parts would show a spread inside that 0 to
  999 ns window (inferred from the source reading; not measured).
- A value outside 0 to 999 ns (not measured, inferred) would mean a different path. Larger and
  positive, around the interval between the event and a later signal: the
  event was sent with `drm_send_event()`/`drm_send_event_locked()` or
  the device has no vblank support (fence stamped at the signal moment, event
  at the vblank time). Negative: the event time was taken by another route
  than the fence's. `timestamp_ns = 0` would mean the fence was unsignalled
  when read (section 1), and the field is then left out of the
  summary. read from source for the path conditions (v6.12,
  drivers/gpu/drm/drm_file.c:741-744,797-826;
  drivers/gpu/drm/drm_vblank.c:1131-1137); the reading of an observed
  value is inferred.
- Neither value is the time userspace saw the fence readable. The existing
  `fence_minus_flip_ns` (`t_fence_readable_ns - t_flip_readable_ns`) measures
  wakeups of the poll loop; `kernel_fence_minus_flip_ns` measures only the
  kernel's two stamps and does not depend on userspace scheduling. inferred.
- All of this is v6.12 mainline. The Forlinx 6.12.58 vendor tree and the
  vendor VOP2 driver were not read; a vendor kernel that stamps the fence
  differently would show a different difference. The board runs compare
  the observed value to the 0 to 999 ns expectation above (read from source,
  not measured). Nothing is measured here.
