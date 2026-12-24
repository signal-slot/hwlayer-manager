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
one does not. For three board kernels the records of 2026-12-15 and 2026-12-19
show that a commit with an unsignalled GPU producer fence as `IN_FENCE_FD` was
held until the fence signalled (observed 2026-12-19): NanoPC-T6 (rockchip VOP2
with a panthor fence) and Raspberry Pi 5 and Raspberry Pi 4 (vc4 with a v3d
fence). All of this is portability evidence only, never M1 to M3. The flip
event is observed after the signal, one frame or less later, on the NanoPC-T6
and the Raspberry Pi 5; the Raspberry Pi 4 shows the same order with a wider
spread. On 2026-12-20 the Raspberry Pi 5 was rerun with the fixed judge (F2
PASS, flip 9.05 to 10.15 ms after the signal) and the reTerminal ran the v3d
producer for the first time (F2 PASS, 5.0 to 13.9 ms, log only, screen not
observed). Other boards, and the NanoPC-T6-2 (no HDMI sink, every display
scenario BLOCKED; its 2026-12-20 `cpu-release` separation is about the GPU
producer, not the commit path), are still open.**

| Part | Answer | Tag | Source |
|---|---|---|---|
| vkms, blocking commit | the DRM core waits for the in-fence before the state swap, so the ioctl blocks until the fence signals | vkms, read from source | vkms-source §4.1 |
| vkms, `DRM_MODE_ATOMIC_NONBLOCK` | vkms installs its own `atomic_commit_tail` with no fence wait; a pending in-fence is held in the plane state and not waited on. The new buffer can be composed and the flip event delivered whether or not the fence has signalled, so vkms does not enforce "no scanout of an unready buffer" for nonblocking commits. The absence of the call is read from source; the consequence is inferred | vkms, read from source (consequence inferred) | vkms-source §1, §4.1 |
| vkms, event timing | the flip event is delivered at the next simulated vblank, 0 to one frame period after the commit; the `OUT_FENCE_PTR` fence signals at the same moment (timing inferred) | vkms, read from source | vkms-source §4.2 |
| vkms, errored in-fence | `dma_fence_wait` returns 0 for a fence that signalled with an error, so a blocking commit returns 0 (`errno` unset) and the frame is committed, with event and out-fence signalled without error; a nonblocking commit also returns 0 and its worker waits, drops the error and shows the frame. Traced at v6.6 and v7.3.6; the VM run on 6.8.0-149 agrees (blocking commit presented, nonblocking flip event arrived) | vkms, read from source (end-to-end outcome inferred, not measured on the pins); VM evidence 2026-12-23, vkms only, not hardware, other kernels not run | vkms-errored-fence-source §1 to §3, vkms-source §9.3, vkms-vm-test-2026-12-23-errored |
| vkms, kernels between the two pins | the vkms and atomic-helper fence path is unchanged at v6.12, v6.12.123, v6.18 and v6.18.71, including the errored-fence behaviour; vendor board trees not read | vkms, read from source | vkms-source §9 |
| Consequence for tests | an in-fence test against vkms shows "the driver waits" only with a blocking commit. A nonblocking test can check only that the event arrives and the out-fence fd is valid | read from source | vkms-source §7 |
| `TEST_ONLY` | the `check` path passes a duplicate of the descriptor and the real commit keeps the backend's own, so a test commit does not use up the fence | host | fence, module doc "TEST_ONLY" |
| `OUT_FENCE_PTR` | answered (host): requested on every real commit where the CRTC lists it, never on `TEST_ONLY` (`outfence.rs` module doc); `DrmBackend::require_out_fence` only makes a missing property a refusal. The kernel's descriptor is owned through `composition_fd::OutFenceSlot` (the one `unsafe`, outside this crate), kept per output until the latch, or taken with `take_out_fence`. The order of the out-fence against the event is still not checked on a real driver; host tests `tests/fence_out_request.rs` (e.g. `a_real_commit_requests_out_fence_ptr_on_every_crtc_that_lists_it`, `a_check_never_requests_out_fence_ptr`) and `tests/fence_test_only.rs` (`a_test_only_request_never_requests_out_fence_ptr`) cover the request, not the timing | host, read from source | `outfence.rs` module doc |
| Boards, source of the answers below | the NanoPC-T6 (RK3588, panthor), Raspberry Pi 5 (V3D 7.1) and Raspberry Pi 4 (V3D 4.2) runs of 2026-12-19 used a real GPU job fence, not a `sw_sync` timeline, as frame B's `IN_FENCE_FD`. Frame A is the blocking modeset; B is committed nonblocking with a page-flip event (read from source: [`panthor-scenario-expect-source.md`](panthor-scenario-expect-source.md) §3, citing `crates/composition-drm/src/lib.rs`; the board pages themselves do not state the commit flags). So "NONBLOCK with `IN_FENCE_FD`" below rests on that source reading plus the board logs | read from source (commit flags), observed 2026-12-19 (fence kind) | [NanoPC-T6](panthor-producer-run-nanopc-t6-2026-12-19.md), Pi 5, Pi 4 |
| (a) NanoPC-T6, does the commit wait for the fence? | yes. F1: B committed with the unsignalled panthor fence, `b_latched_in_hold=false a_released_in_hold=false`, no latch for 3000 ms and frame A kept; after the GPU release job B was latched within one frame. The NanoKVM showed frame A during a 4000 ms hold and frame B after the release (the held frame is from a separate 4000 ms run of F1, not from the scripted 3000 ms hold). `implicit-override` PASS: an explicit signalled fence overrides an unsignalled implicit write fence | observed 2026-12-19 | [NanoPC-T6 run](panthor-producer-run-nanopc-t6-2026-12-19.md) |
| (a) Raspberry Pi 5, does the commit wait for the fence? | yes. F1 PASS: no latch for 5000 ms with a v3d job fence unsignalled, frame A kept; a 10000 ms KVM run showed frame A (red over green) during the hold and frame B (blue over yellow) after the signal; implicit-hold PASS with the v3d fence as an implicit write fence. The 2026-12-19 first run's FAIL (the second hold job ended by itself after about 3 ms) was a source fault, not a vc4 result, and the rerun passes the probe | observed 2026-12-19 | Pi 5 first run, Pi 5 rerun |
| (a) Raspberry Pi 4, does the commit wait for the fence? | yes in the harness log: F1 PASS, no latch for 5000 ms with a v3d fence held, frame A kept; F3a and the implicit scenarios PASS. The first run was BLOCKED (`v3d-calibration-failed-too-fast`, source never opened) and gave no display result. The screen was not observed: no capture device on this board | observed 2026-12-19 (log only; screen not observed) | Pi 4 first run, Pi 4 rerun |
| (a) Why it waits | for vc4 the nonblocking wait is in the commit worker (`vc4-infence-board-kernels.md`, steps 4 and 5); for panthor with VOP2 the wait is `drm_atomic_helper_wait_for_fences` in `commit_tail()` with its return value unused. Both are source readings; the boards behave as they predict | read from source; consistent with the observations above | [vc4](vc4-infence-board-kernels.md), [panthor](panthor-scenario-expect-source.md) §3 row 9 |
| (b) Flip event against the signal, NanoPC-T6 | F2: in 20 repetitions the flip followed the panthor signal by a median of 15.0 ms and at most 16.2 ms, about one 60 Hz frame. `check-fence-order.sh` on the board: `FENCE-ORDER total=23 violations=0`, so no flip came before its fence signal. Implicit: B latched 15.809 ms after the signal (hold) and 16.405 ms after the commit (override) | observed 2026-12-19 | [NanoPC-T6 run](panthor-producer-run-nanopc-t6-2026-12-19.md) |
| (b) Flip event against the signal, Raspberry Pi 5 | in the rerun the signal came first in every sample (`early=false`) and the flip followed it by 9.0 to 10.3 ms (`flip_from=vblank`). The first run's F2 FAIL ("already signalled") was the source fault above. Implicit-hold: B latched 9.038 ms after the signal (rerun) | observed 2026-12-19 | Pi 5 rerun |
| (b) Flip event against the signal, Raspberry Pi 4 | in the rerun every sample has `early=false` and the fence was signalled 5.253 to 21.610 ms before the flip. The original F2 verdict (FAIL, 17 of 20 samples out of order) came from the old judge; commit `2048e55a` changed it, and the page re-judges the committed traces as 0 of 20 out of order, counts taken from the judge item's handoff, not rerun (read from source, inferred for what vc4 stamps) | observed 2026-12-19 (timing); read from source (judge) | Pi 4 rerun ("F2 re-judged") |
| (b) Raspberry Pi 5 F2 verdict, **was pending a rerun; closed by the 2026-12-20 row above** | the 2026-12-19 F2 FAIL ("20 of 20 samples out of order") came from the old judge, fixed in commit `2048e55a`. The page re-judges its traces as 0 of 20 out of order (read from source; counts from the judge handoff). A board run with the fixed harness was expected to give F2 PASS (inferred); it was made on 2026-12-20 and gave PASS (row above). Before that run the fixed-judge result was not measured | read from source (judge); not measured (fixed-judge board run) | Pi 5 rerun ("F2 re-judged") |
| (a) Raspberry Pi 5, 2026-12-20 rerun with the fixed judge | yes, again. F1 held 5000 ms and a 10000 ms KVM run held frame A, then B after the signal; implicit-hold PASS. The fenced commit is a nonblocking page flip (read from source: `crates/composition-drm/src/lib.rs`, only an output's first commit blocks). The KVM lagged the display by about 10 s, so the harness log, not the picture, gives the latch time. Frame A was taken before the release (inferred from the call order) | observed 2026-12-20; read from source (flags) | [Pi 5 page](v3d-producer-run-rpi5-2026-12-20.md) |
| (b) Raspberry Pi 5 F2, fixed judge | **PASS**, closing the pending row below: `n=20 median_ms=10.0 max_ms=10.1 violations=0`, every sample `early=false` `order=ok` `flip_from=vblank`, flip 9.052 to 10.145 ms after the signal (the 2026-12-19 rerun: 9.000 to 10.267 ms). The change from FAIL to PASS is the judge, not the display (inferred). The 2026-12-19 pages are unchanged. What sets the 9 to 10 ms is not measured. Implicit-hold: B latched 9.220 ms after the signal; implicit-override 17.073 ms after the commit against 0.923 ms on 2026-12-19, one sample each, not investigated (one missed vblank fits, inferred) | observed 2026-12-20; inferred | [Pi 5 page](v3d-producer-run-rpi5-2026-12-20.md) |
| (a) reTerminal (CM4, V3D 4.2, 6.12.47), first v3d producer run | yes in the harness log: F1 no latch for 5000 ms with a v3d fence unsignalled, frame A kept on its planes; F3a dropped B on an errored fence; implicit-hold held on an unsignalled implicit write fence; implicit-override PASS. **The screen was not observed**: kvm-reterminal away, no capture. The hold-limit run (12000 ms) gave F1 and F4 BLOCKED naming 10000 ms, as on the Pi 5 | observed 2026-12-20 (log only; screen not observed) | preflight, [run](v3d-producer-run-reterminal-2026-12-20.md) |
| (b) Flip event against the signal, reTerminal | F2 PASS, fixed judge on a live run: 20 samples, every one `early=false` `flip_from=vblank` `order=ok`, signal to presented 5.0 ms minimum, 13.4 ms median, 13.9 ms maximum, `violations=0`. Implicit-hold: B latched 10.854 ms after the signal; implicit-override 16.808 ms after the commit | observed 2026-12-20 | [reTerminal run](v3d-producer-run-reterminal-2026-12-20.md) |
| Extra GPU reset pair, reTerminal against the Pi 4 | **yes, it shows up here**: three `Resetting GPU for hang.` pairs in the session, gaps 9.728 s and 14.592 s, against three pairs with gaps about 9.9 s and 14.7 s on the Pi 4 rerun (observed 2026-12-19). By timestamp they fall at the probe's `stall-status`, at F3a of the 5000 ms `fences` run and at F3a of the 12000 ms hold-limit run, which runs F3a too (inferred); the third pair is that extra F3a, not a separate GPU event. The Pi 4 page's raw trace was not re-analysed, so for the Pi 4 this is the same arithmetic on its spacing (inferred). The Pi 5 session had three resets too (probe, F3a of each run). No failure came from them | observed 2026-12-20 (counts, spacing); inferred (causes) | [reTerminal run](v3d-producer-run-reterminal-2026-12-20.md) ("GPU resets"), Pi 4 rerun |
| NanoPC-T6-2, 2026-12-20 | still no display result (no sink). Its 2026-12-20 `cpu-release` separation (ssh only) is about the GPU producer, not the commit path: [page](panthor-cpu-release-separation-nanopc-t6-2-2026-12-20.md). Same 40 `no` / 20 `yes` in 60 runs as the NanoPC-T6 on 6.18.55, H2 confirmed (a CPU write after the queue blocked never ended the wait, 25 of 25), H1a supported, H1b and H4 refuted, H3 a side effect. The harness releases only through GPU jobs. Two boards on two kernels, so board and kernel effects are not separated; the driver at v6.18.65 was not read | observed 2026-12-20; inferred | [page](panthor-cpu-release-separation-nanopc-t6-2-2026-12-20.md) |
| (b) The event as such | the timing above is the time of the flip (a kernel vblank timestamp, falling back to the host's observation of the presented event) against the fence signal. The records give no separate reading of the page-flip event's own arrival time relative to the signal beyond that, and no order of the `OUT_FENCE_PTR` fence against the event on a board | not measured | Pi 4 rerun ("Reading") |
| NanoPC-T6-2 | every display scenario BLOCKED `no connected output` on 2026-12-15 (no sink: both HDMI connectors `disconnected`, the NanoKVM not cabled to it), so it says nothing about the commit path. Its five probe checks (hold, gpu-release, cpu-release, destroy-status, timeout-hold) did run on the GPU alone | observed 2026-12-15 | [first session](panthor-producer-run-nanopc-t6-2-2026-12-15.md), [display session](panthor-producer-run-nanopc-t6-2-display-2026-12-15.md), [probe rerun](panthor-probe-rerun-nanopc-t6-2-2026-12-15.md) |
| Errored fence, for context | F3a PASS on all three boards: B dropped, A kept. On the NanoPC-T6 the drop went through the engine's readiness-failed path, so whether VOP2 alone would scan out B is not separated | observed 2026-12-19; not measured (driver alone) | [NanoPC-T6 run](panthor-producer-run-nanopc-t6-2026-12-19.md) |
| Limits of these answers | one kernel per board (NanoPC-T6 `6.18.55`, Pi 5 `6.18.50`, Pi 4 `6.12.62`); the Pi 4 screen was not observed; the flip time of the Pi boards is a vc4 vblank stamp; no other board has a producer fence source on record; none of this is evidence about M1 to M3 | observed 2026-12-19 (kernels), inferred | [NanoPC-T6 run](panthor-producer-run-nanopc-t6-2026-12-19.md), Pi 5 preflight, Pi 4 preflight |
| The remaining boards | F1 to F4 have a real-producer-fence result only on the boards above (the OK3572-C ran them with a `sw_sync` timeline on 2026-12-12); whether the commit path waits on the other boards is unknown | still open | board-check §2.2 and §4 |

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
open. Board records of 2026-12-19 now show the consequence of that, as
portability evidence only (never M1 to M3): where the display holds a commit on
a real GPU producer fence, a `latch_timeout` below the hold is reported while
the commit stays pending, and the frame still latches after the signal; the
same on the Raspberry Pi 5 and the reTerminal on 2026-12-20. Until
2026-12-23 no record set the readiness timeout; the F5 `readiness-latch` runs
of 2026-12-23 now do, on the NanoPC-T6, the OK3572-C and the reTerminal (rows
below). They are portability evidence for one board per source and do not decide
the policy.**

| Part | Answer | Tag | Source |
|---|---|---|---|
| Current behaviour | `Engine::advance_time` calls `report_overdue` for every pending submission that has waited `latch_timeout` ticks. That function looks at the submission's time stamp only, not at readiness or fences. A submission held back by an unsignalled in-fence, on a driver that waits for it under `NONBLOCK`, can therefore be reported as `LatchTimeout` while nothing is wrong | host, read from source | `presentation.rs` (`report_overdue`), `engine.rs` (`advance_time`); sync-fences §3.2 |
| What a `LatchTimeout` does | it is a report, not a drop: the submission stays pending and can still latch | read from source | board-check §4, F4 (citing `docs/trace-format.md`) |
| A separate timer for the wait | the readiness timeout (`set_readiness_timeout`) counts from `finish_write_pending`, independently of the latch timeout. On expiry the token counts as failed and a held submission is dropped | read from source (host code) | readiness, module doc; `engine.rs` (`advance_time`) |
| Whether to suspend the latch timeout while waiting | no decision recorded; the arguments in either direction have not been tested | still open (read from source: no decision recorded) | board-check §4, F4 ("decided by the implementation, not by this check") |
| Evidence on a driver, vkms | none. On vkms the kernel does not hold a nonblocking commit on its in-fence, so a vkms run cannot show a false `LatchTimeout` | vkms, read from source | vkms-source §4.1 |
| F4 on the NanoPC-T6 | hold 3000 ms. With a latch timeout of 1500 ms (below the hold): `timeout_reported=yes latched_after_signal=yes second_timeout=no`. With 6000 ms (above): `timeout_reported=no latched_after_signal=yes second_timeout=no`. Verdict PASS. So the timeout was reported while the panthor fence was unsignalled and the commit held, and frame B latched after the signal. At `--hold-ms 5000`, F4 is BLOCKED by design (`holds up to 4000 ms`) | observed 2026-12-19 | [NanoPC-T6 run](panthor-producer-run-nanopc-t6-2026-12-19.md) |
| F4 on the Raspberry Pi 5 | hold 5000 ms. L=2500 ms: timeout reported, B latched after the signal; L=10000 ms: no report, B latched after the signal; no second timeout. Verdict PASS. The first run (the source fault) already had the same F4 PASS | observed 2026-12-19 | Pi 5 first run, Pi 5 rerun |
| F4 on the Raspberry Pi 4 | the same shape: L=2500 ms reported, L=10000 ms not reported, B latched after the signal in both, no second timeout; PASS in the rerun. The first run was BLOCKED (`no fence source`). Log only, the screen was not observed | observed 2026-12-19 | Pi 4 rerun |
| What F4 shows about the question | with a driver that waits on the in-fence, a false `LatchTimeout` does occur: the timeout is reported although nothing is wrong, and it is only a report because the commit stays pending and latches (matches the current behaviour above). The scenario is judged by the pair "reported below the hold, not reported above it, latched after the signal", so PASS does not decide whether the timeout should be suspended | observed 2026-12-19 (reports); inferred (reading) | [NanoPC-T6 run](panthor-producer-run-nanopc-t6-2026-12-19.md), Pi 5 rerun, Pi 4 rerun |
| F4 on the Raspberry Pi 5, 2026-12-20 (fixed-judge run) | hold 5000 ms. L=2500 ms: `timeout_reported=true stayed_pending=true b_latched_in_hold=false latched_after_signal=true`; L=10000 ms: no report, B latched after the signal; no second timeout in either. PASS. The timeout was reported while vc4 was correctly holding the commit on its in-fence (inferred from F4; the harness timeout is the engine's latch timeout) | observed 2026-12-20 | [Pi 5 page](v3d-producer-run-rpi5-2026-12-20.md) |
| F4 on the reTerminal, 2026-12-20 | the same shape with the same values (L=2500 ms: reported, L=10000 ms: not reported, B latched after the signal in both, no second timeout). PASS. Log only, screen not observed. At `--hold-ms 12000` F4 is BLOCKED naming the 10000 ms limit of the v3d source | observed 2026-12-20 | [reTerminal run](v3d-producer-run-reterminal-2026-12-20.md) |
| Latch timeout against the readiness wait | the records do not say that the readiness timeout (`set_readiness_timeout`) was set in F1 to F4. The only readiness event recorded is F3a's `fence_error_readiness_failed` on the NanoPC-T6 (errored fence, B dropped). A run of a hold longer than a readiness timeout, or of both timers together, is not in these records, including the 2026-12-20 Raspberry Pi 5 and reTerminal pages (the Raspberry Pi 5 page states that the readiness timeout was not exercised). History: this row stood as 'not measured' until the F5 runs; see the three F5 rows below and the [design note](readiness-latch-design.md) | not measured before the F5 runs of 2026-12-23; measured by the rows below (read from source: the board records) | [NanoPC-T6 run](panthor-producer-run-nanopc-t6-2026-12-19.md) |
| F5 readiness-latch on the NanoPC-T6 (panthor) | Cases: below-latch R<L<hold, above-latch L<R<hold, above-hold R>hold. Expectations: [design note](readiness-latch-design.md). H=3000 ms, L=1500 ms, R=1000/2000/4500 ms. Three cases PASS ("matches the reading", not "right"). Drop reason: in both drop cases B was dropped on the readiness timeout (buffers `TimedOut`). `LatchTimeout`: none in below-latch, one before the drop in above-latch, one false report in above-hold. Latched after the signal: engine side, not in the drop cases (`UnexpectedLatch{B}` about 15 ms after the signal) and `Presented{B}` in above-hold; kernel/screen side, the kernel flipped the dropped commit about 15 ms after the signal and the KVM showed B after the signal in each case. No difference from the design note's expectation; the backend's own 1 s latch-timeout log line (not the engine's `LatchTimeout`) fired in all three cases, as the page reads from the note. Not done: the `-EBUSY` probe between drop and flip is not implemented, so it is not measured. Portability evidence only, never M1 to M3; the suspension policy stays the owner's decision. | observed 2026-12-23 | [NanoPC-T6 page](readiness-latch-nanopc-t6-2026-12-23.md) |
| F5 readiness-latch on the OK3572-C (kbase-kcpu) | Cases: below-latch R<L<hold, above-latch L<R<hold, above-hold R>hold. Expectations: [design note](readiness-latch-design.md). H=5000 ms, L=2500 ms, R=1500/4000/7000 ms. Three cases PASS. Drop reason: B dropped on the readiness timeout in both drop cases (buffers `TimedOut`). `LatchTimeout`: none in below-latch; one before the drop in above-latch; one false report, then `Presented{B}`, in above-hold. Latched after the signal: engine side, `UnexpectedLatch{B}` about 16 ms after the signal in both drop cases, `Presented{B}` in above-hold; kernel side, the kernel flipped the dropped commit about 16 ms after the signal (page-flip events). Screen side: B was **not** seen in a KVM still in the drop cases, because B stayed on screen only about 33 ms before the next case's frame A, so the screen disagreement is shown by the kernel's flip events, not by a picture (weaker than the design note's screen reading); in above-hold B was seen after the signal. The fence is a KCPU fence behind a `sw_sync` gate, not a GPU job fence. `-EBUSY` between drop and flip not measured. Portability evidence only, never M1 to M3; the suspension policy stays the owner's decision. | observed 2026-12-23 | [OK3572-C page](readiness-latch-ok3572-c-2026-12-23.md) |
| F5 readiness-latch on the reTerminal (v3d) | Cases: below-latch R<L<hold, above-latch L<R<hold, above-hold R>hold. Expectations: [design note](readiness-latch-design.md). H=5000 ms, L=2500 ms, R=1500/4000/7000 ms. Three cases PASS. Drop reason: B dropped on the readiness timeout in both drop cases (buffers `TimedOut`; the trace shows `drop_reason=replaced`, as the note's S7 reads). `LatchTimeout`: none in below-latch; one before the drop in above-latch; one in above-hold. Latched after the signal: engine side, `UnexpectedLatch{B}` in both drop cases, `Presented{B}` 2 ms after the signal in above-hold; kernel side, the kernel flipped B in all three cases. Screen side: not watched (no KVM for this board), so B on screen while the engine says A is inferred from the log only. No difference from the design note's expectation. `-EBUSY` between drop and flip not measured. Portability evidence only, never M1 to M3; the suspension policy stays the owner's decision. | observed 2026-12-23 | [reTerminal page](readiness-latch-reterminal-2026-12-23.md) |
| F5 readiness-latch on the STM32MP257F-DK (galcore, `stm` DRM) | Cases: below-latch R<L<hold, above-latch L<R<hold, above-hold R>hold. Expectations: [design note](readiness-latch-design.md). H=5000 ms, L=2500 ms, R=1500/4000/7000 ms. Three cases PASS. Drop reason: B dropped on the readiness timeout in both drop cases (buffers `TimedOut`, trace `drop_reason=replaced`). `LatchTimeout`: none in below-latch; one before the drop in above-latch (`t_submit+L+0`); one in above-hold while held. Latched after the signal: engine side, `UnexpectedLatch{B}` about 15 ms after the signal in both drop cases, `Presented{B}` 14.2 ms after the signal in above-hold; kernel side, the kernel flipped B in all three cases (flip time stamp 14 to 15.5 ms after the signal). Screen side (KVM): frame A in the hold and frame B after the signal in all three cases, so in the drop cases the screen shows B while the engine says A. No difference from the design note's expectation. Fence is a Vivante user signal set from the CPU, not a GPU job fence; `--fence-source galcore`, ABI `st-6.4.21`. Portability evidence only, never M1 to M3; the suspension policy stays the owner's decision. | observed 2026-12-24 | [STM32MP257F-DK page](readiness-latch-stm32mp257f-dk-2026-12-24.md) |
| F5 readiness-latch on the Verdin AM62P (pvr-sw, Torizon) | Cases: below-latch R<L<hold, above-latch L<R<hold, above-hold R>hold. Expectations: [design note](readiness-latch-design.md). H=5000 ms, L=2500 ms, R=1500/4000/7000 ms. Three cases PASS. Drop reason: B dropped on the readiness timeout in both drop cases (buffers `TimedOut`, trace `drop_reason=replaced`). `LatchTimeout`: none in below-latch; one before the drop in above-latch (`t_submit+L+14`); one in above-hold while held (`t_submit+L+14`). Latched after the signal: engine side, `UnexpectedLatch{B}` 1.1 ms (below-latch) and 15.1 ms (above-latch) after the signal, `Presented{B}` 15.9 ms after the signal in above-hold; kernel side, the kernel flipped B in all three cases (flip time stamp 0.9 to 15.5 ms after the signal), including the dropped commits. Screen side: not watched (no KVM in this plan), so B on screen while the engine says A is inferred from the log only; the page marks the screen rows not measured. No difference from the design note's expectation on the engine and kernel sides. Fence is a `pvr-sw` software-timeline fence, not GPU completion. Portability evidence only, never M1 to M3; the suspension policy stays the owner's decision. | observed 2026-12-24 | [Verdin AM62P page](readiness-latch-verdin-am62p-2026-12-24.md) |
| F5 readiness-latch on the Armadillo-X2 (galcore, one layer) | Cases: below-latch R<L<hold, above-latch L<R<hold, above-hold R>hold. Expectations: [design note](readiness-latch-design.md). H=5000 ms, L=2500 ms, R=1500/4000/7000 ms. Three cases PASS. Drop reason: B dropped on the readiness timeout in both drop cases (buffers `TimedOut`, trace `drop_reason=replaced`). `LatchTimeout`: none in below-latch; one before the drop in above-latch (`t_submit+L+5`); one in above-hold while held (`t_submit+L+8`). Run with `--frame-layers 1` (imx-drm, one plane per CRTC), galcore ABI `nxp-6.4.11`. Latched after the signal: engine side, `UnexpectedLatch{B}` 15.3 and 16.8 ms after the signal in the drop cases, `Presented{B}` 16.5 ms after the signal in above-hold; kernel side, the kernel flipped B in all three cases (flip time stamp 15.2 to 16.5 ms after the signal). Screen side (KVM): frame A in the hold and frame B after the signal in all three cases, so in the drop cases the screen shows B while the engine says A. No difference from the design note's expectation. Fence is a Vivante user signal set from the CPU, not a GPU job fence. Portability evidence only, never M1 to M3; the suspension policy stays the owner's decision. | observed 2026-12-24 | [Armadillo-X2 page](readiness-latch-armadillo-x2-2026-12-24.md) |
| The producer's own limit | an unsignalled panthor job ends by itself with `ETIMEDOUT` (-110) about 5000 ms after submit (5093.532 ms in the T6 run; 5096.681 ms on the NanoPC-T6-2 probe), and the harness refuses holds over 4000 ms. A v3d hold chain runs out after about 15000 ms (the source's limit is 10000 ms). So on these producers an acquire fence cannot stay unsignalled for ever, and the harness cannot test a wait beyond that | observed 2026-12-19 (T6), observed 2026-12-15 (NanoPC-T6-2), read from source (limits) | [NanoPC-T6 run](panthor-producer-run-nanopc-t6-2026-12-19.md), [NanoPC-T6-2 first session](panthor-producer-run-nanopc-t6-2-2026-12-15.md), Pi 4 rerun |
| NanoPC-T6-2 | F4 BLOCKED `no connected output` on 2026-12-15 (no sink); no result | observed 2026-12-15 | [display session](panthor-producer-run-nanopc-t6-2-display-2026-12-15.md) |
| Evidence status | nothing here changes the code or the policy; it is portability evidence for one board per driver, not for any milestone | inferred | |

## Q5. Is a `pvr-sw` or `galcore` fence a GPU completion?

Answer: **no. Both are CPU-signalled, so a PASS is a software-timeline result ("not a producer"). Board runs now exist for both (observed 2026-12-22 and 2026-12-23, below); every PASS on them is a software-timeline result, not GPU completion, and counts toward none of M1, M2 or M3.**

| Part | Answer | Tag | Source |
|---|---|---|---|
| `pvr-sw` | the fence is a software counting fence of the vendor module (`pvr_sw_fence_ops`), advanced by an ioctl from the CPU. It is not a GPU job | read from source | [design](vendor-gpu-fence-sources-design.md) §3.5, §7 |
| `galcore` | the fence is a user signal wrapped as a native fence, released by `USER_SIGNAL/SIGNAL` from the CPU. It is not a GPU job | read from source | [design](vendor-gpu-fence-sources-design.md) §4.4, §5.4, §7 |
| What a PASS says | a statement about the display driver's in-fence handling, not about GPU completion. F1, F2 and F4 would be recorded as software-timeline results | inferred | [design](vendor-gpu-fence-sources-design.md) §0, §8 |
| GPU-job-backed variants | not proposed, because they need the closed userspace | read from source | [design](vendor-gpu-fence-sources-design.md) §6 |
| Board runs | `pvr-sw` on the Verdin AM62P: F1, F2, F3b, F4 PASS, F3a BLOCKED, `release_ms` 0.031 to 0.040 (INC to readable, not GPU time) ([AM62P run](in-fence-verdin-am62p-2026-12-23.md)). `galcore` on the STM32MP257F-DK: F1, F2, F3b, F4 PASS, F3a BLOCKED, `release_ms` 0.036 ([STM32 run](in-fence-stm32mp257f-dk-2026-12-23.md)). `galcore` on the Armadillo-X2: in two-layer mode F1/F2/F4 FAILed in planning before any fence was attached, F3a BLOCKED ([2026-12-22 page](in-fence-armadillo-x2-2026-12-22.md), history); in one-layer mode (`--frame-layers 1`) F1, F2 (median 15.6 ms), F4 PASS, F3a BLOCKED, F3b FAIL (still two layers; not measured), software-timeline results, not GPU completion ([2026-12-23 page](in-fence-armadillo-x2-2026-12-23.md)) | observed 2026-12-23 (AM62P, STM32, X2 one-layer); observed 2026-12-22 (X2 two-layer) | |
| GPU-signalled fences on any of the three | not measured | not measured | |

## Q6. Do tidss (AM62P), imx-drm (Armadillo-X2) and stm32-display (STM32MP257F-DK) accept these sync_files as `IN_FENCE_FD`, and do they wait on them?

Answer: **answered for `tidss` (one `pvr-sw` fence) and for the STM32 LTDC (`stm` DRM, one `galcore` fence); for `imx-drm` too in the harness's one-layer frame mode (observed 2026-12-23; the 2026-12-22 two-layer run failed in frame planning before any fence was attached). These are single software-timeline fences, not GPU job fences.**

| Part | Answer | Tag | Source |
|---|---|---|---|
| `pvr-sw` export | the `sync_file` is a standard one, created with `sync_file_create` | read from source | [design](vendor-gpu-fence-sources-design.md) §3.5 |
| Acceptance by the three display drivers | whether each lists `IN_FENCE_FD` on its planes and holds a commit on it is the first open point of the design. A FAIL there is a display-driver result unless the source's self-test also failed | read from source | [design](vendor-gpu-fence-sources-design.md) §9 |
| Plane property presence | see Q1: i.MX95 has a record, but STM32MP257 (LTDC) and AM62P (tidss) have none, and the X2 display is `imx-drm` on `card1` with no record cited here | read from source | [design](vendor-gpu-fence-sources-design.md) §4.1, Q1 above |
| Wait behaviour | a nonblocking commit worker is read to wait on plane in-fences with an untimed `dma_fence_wait` on the v6.18 reading; for the board kernels (6.6 and 6.12) this is a reading only | inferred | [design](vendor-gpu-fence-sources-design.md) §4.6, [`drm-core-atomic-helper.md`](drm-core-atomic-helper.md) §1 |
| `tidss` on the AM62P (`pvr-sw`) | `IN_FENCE_FD` on planes 31 and 41; with a pending fence B did not latch for 5000 ms (F1 PASS) and was presented 13.9 to 16.6 ms after the signal (F2, 20 reps, 0 order violations); a bad descriptor was refused with `EINVAL`. Not separated: whether the driver or the engine held the commit; no picture was taken | observed 2026-12-23 | [AM62P run](in-fence-verdin-am62p-2026-12-23.md) |
| LTDC on the STM32MP257F-DK (`galcore`) | `IN_FENCE_FD` on planes 34, 42 and 49; no latch for 5000 ms (F1 PASS), F2 median 16.5 ms over 20 reps, 0 violations, F4 PASS. A KVM still taken during a screen run shows frame B only; it does not show the hold | observed 2026-12-23 | [STM32 run](in-fence-stm32mp257f-dk-2026-12-23.md) |
| `imx-drm` on the Armadillo-X2 (`galcore`) | F1, F2, F3b and F4 FAIL in the harness's two-layer frame planning (`result=plan.no_plane`, `imx-drm` has one plane per CRTC; `IN_FENCE_FD` listed on planes 32 and 35). The in-fence property was never set and no commit was made, so this says nothing about LCDIF or `galcore`. Superseded for F1, F2 and F4 by the one-layer run (`--frame-layers 1`, observed 2026-12-23): `IN_FENCE_FD` on the primary plane 35 held frame B for 5000 ms (F1 PASS), F2 PASS (20 reps, median 15.6 ms, max 16.2 ms, 0 violations), F4 PASS; a `galcore` software-timeline fence, not GPU completion. F3b still FAILs in planning (two layers), so bad-fd refusals on `imx-drm` are not measured | observed 2026-12-22 (two-layer run); observed 2026-12-23 (one-layer run) | [2026-12-22 page](in-fence-armadillo-x2-2026-12-22.md), [2026-12-23 page](in-fence-armadillo-x2-2026-12-23.md) |
| GPU job fences, non-root use of the `0666` galcore node | not measured | not measured | |

## Q7. Are `galcore` user signals orphaned after `kill -9`, and is release by signal id enough?

Answer: **observed yes to both on the Armadillo-X2 and the STM32MP257F-DK (2026-12-22): after `kill -9` the signal ids stayed in the driver's table and `drm-harness galcore-release --signal-id` set them from a second process. Whether the display recovers after a kill during a display run is not measured.**

| Part | Answer | Tag | Source |
|---|---|---|---|
| Orphan | on close the process DB only drops a reference of each user signal; the exported fence holds another and nothing signals it. A harness killed between create and release leaves a fence that never signals | read from source | [design](vendor-gpu-fence-sources-design.md) §4.6 |
| What the guard covers | `FenceGuard` covers SIGTERM, SIGINT, errors and drops, not SIGKILL, an abort or an OOM kill | read from source | [design](vendor-gpu-fence-sources-design.md) §4.6 |
| Effect on the display | on the untimed-wait reading, the CRTC's commit path stays stuck until reboot | inferred | [design](vendor-gpu-fence-sources-design.md) §4.6 |
| Release by id | `USER_SIGNAL/SIGNAL` looks the id up in the global signal DB with no owner check and the id stays while the fence holds its reference, so a second process can set it | read from source (lookup); inferred (that it releases the fence) | [design](vendor-gpu-fence-sources-design.md) §4.6 |
| Orphan on a board | a holder with two fences was killed with SIGKILL; the ids were still in the driver's signal table 7 s (X2, ids 105, 106) and 10 s (STM32, ids 167, 168) later, so the kernel had not freed them on exit | observed 2026-12-22 | [X2 page](in-fence-armadillo-x2-2026-12-22.md), [STM32 preflight](in-fence-stm32mp257f-dk-2026-12-22.md) |
| Release by id on a board | `galcore-release --signal-id` (command printed by `scripts/galcore-orphan-ids.sh --command` from the holder's log) gave `result=set`, exit 0, for both ids on both boards; no reboot; a repeat gave `status=-19`, the answer for an id already released | observed 2026-12-22 | same pages |
| Whether the display recovers | not measured: no kill was sent during a display run (F1–F4 ran with no kill on the STM32 and on the X2), so whether a release by id unblocks a stuck commit is open | not measured | |
| `pvr-sw` | not affected by this: closing the timeline fd signals everything | read from source | [design](vendor-gpu-fence-sources-design.md) §3.5, §7 |

## Q8. Which `galcore` ABI does each board's driver have?

Answer: **answered on both boards: the probe detected `Nxp6_4_11` on the Armadillo-X2 (`VERSION` 6.4.11 build 1190909, `hw_type=2`) and `St6_4_21` on the STM32MP257F-DK (6.4.21 build 1058597, `hw_type=2`), as the design expected (observed 2026-12-22).**

| Part | Answer | Tag | Source |
|---|---|---|---|
| Armadillo-X2 | galcore 6.4.11.p4 built into kernel 6.12.105; `gcsHAL_INTERFACE` has a `devIndex` and `devCtxt`, 64-byte `VERSION` form with the union at offset 40 | read from source (versions, fields); inferred (offsets on the board build) | [design](vendor-gpu-fence-sources-design.md) §4.1, §4.3 |
| STM32MP257F-DK | galcore 6.4.21 out of tree on kernel 6.6.129; no `devIndex` or `devCtxt`, union at offset 32, `sizeof` 376, both ioctl sizes must equal it | read from source (versions, fields); inferred (offsets on the board build) | [design](vendor-gpu-fence-sources-design.md) §5.1, §5.3 |
| Probe order | send the NXP form first. The ST build refuses it on size before dispatch. Only then send the ST form. A reply that matches no table entry is `galcore-abi-unknown` and nothing else is sent. The reverse order is unsafe, because the NXP build would accept a 376-byte buffer and misread it | inferred | [design](vendor-gpu-fence-sources-design.md) §5.3 |
| Probe on the boards | the NXP-first probe order picked the right ABI on both boards and the self-test passed on both; the X2 `release_ms` was 0.027 to 0.030 and the STM32's 0.036 to 0.041 | observed 2026-12-22 and 2026-12-23 | [X2 page](in-fence-armadillo-x2-2026-12-22.md), [STM32 preflight](in-fence-stm32mp257f-dk-2026-12-22.md) |
| That the ST build refuses the NXP form without side effects | not separated: the run only shows the final ABI was detected and the fences worked | not measured | |
| Board-build `sizeof(gcsHAL_INTERFACE)`, and the `hardwareType` that answers on the STM32 | not measured | not measured | [design](vendor-gpu-fence-sources-design.md) §9 |

## Q9. Why does F3a stay BLOCKED with these sources?

Answer: **none of the three can end a fence with an error, so `fail()` returns `Ok(None)` and the harness blocks `fence-error` by design.**

| Part | Answer | Tag | Source |
|---|---|---|---|
| Harness rule | `fence-error` runs only if `fail()` can end a fence with an error; otherwise it is BLOCKED `no fence source that can signal an error` | read from source | [design](vendor-gpu-fence-sources-design.md) §2 |
| `pvr-sw` | no file of the native sync path calls `dma_fence_set_error` | read from source | [design](vendor-gpu-fence-sources-design.md) §3.5 |
| `galcore` | an error or cancel status stays on the signal and is not given to the fence | read from source | [design](vendor-gpu-fence-sources-design.md) §4.4, §5.4 |
| Comparison | F3a is BLOCKED for all three, as for `sw_sync` boards. A BLOCKED is not a PASS or a FAIL | inferred | [design](vendor-gpu-fence-sources-design.md) §7 |
| Other ways to an error | none proposed, because the GPU-job variants are out of scope | read from source | [design](vendor-gpu-fence-sources-design.md) §6 |
| Board runs | F3a was BLOCKED `no fence source that can signal an error` on the AM62P (`pvr-sw`), on the STM32 (`galcore`) and on the X2 (`galcore`); how `tidss` or LTDC treat an errored fence is not measured | observed 2026-12-22 and 2026-12-23 | |

Nothing in Q5 to Q9 counts toward any milestone.

## Summary

| § 7 question | Answer today | Tag |
|---|---|---|
| Does the driver list `IN_FENCE_FD`? | yes on five recorded SoCs; no record for STM32MP257, AM62P and others | read from source; still open for the rest |
| Honoured with `NONBLOCK`, and event timing? | vkms: blocking waits, nonblocking does not; boards unknown | vkms, read from source; still open for boards |
| Token or per-layer fence? | per-buffer token, merged | host |
| Suspend `LatchTimeout` while waiting? | not suspended; policy undecided | host; still open |
| Is a `pvr-sw` or `galcore` fence a GPU completion? | no, CPU-signalled; the AM62P and STM32 PASSes are software-timeline results | read from source; observed 2026-12-23 (runs) |
| Do tidss, imx-drm and stm32-display take these fences as `IN_FENCE_FD`? | tidss yes (one `pvr-sw` fence) and LTDC yes (one `galcore` fence), observed 2026-12-23; imx-drm yes in one-layer mode (`--frame-layers 1`, observed 2026-12-23; FAIL in two-layer frame planning on 2026-12-22); F3b/bad fd on imx-drm not measured | observed |
| Orphaned `galcore` signals after `kill -9`, release by id? | orphaned and released by id on both galcore boards; display recovery not measured | observed 2026-12-22; not measured |
| Which `galcore` ABI on each board? | `Nxp6_4_11` (X2), `St6_4_21` (STM32) | observed 2026-12-22 |
| Why F3a stays BLOCKED? | no error path in any of the three; BLOCKED on all three boards | read from source; observed 2026-12-22/23 |
