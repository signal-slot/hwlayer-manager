# SoW clauses mapped to the fence work

Maps each clause of `SoW.md` about readiness or fences to the section of
[`docs/sync-fences.md`](../sync-fences.md) that designs it and to the code or
test that addresses it. Written against the tree at commit 451ad03 (the
integration tip when this table was made); later changes to the files named
below can make a row stale.

Evidence tags used in the last column:

- **host**: a test in the workspace that runs on a plain host. The host test
  sets named here (`composition-core` unit tests, `composition-fake`
  `readiness`, `composition-drm` `fence_recorded`) passed when this table was
  made.
- **vkms**: a test that needs the kernel's virtual KMS driver. Such tests are
  `#[ignore]`; this item did not run them. A vkms test says nothing about any
  SoC, and no hardware or milestone (M1 to M3) result is claimed anywhere in
  this file.
- **read from source**: the claim comes from reading the named file
  (source of this repository, revision 451ad03), not from running anything.
- **not implemented** / **not measured**: no code or no number exists.

## Table

| SoW clause | Design | Code | Test | Evidence |
|---|---|---|---|---|
| §4.1: "synchronization fences where supported", acquire side (`IN_FENCE_FD`) | [§3.2](../sync-fences.md) acquire fence | `DrmBackend::set_acquire_fence` and the request building in `crates/composition-drm/src/fence.rs`; a fence is set on the plane only if that plane lists `IN_FENCE_FD` | `crates/composition-drm/tests/fence_recorded.rs`: the property is listed on every recorded plane, a fenced buffer sets it on its plane, the check passes a duplicate and the commit keeps the fence, a buffer shown on two planes is fenced on both, replacing and clearing | host (recorded property lists, no kernel call) |
| §4.1, same, plane without the property | §3.2 "if the plane lacks `IN_FENCE_FD`, `check` returns `Rejected`" | `BackendError::Rejected` from `check` and `commit` in `fence.rs` | `fence_recorded.rs`: a fenced buffer on a plane without `IN_FENCE_FD` is rejected | host |
| §4.1, same, commit with a real kernel | §3.2 | same code | `crates/composition-drm/tests/vkms_fence.rs`: a frame with a signalled in-fence is presented (needs a DRM syncobj exported as `sync_file`; the test prints `SKIP` if vkms has none) | vkms (ignored, not run for this table) |
| §4.1, same, fence refused by the kernel | §3.2 "failure behaviour" | a kernel refusal that goes away without the fences becomes `BackendError::Platform` with the `errno`; no new error variant (`fence.rs` module doc) | `vkms_fence.rs`: a descriptor that is not a `sync_file` is refused as a platform error | vkms (ignored, not run for this table); the mapping rule itself: read from source |
| §4.1, release side (`OUT_FENCE_PTR`) | §3.2 "release / out fence", marked optional and not needed for M1 | discovered per output, never requested: owning the returned descriptor needs `unsafe`, and the crate forbids it (`fence.rs` module doc) | `fence_recorded.rs`: out-fence is reported only where listed and never requested; every recorded CRTC lists it | host for presence and "never requested"; the request itself is **not implemented** |
| §4.1, release fence handed to an external producer | §3.2, §3.4 "release export" | none | none | **not implemented** |
| §4.1, capability bit for acquire fences | §3.2 proposes a flag in `Capabilities` | presence is reported by `DrmBackend::plane_in_fence_supported` and `output_out_fence_supported`, not in `Capabilities` (`fence.rs` module doc) | `fence_recorded.rs` (presence on recorded planes) | host; the `Capabilities` flag is **not implemented** (differs from §3.2) |
| §4.1, fences on Zephyr / MCU | [§3.3](../sync-fences.md) | the token of §3.1 is backend-defined, so an MCU backend could wait on a flag; no MCU backend does | none | **not implemented** |
| §4.1, C callers | [§3.4](../sync-fences.md) | no fence function in `crates/composition-ffi` on this tree | none | **not implemented** (another item changes the FFI) |
| §7: "No scanout of a partially rendered/unready buffer", producer-declared | [§1.1](../sync-fences.md) | `Engine::finish_write`, `PresentError::BufferNotReady` | `crates/composition-fake/tests/readiness.rs`: frames without tokens behave as before | host |
| §7, same, content that completes later | [§3.1](../sync-fences.md) readiness token | `crates/composition-core/src/readiness.rs` (`ReadyToken`, `ReadinessState`, one entry per buffer); `Engine::finish_write_pending`, `readiness_signalled`, `readiness_failed`, `set_readiness_timeout` | `readiness.rs` (fake): a pending token refuses submit on a backend that does not wait; a signalled token allows it; a waiting backend receives the token and latches after the signal; a shared token covers every buffer. Unit tests in the core `readiness.rs`: pending until signalled, shared token, one entry per buffer | host |
| §7, same, a fence or wait that fails | §3.1 "defined refusal", §3.2 "failure behaviour" | `Engine::readiness_failed` and the readiness timeout; the buffer is refused until written again; a submission a waiting backend still holds is reported as `DisplayEvent::Dropped` | `readiness.rs` (fake): failed refuses a new frame until rewritten; failed or timed out on a waiting backend drops the submission; timed out on a non-waiting backend is refused; timeout is off by default; a late signal after failure changes nothing (core unit test) | host |
| §7, same, a backend that cannot wait | §3.1 "never silently ignore" | a pending token is refused with `BufferNotReady` unless `DisplayBackend::waits_for_readiness` | `readiness.rs` (fake), the non-waiting cases above | host |
| §7, the kernel holds scanout until the fence signals | §3.2 | `IN_FENCE_FD` semantics of the kernel | vkms source read in [`vkms-source.md`](vkms-source.md); `vkms_fence.rs` presents a frame with a signalled fence | read from source for the kernel behaviour; vkms (ignored, not run for this table) for the commit; behaviour with an unsignalled fence **not measured** |
| §7, core tokens turned into acquire fences by the DRM backend | §3.1 with §3.2 | `fence.rs` takes the descriptor through `DrmBackend::set_acquire_fence`; the core never sees it. No code connects a core `ReadyToken` to it on this tree | none | **not implemented** (another item changes `fence.rs` and `lib.rs`) |
| §7: "No reuse of a displayed or pending buffer before the backend reports it safe", with tokens | [§3.1](../sync-fences.md) release rule | the engine releases a buffer at the replacing latch | `readiness.rs` (fake): never releases twice | host (fake backend only) |
| §7: separate submitted / latched / released events | [§1](../sync-fences.md), gaps row in §2 | `DisplayEvent` in `composition-core`; release is tied to the replacing latch | `crates/composition-fake/tests/readiness.rs` checks the event lists (presented, dropped) for readiness cases | host for the CPU-written and token cases on the fake backend; DRM events: read from source only |
| §7, same, an earlier release event | §3.1 `Released` variant | none | none | **not implemented** |
| §7: dropped or overwritten frames observable | §3.1 failure rule | `DisplayEvent::Dropped` for a submission whose readiness failed or timed out | `readiness.rs` (fake), failed and timed-out cases | host |
| §6 (planner) as it applies | [§3.2](../sync-fences.md) "`check` returns `Rejected`" so the planner can try a plane that has the property | `Rejected` from `check` when the plane lacks `IN_FENCE_FD` | `fence_recorded.rs` rejection test | host; whether a planner then picks another plane with the property: **not measured** |
| SoW §10 metric "time from ready buffer to latch" | none yet | none | none | **not measured** |

## What this table does not claim

- Nothing here was run on a board. M1, M2 and M3 acceptance is not claimed;
  an in-fence check on a board belongs to a later board plan.
- Fence timing under load, latch timing with an unsignalled fence and the
  `latch_timeout` interaction of [§3.2](../sync-fences.md) "non-blocking" are
  **not measured**.
- The vkms rows are written from the test files and the source read. They
  stay unverified until `scripts/vkms-vm-test.sh` has run in a throwaway VM.
