# Readiness on the two-plane MCU backend

How the readiness token of [sync-fences.md](../sync-fences.md) §3.1 (`ReadyToken`, `ReadinessState`, `Engine::finish_write_pending`, `Engine::readiness`) applies to `backends/twoplane/` ([twoplane-backend.md](../twoplane-backend.md)). This is a reading of the listed files only. Nothing was built or run. Nothing here is a board result, and nothing here is an M2 claim.

Tags: **read from source (path)** for what a file says, **inferred** for reasoning from it. Where the files read do not settle a point it says *not determined from the files read*.

Files read: `backends/twoplane/ce_twoplane.{c,h}`, `backends/twoplane/arm/main.c` (names only), `docs/twoplane-backend.md`, `docs/sync-fences.md`, `crates/composition-core/src/{readiness,engine,lib,backend}.rs`. The C ABI header, the FFI crate and the core's `presentation.rs` were not read.

## 1. Where a buffer becomes ready, and where submit refuses a not-ready buffer

- The producer's promise is `Engine::finish_write(buffer)` (`crates/composition-core/src/engine.rs:229-231`), after `begin_write` (`engine.rs:221-226`). Read from source (`crates/composition-core/src/engine.rs`). The state path is `Writable --finish_write--> Ready --submit--> Submitted --latched--> Scanning` (read from source (`docs/sync-fences.md:18-19`)). The core gets no information about the pixels, only the caller's word.
- The twoplane backend has no readiness flag or call of its own. Its driver table `struct ce_twoplane_hw` (`backends/twoplane/ce_twoplane.h:67-83`) and its port table (`ce_twoplane.h:88-108`) have no member about buffer content. Read from source (`backends/twoplane/ce_twoplane.h`).
- Its buffer table is the integrator's `lookup(lookup_arg, id)`, which returns a `struct ce_twoplane_record` (id, seq, pa, size, stride, format; `ce_twoplane.h:55-63`, `:104`). A record says a buffer is registered, not that it is complete. Read from source (`backends/twoplane/ce_twoplane.h`).
- The backend's `check` (`ce_twoplane.c:114-152`) refuses: no safety layer (`:122-124`), an unknown id (`:127-129`, `:144-146`), a safety buffer that is neither of the driver's two (`:133-140`), an application buffer with `pa == 0` or a format the driver does not take (`:147-149`). `commit` runs the same check (`:158-162`) and adds `CE_ERR_BACKEND_BUSY` while a latch is unreported (`:163-172`). None of these look at content readiness. Read from source (`backends/twoplane/ce_twoplane.c`).
- So the refusal of a not-ready buffer is not in the twoplane backend. It is in the core: a pending buffer is refused with `PresentError::BufferNotReady` unless the backend's `waits_for_readiness()` is true; the default is `false` (read from source (`crates/composition-core/src/backend.rs:93-108`, `crates/composition-core/src/engine.rs:233-241`, `docs/sync-fences.md:157-160`)). The refusing code, `Presentation::check_submit`, is in a file not read. Not determined from the files read: its exact lines. Reading `crates/composition-core/src/presentation.rs` would settle it.
- Inferred: `ce_twoplane_ops` fills only `capabilities`, `check`, `commit` and `poll_event` (`ce_twoplane.c:253-258`, read from source), so the backend cannot say through this table that it waits for readiness. Whether the C ABI's backend table carries `waits_for_readiness`, `set_readiness`, `clear_readiness` and `readiness_failed` is not determined from the files read; the header and `composition-ffi` would settle it.

## 2. What could resolve a Pending token to signalled

- Today nothing in the twoplane flow does. No call in the code reports a token signalled on this backend. The only interrupt-context code is `vsync_cb` (`ce_twoplane.c:50-58`, registered through `set_vsync_callback`, `ce_twoplane.h:81-82`), and it handles latch counts, not content. There is no 2D-engine, DMA or completion hook in `ce_twoplane.[ch]`. Read from source (`backends/twoplane/ce_twoplane.c`, `backends/twoplane/ce_twoplane.h`).
- The core entry that resolves a token is `Engine::readiness_signalled(token)` (`engine.rs:269-280`): it marks every buffer pending on the token ready and, for a waiting backend, calls `clear_readiness` (`backend.rs:128-136`). Read from source (`crates/composition-core/src/engine.rs`).
- Where a signal would come from, inferred: the producer's completion path, such as a 2D-engine or DMA completion interrupt in the firmware that owns the producer. The integrator would have to add that hook. It would call into the engine, not the backend.
- Inferred constraint: the port says its calls come "from the engine's context only" (`ce_twoplane.h:90-91`, `:101-103`), and `vsync_cb` only counts and wakes (`ce_twoplane.c:50-58`). The existing pattern is that the interrupt sets state and wakes (`port->wake`, `ce_twoplane.h:95-99`) and the engine's thread acts. A completion interrupt would follow it: set a flag, wake the poller, and the poller's thread calls `readiness_signalled`. Whether the engine may be called from an interrupt is not determined from the files read.
- Two shapes, both inferred from `docs/sync-fences.md:210-218` (read from source) and neither present in code:
  - (a) The engine's client calls `finish_write_pending` with a token that indexes its own flag table, and `readiness_signalled` when the flag is set. The backend never sees a token (the non-waiting default; `commit` is not reached while the buffer is pending).
  - (b) The backend waits itself: `waits_for_readiness() == true`, `set_readiness`, and a flag poll in `poll_event`. This is new code in `ce_twoplane.c` and, if the C table has no such members, in the C ABI.
- The time-based end of Pending exists in the core: `Engine::set_readiness_timeout` and `advance_time` (`engine.rs:184-204`). It needs the client to call `advance_time` regularly. Read from source (`crates/composition-core/src/engine.rs`).

## 3. What Failed or TimedOut should do here: a proposal

What the core does, read from source (`crates/composition-core/src/engine.rs:282-314`, `crates/composition-core/src/backend.rs:138-150`, `crates/composition-core/src/readiness.rs:14-28`): on failure or timeout the buffer becomes `Failed` or `TimedOut` and is refused with `BufferNotReady` until `begin_write`. A submission a waiting backend still holds for it is reported `Dropped` (its buffers `Released`). "What is on screen stays". A late signal changes nothing.

Proposal, consistent with `docs/sync-fences.md:197-200` ("not displaying is preferable to displaying garbage"):

- **Drop the frame and keep the previous one on screen.** Do not disable the application plane, and do not flip the safety plane for the failed frame.
- **Non-waiting backend (shape (a)).** Nothing reaches `ce_twoplane_commit` for a pending or failed buffer: the engine refuses at present time with `BufferNotReady`, and `Engine::readiness(buffer)` says `Failed` or `TimedOut` (`engine.rs:250-259`). That is an observable refusal, and the previous frame stays because nothing was written. Inferred.
- **Waiting backend (shape (b)).** It must not write the planes for a frame whose token is pending. Inferred reasons:
  - `ce_twoplane_commit` writes the driver at once (`set_app_buffer` `:194`, `enable_app_plane` `:201`, `safety_flip` `:215`).
  - The driver contract is that "the writes of a commit reach the panel together at a frame start" (`ce_twoplane.h:15-17`, read from source), and the backend has no call to undo a write.
  - The capabilities set `replace_pending = 1`: "writes before a latch ride on the pending one" (`ce_twoplane.c:98-99`, read from source). An early write for a frame whose token later fails would reach the panel at the next frame start and could not be withdrawn.
  - So a waiting twoplane backend would hold the frame in the backend and write it only after the token signalled. On `readiness_failed(token)` it discards the held frame and never reports `CE_BACKEND_LATCHED` for it (`backend.rs:138-144`), and the engine reports `Dropped`.
- Not determined from the files read: whether holding a frame in the backend fits the AM62P single-owner commit rule (`docs/sync-fences.md:219-222` says the flag only changes when the backend commits; read from source), and whether the latch timeout should pause while a frame is held (`docs/sync-fences.md:343`). The timeout's size belongs to the timeout policy, not this file.

## 4. Can the flow tell submitted, latched and released apart (SoW §7)?

- **Submitted: yes.** `twoplane_commit` returning `CE_OK` records the submission as pending: `pending = true; pending_sub = submission; pending_count = hw->commit_count(dev)` (`ce_twoplane.c:225-228`, under the interrupt lock `:220`, `:229`; fields at `ce_twoplane.h:122-124`). Read from source (`backends/twoplane/ce_twoplane.c`).
- **Latched: yes.** `note_latch` (`ce_twoplane.c:40-48`) moves the pending submission to `latched` when `hw->latched_count(dev)` has reached `pending_count` (wrap-safe compare, `:31-34`). It runs in `vsync_cb` (`:55`), in `commit` before the pending slot is replaced (`:225`) and in `poll_event` (`:240`, `:247`). `poll_event` reports it as `CE_BACKEND_LATCHED` with the submission id (`:243-246`). A commit made while a latch is unreported is refused with `CE_ERR_BACKEND_BUSY` (`:163-172`). Read from source (`backends/twoplane/ce_twoplane.c`). That `latched_count` follows the hardware is the driver's job; the files read hold no board result for it (read from source (`docs/twoplane-backend.md:55`, `:71`)).
- **Dropped (replaced before its latch): silent in the backend.** A new commit overwrites `pending_sub` without reporting the old one (`ce_twoplane.c:226-228`), unless the old one latched in the meantime (`:225`). The engine derives `Dropped` (read from source (`docs/sync-fences.md:37-41`, `crates/composition-core/src/backend.rs:74-82`)).
- **Released: not by the backend.** `BackendEvent` has `Latched`, `DeviceLost` and `CapabilitiesChanged` only (`backend.rs:33-46`), and the twoplane backend reports only `CE_BACKEND_LATCHED` (`ce_twoplane.c:243-246`). The engine derives `Released` from the latch of the submission that replaced the buffer (read from source (`docs/sync-fences.md:37-41`)). The earlier-release event of `docs/sync-fences.md:165-171` is a proposal and is not in `backend.rs`. So released is a separate event in the engine's stream but never earlier than the replacing latch. Inferred: nothing on this backend could report an earlier release, because the driver table has no call that says a plane stopped scanning a buffer (`ce_twoplane.h:67-83`).
- Records carry a frame number, `seq`, "reported back as shown" (`ce_twoplane.h:46`, `:57`; `ce_twoplane.c:181`, `:198`). How it is reported to a producer is not determined from the files read; the firmware that owns `lookup` would settle it.

## Summary

| Question | Answer |
| --- | --- |
| 1 Ready today | `Engine::finish_write`, the producer's word. Refusal is in the core (`BufferNotReady`), none in the backend. Core refusal lines: not determined from the files read |
| 2 Resolve Pending | No such point in the twoplane code. A completion interrupt would have to be added in the producer's firmware and call `readiness_signalled` from the engine's thread (inferred) |
| 3 Failed / TimedOut | Drop, keep the previous frame (proposal). A waiting backend must hold its writes until signalled (inferred) |
| 4 Submitted / latched / released | Submitted and latched: yes, in the backend. Released: only derived by the engine, at the replacing latch |
