# vc4: when the page-flip event is sent (BCM2711, BCM2712)

Date of reading: 2026-11-29. Source reading only; no board was used and no
figure on this page was measured. This page says nothing about milestones
M1, M2 or M3. It bounds what `commit` to `latched tev` means in
`docs/board-metrics.md` on the Raspberry Pi 4 / CM4 (BCM2711, vc4 HVS gen 5,
`VC4_GEN_5`) and the Raspberry Pi 5 (BCM2712, HVS gen 6, `VC4_GEN_6`).

## Source and how it was read

- Tree: raspberrypi/linux, branch `rpi-6.6.y`, `git ls-remote` on
  2026-11-29 gave commit `bba53a117a4a5c29da892962332ff1605990e17a`.
- Files: `drivers/gpu/drm/vc4/vc4_crtc.c`, `vc4_hvs.c`, `vc4_kms.c`. Nothing
  else was read; DRM core (`drm_vblank.c`, `drm_atomic_helper.c`) was not.
- Caveat: the three files were first read through a web-fetch agent that
  quoted the functions. The key statements (handler, event send, dlist
  compare, `t_vblank`, `vpos`, event arming) were then re-checked by
  grep against raw downloads of `vc4_crtc.c` and `vc4_hvs.c`; `vc4_kms.c`
  was not re-checked. The branch head was unchanged at that check.

**Corrected 2026-12-31** (plan #505, `flip-pages-align`), against
[`presented-frame-flip-time-source.md`](presented-frame-flip-time-source.md):
§2 and §4 had the event about one active area after the new content began to
scan out; it is about one vblank before. §3 now cites the DRM core, and §5 is
narrowed to match. For this, `drm_vblank.c` was also read at the same commit
(byte-identical to torvalds `v6.6`), and `vc4_crtc.c` again. The board
kernels in the presented-frame pages are newer (6.12.47, 6.18.50); the new
page reads those, and what comes from them is marked as such below. Line
numbers without a tree name are from the commit above, under
`drivers/gpu/drm/`.

Tags: **read from source** (file, function), **inferred**, **not settled**, or
**observed** with its date (quoted from a board page).

## 1. Event path (read from source)

1. **read from source** (`vc4_hvs.c`, `vc4_hvs_atomic_flush`): the plane
   dlists are written into HVS dlist memory, then
   `vc4_hvs_install_dlist` writes the dlist start (`SCALER_DISPLISTX` on
   gen 5, `SCALER6_DISPX_LPTRS` on gen 6) and `vc4_hvs_update_dlist` runs.
2. **read from source** (`vc4_hvs.c`, `vc4_hvs_update_dlist`): if the CRTC
   state carries an event, it takes `drm_crtc_vblank_get`, stores the event
   in `vc4_crtc->event` and records `vc4_crtc->current_dlist` as the new
   dlist start. It does not call `drm_crtc_arm_vblank_event`; the driver
   keeps its own pointer.
3. **read from source** (`vc4_crtc.c`, `vc4_enable_vblank`,
   `vc4_crtc_irq_handler`): the vblank interrupt is the pixelvalve
   `PV_INT_VFP_START` (start of vertical front porch, i.e. end of the active
   area). `vc4_crtc_irq_handler` acks it and calls `vc4_crtc_handle_vblank`.
4. **read from source** (`vc4_crtc.c`, `vc4_crtc_handle_vblank`): it stores
   `crtc->t_vblank = ktime_get()` first, then calls
   `drm_crtc_handle_vblank` and `vc4_crtc_handle_page_flip`.
5. **read from source** (`vc4_crtc.c`, `vc4_crtc_handle_page_flip`): it reads
   the dlist the HVS is currently running (`SCALER_DISPLACTX` on gen 5,
   `SCALER6_DISPX_DL` field `LACT` on gen 6). Only if that equals
   `vc4_crtc->current_dlist` (or the CRTC feeds the transposer) it calls
   `drm_crtc_send_vblank_event` and `drm_crtc_vblank_put`. Otherwise the
   event stays and the next `PV_INT_VFP_START` tries again.
6. **read from source** (`vc4_kms.c`, `vc4_atomic_commit_tail`): the tail
   runs modeset disables, mux commit, `drm_atomic_helper_commit_planes`
   (which reaches `vc4_hvs_atomic_flush`), modeset enables, `fake_vblank`,
   `commit_hw_done`, `wait_for_flip_done`. Before that it waits for the
   previous commit on each used HVS FIFO (`drm_crtc_commit_wait` on
   `pending_commit`, set in `vc4_atomic_commit_setup`). The event is
   therefore sent from the interrupt, not from the tail.

## 2. Where the event sits against scanout

- **read from source** (`vc4_crtc_get_scanout_position` comments,
  `vc4/vc4_crtc.c:188-196`, `:216-224`): in vblank the HVS, "after getting the
  VSTART restart signal from the PV, just started refilling its fifo" from the
  top of the new framebuffers; a FIFO not yet full means "the very beginning
  of vblank". So the HVS starts a new frame, and takes a new dlist, in the
  vblank before the pixelvalve scans that frame out, not mid-frame.
- **inferred** (corrected 2026-12-31): a dlist written during active scanout
  of frame N is taken near the start of the vblank that follows N. The
  `PV_INT_VFP_START` at the end of the active area of N therefore already
  finds `LACT` == new (`vc4/vc4_crtc.c:861-869`), and the event is sent then,
  about one vblank **before** the new content begins to scan out in frame
  N+1. A write that lands after the HVS has restarted waits for the next
  restart and interrupt. Earlier text: the dlist becomes active at frame
  N+1 and the event comes at the end of that frame's active area.
- **not settled**: where the restart sits inside the vblank relative to the
  interrupt; the comments above give no line.
- A board reading that fits the corrected text, on a **different kernel**
  (6.12.47, gen 5): in the uncomposed control of the
  [reTerminal page](observed/presented-compose-reterminal-2026-12-31.md),
  commits start 1531 µs after the previous `flip_ns` and flip one period
  later with `flip_seq_diff` 1 (that page's medians, observed 2026-12-31). The
  earlier text would need two periods (inferred). The scanout helper and the
  dlist test cited here read the same in 6.12.47 and 6.18.50 (apart from the
  name of the gen 6 constant)
  ([new page](presented-frame-flip-time-source.md) §5). Gen 6 rests on the
  code only (inferred, not measured).
- **inferred**: on gen 5 the dlist switch is not tied to the EOF interrupt;
  EOF only drives freeing of stale dlists (**read from source**,
  `vc4_hvs.c`, `vc4_hvs_irq_handler`, `vc4_hvs_schedule_dlist_sweep`).
  On gen 6 there is no shared HVS handler: three per-channel `ch%u-eof`
  interrupts (`vc6_hvs_eof_irq_handler`) do the same sweep plus the
  background-fill bit. Neither sends the flip event.
- **read from source** (`vc4_crtc.c`, `vc4_async_page_flip_common`,
  `vc4_page_flip`): the async path (`DRM_MODE_PAGE_FLIP_ASYNC`, legacy
  page-flip ioctl) sends the event from a fence callback right after the
  plane address update, with no vblank wait. m2scene commits atomically
  (`docs/trace-format.md` §3 and the task description: `NONBLOCK |
  PAGE_FLIP_EVENT`), so that path is not used; not checked in m2scene here.

## 3. What the timestamp is

- **read from source** (`vc4_crtc_handle_vblank`): the driver takes its own
  `ktime_get()` at interrupt entry (`t_vblank`) and hands it to the scanout
  position callback.
- **read from source** (`vc4_crtc_get_scanout_position`): with
  `in_vblank_irq` true it sets `*vpos = -vblank_lines`
  (`vtotal - vdisplay`) and returns `t_vblank` as both start and end time,
  "assuming the irq handler got called close to first line of vblank". The
  driver comment says it cannot tell the core whether the FIFO state proves
  that. For `in_vblank_irq` false it returns `vpos = 0`, so the core would
  use its own sample time uncorrected. `.get_vblank_timestamp` is
  `drm_crtc_vblank_helper_get_vblank_timestamp` (core helper, `vc4_crtc_funcs`).
- **read from source** (`drm_vblank.c:779-785`,
  `drm_crtc_vblank_helper_get_vblank_timestamp_internal`; cited 2026-12-31,
  earlier inferred without reading the core): the helper returns
  `etime - delta_ns`, with `delta_ns` computed from `vpos` and `hpos`, "for end
  of vblank". `drm_crtc_send_vblank_event` takes the stored vblank time, not a
  new clock read (`drm_vblank.c:1131-1139`).
- **inferred**: with `vpos = -(vtotal - vdisplay)` the timestamp is `t_vblank`
  plus the vblank length, so it is later than the interrupt that sends the
  event: the estimated start of the next active scanout.
- **inferred** (corrected 2026-12-31): by §2 that is the start of scanout of
  the first frame with the new content. It is an estimate: `t_vblank` removes
  delays after handler entry (the driver comment names lock contention,
  `vc4/vc4_crtc.c:200-208`), but the interrupt latency before entry stays in
  it ([new page](presented-frame-flip-time-source.md) §5). Earlier text: the
  boundary one frame later, with the interrupt latency removed.
- Clock: whether it is `CLOCK_MONOTONIC` depends on the core flag
  `DRM_CAP_TIMESTAMP_MONOTONIC` and on `drm_vblank`; not read. m2scene asks
  for monotonic (`docs/trace-format.md` §3).

## 4. Bound on commit-to-latched (inferred)

- `commit t` (return of a non-blocking commit) is taken before the dlist is
  guaranteed to be installed, because the tail runs in a work item
  (`vc4_atomic_commit_tail`); the part before the tail is not read here.
- **inferred** (corrected 2026-12-31): `latched tev - commit t` on vc4 is the
  time from the commit to the next HVS take after the dlist install, plus
  about the vblank length (§2, §3). For commits at random phase with a quick
  install it therefore runs from about one vblank (0.667 ms in the standard
  1080p60 timing) to about one refresh period plus one vblank, and can be well
  below one period. It can still be above two periods if the previous commit
  is pending on the FIFO (§1 step 6). Earlier text: not much below one period.
- **observed 2026-12-31**, another tool and kernel (the harness on 6.12.47, not
  m2scene on 6.6): the uncomposed control of the
  [reTerminal page](observed/presented-compose-reterminal-2026-12-31.md) has a
  median `commit_to_flip_us` of 15135 µs, under the 16666 µs period.
- **inferred** (corrected 2026-12-31): the figure ends at the start of scanout
  of the first frame that carries the new content, not at its end as the
  earlier text said. It is still not the time to light on the panel: that
  needs a camera or photodiode, as `docs/trace-format.md` already says.

## 5. Not read yet

- DRM core: the send path and the helper's sign were read on 2026-12-31 (§3;
  the event's fields and clock are in
  [`drm-flip-event-timestamp-source.md`](drm-flip-event-timestamp-source.md)).
  The vblank count is covered by the
  [new page](presented-frame-flip-time-source.md) §4.
- `vc4_hvs_atomic_begin` was read only for `current_hvs_channel`; interplay
  with `vc4_crtc->current_dlist` when two commits queue before a frame start
  is not worked through.
- When `LACT` never matches, the event waits in this reading; core timeouts
  (`drm_atomic_helper_wait_for_flip_done`) were not checked.
- Firmware KMS (`vc4->firmware_kms`) skips the muxing code in `vc4_kms.c`;
  which boards use it is not read. Dual-display and interlaced behaviour too.
