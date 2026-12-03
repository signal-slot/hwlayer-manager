# SoW §7 failure policy: one contract, as the code implements it

Status: written from the tree at commit `7882975`; §8 was brought up to the tree at `a3f8ff7` (output removal). **This is host behaviour. Nothing here was
run on a board, nothing was measured, and no hardware result is claimed.** Tests named below run on the host
against `composition-core` and `composition-fake` (a model of a display backend); they show what the
engine's bookkeeping does, not what a real controller, kernel or driver does.

`SoW.md` §7 asks for a deterministic, documented failure policy (bullet 8: "Provide a deterministic
fallback policy on producer failure"). Until now the policy was only pinned by tests (gap 7.8(a) in
`docs/sow-6-7-coverage.md`). This note states it in one place. It describes what the code does; it
changes no behaviour. Context: `docs/buffer-lifecycle.md` (states and events),
`docs/sow-6-7-coverage.md` (test inventory).

Code is cited as `engine.rs` (`crates/composition-core/src/engine.rs`) and `presentation.rs`
(`crates/composition-core/src/presentation.rs`); tests as `file::fn` under
`crates/composition-core/tests/` (`core/`) or `crates/composition-fake/tests/` (`fake/`).

## 0. The rules that hold for every failure

1. **The last accepted frame stays on screen.** No failure path touches a submission that has been
   latched (the `current` one of an output) except a device loss (§7) and a latch of a newer
   submission. Source: `presentation.rs::readiness_failed`, `submit_with` and `report_overdue`
   change only `pending`; only `reset` clears `current`.
2. **A submission ends exactly once**, as `Presented` or as `Dropped`. A buffer is `Released` only
   when no output still shows or awaits it (`presentation.rs::release_unused`), and once.
   Tests: `core/sow7_drop_reset_core.rs::every_submission_ends_presented_or_dropped`,
   `fake/sow7_dropped_frames.rs::seeded_sequences_account_for_every_submission`.
3. **Order is fixed**: for a drop, `Dropped` for the submission, then `Released` for each of its
   buffers nothing else uses; for a latch, `Presented`, then `Released` for the previous frame's
   unused buffers. A device loss emits `Dropped` (pending), `Released` (each buffer once), then
   `DeviceLost`.
4. **A refused call changes nothing.** `commit` and `present` verify the bookkeeping first
   (`presentation.rs::check_submit_with`) so that a commit the backend accepted can always be
   recorded (`engine.rs::commit_untraced`). Test:
   `core/sow6_engine_stub_backend.rs::commit_error_is_atomic_and_keeps_screen`.
5. **Events are never silently lost.** If the queue lacks room, the operation that would need it is
   refused with `PresentError::EventQueueFull` and changes nothing (§10).
6. **The core has no clock or randomness.** Time enters only through `Engine::advance_time`; the same
   inputs give the same events (tests in §11).

Every submission is a *request*: `Engine::commit` returning `Ok` means the backend accepted the
frame, not that it is on screen (`engine.rs::commit` doc). Only `Presented` says it is.

Buffer states used below are those of `presentation.rs::BufferState`: `Writable`, `Ready`,
`Submitted`, `Scanning`. "Events" are `DisplayEvent` values taken with `Engine::poll_event`.

## 1. A readiness token fails or times out

Applies to a buffer finished with `Engine::finish_write_pending(buffer, token)`.
Entry points: `Engine::readiness_failed(token)` and the timeout set by
`Engine::set_readiness_timeout` and evaluated in `Engine::advance_time` (`engine.rs::fail_readiness`,
shared by both; `presentation.rs::readiness_failed`).

| | Waiting backend (`waits_for_readiness`) holding a submission that shows the buffer | Non-waiting backend, or no submission yet |
|---|---|---|
| Events | `Dropped` for each withdrawn submission, then `Released` for each of its buffers nothing else uses. A timeout gives the same events as a failure. | None. |
| Backend | told once (`DisplayBackend::readiness_failed`) before the state changes; it must never latch the withdrawn submission | not called |
| Buffers | the failed buffer's token becomes `Failed` (or `TimedOut`); the buffer is refused with `BufferNotReady` until `begin_write` | same: only the token state changes |
| On screen | unchanged | unchanged |
| Caller may | rewrite (`begin_write`, `finish_write`/`finish_write_pending`) and present again, or present a different buffer. A signal for the failed token afterwards does nothing (returns 0). | same. A frame using the buffer never reached the backend: `commit` refused it with `BufferNotReady`. |

Details, all read from source:

- A token that matches no pending buffer (unknown, already signalled, failed or timed out) returns
  `Ok(0)`, calls nothing and emits nothing (`engine.rs::fail_readiness`, first lines).
- Timeout is off by default (`readiness_timeout: None`); an unsignalled token then waits forever
  and silently. With a timeout the token is counted from the latest `advance_time` before
  `finish_write_pending`; it expires at `start + timeout` (`engine.rs::advance_time`). A timeout that
  cannot be reported because the queue is full is retried on the next `advance_time`.
- The "failed" and "timed out" paths differ only in the state recorded (`Failed(token)` or
  `TimedOut(token)`), visible with `Engine::readiness`.
- A failed token shared by several buffers fails every buffer pending on it.

Tests: `fake/readiness.rs::readiness_failed_on_a_waiting_backend_drops_the_submission`,
`fake/readiness.rs::readiness_timed_out_on_a_waiting_backend_drops_the_submission`,
`fake/readiness.rs::readiness_failed_refuses_a_new_frame_until_rewritten`,
`fake/sow7_stale_producer.rs::stale_failed_token_event_log_is_exact`,
`fake/sow7_stale_producer.rs::stale_failed_token_is_deterministic_across_runs`,
`core/sow7_readiness_core.rs::sow7_8_failure_with_non_waiting_backend_only_marks_the_buffer`,
`core/sow7_readiness_core.rs::sow7_8_timeout_behaves_like_failure`,
`core/sow7_readiness_core.rs::sow7_8_engine_unknown_or_resolved_token_is_a_noop`,
`core/sow7_readiness_core.rs::sow7_8_shared_token_fails_every_buffer`,
`core/sow7_presentation_states.rs::readiness_failure_drops_a_waiting_submission_without_touching_the_screen`.

Not covered by a test today (see `docs/sow-6-7-coverage.md` 7.8(b)): a failed token on one layer of
a *pending multi-layer frame* that also has a healthy layer. By the code
(`presentation.rs::waits_on`) the whole submission is withdrawn if any of its buffers waits on the
token, and the healthy layer's buffer is released if nothing else uses it. That is read from source,
not pinned by a test. Also open: a readiness failure leaves no trace entry of its own, only its
effects (`fake/sow7_trace_events.rs::readiness_failure_traces_its_effects_only`).

A known defect, recorded as an ignored test and not part of this policy:
`fake/sow7_unready_scanout.rs::token_signalled_at_the_fake_only_then_failed_leaves_the_commit_pending`.

## 2. A latch never arrives (latch timeout)

Entry points: `Engine::set_latch_timeout(Some(n))`, `Engine::advance_time`
(`engine.rs::advance_time` calls `presentation.rs::report_overdue`).

- **Events**: one `LatchTimeout { output, submission }` per submission that has waited at least `n`
  ticks, once. Nothing else is emitted.
- **Buffers**: none released and none dropped; the submission **stays pending** and its buffers stay
  `Submitted` (protected: `begin_write` and `unregister_buffer` give `BufferInUse`).
- **On screen**: unchanged.
- **Caller may**: wait; or submit again. If the backend can replace a pending commit
  (`replace_pending`), the new submit drops the overdue one (`Dropped`, then `Released`) and the new
  one has its own deadline. If it cannot, the second submit is refused (`Busy`) and the first stays
  pending.
- Without a timeout configured nothing is ever reported. Time that stands still or goes backwards
  does not fire; a zero timeout fires at the next `advance_time`. If the queue is full the report is
  retried at the next call, not lost.

Tests: `fake/sow7_missing_latch.rs::overdue_submission_is_reported_once_and_stays_pending`,
`fake/sow7_missing_latch.rs::without_a_configured_timeout_nothing_is_ever_reported`,
`fake/sow7_missing_latch.rs::second_submit_while_overdue_is_refused_when_the_backend_cannot_replace`,
`fake/sow7_missing_latch.rs::second_submit_while_overdue_drops_the_first_when_the_backend_can_replace`,
`fake/sow7_missing_latch.rs::time_going_backwards_or_standing_still_does_not_fire`,
`core/sow7_drop_reset_core.rs::overdue_latch_reports_once_and_releases_nothing`,
`core/sow7_event_queue.rs::overdue_report_is_deferred_not_lost_on_a_full_queue`.

## 3. A late or overtaking latch

- **Late latch after a timeout**: `Presented` first, then `Released` for the buffers of the frame it
  replaces on screen; no second `LatchTimeout`; the buffer becomes writable again after the release
  (`presentation.rs::latched`). Test:
  `fake/sow7_missing_latch.rs::late_vsync_after_timeout_presents_then_releases_replaced_buffers`.
- **Overtaken submissions** (several submits before one latch, backend can replace): each
  overtaken submission is `Dropped` **at the replacing submit**, not at the latch, with its unshared
  buffers `Released`. Only the newest is `Presented` when the latch comes. Test:
  `fake/sow7_delayed_vsync.rs::late_vsync_latches_only_the_newest_and_reports_overtaken_frames_dropped`.
- **Backend cannot replace**: the further submit is refused (`Busy`), nothing changes, the pending
  one latches later and the next submit is accepted. Test:
  `fake/sow7_delayed_vsync.rs::late_vsync_without_replace_pending_refuses_then_recovers`.
- **A latch for a submission that is not pending** (already dropped, duplicate, or unknown output):
  `PresentError::UnexpectedLatch`, returned from `Engine::poll_event` (the error does not abort the
  poll loop: the next call continues). No `Presented`, nothing released, state unchanged. Such a
  latch seen while `commit` collects backend events is held back and returned by `poll_event`
  after the events queued by then (`engine.rs::commit_untraced`, `poll_event`). Tests:
  `fake/sow7_delayed_vsync.rs::latch_for_superseded_submission_is_unexpected_and_changes_nothing`,
  `core/sow7_drop_reset_core.rs::unexpected_latch_changes_nothing`.
- **Latch racing a readiness failure** (waiting backend): a latch the backend already queued wins.
  `fail_readiness` first records queued latches (`collect_latches_before_drop`); a submission found
  latched is `Presented`, not dropped, the failure then withdraws nothing (returns 0). A latch that
  arrives *after* the drop is `UnexpectedLatch` and releases nothing a second time. Tests:
  `core/sow7_latch_race_core.rs::queued_latch_wins_over_readiness_failure`,
  `core/sow7_latch_race_core.rs::latch_after_the_drop_is_unexpected_and_releases_nothing_twice`,
  `core/sow7_latch_race_core.rs::buffer_states_are_consistent_after_either_order`.
- **Latch racing the replacing commit**: a pending submission latched while the backend commits its
  replacement is recorded before the new submission, so it is `Presented`, not dropped. Test:
  `fake/engine.rs::latch_during_the_replacing_commit_is_recorded_before_it`.

Open (not this note): a latch *timeout* racing a late latch has its own item (`t-latch-timeout-race`).

## 4. Replacement while pending

Same mechanism as the overtaking case, stated as a rule (`presentation.rs::submit_with`): when the
output already has a pending submission and the backend can replace it, the new submission becomes
pending and the old one is `Dropped`, then its buffers that nothing else uses are `Released`. A
buffer shared by old and new is kept (not released). On screen: unchanged until the latch. The caller
may reuse the released buffers at once. Without replace support: `Busy`, nothing changes.

Tests: `core/sow7_drop_reset_core.rs::replaced_pending_is_dropped_and_never_presented`,
`core/sow7_drop_reset_core.rs::replacement_sharing_a_buffer_releases_only_the_unshared_one`,
`core/sow7_drop_reset_core.rs::busy_submit_drops_nothing`,
`fake/sow7_dropped_frames.rs::n_submissions_before_one_latch_drop_n_minus_one`,
`fake/sow7_dropped_frames.rs::dropped_event_names_the_frame_that_was_replaced`,
`fake/sow7_dropped_frames.rs::refused_submit_is_reported_and_leaves_the_pending_frame_alone`.

## 5. Atomic commit failure

`Engine::commit` / `present` returns the backend's error (`Error::Backend(..)`): `Rejected`, `Busy`,
`Platform(code)`, `DeviceLost` (`backend.rs::BackendError`).

- **Events**: none. No `Dropped`, no `Released`, no `Presented`. There is no `DisplayEvent` for a
  failed commit; the caller learns it from the returned error (the trace records it as `Commit` with
  the error).
- **Buffers**: unchanged. The buffer that was to be shown stays `Ready` (or `Writable`), a pending
  submission being replaced stays pending, and no submission id is consumed (ids stay dense).
- **On screen**: unchanged.
- **Caller may**: present again with the same or another frame; the next successful commit works
  normally. `DeviceLost` follows §7.

Tests: `core/sow6_engine_stub_backend.rs::commit_error_is_atomic_and_keeps_screen`,
`core/sow6_engine_stub_backend.rs::first_commit_error_leaves_buffer_ready`,
`core/sow6_engine_stub_backend.rs::engine_recovers_on_next_successful_present`,
`fake/sow7_commit_failure.rs::failed_commit_keeps_the_displayed_frame`,
`fake/sow7_commit_failure.rs::failed_replacement_keeps_the_pending_submission`,
`fake/sow7_commit_failure.rs::failed_commit_neither_leaks_nor_releases_buffers`,
`fake/sow7_commit_failure.rs::next_commit_after_failure_succeeds`,
`fake/sow7_commit_failure.rs::validation_failure_and_commit_failure_are_told_apart`.

Real atomic-commit errors and partial commits on a driver are not measured.

## 6. A backend check refuses a candidate

`Engine::validate` / `present` ask the backend to `check` each candidate assignment
(`engine.rs::plan_frame`).

- `BackendError::Rejected` means "try the next assignment" (`Verdict::TryNext`). If every candidate
  is rejected: `PlanError::BackendRejected { candidates }` with the number tried. If the search
  limit (`SearchLimits::backend_checks`) stops it first while candidates remain: `PlanError::LimitExceeded`.
- Any other backend error (`Busy`, `DeviceLost`, `UnknownBuffer`, `Platform`) stops the search at
  once and is returned as `Error::Backend(error)` (`Verdict::GiveUp`).
- **Events, buffers, screen**: none and unchanged: `validate` changes nothing on the display and in
  `present` a failed check means the backend never commits.
- **Caller may**: change the frame (fewer or different layers) and validate again.

Tests: `core/sow6_engine_stub_backend.rs::check_rejected_is_try_next_then_accept`,
`core/sow6_engine_stub_backend.rs::check_rejects_all_is_backend_rejected`,
`core/sow6_engine_stub_backend.rs::check_fatal_error_is_give_up_with_backend_error`,
`core/sow6_engine_stub_backend.rs::failed_check_in_present_does_not_commit`,
`core/sow6_engine_stub_backend.rs::check_runs_at_most_backend_checks_limit`.

## 7. Device loss and backend reset

Trigger: `BackendEvent::DeviceLost` taken from the backend (in `poll_event`, in `commit`, `present`,
or while a readiness failure collects latches). Code: `engine.rs::device_lost`,
`presentation.rs::reset`.

- **Events, in order**: `Dropped` for each pending submission (per output), then `Released` once per
  buffer that was in use (pending buffers first, then those on screen), then `DeviceLost`. Nothing is
  `Presented`. After a restore the backend announces `CapabilitiesChanged`, which comes after
  `DeviceLost`.
- **Buffers**: every buffer returns to `Ready` or `Writable`; submission ids keep growing (not reused).
- **On screen**: nothing is considered displayed any more; the engine's record is empty.
- **Calls during the loss**: a `commit` that meets the loss fails with
  `Error::Backend(BackendError::DeviceLost)` and changes nothing else; `validate` is refused with
  the backend's error until `restore`; an old plan is `StalePlan` once the loss was processed.
- **Caller may**: wait for `CapabilitiesChanged`, then `validate` a fresh plan and present again.
  After a restore with fewer planes the new plans degrade; they do not fail open.
- If the queue lacks room for all the events of the reset, `reset` is refused whole
  (`EventQueueFull`) and the loss stays with the backend until room exists.
- Whether the *owner of the display* (the engine's own process or controller) can crash is outside
  the engine by definition and is not measured.

Tests: `fake/sow7_backend_reset.rs::loss_releases_everything_and_presents_nothing`,
`fake/sow7_backend_reset.rs::commit_between_loss_and_restore_is_refused_with_device_lost`,
`fake/sow7_backend_reset.rs::restore_allows_a_fresh_plan_and_stales_the_old_one`,
`fake/sow7_backend_reset.rs::restore_polled_late_still_reports_loss_before_capabilities`,
`fake/sow7_backend_reset.rs::loss_injected_during_a_commit_fails_it_and_releases_everything`,
`fake/lifecycle.rs::repeated_loss_and_recovery_cycles_leak_nothing`,
`fake/lifecycle.rs::recovery_with_fewer_planes_degrades_instead_of_failing_open`,
`core/sow7_drop_reset_core.rs::reset_covers_every_output_and_releases_each_buffer_once`,
`core/sow7_event_queue.rs::reset_needs_room_for_every_drop_and_release`.

## 8. Capability change, modeset and hotplug

Trigger: `BackendEvent::CapabilitiesChanged` (`engine.rs::apply_backend_event`,
`refresh_capabilities`). A modeset, a plane lost, an output added or removed all arrive this way.

- **Events**: one `DisplayEvent::CapabilitiesChanged`.
- **Plans**: the capability generation is bumped, so every plan made before is `Error::StalePlan`
  at `commit` (also when the change is collected inside that very `commit`). A frame for an output
  that no longer exists is refused at `validate` with `PlanError::UnknownOutput`.
- **Output removal (host-tested behaviour, merged with `a3f8ff7`)**: when the capability change
  removes an output, the engine (`engine.rs::forget_vanished_outputs`, `Presentation::forget_output`)
  drops that output's pending submission and returns its buffers, before the change is reported.
  The events are `Dropped` for the pending submission, then `Released` for each of the output's
  buffers (pending ones first, then the on-screen ones that no other output uses), then
  `CapabilitiesChanged`. The removed output's slot is forgotten; other outputs and their buffers are
  untouched. A latch the backend still delivers for the flip that was in flight is ignored (no
  `Presented`, no `UnexpectedLatch`); the engine keeps a bounded list of such dropped submissions
  for this and clears it on device loss.
- **Caveat, not tested**: if the event queue lacks room for these events when the output vanishes,
  `CapabilitiesChanged` can be reported first; the `Dropped`/`Released` events then follow on a later
  `poll_event` once the queue is empty. No test covers this case yet.
- **Caller may**: re-`validate` against `Engine::capabilities`; present on the outputs that remain.
  Other outputs are not affected.

Tests: `fake/sow7_backend_reset.rs::removed_output_gives_unknown_output_and_stales_plans`,
`fake/sow7_backend_reset.rs::added_output_is_unknown_until_announced_then_usable`,
`fake/sow7_backend_reset.rs::output_removed_with_a_frame_pending_drops_it_and_releases_its_buffers`,
`fake/sow7_backend_reset.rs::mode_change_stales_old_plans_and_replans_for_the_new_size`,
`fake/sow7_output_isolation.rs::hotplug_of_a_leaves_b_presenting`,
`fake/sow7_output_isolation.rs::hotplug_of_a_returns_all_of_a_s_buffers`,
`fake/sow7_output_isolation.rs::hotplug_of_a_drops_and_releases_only_a_s_buffers_before_reporting`,
`fake/sow3_reconfiguration.rs::submission_pending_on_a_removed_output_is_dropped_by_the_engine`,
`fake/readiness_output_removal.rs::signal_after_output_removal_presents_nothing_on_the_removed_output`,
`fake/readiness_output_removal.rs::failure_after_output_removal_drops_and_presents_nothing`,
`fake/event_order.rs::commit_refuses_a_plan_made_stale_by_a_queued_capability_change`,
`fake/lifecycle.rs::modeset_with_a_pending_frame_keeps_it_pending`,
`fake/lifecycle.rs::modeset_that_loses_a_plane_makes_the_old_frame_unplannable`.

Real hotplug and lease revocation on a board are not measured. Removal events are traced as drops with reason `DeviceLost`, but a hotplug leaves no trace entry
naming the output (gap `trace/sow7_failure_events.rs::gap_per_output_hotplug_has_no_trace_event`).

## 9. A stale producer

The producer is the code that writes buffers. The engine has no heartbeat for it; staleness shows
only through buffer states and tokens.

- **Never finishes writing** (`begin_write` with no `finish_write`): the buffer stays `Writable` and
  is refused with `BufferNotReady`; nothing else is blocked. Events: none.
- **Token never signals**: the buffer stays pending. On a waiting backend the commit waits and the
  old frame stays; no event unless a readiness timeout is set (then §1). Without a timeout it waits
  forever and silently (policy: the caller must set a timeout if it wants an upper bound).
- **Producer stops** after its last frame: that frame stays on screen, nothing is dropped or released,
  no event.
- **Old buffer id after `unregister_buffer`**: refused everywhere (`UnknownBuffer`); registered again,
  it starts `Writable` with no old state. A buffer on screen or submitted cannot be unregistered
  (`BufferInUse`).
- **Caller may**: any other buffer can be presented; a stale buffer blocks only itself.

Tests: `fake/sow7_stale_producer.rs::stale_begin_write_without_finish_cannot_be_presented`,
`fake/sow7_stale_producer.rs::stale_unwritten_buffer_blocks_only_itself`,
`fake/sow7_stale_producer.rs::stale_unsignalled_token_waits_and_keeps_the_old_frame`,
`fake/sow7_stale_producer.rs::stale_unsignalled_token_without_timeouts_waits_forever_silently`,
`fake/sow7_stale_producer.rs::stale_unsignalled_token_past_the_readiness_timeout_drops_the_frame_once`,
`fake/sow7_stale_producer.rs::stale_producer_that_stops_leaves_the_last_frame_with_no_events`,
`fake/sow7_stale_producer.rs::stale_buffer_id_after_unregister_is_refused_everywhere`,
`fake/sow7_stale_producer.rs::stale_buffer_id_cannot_be_unregistered_while_on_screen_or_submitted`.

## 10. A full event queue

The queue is bounded (`MAX_EVENTS`); the engine never drops an event to make room.

- `commit`/`present`: `check_submit_with` requires room for the worst case (a latch and a drop per
  pending submission plus the new one's own latch). Without it: `PresentError::EventQueueFull`
  before the backend is called; nothing changes.
- `readiness_failed`: if the `Dropped`/`Released` events for the withdrawn submissions do not fit,
  it returns `EventQueueFull` and changes nothing, **before** the backend is told
  (`check_readiness_failed`). The caller drains the queue and retries. A readiness *timeout* in
  `advance_time` waits for room and is retried on the next call.
- `latched` and `reset` are refused whole when the events do not fit; `report_overdue` retries.
- Backend events (latches, loss, capability change) are taken only while room remains
  (`collect_backend_events`); the rest stay with the backend until the caller polls.
- A readiness *signal* needs no room.
- **On screen / buffers**: unchanged by a refusal. **Caller may**: poll events, then repeat the call.

Tests: `core/sow7_event_queue.rs::latch_on_a_full_queue_is_refused_and_changes_nothing`,
`core/sow7_event_queue.rs::reset_needs_room_for_every_drop_and_release`,
`core/sow7_event_queue.rs::engine_keeps_backend_events_it_has_no_room_for`,
`core/sow7_event_queue.rs::engine_present_on_a_full_queue_fails_before_the_backend_commits`,
`core/readiness_queue_full.rs::failure_on_a_full_queue_is_refused_and_changes_nothing`,
`core/readiness_queue_full.rs::timeout_on_a_full_queue_waits_for_room_and_is_not_lost`,
`core/readiness_queue_full.rs::a_signal_on_a_full_queue_needs_no_room`.

Open: a `Dropped` event specifically at a full queue during replacement drops is covered only
indirectly (`core/sow7_event_queue.rs::replacements_fill_the_queue_and_overflow_is_refused`).

## 11. What this policy does not claim

- Everything above is host behaviour of `composition-core` and the fake backend. Nothing is measured
  on hardware; a real display, driver, fence or controller can behave differently (timing, partial
  commits, latch order across outputs).
- The policy is "deterministic" in the sense that the same inputs and the same `advance_time` values
  give the same events and states; the tests above pin this
  (`fake/sow7_stale_producer.rs::stale_failed_token_is_deterministic_across_runs`,
  `core/sow7_readiness_core.rs::sow7_8_engine_failure_is_deterministic`). It is not a claim about
  wall-clock timing.
- Gaps recorded elsewhere: trace entries for readiness failures, timeouts and output loss (item
  `trace-gaps-impl`); a failed commit has no `DisplayEvent`; multi-layer token failure (§1).
