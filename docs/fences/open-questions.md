# Answers to the open questions of sync-fences §7

[`../sync-fences.md`](../sync-fences.md) §7 lists four open questions "for
whoever implements". This note gives the current answer to each, from work
that is merged, and says what is still open. Nothing here is a hardware
observation, and nothing here claims milestone M1, M2 or M3. No board was
used, no vkms module was loaded and no DRM, udev or seat setting was touched
to write it.

Tags used for every answer:

- **host**: shown by the code of a merged crate. It says what the code does,
  not what a driver does.
- **vkms**: concerns the virtual vkms device. No vkms run is cited here; every
  vkms answer is read from kernel source.
- **read from source**: a statement about a source file or a recorded file,
  with the document that holds the pin. Kernel source is pinned in
  [`vkms-source.md`](vkms-source.md) (tags `v6.6` and `v7.3.6`, read
  2026-11-28).
- **still open**: nobody has an answer yet.

Sources:

| Short name | File |
|---|---|
| readiness | `crates/composition-core/src/readiness.rs` (and `engine.rs`, `presentation.rs` of the same crate) |
| fence | `crates/composition-drm/src/fence.rs` |
| vkms-source | [`vkms-source.md`](vkms-source.md) |
| presence | [`property-presence.md`](property-presence.md) |
| board-check | [`imx95-board-check-design.md`](imx95-board-check-design.md) |

## Q1. Does the board's display driver list `IN_FENCE_FD` on its planes?

Answer: **per the recorded probe files, yes for five of the probed SoCs;
unknown for the rest; and presence is all that is known.**

| Where | Answer | Tag | Source |
|---|---|---|---|
| BCM2711 (vc4), BCM2712 (vc4), RK3588 (VOP2), i.MX95 (imx95-dpu), i.MX8M Plus (LCDIF, card1) | every plane in the recorded probe lists `IN_FENCE_FD` and every CRTC lists `OUT_FENCE_PTR`, for the kernel named in each row | read from source (recorded probe files, read on the host) | presence, table "Presence per recorded topology" |
| STM32MP257 (LTDC), AM62P (tidss), every other SoC | no recorded probe lists the properties; no claim | still open | presence, "SoCs with no recorded probe of the fence properties" |
| vkms | the DRM core attaches both properties to every atomic plane and CRTC and vkms removes neither | vkms, read from source | vkms-source §1 and §2 |
| The backend's own discovery | `IN_FENCE_FD` and `OUT_FENCE_PTR` are looked up by name as optional properties when the backend is created, and reported per plane and per output (`plane_in_fence_supported`, `output_out_fence_supported`). A frame that needs a fence on a plane without the property is refused with `BackendError::Rejected` by `check` and `commit` | host, read from source | fence, module doc "Discovery" and "Refusal" |

Limits: a row holds for the kernel in that row only. The presence of the
property says the plane accepts it in an atomic commit, not that the driver
waits on it (that is Q2). The recorded i.MX95 probe does not replace the
re-read that the board check does on the kernel it boots (board-check §2.1),
so for any board beyond the recorded rows the answer is **still open**.

## Q2. Do vkms in CI and the board kernel honour `IN_FENCE_FD` with `NONBLOCK` and `PAGE_FLIP_EVENT`, and when is the flip event delivered relative to the fence signal?

Answer: **for vkms, read from source: a blocking commit waits, a nonblocking
one does not. For the board kernels: still open.**

| Part | Answer | Tag | Source |
|---|---|---|---|
| vkms, blocking commit | the DRM core waits for the in-fence before the state swap, so the ioctl blocks until the fence signals | vkms, read from source | vkms-source §4.1 |
| vkms, `DRM_MODE_ATOMIC_NONBLOCK` | vkms installs its own `atomic_commit_tail` with no fence wait; a pending in-fence is held in the plane state and not waited on. The new buffer can be composed and the flip event delivered whether or not the fence has signalled, so vkms does not enforce "no scanout of an unready buffer" for nonblocking commits. The absence of the call is read from source; the consequence is inferred | vkms, read from source (consequence inferred) | vkms-source §1, §4.1 |
| vkms, event timing | the flip event is delivered at the next simulated vblank, 0 to one frame period after the commit; the `OUT_FENCE_PTR` fence signals at the same moment (timing inferred) | vkms, read from source | vkms-source §4.2 |
| vkms, errored in-fence | a blocking commit should fail with the fence error; not traced to the ioctl return value | still open | vkms-source §8 |
| vkms, kernels between the two pins | not read | still open | vkms-source §8 |
| Consequence for tests | an in-fence test against vkms shows "the driver waits" only with a blocking commit. A nonblocking test can check only that the event arrives and the out-fence fd is valid | read from source | vkms-source §7 |
| `TEST_ONLY` | the `check` path passes a duplicate of the descriptor and the real commit keeps the backend's own, so a test commit does not use up the fence | host | fence, module doc "TEST_ONLY" |
| `OUT_FENCE_PTR` | answered (host): requested on every real commit where the CRTC lists it, never on `TEST_ONLY` (`outfence.rs` module doc); `DrmBackend::require_out_fence` only makes a missing property a refusal. The kernel's descriptor is owned through `composition_fd::OutFenceSlot` (the one `unsafe`, outside this crate), kept per output until the latch, or taken with `take_out_fence`. The order of the out-fence against the event is still not checked on a real driver; host tests `tests/fence_out_request.rs` (e.g. `a_real_commit_requests_out_fence_ptr_on_every_crtc_that_lists_it`, `a_check_never_requests_out_fence_ptr`) and `tests/fence_test_only.rs` (`a_test_only_request_never_requests_out_fence_ptr`) cover the request, not the timing | host, read from source | `outfence.rs` module doc |
| The board kernels | whether the commit path waits, and when the event follows the signal, is unknown. The board check defines scenarios F1 to F4 but has not been run | still open | board-check §2.2 and §4 |

A vkms timing is never a statement about a board; vkms is a different driver
(vkms-source §7, item 5).

## Q3. Token or per-layer fence (§3.1): decide before the ABI is frozen

Answer: **decided in the merged core: one per-buffer token, set when the
write is finished, and `Layer` is unchanged. This note does not freeze the
ABI.**

| Part | Answer | Tag | Source |
|---|---|---|---|
| Choice | a per-buffer `ReadyToken`, stored once per registered buffer and handed to the backend with the frame. Readiness is a property of the content, so the same buffer in two layers or frames shares it. This is the preference stated in sync-fences §3.1 | host | readiness, module doc and `Engine::finish_write_pending` |
| Token content | opaque to the core, which compares tokens for equality only. On Linux the backend maps it to a `sync_file` descriptor; on an MCU it is an index into a flag table | host, read from source | readiness (`ReadyToken` doc); fence |
| Lifecycle | pending refuses a frame with `PresentError::BufferNotReady` unless the backend declares `waits_for_readiness`. Pending ends on `readiness_signalled`, on a latch by a waiting backend, on `readiness_failed` or a readiness timeout (the buffer is refused until written again, and a held submission is reported as `DisplayEvent::Dropped`), on a new `begin_write`, or on unregister. A signal after the failure changes nothing | host | readiness, module doc |
| Callers without fences | `finish_write` is unchanged | host | readiness, module doc |
| Backend side | the DRM backend keeps the acquire fence per imported buffer (`set_acquire_fence`), sets `IN_FENCE_FD` on every plane that shows it, and closes its descriptor after a successful commit, so a fence applies to one commit | host | fence, module doc "Ownership" |
| The C form | the token in the C ABI (`ce_finish_write_fence`, sync-fences §3.4) is the work of the running item `ffi-fence`; this note does not describe its signature | still open | sync-fences §3.4 |
| Frozen ABI | nothing in the repository declares the ABI frozen. The per-layer alternative is not implemented and nothing here argues for it | still open | sync-fences §3.1 |

## Q4. Should `LatchTimeout` be suspended while a frame waits on an acquire fence?

Answer: **not suspended in the merged code; the policy question is still
open.**

| Part | Answer | Tag | Source |
|---|---|---|---|
| Current behaviour | `Engine::advance_time` calls `report_overdue` for every pending submission that has waited `latch_timeout` ticks. That function looks at the submission's time stamp only, not at readiness or fences. A submission held back by an unsignalled in-fence, on a driver that waits for it under `NONBLOCK`, can therefore be reported as `LatchTimeout` while nothing is wrong | host, read from source | `presentation.rs` (`report_overdue`), `engine.rs` (`advance_time`); sync-fences §3.2 |
| What a `LatchTimeout` does | it is a report, not a drop: the submission stays pending and can still latch | read from source | board-check §4, F4 (citing `docs/trace-format.md`) |
| A separate timer for the wait | the readiness timeout (`set_readiness_timeout`) counts from `finish_write_pending`, independently of the latch timeout. On expiry the token counts as failed and a held submission is dropped | host | readiness, module doc; `engine.rs` (`advance_time`) |
| Whether to suspend the latch timeout while waiting | no decision recorded; the arguments in either direction have not been tested | still open | board-check §4, F4 ("decided by the implementation, not by this check") |
| Evidence on a driver | none. Whether the kernel holds a nonblocking commit on its in-fence is Q2. On vkms it does not, so a vkms run cannot show a false `LatchTimeout` | vkms, read from source | vkms-source §4.1 |

## Summary

| § 7 question | Answer today | Tag |
|---|---|---|
| Does the driver list `IN_FENCE_FD`? | yes on five recorded SoCs; no record for STM32MP257, AM62P and others | read from source; still open for the rest |
| Honoured with `NONBLOCK`, and event timing? | vkms: blocking waits, nonblocking does not; boards unknown | vkms, read from source; still open for boards |
| Token or per-layer fence? | per-buffer token, merged | host |
| Suspend `LatchTimeout` while waiting? | not suspended; policy undecided | host; still open |
