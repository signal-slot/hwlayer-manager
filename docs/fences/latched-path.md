# From a DRM page-flip event to the engine's Latched event

Commit read: `0a2340b`. Every `file:line` below refers to that commit.
`backend.rs`, `engine.rs`, `presentation.rs` and `readiness.rs` are in
`crates/composition-core/src`. `lib.rs` and `fence.rs` are in
`crates/composition-drm/src`.

This note closes the gap that `docs/fences/event-model.md` left: how
`lib.rs` turns a page-flip event into `BackendEvent::Latched`, and what the
engine does with it. Nothing was run. Nothing is claimed for M1 to M3. No
timing is given.

Tags on every statement:

- **read from source**: a statement about a file of this repository, cited as
  `file:line` at the commit above.
- **inferred**: reasoned from the above, not seen to happen.

Files read: SoW.md §7, docs/fences/event-model.md, `backend.rs`, `engine.rs`,
`presentation.rs`, `readiness.rs`, `lib.rs`, `fence.rs`. The `drm` crate and
the kernel were not read.

Line numbers that event-model.md gives for `fence.rs` (for example
`fence.rs:55`) belong to an older state of that file. At this commit the
sentence "Page-flip events stay the latch" is at `fence.rs:79`.

## 1. Where page-flip events are requested and read

| Step | Where | Tag |
| --- | --- | --- |
| Requested: every atomic commit carries `AtomicCommitFlags::PAGE_FLIP_EVENT`. The first commit of an output (a modeset) uses `ALLOW_MODESET \| PAGE_FLIP_EVENT` and blocks. Later commits use `NONBLOCK \| PAGE_FLIP_EVENT`. | `lib.rs:1362` to `lib.rs:1366`; passed to `atomic_commit` at `lib.rs:1367`, inside `DisplayBackend::commit` (`lib.rs:1342`) | read from source |
| The backend remembers the submission. After a successful commit it sets `output.pending = Some(submission)` and `pending_since`. | `lib.rs:1395` to `lib.rs:1400` | read from source |
| Read: `DrmBackend::read_events` polls the DRM fd with a zero timeout (`poll_device`, `lib.rs:982`) and, while the fd is readable, calls `self.card.receive_events()`. | `lib.rs:998`, `lib.rs:1018` | read from source |
| `read_events` is called from `DisplayBackend::poll_event`, and not when the device is lost. | `lib.rs:1426` to `lib.rs:1431` | read from source |
| `commit` does not wait for or read the event. | `lib.rs:1342` to `lib.rs:1402` contains no read | read from source for this function; that no other function reads the fd is inferred, not searched |
| The commit carries no per-commit user data. The event is matched to a submission by its CRTC only (section 2). | `lib.rs:1367` passes flags and request only; matching at `lib.rs:1037` | read from source |

## 2. The path, function by function

Read from source unless marked.

1. The engine asks the backend for events through
   `DisplayBackend::poll_event` (`backend.rs:91`, "Must not block"), in these
   places:
   - inside `Engine::commit_untraced` (`engine.rs:425`), after
     `self.backend.commit(...)` (`engine.rs:464`), in the loop at
     `engine.rs:477` to `engine.rs:504`;
   - in `Engine::poll_event` (`engine.rs:548`);
   - in `Engine::collect_backend_events` (`engine.rs:571`).
2. The DRM `poll_event` (`lib.rs:1426`) calls `read_events` (`lib.rs:998`),
   then pops one event from its own queue `self.events` (`lib.rs:1430`).
3. In `read_events` the events of one `receive_events` call are iterated
   (`lib.rs:1033`). Anything that is not `Event::PageFlip` is skipped
   (`lib.rs:1034` to `lib.rs:1036`). The output is found by `flip.crtc`
   (`lib.rs:1037`); an event for an unknown CRTC is skipped (`lib.rs:1038`).
   The submission is taken with `output.pending.take()` (`lib.rs:1040`); with
   nothing pending the event is skipped (`lib.rs:1041`).
4. The backend clears `pending_since` and `overdue` (`lib.rs:1043`,
   `lib.rs:1044`), builds a `LatchInfo` (`lib.rs:1045` to `lib.rs:1050`), keeps
   it as `last_latch` and in the 64-entry log (`lib.rs:1051` to `lib.rs:1055`),
   and pushes `BackendEvent::Latched { output, submission }` on `self.events`
   (`lib.rs:1056` to `lib.rs:1059`).
5. The core receives `BackendEvent::Latched` (`backend.rs:35`) in one of two
   ways:
   - during `commit_untraced`: a latch for the new submission itself is held
     back (`own_latch`, `engine.rs:482` to `engine.rs:485`) and applied after
     the submission is recorded (`engine.rs:515` to `engine.rs:517`); a latch
     for any other submission is applied at once through `Engine::latched`
     (`engine.rs:489` to `engine.rs:490`);
   - otherwise through `apply_backend_event` (`engine.rs:583`, arm at
     `engine.rs:585`).
6. `Engine::latched` (`engine.rs:598`) calls `Presentation::latched`
   (`presentation.rs:577`) and then traces the events it queued
   (`engine.rs:608`; `trace_events` is `engine.rs:619`, and `Presented`
   becomes `TraceEvent::Latched` at `engine.rs:631` to `engine.rs:632`).
7. `Presentation::latched` refuses a latch whose output has no slot, or whose
   pending submission is a different one, with `PresentError::UnexpectedLatch`
   (`presentation.rs:582` to `presentation.rs:590`). Otherwise it makes the
   pending submission the current one (`presentation.rs:595`), drops the
   pending readiness of the latched buffers (`presentation.rs:596` to
   `presentation.rs:606`) and emits `DisplayEvent::Presented { output,
   submission }` (`presentation.rs:607`). `Presented` is the engine's name for
   the latched event (event-model.md, row "latched / presented").
8. Inferred: a page-flip event becomes visible to a caller as `Presented`
   only after the DRM backend's `poll_event` ran, which the engine calls only
   inside `commit` or `Engine::poll_event`. A caller that calls neither does
   not see the latch.

## 3. The timestamp

- `DisplayEvent::Presented` carries only `output` and `submission`
  (`presentation.rs:67` to `presentation.rs:73`). The engine's event has no
  timestamp field. Read from source.
- The DRM backend does have one. `LatchInfo` holds `sequence` (the CRTC's
  vertical blank counter) and `timestamp`, documented as the time of the
  vertical blank on the kernel's DRM clock, "`CLOCK_MONOTONIC` on all current
  kernels" (`lib.rs:171` to `lib.rs:183`). They are filled from the `drm`
  crate event's `flip.frame` and `flip.duration` (`lib.rs:1048`,
  `lib.rs:1049`). Read from source. That the kernel stamps the event at the
  vertical blank is the doc comment's claim; the kernel was not read.
- The timestamp reaches a caller only through `DrmBackend::take_latches`
  (`lib.rs:899`) and `DrmBackend::last_latch` (`lib.rs:905`), not through the
  engine. Read from source.
- The engine's own time is a different thing. `Engine::advance_time` gives the
  core a tick count the client chooses (`engine.rs:177`; `set_time` at
  `presentation.rs:659`). It serves the latch timeout and the trace
  timestamps (`engine.rs:623` reads `self.presentation.now()`). The core has
  no clock of its own (`engine.rs:175`). Read from source.
- Inferred: the timestamp of a `Latched` trace entry is the last
  `advance_time` value, not the vertical blank time, so the two differ by
  however long the client left between calls.

## 4. When Released follows

Read from source unless marked.

- No backend reports a release: `BackendEvent` has `Latched` (`backend.rs:35`),
  `DeviceLost` and `CapabilitiesChanged` only.
- In `Presentation::latched`, `previous` is the submission that was current
  (`presentation.rs:595`). After `Presented` is emitted
  (`presentation.rs:607`) the core calls `release_unused(&old.buffers)`
  (`presentation.rs:608` to `presentation.rs:610`). That emits
  `DisplayEvent::Released { buffer }` for each buffer of the previous frame
  that no remaining submission uses (`release_unused` at
  `presentation.rs:731`, `in_use` at `presentation.rs:231`).
- So `Released` for a buffer follows the `Presented` of the submission that
  replaces it on screen, in the same call and after it, never before (see
  also event-model.md (a), row "released"). The first latch of an output has
  no previous frame and releases nothing (`presentation.rs:608`).
- A buffer that the new frame shows again is not released
  (`presentation.rs:733`). Inferred from `release_unused`.
- A submission replaced before its latch is reported `Dropped`, with
  `Released` for buffers nothing else uses, not `Presented`
  (`presentation.rs:560` to `presentation.rs:564`).

## 5. The readiness token, the in-fence and the order

- A backend that returns `true` from `waits_for_readiness` "must never let
  the hardware latch a commit before every token given for its buffers has
  signalled", and "the engine takes the latch as proof that the content was
  complete" (`backend.rs:102` to `backend.rs:105`; the method is
  `backend.rs:106`). The module doc of `readiness.rs` says the same
  (`readiness.rs:17` to `readiness.rs:19`). Read from source.
- That is all the engine relies on. `Presentation::latched` removes a
  still-pending readiness of the latched buffers without any other check
  (`presentation.rs:596` to `presentation.rs:606`). Read from source.
- The DRM backend meets the requirement through the kernel. `set_readiness`
  (`lib.rs:1408`) hands the token's fence to the fence table, and
  `attach_fences` (`lib.rs:1353`) puts it on the request as `IN_FENCE_FD` of
  the plane that shows the buffer. `fence.rs` says "the kernel holds the
  scanout of the new configuration until the fence signals" (`fence.rs:8` to
  `fence.rs:9`). Read from source.
- The backend does not read the fence. It reports `Latched` only from the
  page-flip event (`lib.rs:1034`), "Page-flip events stay the latch"
  (`fence.rs:79`). Read from source.
- The order, inferred from the points above: readiness signalled, then the
  kernel lets the flip happen, then the page-flip event is delivered, then
  `read_events` pushes `Latched`, then the engine emits `Presented`. The
  engine never sees the fence signal itself. So a buffer is latched only after
  its readiness is signalled if the kernel honours `IN_FENCE_FD`; that part
  rests on the kernel and is open point 1.
- `fence.rs:60` to `fence.rs:64` says that a fence nobody signals delays the
  page-flip event past `latch_timeout`, and that the backend "never reports
  `Latched` before the flip happened". Read from source. The drm latch
  timeout only logs `DrmFailure::LatchTimeout` once (`check_overdue`,
  `lib.rs:1067`) and changes no state. Read from source.
- A failed or timed-out token takes the other path. The backend must never
  report `Latched` for a submission that waits on it, and the engine reports
  that submission as `Dropped` (`backend.rs:148` is `readiness_failed`;
  `readiness.rs:20` to `readiness.rs:26`). Read from source.

## 6. Open points the source does not settle

1. Whether a page-flip event can arrive for a commit that still waits on
   `IN_FENCE_FD`. The backend's documentation says no (`fence.rs:60` to
   `fence.rs:64`), but that rests on the kernel, which this note did not
   read. See the kernel notes under docs/fences.
2. Matching is by CRTC and the single `output.pending` slot (`lib.rs:1037`,
   `lib.rs:1040`), not by event user data. If a commit replaced a pending one
   (`lib.rs:1397` overwrites `pending`) while the first flip event was still to
   come, that event would be taken as the latch of the newer submission.
   Whether this can happen depends on the kernel refusing a nonblocking commit
   while one is pending, and on the engine's replace path
   (`presentation.rs:560` to `presentation.rs:564`). Not settled; inferred
   only.
3. The timestamp never enters the engine's events (section 3). Whether
   `DisplayEvent::Presented` or the trace should carry it is a design
   question; nothing in the source decides it.
4. Which instant the `drm` crate's `flip.duration` stands for was not read;
   the crate is outside the repository.
5. A `PageFlip` event with no pending submission is dropped silently
   (`lib.rs:1040` to `lib.rs:1041`) and no `DrmFailure` is logged. Whether it
   should be logged is open.
6. The DRM backend does not read events inside `commit`, so a latch of the new
   frame is seen only by a later `poll_event`. Whether the DRM backend ever
   delivers a latch to the loop at `engine.rs:477` is not shown by the source.
