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

Tags: **read from source** (file, function) or **inferred**.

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

- **read from source** (`vc4_crtc_get_scanout_position` comments): the HVS
  starts refilling its FIFO from the top of the new frame when it gets the
  pixelvalve VSTART restart signal, i.e. the HVS fetches a new dlist at
  frame start, not mid-frame.
- **inferred**: a commit whose dlist write lands during active scanout of
  frame N becomes the active dlist (`LACT` == new) at the next frame start,
  frame N+1. The first `PV_INT_VFP_START` at which step 5 matches is then
  the one at the end of the active area of frame N+1. The event is sent
  about one active-area duration after the new content began to scan out, not
  at its start. A commit that lands in vblank before VSTART can be sent at
  the end of the next active area as well; this page does not show which
  case a given frame falls in.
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
- **inferred, DRM core not read**: the core helper subtracts
  `vpos * line duration` from that time. With `vpos` negative this moves the
  timestamp later by about the vblank length: the reported vblank time is the
  estimated start of the next active scanout, not the interrupt time. It
  would then be later than the interrupt by `(vtotal - vdisplay)` lines.
  `drm_crtc_send_vblank_event` takes the stored vblank time, not a new clock
  read. Both are from knowledge of core, not read here.
- **inferred**: the timestamp is therefore neither the raw interrupt time nor
  the instant the new dlist started to scan out; it is an estimate of the
  boundary after the vblank that follows the active area in which the match
  was found, with the interrupt latency removed by using `t_vblank` as base.
- Clock: whether it is `CLOCK_MONOTONIC` depends on the core flag
  `DRM_CAP_TIMESTAMP_MONOTONIC` and on `drm_vblank`; not read. m2scene asks
  for monotonic (`docs/trace-format.md` §3).

## 4. Bound on commit-to-latched (inferred)

- `commit t` (return of a non-blocking commit) is taken before the dlist is
  guaranteed to be installed, because the tail runs in a work item
  (`vc4_atomic_commit_tail`); the part before the tail is not read here.
- Lower bound for `latched tev - commit t` on vc4: the time to the first
  frame start after install, plus one active-area duration plus the vblank
  length (§2, §3). It cannot be much below one refresh period for frames
  committed at random phase, and it can be above two if the previous commit
  is still pending on the FIFO (§1 step 6).
- The figure measures the time to the end of the first frame that carries the
  new content, not the time to the first light of new content. A latch-to-
  light figure needs a camera or photodiode, as `docs/trace-format.md`
  already says.

## 5. Not read yet

- DRM core: `drm_crtc_send_vblank_event`, `drm_crtc_handle_vblank`,
  `drm_vblank_count_and_time`, the vblank helper sign convention (§3).
- `vc4_hvs_atomic_begin` was read only for `current_hvs_channel`; interplay
  with `vc4_crtc->current_dlist` when two commits queue before a frame start
  is not worked through.
- When `LACT` never matches, the event waits in this reading; core timeouts
  (`drm_atomic_helper_wait_for_flip_done`) were not checked.
- Firmware KMS (`vc4->firmware_kms`) skips the muxing code in `vc4_kms.c`;
  which boards use it is not read. Dual-display and interlaced behaviour too.
