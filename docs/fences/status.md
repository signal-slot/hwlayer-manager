# Fence implementation status per sync-fences section

State of [`../sync-fences.md`](../sync-fences.md) sections 3 to 7 on the
integration tip (commit 451ad0357d913c578221173696e1936b8992cce2,
2026-11-29). `sync-fences.md` still says "not implemented" for the whole of
§3; this note says which parts have since landed. It changes no other
document.

Evidence tags:

- **host**: a `cargo test` on the development host, with no kernel DRM device
  and no board. A test is cited only if it exists on the tip.
- **vkms**: a reported run of `scripts/vkms-vm-test.sh` inside a QEMU/TCG VM. The
  runs recorded here are dated 2026-12-08 on kernel 6.8.0-149-generic. A vkms
  row without a date is a test that exists, not a result.
- **read from source**: a statement about code or a doc in this repository at
  the commit above, or about kernel source as read in
  [`vkms-source.md`](vkms-source.md).

Nothing here is observed on a board, and nothing here claims milestone M1,
M2 or M3. Host evidence never stands in for a board: each board's display
driver, kernel and fence behaviour are separate questions (the board check
still to be run is designed in
[`imx95-board-check-design.md`](imx95-board-check-design.md)).

Status words: **implemented** (the design exists and is tested at the stated
evidence level), **partial** (the table says what exists), **not
implemented** (nothing merged on the tip; work in progress counts as not
implemented yet).

## Summary

| Section | Topic | Status |
|---|---|---|
| 3.1 | Core readiness token | implemented (per-buffer form); early release part not implemented |
| 3.2 | Linux DRM backend | partial |
| 3.3 | Zephyr / MCU | not implemented |
| 3.4 | C ABI | not implemented yet |
| 4 | Minimum for M1 versus later | partial |
| 5 | Compatibility and risk notes | partial |
| 6 | Wording advice for the M1 report | not implemented (no report written) |
| 7 | Open questions | partial |

## 3.1 Core: a readiness token

Status: **implemented**, in the per-buffer form that §3.1 prefers.

| Claim | Code | Test | Tag |
|---|---|---|---|
| `ReadyToken(u64)` opaque token and a per-buffer readiness table; the core never interprets it | `crates/composition-core/src/readiness.rs` | unit tests in the same file (`readiness_*`) | host |
| Token attached at finish-write time with `Engine::finish_write_pending`; `finish_write` unchanged | `crates/composition-core/src/engine.rs` | `crates/composition-fake/tests/readiness.rs` | host |
| A pending buffer refuses submit with `PresentError::BufferNotReady` on a backend that does not wait | `engine.rs`, `presentation.rs` | `readiness_pending_refuses_submit_on_a_non_waiting_backend` | host |
| A signalled token (`Engine::readiness_signalled`) allows submit | `engine.rs` | `readiness_signalled_allows_submit` | host |
| A waiting backend (`DisplayBackend::waits_for_readiness`, `set_readiness`) gets the token; its latch ends the pending state | `crates/composition-core/src/backend.rs` | `readiness_waiting_backend_receives_the_token_and_latches_after_signal` | host |
| Failure (`readiness_failed`) and timeout (`set_readiness_timeout`) are observable: refusal on a non-waiting backend, `DisplayEvent::Dropped` for a submission a waiting backend holds; the buffer stays refused until written again | `engine.rs` | `readiness_failed_*`, `readiness_timed_out_*`, `readiness_timeout_is_off_by_default` | host |
| A token that never signals keeps the old frame; a buffer is never released twice | `engine.rs` | `readiness_token_that_never_signals_keeps_the_old_frame`, `readiness_never_releases_twice` | host |
| Callers that do not use tokens see no change | | `readiness_frames_without_tokens_behave_as_before` | host |
| `Layer` and `Capabilities` are unchanged | `types.rs`, `caps.rs` | | read from source |
| `composition-core` stays `no_std`, dependency-free, `#![forbid(unsafe_code)]` | `crates/composition-core/src/lib.rs`, `Cargo.toml` | | read from source |
| Backend-reported early release (`Released` before the replacing latch) and a release token for the producer | none | none | not implemented; release is still at the replacing latch |

## 3.2 Linux DRM backend

Status: **partial**. The property plumbing exists; the link from the core
token to it does not yet.

| Claim | Code | Test | Tag |
|---|---|---|---|
| `IN_FENCE_FD` (plane) and `OUT_FENCE_PTR` (CRTC) are discovered by name as optional properties; presence is reported per plane and per output, not in `Capabilities` | `crates/composition-drm/src/fence.rs` | `crates/composition-drm/tests/fence_recorded.rs` (`every_recorded_plane_lists_in_fence_fd_and_every_crtc_out_fence_ptr`, `out_fence_ptr_is_reported_only_where_listed_and_never_requested`; the second name is historical, see the request row below) | host |
| Presence in each recorded topology as in [`property-presence.md`](property-presence.md) | `crates/composition-drm/tests/data` | `scripts/check-fence-presence.sh` | host (recorded probe files; no fence was attached in those runs) |
| `DrmBackend::set_acquire_fence` attaches a `sync_file` to an imported buffer; at commit the plane's `IN_FENCE_FD` is set | `fence.rs` | `a_fenced_buffer_sets_in_fence_fd_on_its_plane_at_commit`, `a_buffer_shown_twice_is_fenced_on_both_planes`, `replacing_and_clearing_a_fence` | host |
| `check` passes a duplicate of the descriptor (`TEST_ONLY`); the commit keeps the real one | `fence.rs` | `the_check_passes_a_duplicate_and_the_commit_keeps_the_fence` | host |
| A fenced buffer on a plane without `IN_FENCE_FD` is `BackendError::Rejected` | `fence.rs` | `a_fenced_buffer_on_a_plane_without_in_fence_fd_is_rejected` | host |
| A frame without fences adds nothing to the request | `fence.rs` | `a_frame_without_fences_adds_nothing_to_the_request` | host |
| A kernel refusal that goes away without the fences is `BackendError::Platform` with the errno; no new `BackendError` variant | `fence.rs` | request building only on the host | read from source |
| Commit with a signalled `sync_file`, and with a descriptor that is not a `sync_file` | | `crates/composition-drm/tests/vkms_fence.rs` (`#[ignore]`) | vkms (kernel 6.8.0-149-generic, QEMU/TCG, 2026-12-08): not-a-sync-file PASS; signalled SKIP (syncobj not supported); engine token PARTIAL; chained in-fence (an earlier flip's out-fence as `IN_FENCE_FD`) PASS. Not hardware |
| `OUT_FENCE_PTR` is requested on real commits (`Purpose::Commit`) for an output whose CRTC lists it, with one entry on that CRTC; a CRTC without the property gets none and its request is unchanged. `check` (`TEST_ONLY`) never carries it. The kernel's descriptor is adopted into an `OwnedFd` by `composition_fd::OutFenceSlot` (the only `unsafe`; the DRM crate stays `forbid(unsafe_code)`), kept per output until the next successful commit on that output replaces and closes it or `take_out_fence` hands it to the caller (the page-flip latch does not close it); a failed commit discards the slot. `require_out_fence(output, true)` is the per-output opt-in to make the out-fence mandatory: a frame on a CRTC without the property is then `BackendError::Rejected` (off by default; where the CRTC lists the property it is requested either way) | `crates/composition-drm/src/outfence.rs` (`DrmBackend::require_out_fence`, `out_fence`, `take_out_fence`, `out_fences`), `fence.rs` module doc, `crates/composition-fd/src/lib.rs` (`OutFenceSlot`) | `crates/composition-drm/tests/fence_out_request.rs` (`a_real_commit_requests_out_fence_ptr_on_every_crtc_that_lists_it`, `a_check_never_requests_out_fence_ptr`, `a_crtc_without_out_fence_ptr_gets_no_request`, `a_required_out_fence_on_a_crtc_without_the_property_is_rejected`, `at_most_one_out_fence_entry_per_crtc_per_commit`, `each_commit_has_its_own_cell_and_keeps_nothing_the_kernel_did_not_write`), `fence_test_only.rs` (`a_test_only_request_never_requests_out_fence_ptr`), `fence_recorded.rs` (`every_recorded_plane_lists_in_fence_fd_and_every_crtc_out_fence_ptr`) | host, read from source (request building on recorded topologies; vkms (kernel 6.8.0-149-generic, QEMU/TCG, 2026-12-08): `vkms_outfence` FAIL before the out-fence lifetime fix, PASS after it; not hardware) |
| `DrmBackend` honours core readiness tokens (`waits_for_readiness`, `set_readiness`) | none on the tip | none | not implemented yet (in progress) |
| A fence that signals with an error leads to a refused frame or an unshown buffer | | | not implemented as tested behaviour; kernel behaviour not run |
| `NONBLOCK` with an unsignalled in-fence defers the commit inside the kernel (vkms does not wait on a non-blocking commit) | | | read from source ([`vkms-source.md`](vkms-source.md) §1); not run |
| `LatchTimeout` interaction with a frame waiting on a fence | | | not implemented |

## 3.3 Zephyr / MCU

Status: **not implemented**. No MCU backend on the tip implements
`waits_for_readiness` or a flag or callback wait. The only model of a waiting
backend is the fake one (`FakeBackend::set_waits_for_readiness` in
`crates/composition-fake/src/lib.rs`, tested in
`crates/composition-fake/tests/readiness.rs`, host), which says nothing about
Zephyr or the two-plane MCU backend.

| Claim | Code | Test | Tag |
|---|---|---|---|
| Flag or callback readiness on an MCU backend | none | none | not implemented |
| The token type is generic enough for an index into a flag table | `readiness.rs` module doc | | read from source |

## 3.4 C ABI

Status: **not implemented yet** (in progress, not merged).

| Claim | Code | Test | Tag |
|---|---|---|---|
| Fence-carrying finish-write call, fence capability flag, ABI version bump, release fd export | `crates/composition-ffi/src/lib.rs`, `crates/composition-ffi/include/composition_engine.h` | none | not implemented yet |
| Existing C callers see no change: `ce_layer`, `ce_event` and `ce_capabilities` carry no fence field | same files | existing tests of `crates/composition-ffi-staticlib` | read from source |
| The only readiness status in the C ABI is the existing `CE_ERR_BUFFER_NOT_READY` | `lib.rs` | | read from source |

## 4. Minimum for M1 versus later

Status: **partial**. Section 4 is a plan, so its items map to the rows above.

| Item of §4 | Status | Where | Tag |
|---|---|---|---|
| M1 item 1: three-event model with CPU-finished buffers | implemented before the fence work | `crates/composition-core` | read from source |
| M1 item 2: written statement that fences are not implemented | no report is written by this work; the statement must now say that `IN_FENCE_FD` request building exists on the host only | | read from source |
| Later 1: core token, refusal of an unsupported token, fake backend, adversarial orders (never signals, late, error) | implemented | §3.1 table | host |
| Later 2: DRM `IN_FENCE_FD` with vkms and on the board | partial: request building on recorded topologies; vkms (kernel 6.8.0-149-generic, QEMU/TCG, 2026-12-08): chained in-fence PASS, signalled SKIP, engine token PARTIAL; board not run | §3.2 table | host |
| Later 3: C ABI additions | not implemented yet | §3.4 table | |
| Later 4: release fds / `OUT_FENCE_PTR` for external producers | partial: `OUT_FENCE_PTR` is requested on real commits where the CRTC lists it and the descriptor is owned by the backend (`take_out_fence`); handing it to an external producer as a release fence, and any C ABI for it, are not done | §3.2 table | host, read from source |
| Later 5: Zephyr flag or callback | not implemented | §3.3 | |

## 5. Compatibility and risk notes

Status: **partial**.

| Note | Status | Evidence | Tag |
|---|---|---|---|
| `Layer` / `ce_layer` stay unchanged (per-buffer token) | holds on the tip | `types.rs`, header | read from source |
| `Capabilities` / `ce_capabilities` stay unchanged; fence support is reported per plane and per output instead of a capability bit | holds on the tip | `fence.rs` module doc | read from source |
| A lost device stays distinct from a fence error | partial: fence-induced kernel refusals map to `Platform`; other errno use the usual mapping | `fence.rs` module doc | read from source |
| `IN_FENCE_FD` is per plane, `OUT_FENCE_PTR` per CRTC; release stays event-based | holds | `fence.rs` | read from source |
| Whether the i.MX95 kernel lists `IN_FENCE_FD` | not answered: no i.MX95 probe is among the files tabulated in [`property-presence.md`](property-presence.md) | `property-presence.md` | read from source |
| Implicit dma-buf sync versus explicit fences | not answered by any code | | not implemented |

## 6. Wording advice for the M1 report

Status: **not implemented** (no report is produced by this work). The advice
in §6 still applies as written. Host evidence supports "the request is built
correctly on recorded topologies", not "synchronization verified" or "fences
supported".

| Clause §6 requires for a later run | Status | Tag |
|---|---|---|
| Property presence in the probe output of the board | recorded probes of other boards only | read from source |
| A test that held a fence unsignalled and showed the previous frame stayed | engine level only: `readiness_token_that_never_signals_keeps_the_old_frame` (fake backend, not a kernel) | host |
| Kernel behaviour for an errored fence | not tested | not implemented |

## 7. Open questions

Status: **partial**.

| Question | Answer on the tip | Tag |
|---|---|---|
| Does the board's display driver list `IN_FENCE_FD`? | Not answered for the project's boards here. [`property-presence.md`](property-presence.md) tabulates other recorded probes, which are not the board in question. | read from source |
| Do vkms and the board kernel honour `IN_FENCE_FD` with `NONBLOCK` and `PAGE_FLIP_EVENT`, and when is the flip event delivered? | vkms: the kernel source says it does not wait on a non-blocking commit ([`vkms-source.md`](vkms-source.md) §1). Not run on vkms: no test observes flip event timing against a fence signal. The board is not run. | read from source |
| Token or per-layer fence (§3.1)? | Per-buffer token (`finish_write_pending`); `Layer` unchanged. The C ABI is not frozen with it yet (§3.4 not implemented). | read from source, host |
| Suspend `LatchTimeout` while a frame waits on an acquire fence? | Not decided on the tip: `set_latch_timeout` and `set_readiness_timeout` are separate settings, and the DRM backend does not yet wait for core tokens. | read from source |
