# Android HWC fence model compared with this engine

Status: **design note**. Written 2026-11-29. No claim here rests on a
hardware run; nothing is measured. Claims carry a tag: **read from source** <!-- claims-ok -->
(a file of this repository was read) or **inferred** (reasoned, or recalled
from public Android documentation that could not be fetched while writing).

## 0. Caveat on the Android side

The Android sources named below could not be fetched when this note was
written (the writing session had no network access). Every statement about
the Hardware Composer is therefore tagged **inferred**: it is the author's
recollection of the public AOSP interface, to be re-read against the cited
paths before anyone relies on it. Statements about this repository are
**read from source**. A later retry fetched only `IComposerClient.aidl` (main branch, 2026-11-29).
It read from source that this file carries fences only for the readback
buffer (`getReadbackBufferFence` returns an acquire sync fence fd that
"must signal" before the buffer is accessed; `setReadbackBuffer` takes a
`releaseFence` fd). The per-layer acquire, per-display present and per-layer
release fences are defined in other files of the directory (`Buffer.aidl`,
`CommandResultPayload.aidl`), which that retry could not fetch; those claims
stay **inferred**.

Update, same day: `Buffer.aidl` and `CommandResultPayload.aidl` were then
fetched (same URL pattern, `?format=TEXT`, base64) and their comments read
from source:

- `Buffer.fence`: "Buffer fence that represents when it is safe to access
  the buffer. A null fence indicates that the buffer can be accessed
  immediately." (read from source; the buffer also carries `slot` and
  `handle`).
- `CommandResultPayload.presentFence`: for physical displays "must be
  signaled at the vsync when the result of composition of this frame starts
  to appear (for video-mode panels) or starts to transfer to panel memory
  (for command-mode panels)"; for virtual displays when writes to the output
  buffer have completed (read from source). So it marks the start of
  appearing, not the end of scanout.
- `CommandResultPayload.releaseFences`: for "device layers on this display
  which will receive new buffer contents this frame", a fence "signaled
  after the device has finished reading from the buffer presented in the
  prior frame"; if a layer's fence is not returned the prior buffer is
  assumed writable; fences must be unique per layer even if they point to
  the same sync object (read from source).

These confirm the §1 table and §4 point 2 (one descriptor per consumer). The
rest of §1 (ownership of the acquire fd, GPU-composited layers, error
behaviour) was not in those comments and stays **inferred**. Public places to
check the HWC side:

- AOSP, `hardware/interfaces`, directory
  `graphics/composer/aidl/android/hardware/graphics/composer3/`
  (`IComposerClient.aidl`, `Buffer.aidl`, `LayerCommand.aidl`,
  `DisplayCommand.aidl`, `CommandResultPayload.aidl`):
  https://android.googlesource.com/platform/hardware/interfaces/+/refs/heads/main/graphics/composer/aidl/android/hardware/graphics/composer3/
- Older HIDL form: `graphics/composer/2.1/IComposerClient.hal` in the same
  repository (`setLayerBuffer`, `presentDisplay`, `getReleaseFences`).
- Android documentation, "Implement HWC":
  https://source.android.com/docs/core/graphics/implement-hwc
- Android documentation, "Synchronization framework":
  https://source.android.com/docs/core/graphics/sync

## 1. The three HWC fences

| Fence | Direction | Scope | Meaning |
|---|---|---|---|
| Acquire | producer to HWC | one layer, with its buffer | The buffer's content is complete once it signals. *(inferred)* |
| Present (retire in HWC 1.x) | HWC to client | one display, one present call | The frame has reached the display. *(inferred)* |
| Release | HWC to client | one layer, one present call | The layer's previous buffer is no longer read by the display. *(inferred)* |

What each means and when it signals (all **inferred**):

- **Acquire fence.** Passed with the buffer in `setLayerBuffer` (a `Buffer`
  carrying slot, handle and fence). HWC takes ownership of the descriptor and
  must not read or scan out the buffer before the fence signals. The client
  does not wait itself, so a frame can be queued while the GPU or decoder is
  still writing. HWC may defer the frame, keep the previous buffer, or
  composite on the GPU after the wait; the interface does not specify one
  policy. The author recalls no defined outcome in the HAL for a fence that
  signals with an error, or never.
- **Present fence.** Returned by `presentDisplay` (or the validate/present
  variants) per display. It signals when the frame has been put on the
  display, which for a vsync-driven panel is the latch/flip of that frame.
  Clients use its timestamp for frame-timing statistics, not to free buffers.
- **Release fence.** Returned per layer after a present (`getReleaseFences`
  in HIDL; part of the present result in AIDL). The fence returned for
  present N concerns the buffer the layer showed *before* N: it signals once
  N has replaced it on screen, when the display no longer reads it. The
  producer may overwrite the buffer only after waiting on it. If a layer was
  composited by the client (GPU composition) instead of scanned out, the
  release is tied to the composition work, not to scanout.

Shape of the model (**inferred**): all three are `sync_file` descriptors (a
`-1` meaning "none / already signalled"), exchanged in every frame; release
is *pulled* by the client from the present result of the *next* frame.

## 2. What this engine has today

All **read from source**.

- Readiness is a producer-declared token, not a descriptor. The core stores
  one `ReadyToken` per buffer (`crates/composition-core/src/readiness.rs`),
  set by `Engine::finish_write_pending` and ended by `readiness_signalled`,
  `readiness_failed`, a readiness timeout, a new `begin_write`, or
  unregistering. While pending, a frame is refused with
  `PresentError::BufferNotReady` unless the backend reports
  `waits_for_readiness`, in which case it receives the token and waits.
- DRM backend: `crates/composition-drm/src/fence.rs` keeps an acquire
  descriptor per buffer in `FenceTable` and applies it as plane
  `IN_FENCE_FD` where the plane lists the property; `FenceTable::set_output`
  records the CRTC `OUT_FENCE_PTR` slot. Both properties are optional per
  driver; `docs/fences/property-presence.md` lists what the recorded probes
  show.
- Events: the backend reports only `BackendEvent::Latched { output,
  submission }` (`crates/composition-core/src/backend.rs`). The engine
  derives `Presented`, `Dropped` and `Released` (`DisplayEvent`,
  `presentation.rs`); a buffer is released when the latch of the submission
  that replaced it is recorded. See [`docs/sync-fences.md`](../sync-fences.md)
  §1.1 and §3.1.
- SoW §7 (`SoW.md`, "Buffer, synchronization, and failure semantics") asks
  for no scanout of an unready buffer, no reuse before the backend reports
  the buffer safe, and separate *accepted/submitted*, *latched/presented* and
  *released* events.

## 3. Mapping

| HWC | This engine | DRM property | Tag |
|---|---|---|---|
| Acquire fence on a layer's buffer | `ReadyToken` on the buffer (`finish_write_pending`) | plane `IN_FENCE_FD` | token and DRM side: read from source; the equivalence: inferred |
| Present fence of a display | `BackendEvent::Latched`, then `DisplayEvent::Presented` | CRTC `OUT_FENCE_PTR` (per-commit `sync_file`) | engine events: read from source; "signals at the flip": inferred (sync-fences §3.2 states it as design, not verified here) |
| Release fence of a layer | `DisplayEvent::Released`, raised at the replacing latch | none per buffer | read from source |
| Submitted (SoW §7) | successful `commit`, lifecycle state `Submitted` | none | read from source (`presentation.rs` module doc) |

Differences that matter:

1. **Fences against events.** HWC hands the client descriptors; this engine
   hands the client events. The core never holds a descriptor (sync-fences
   §3, constraint), so a present fence appears as `Latched`/`Presented` and a
   release fence as `Released`. A client that needs a descriptor must get it
   from the backend, outside the core. *(constraint: read from source;
   comparison: inferred)*
2. **Scope of the present fence.** `OUT_FENCE_PTR` is per CRTC and per
   commit, like the HWC present fence per display and present call. Both say
   "this frame is on screen"; the engine already has that as `Latched`, so a
   descriptor would add a form for external consumers, not new information.
   *(inferred)*
3. **Release timing.** HWC returns the release fence with the *next* present,
   naming the previous buffer. The engine releases at the latch of the
   replacing submission, the same moment on a flip-driven display. The
   engine's release is conservative and never earlier than the replacing
   latch (sync-fences §1.5). *(HWC: inferred; engine: read from source)*
4. **Not-ready handling.** HWC accepts a frame whose acquire fence is pending
   and defers inside the HAL. The engine refuses (`BufferNotReady`) without a
   waiting backend; with one it accepts and the backend waits. The refusal is
   a SoW §7 "unready buffer" guard that HWC leaves to the fence. *(engine:
   read from source; HWC: inferred)*
5. **Errors.** The engine defines the outcome: a failed or timed-out token
   leaves the buffer refused until written again, and a held submission is
   reported `Dropped` (`readiness.rs`). HWC's rule for an errored acquire
   fence was not established. *(engine: read from source; HWC: inferred)*
6. **Timeout.** The engine has an explicit readiness timeout
   (`Engine::set_readiness_timeout`); the HWC interface the author recalls
   has none for acquire fences. *(inferred)*

## 4. What an HWC-style release fence would need here

Today release is an event, which meets SoW §7 for scanout. A descriptor-form
release (a `sync_file` the producer waits on) would need the following. All
**inferred**, except where a source file is named.

1. **A release source finer than the CRTC.** `OUT_FENCE_PTR` is per CRTC
   commit. A per-layer release is the CRTC fence of the commit that
   *replaced* the buffer, so the backend must remember, per buffer, which
   submission last showed it, and hand out the out-fence of the commit that
   replaces it. This is the HWC "release for N names the buffer before N"
   rule. `FenceTable` stores out-fence slots per output (`fence.rs`, read from
   source); it has no per-buffer release bookkeeping.
2. **One descriptor per consumer.** Several layers replaced in one commit
   share the same CRTC fence; each consumer needs its own descriptor (`dup`
   or a `sync_file` merge), since a descriptor is owned by its reader.
3. **Fallback without `OUT_FENCE_PTR`.** The backend can signal a userspace
   fence from the page-flip event, or report no release descriptor and keep
   the event path. The core stays on events either way.
4. **Layers not scanned out.** If a layer is composited by the client or
   skipped by the planner, its release is not a scanout event; the backend
   needs a rule (release at the composite, or at the frame that dropped the
   layer).
5. **One source of truth in the core.** The event `Released` exists. The
   backend-reported `Released { buffer }` proposed in sync-fences §3.1 would
   let a driver say "no longer scanned" before the flip event; that is the
   role of HWC's release fence. The engine must never release twice, so the
   fence and the event must derive from one source, not two.
6. **API surface.** sync-fences §3.4 sketches `ce_buffer_release_fd`; the
   caller owns the returned descriptor. It is for external producers;
   in-process producers already use `Released`.
7. **Failure.** An out-fence that signals with an error (commit cancelled)
   must not release a buffer that may still be scanned; the existing
   `LatchTimeout` rules for latches that never arrive apply.

Not needed to match HWC for SoW §7: the present fence as a descriptor
(covered by `Presented`) and an acquire fence in the core (covered by the
token).

## 5. Summary

- Acquire: equivalent in meaning to `ReadyToken` plus `IN_FENCE_FD`; the
  engine adds a defined error and timeout policy. *(inferred)*
- Present: equivalent to `Latched`/`Presented`; `OUT_FENCE_PTR` would be a
  descriptor form of the same moment. *(inferred)*
- Release: equivalent to `Released` as an event; a descriptor form needs
  per-buffer tracking of the replacing commit's out-fence (section 4).
  *(inferred)*
- Open: re-read the AOSP interface files of section 0 to confirm every HWC
  statement, and to find HWC's rule for an errored acquire fence.
