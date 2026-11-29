# What happens to a plane's buffer when its producer is SIGKILLed

**Nothing here is observed on a board.** This is a desk note for WP0 scenario (c), `producer-crash` (SoW §7 "stale producers", §7 "deterministic fallback policy on producer failure"). It is tagged as in [platform-capabilities.md](platform-capabilities.md):

- **read from source**: the repository's own code, read on 2026-11-29 at the commit this page was written on. File and function are given.
- **inferred**: a conclusion drawn from source, or kernel behaviour recalled from upstream and **not re-read in this run**.
- **not measured**: not run on any board or on vkms.

**Limit of this note, stated first:** the upstream kernel sources could not be fetched in this run (a direct download was refused and the web reader returned HTTP 429, 2026-11-29). So every kernel statement below names the upstream path and function that has to be checked, but is tagged **inferred**, not read from source. Nobody should cite section 1 as read from source until someone has opened those functions at the board's kernel (6.6.157-7.8.0 on the Verdin iMX95, see platform-capabilities.md; the Raspberry Pi 5 kernel is not recorded here). The harness and engine sections (2 and 3) were read in this repository.

## Summary

1. The producer never owns the framebuffer. The harness (the DRM master) turns the producer's DMA-BUF into a GEM handle and a KMS framebuffer in its own DRM file, then closes the handle. The framebuffer keeps the memory alive. SIGKILL closes only the producer's fds. So the last buffer keeps scanning out with its last pixels (inferred, not measured).
2. Neither the harness nor the engine notices the death by itself. The harness learns it only when its next request to that producer fails; the engine has no notion of a dead producer and no timer for one.
3. The engine's behaviour is the one pinned by host tests: the last frame stays on screen; a buffer left `Writable` is refused; a buffer on screen cannot be unregistered. There is no automatic fallback to the GPU or to a different layer. A different frame is only presented if the application asks for it.
4. One harness hazard: when a later frame latches and the engine reports `Released` for the dead producer's buffer, `Session::drain` passes the release to the dead producer, the request fails and `drain` returns an error (section 2). Scenario (c) has to take that into account.

## 1. Kernel side (Linux DRM, 6.6 to 6.12), inferred

Upstream paths, to be read at the board's kernel. All rows: **inferred**, **not measured**.

| Question | Expected behaviour | Where to check |
| --- | --- | --- |
| What does the producer hold? | A DRM fd (`/dev/dri/cardN`, opened without master), a GEM handle per dumb buffer, the PRIME DMA-BUF fd it exported, an mmap of the dumb buffer (`producer.rs::Producer::alloc`). | `drivers/gpu/drm/drm_prime.c::drm_gem_prime_handle_to_fd` (the export; the DMA-BUF holds a reference on the GEM object), `drivers/gpu/drm/drm_gem.c::drm_gem_dumb_map_offset` |
| What does the harness hold after import? | `DrmBackend::import_dmabuf` calls `prime_fd_to_buffer` (PRIME_FD_TO_HANDLE), `add_planar_framebuffer` (ADDFB2) and then `close_buffer` (GEM_CLOSE) on the handle. What remains is the framebuffer. | `drm_prime.c::drm_gem_prime_fd_to_handle` (on the same device the import returns the original GEM object, with a reference), `drivers/gpu/drm/drm_framebuffer.c::drm_mode_addfb2` and `drm_internal_framebuffer_create` (the helper framebuffer takes a GEM reference per plane: `drivers/gpu/drm/drm_gem_framebuffer_helper.c::drm_gem_fb_init_with_funcs`) |
| What does SIGKILL do to those? | The kernel closes the process's fds. Closing the DRM fd runs `drm_release` → `drm_file_free` → `drm_gem_release` / `drm_gem_object_release_handle` (handles dropped), `drm_prime_destroy_file_private`. Closing the DMA-BUF fd runs `drm_gem_dmabuf_release` when the last file reference goes. The mmap is torn down with the address space. Each step drops a reference; none of them touches the harness's framebuffer. | `drivers/gpu/drm/drm_file.c::drm_release`, `drm_file_free`; `drm_gem.c::drm_gem_release`, `drm_gem_object_release_handle`; `drm_prime.c::drm_gem_dmabuf_release` |
| Does the memory survive? | Yes while the framebuffer exists: the framebuffer holds a GEM reference, the GEM object holds the backing pages. The memory is freed by the last `drm_gem_object_put`, which is the framebuffer's. | `drm_framebuffer.c::drm_framebuffer_free`, `drm_gem_framebuffer_helper.c::drm_gem_fb_destroy` |
| Does the plane keep scanning out? | Yes. The plane state holds a reference on the framebuffer (`drm_atomic_set_fb_for_plane`), and the hardware keeps reading the pages. Nothing in the producer's exit programs the plane. | `drivers/gpu/drm/drm_atomic.c::drm_atomic_set_fb_for_plane`; scanout is the driver's `atomic_update`, not run on exit |
| What is shown? | The last bytes in the buffer. A process killed mid-write leaves a torn buffer, but the harness protocol only lets a producer write a buffer that was released (`producer.rs::Producer::released`, `draw`), so a buffer on screen is not being written. The producer's own checks do not stop a rogue producer. | `producer.rs` (read from source) |
| What does `DRM_IOCTL_MODE_RMFB` do? | Removes the framebuffer from the file. If a plane still shows it, the legacy path disables that plane (`drm_framebuffer_remove`): the layer goes black or transparent, which is exactly what the harness must not do while the buffer is shown. The harness's own `remove_buffer` calls `destroy_framebuffer` (RMFB); the engine refuses to unregister a buffer that is submitted or scanning, which is the guard. | `drm_framebuffer.c::drm_mode_rmfb`, `drm_framebuffer_remove`; `crates/composition-drm/src/lib.rs::remove_buffer` (read from source) |
| What does closing the harness's DRM fd do? | `drm_release` → `drm_fb_release` removes the file's framebuffers, which disables the planes that show them (`drm_framebuffer_remove`), and master is dropped. This is the harness being killed, scenario A3 in `board-scenarios.md`, not the producer. | `drm_file.c::drm_release`, `drm_framebuffer.c::drm_fb_release` |
| Does anything notify userspace of the death? | Not the DRM core. The harness sees it as the end of the SEQPACKET socket (peer closed: `recv` returns 0 bytes, `send` fails with EPIPE; Rust ignores SIGPIPE) or as `wait`/SIGCHLD of its child. | `producer.rs` (read from source) |

Open, kernel side, **not measured**: whether the board's driver keeps a plane running when the last GEM handle of an imported buffer disappears (for vc4, `drivers/gpu/drm/vc4/vc4_plane.c`; for i.MX95, `drivers/gpu/drm/imx/dpu95/`; neither read for this note), whether a driver with its own GEM release hook (CMA heap, shmem, the vendor allocator) frees early, and the exact RMFB wording at 6.6 and at 6.12 (the kernel changed the RMFB/closefb code between the two; this note does not claim the same text for both).

## 2. Harness side, read from source

Files: `tools/drm-harness/src/producer.rs`, `tools/drm-harness/src/session.rs`.

- **Who owns what** (`producer.rs`, module docs and `Producer`): with `--producers external` the harness spawns one `drm-harness producer` child per layer (`Producers::process`), with a `SOCK_SEQPACKET` socketpair as the child's stdin. The child opens the device without becoming master (`run_producer`, `release_master_lock`), allocates dumb buffers (`Producer::alloc`: `create_dumb_buffer`, draw, `buffer_to_prime_fd`) and sends the DMA-BUF fd. The producer keeps the dumb buffer and GEM handle (`Owned.dumb`) until `Quit`. The harness only imports (`Session::dumb`, `DrmBackend::import_dmabuf`), so the framebuffer is in the harness's DRM file; the producer's file has no framebuffer.
- **Lending** (`producers.lent`, `Owned.lent`): a buffer sent is lent; the producer refuses to draw into it until `Released` arrives, which `Session::drain` sends when the engine reports `DisplayEvent::Released`. `Producers::draw` hands back a buffer that was drawn but never shown before redrawing.
- **How the harness learns of a death.** It does not watch for it. There is no `waitpid` in the loop, no `poll` on the socket and no pidfd. The child end of the socket closes at the kill, but the harness only looks when it asks (`Producers::ask`). Then:
  - `send` to the dead peer fails: `producer N: send: ...` (EPIPE);
  - `recv` returns `Ok(None)`: `producer N: exited`;
  - a producer that hangs instead of dying gives `producer N: receive: ...` after `REPLY_TIMEOUT` (10 s).
  All three come back as `Err(String)` through `Producers::alloc`, `draw`, `released`, `checksum`.
- **Where the error surfaces:**
  - `Session::redraw` (`begin_write`, then the producer draws, then `finish_write`): the error returns after `begin_write`, so the buffer stays `Writable` and the engine will not show it (`redraw`'s doc comment says so; engine test `unfinished_buffer_is_not_shown`).
  - `Session::drain`: for each `DisplayEvent::Released` of a producer-owned buffer it calls `producers.released(buffer)?`. With a dead producer that returns `Err`, **and the events after it in the same drain are not collected**. This is a harness property of the commit this note was written on, and a scenario that kills a producer and then presents a replacement frame must expect it (the buffer is released when the new frame latches). `Session::nv12` and `Session::dumb` are not involved: they run once at start.
  - `Producers::finish` (at the end or on `Drop`): sends `Quit` (ignored on error), `recv` gives no `Bye`, so it counts a problem (`record.bye = ...`), then `child.wait()` reports a signal status (`status` not success), another problem. A killed producer therefore makes `producer_exit` show `status=signal: 9 (SIGKILL)` and `producers problems >= 2`, and the global `PROBLEMS` counter rises. Any scenario that kills on purpose has to say that these problems are the expected ones.
- **What the harness does not do:** no restart. `Producers::process` starts a producer on first use of a layer and never again: the `processes` entry of a killed child stays, `process(layer)` finds it and returns it, so a later `alloc` for that layer asks the dead process. A restart in scenario (c) needs the new module to remove the dead entry, or to start a new `Producers` (inferred from the code; `producer.rs` has no `restart` or `remove` function). The buffer ids of the dead producer stay in `owner`.
- **Buffers of the dead producer** stay registered in the engine and in `DrmBackend` until the application unregisters them. Unregistering is refused while the buffer is submitted or scanning (`presentation.rs::unregister`, `PresentError::BufferInUse`).

## 3. Engine side, read from source

Files: `crates/composition-core/src/presentation.rs`, `engine.rs`, `readiness.rs`, `planner.rs`; coverage list in [sow-6-7-coverage.md](sow-6-7-coverage.md) rows 7.5 and 7.8.

- **No producer liveness in the engine.** The engine sees buffers and states (`BufferState`: Writable, Ready, Submitted, Scanning). It has no producer object, no heartbeat and no age of content. The only timers are `set_latch_timeout` (a missing VSYNC; `DisplayEvent::LatchTimeout`) and `set_readiness_timeout` (a `ReadyToken` that never signals, `ReadinessState::TimedOut`). Neither fires for a producer that simply stops: a buffer that is `Scanning` is correct by the engine's definition.
- **The last good buffer is kept.** Without a new `present`, nothing changes: further vsyncs produce no events and release nothing. Pinned by `crates/composition-fake/tests/engine.rs::producer_stopping_leaves_the_last_frame_on_screen` and `trace_counts.rs::stop_keeps_the_last_frames_held_and_releases_nothing_more` (the coverage file row 7.8 lists both).
- **A buffer the producer left half-way is not shown.** If the kill came between `begin_write` and `finish_write`, the buffer is `Writable`, and `present` returns `Error::Present(PresentError::BufferNotReady)` with no commit (`engine.rs::unfinished_buffer_is_not_shown`). The whole frame is refused, not degraded: the planner has no per-layer fallback for a not-ready buffer.
- **A failed token drops one submission, keeps the old frame.** For asynchronous producers (`finish_write_pending`), `readiness_failed` or the readiness timeout makes the buffer `Ready (failed)`, drops the submission and leaves the previous frame on screen (`fake/readiness.rs::readiness_failed_on_a_waiting_backend_drops_the_submission`, `readiness_token_that_never_signals_keeps_the_old_frame`). The harness does not use readiness tokens in `external` mode (not checked in detail), so this does not apply to scenario (c) as built.
- **The application decides the fallback.** The planner (`planner.rs`) maps a frame completely onto planes or refuses it; it does not substitute one layer for another. What a dead layer shows instead is therefore the application's choice:
  1. do nothing: the last good buffer stays;
  2. present a frame without the layer (the other layers keep their buffers; `fake/engine.rs::producer_stopping_leaves_the_last_frame_on_screen` does exactly this with the application layer dropped and the safety layer kept; the dead layer's buffer is released once the new frame latches);
  3. present the layer with a different buffer the application owns (a placeholder drawn locally);
  4. refuse (a priority layer that cannot be placed rejects the whole frame, `fake/planner.rs::a_frame_with_an_unplaceable_priority_layer_is_rejected_whole`).
  There is no automatic GPU fallback in the core: the engine returns a plan or an error, and any GPU composition is the application's, outside this repository's engine.
- **Release of the dead producer's buffer** is the engine's normal event (`DisplayEvent::Released`) once a frame that does not use the buffer has latched. It does not depend on the producer. The harness's reaction to it is the hazard in section 2.
- **Sequence tests exist.** `crates/composition-fake/tests/sow7_stale_producer.rs` (read by test name only, bodies not re-read here) follows whole sequences: `stale_begin_write_without_finish_cannot_be_presented`, `stale_unwritten_buffer_blocks_only_itself`, `stale_producer_that_stops_leaves_the_last_frame_with_no_events`, `stale_buffer_id_after_unregister_is_refused_everywhere`. The "planned" note for it in [sow-6-7-coverage.md](sow-6-7-coverage.md) row 7.5 (d) predates the file. The coverage file also says the "deterministic" fallback policy on producer failure is stated only by tests, in no document.

## 4. What scenario (c) `producer-crash` should expect

All expectations are **inferred** from sections 1 to 3; none is measured.

1. **Before the kill:** the producer's buffer is scanned out on its plane (records `supplied`, `plan`, a `Presented` event).
2. **Right after SIGKILL (no new frame):** the picture does not change; the plane still shows the last pixels; the engine reports no event; `commit_count` does not change. If the picture changes at once (plane goes dark or the framebuffer disappears), that is a **finding**: the driver or the harness released the framebuffer, contrary to section 1.
3. **Next request to that producer** (`redraw`, `released`, `checksum`): fails with `producer N: exited` or `send: ... Broken pipe`. The harness should print the death as a record rather than abort.
4. **Redraw attempt after the kill:** `begin_write` succeeds only if the buffer is idle; a buffer that was shown is refused by the engine (`BufferInUse` or `begin_write` on a scanning buffer) before the producer is asked; an idle buffer becomes `Writable` and stays so.
5. **Fallback frame** (application's choice, one of the three in section 3): present the other layers without the dead one, or with a locally owned buffer. Expect the dead producer's buffer in a `Released` event after the new frame latches, and note that the harness's `drain` passes this to the dead producer and fails (section 2) unless the scenario module handles it.
6. **No unsafe release:** no `Released` for a buffer while it is `Scanning` or `Submitted` and no unregister of such a buffer. The engine guarantees this (`presentation.rs::unregister`).
7. **Restart:** a new producer process for the layer allocates new buffer ids (ids keep counting, `Session::new_id`), the engine registers them and the frame returns to the normal plan. With the current `Producers` a dead entry blocks this (section 2), so a restart needs a new `Producers` or code that drops the entry.
8. **At the end:** `producer_exit` for the killed child shows a signal status and `producers problems` at least 2. These are expected for the killed one and must not be counted as a failure of the scenario; any `refused` count or problem from the other producers is.
9. **Picture:** the KVM or camera shot after step 2 should look like the one before the kill (same layout, last content). That is the check for "stale buffer stays".

## What stays open

- Everything in section 1 is **not measured** and not read at the board kernel: the first board run should record whether the plane keeps its picture after the kill, on vc4 (Raspberry Pi 5) and on `imx95-dpu`, and with which kernel.
- A producer that dies while holding a buffer **on screen and the last reference** (for example the harness also closed its handle, which it does): the memory is kept by the framebuffer; a driver or allocator that frees memory on handle close instead is **not measured**.
- No liveness for producers in the engine or the harness (no heartbeat, no age, no pidfd). SoW §7 asks for a deterministic fallback policy on producer failure; this repository states it only through tests (`sow-6-7-coverage.md` row 7.8).
- No restart support in `Producers` (section 2).
- No SoC-enforced protection: killing a producer says nothing about a hostile or crashing owner of the display controller, and nothing here is a safety claim (SoW §7 and §11; `sow-6-7-coverage.md` row 7.S).
- This note does not cover the harness itself being killed (A3 in [board-scenarios.md](board-scenarios.md)) nor lease loss (`revoke`).
