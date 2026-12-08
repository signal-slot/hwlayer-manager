# Fence error catalogue

Every fence-related failure that the merged code can produce, and how it
surfaces to the caller. Host reading only: nothing here was run on a board,
and no row is a hardware claim (M1 to M3 are not claimed from source reading,
host tests or vkms). The design is in [`../sync-fences.md`](../sync-fences.md).

Scope is the code on the integration tip of 2026-11-28 (commit `f9d8125`):
`crates/composition-core/src/readiness.rs`, `engine.rs`, `backend.rs`,
`presentation.rs`, and `crates/composition-drm/src/fence.rs`, `lib.rs`,
`outfence.rs` (the out-fence rows re-read 2026-12-01).
Work in flight that changes `fence.rs` and `lib.rs` (the glue that turns core
readiness tokens into acquire fences) is not covered; re-read the rows when it
lands.

## Words used

- **Refused**: the call returns `Err`. Display, buffer states and the
  submission list are unchanged; no event is queued for it.
- **Dropped**: a submission the engine already accepted is withdrawn and
  reported as `DisplayEvent::Dropped` (`presentation.rs`,
  `Presentation::readiness_failed`), followed by `DisplayEvent::Released` for
  the buffers nothing else uses.
- **Previous frame**: the submission on screen. No failure in this catalogue
  removes it.
- Tags: `read from source (merged code, 2026-11-28)` means the row is read
  from the named function and no test pins it. `host test: <name>` names a
  test that runs without a device. A vkms test is `#[ignore]` and is named
  but was not run for this item.

## The backend errors involved

`BackendError` (`backend.rs`) has `Rejected`, `Busy`, `DeviceLost` and
`Platform(errno)`. `composition-drm` adds no variant for fences. The engine
wraps them as `Error::Backend(..)`; planning failures are `Error::Plan(..)`
and lifecycle refusals `Error::Present(..)` (`engine.rs`, `enum Error`).
During `Engine::validate` the backend check maps `Rejected` to "try the next
assignment" and any other error to "give up" (`Engine::plan_frame`): a
`Rejected` that holds for every assignment ends as
`Error::Plan(PlanError::BackendRejected { candidates })`, anything else as
`Error::Backend(that error)`. In `Engine::commit` the backend error is
returned as is.

## Table A: acquire fences in `composition-drm` (`IN_FENCE_FD` / `OUT_FENCE_PTR`)

| # | Failure | Error type or event | Frame | Previous frame and fence | Source and tag |
|---|---|---|---|---|---|
| A1 | Fenced buffer shown on a plane that lists no `IN_FENCE_FD` | `BackendError::Rejected` from `FenceTable::in_fences`, in `DrmBackend::check` and in `DrmBackend::commit`, before the kernel is asked. Through `validate`, other plane assignments are tried first; if none has the property: `Error::Plan(PlanError::BackendRejected)`. Through a stale plan straight to `commit`: `Error::Backend(Rejected)` | Refused, never dropped silently | Previous frame stays. The fence stays attached to the buffer | `crates/composition-drm/src/fence.rs` (`FenceTable::in_fences`, module docs "Refusal"). host test: `a_fenced_buffer_on_a_plane_without_in_fence_fd_is_rejected` (`crates/composition-drm/tests/fence_recorded.rs`, edits the recorded plane lists of every SoC in `SOCS`) |
| A2 | Output whose CRTC lists no `OUT_FENCE_PTR`, for an output opted into the out-fence with `DrmBackend::require_out_fence` (off by default) | `BackendError::Rejected` from `OutFences::request` (`DrmBackend::attach_out_fence`), in `check` and in `commit`, before the kernel is asked, for either purpose. Without `require_out_fence`: no `OUT_FENCE_PTR` entry and the request is as before, nothing to fail. Where the CRTC does list the property, every real commit (`Purpose::Commit`) carries exactly one entry on that CRTC and a `Purpose::Check` never carries one. Latch stays the page-flip event | Refused where required; otherwise presented without an out-fence | Unaffected; acquire fences apply as in row A1 | `crates/composition-drm/src/outfence.rs` (`OutFences::request`, module docs); `crates/composition-drm/src/lib.rs`, `DrmBackend::require_out_fence`, `attach_out_fence`. host tests: `a_required_out_fence_on_a_crtc_without_the_property_is_rejected` and `without_out_fence_ptr_the_request_is_the_same_as_before` (the two halves of this row), `a_real_commit_requests_out_fence_ptr_on_every_crtc_that_lists_it` and `a_check_never_requests_out_fence_ptr` (the request rule) (`crates/composition-drm/tests/fence_out_request.rs`) |
| A3 | Plan assignment names a layer the frame does not have | `BackendError::Rejected` (`FenceTable::in_fences`, `frame.layers.get(..).ok_or(Rejected)`); only reached when at least one acquire fence is attached | Refused | Unaffected | read from source (merged code, 2026-11-28): `crates/composition-drm/src/fence.rs`, `FenceTable::in_fences`. host test: `an_assignment_naming_a_missing_layer_is_rejected_not_a_panic` (`crates/composition-drm/tests/fence_errors.rs`) |
| A4 | Backend cannot duplicate the descriptor for a `TEST_ONLY` check (`try_clone_to_owned` fails, for instance `EMFILE`) | `BackendError::Platform(errno)` from `in_fences` (`Purpose::Check` only). During `validate` this is a give-up error: `Error::Backend(Platform(errno))`, no other assignment is tried | Refused | Unaffected; the original descriptor stays attached | read from source (merged code, 2026-11-28): `crates/composition-drm/src/fence.rs`, `FenceTable::in_fences`; `crates/composition-drm/src/lib.rs`, `DrmBackend::check`. host test: `a4_check_that_cannot_duplicate_the_descriptor_is_a_platform_error` (`crates/composition-drm/tests/fence_error_rows.rs`; table side only, `DrmBackend::check` is not run) |
| A5 | Descriptor is not a `sync_file` (kernel `EINVAL` on the request with the fence property) | `BackendError::Platform(EINVAL)`, not `Rejected`: `DrmBackend::fence_refusal` re-tests the same request without fences and, if that passes, blames the fence. `DrmFailure::Refused` is logged (`last_failure()`). Raised by `check` (so `validate` fails with `Error::Backend(Platform(EINVAL))`) and by `commit` | Refused | Previous frame stays; the descriptor stays attached, so a retry is fenced the same way. Detach with `clear_acquire_fence` to show the frame unfenced | read from source (merged code, 2026-11-28): `crates/composition-drm/src/fence.rs`, `DrmBackend::fence_refusal`. vkms test, ignored, not run for this item: `a_descriptor_that_is_not_a_sync_file_is_refused_as_a_platform_error` (`crates/composition-drm/tests/vkms_fence.rs`) |
| A6 | Bad descriptor the kernel reports as `EBADF` (cannot normally occur: `set_acquire_fence` takes an `OwnedFd`, which safe code cannot close behind the backend's back) | `class_of(EBADF)` is `ErrnoClass::Other`, so `fence_refusal` returns `None` and `DrmBackend::fail` gives `BackendError::Platform(EBADF)` with `DrmFailure::Refused` logged | Refused | Unaffected; descriptor stays attached | read from source (merged code, 2026-11-28): `crates/composition-drm/src/lib.rs`, `class_of`, `DrmBackend::fail` |
| A7 | Descriptor already used by a successful commit, then the same buffer is shown again | No error. `FenceTable::committed` closed the descriptor, so the later frame carries no `IN_FENCE_FD`: a fence applies to one commit only | Presented, unfenced | Unaffected | read from source (merged code, 2026-11-28): `crates/composition-drm/src/fence.rs`, `FenceTable::committed`; `lib.rs`, `DrmBackend::commit`. host test: `a7_a_fence_applies_to_one_commit_only` (`crates/composition-drm/tests/fence_error_rows.rs`), `the_check_passes_a_duplicate_and_the_commit_keeps_the_fence` and `replacing_and_clearing_a_fence` (`fence_recorded.rs`) cover the table's side |
| A8 | `set_acquire_fence` for a buffer that is not imported | `io::Error` of kind `NotFound` from `DrmBackend::set_acquire_fence`; not a `BackendError`, no frame is involved | No frame involved | Unaffected; the descriptor is dropped (closed) with the error | read from source (merged code, 2026-11-28): `crates/composition-drm/src/fence.rs`, `DrmBackend::set_acquire_fence` |
| A9 | Buffer removed while a fence is attached | No error. `DrmBackend::remove_buffer` calls `clear_acquire_fence`, which closes the descriptor | No frame involved | Unaffected | read from source (merged code, 2026-11-28): `crates/composition-drm/src/lib.rs`, `DrmBackend::remove_buffer` |
| A10 | Kernel `EINVAL`, `ERANGE` or `NOSPC` on a fenced request that also fails without the fences (the plane configuration is wrong, not the fence) | `fence_refusal` finds the fence-free request fails too and returns `None`. Then the usual path: `check` may log `NeedsModeset` and refuse with `BackendError::Rejected`, otherwise `DrmBackend::fail` gives `Rejected`. `validate` tries another assignment; `commit` returns `Error::Backend(Rejected)` | Refused | Previous frame stays; descriptors stay attached (`FenceTable::committed` runs only after success) | read from source (merged code, 2026-11-28): `crates/composition-drm/src/lib.rs`, `DrmBackend::check`, `DrmBackend::commit`, `DrmBackend::fail`, `class_of` |
| A11 | Kernel `EBUSY` on a fenced check or commit | `class_of` gives `ErrnoClass::Busy`, `fence_refusal` returns `None` (it handles only the refused class), `DrmBackend::fail` gives `BackendError::Busy`, `DrmFailure::Refused` logged. At `check`, `validate` gives up: `Error::Backend(Busy)`; at `commit`: `Error::Backend(Busy)` | Refused; the caller may retry | Previous frame stays; descriptors stay attached, so the retry is fenced | read from source (merged code, 2026-11-28): `crates/composition-drm/src/lib.rs`, `DrmBackend::fail`, `class_of`; `DrmBackend::commit` (`self.fences.committed` is after the error return) |
| A12 | Kernel `ENODEV`, or `EACCES`/`EPERM`/`ENOENT` with the CRTCs gone, on a fenced request | `DrmBackend::mark_lost`: `BackendError::DeviceLost`; later calls return `DeviceLost` at once. With the objects still present, `EACCES`/`EPERM` is `Platform(errno)` ("not master") and `ENOENT` is `Platform(errno)` | Refused | The screen is whatever the device shows; the engine reports device loss through `BackendEvent::DeviceLost` | read from source (merged code, 2026-11-28): `crates/composition-drm/src/lib.rs`, `DrmBackend::fail` |
| A13 | Fence never signals, or signals with an error | The backend has no code that reads fence status. The commit is accepted by the kernel; the submission stays pending. Only the latch timeout applies, if set: `DrmBackend::check_overdue` logs `DrmFailure::LatchTimeout` once. No `Dropped` event and no `Err`. What the kernel does with an errored fence is kernel behaviour, not read here | Accepted, not dropped by the backend | Previous frame stays on screen until the kernel latches the new one | read from source (merged code, 2026-11-28): `crates/composition-drm/src/lib.rs`, `DrmBackend::check_overdue`; `fence.rs` has no wait or status call |

## Table B: readiness tokens in `composition-core`

`DrmBackend` overrides `DisplayBackend::waits_for_readiness`
(`crates/composition-drm/src/lib.rs:1413`; the default in `composition-core`
is `false`). It returns `FenceTable::waits_for_readiness`
(`crates/composition-drm/src/fence.rs:332`), which is true when some plane
lists `IN_FENCE_FD`. On a topology with that property the backend waits and
the waiting-backend rows (B3, B5) apply; on one without it the engine refuses
a pending buffer itself and the non-waiting rows (B1, B2, B4) apply. A
`ReadyToken` becomes an acquire fence through `DrmBackend::import_fence`
(`fence.rs:338`), which takes a `sync_file` and returns the token, and through
`set_readiness` (`lib.rs:1417`), which attaches a duplicate of the token's
fence to the buffer so that the next check and commit set `IN_FENCE_FD` on the
plane it lands on. `clear_readiness` (`lib.rs:1427`) and `readiness_failed`
(`lib.rs:1431`) close what was kept (module doc "Readiness tokens",
`fence.rs:44`). An unknown token, or a fenced buffer on a plane without
`IN_FENCE_FD`, is `BackendError::Rejected`. `DrmBackend::set_acquire_fence`
remains for a caller that fences a buffer without a token. Tag: host (read
from the merged code; `crates/composition-drm/tests/fence_recorded.rs` asserts
`waits_for_readiness` true or false per recorded topology). No vkms or
hardware claim.

| # | Failure | Error type or event | Frame | Previous frame | Source and tag |
|---|---|---|---|---|---|
| B1 | Token still pending, backend does not wait | `PresentError::BufferNotReady(buffer)` as `Error::Present(..)` from `Engine::commit` (and so `Engine::present`), raised by `Presentation::check_submit_with` before the backend commit | Refused | Unchanged; display and buffer states unchanged | host test: `readiness_pending_refuses_submit_on_a_non_waiting_backend` (`crates/composition-fake/tests/readiness.rs`); `crates/composition-core/src/presentation.rs`, `check_submit_with` |
| B2 | Token reported failed (`Engine::readiness_failed`), buffer not on a waiting backend | Buffer becomes `ReadinessState::Failed(token)`; later frames showing it get `PresentError::BufferNotReady` until `Engine::begin_write` clears the entry. No submission can hold a pending buffer on a non-waiting backend, so no `Dropped` | Refused | Unchanged | host test: `readiness_failed_refuses_a_new_frame_until_rewritten` (`crates/composition-fake/tests/readiness.rs`); `crates/composition-core/src/engine.rs`, `Engine::readiness_failed` |
| B3 | Token reported failed, waiting backend holding a submission that shows the buffer | `DisplayBackend::readiness_failed(token)` is called first, then `DisplayEvent::Dropped { output, submission }` and `DisplayEvent::Released` for buffers nothing else uses; the backend must never report `Latched` for it | Dropped (it had been accepted) | What is on screen stays | host test: `readiness_failed_on_a_waiting_backend_drops_the_submission` (`crates/composition-fake/tests/readiness.rs`); `presentation.rs`, `Presentation::readiness_failed` |
| B4 | Token times out (`Engine::set_readiness_timeout`, checked in `Engine::advance_time`), non-waiting backend | `ReadinessState::TimedOut(token)`; refused with `PresentError::BufferNotReady` until the buffer is written again | Refused | Unchanged | host test: `readiness_timed_out_on_a_non_waiting_backend_is_refused` (`crates/composition-fake/tests/readiness.rs`) |
| B5 | Token times out, waiting backend with a pending submission | As B3, with `ReadinessState::TimedOut` | Dropped | What is on screen stays | host test: `readiness_timed_out_on_a_waiting_backend_drops_the_submission` (`crates/composition-fake/tests/readiness.rs`) |
| B6 | No timeout configured (default `None`) and the token never signals | Nothing happens; the buffer stays pending and is refused (B1) or waited for | Refused or waiting | Unchanged | host test: `readiness_timeout_is_off_by_default`, `readiness_token_that_never_signals_keeps_the_old_frame` (`crates/composition-fake/tests/readiness.rs`) |
| B7 | Signal arrives after the failure or timeout | No effect: `Engine::readiness_signalled` returns 0 and the buffer stays `Failed` or `TimedOut` | Unchanged | Unchanged | host test: `readiness_late_signal_after_failure_changes_nothing` (unit test in `crates/composition-core/src/readiness.rs`) |
| B8 | Event queue has no room for the `Dropped`/`Released` events of a failure | `Error::Present(PresentError::EventQueueFull)` from `Engine::readiness_failed`; nothing changed, the backend is not told. In `advance_time` the timeout loop stops and retries on the next call | Nothing withdrawn yet | Unchanged | read from source (merged code, 2026-11-28): `crates/composition-core/src/engine.rs`, `Engine::fail_readiness`, `Engine::advance_time`; `presentation.rs`, `Presentation::check_readiness_failed` |
| B9 | Waiting backend cannot wait for a token it is given | `DisplayBackend::set_readiness` returns an error (default: `BackendError::Rejected`); it fails the validate or commit with it (`Engine::give_readiness`). Only called when `waits_for_readiness()` is `true` | Refused | Unchanged | read from source (merged code, 2026-11-28): `crates/composition-core/src/backend.rs`, `DisplayBackend::set_readiness`; `engine.rs`, `Engine::give_readiness` |
| B10 | Buffer written again or unregistered while its token is pending or failed | Entry removed (`Presentation::begin_write`, `unregister`); a waiting backend gets `clear_readiness`. No error | n/a | Unchanged | read from source (merged code, 2026-11-28): `crates/composition-core/src/engine.rs`, `Engine::begin_write`, `Engine::unregister_buffer`; `presentation.rs`, `Presentation::begin_write` |
| B11 | Caller uses no token | No readiness code runs; `finish_write` and `BufferNotReady` for a writable buffer behave as before | as before | as before | host test: `readiness_frames_without_tokens_behave_as_before` (`crates/composition-fake/tests/readiness.rs`) |

## Gaps and what the table does not say

- A failed or timed-out core token is not connected to a descriptor held by
  `DrmBackend`: failing a token does not detach or close an acquire fence, and
  a fence error from the kernel (A5, A6, A11) does not mark any token failed.
  Each layer reports in its own error type.
- The `Dropped` event comes only from the core readiness path (B3, B5) and from
  replacement of a pending submission; no DRM fence error produces it. A
  fenced commit the kernel accepted can still end only as a latch, a latch
  timeout log (A13) or device loss (A12).
- `OUT_FENCE_PTR` is requested on real commits only, and only where the
  CRTC lists the property (A2); after a failed commit the kernel has
  installed nothing and the slot is discarded, so no row of this catalogue
  is a failure of the out-fence itself.
- Fence behaviour of a given driver (what it does with an errored or late
  fence) is not claimed here; see the per-driver source reads in this
  directory.
