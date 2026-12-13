# Buffer and frame lifecycle: states and events as the code implements them

Status: source read, written 2026-11-29 from the tree at commit `c6160871`. **No hardware result is
claimed.** Nothing was run on a board and nothing was measured. This note assembles what is already
on `main` and links to it. It covers `SoW.md` §7 ("Buffer, synchronization, and failure semantics")
and the §11 risk "Presentation events are mistaken for buffer release". It creates no new evidence.

## Tags

- **observed** (for example 2026-11-28): only for a dated board observation already on `main`, the
  date on the same line. This note cites none, so no line here carries it.
- **read from source**: read in this repository at the commit above, in the file and line named.
  The line says what the code does, not what any kernel or board does.
- **inferred**: a conclusion drawn from those lines. A line without a tag is inferred.
- **not measured**: no measurement exists on `main` for it.

All paths are relative to the repository root.

## 1. Buffer states (composition-core)

- Read from source (`crates/composition-core/src/presentation.rs:53`, `enum BufferState`): four
  states, `Writable`, `Ready`, `Submitted`, `Scanning`.
- Read from source (`presentation.rs:3-36`): the module's own diagrams of the transitions:
  `Writable` to `Ready` on `finish_write`, `Ready` to `Submitted` on `submit`, `Submitted` to
  `Scanning` on latch, and back after the release.
- Read from source (`presentation.rs:280`, `begin_write`): refuses a buffer that is submitted or on
  screen (`PresentError::BufferInUse`). `finish_write` is at `:293` and refuses a buffer that is
  not writable (`BufferNotWritable`).
- Read from source (`crates/composition-core/src/readiness.rs:209`, `enum ReadinessState`): a buffer
  finished with a client-owned token is `Pending`, `Failed` or `TimedOut`. The entry point is
  `Presentation::finish_write_pending` (`presentation.rs:312`); the signals are
  `readiness_signalled` (`:342`) and `readiness_failed` (`:357`).
- Read from source (`crates/composition-core/src/engine.rs:344`, `Engine::buffer_state`): the
  engine's accessor for the state.

## 2. Events: what moves a buffer

- Read from source (`presentation.rs:66`, `enum DisplayEvent`): `Presented`, `Dropped`,
  `Released`, `DeviceLost`, `CapabilitiesChanged`, `LatchTimeout`. The client polls them with
  `Engine::poll_event` (`engine.rs:567`).
- Read from source (`presentation.rs:537`, `submit_with`): a submission is stored as the pending
  one of its output. If it replaced an older pending one, `Dropped` is emitted for the old one
  (`presentation.rs:568`) and its buffers that nothing else uses are released.
- Read from source (`presentation.rs:585`, `Presentation::latched`): a latch moves pending to
  current, emits `Presented`, then `Released` for each buffer of the previous current submission
  that no output still uses. A latch that matches no pending submission is
  `PresentError::UnexpectedLatch` (`:128`).
- Read from source (`presentation.rs:793`, `release_unused`): `Released` is emitted only for a
  buffer for which `in_use` (`:231`) is false.
- Read from source (`presentation.rs:627`, `Presentation::reset`): after a device loss, `Dropped`
  for pending submissions and one `Released` per buffer that was in use, each buffer once.
- Read from source (`presentation.rs:727`, `report_overdue`): `LatchTimeout` is reported once per
  submission; the submission stays pending and its buffers stay in use.
- Read from source (`engine.rs:430` `Engine::commit`, `:549` `Engine::present`, `:596`
  `collect_backend_events`, `:637` `apply_backend_event`, `:725` `device_lost`): the engine commits
  to the backend, then drains `BackendEvent`s (`crates/composition-core/src/backend.rs:33`:
  `Latched`, `DeviceLost`, `CapabilitiesChanged`) into the `Presentation`. The backend never
  reports a release; the core derives it.

## 3. Trace events and DropReason (trace.rs)

- Read from source (`crates/composition-core/src/trace.rs:38`, `enum TraceEvent`): `Check` (`:41`),
  `Validate` (`:51`), `Commit` (`:60`), `Latched` (`:67`), `Released` (`:74`), `Dropped` (`:83`),
  `LatchTimeout` (`:93`), `DeviceLost` (`:100`), `CapabilitiesChanged` (`:102`).
- Read from source (`trace.rs:26`, `enum DropReason`): `Replaced` (`:28`, a newer submission
  replaced it before the latch) and `DeviceLost` (`:30`).
- Read from source (`engine.rs:683`, `trace_events`; mapping at `:693-715`): `Presented` is traced
  as `Latched`; `Released` carries the submission whose end freed the buffer (the one taken off
  screen by a latch, or the replaced one), and `None` after a device loss (`trace.rs:74-82`).
- Read from source (`trace.rs:1-16`): lifecycle events are traced when the engine records them, not
  when the client polls; `Validate` and `Commit` are traced when the operation returns.

## 4. DRM: flip events onto latched

- Read from source (`crates/composition-drm/src/lib.rs:1369-1373`): the real commit asks for
  `PAGE_FLIP_EVENT`; `commit` itself is at `:1348`.
- Read from source (`lib.rs:1037-1064`, in `read_events` at `:1001`): a DRM `PageFlip` event for a
  CRTC with a pending submission is turned into `BackendEvent::Latched` for that submission; a flip
  with nothing pending is ignored. `poll_event` is at `:1435`.
- Read from source: the DRM backend emits no release. `Released` comes from `Presentation::latched`
  (section 2).
- The details, the second-commit-while-pending case and the kernel's answers are in
  [`composition-drm-latch-path.md`](composition-drm-latch-path.md); it is not repeated here, and its
  own tags apply (its line numbers are from an older commit).

## 5. twoplane: GO-bit latch onto latched

- Read from source (`backends/twoplane/ce_twoplane.c:40-48`, `note_latch`): a pending commit counts
  as latched once the driver's `latched_count` has reached the commit's count. The header comment
  (`:9`) names the GO bit on the AM62P as the source of that count.
- Read from source (`ce_twoplane.c:233-250`, `twoplane_poll_event`): a noted latch is reported as
  `CE_BACKEND_LATCHED` for the stored submission, then the next pending one is checked.
- Read from source (`ce_twoplane.c:99`): the backend sets `replace_pending = 1`; a later commit may
  replace one that has not latched, and the core then drops the old one (section 2).
- Read from source (`backends/twoplane/src/lib.rs:1-15`): the crate's only Rust code is the
  i.MX 95 tables; the backend is C.
- See [`twoplane-backend.md`](twoplane-backend.md) (latch semantics and evidence) and
  [`am62p-dss-gobit-source.md`](am62p-dss-gobit-source.md) (GO bit, shadow registers). That a
  driver's latch count follows the real GO bit is not measured; both documents say so.

## 6. The C form (composition-ffi and the header)

Read only. Another plan is changing these files, so line numbers may move.

- Read from source (`crates/composition-ffi/include/composition_engine.h`, the anonymous enum under the comment "Return values of ce_buffer_state"): buffer states
  `CE_BUFFER_UNKNOWN` (-1), `CE_BUFFER_WRITABLE`, `CE_BUFFER_READY`, `CE_BUFFER_SUBMITTED`,
  `CE_BUFFER_SCANNING`. `ce_buffer_state` (declared in `composition_engine.h`, implemented as `ce_buffer_state` in
  `crates/composition-ffi/src/lib.rs`) produces them.
- Read from source (`composition_engine.h`, the anonymous enum under the comment "Values of ce_event.kind"): event kinds `CE_EVENT_PRESENTED` (0),
  `CE_EVENT_DROPPED`, `CE_EVENT_RELEASED`, `CE_EVENT_DEVICE_LOST`, `CE_EVENT_CAPABILITIES_CHANGED`,
  `CE_EVENT_LATCH_TIMEOUT`. The mapping from `DisplayEvent` is in `ce_poll_event`
  (`ce_poll_event` in `crates/composition-ffi/src/lib.rs`, declared in `composition_engine.h`).
- Read from source (`composition_engine.h`, `ce_backend_event` kinds): backend-side events `CE_BACKEND_LATCHED` (0),
  `CE_BACKEND_DEVICE_LOST`, `CE_BACKEND_CAPABILITIES_CHANGED`; the Rust adapter maps them at
  the `poll_event` method of the backend adapter in `crates/composition-ffi/src/lib.rs`
  (`ce_backend_event`, `ce_backend_ops.poll_event`). There is no backend-side release event.
- Read from source (`composition_engine.h`, comment on `ce_backend_ops.commit`): the header's contract for a backend commit:
  success means accepted, not shown; a commit replaced before its latch must not be reported as
  latched (with the exception stated there).
- Read from source (`composition_engine.h`, the `#define`s): `CE_ERR_UNEXPECTED_LATCH` and
  `CE_ERR_DEVICE_LOST`.
- Read from source (`composition_engine.h`, the `#define`s and the comment on `ce_buffer_release_fd`):
  `CE_ERR_NO_RELEASE_FENCE` (-40) is returned only by `ce_buffer_release_fd`. It means there is no
  release fence to hand over: no release-fence hook is registered (`ce_set_release_fence_ops`), or no
  `CE_EVENT_RELEASED` was delivered for the buffer since its last take (a second take after one
  release fails this way, and the hook is not called), or the hook itself has no fence for the
  buffer. An unregistered buffer gives `CE_ERR_UNKNOWN_BUFFER`, not this code; a NULL `engine` or
  `fd_out` gives `CE_ERR_INVALID_ARGUMENT`. A hook that returns `CE_OK` with a negative or positive
  descriptor value gives `CE_ERR_BACKEND_PLATFORM`; other negative hook codes pass through unchanged.
  On any error `*fd_out` is -1.
- Read from source (`composition_engine.h`, comment on `ce_buffer_release_fd`): after
  `CE_EVENT_RELEASED` the producer may take the release fd once with `ce_buffer_release_fd`; on
  success (`CE_OK`) the caller owns the descriptor and must close it.

## 7. Latched is not released

- Latched means the display took the new buffers (`Presented`, trace `Latched`). Released means
  the display no longer references an old buffer and the producer may write it (`Released`). They
  are separate events. Read from source: `presentation.rs:585-621` emits `Presented` first and the
  releases of the previous frame after it, never at commit time.
- Read from source, what enforces the difference: `submit_with` (`presentation.rs:537`) releases
  nothing of the current submission; only `latched` and `reset` release old buffers; `release_unused`
  (`:793`) skips a buffer still in use; `begin_write` refuses a `Submitted` or `Scanning` buffer
  (`:280`). A backend commit that succeeds is "accepted, not shown" (`composition_engine.h`, comment on `ce_backend_ops.commit`,
  `crates/composition-core/src/backend.rs` trait docs).
- Read from source, host tests that pin it (host only, not board results):
  - `crates/composition-ffi/tests/events.rs`: `latch_reports_presented_once`,
    `second_latch_releases_the_first_buffer`, `replacing_a_pending_submission`.
  - `crates/composition-fake/tests/lifecycle.rs`:
    `steady_state_releases_every_rotated_buffer_exactly_once`,
    `lease_loss_after_an_unpolled_latch_still_reports_presented_first`.
  - `crates/composition-fake/tests/event_order.rs`:
    `latch_of_a_replaced_submission_is_not_the_new_one`.
  - `crates/composition-fake/tests/sow7_unready_scanout.rs`:
    `seeded_sequences_never_scan_out_an_unready_buffer`.
  - `crates/composition-core/src/presentation.rs`, unit tests at `:944`
    (`buffer_kept_across_frames_is_not_released`) and `:961`
    (`buffer_shared_between_outputs_is_released_once_free_everywhere`).
  - `backends/twoplane/tests/latch_props.rs`: `latch_accounting_seed_1` and its sibling seeds.
- The full list per §7 bullet is in [`sow-6-7-coverage.md`](sow-6-7-coverage.md); not repeated.
- Inferred: a client that reuses a buffer on `Presented` instead of `Released` would overwrite the
  buffer the hardware may still be scanning out, because the old buffer is released only after the
  next latch is recorded.

## 8. State diagram

```text
buffer (Presentation, presentation.rs:53)

  Writable --finish_write--> Ready --submit--> Submitted --latched--> Scanning
     ^                         |                  |                      |
     +-------begin_write-------+                  |  replaced before     | the next frame's
     |                                            |  its latch: Dropped  | latch: Presented
     |                                            v                      v
     +<------------- Released (buffer no longer referenced) <-----------+

submission, per output (pending / current slots)

  submit -> pending -- backend Latched --> current   emits Presented, then Released
              |                              |        for the previous current's buffers
              | replaced (replace_pending)   | the next latch moves it off screen
              v                              v
          Dropped(Replaced)             its buffers Released if no output uses them

  device loss: every pending Dropped(DeviceLost); every buffer Released once.
  latch timeout: LatchTimeout once; nothing else changes; the submission stays pending.
```

Read from source: the diagram condenses sections 1 to 3; `presentation.rs:3-36` has the original.

## 9. Sync fences

- Sync fences are **proposed, not implemented** in the engine on this snapshot. This note does not
  describe them. See [`sync-fences.md`](sync-fences.md) and [`fences/`](fences/) for the proposal
  and the studies; their own tags apply.
- Inferred: until they exist, readiness is the client-side token of section 1, and the engine
  waits on no kernel fence.

## 10. Cache and memory coherency (linked, not explained here)

- [`imx95-m7-fb-cache.md`](imx95-m7-fb-cache.md): read from source; its header says host only, not
  measured.
- [`mcu-memory-trust.md`](mcu-memory-trust.md): read from source (desk note); it makes no
  hardware claim.
- [`twoplane-backend.md`](twoplane-backend.md): read from source; its latch timing is not measured.
- [`am62p-dss-gobit-source.md`](am62p-dss-gobit-source.md): read from source; GO-bit behaviour on
  hardware is not measured.
- [`am62p-dss-sharing-source.md`](am62p-dss-sharing-source.md): read from source; the
  shared-video-port risk is inferred there where no source answers.
