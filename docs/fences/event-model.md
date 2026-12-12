# SoW §7 events (submitted, latched, released) and the engine events

This note maps the three events SoW §7 asks for onto what the engine and its
backends emit today, including the `OUT_FENCE_PTR` request that
`composition-drm` now makes (docs/sync-fences.md §3.2). Citations were
refreshed against main at commit 5c8ccd6. This note ran no test. No board was
used and no vkms run is recorded in the repository for the out-fence. Nothing
is claimed for M1 to M3. Any timing is *not measured*. <!-- claims-ok -->

Tags on every statement:

- **read from source (repository file)**: a statement about a file of this
  repository, cited as `file:line` at the commit this note was written on.
- **host**: shown by a host test of this repository (named). This note ran
  no test.
- **inferred**: reasoned from the above, not seen to happen.

Files read: SoW.md; docs/sync-fences.md; in `crates/composition-core/src`
`presentation.rs`, `engine.rs`, `readiness.rs`; and in
`crates/composition-drm/src` `fence.rs`, `outfence.rs` and the page-flip loop
of `lib.rs`. Paths below without a directory are in
`crates/composition-core/src`. See "Not covered" for what was left out.

## SoW §7 text

SoW.md:226 asks to distinguish "accepted/submitted, latched/presented, and
released" events; SoW.md:227 asks to make dropped or overwritten pending
frames observable; SoW.md:323 lists `validate`, `commit`, `latched`,
`released` and dropped frames as trace entries (read from source
(repository file)).

## (a) One row per SoW §7 event

| SoW §7 event | Carried today by | Source of the event | Gaps |
| --- | --- | --- | --- |
| submitted (accepted) | `Engine::commit` returns `Ok(SubmissionId)` (`engine.rs:425`). No `DisplayEvent` is emitted. Buffer state becomes `BufferState::Submitted` (`presentation.rs:59`, `presentation.rs:268`). The trace records `TraceEvent::Commit` (`engine.rs:428`). | The commit return value. Its doc says success means the hardware accepted the frame "nothing more" (`engine.rs:418`). Read from source (repository file). | Not in the event queue: a client that only polls `poll_event` (`engine.rs:562`) never sees it (inferred). A refused submit is an error return (`PresentError::BufferNotReady`, `presentation.rs:116`), not an event. |
| latched / presented | `DisplayEvent::Presented { output, submission }` (`presentation.rs:68`), emitted in `Presentation::latched` (`presentation.rs:585`, emit at `presentation.rs:615`), reached from `Engine::latched` (`engine.rs:641`). Buffer state becomes `Scanning`. | `BackendEvent::Latched` taken from the backend inside `commit` (`engine.rs:496` to `engine.rs:499`, `engine.rs:503`) or in `apply_backend_event` (`engine.rs:626`). For the DRM backend that is the page-flip event: "Page-flip events stay the latch" (`crates/composition-drm/src/fence.rs:79`; `crates/composition-drm/src/outfence.rs:31`). `lib.rs` reads `Event::PageFlip` (`crates/composition-drm/src/lib.rs:1037`), takes the output's pending submission, and queues `BackendEvent::Latched` (`crates/composition-drm/src/lib.rs:1060`); it also closes the output's held out-fence there (`crates/composition-drm/src/lib.rs:1055`). Read from source (repository file). | The latch is a page-flip or vblank event today, not a fence signal. `DisplayEvent::LatchTimeout` (`presentation.rs:673`, emitted at `presentation.rs:682`) reports an overdue latch once and changes no state. A latch matching no submission is reported apart (`PresentError::UnexpectedLatch`, `presentation.rs:128`, raised at `engine.rs:505`). A latch can arrive during `commit` and is then recorded after the submission (`engine.rs:477` to `engine.rs:533`). |
| released | `DisplayEvent::Released { buffer }` (`presentation.rs:82`), emitted per buffer after `Presented` (`presentation.rs:615` to `presentation.rs:618`, through `release_unused` at `presentation.rs:739`) and after a `Dropped` or device loss (`presentation.rs:654`, `presentation.rs:742`). | Derived by the core from the replacing latch: a latch is a `Presented` plus a `Released` per buffer of the frame it replaces (`presentation.rs:505` to `presentation.rs:510`). No backend reports a release. Read from source (repository file). | Never earlier than the replacing latch (inferred from `presentation.rs:505` to `presentation.rs:510`). The engine exports no release fence. The DRM backend now requests `OUT_FENCE_PTR` on real commits where the CRTC lists it and keeps the descriptor until the commit's page-flip event (`crates/composition-drm/src/outfence.rs:7` to `outfence.rs:27`, `crates/composition-drm/src/fence.rs:68` to `fence.rs:80`), but the core knows nothing of it; a producer gets it only through `DrmBackend::take_out_fence` (`crates/composition-drm/src/outfence.rs:209`) via `Engine::backend_mut()`. The `Released` event is still derived from the replacing latch (read from source (repository file)). |
| dropped (SoW:227) | `DisplayEvent::Dropped { output, submission }` (`presentation.rs:75`), emitted on a replaced pending submission (`presentation.rs:568`), a withdrawn one (`presentation.rs:379`), device loss (`presentation.rs:639`). | The core, on a replacing commit, a layer removal, device loss, or a readiness failure (`readiness.rs:24`). Read from source (repository file). | Followed by `Released` for buffers nothing else uses. |

The engine traces a readiness-failure withdrawal with `DropReason::Replaced`
(`engine.rs:326`, read from source (repository file)), so the trace does not
tell a replaced frame from a failed-readiness frame (inferred; only the `DropReason` definition, `trace.rs:26`, was read).

## (b) Where pending, failed and timed-out readiness appears

States: `Pending`, `Failed`, `TimedOut` (`readiness.rs:209` to `readiness.rs:215`).
Rules: `readiness.rs:1` to `readiness.rs:28`. All read from source
(repository file).

| Readiness | In the event stream | Tag |
| --- | --- | --- |
| Pending, backend does not wait | No event. `check_submit` refuses with `BufferNotReady` before a submission exists, so there is no submitted, latched or dropped for it. | read from source (repository file): `readiness.rs:12`, `engine.rs:237`, `presentation.rs:487` |
| Pending, backend waits (`waits_for_readiness`) | Accepted: `commit` returns a `SubmissionId`, state `Submitted`. `Presented` follows after the backend latches; "it waited, so the content was complete" (`readiness.rs:18`). No event marks "waiting on a fence". | read from source (repository file); absence of a waiting event inferred |
| Signalled (`engine.rs:269`) | No event. The buffer is plainly ready; the backend is told to forget the token (`engine.rs:262`). | read from source (repository file) |
| Failed (`engine.rs:295`) or timed out (`engine.rs:184` to `engine.rs:193`) | Buffer refused until written again. A submission a waiting backend holds is withdrawn as `Dropped`, then `Released` (`readiness.rs:24`, `engine.rs:299` to `engine.rs:327`). With no held submission nothing is queued; the failure shows through `Engine::readiness` (`engine.rs:257`) returning `Failed` or `TimedOut` and through the next submit's `BufferNotReady`. | read from source (repository file); "nothing queued" case inferred |
| Signal after failure or timeout | Changes nothing (`readiness.rs:28`). | read from source (repository file) |

Inferred: a failed or timed-out token with a held submission is observable as
`Dropped`. A pending token with a non-waiting backend, and a failed token
with no held submission, are observable only as a refusal or a state query.
The DRM mapping of fence errors to `BackendError::Platform`
(`crates/composition-drm/src/fence.rs:35` to `fence.rs:43`) concerns commit errors, not these events
(read from source (repository file)).

## (c) What "released" needs that does not exist yet

Inferred unless a line is cited.

- Today release is tied to the replacing latch (`presentation.rs:505` to
  `presentation.rs:510`, read
  from source (repository file)). If a backend knew earlier that the hardware
  stopped reading a buffer, the producer would still wait for the latch.
- docs/sync-fences.md §3.1 proposes an optional backend-reported release
  (`BackendEvent::Released`) and a release token handed to the producer, the
  engine releasing at the earlier event and never twice (read from source
  (repository file)). The `commit` loop at `engine.rs:490` to `engine.rs:522`
  handles `Latched` and `DeviceLost`; no release event appears there.
- A Linux release fence would be the CRTC `OUT_FENCE_PTR` fd. The backend
  now requests it on every real commit (never on `TEST_ONLY`) for an output
  whose CRTC lists the property, and adopts the returned descriptor into an
  `OwnedFd` through `composition-fd`, so the crate stays
  `#![forbid(unsafe_code)]` (`crates/composition-drm/src/fence.rs:68` to
  `fence.rs:80`; `crates/composition-drm/src/outfence.rs:11` to
  `outfence.rs:27`; read from source (repository file)). Requests on the
  recorded topologies are shown by host tests
  (`crates/composition-drm/tests/fence_out_request.rs`:
  `a_real_commit_requests_out_fence_ptr_on_every_crtc_that_lists_it`,
  `a_check_never_requests_out_fence_ptr`,
  `a_crtc_without_out_fence_ptr_gets_no_request`; host). What the kernel
  returns for it is shown by no run recorded in this repository.
- The backend keeps at most one out-fence per output. It is closed when that
  commit's page-flip event is read (`crates/composition-drm/src/lib.rs:1055`,
  `crates/composition-drm/src/outfence.rs:166`) unless the caller took it
  earlier with `take_out_fence` (`outfence.rs:209`). The core emits
  `Presented` and `Released` from the same latch, so a producer that wants
  the fence as a release signal must take it before the engine dispatches
  that latch (read from source (repository file)).
- The out-fence of commit N is for commit N's configuration. Whether it
  signals when N's buffers are scanned out, which is when N-1's buffers are
  free, is inferred from `crates/composition-drm/src/outfence.rs:31`, not
  shown.
- The engine does not use the out-fence: no event, state or trace entry
  depends on it. `Released` stays the replacing latch, so a producer is not
  told earlier than before unless the caller passes the descriptor on
  itself (inferred).
- Without a release fence, the only release signal is the next frame's latch:
  when frame N+1 latches, frame N's buffers are free. A producer cannot reuse
  a buffer while N+1 is still pending, even if the hardware has let go.
- `crates/composition-drm/src/fence.rs:79` to `fence.rs:80` and
  `crates/composition-drm/src/outfence.rs:31` say the out-fence "signals at
  the same point" as the page-flip event (§3.2). No host test shows it, and
  no vkms run is recorded. It is *not measured* and is an open question <!-- claims-ok -->
  below.

## (d) Open questions

For plan #453 (i.MX95 in-fence check; this note says nothing about that
board):

1. Is the page-flip event delivered before, with or after the out-fence
   signal on that board? *Not measured* (docs/sync-fences.md §7 asks it). <!-- claims-ok -->
2. Should the check record submitted, latched and fence signal as three
   separate timestamps? A trace entry exists for commit (`engine.rs:414`)
   but none for a fence signal (inferred).
3. Does a nonblocking commit with an in-fence latch only after the fence
   signals? Unknown from this note.

For plan #470 (WP5):

4. Should a `Submitted` variant join `DisplayEvent` so SoW §7's "submitted"
   is in the queue and not only a return value?
5. Should `DropReason` get a readiness variant (`engine.rs:312`)?
6. Should `LatchTimeout` be suspended while a frame waits on an acquire
   fence (docs/sync-fences.md §7)? Today it is reported once per submission
   regardless (`presentation.rs:663`).
7. A failure with no held submission queues no event. Is a readiness-failed
   event wanted?

## Not covered

- `backend.rs` (the `BackendEvent` definition) was not read. Of
  `crates/composition-drm/src/lib.rs` only the page-flip loop
  (`lib.rs:1037` to `lib.rs:1066`) was read; vblank handling and the commit
  path (`lib.rs:1320`, `lib.rs:1360`) were not.
- `trace.rs` was read only at the `DropReason` definition.
- No test was run for this note. The `host` claims rest on the test names
  given; they were not re-run here. No vkms run is claimed.
