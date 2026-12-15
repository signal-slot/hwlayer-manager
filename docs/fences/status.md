# Fence implementation status per sync-fences section

State of [`../sync-fences.md`](../sync-fences.md) sections 3 to 7 on the
integration tip (commit 4cea7760121a277f5b050b0d024658167c21fecc,
2026-12-12). The board rows added on that date cite the first in-fence board
runs: [NanoPC-T6-2](in-fence-nanopc-t6-2-2026-12-12.md) and
[Raspberry Pi 4](in-fence-rpi4-2026-12-12.md). The vkms VM run of
`scripts/vkms-vm-test.sh` for the same change (exit 0, a VM result, not
hardware) is on [`vkms-vm-test-2026-12-12.md`](vkms-vm-test-2026-12-12.md). Both boards are observed 2026-12-12,
portability evidence only; neither took a fence (no `sw_sync` on either
kernel), and the earlier rows keep their own dates. On 2026-12-14 both Raspberry Pi
boards were run again with `--fence-source vgem` and stayed BLOCKED (no vgem module
shipped): [Raspberry Pi 5](in-fence-rpi5-2026-12-14.md) (screen watched through
the KVM) and [Raspberry Pi 4](in-fence-rpi4-2026-12-14.md), see the row for
2026-12-14 in section 4. `sync-fences.md` still says "not implemented" for the whole of
§3; this note says which parts have since landed (the C ABI calls are in §3.4). It changes no other
document.

**OK3572-C (RK3572, VOP2, Forlinx vendor kernel 6.12.58, Buildroot).** The
first board on which a fence was taken: its kernel has `sw_sync`
([observed page](../observed/ok3572-c-2026-12-12.md), observed 2026-12-12), and
[the in-fence page](in-fence-ok3572-c-2026-12-12.md) records F1, F2, F3b and F4
PASS on `HDMI-A-1` and F3a BLOCKED (`sw_sync` cannot signal an error), observed
2026-12-12. The fence source is a software timeline, not a producer; no camera
or KVM, so no screen was seen; portability evidence only, never M1, M2 or M3.
Where the sentences above say "both boards" or "no board took a fence", they
describe the NanoPC-T6-2 and the Pi 4 and are not changed by this board. The
display driver is read from source in
[`../rk3572-display-source.md`](../rk3572-display-source.md).

Evidence tags:

- **host**: a `cargo test` on the development host, with no kernel DRM device
  and no board. A test is cited only if it exists on the tip.
- **vkms**: a reported run of `scripts/vkms-vm-test.sh` inside a QEMU/TCG VM. The
  runs recorded here are dated 2026-12-08 on kernel 6.8.0-149-generic. One more
  VM result: on 2026-12-12 `sh scripts/vkms-harness-test.sh --fences` (the
  `vkms-fences-trace` run) had F1 (fence-hold) PASS with `sw_sync` opened inside
  the VM; VM evidence only, never hardware and never M1, M2 or M3. An older
  claim that vkms F1 fails for lack of a fence source is superseded by it. A vkms
  row without a date is a test that exists, not a result.
- **read from source**: a statement about code or a doc in this repository at
  the commit above, or about kernel source as read in
  [`vkms-source.md`](vkms-source.md).

The board observations here are the three 2026-12-12 portability runs named above (NanoPC-T6-2, Raspberry Pi 4, OK3572-C), later runs dated on their rows, and the two 2026-12-14 Raspberry Pi runs; they are never M1, M2 or M3 evidence, and nothing here claims milestone M1,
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
| 3.4 | C ABI | implemented on the host (read from source): `ce_finish_write_ready`, `ce_buffer_release_fd`; no fence capability flag or ABI version constant; no board run |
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

Status: **partial**. The property plumbing and the link from the core token
to it exist on the host; the board runs so far took no fence.

| Claim | Code | Test | Tag |
|---|---|---|---|
| `IN_FENCE_FD` (plane) and `OUT_FENCE_PTR` (CRTC) are discovered by name as optional properties; presence is reported per plane and per output, not in `Capabilities` | `crates/composition-drm/src/fence.rs` | `crates/composition-drm/tests/fence_recorded.rs` (`every_recorded_plane_lists_in_fence_fd_and_every_crtc_out_fence_ptr`, `out_fence_ptr_is_reported_only_where_listed_and_never_requested`; the second name is historical, see the request row below) | host |
| Presence in each recorded topology as in [`property-presence.md`](property-presence.md) | `crates/composition-drm/tests/data` | `scripts/check-fence-presence.sh` | host (recorded probe files; no fence was attached in those runs). Fresh `fence-caps` on two boards: NanoPC-T6-2 8/8 planes and 2/2 CRTCs, kernel 6.18.65-current-rockchip64 ([page](in-fence-nanopc-t6-2-2026-12-12.md)); Raspberry Pi 4 60/60 planes and 6/6 CRTCs, kernel 6.12.62+rpt-rpi-v8 ([page](in-fence-rpi4-2026-12-12.md)): observed 2026-12-12, portability evidence only; fresh `fence-caps` observed 2026-12-13 on Raspberry Pi 5 (56/56 planes, 4/4 CRTCs), reTerminal CM4 (60/60, 6/6), NanoPC-T6 (8/8, 2/2), OK3572-C (8/8, 2/2) and the Verdin AM62P `tidss` (2/2 planes, 1/1 CRTC; see [`property-presence.md`](property-presence.md)); also observed 2026-12-13: Armadillo X2 imx-drm card1 (2/2 planes, 2/2 CRTCs; [page](release-producer-armadillo-x2-2026-12-13.md)), NanoPC-T6-2 card0 (8/8, 2/2; [page](release-producer-nanopc-t6-2-2026-12-13.md)) and the Verdin AM62P in-fence run ([page](in-fence-verdin-am62p-2026-12-13.md)), pages: [`release-producer-rpi5-2026-12-13.md`](release-producer-rpi5-2026-12-13.md), [`release-producer-reterminal-2026-12-13.md`](release-producer-reterminal-2026-12-13.md), [`release-producer-nanopc-t6-2026-12-13.md`](release-producer-nanopc-t6-2026-12-13.md), [`release-producer-ok3572-c-2026-12-13.md`](release-producer-ok3572-c-2026-12-13.md), [`release-producer-verdin-am62p-2026-12-13.md`](release-producer-verdin-am62p-2026-12-13.md), portability evidence only |
| OK3572-C (RK3572, VOP2): `IN_FENCE_FD` on 8/8 planes (59 77 106 124 149 167 184 203) and `OUT_FENCE_PTR` on 2/2 CRTCs (94 141); the kernel lists a `Writeback-1` connector | | `scripts/check-fence-presence.sh` (reads `in-fence-ok3572-c-2026-12-12/fence-caps.txt`) | observed 2026-12-12 ([observed page](../observed/ok3572-c-2026-12-12.md), [in-fence page](in-fence-ok3572-c-2026-12-12.md), kernel 6.12.58, portability evidence only); the property presence is also read from source for the VOP2 driver family in [`../rk3572-display-source.md`](../rk3572-display-source.md) Q4 |
| `DrmBackend::set_acquire_fence` attaches a `sync_file` to an imported buffer; at commit the plane's `IN_FENCE_FD` is set | `fence.rs` | `a_fenced_buffer_sets_in_fence_fd_on_its_plane_at_commit`, `a_buffer_shown_twice_is_fenced_on_both_planes`, `replacing_and_clearing_a_fence` | host |
| `check` passes a duplicate of the descriptor (`TEST_ONLY`); the commit keeps the real one | `fence.rs` | `the_check_passes_a_duplicate_and_the_commit_keeps_the_fence` | host |
| A fenced buffer on a plane without `IN_FENCE_FD` is `BackendError::Rejected` | `fence.rs` | `a_fenced_buffer_on_a_plane_without_in_fence_fd_is_rejected` | host |
| A frame without fences adds nothing to the request | `fence.rs` | `a_frame_without_fences_adds_nothing_to_the_request` | host |
| A kernel refusal that goes away without the fences is `BackendError::Platform` with the errno; no new `BackendError` variant | `fence.rs` | request building only on the host | read from source |
| Commit with a signalled `sync_file`, and with a descriptor that is not a `sync_file` | | `crates/composition-drm/tests/vkms_fence.rs` (`#[ignore]`) | vkms (kernel 6.8.0-149-generic, QEMU/TCG, 2026-12-08): not-a-sync-file PASS; signalled SKIP (syncobj not supported); engine token PARTIAL; chained in-fence (an earlier flip's out-fence as `IN_FENCE_FD`) PASS. Not hardware |
| `OUT_FENCE_PTR` is requested on real commits (`Purpose::Commit`) for an output whose CRTC lists it, with one entry on that CRTC; a CRTC without the property gets none and its request is unchanged. `check` (`TEST_ONLY`) never carries it. The kernel's descriptor is adopted into an `OwnedFd` by `composition_fd::OutFenceSlot` (the only `unsafe`; the DRM crate stays `forbid(unsafe_code)`), kept per output until the next successful commit on that output replaces and closes it or `take_out_fence` hands it to the caller (the page-flip latch does not close it); a failed commit discards the slot. `require_out_fence(output, true)` is the per-output opt-in to make the out-fence mandatory: a frame on a CRTC without the property is then `BackendError::Rejected` (off by default; where the CRTC lists the property it is requested either way) | `crates/composition-drm/src/outfence.rs` (`DrmBackend::require_out_fence`, `out_fence`, `take_out_fence`, `out_fences`), `fence.rs` module doc, `crates/composition-fd/src/lib.rs` (`OutFenceSlot`) | `crates/composition-drm/tests/fence_out_request.rs` (`a_real_commit_requests_out_fence_ptr_on_every_crtc_that_lists_it`, `a_check_never_requests_out_fence_ptr`, `a_crtc_without_out_fence_ptr_gets_no_request`, `a_required_out_fence_on_a_crtc_without_the_property_is_rejected`, `at_most_one_out_fence_entry_per_crtc_per_commit`, `each_commit_has_its_own_cell_and_keeps_nothing_the_kernel_did_not_write`), `fence_test_only.rs` (`a_test_only_request_never_requests_out_fence_ptr`), `fence_recorded.rs` (`every_recorded_plane_lists_in_fence_fd_and_every_crtc_out_fence_ptr`) | host, read from source (request building on recorded topologies; vkms (kernel 6.8.0-149-generic, QEMU/TCG, 2026-12-08): `vkms_outfence` FAIL before the out-fence lifetime fix, PASS after it; not hardware) |
| OK3572-C: the engine held a fenced frame B on `HDMI-A-1` until the fence signalled (F1: no latch for 5000 ms, A's buffers not released, B latched 15.8 ms after the signal) and presented it after the signal (F2: 20 repetitions, signal to presented 16.0 to 16.2 ms, median 16.2 ms, 0 order violations) | `crates/composition-drm/src/fence.rs` | `drm-harness fences` F1, F2 ([in-fence page](in-fence-ok3572-c-2026-12-12.md)); `scripts/check-fence-order.sh` 0 violations | observed 2026-12-12 (software timeline from `sw_sync`, not a producer; screen not observed, verdicts from log and trace; portability evidence only) |
| `DrmBackend` honours core readiness tokens (`waits_for_readiness`, `set_readiness`, `clear_readiness`, `readiness_failed`) | `crates/composition-drm/src/lib.rs` (`impl DisplayBackend`), `fence.rs` | `crates/composition-drm/tests/fence_readiness_acquire.rs`, `fence_token_lifetime.rs`, `fence_slot_split.rs` | host (request building; no kernel wait observed). Board: not exercised, the F1 hold needs a fence source and both boards had none (observed 2026-12-12, NanoPC-T6-2 and Raspberry Pi 4, portability evidence only) |
| A fence that signals with an error leads to a refused frame or an unshown buffer | | | not implemented as tested behaviour; kernel behaviour not run. F3a (errored fence) BLOCKED `no fence source` on both boards, observed 2026-12-12, portability evidence only (`sw_sync` cannot signal an error in any case, [`in-fence-board-sources.md`](in-fence-board-sources.md)). F3b (bad descriptors) is a different case: PASS on Raspberry Pi 4 (vc4 refused negative, closed and non-`sync_file` descriptors with `EINVAL`, observed 2026-12-12), FAIL on NanoPC-T6-2 (`no connected output`, a setup gap, no request made) |
| OK3572-C F3a (errored fence): BLOCKED `no fence source that can signal an error`. F3b (bad descriptors): PASS, `EINVAL` for a negative, a closed and a non-`sync_file` descriptor, frame A stayed | | `drm-harness fences` F3a, F3b | observed 2026-12-12 (portability evidence only; that a closed descriptor gives `EINVAL` matches DRM core read from source in [`drm-core-atomic-uapi.md`](drm-core-atomic-uapi.md) for v6.18, the match with this 6.12 vendor kernel is inferred) |
| `NONBLOCK` with an unsignalled in-fence defers the commit inside the kernel (vkms does not wait on a non-blocking commit) | | | read from source ([`vkms-source.md`](vkms-source.md) §1); not run. Board: F1 and F4 BLOCKED `no fence source` on NanoPC-T6-2 and Raspberry Pi 4, so no board deferral was observed (2026-12-12, portability evidence only) |
| OK3572-C F1 and F4: a `NONBLOCK` commit with an unsignalled `IN_FENCE_FD` was accepted and the flip was held by the kernel until the signal (F1, above) | | `drm-harness fences` F1, F4 | observed 2026-12-12 (software timeline; which kernel code path waits was not determined, and the mainline VOP2 reading in [`rk3588-vop2-source.md`](rk3588-vop2-source.md) is inferred to be the same family, not cited as the cause) |
| OK3572-C F4 (fence wait versus `latch_timeout`): PASS. With a latch timeout of 2500 ms below the 5000 ms hold a `latch_timeout` was reported (2506 ms after the commit) and the submission stayed pending, then latched 16.1 ms after the signal; with 10000 ms none was reported | | `drm-harness fences` F4 | observed 2026-12-12 (portability evidence only; the design predicted this caveat, inferred there) |
| `LatchTimeout` interaction with a frame waiting on a fence | | | not implemented. F4 (fence wait versus `latch_timeout`) BLOCKED `no fence source` on NanoPC-T6-2 and Raspberry Pi 4, observed 2026-12-12, portability evidence only |

## 3.3 Zephyr / MCU

Status: **host-implemented for the two-plane C backend; QEMU run once;
AM62P R5F board run display-less, observed 2026-12-12; real DMA-done interrupts and display not measured**. `backends/twoplane/ce_twoplane.c` waits for readiness
through a flag table and `ce_twoplane_readiness_ops` (see
[`zephyr-readiness.md`](zephyr-readiness.md)). No Zephyr display driver
implements it; the only hardware run is the display-less AM62P R5F one below. The fake backend
(`FakeBackend::set_waits_for_readiness`,
`crates/composition-fake/tests/readiness.rs`, host) is a separate model.

| Claim | Code | Test | Tag |
|---|---|---|---|
| Flag readiness on an MCU backend: a frame whose token flag is unset is held in `commit`, written by `poll_event` on the engine thread once the flag is set; one GO/commit owner | `backends/twoplane/ce_twoplane.c` (`twoplane_commit`, `twoplane_poll_event`, `ce_twoplane_token_ready`, `ce_twoplane_readiness_ops`) | `backends/twoplane/tests/twoplane_readiness.rs`: `ready`, `never_ready`, `failed`, `token_reused_after_release`, `failed_after_flag_set` | host (fake driver) |
| `ce_readiness_ops` layout and constants match the header | `crates/composition-ffi/src/lib.rs`, `crates/composition-ffi/include/composition_engine.h` | `crates/composition-ffi/tests/abi_readiness.rs` | host |
| The readiness hooks on an emulated Cortex-M4 (ready, failed, timeout) | `tests/zephyr/qemu_engine/src/twoplane_ready.c` | `qemu-twoplane-readiness-2026-12-12.md` | QEMU (2026-12-12, `mps2/an386`), not hardware; `token_reused_after_release` and `failed_after_flag_set` not run in QEMU |
| Readiness wait on the AM62P R5F, display-less (timer interrupt or second thread sets the flag): 4 runs, all `RESULT PASS`; `set-to-wake` 1184 to 3026 cycles (1.5 to 3.8 µs) over 512 repetitions | `tests/board/am62p_r5f_readiness/` | [`am62p-r5f-readiness-2026-12-12.md`](am62p-r5f-readiness-2026-12-12.md) | board (Verdin AM62P MCU R5F), observed 2026-12-12; portability evidence only, nothing toward M3 |
| Readiness on the i.MX 95 M7, a real DMA-done interrupt, the display, a Zephyr display driver wait, anything toward M3 | | | not measured |
| The token type is generic enough for an index into a flag table | `readiness.rs` module doc; used by `ce_twoplane.c` | | read from source, host |

## 3.4 C ABI

Status: **partial, host only**. Both calls exist in `crates/composition-ffi/src/lib.rs`
and `crates/composition-ffi/include/composition_engine.h` (read from source). No
board or Zephyr run of them is recorded here (not measured).

| Claim | Code | Test | Tag |
|---|---|---|---|
| Readiness-carrying finish-write call: `ce_status ce_finish_write_ready(ce_engine *engine, uint32_t buffer, uint64_t token)`. The token is an opaque `u64` (`ReadyToken`), not a fence fd; token 0 is refused with `CE_ERR_INVALID_ARGUMENT`; it calls `finish_write_pending` (added in commit `0798ee7f`) | `crates/composition-ffi/src/lib.rs` (`ce_finish_write_ready`), `crates/composition-ffi/include/composition_engine.h` | Rust-side tests of the readiness C ABI (commits `1613c0d3`, `b2f3d392`, `4fbff127`, `e96e8064`) | read from source, host |
| Release fd export: `ce_status ce_buffer_release_fd(ce_engine *engine, uint32_t buffer, int32_t *fd_out)`, with the hook `ce_release_fence_ops` registered by `ce_set_release_fence_ops` (size-checked, `CE_SET_RELEASE_FENCE_OPS`). Takes the fd at most once per `CE_EVENT_RELEASED`; the caller owns it; `CE_ERR_NO_RELEASE_FENCE` (-40) when there is none. Added in commit `88355a06` | `crates/composition-ffi/src/lib.rs` (`ce_buffer_release_fd`, `ce_set_release_fence_ops`), `crates/composition-ffi/include/composition_engine.h` | | read from source, host |
| Fence capability flag and ABI version bump | `lib.rs`, `composition_engine.h` | none | not implemented: no fence field in `ce_capabilities` and no ABI version constant were found; `ce_abi_check` / `CE_ABI_CHECK()` compares structure sizes only (read from source) |
| Producer side of a fence fd on a board through these calls, Zephyr | | | not measured |
| Existing C callers see no change: `ce_layer`, `ce_event` and `ce_capabilities` carry no fence field | same files | existing tests of `crates/composition-ffi-staticlib` | read from source |
| The only readiness status in the C ABI is the existing `CE_ERR_BUFFER_NOT_READY` | `lib.rs` | | read from source |

## 4. Minimum for M1 versus later

Status: **partial**. Section 4 is a plan, so its items map to the rows above.

| Item of §4 | Status | Where | Tag |
|---|---|---|---|
| M1 item 1: three-event model with CPU-finished buffers | implemented before the fence work | `crates/composition-core` | read from source |
| M1 item 2: written statement that fences are not implemented | no report is written by this work; the statement must now say that `IN_FENCE_FD` request building exists on the host only | | read from source |
| Later 1: core token, refusal of an unsupported token, fake backend, adversarial orders (never signals, late, error) | implemented | §3.1 table | host |
| Later 2: DRM `IN_FENCE_FD` with vkms and on the board | partial: request building on recorded topologies; vkms (kernel 6.8.0-149-generic, QEMU/TCG, 2026-12-08): chained in-fence PASS, signalled SKIP, engine token PARTIAL; boards: first runs observed 2026-12-12 (NanoPC-T6-2, Raspberry Pi 4, portability evidence only) took no fence, F1 to F4 BLOCKED `no fence source`, F3b PASS on the Pi 4 and FAIL (`no connected output`) on the NanoPC-T6-2; OK3572-C (observed 2026-12-12, portability evidence only): F1, F2, F3b and F4 PASS with a `sw_sync` timeline on `HDMI-A-1`, F3a BLOCKED; i.MX95 not run | §3.2 table | host |
| Later 3: C ABI additions | partial: `ce_finish_write_ready` (opaque `u64` token) and `ce_buffer_release_fd` exist; no fence capability flag, no ABI version constant; no board run | §3.4 table | host, read from source |
| Later 4: release fds / `OUT_FENCE_PTR` for external producers | partial: `OUT_FENCE_PTR` is requested on real commits where the CRTC lists it and the descriptor is owned by the backend (`take_out_fence`); handing it to an external producer as a release fence, are not done at the host level (the C ABI part, `ce_buffer_release_fd`, exists: §3.4, read from source) | §3.2 table | host, read from source |
| Later 4 (update, observed 2026-12-12): release fd handed to the producer through `Released` | host: `composition-drm` keeps, per buffer a commit will release, a shared handle on that commit's `OUT_FENCE_PTR` sync_file and the producer takes it once with `take_release_fence(buffer)` on `DisplayEvent::Released` (commit `544243a2`; `#![forbid(unsafe_code)]` kept; C API unchanged, at that date there was no `ce_buffer_release_fd`; it exists on the tip, §3.4). vkms VM, exit 0 (a VM result, not hardware): `vkms_release_fence` PASS, the fd is returned right after the commit and signals with the flip ([`vkms-vm-test-2026-12-12-outfence.md`](vkms-vm-test-2026-12-12-outfence.md)). Board, NanoPC-T6 (RK3588, VOP2), measured 2026-12-12: `OUT_FENCE_PTR` present, the fd signals at the latch within one poll wakeup (fence minus flip 0 ns on 898/898 frames after the modeset), every replaced buffer got its release fd (`release_missing=0`), PASS ([`out-fence-nanopc-t6-2026-12-12.md`](out-fence-nanopc-t6-2026-12-12.md)). Not measured on the NanoPC-T6: the kernel's own signal timestamp (no `SYNC_IOC_FILE_INFO` wrapper), the external-producer `SCM_RIGHTS` path on a board, the at-most-once check on a board. Boards, observed 2026-12-12, portability evidence only: Raspberry Pi 5 (BCM2712; [`out-fence-rpi5-2026-12-12.md`](out-fence-rpi5-2026-12-12.md)), Raspberry Pi 4 (BCM2711, vc4; [`out-fence-rpi4-2026-12-12.md`](out-fence-rpi4-2026-12-12.md)) and STM32MP257F-DK (LTDC; [`out-fence-stm32mp257f-dk-2026-12-12.md`](out-fence-stm32mp257f-dk-2026-12-12.md)) each ran `fence-caps`, `out-fence-timing --frames 120` and `fence_chain`: VERDICT out-fence-timing PASS and VERDICT fence-chain PASS on all three; 120 out-fences and 119 release fences each (frame 0 replaced nothing), `same_wakeup=yes` on 119 of 120 (frame 0 excepted), `fence_minus_flip_ns` min/median/max 0/0/4203 (RPi5), 0/0/9537 (RPi4), 0/0/15925 (STM32MP257F-DK), the maximum being frame 0 each time. Same-wakeup is the resolution limit of the method: the kernel's order of out-fence and flip event is not visible. The RPi4 kernel has no `sw_sync`, so no unsignalled in-fence was held there. Not measured on these boards: the kernel's own signal time, the `--producers external` `SCM_RIGHTS` path, whether an in-fence delays a commit, the screen. The earlier "Later 4" row above stays as its own record. Portability evidence only; no claim about M1, M2 or M3 is made | §3.2, §3.4 | `crates/composition-drm/tests/release_fence.rs`; `crates/composition-drm/tests/vkms_outfence.rs`; `docs/fences/out-fence-nanopc-t6-2026-12-12.md`; `docs/fences/out-fence-rpi5-2026-12-12.md`; `docs/fences/out-fence-rpi4-2026-12-12.md`; `docs/fences/out-fence-stm32mp257f-dk-2026-12-12.md` |
| Later 4 and implicit sync (update, observed 2026-12-12): OK3572-C out-fence and implicit-sync board runs, vkms VM implicit run | Board, OK3572-C (RK3572, VOP2, Forlinx vendor kernel 6.12.58), observed 2026-12-12, portability evidence only: `fence-caps` lists `OUT_FENCE_PTR` on CRTC 94 and CRTC 141 and `IN_FENCE_FD` on 8 of 8 planes (nothing new against the in-fence row of [`property-presence.md`](property-presence.md)); `out-fence-timing` VERDICT PASS for 300 and 600 frames and `fence_chain` VERDICT PASS (8 frames, all latched), fence minus flip 0 ns on frames 1 and up ([`out-fence-ok3572-c-2026-12-12.md`](out-fence-ok3572-c-2026-12-12.md)); the kernel's own signal time there: not measured. Implicit dma-buf sync, a `sw_sync` write fence imported with `DMA_BUF_IOCTL_IMPORT_SYNC_FILE` (a software timeline, not a producer): on the same board `implicit-hold` PASS (no latch for 5000 ms, frame A's buffers not released) and `implicit-override` PASS (an explicit `IN_FENCE_FD` overrode the implicit fence), one sample each, screen not observed ([`implicit-sync-ok3572-c-2026-12-12.md`](implicit-sync-ok3572-c-2026-12-12.md)); in the vkms VM, exit 0, hold PASS and override PASS, a VM result ([`vkms-vm-test-2026-12-12-implicit.md`](vkms-vm-test-2026-12-12-implicit.md)). Read from source: [`implicit-sync-prepare-fb-source.md`](implicit-sync-prepare-fb-source.md) (implicit fences, import and the explicit override) and [`sync-file-info-timestamp-source.md`](sync-file-info-timestamp-source.md) (what the `SYNC_IOC_FILE_INFO` timestamp means for an out-fence). Not covered: a blocking commit with a held fence, the exported dma-buf as a read fence, the external-producer `SCM_RIGHTS` path. The earlier rows stay as their own record. No claim about M1, M2 or M3 is made | §3.2, §3.4 | `docs/fences/out-fence-ok3572-c-2026-12-12.md`; `docs/fences/implicit-sync-ok3572-c-2026-12-12.md`; `docs/fences/vkms-vm-test-2026-12-12-implicit.md` |
| Later 4 (update, observed 2026-12-13): external-producer release-fence run, five boards, plus the first tidss fence result under Torizon | Board runs of the merged `drm-harness --producers external` release-fence scenario (`release-producer-board-run.sh` with `display-guard.sh`, summarised by `release-producer-summary.py`), each with `fence-caps` and `out-fence-timing --frames 120`, observed 2026-12-13, portability evidence only. On all five boards `RELEASE_PRODUCER_VERDICT PASS 1198 fences sent and received, 1194 waited signalled, 4 unwaited`: 1198 sent, 1198 received, 1194 waited, 1198 of 1198 already signalled on receipt, so the blocking-wait branch (a producer waiting on a still-pending fence) was not exercised on any of them; no double fence, no double release; `rotate` PASS. `VERDICT out-fence-timing PASS 120 frames` on all five, `same_wakeup` yes on 119 of 119 frames after the modeset, `fence_minus_flip_ns` 0 ns on those frames. Raspberry Pi 5 (BCM2712, vc4, kernel 6.18.50+rpt-rpi-2712; [`release-producer-rpi5-2026-12-13.md`](release-producer-rpi5-2026-12-13.md)): `fence-caps` `OUT_FENCE_PTR` on 4/4 CRTCs, `IN_FENCE_FD` on 56/56 planes. reTerminal CM4 (BCM2711, vc4, kernel 6.12.47+rpt-rpi-v8; [`release-producer-reterminal-2026-12-13.md`](release-producer-reterminal-2026-12-13.md)): 6/6 CRTCs, 60/60 planes. NanoPC-T6 (RK3588, VOP2, kernel 6.18.55-current-rockchip64; [`release-producer-nanopc-t6-2026-12-13.md`](release-producer-nanopc-t6-2026-12-13.md)): 2/2 CRTCs, 8/8 planes; `rotate` reports 3 missed vblanks. OK3572-C (RK3572, VOP2, vendor kernel 6.12.58, no systemd so `display-guard.sh` printed `no-systemd`; [`release-producer-ok3572-c-2026-12-13.md`](release-producer-ok3572-c-2026-12-13.md)): 2/2 CRTCs, 8/8 planes. Verdin AM62P (A53 Linux, `tidss`, Torizon, vendor kernel 6.6.138-7.6.1; [`release-producer-verdin-am62p-2026-12-13.md`](release-producer-verdin-am62p-2026-12-13.md)): the first observed `tidss` fence result under Torizon (before this, `tidss` was only read from source in [`am62p-tidss-source.md`](am62p-tidss-source.md)): `OUT_FENCE_PTR` on CRTC 38, `IN_FENCE_FD` on planes 31 and 41, frame 0 (the modeset) signalled at commit. `out-fence-timing` also reports the kernel's own signal timestamp (`kernel_fence_minus_flip_ns`, median in ns): RPi5 465, reTerminal 437, NanoPC-T6 505, OK3572-C 454, AM62P 482. Not measured: a producer blocking on a pending fence, `IN_FENCE_FD` use and the in-fence scenarios on the AM62P, the screen, M3-03 scenes 9 to 12 on the AM62P display path. The earlier rows stay as their own record. No claim about M1, M2 or M3 is made | §3.2, §3.4 | `docs/fences/release-producer-rpi5-2026-12-13.md`; `docs/fences/release-producer-reterminal-2026-12-13.md`; `docs/fences/release-producer-nanopc-t6-2026-12-13.md`; `docs/fences/release-producer-ok3572-c-2026-12-13.md`; `docs/fences/release-producer-verdin-am62p-2026-12-13.md` |
| Later 4, in-fence and implicit sync (update, observed 2026-12-13): Armadillo X2 and NanoPC-T6-2 release-producer runs blocked, Verdin AM62P in-fence, implicit-sync and out-fence runs | Observed 2026-12-13, portability evidence only. Armadillo X2 (i.MX8M Plus, imx-drm; [`release-producer-armadillo-x2-2026-12-13.md`](release-producer-armadillo-x2-2026-12-13.md)): the external-producer run did not start, blocked by no connected sink (both connectors `disconnected`); the harness said `no connected output` and the summary script printed `RELEASE_PRODUCER_VERDICT FAIL` (no `producers` line); no figures; `out-fence-timing` also had no output; `fence-caps` lists `IN_FENCE_FD` on planes 32 and 35 and `OUT_FENCE_PTR` on CRTCs 34 and 37. NanoPC-T6-2 (RK3588, VOP2; [`release-producer-nanopc-t6-2-2026-12-13.md`](release-producer-nanopc-t6-2-2026-12-13.md)): the same, blocked by no connected output (both HDMI connectors `disconnected`), `RELEASE_PRODUCER_VERDICT FAIL` as the script prints it, no figures; `fence-caps` 8/8 planes, 2/2 CRTCs. Neither is a PASS and neither says anything about the fence path on that board. Verdin AM62P (A53 Linux, `tidss`, Torizon OS 7.6.1, vendor kernel 6.6.138-7.6.1): in-fence ([`in-fence-verdin-am62p-2026-12-13.md`](in-fence-verdin-am62p-2026-12-13.md)) F1, F2, F3a and F4 BLOCKED `no fence source` (the kernel has no `sw_sync`), F3b bad descriptors PASS (refused `EINVAL`); implicit sync ([`implicit-sync-verdin-am62p-2026-12-13.md`](implicit-sync-verdin-am62p-2026-12-13.md)) `implicit-hold` and `implicit-override` both BLOCKED `no fence source`; out-fence ([`out-fence-verdin-am62p-2026-12-13.md`](out-fence-verdin-am62p-2026-12-13.md)) `out-fence-timing` PASS 120 frames, same wakeup on 119 of 119, kernel fence minus flip min 4, median 503, max 987 ns, 0 release fences missing, and `fence_chain` PASS (8 frames, all latched). Still not measured: whether `tidss` honours an in-fence or an implicit fence (no fence source on that kernel), the screen, M3-03 scenes 9 to 12 on the AM62P display path, and anything on the Armadillo X2 and NanoPC-T6-2 that needs a connected output. The earlier rows stay as their own record. No claim about M1, M2 or M3 is made | §3.2, §3.4 | `docs/fences/release-producer-armadillo-x2-2026-12-13.md`; `docs/fences/release-producer-nanopc-t6-2-2026-12-13.md`; `docs/fences/in-fence-verdin-am62p-2026-12-13.md`; `docs/fences/implicit-sync-verdin-am62p-2026-12-13.md`; `docs/fences/out-fence-verdin-am62p-2026-12-13.md` |
| Later 4, in-fence and implicit sync (update, observed 2026-12-14): Raspberry Pi 5 and Raspberry Pi 4 runs with `--fence-source vgem`, BLOCKED | Observed 2026-12-14, portability evidence only. The harness now has `--fence-source vgem` behind the `FenceSource` trait: a vgem buffer fence, exported with `DMA_BUF_IOCTL_EXPORT_SYNC_FILE`, needing no kernel config change; a module the board ships may be loaded by `scripts/vgem-module-guard.sh` only if it is unloaded again so the board is left as found. It is a software fence, not a producer. On both boards the stock Pi OS kernel ships no vgem (`# CONFIG_DRM_VGEM is not set`, no `vgem*` file in the module tree, nothing in `modules.dep`) and no `sw_sync` (`# CONFIG_SW_SYNC is not set`), so the guard `load` exited 3 `not-shipped`, nothing was loaded, and the harness printed `FENCE-SOURCE none reason=vgem-not-loaded`; the vgem round trip against a real kernel has not run on either board. Raspberry Pi 5 (BCM2712, vc4, kernel 6.18.50+rpt-rpi-2712; [`in-fence-rpi5-2026-12-14.md`](in-fence-rpi5-2026-12-14.md)): F1 `fence-hold`, F2 `fence-signal`, F3a `fence-error`, F4 `fence-timeout` and `implicit-hold` BLOCKED `no fence source`; F3b `fence-badfd` PASS (`EINVAL` for a negative, a closed and a non-`sync_file` descriptor); `SUMMARY passed=1 failed=0 blocked=4`. Raspberry Pi 4 (BCM2711, vc4, kernel 6.12.62+rpt-rpi-v8; [`in-fence-rpi4-2026-12-14.md`](in-fence-rpi4-2026-12-14.md)): the same verdicts and the same summary. The guard `restore` printed `restored same-as-before=yes` and `lsmod` and `dmesg` were unchanged on both boards. Screen, Raspberry Pi 5 only (KVM, observed 2026-12-14): three stills showed only the tty1 console before and after both runs; since no fence was held, frame A during a hold and frame B after a signal were not measured. The Raspberry Pi 4 has no KVM or camera: screen not observed. Not measured: F1 and F4 on vc4 (whether an unsignalled `IN_FENCE_FD` or an implicit fence holds a commit), F2 latency and hold timing, the vgem fence source itself on a real kernel, the screen during a hold; the only way forward named by the pages is a kernel with `CONFIG_DRM_VGEM=m` or `CONFIG_SW_SYNC=y`, a kernel change that was out of scope. Survey of the candidates: [`fence-source-rpi-2026-12-14.md`](fence-source-rpi-2026-12-14.md). The 2026-12-12 rows stay as their own record. No claim about M1, M2 or M3 is made | §3.2, §3.4 | `docs/fences/in-fence-rpi5-2026-12-14.md`; `docs/fences/in-fence-rpi4-2026-12-14.md`; `docs/fences/fence-source-rpi-2026-12-14.md` |
| Later 5: Zephyr flag or callback | two-plane C backend: host-implemented, QEMU 2026-12-12; Zephyr drivers and board not measured | §3.3 | host, QEMU |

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
| Property presence in the probe output of the board | recorded probes of other boards, plus fresh `fence-caps` on NanoPC-T6-2 (8/8 planes, 2/2 CRTCs) and Raspberry Pi 4 (60/60, 6/6) and OK3572-C (8/8 planes, 2/2 CRTCs, kernel 6.12.58), observed 2026-12-12, portability evidence only; the i.MX95 is not probed; further `fence-caps` observed 2026-12-13 (portability evidence only) on Raspberry Pi 5, reTerminal CM4, NanoPC-T6, OK3572-C and, for the first time, the Verdin AM62P `tidss` (`IN_FENCE_FD` on planes 31 and 41, `OUT_FENCE_PTR` on CRTC 38), plus the Armadillo X2 imx-drm (planes 32 35, CRTCs 34 37) and NanoPC-T6-2 (8/8 planes, CRTCs 81 82) from their blocked release-producer runs, see the release-producer pages cited in section 4 | read from source, observed 2026-12-12 |
| A test that held a fence unsignalled and showed the previous frame stayed | engine level only: `readiness_token_that_never_signals_keeps_the_old_frame` (fake backend, not a kernel). vkms F1: PASS in the QEMU VM on 2026-12-12 (`--fences`, `sw_sync` opened inside the VM; VM evidence only, not hardware, never M1/M2/M3). Board F1: BLOCKED `no fence source` on NanoPC-T6-2 and Raspberry Pi 4; PASS on OK3572-C (frame B did not latch for 5000 ms with an unsignalled `sw_sync` fence, A kept; software timeline, screen not observed); all observed 2026-12-12, portability evidence only | host |
| Kernel behaviour for an errored fence | not tested; F3a BLOCKED `no fence source` on both boards and `no fence source that can signal an error` on the OK3572-C (`sw_sync` cannot signal one), observed 2026-12-12, portability evidence only | not implemented |

## 7. Open questions

Status: **partial**.

| Question | Answer on the tip | Tag |
|---|---|---|
| Does the board's display driver list `IN_FENCE_FD`? | Answered for two portability boards only: NanoPC-T6-2 (8/8 planes) and Raspberry Pi 4 (60/60 planes) list it, observed 2026-12-12, portability evidence only ([NanoPC-T6-2](in-fence-nanopc-t6-2-2026-12-12.md), [Raspberry Pi 4](in-fence-rpi4-2026-12-12.md)). The OK3572-C (RK3572, VOP2, 8/8 planes, kernel 6.12.58) lists it too, observed 2026-12-12 ([observed page](../observed/ok3572-c-2026-12-12.md), [in-fence page](in-fence-ok3572-c-2026-12-12.md)). Not answered for the i.MX95; [`property-presence.md`](property-presence.md) tabulates the other recorded probes. | read from source, observed 2026-12-12 |
| Do vkms and the board kernel honour `IN_FENCE_FD` with `NONBLOCK` and `PAGE_FLIP_EVENT`, and when is the flip event delivered? | vkms: the kernel source says it does not wait on a non-blocking commit ([`vkms-source.md`](vkms-source.md) §1). Not run on vkms: no test observes flip event timing against a fence signal. No board observed it: F1 and F4 BLOCKED `no fence source` on NanoPC-T6-2 and Raspberry Pi 4 (2026-12-12, portability evidence only). | read from source |
| Token or per-layer fence (§3.1)? | Per-buffer token (`finish_write_pending`); `Layer` unchanged. The C ABI carries it as `ce_finish_write_ready(engine, buffer, token)` (§3.4); no ABI version or capability flag marks it. | read from source, host |
| Suspend `LatchTimeout` while a frame waits on an acquire fence? | Not decided on the tip: `set_latch_timeout` and `set_readiness_timeout` are separate settings. The DRM backend implements `waits_for_readiness`/`set_readiness` (§3.2); the F4 board scenario was BLOCKED `no fence source` on NanoPC-T6-2 and Raspberry Pi 4 (observed 2026-12-12, portability evidence only), so no board has shown how the two interact, except that on the OK3572-C (F4, observed 2026-12-12, `sw_sync` timeline) a `latch_timeout` below the hold was reported while the submission stayed pending and later latched. | read from source, observed 2026-12-12 |
