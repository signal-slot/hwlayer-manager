# What commit-to-latched contains: the DRM nonblocking commit path, from source

Status: source read, written 2026-11-29. **No hardware result is claimed and nothing was
measured.** This page says nothing about M1, M2 or M3. It supports the board-side figures of
SoW §10 (`docs/open-issues.md` X-04), which sit outside the milestones.

## Tags and pins

- **read from source**: Linux tag `v6.18`, files `drivers/gpu/drm/drm_atomic_helper.c`,
  `drm_atomic_uapi.c` and `drm_atomic.c`, from a local copy of that tree (read 2026-11-29).
  Line numbers are for those files.
- **read from source**: `drivers/gpu/drm/drm_vblank.c` at `v6.18`, fetched from
  `https://git.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git/plain/drivers/gpu/drm/drm_vblank.c?h=v6.18`
  (tag `v6.18`), read 2026-11-29. The line numbers below are from that copy. They were first
  taken from the Raspberry Pi tree at `6.12.119` and then re-checked against `v6.18` by
  searching for each function; the code is the same and every line is one higher.
- **read from source**: `crates/composition-drm/examples/m2scene.rs`,
  `crates/composition-drm/src/lib.rs` and `crates/composition-core/src/engine.rs` at the commit
  this page was written on (`d0eab38`).
- **inferred**: a conclusion of this page. A line without a tag is inferred.
- The page-flip event timestamp itself (which clock, how it is taken per driver) is left to
  `docs/drm-flip-event-timestamp-source.md`, a separate page that was not in the tree when
  this one was written. Only the points needed to read the figure are repeated here.
- Related: [`drm-nonblock-commit-source.md`](drm-nonblock-commit-source.md) (the -EBUSY rules),
  [`trace-format.md`](trace-format.md) (the `CETRACE` lines).

## 1. From the ioctl to the page-flip event

All of it for a driver that uses the generic helpers (`drm_atomic_helper_commit` as
`atomic_commit`, default `commit_tail`). A driver can replace either hook; that is not read
here.

1. **Ioctl, event allocation.** **read from source**: `drm_mode_atomic_ioctl()`
   (`drm_atomic_uapi.c:1384`) parses the properties into a state, then calls
   `prepare_signaling()` (line 1529). With `DRM_MODE_PAGE_FLIP_EVENT`, that allocates one
   `drm_pending_vblank_event` per CRTC in the state and stores it in `crtc_state->event`
   (lines 1218 to 1226), reserving space in the file's event queue (line 1234).
2. **Atomic check.** **read from source**: line 1540 calls `drm_atomic_nonblocking_commit()`
   when `DRM_MODE_ATOMIC_NONBLOCK` is set. It runs `drm_atomic_check_only()` first
   (`drm_atomic.c:1451`; the driver's `atomic_check` at line 1502), then returns
   `funcs->atomic_commit(dev, state, true)` (line 1606). The check runs in the caller's
   context, before the ioctl returns.
3. **Setup and fence collection.** **read from source**: `drm_atomic_helper_commit()`
   (`drm_atomic_helper.c:2166`) calls `drm_atomic_helper_setup_commit()` (line 2183), which
   can refuse with -EBUSY (see the note linked above), then
   `drm_atomic_helper_prepare_planes()` (line 2189). That calls each plane's `prepare_fb`, or
   `drm_gem_plane_helper_prepare_fb()` by default (lines 2759 to 2771). This is where the
   fences of the framebuffers are put into the plane state; the code of that function is
   not read here.
4. **No fence wait yet.** **read from source**: `drm_atomic_helper_wait_for_fences(..., true)`
   is called only `if (!nonblock)` (lines 2193 to 2194). A nonblocking commit does not wait
   for fences in the ioctl.
5. **State swap and queueing.** **read from source**: `drm_atomic_helper_swap_state()`
   (line 2205) makes the new state current; the "point of no return" comment is at line 2199.
   Then `queue_work(system_unbound_wq, &state->commit_work)` for a nonblocking commit (lines
   2230 to 2231). A blocking commit calls `commit_tail()` directly in the caller (line 2233).
   The ioctl returns 0 at line 2235, after the work is queued and without waiting for it.
6. **Commit worker.** **read from source**: `commit_work()` (line 2008) runs `commit_tail()`
   (line 1955) on an unbound workqueue. In order:
   - `drm_atomic_helper_wait_for_fences(dev, state, false)` (line 1979): `dma_fence_wait()`
     on each plane's fence, uninterruptible (lines 1767 to 1784). With fences, this is where a
     nonblocking commit waits for the producer;
   - `drm_atomic_helper_wait_for_dependencies()` (line 1981): waits until earlier commits on
     the same CRTC, connector and plane are programmed and have sent their event;
   - the driver's `atomic_commit_tail`, or `drm_atomic_helper_commit_tail()` (lines 1992 to
     1995). The default (lines 1904 to 1921) is `commit_modeset_disables`, `commit_planes`,
     `commit_modeset_enables`, `fake_vblank`, `commit_hw_done`, `wait_for_vblanks`,
     `cleanup_planes`.
7. **Hardware programming.** **read from source**: `drm_atomic_helper_commit_planes()`
   (line 2894) calls the plane and CRTC `atomic_update` and flush hooks. What those write
   (shadowed registers, a go bit, direct scanout registers) is driver code, not read here.
8. **`hw_done`.** **read from source**: `drm_atomic_helper_commit_hw_done()` (line 2651)
   completes `commit->hw_done` (line 2675). It states that the driver has finished writing
   registers, not that the hardware has taken them. It also warns if the event was not
   consumed by then (line 2674). A driver that arms the event inside its `atomic_flush`
   (`drm_crtc_arm_vblank_event()`) has consumed it by this point; one that sends from the
   interrupt handler has not, and the `WARN_ON` means such a driver takes the event out of
   the state itself (**inferred**: the helper expects `crtc_state->event` to be NULL here, so
   the driver must have moved it to its own pending pointer).
9. **Waiting for vblank in the worker.** **read from source**: the default tail calls
   `drm_atomic_helper_wait_for_vblanks()` (line 1918; function at 1806), so the worker itself
   waits for one vblank on each CRTC with an active update, before the buffers of the old
   state are cleaned up. This wait affects when the old framebuffers are released and when
   `cleanup_done` completes; it is not what delivers the event to the file.
10. **The event.** **read from source**: two ways in `drm_vblank.c` (`v6.18`):
    - `drm_crtc_arm_vblank_event()` (line 1099) sets `e->sequence` to the accurate vblank
      count `+ 1` and puts the event on `dev->vblank_event_list` (lines 1108 to 1109). On a
      later vblank interrupt, `drm_handle_vblank()` (line 1918) updates the count (line 1945),
      wakes waiters (line 1949) and, through `drm_handle_vblank_events()` (line 1876), sends
      every listed event on that pipe whose sequence has passed (lines 1888 to 1899), with the
      `now` and `seq` of `drm_vblank_count_and_time()` (line 1886);
    - `drm_crtc_send_vblank_event()` (line 1124) sends at once: with a vblank-capable device
      it uses `drm_vblank_count_and_time()` (line 1133), otherwise `seq = 0` and
      `ktime_get()` (lines 1135 to 1137). Drivers call it from their own interrupt handler.
      `drm_atomic_helper_fake_vblank()` (`drm_atomic_helper.c:2613`) calls it from the worker
      only for CRTCs with `no_vblank` (line 2622).
11. **What is in the event.** **read from source**: `send_vblank_event()` (line 1025) writes
    `sequence` and `tv_sec`/`tv_usec` from `now` for `DRM_EVENT_FLIP_COMPLETE` (lines 1034 to
    1042), a monotonic timestamp (comment at lines 1036 to 1039), then
    `drm_send_event_timestamp_locked()` (line 1058), which queues it for the file descriptor
    and wakes a `poll()`. The timestamp is the vblank time held by the vblank code, not the
    time of the send. **inferred**: so the event time can be earlier than the moment the
    reader is woken; the gap depends on interrupt latency, the driver and scheduling.
12. **Cleanup.** **read from source**: `drm_atomic_helper_commit_cleanup_done()` (line 2696)
    completes `cleanup_done` after `commit_tail()` (line 2003). Nothing a userspace reader
    sees as the flip event depends on it.

**inferred**: the delay the event adds after the flip depends on which of the two ways the
driver uses. Which one each board's driver uses is for the driver notes
(`docs/vc4-flip-event-timing-source.md`, `docs/stm32mp257-ltdc-flip-event-timing-source.md`
when they exist), not for this page.

## 2. What bounds the time between ioctl and event

- **inferred**: **lower bound.** An event comes from a vblank (case `drm_handle_vblank()`) or
  from a driver interrupt tied to the flip. The new state is programmed in the worker, after
  the ioctl has already returned, and takes effect at a vblank (or a driver-specific point).
  So the time from the ioctl return to the event is at least the time to the next vblank at
  which the hardware takes the new state. For a 60 Hz mode (inferred) that is anything from near 0 to
  one refresh period (about 16.7 ms, inferred), depending on where in the frame the commit arrives and
  how long the worker takes; with the fence and dependency waits above it can be further out.
- **inferred**: the usual consequence is that the figure sits between roughly zero and one
  to two refresh periods when nothing waits, and the part that is the driver's own work
  (worker wake-up, check, register writes) is a fraction of a millisecond hidden inside it.
  **Not measured**; this is a prediction from the structure, not a figure.
- **inferred**: a driver whose hardware latches a shadow register only at the next vblank
  (the usual case) gives an event for the vblank after the write; a driver that flips
  immediately and arms the event for the next vblank can be one period longer or shorter
  depending on the race described in the `drm_crtc_arm_vblank_event()` comment
  (`drm_vblank.c:1072` to `1094`).

## 3. Where m2scene takes its timestamps

**read from source**: `crates/composition-drm/examples/m2scene.rs`.

- **Clock.** `Clock::now()` (lines 318 to 320) is `Instant::now()` at start plus elapsed, in
  nanoseconds, shifted to `CLOCK_MONOTONIC` through the `Debug` form of `Instant` (lines
  286 to 300, `Clock` struct below it); the header says `clock=monotonic_ns`. If that form is not
  recognised the clock is `rel_ns` and a separate `vbl_ns` replaces `tev` (lines 396 to 403).
- **Per frame** (lines 874 to 905): `clock.now()`, `engine.validate()`, `clock.now()` again,
  `engine.commit()`, then `take_latches` and `flush`, then `wait_latch()` before the next
  frame.
- **`commit` line.** `Engine::commit()` (`engine.rs:411`) calls `commit_untraced()`, which
  includes the backend's atomic ioctl, and only then calls `trace.record()` for the `Commit`
  event (lines 414 to 418). `Sink::record()` reads `clock.now()` as `t` (line 494 of
  `m2scene.rs`). So `commit t` is the time **after the ioctl returned**; `dur` (measured from
  the clock reading just before `engine.commit()` to this one) is the ioctl plus the
  engine's bookkeeping. **read from source**.
- **ioctl flags.** `DrmBackend::commit()` (`crates/composition-drm/src/lib.rs:1342`) uses
  `NONBLOCK | PAGE_FLIP_EVENT` (lines 1362 to 1366) only when no modeset is needed; the
  first commit of an output uses `ALLOW_MODESET | PAGE_FLIP_EVENT` without `NONBLOCK`. **read
  from source.** **inferred**: for that first frame the ioctl runs the whole `commit_tail()`
  in the caller (step 5), so it includes the modeset and the wait for vblank, the flip event
  can already be queued when the ioctl returns, and its `tev` can be **earlier** than
  `commit t`, giving a negative or tiny commit-to-latched for frame 0. Whether a given board
  does this is not shown by the source; the first frame is better left out of any median.
- **`latched` line.** The backend's `latched` is made when `poll_event()` reads the
  `PageFlip` event with `receive_events()` (`lib.rs:1018` to `1058`) and the engine turns it
  into a `Latched` trace entry (`engine.rs:625` to `634`). The sink reads `clock.now()` as `t`
  (`m2scene.rs:494`), so `latched t` is **when m2scene processed the event**, which is
  at or after the kernel's timestamp. The kernel's own time is `tev`, taken from
  `flip.duration` (`lib.rs:1049`) and written at `m2scene.rs:396` to `403`. `docs/trace-format.md`
  (line 149) tells a tool to prefer `tev` over `t` for `latched`. **read from source.**
- **Which time is compared.** `docs/trace-format.md` (line 374) defines submit-to-latch as the
  `commit t` to `latched tev` of the same `sub`. **read from source.**
- **Wait loop.** `wait_latch()` (`m2scene.rs:712` to `762`) calls `poll_event()`, and between
  rounds `wait_for_events()` (`lib.rs:826`), which polls the device descriptor; the deadline
  is `LATCH_WAIT` = 1 s (line 105) and a miss is counted in `timeouts`. **read from source.**
- **Only one frame in flight.** The loop waits for each frame's event before the next
  `validate`, so no commit is ever issued while another is pending on the same CRTC: the
  -EBUSY and `wait_for_dependencies()` stalls of step 6 do not occur between frames in this
  scene. **inferred** from the loop structure.

## 4. What the commit-to-latched figure includes and leaves out

For `commit t` (return of the ioctl) to `latched tev` (kernel event time), **inferred** from
sections 1 to 3:

Includes:
- the wait from the ioctl return to the vblank that takes the new state, which in this
  one-in-flight loop is the dominant term and is **bounded below by the time to that vblank**,
  so it is not the driver's own overhead;
- worker wake-up on `system_unbound_wq` (step 5 to 6), the plane fence waits if a fence is
  attached (m2scene attaches none: **read from source**, `m2scene.rs` contains no
  `set_acquire_fence` or `IN_FENCE_FD`; a driver or buffer may still carry an implicit
  fence, not read here), `wait_for_dependencies`, and the
  register writes of the driver (steps 6 to 8), unless they finish before the ioctl returns;
- for drivers that arm the event, any extra period from the arm race.

Leaves out:
- `validate` and the check ioctl (`TEST_ONLY`), and the kernel's own atomic check in the
  commit ioctl before it returns (steps 1 to 5), which come before `commit t`;
- the time from the event to m2scene reading it (`latched t` minus `tev`), which is the
  reader's scheduling and is not in the figure when `tev` is used;
- the time from vblank to light on the panel (scanout, panel response): only a camera or
  photodiode sees that;
- the time before `engine.commit()`: m2scene's static scene has no "buffer ready" event
  (`docs/trace-format.md`, line 374).

**inferred** consequence for reading a figure: if all three runs of a board give commit-to-
latched near one refresh period, the board is showing the vblank wait and not a driver
cost. A figure near zero, or below zero, shows that the ioctl returned after the event (the
blocking first frame, or a very late return). To separate the driver's own work, the
`dur` of the `commit` line (ioctl time) is the nearest figure the trace has, and it covers
the check, setup and queueing only, not the worker.

## Open

- Nothing in the generic code is left open. The comment range cited at `1072` to `1094` was
  matched by its first and last sentences ("A possible sequence", "The only way to make this
  work"), not read line by line twice.
- The drivers' `atomic_commit_tail` and `atomic_flush` (which way the event is sent) are for
  the driver pages.
- The flip-event timestamp clock and its accuracy: `docs/drm-flip-event-timestamp-source.md`.
- No board was run for this page; whether a board's figures follow section 2 is a question for
  the board sessions.

Dated: 2026-11-29. Tags: read from source (kernel files named above, m2scene and backend
code), inferred (sections 2 and 4 and any untagged line). This page says nothing about M1, M2
or M3.
