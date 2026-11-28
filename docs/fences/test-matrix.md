# Fence test matrix: sync-fences §3 to §7

Maps each subsection of [docs/sync-fences.md](../sync-fences.md) §3 to §7 to
the test that is meant to cover it, and to the board check that comes later.
It is a planning matrix, not a result report.

Tags:

- **host**: runs on the development host with `cargo test --workspace`
  (fake backend, recorded topologies, C test against the static library).
- **vkms**: the `#[ignore]` test run only inside the VM through
  `scripts/vkms-vm-test.sh`. vkms is a software driver; it is not evidence
  for any board's display driver.
- **not covered**: no host or vkms test exists or is planned for it.

Status of tests: every test file named below belongs to an item of plan #474
that is still being written when this matrix is written. All are **planned**;
this matrix does not check that they exist or pass. Update the status column
when the items land.

**No row claims hardware.** The board column names the later check that would
be needed; nothing in it has been run. Milestones M1, M2 and M3 are not
claimed by host or vkms results. Board checks: M1 is plan #453 (Verdin
iMX95), M2 is plan #455 (Zephyr side), M3 is plan #465 (AM62P).

Test locations:

- core: `crates/composition-core` readiness tests (host)
- fake: `crates/composition-fake/tests/readiness*.rs` (host)
- drm-recorded: `crates/composition-drm/tests/fence_recorded.rs` (host)
- drm-vkms: `crates/composition-drm/tests/vkms_fence.rs` (`#[ignore]`, vkms)
- ffi-c: `crates/composition-ffi-staticlib/tests/fence.rs` (host)

| Section | Requirement | Test that covers it | Tag | Test status | Board check later |
|---|---|---|---|---|---|
| §3.1 token type | Opaque readiness token in the core; `no_std`, no dependencies, `forbid(unsafe_code)`; core never holds an fd | core readiness tests | host | planned | none needed for the type |
| §3.1 per-buffer slot | Token stored per registered buffer at `finish_write` time; `Layer` and `ce_layer` unchanged | core readiness tests; fake | host | planned | none needed |
| §3.1 state model | Pending readiness refuses submit (`BufferNotReady`); signalled readiness allows it | core readiness tests; fake | host | planned | M1 (#453) for a real producer |
| §3.1 callers without fences | No behaviour change for callers that do not use readiness | existing core and fake tests, unchanged; fake | host | planned (existing tests already present) | none needed |
| §3.1 unsupported token | A backend that cannot wait refuses a frame carrying a token, never ignores it | fake (default fake refuses) | host | planned | M1 (#453), M2 (#455) per backend |
| §3.1 timeout and error | Timeout or error becomes an observable drop or refusal | core readiness tests; fake (never signals, signals late, signals with error) | host | planned | M1 (#453) |
| §3.1 release | `Released` raised once, not before the earlier confirmed event, never twice | fake | host | planned | M1 (#453) |
| §3.2 acquire fence | `IN_FENCE_FD` set on the plane only when a fence is given and the plane lists the property | drm-recorded (property present and absent on recorded topologies); drm-vkms (commit with an in-fence) | host, vkms | planned | M1 (#453) |
| §3.2 missing property | Frame with a fence on a plane lacking `IN_FENCE_FD` is rejected by `check` | drm-recorded | host | planned | M1 (#453) |
| §3.2 capability bit | Absence of the property reported as "acquire fences not supported" | drm-recorded | host | planned | M1 (#453) |
| §3.2 `TEST_ONLY` | Duplicate fd passed for the test so the real commit keeps the fence | drm-vkms | vkms | planned | M1 (#453); behaviour on the board kernel is not known |
| §3.2 out fence | `OUT_FENCE_PTR` requested on the CRTC only where listed | drm-recorded (request built only where listed); drm-vkms | host, vkms | planned | M1 (#453) |
| §3.2 failure | Fence error refused or buffer not shown, reported through the existing backend errors | drm-recorded (error mapping); drm-vkms only if vkms can produce an errored fence | host; vkms not known | planned | M1 (#453) |
| §3.2 non-blocking | Unsignalled in-fence with `NONBLOCK` delays the flip event; `latch_timeout` interaction | drm-vkms | vkms | planned | M1 (#453) |
| §3.3 flag | Readiness flag in a backend-owned table; commit only when set | fake models the flag semantics; the MCU backend itself has no fence test | host (model only) | planned | M2 (#455) |
| §3.3 callback | Backend asks "is token N complete?" from `poll_event` without blocking | fake models it; no MCU backend test | host (model only) | planned | M2 (#455) |
| §3.3 single GO owner | Flag changes when the backend commits, not who commits | none | not covered | none | M2 (#455); AM62P in M3 (#465) |
| §3.3 cache maintenance | Left to platform code | none | not covered | none | M2 (#455), M3 (#465) |
| §3.4 new C functions | Fence-taking finish-write function added; `ce_layer` and `ce_event` not grown; existing C callers still build; header kept in step with `crates/composition-ffi/src/lib.rs` | ffi-c | host | planned | M2 (#455) for the Zephyr build |
| §3.4 capabilities | Flag appended at the end of the struct; `sizeof` change caught by `ce_abi_check`; ABI version bumped | ffi-c | host | planned | none needed |
| §3.4 ownership | Fd owned by the engine on success, by the caller on failure | ffi-c; drm-vkms for the real descriptor | host, vkms | planned | M1 (#453) |
| §3.4 invalid input | Negative or invalid descriptor gives a defined `CE_ERR_*` status; unsupported fence refused | ffi-c | host | planned | M2 (#455) |
| §3.4 release export | `ce_buffer_release_fd` for external producers | none (not for M1) | not covered | none | later than M1 |
| §3.4 thumbv7em | FFI and core still build for the MCU target | build gate (both `thumbv7em` builds), not a test | host (build only) | existing gate | M2 (#455) |
| §4 M1 minimum | Existing three-event model with CPU-written buffers; written statement that fences are not implemented | existing lifecycle tests; the M1 report wording is a document check, not a test | host | existing | M1 (#453) |
| §4 order of later work | Fake adversarial orders first, then DRM, then C ABI, then release fds, then Zephyr | fake, drm-recorded, drm-vkms, ffi-c in that order | host, vkms | planned | M1 (#453), M2 (#455) |
| §4 release fds | Release fds / `OUT_FENCE_PTR` for external producers | none beyond the §3.2 out-fence rows | not covered | none | later than M1 |
| §5 device gone | Fence error maps to "device gone" only when the device is gone, otherwise a refused submission | fake; drm-recorded | host | planned | M1 (#453) |
| §5 per-plane versus per-CRTC | In-fence per plane, out-fence per CRTC; release stays event based | drm-recorded | host | planned | M1 (#453) |
| §5 property presence | Whether the board driver lists `IN_FENCE_FD` is read from probe output, not assumed | drm-recorded uses recorded probes only; other boards' presence is not shown by these tests | host (recorded data) | planned | M1 (#453); M3 (#465) for the AM62P |
| §5 implicit sync | Implicit dma-buf sync versus explicit fences for GPU producers | none | not covered | none | M1 (#453) later, with a GPU producer |
| §6 report wording | M1 report states fences not implemented, or backs each clause with a run | no test of the wording; document scripts only check links and secrets | not covered (documentation) | existing scripts | M1 (#453) |
| §6 vkms not evidence | Do not cite vkms for the i.MX95 | rule only; enforced by the tags in this matrix | not covered (rule) | none | M1 (#453) |
| §6 errored fence entry | Separate sentence for a held fence keeping the previous frame, and for errored-fence behaviour | drm-vkms (held fence); errored fence unknown | vkms for held fence | planned | M1 (#453) |
| §7 driver lists `IN_FENCE_FD` | Probe output of the board | recorded topologies in drm-recorded cover recorded boards only | host (recorded data) | planned | M1 (#453), M3 (#465) |
| §7 NONBLOCK and flip event order | Flip event timing relative to fence signal | drm-vkms observes it on vkms only | vkms | planned | M1 (#453) |
| §7 token versus per-layer | Decision before the ABI is frozen | core readiness tests encode the per-buffer choice | host | planned | none needed |
| §7 `LatchTimeout` while waiting | Whether the timeout is suspended while a frame waits on a fence | core readiness tests and fake, if the timeout policy is decided | host | planned (depends on the policy item) | M1 (#453) |
