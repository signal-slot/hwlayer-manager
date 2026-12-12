# Readiness timeout and fence error policy

Status: design note, host-only. Tags: **read from source (file)**, **host**,
**inferred**. No hardware, timing or M1-M3 claim is made. Any number is
"not measured". Sources read: `docs/sync-fences.md` §3.1, §3.2, §7; <!-- claims-ok -->
`crates/composition-core/src/readiness.rs`; the readiness parts of
`crates/composition-core/src/engine.rs`; `crates/composition-drm/src/fence.rs`;
`docs/fences/vkms-source.md`, `docs/fences/imx95-dpu-source.md` (timeout,
never-signal and error lines only). See "Not covered" at the end.

## (a) Current state

| Statement | Where | Tag |
|---|---|---|
| The core has no clock. The client passes time with `advance_time(now)`, in ticks of its choice. | `engine.rs:172-176` | read from source (engine.rs) |
| The readiness timeout is off by default (`None`) and is set with `set_readiness_timeout`. Each entry records the tick at which it was finished with a token. | `engine.rs:60,97,202`; `readiness.rs:72` | read from source (engine.rs, readiness.rs) |
| So the **caller** decides when a token has timed out (by choosing the timeout and calling `advance_time`). The backend can decide earlier by reporting the token failed. The core compares ticks only. | `engine.rs:184-193`; `readiness.rs:177-183` (`expired`: pending and `now - since >= timeout`) | read from source (engine.rs, readiness.rs) |
| `readiness_failed(token)` turns each buffer pending on the token into `Failed`. The timeout does the same with `TimedOut`, through the same path (`fail_readiness`). | `engine.rs:295-314`; `readiness.rs:163-175` | read from source (engine.rs, readiness.rs) |
| Effect on submit: a `Failed` or `TimedOut` buffer is refused with `PresentError::BufferNotReady` until it is written again (`begin_write`) or unregistered. A late signal changes nothing. | `engine.rs:269-273`, `284-286`; `readiness.rs:14-28` | read from source (engine.rs, readiness.rs) |
| Effect on events: a submission still waiting for its latch that shows such a buffer is reported `DisplayEvent::Dropped`, and buffers nothing else uses are `Released`. What is on screen stays. | `engine.rs:286-291`; `readiness.rs:22-24` | read from source (engine.rs, readiness.rs) |
| If the event queue is full, `readiness_failed` returns `EventQueueFull` and changes nothing; the timeout loop stops and retries on the next `advance_time`. | `engine.rs:293-294`, `189-191` | read from source (engine.rs) |
| A backend that waits for readiness gets `set_readiness` before check/commit and `readiness_failed` / `clear_readiness` on failure or signal. | `engine.rs:305-307`, `318-321`, `457-462` | read from source (engine.rs) |
| DRM backend: it sets no timeout. A fence the kernel rejects as bad is `BackendError::Platform(errno)`; a fenced buffer on a plane without `IN_FENCE_FD` is `Rejected`; other errors use the usual mapping (`DeviceLost` stays). The descriptor is closed after a successful commit and kept after a failed one. No new error variant. | `fence.rs:21-25`, `29-42` | read from source (fence.rs) |
| The core DRM helper waits on an in-fence with no timeout, so a never-signalled fence blocks a blocking commit. The i.MX95 DPU driver adds no wait of its own. | `imx95-dpu-source.md:27`, citing core `drm_atomic_helper.c:1636-1650` | read from source (imx95-dpu-source.md, which itself reads the kernel) |
| An in-fence that signals with an error would make a blocking commit fail; the ioctl return value is not traced. | `vkms-source.md:160-162` | read from source (vkms-source.md), marked untraced there |
| Unit tests cover a late signal after failure and expiry by finishing time. | `readiness.rs:223-246` | host |

Gap (inferred): a token already handed to the kernel as `IN_FENCE_FD` is
outside the core's wait. Whether the core timeout can recover a stuck
non-blocking commit depends on the backend reporting the token failed and on
what the kernel does with the pending commit. No file read here says.

## (b) Policy options

SoW §7 requirement: "no scanout of a partially rendered/unready buffer".

1. **Caller-driven deadline** (today's mechanism). The client sets
   `set_readiness_timeout` and calls `advance_time`; on expiry the buffer is
   refused and any held submission is `Dropped`. Maps to §7: the buffer is
   not shown after expiry. Weakness (inferred): when the backend does not
   wait for readiness, the token only gates the submit check, so the
   deadline matters only before submit. Tags: read from source (engine.rs)
   for the mechanism, inferred for the weakness.
2. **Backend-driven wait with a bounded timeout.** The backend reports
   `readiness_failed` when its own bounded wait expires; the core then
   behaves as in option 1. Maps to §7: same refusal, and it also covers a
   fence already given to the kernel. The limit is not defined by any file
   read: not measured. Tag: inferred (the entry point <!-- claims-ok -->
   `Engine::readiness_failed` is read from source).
3. **Drop the frame** (current behaviour on failure). The submission is
   `Dropped`, the buffer is refused until rewritten. Maps to §7: nothing
   partial is scanned out. Cost (inferred): the producer must write again to
   get a frame shown.
4. **Keep the previous buffer on screen.** This is what "what is on screen
   stays" already means in the core (`engine.rs:290-291`); a failed buffer
   never replaces the shown one. Maps to §7, and matches sync-fences §3.2
   ("not displaying is preferable to displaying garbage"). Tags: read from
   source (engine.rs, sync-fences.md).

Options 3 and 4 are not alternatives in the core: a dropped frame leaves
the previous buffer in place (inferred from the two cited lines). The real
choice is who owns the deadline.

## (c) Recommendation (inferred)

- Keep failure semantics as they are: failed or timed out means refused and
  dropped, previous buffer stays. No core change is proposed.
- Use both deadlines: the caller sets a readiness timeout as the outer bound
  (the only one that works for backends that do not wait), and a waiting
  backend reports `readiness_failed` earlier when it knows (fence signalled
  with an error, or its own bounded wait expired).
- Do not rely on the kernel for the bound: the core helper's fence wait has
  no timeout (`imx95-dpu-source.md:27`), so a blocking commit with a
  possibly never-signalling fence must not be issued; use non-blocking
  commits for fenced frames.
- Never map a fence error to a shown frame (sync-fences §3.2): `Platform(errno)`
  from the commit, or a `Failed` token.
- Keep `latch_timeout` larger than the readiness timeout plus the longest
  producer time (sync-fences §3.2 caveat); values not measured. Whether to <!-- claims-ok -->
  suspend `LatchTimeout` while a frame waits on a fence stays open
  (sync-fences §7).

## (d) Open questions for plan #453 (fence that never signals, i.MX95)

All are unanswered here; none is claimed from host or vkms.

1. With NONBLOCK and a never-signalled in-fence, does the commit stay
   pending, and what does a later commit on the same CRTC return (`EBUSY` or
   queued)? (`imx95-dpu-source.md:57` lists this check.)
2. Does the readiness timeout recover the output, or does the pending kernel
   commit keep the CRTC busy after the core drops the frame? What must the
   backend do to cancel it?
3. How is a fence error reported to the backend on this driver (ioctl error,
   event, nothing)?
4. Which timeout value is workable? Not measured. <!-- claims-ok -->
5. Can the timeout path be driven in a test without a pending fence source?
   `vkms-source.md` names `sw_sync` as the only such source, and only if the
   kernel has it.

## Not covered

- `docs/sync-fences.md` outside §3.1, §3.2, §7; `backend.rs` (the definition
  of `waits_for_readiness`); the `Presentation` code behind the engine calls.
- `fence.rs` below its module comment (only signatures were skimmed).
- Kernel behaviour: nothing was fetched.
