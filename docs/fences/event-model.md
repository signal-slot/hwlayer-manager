# SoW §7 events (submitted, latched, released) and the engine events

This note maps the three events SoW §7 asks for onto what the engine and its
backends emit today and after the fence work (docs/sync-fences.md §3).
Nothing here was run. No board was used. Nothing is claimed for M1 to M3.
Any timing is *not measured*.

Tags on every statement:

- **read from source (repository file)**: a statement about a file of this
  repository, cited as `file:line` at the commit this note was written on.
- **host**: shown by a host test of this repository. This note ran no test.
- **inferred**: reasoned from the above, not seen to happen.

Files read: SoW.md; docs/sync-fences.md; in `crates/composition-core/src`
`presentation.rs`, `engine.rs`, `readiness.rs`; and
`crates/composition-drm/src/fence.rs`. Paths below without a directory are in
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
| submitted (accepted) | `Engine::commit` returns `Ok(SubmissionId)` (`engine.rs:411`). No `DisplayEvent` is emitted. Buffer state becomes `BufferState::Submitted` (`presentation.rs:59`, `presentation.rs:268`). The trace records `TraceEvent::Commit` (`engine.rs:414`). | The commit return value. Its doc says success means the hardware accepted the frame "nothing more" (`engine.rs:404`). Read from source (repository file). | Not in the event queue: a client that only polls `poll_event` (`engine.rs:548`) never sees it (inferred). A refused submit is an error return (`PresentError::BufferNotReady`, `readiness.rs:12`), not an event. |
| latched / presented | `DisplayEvent::Presented { output, submission }` (`presentation.rs:68`), emitted in `Presentation::latched` (`presentation.rs:577`, emit at `presentation.rs:607`), reached from `Engine::latched` (`engine.rs:598`). Buffer state becomes `Scanning`. | `BackendEvent::Latched` taken from the backend inside `commit` (`engine.rs:482`, `engine.rs:489`) or in `apply_backend_event` (`engine.rs:583`). For the DRM backend that is the page-flip event: "Page-flip events stay the latch" (`crates/composition-drm/src/fence.rs:79`). Read from source (repository file). How `lib.rs` turns page-flip or vblank into `Latched` was not read. | The latch is a page-flip or vblank event today, not a fence signal. `DisplayEvent::LatchTimeout` (`presentation.rs:663`) reports an overdue latch once and changes no state. A latch matching no submission is reported apart (`PresentError::UnexpectedLatch`, `engine.rs:491`). A latch can arrive during `commit` and is then recorded after the submission (`engine.rs:465` to `engine.rs:516`). |
| released | `DisplayEvent::Released { buffer }` (`presentation.rs:82`), emitted per buffer after `Presented` (`presentation.rs:571`) and after a `Dropped` or device loss (`presentation.rs:617`, `presentation.rs:646`, `presentation.rs:734`). | Derived by the core from the replacing latch: a latch is a `Presented` plus a `Released` per buffer of the frame it replaces (`presentation.rs:500`). No backend reports a release. Read from source (repository file). | Never earlier than the replacing latch (inferred from `presentation.rs:500`). No release fence is exported: `fence.rs:68` to `fence.rs:81` says the out-fence is never requested and a release fence for a producer is not implemented. |
| dropped (SoW:227) | `DisplayEvent::Dropped { output, submission }` (`presentation.rs:75`), emitted on a replaced pending submission (`presentation.rs:560`), a withdrawn one (`presentation.rs:379`), device loss (`presentation.rs:631`). | The core, on a replacing commit, a layer removal, device loss, or a readiness failure (`readiness.rs:24`). Read from source (repository file). | Followed by `Released` for buffers nothing else uses. |

The engine traces a readiness-failure withdrawal with `DropReason::Replaced`
(`engine.rs:312`, read from source (repository file)), so the trace does not
tell a replaced frame from a failed-readiness frame (inferred; `trace.rs`
was not read).

## (b) Where pending, failed and timed-out readiness appears

States: `Pending`, `Failed`, `TimedOut` (`readiness.rs:185` to `readiness.rs:191`).
Rules: `readiness.rs:1` to `readiness.rs:28`. All read from source
(repository file).

| Readiness | In the event stream | Tag |
| --- | --- | --- |
| Pending, backend does not wait | No event. `check_submit` refuses with `BufferNotReady` before a submission exists, so there is no submitted, latched or dropped for it. | read from source (repository file): `readiness.rs:12`, `engine.rs:237` |
| Pending, backend waits (`waits_for_readiness`) | Accepted: `commit` returns a `SubmissionId`, state `Submitted`. `Presented` follows after the backend latches; "it waited, so the content was complete" (`readiness.rs:18`). No event marks "waiting on a fence". | read from source (repository file); absence of a waiting event inferred |
| Signalled (`engine.rs:269`) | No event. The buffer is plainly ready; the backend is told to forget the token (`engine.rs:262`). | read from source (repository file) |
| Failed (`engine.rs:295`) or timed out (`engine.rs:184` to `engine.rs:193`) | Buffer refused until written again. A submission a waiting backend holds is withdrawn as `Dropped`, then `Released` (`readiness.rs:24`, `engine.rs:299` to `engine.rs:314`). With no held submission nothing is queued; the failure shows through `Engine::readiness` (`engine.rs:257`) returning `Failed` or `TimedOut` and through the next submit's `BufferNotReady`. | read from source (repository file); "nothing queued" case inferred |
| Signal after failure or timeout | Changes nothing (`readiness.rs:28`). | read from source (repository file) |

Inferred: a failed or timed-out token with a held submission is observable as
`Dropped`. A pending token with a non-waiting backend, and a failed token
with no held submission, are observable only as a refusal or a state query.
The DRM mapping of fence errors to `BackendError::Platform`
(`fence.rs:35` to `fence.rs:41`) concerns commit errors, not these events
(read from source (repository file)).

## (c) What "released" needs that does not exist yet

Inferred unless a line is cited.

- Today release is tied to the replacing latch (`presentation.rs:500`, read
  from source (repository file)). If a backend knew earlier that the hardware
  stopped reading a buffer, the producer would still wait for the latch.
- docs/sync-fences.md §3.1 proposes an optional backend-reported release
  (`BackendEvent::Released`) and a release token handed to the producer, the
  engine releasing at the earlier event and never twice (read from source
  (repository file)). The `commit` loop at `engine.rs:477` to `engine.rs:504`
  handles `Latched` and `DeviceLost`; no release event appears there.
- A Linux release fence would be the CRTC `OUT_FENCE_PTR` fd. It is
  discovered but never requested, because owning the returned descriptor
  needs `unsafe` the crate forbids (`fence.rs:68` to `fence.rs:81`, read
  from source (repository file)).
- Without a release fence, the only release signal is the next frame's latch:
  when frame N+1 latches, frame N's buffers are free. A producer cannot reuse
  a buffer while N+1 is still pending, even if the hardware has let go.
- `fence.rs:79` to `fence.rs:80` says the out-fence "would signal at the same
  point" as the page-flip event (§3.2). No test read here shows it. It is
  *not measured* and is an open question below.

## (d) Open questions

For plan #453 (i.MX95 in-fence check; this note says nothing about that
board):

1. Is the page-flip event delivered before, with or after the out-fence
   signal on that board? *Not measured* (docs/sync-fences.md §7 asks it).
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

- `backend.rs` (the `BackendEvent` definition) and
  `crates/composition-drm/src/lib.rs` (page-flip and vblank to `Latched`):
  outside the file list, not read.
- `trace.rs` was not read; trace statements come from `engine.rs` only.
- No test was run; no `host` claim is made.
