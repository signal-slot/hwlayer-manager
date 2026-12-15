# Synchronization: readiness, fences and release

Status: **design note, partly implemented**. Sections 1 and 2 describe the
code as it was before the fence work. Of sections 3 to 7, the core readiness
token (§3.1), the DRM acquire-fence plumbing (§3.2, first half) and the C ABI
(§3.4) are implemented and host-tested; the OUT_FENCE_PTR request (host) is
implemented too; the two-plane C backend's flag readiness (§3.3) is host-tested; the remaining items are not. Each section carries its own
status line. Evidence tags: **host** (a `cargo test` or C test on a
development machine), **vkms** (a test in the throwaway vkms VM; vkms is a
virtual driver), **read from source** (read from a file, not run). Nothing in
this document is a hardware result, and none of it claims milestone M1, M2 or
M3. Per-claim detail: [`fences/status.md`](fences/status.md) and
[`fences/test-matrix.md`](fences/test-matrix.md); notes index:
[`fences/`](fences/README.md).

Why it matters: SoW.md §7 requires "no scanout of a partially rendered/unready
buffer" and separate *accepted/submitted*, *latched/presented* and *released*
events; §4.1 asks the DRM backend to handle "synchronization fences where
supported"; §6 WP2 / M1 condition 5 asks that the three events be separately
observable and that rotation shows no unsafe overwrite in defined tests.

## 1. How readiness is expressed today

This section and §2 describe the code as read before the fence work, and are
kept as the baseline the design started from. What changed since is in the
status lines of §3 and in the notes under 1.2 and 1.3 below. A caller that
never uses a token still sees the behaviour described here (host: the
baseline and compatibility tests listed in
[`fences/test-matrix.md`](fences/test-matrix.md)).

### 1.1 Core: a producer-declared state, no fences

- Lifecycle in `crates/composition-core/src/presentation.rs` (module doc, top
  of file): `Writable --finish_write--> Ready --submit--> Submitted
  --latched--> Scanning`, back to idle on a `Released` event.
- `Engine::begin_write` / `Engine::finish_write`
  (`crates/composition-core/src/engine.rs`, around lines 192-200) forward to
  `Presentation::begin_write` / `finish_write`. They are a *promise by the
  caller* that the CPU or device has finished writing. The core cannot
  observe the writes.
- `Presentation::check_submit` (`presentation.rs`, around line 315) refuses a
  frame that uses a buffer still in the writable state with
  `PresentError::BufferNotReady`; the C ABI maps it to `CE_ERR_BUFFER_NOT_READY`
  (`crates/composition-ffi/include/composition_engine.h`, line 66). A buffer
  that is `Submitted` or `Scanning` can only be reused after
  `DisplayEvent::Released`.
- `Layer` (`crates/composition-core/src/types.rs`, around line 213) carries
  no synchronization data: buffer, source, destination, z-order, alpha, blend,
  transform.
- Backend contract (`crates/composition-core/src/backend.rs`):
  `DisplayBackend::commit` success means "the hardware accepted the
  configuration, not that it is on screen"; the only completion event is
  `BackendEvent::Latched { output, submission }`. There is no per-buffer
  event: the engine derives `Presented`, `Dropped` and `Released`
  (`DisplayEvent`, `presentation.rs` lines 43-82) from latches. A buffer is
  released when the latch of the submission that replaced it is recorded
  (`Engine::latched`, `engine.rs` around line 451).
- Platform buffer import is outside the core (`backend.rs` module doc), which
  keeps the core free of file descriptors.

### 1.2 DRM backend: no fence properties

*Update (read from source, `crates/composition-drm/src/fence.rs`):* the
backend now looks up `IN_FENCE_FD` and `OUT_FENCE_PTR` by name and sets
`IN_FENCE_FD` for a fenced buffer; `OUT_FENCE_PTR` is now requested on
real commits where the CRTC lists it (host).
See §3.2. The text below is the pre-fence reading.

- `crates/composition-drm/src/lib.rs` builds the atomic request in
  `DrmBackend::request` (around line 763). It sets the connector `CRTC_ID`,
  CRTC `MODE_ID` / `ACTIVE` for a modeset and per-plane properties including
  `FB_ID` (property table, around line 495). It does **not** look up or set
  `IN_FENCE_FD` (plane) or `OUT_FENCE_PTR` (CRTC). A search for "fence" in the
  crate finds nothing.
- `check` is an atomic `TEST_ONLY` commit; `commit` uses
  `NONBLOCK | PAGE_FLIP_EVENT` (plus `ALLOW_MODESET` for the first commit),
  around lines 911-945.
- The latch is the DRM page-flip event: `read_events` (around line 716) turns
  `Event::PageFlip` on a CRTC into `BackendEvent::Latched` for the output's
  one pending submission.
- Buffers come from `create_dumb_buffer` (CPU-drawn, `draw_dumb_buffer`) or
  `import_dmabuf` (around line 547), which wraps the descriptors in a
  framebuffer and keeps no reference to any fence or reservation state.
  A DMA-BUF imported from a GPU or camera producer therefore relies on the
  kernel's implicit synchronization (the reservation object attached to the
  dma-buf), if the producer's driver and the display driver both use it. This
  document does not establish whether that holds on the i.MX95 BSP; it is
  unknown.

### 1.3 C ABI

*Update (read from source, `composition_engine.h`):* readiness functions were
added without changing `ce_layer`, `ce_event` or `ce_capabilities`; see §3.4.
The text below is the pre-fence reading.

- `composition_engine.h` exposes `ce_begin_write`, `ce_finish_write` (lines
  ~315-317), `ce_present`, the event enum `CE_EVENT_PRESENTED / DROPPED /
  RELEASED / DEVICE_LOST / CAPABILITIES_CHANGED / LATCH_TIMEOUT` and
  `ce_buffer_state`. `ce_layer` (line 124) has no fence member. The C backend
  vtable reports `CE_BACKEND_LATCHED` (line ~209).
- The ABI is size-checked with `ce_abi_check`; adding fields to `ce_layer` or
  `ce_event` changes struct sizes and would be an ABI break (see §5).

### 1.4 Harness and test plan

- `tools/drm-harness` (README, `src/session.rs`): in-process producers draw
  dumb buffers with the CPU (`draw_dumb_buffer`, `session.rs` around lines
  517-545: `begin_write`, draw, `finish_write`) *before* the frame is
  submitted. A buffer is redrawn only after the engine reported it
  `Released`. The harness waits for each latch before drawing the next frame
  (README, notes after the scenario table).
- External producers pass DMA-BUFs over a socket (`src/producer.rs`); the
  message set has `Released { buffer }` (producer.rs, message table) and no
  fence message. The producer is told a buffer may be reused only after the
  engine's `Released`.
- `docs/m1-imx95-test-plan.md` §7 (condition 5) tests the order
  submitted → latched → released from a log, no write between submit and
  release, `latched + dropped = submitted`, a checksum readback, and a camera
  picture. It does not mention fences.

### 1.5 What this gives, and what it does not

Given as design reading, not as a measurement:

- **Guaranteed by construction (in the core):** a frame is refused unless
  every buffer was declared finished by the producer; a buffer is not handed
  back before the latch of the frame that replaced it.
- **Not provided:** any check that the producer's writes have *actually*
  completed. For CPU-drawn dumb buffers written before `finish_write`
  returns, completion is program order. For GPU, video-decoder or camera
  producers writing asynchronously, `finish_write` would have to be called
  only after the producer's own completion; the engine has no way to defer
  scanout until an asynchronous write completes, and no way to learn that
  the display is done with a buffer earlier than the replacing latch.
- **Conservative release:** because release is tied to the replacing latch
  and the backend reports one flip event per commit, a buffer's release is
  never early with respect to scanout, but may be later than the earliest
  safe moment (the scanout engine may stop reading a buffer slightly before
  the flip event is delivered to user space; this is not exploited).

## 2. Gaps against the SoW

| Requirement | Today | Gap |
|---|---|---|
| No scanout of a partially rendered buffer (§7) | Producer promise (`finish_write`); the core refuses writable buffers | Asynchronous producers cannot hand over "will be complete at time T"; the engine cannot enforce it |
| Separate submitted / latched / released (§7) | Present (`DisplayEvent`) | None for the CPU-written case; release is tied to the replacing latch only |
| Fences where supported (§4.1) | Pre-fence reading (now implemented, host): `OUT_FENCE_PTR` is requested on real commits wherever the CRTC lists it, never on `TEST_ONLY` (see §3.2) | Whole feature |
| Zephyr / MCU | No readiness mechanism beyond `finish_write` | A flag or callback is not defined |

## 3. Design and status

Status: **partly implemented (host)**.

The sub-sections say which part.

Constraints: the core stays `no_std`, allocation-free and dependency-free
(it already has fixed-capacity types, `fixed.rs`, `limits.rs`) and never
contains a file descriptor type. Fences are therefore **opaque to the core**.

### 3.1 Core: a readiness token, not a fence

Status: **implemented (host)** in the per-buffer form: `ReadyToken(u64)`,
`ReadinessState`, `Engine::finish_write_pending`, `readiness`,
`readiness_signalled`, `readiness_failed`, `set_readiness_timeout` and the
`DisplayBackend` hooks `waits_for_readiness`, `set_readiness`,
`clear_readiness`, `readiness_failed`
(`crates/composition-core/src/readiness.rs`; the crate stays `no_std`,
dependency-free and `#![forbid(unsafe_code)]`, read from source). Host tests:
`crates/composition-fake/tests/readiness*.rs` and the core unit tests (a
pending token refuses submit, a signalled one allows it, a failure or timeout
is a refusal or a `Dropped` event, frames without tokens are unchanged).
Not implemented: a backend-reported early release and a release token for the
producer. No `Layer` field was added.

Add to the core a small opaque token that names "a thing a backend knows how
to wait for", and a per-layer slot for it:

```text
// Sketch only. Names are illustrative.
pub struct ReadyToken(pub u64);      // 0 / None = already complete

pub struct Layer { ...existing fields..., pub ready: Option<ReadyToken> }
```

- The token is chosen by the producer-side glue and is meaningful only to the
  backend that issued or imports it (like `BufferId` is meaningful only to
  the backend that imported the buffer, `backend.rs` module doc). The core
  copies it into the frame and hands it back to the backend in
  `check` / `commit`; it does not interpret it.
- Because a layer already refers to a buffer, an alternative is to attach
  the token to a buffer submission (`Engine::finish_write_with(buffer,
  token)`) rather than to the `Layer`. Preference: **per-buffer
  "ready with token" at `finish_write` time**, since readiness is a property
  of the content, not of where it is placed; the same buffer in two layers
  or two frames then shares one fence. The core stores one token per
  registered buffer (fixed table, same capacity as the buffer table) and
  gives it to the backend with the frame. This keeps `Layer` and
  `ce_layer` unchanged (relevant to §5). Either way is a design choice for
  the implementer; this note does not decide it beyond the preference.
- State model change: add an optional distinction, *Ready* versus
  *Ready (pending signal)*, so that `Presentation::check_submit` still
  refuses a buffer that is `Writable` but accepts one that is "complete once
  the token signals". `BufferNotReady` keeps its meaning.
- A backend that cannot wait for a token (or the fake backend, by default)
  must return a defined refusal (`BackendError::Rejected`, or a new
  `Unsupported`) for a frame that carries a token, never silently ignore it.
  Ignoring would reproduce the problem this note is about.
- Release: add an optional backend-reported event
  `BackendEvent::Released { output, submission }` or per-buffer variant
  (`Released { buffer }`) for backends that know earlier than the replacing
  latch, plus a release token handed back to the producer. Without it the
  existing rule applies (release at the replacing latch). The engine must
  never release a buffer before the *earlier* of the two events is
  confirmed, and must never release it twice.

### 3.2 Linux DRM backend

Status: **partly implemented (host)**.

Implemented (host, recorded
topologies under `crates/composition-drm/tests/data`): discovery of
`IN_FENCE_FD` per plane and `OUT_FENCE_PTR` per CRTC, `IN_FENCE_FD` set at
commit for a buffer with an acquire fence (`set_acquire_fence`) or a core
readiness token (`import_fence`, `waits_for_readiness`, `set_readiness`), a
duplicate descriptor on the `TEST_ONLY` check, `Rejected` when the plane lacks
the property, kernel refusals as `BackendError::Platform` (no new variant), no
fence property on a frame without fences. The `Capabilities` flag proposed
below was not added: presence is reported per plane and per output instead.
vkms: `crates/composition-drm/tests/vkms_fence.rs` (`#[ignore]`, run by
`scripts/vkms-vm-test.sh`). Commit `7ec04b7` says its engine case "was run in
the VM"; no date, kernel or output is recorded for that run, and the syncobj
fence source can make a test print `SKIP`, so no vkms run date is claimed
here. The vkms source read says vkms does not wait on a non-blocking commit
([`fences/vkms-source.md`](fences/vkms-source.md), read from source), so no
test asserts that a flip waits for its fence. Implemented (host):
`OUT_FENCE_PTR` is requested on real commits, never on `TEST_ONLY`, where the
CRTC lists it; `DrmBackend::require_out_fence` makes a CRTC without it
`Rejected`; at most one out-fence is kept per output and closed at the latch or
taken (`crates/composition-drm/src/outfence.rs`, `tests/fence_out_request.rs`;
design in [`fences/out-fence-request.md`](fences/out-fence-request.md)).
Implemented (host, read from source and host-tested; not measured): the
release fence of each buffer a commit takes off screen is that commit's
out-fence, handed to the producer per buffer by
`DrmBackend::take_release_fence` from the replacing commit on, at most once
per release (`crates/composition-drm/src/releasefence.rs`,
`tests/release_fence.rs`; `tools/drm-harness` passes it with the producer's
`Released` message; [`fences/out-fence-request.md`](fences/out-fence-request.md) §7). Board runs of `drm-harness out-fence-timing` (120 frames), `fence-caps` and the `fence_chain` example, observed 2026-12-12, portability evidence only, no claim about M1 to M3: Raspberry Pi 5 ([`fences/out-fence-rpi5-2026-12-12.md`](fences/out-fence-rpi5-2026-12-12.md)), Raspberry Pi 4 ([`fences/out-fence-rpi4-2026-12-12.md`](fences/out-fence-rpi4-2026-12-12.md)) and STM32MP257F-DK ([`fences/out-fence-stm32mp257f-dk-2026-12-12.md`](fences/out-fence-stm32mp257f-dk-2026-12-12.md)). On each, VERDICT out-fence-timing and fence-chain PASS; 119 of 120 frames had the out-fence and flip event in one poll wakeup (so the kernel's order is not visible) and 119 replaced buffers got a release fd. Not measured there: the kernel's signal time, the external-producer path, an unsignalled in-fence.
Not implemented: behaviour with an unsignalled or errored fence in a kernel (not run), any
suspension of `LatchTimeout`. Property presence in the recorded probes:
[`fences/property-presence.md`](fences/property-presence.md) (recorded probe,
not a kernel-wide claim).

- **Acquire (input) fence.** Backend-side `import_dmabuf` (or a new
  `set_acquire_fence(buffer, OwnedFd)`) stores a `sync_file` fd with the
  buffer. At commit, for each plane in the plan, if the buffer has an
  acquire fence, set plane property `IN_FENCE_FD` to the fd. The kernel
  takes its own reference; the fd may be closed after the ioctl. Create
  the property lookup the same way as `FB_ID` in `discover`
  (`require`/`find` in `lib.rs`); the property is optional, and its absence
  is the capability bit "acquire fences supported" in `Capabilities`
  (design: a new flag in the capabilities, which would be an ABI change, §5).
  If a frame carries a fence and the plane lacks `IN_FENCE_FD`, `check`
  returns `Rejected`.
- Using `TEST_ONLY` with `IN_FENCE_FD` set is allowed by the DRM interface,
  but the kernel consumes the fd semantics at commit; the backend must pass a
  duplicate for the test so the real commit still has the fence. (Design; not
  verified against this kernel.)
- **Release / out fence.** Optional: set the CRTC property `OUT_FENCE_PTR`
  to a user address; the kernel returns a `sync_file` that signals when the
  commit has completed (at the flip, per the kernel documentation); on the
  CRTC this is a per-commit fence, not a per-buffer one. The first use is as a second completion source next to the page-flip
  event, which is redundant for scanout; it matters for exporting a release
  fd to an external producer (§3.4). Page-flip events remain the primary
  latch; `OUT_FENCE_PTR` is not needed for M1. Implemented (host): the
  release export in Rust, `DrmBackend::take_release_fence(buffer)`, giving
  the out-fence of the commit that replaced the buffer (shared by every
  buffer that commit releases); `None` means the buffer is free at its
  `Released` event as without fences (read from source and host-tested; run on three boards, observed 2026-12-12, see §3.4: [RPi5](fences/out-fence-rpi5-2026-12-12.md), [RPi4](fences/out-fence-rpi4-2026-12-12.md), [STM32MP257F-DK](fences/out-fence-stm32mp257f-dk-2026-12-12.md); and on the OK3572-C, observed 2026-12-12, portability evidence only: [OK3572-C](fences/out-fence-ok3572-c-2026-12-12.md), where the kernel's signal time was not measured, and how `SYNC_IOC_FILE_INFO` reports it is read in [`fences/sync-file-info-timestamp-source.md`](fences/sync-file-info-timestamp-source.md)).
- **Failure behaviour:** a fence that signals with an error must lead to the
  frame being refused or the buffer not shown; not displaying is preferable
  to displaying garbage. This is DRM atomic behaviour for the commit and is
  to be confirmed, not assumed.
- **Non-blocking:** with `NONBLOCK`, an unsignalled `IN_FENCE_FD` defers the
  commit inside the kernel; the page-flip event (the latch) is then
  delayed, so `latch_timeout` (`Engine::set_latch_timeout`) must be
  larger than the longest expected producer completion, or the engine
  reports `LatchTimeout` spuriously. A design caveat for the timeout
  documentation.

### 3.3 Zephyr / MCU

Status: **implemented for the two-plane C backend (host-tested, one QEMU run
on 2026-12-12); not measured on a board**.

The flag-table design below is what `backends/twoplane/ce_twoplane.c` does
(`docs/twoplane-backend.md`, "Readiness"); no Zephyr display driver does.
The token is an index into the flag table. Notes:
[`fences/zephyr-readiness.md`](fences/zephyr-readiness.md) and
[`fences/twoplane-readiness.md`](fences/twoplane-readiness.md).

The no-fd equivalent is the token from §3.1 plus a backend-defined wait:

- **Readiness flag:** the token is an index into a small table owned by the
  backend; the producer (or its DMA completion ISR) sets "complete". The
  backend's `commit` queues the frame and programs the display controller
  only when the flag is set, or the backend polls the flag in `poll_event`.
- **Callback:** a function pointer registered with the backend, called from
  `poll_event` to ask "is token N complete?". No blocking in `poll_event`
  (`backend.rs` requires it not to block).
- Programming the display controller (the actual commit) stays under the
  single GO/commit owner invariant (SoW §6 WP, AM62P operational
  invariants); the flag changes only *when* the backend commits, not who
  commits.
- Nothing is specified here for cache maintenance; the core stays out of
  it (SoW §4, DMA synchronization delegated to platform code).

### 3.4 C ABI

Status: **implemented (host)**: `ce_finish_write_ready`, `ce_buffer_readiness`,
`ce_readiness_signalled`, `ce_readiness_failed`, `ce_set_readiness_timeout`
and the `ce_readiness_ops` hooks (`ce_set_readiness_ops`) in
`crates/composition-ffi/include/composition_engine.h`, kept in step with
`crates/composition-ffi/src/lib.rs`. The design below differs: the call is
`ce_finish_write_ready` with a `uint64_t` token (token 0 refused), no
`ce_capabilities` flag was added and so no struct size changed.
The release fd export is **implemented (host)** too, as `ce_buffer_release_fd`
(next paragraph). Host tests: Rust tests in
`crates/composition-ffi` (`tests/release_fd.rs` for the export) and the C tests
`fence.c`, `fence_edges.c` and `fence_events.c` under
`crates/composition-ffi-staticlib/tests/c`, plus `release_fd.c` there for the
export (added in parallel with this text; cited by path). No C
backend in this repository (the two-plane backend) registers the readiness
hooks or the release-fence hook yet.

**`ce_finish_write_ready`: implemented (host).** Read from source
(`crates/composition-ffi/src/lib.rs`, 2026-12-15): signature
`ce_status ce_finish_write_ready(ce_engine *engine, uint32_t buffer, uint64_t token)`,
declared in `crates/composition-ffi/include/composition_engine.h`. The token is
an opaque `u64` (`ReadyToken`), not a fence fd, so no descriptor is passed in
and none changes owner through this call (read from source,
`crates/composition-ffi/src/lib.rs`, 2026-12-15). A NULL `engine` or token 0
returns `CE_ERR_INVALID_ARGUMENT` (token 0: use `ce_finish_write` for complete
content); otherwise it calls `Engine::finish_write_pending` and returns that
result mapped to the `CE_ERR_*` codes (read from source,
`crates/composition-ffi/src/lib.rs`, 2026-12-15). The only readiness refusal
status in the C ABI is the existing `CE_ERR_BUFFER_NOT_READY` (read from
source, `crates/composition-ffi/src/lib.rs`, 2026-12-15). Companion calls are
listed in the Status paragraph above. **Still open (read from source,
`crates/composition-ffi/src/lib.rs`, 2026-12-15):** no fence field in
`ce_capabilities` and no ABI version constant exist; `ce_abi_check` compares
structure sizes only, so a C caller cannot ask whether the engine has these
calls. No board or Zephyr run of either call is recorded. Per-claim table:
[`fences/status.md`](fences/status.md) §3.4.

**`ce_buffer_release_fd`: implemented (host), read from source and host-tested,
not measured on any board.** `ce_buffer_release_fd(engine, buffer, int32_t *fd_out)`
hands the caller one release descriptor per `CE_EVENT_RELEASED`. The backend
supplies it through a separate ops struct, `ce_release_fence_ops` (one hook,
`take_release_fd(ctx, buffer, fd_out)`, called with the `ctx` of
`ce_engine_init`), registered with
`ce_set_release_fence_ops(engine, ops, ops_size)` or the macro
`CE_SET_RELEASE_FENCE_OPS`. Like `ce_set_readiness_ops` it is size-checked: a
NULL engine, an `ops_size` other than `sizeof(ce_release_fence_ops)` or a NULL
hook gives `CE_ERR_INVALID_ARGUMENT` and changes nothing; NULL `ops` removes
the hook; `*ops` is copied. No existing struct layout changed (`ce_backend_ops`,
`ce_layer`, `ce_event`, `ce_capabilities`), so `ce_abi_check` is unaffected.
Ownership: on `CE_OK` the caller owns the descriptor (>= 0; 0 is valid) and
must close it; the library never opens, duplicates, waits on or closes one. On
any error `*fd_out` is -1 and nothing is transferred. The engine records each
`CE_EVENT_RELEASED` that `ce_poll_event` delivers; one take consumes the
record, so there is at most one take per Released event (several releases
without a take still give one; the next release re-arms it; unregistering the
buffer drops the record). Errors, checked in this order: `CE_ERR_INVALID_ARGUMENT`
(NULL engine or `fd_out`), `CE_ERR_UNKNOWN_BUFFER`, the new
`CE_ERR_NO_RELEASE_FENCE` (-40: no hook registered or no Released delivered
since the last take, the hook not being called; or the hook has no fence),
`CE_ERR_BACKEND_PLATFORM` (the hook returned `CE_OK` with a negative or
positive descriptor value), or the hook's own negative code unchanged. Not
measured: a C producer on a Linux board using the export (passing the fd to an
external producer over `SCM_RIGHTS`); no board has run it. Nothing here claims
M1, M2 or M3.

The bullets below are the original design (2026-12), kept as history. They
differ from what exists: the shipped calls are described above
(`ce_finish_write_ready` with a `u64` token, not `ce_finish_write_fence` with a
fd; `ce_buffer_release_fd` with `ce_release_fence_ops`), the capability flag
and the ABI version bump were not made (open, read from source,
`crates/composition-ffi/src/lib.rs`, 2026-12-15), and the fd-ownership rule
applies only to the release fd (the caller owns it). See
[`fences/status.md`](fences/status.md) §3.4. The design proposed these
changes to `crates/composition-ffi/include/composition_engine.h`:

- **Do not grow `ce_layer` or `ce_event` in place.** Prefer new functions:
  `ce_finish_write_fence(engine, buffer, int64_t token)` (the token for the
  Linux backend is the fd number as a `int`, owned by the caller until the
  call returns, then duplicated by the backend; on Zephyr an opaque index),
  and `ce_set_release_callback` or an event kind `CE_EVENT_RELEASED` that
  already exists. Existing C callers keep working.
- **Capabilities:** a flag (e.g. `ce_capabilities.acquire_fences`) appended at
  the end of the struct; this changes `sizeof`, which `ce_abi_check` catches
  by design. The ABI version should be bumped.
- **Ownership:** a fd passed in is owned by the engine on success, by the
  caller on failure. Stated in the header comment when implemented.
- **Release export:** an optional `ce_buffer_release_fd(engine, buffer, int *fd)`
  returning a `sync_file` that signals at release, for external producers;
  not for M1. **Implemented (host)** in the C API as
  `ce_buffer_release_fd(engine, buffer, int32_t *fd_out)` with
  `ce_release_fence_ops` (see the Status paragraph above; read from source and
  host-tested, not measured on a board). The Linux
  DRM backend has it in Rust: `DrmBackend::take_release_fence(buffer)` returns
  the out-fence of the commit that took the buffer off screen, one per CRTC
  per commit and shared by the buffers that commit releases, at most once per
  release; see [`fences/out-fence-request.md`](fences/out-fence-request.md)
  §7 (host-tested; board runs observed 2026-12-12 on the [RPi5](fences/out-fence-rpi5-2026-12-12.md), [RPi4](fences/out-fence-rpi4-2026-12-12.md) and [STM32MP257F-DK](fences/out-fence-stm32mp257f-dk-2026-12-12.md); the [OK3572-C](fences/out-fence-ok3572-c-2026-12-12.md) run, observed 2026-12-12, is §3.2's evidence too: every replaced buffer got a release fd, portability evidence only).
- The Rust FFI wrapper must reject a negative or invalid descriptor with a
  defined status, and return `CE_ERR_*` rather than ignore a fence the
  backend cannot honour (§3.1).

## 4. Minimum for M1 versus later

Status: **partly implemented (host)**.

The "later" items 1 and 3 are
implemented (host); item 2 is partly done (host request building; vkms tests
exist, no dated run); item 4 (`OUT_FENCE_PTR` request done, host; release fds for a producer done in the Rust DRM backend and exported through the C API as `ce_buffer_release_fd`, both host-tested and not measured) and item 5
(Zephyr) are not. The M1 text below is a plan and is not a result. Nothing
here supports a milestone claim.

M1 (SoW §9, conditions 3 and 5) needs:

1. The existing three-event model, with producers that finish writing before
   `finish_write` and `Released` only after the replacing latch. This is
   implemented today (§1.1). The tests in `docs/m1-imx95-test-plan.md` §7
   exercise it.
2. A **written statement** in the M1 report that fences are not implemented
   and which producers it covers (§6).

Explicitly not needed for M1: `IN_FENCE_FD`, `OUT_FENCE_PTR`, any C ABI
change, any Zephyr readiness mechanism, GPU/video producers.

Later, in this order (each separable):

1. Core readiness token and "unsupported fence is refused" rule (§3.1); fake
   backend support so the state machine is tested on the host without
   hardware, including adversarial orders (fence never signals, signals
   late, signals with error).
2. DRM `IN_FENCE_FD` with vkms (if vkms implements it; unverified) and on the
   board. Needed for WP5 and for any GPU/camera/decoder producer; may be
   required earlier if M1 is later widened to dma-bufs written by hardware.
3. C ABI additions (§3.4; `ce_finish_write_ready` and the release fd export `ce_buffer_release_fd` are implemented (host, read from source 2026-12-15); the capability flag and ABI version bump are open).
4. Release fds / `OUT_FENCE_PTR` for external producers.
5. Zephyr flag/callback with the M2 backend.

## 5. Compatibility and risk notes (design)

Status: **partly implemented (host)**.

Held on the tree (read from source):
`Layer` and `ce_layer` are unchanged, `Capabilities` and `ce_capabilities` are
unchanged, `IN_FENCE_FD` is per plane and `OUT_FENCE_PTR` per CRTC, and release
stays event-based. Open: whether the i.MX95 kernel lists `IN_FENCE_FD` (no
probe of it is tabulated in [`fences/property-presence.md`](fences/property-presence.md);
a source reading is in [`fences/imx95-dpu-source.md`](fences/imx95-dpu-source.md)),
and implicit dma-buf sync on imported buffers (read from source:
[`fences/implicit-sync.md`](fences/implicit-sync.md), [`fences/implicit-sync-prepare-fb-source.md`](fences/implicit-sync-prepare-fb-source.md); tested since with a `sw_sync` write fence, a software timeline and not a producer, portability evidence only: on the OK3572-C an unsignalled implicit write fence held a commit without `IN_FENCE_FD` and an explicit `IN_FENCE_FD` overrode it, observed 2026-12-12, n=1 each, [board page](fences/implicit-sync-ok3572-c-2026-12-12.md); in the vkms VM hold and override PASS, a VM result, [VM page](fences/vkms-vm-test-2026-12-12-implicit.md)). In the
drivers read, an explicit in-fence turns off the implicit write fence, so a
caller should not expect both.

- The core and the DRM backend both treat "the device went away" as a state,
  not an error code; a fence error should map the same way only when the
  device is gone, otherwise to a refused submission.
- `IN_FENCE_FD` is per plane; `OUT_FENCE_PTR` is per CRTC. A buffer fence
  maps naturally to the first; a release for a single buffer does not map to
  the second. This is why release stays event-based for now.
- Whether the i.MX95 display driver of the board's kernel exposes
  `IN_FENCE_FD` is **not known**; it is a generic atomic-helper property on
  planes of drivers using the atomic helpers, but whether it appears must be
  read from the probe output (WP0, `docs/platform-capabilities.md`), not
  assumed.
- Implicit sync on imported dma-bufs is a separate question from explicit
  fences; both need an answer for GPU producers and neither is answered here.

## 6. Wording advice for the M1 report, condition 5

Status: **not implemented**.

No report text was written by the fence work. The
advice stands: host evidence supports "the request is built correctly on
recorded topologies", not "synchronization verified" or "fences supported".
The in-fence check that a later run would need on the i.MX95 is designed in
[`fences/imx95-board-check-design.md`](fences/imx95-board-check-design.md)
(read from source; a design, nothing run; it belongs to plan #453).

If fences are not implemented when the report is written, the report must say
so in the condition 5 entry, not leave it to be inferred. Suggested text, to
be adjusted to what the evidence shows; a clause is only to be used if the
run backs it:

> **Condition 5 — submission, latch and release.** `submitted`, `latched`
> and `released` are separate events in the engine and in the harness log.
> Synchronization fences (`IN_FENCE_FD` / `OUT_FENCE_PTR`) are **not
> implemented** in this milestone: `composition-drm` sets neither property.
> Readiness is expressed by the producer: the harness draws each buffer
> completely with the CPU (dumb buffers) and only then calls `finish_write`,
> before the frame containing it is submitted; the engine refuses a frame
> that uses a buffer not declared finished. A buffer is reused only after the
> engine's `Released` event, which is raised only after the page-flip event
> of the commit that replaced it. The tests show [results: number of
> frames, ordering violations, `latched + dropped = submitted`, dropped
> count, checksum readback]. This establishes the lifecycle for CPU-written
> buffers. It does **not** show that a buffer written asynchronously by a
> GPU, decoder or camera is complete at scanout: no such producer was used,
> and no acquire-fence or implicit-synchronization behaviour was tested.
> The external-producer scenario passes dma-bufs that were completely drawn
> before they were sent. Latency is measured from the commit call to the
> engine's `Presented` event, which includes wake-up time.

Advice:

- Verdict wording: **passed for CPU-written buffers**, with the limitation
  stated in the same paragraph; do not write "synchronization verified" or
  "fences supported". If any ordering violation or unexplained dropped frame
  occurred, report it with its count; do not omit a zero.
- Do not claim that release is "as early as possible"; it is conservative
  (§1.5).
- Do not cite the vkms results as evidence for i.MX95; vkms timing and
  fence behaviour differ from the DPU.
- Add the fence gap to the list of open issues (M1 follow-up, WP5), with a
  pointer to this document.
- If a later run does implement `IN_FENCE_FD`, the entry needs a separate
  sentence with the property's presence in the probe output, the test that
  held a fence unsignalled and showed the previous frame stayed on screen,
  and the kernel's behaviour for an errored fence.

## 7. Open questions (for whoever implements)

Status: **answered (source)**.

This is a partial answer only. Question 3 is decided by the code
(host) and questions 2 and 4 have source reads; question 1 and the
kernel-behaviour part of question 2 stay open until a probe or run exists.

Answers as far as the tree gives them:

- Question 1 (display driver lists `IN_FENCE_FD`?): not answered. The probes
  recorded in the repository are tabulated in
  [`fences/property-presence.md`](fences/property-presence.md) (each row
  "observed <date> (recorded probe)"); no i.MX95 probe is among them. The
  driver source read is [`fences/imx95-dpu-source.md`](fences/imx95-dpu-source.md)
  (read from source).
- Question 2 (`NONBLOCK` and `PAGE_FLIP_EVENT`): vkms does not wait on a
  non-blocking commit ([`fences/vkms-source.md`](fences/vkms-source.md), read
  from source). Not observed in a run. Other drivers: the per-driver notes
  listed in [`fences/`](fences/README.md) (read from source).
- Question 3 (token or per-layer fence): per-buffer token, `Layer` unchanged
  (host, read from source); the C ABI followed it (§3.4).
- Question 4 (`LatchTimeout` while waiting on a fence): not suspended. The
  engine has a separate `set_readiness_timeout`, off by default, and the DRM
  module doc says a fence nobody signals delays the flip event past
  `latch_timeout` (read from source).

The original questions:

- Does the board's display driver list `IN_FENCE_FD` on its planes? (probe
  output, WP0.)
- Do the vkms version in CI and the board kernel honour `IN_FENCE_FD` with
  `NONBLOCK` and `PAGE_FLIP_EVENT`, and when is the flip event delivered
  relative to fence signal?
- Token or per-layer fence (§3.1): decide before the ABI is frozen.
- Whether `LatchTimeout` should be suspended while a frame is waiting on an
  acquire fence (a frame waiting on a fence is not late).
