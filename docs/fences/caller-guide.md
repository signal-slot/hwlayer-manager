# Caller guide: adopting readiness tokens

For code that calls `composition_core::Engine`: how to move from
`finish_write` (a promise that the content is complete) to
`finish_write_pending` (a `ReadyToken` that names what the content waits for).

Evidence tags used here:

- **read from source**: stated by the code or its doc comments in
  `crates/composition-core/src/readiness.rs`, `engine.rs`, `backend.rs`,
  `presentation.rs` and `crates/composition-drm/src/fence.rs`, and by
  [sync-fences.md](../sync-fences.md). Nothing was run for this guide.
- **host**: shown by a test that runs with `cargo test --workspace` (fake
  backend, recorded topologies). This guide cites no such test result; where
  a statement could be checked that way it is tagged *read from source*.

This guide makes no hardware claim and no claim about milestones M1 to M3.
Whether any display driver honours an acquire fence is not covered here.

## 1. From a promise to a token

*read from source* (`engine.rs`). Today a producer that has finished drawing
calls:

```rust
engine.begin_write(buffer)?;          // buffer is idle -> being drawn
// ... the producer draws; the content is complete when this returns ...
engine.finish_write(buffer)?;         // promise: complete now
```

A producer whose writes complete later (a GPU job, a DMA transfer) hands the
buffer over with a token instead:

```rust
use composition_core::ReadyToken;

engine.begin_write(buffer)?;
// ... queue the job; the glue picks a token for it ...
engine.finish_write_pending(buffer, ReadyToken(job_id))?;
```

Signatures, *read from source* (`engine.rs`, `readiness.rs`):

```rust
pub fn finish_write(&mut self, buffer: BufferId) -> Result<(), Error>;
pub fn finish_write_pending(&mut self, buffer: BufferId, token: ReadyToken)
    -> Result<(), Error>;
pub struct ReadyToken(pub u64);
```

What the token is, *read from source*: an opaque `u64`. The core stores it
and compares it for equality; it never interprets it. The producer-side glue
chooses it, and only the backend that waits for it knows its meaning (a
`sync_file` descriptor number on Linux, an index into a flag table on an
MCU). Several buffers may share one token.

`finish_write` stays as it is, *read from source* (`engine.rs`: "the same
without a token"). A caller that does not use tokens changes nothing.

Choosing which to call:

| The content when you hand the buffer over | Call |
|---|---|
| already complete | `finish_write` |
| complete once something signals, and you can name it | `finish_write_pending` |

## 2. Reporting the outcome

*read from source* (`engine.rs`). The token stays pending until you say how it
ended, or until the timeout of section 3 does.

```rust
pub fn readiness_signalled(&mut self, token: ReadyToken) -> usize;
pub fn readiness_failed(&mut self, token: ReadyToken) -> Result<usize, Error>;
pub fn readiness(&self, buffer: BufferId) -> Option<ReadinessState>;
```

When to call which:

- **`readiness_signalled(token)`**: the thing the token names completed
  normally (the job finished, the fence signalled). Every buffer pending on the
  token becomes plainly ready. The return value is the number of buffers that
  were pending on it. A token that matches none changes nothing and returns 0.
- **`readiness_failed(token)`**: the thing will never complete (the job
  errored, the device reset). Every buffer pending on it becomes
  `ReadinessState::Failed(token)` and is refused for display until it is
  written again. A submission that a waiting backend still holds for such a
  buffer is reported as `DisplayEvent::Dropped`, and the buffers nothing else
  uses as `DisplayEvent::Released`. What is on screen stays. Returns the number
  of buffers affected; 0 changes nothing.
- It fails with `PresentError::EventQueueFull`, changing nothing, if the
  events do not fit. Drain the queue with `poll_event` and call it again.
- **Late reports**: a `readiness_signalled` that arrives after the failure or
  the timeout changes nothing; it does not make the buffer ready.
- **Recovery**: calling `begin_write` on the buffer forgets its token,
  whatever its state. So does `unregister_buffer`.

`Engine::readiness(buffer)` returns `None` for a buffer with no token
(unregistered, writable, finished without a token, or signalled), and
otherwise `ReadinessState::Pending`, `Failed` or `TimedOut`, each carrying the
token (`token()`, `is_pending()`). A failed or timed-out buffer reports
`BufferState::Ready` from `buffer_state` once nothing uses it, so use
`readiness` to tell why it is refused.

## 3. The readiness timeout

*read from source* (`engine.rs`):

```rust
pub fn set_readiness_timeout(&mut self, timeout: Option<u64>);
pub fn advance_time(&mut self, now: u64);
```

- The default is `None`: a pending token waits forever.
- With `Some(timeout)`, a buffer still pending `timeout` ticks after it was
  finished counts as failed: `ReadinessState::TimedOut(token)`, with the same
  effects as `readiness_failed`.
- The engine has no clock. Ticks are whatever you pass to `advance_time`
  (milliseconds, vsync counts); the values must not decrease. The age is
  counted from the latest time given before the write was finished, so call
  `advance_time` before `finish_write_pending` if the age matters.
- The check runs inside `advance_time`. Call it before `poll_event`.
- If the events of a timeout do not fit in the queue, the rest waits for the
  next `advance_time` call.

## 4. What the caller sees

*read from source* (`presentation.rs`, `backend.rs`, `engine.rs`). Two cases,
by the backend:

**A backend that does not wait** (`DisplayBackend::waits_for_readiness`
returns `false`, the default). A frame that shows a buffer whose readiness is
pending is refused, by `validate`, `commit` or `present`, with
`Error::Present(PresentError::BufferNotReady(buffer))`. Nothing is submitted.
The caller's loop is: call `readiness_signalled` when the token signals, then
present again.

```rust
match engine.present(&frame) {
    Ok(submission) => { /* wait for DisplayEvent::Presented */ }
    Err(Error::Present(PresentError::BufferNotReady(buffer))) => {
        // Pending, failed or timed out: engine.readiness(buffer) says which.
    }
    Err(other) => { /* other refusal */ }
}
```

**A backend that waits** (`waits_for_readiness` returns `true`). The frame is
accepted while the token is pending. Before each check and commit the engine
gives the backend the token with `DisplayBackend::set_readiness`; a backend
that cannot wait for the token must refuse it with `BackendError::Rejected`
(that is the default). The backend must never let the hardware latch the
commit before the token signals. The engine treats the latch as proof that the
content was complete, so `DisplayEvent::Presented` for such a frame means the
backend waited.

Either way, a buffer whose token failed or timed out is refused with
`BufferNotReady` until `begin_write` clears it. If a waiting backend already
held a submission for it, you get `DisplayEvent::Dropped { output, submission }`
followed by `DisplayEvent::Released { buffer }` for buffers nothing else
shows.

Summary:

| Situation | Caller sees |
|---|---|
| pending, backend does not wait | `PresentError::BufferNotReady` from the frame |
| pending, backend waits | frame accepted; `Presented` after the backend's wait |
| failed or timed out, no submission held | `BufferNotReady` until `begin_write` |
| failed or timed out, submission held by a waiting backend | `Dropped`, then `Released` |
| signalled | buffer plainly ready; a later frame passes |

## 5. The DRM backend and acquire fences

*read from source* (`crates/composition-drm/src/fence.rs`).

The DRM backend takes a `sync_file` descriptor per imported buffer:

```rust
// DrmBackend
pub fn set_acquire_fence(&mut self, buffer: BufferId, fence: OwnedFd)
    -> io::Result<()>;
pub fn clear_acquire_fence(&mut self, buffer: BufferId) -> Option<OwnedFd>;
pub fn acquire_fence(&self, buffer: BufferId) -> Option<BorrowedFd<'_>>;

// FenceTable, kept by the backend
pub fn set_acquire_fence(&mut self, buffer: BufferId, fence: OwnedFd)
    -> Option<OwnedFd>;
```

`FenceTable::set_acquire_fence` returns the fence it replaces. The
`DrmBackend` method wraps it and fails with `io::ErrorKind::NotFound` if the
buffer is not imported. It replaces and closes an earlier fence. It does not
check that the descriptor is a `sync_file`; the kernel does at the check or
commit.

What the backend does with it:

- Every atomic request that shows the buffer on a plane sets that plane's
  `IN_FENCE_FD` to the descriptor. The kernel holds the scanout until the
  fence signals.
- A `TEST_ONLY` check passes a duplicate of the descriptor. The real commit
  still has the backend's own.
- After a successful commit the backend closes its descriptor. The fence
  applies to that commit only; a later frame showing the buffer is not fenced
  unless you attach a new fence. After a failed commit the descriptor is kept,
  so a retry is fenced too.
- `OUT_FENCE_PTR` is requested on every real commit (`Purpose::Commit`)
  for an output whose CRTC lists it (`output_out_fence_supported`), and
  never on a test-only `Check` (host). `require_out_fence` does not switch
  it on; it only turns a CRTC without the property into a refusal
  (`BackendError::Rejected`) (host). The backend keeps at most one out-fence
  per output and closes it at that commit's page-flip unless you take it
  with `take_out_fence` first (host). Page-flip events remain the latch.

### Where the driver lacks `IN_FENCE_FD`

- The property is looked up by name, optionally, per plane, when the backend
  is created. `DrmBackend::plane_in_fence_supported(plane)` reports it.
- A frame that puts a buffer *with an acquire fence* on a plane *without*
  `IN_FENCE_FD` is refused with `BackendError::Rejected` by both `check` and
  `commit`, before the kernel is asked, so the planner can try another
  plane. The fence is never silently dropped.
- A buffer without an acquire fence is unaffected on any plane.
- If the kernel refuses a request that passes when tested without the fences
  (for example `EINVAL` for a descriptor that is not a `sync_file`), the error
  is `BackendError::Platform` with the `errno`, not `Rejected`. Other errors
  use the backend's usual mapping; a lost device is still `DeviceLost`.

### How this connects to the core token

*read from source*: in the tree this guide was written against,
`crates/composition-drm/src/lib.rs` does not implement
`DisplayBackend::waits_for_readiness` or `set_readiness` (grep finds neither),
so `DrmBackend` takes the default `false`. A caller using a `ReadyToken`
with `DrmBackend` therefore gets `BufferNotReady` while the token is pending,
and the acquire-fence API above is a separate, direct call on the backend.
Joining the two (the backend honouring core tokens with acquire fences) is a
separate item that has not merged; once it does, this section needs updating.
Do not rely on it before then.

## 6. Not covered yet

The C ABI for tokens (`composition-ffi`, `composition_engine.h`) is still
being written and is not described here. It will be covered in this guide
later.
