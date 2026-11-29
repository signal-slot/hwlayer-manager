# Readiness tokens across DeviceLost: behaviour versus design

Compares what the engine does today with a readiness token when the backend reports `DeviceLost`, against what [../sync-fences.md](../sync-fences.md) and `SoW.md` say. Nothing here is a hardware result and nothing here is an M1, M2 or M3 claim. No device and no vkms was used for this note.

Tags: **host test** (a test in the repository that pins it; the test was not re-run for this note), **read from source** (a file read, with its path), **inferred** (reasoning from those), **design/proposal** (a suggestion, not a decision).

Files read: `crates/composition-fake/tests/readiness_recovery.rs`, `crates/composition-core/src/{engine,presentation,readiness}.rs`, `crates/composition-fake/src/lib.rs`, `docs/sync-fences.md` §3.1, §5, §6, §7, `SoW.md` §7.

## 1. What the engine does today

- On `BackendEvent::DeviceLost`, `Engine::device_lost` calls `Presentation::reset`, refreshes the capabilities (which bumps the plan generation), and queues `DisplayEvent::DeviceLost` (`crates/composition-core/src/engine.rs`, `device_lost`). Read from source.
- `Presentation::reset` drops every pending submission (`Dropped`) and releases every buffer that was pending or on screen (`Released`, once per buffer) (`crates/composition-core/src/presentation.rs`, `reset`). Read from source. Its text never mentions readiness, and `device_lost` has no call into the readiness table or into `clear_readiness`. Read from source.
- Consequence, inferred from the two functions above: the readiness entry of a buffer (`Pending`, `Failed` or `TimedOut`) is not touched by device loss. The entry changes only by `signal`, `remove` (a new write, unregister) or the failure and timeout paths (`crates/composition-core/src/readiness.rs`). Read from source.
- After recovery the next submit asks the readiness table again: `check_submit_with(.., waits)` refuses a pending buffer unless the backend waits, and `give_readiness` hands a still-pending token to a waiting backend again through `set_readiness` (`engine.rs`, the commit path and `give_readiness`). Read from source.
- A waiting backend's held commit is lost with the device. In the fake, `lose_device` clears its outputs and every operation, including `set_readiness`, fails with `DeviceLost` until `restore` (`crates/composition-fake/src/lib.rs`, `lose_device`, `restore`, `set_readiness`). Read from source. Whether a real backend does the same is not determined here.

Pinned by `crates/composition-fake/tests/readiness_recovery.rs` (all **host test**, fake backend only):

| Behaviour | Test |
| --- | --- |
| Pending stays pending through loss and recovery, is refused, nothing committed | `pending_buffer_stays_pending_and_refused_through_recovery` |
| After a capability change the pending frame is refused, old content stays | `pending_buffer_after_modeset_keeps_previous_content` |
| A waiting submission lost with the device is not scanned out after recovery, and is not reported `Presented` | `waiting_submission_lost_with_device_is_not_scanned_out_after_recovery` |
| Token signalled after recovery lets the next present through | `token_signalled_after_recovery_lets_the_next_present_through` |
| Waiting backend gets the token again and latches after the signal | `waiting_backend_gets_the_token_again_after_recovery` |
| Token failing during the outage: refused after recovery until rewritten; a late signal changes nothing | `token_failing_while_the_device_is_lost_refuses_the_frame` |
| Timeout during the outage is `TimedOut` and refused | `readiness_timeout_across_recovery_is_a_refusal` |
| Failure after the resubmit drops the frame, nothing shown | `failure_after_recovery_drops_the_resubmitted_frame` |
| Callers without tokens recover as before | `frames_without_tokens_recover_as_before` |

Not pinned by any test read: the events of a lost *waiting* submission. `reset` emits `Dropped` for it, but the test only asserts that `Presented` is absent. Inferred gap.

## 2. What the design says or implies

- §3.1 puts the token with the buffer: "readiness is a property of the content, not of where it is placed". Quoted. This implies a token is not tied to a display session. Inferred.
- §3.1 on release: "must never release it twice". Quoted. After `reset` releases a buffer that was pending on a token, the token stays; a later failure of it releases nothing twice because the submission is gone. Inferred, and consistent with `failure_after_recovery_drops_the_resubmitted_frame`.
- §5: "the core and the DRM backend both treat 'the device went away' as a state, not an error code; a fence error should map the same way only when the device is gone, otherwise to a refused submission." Quoted. It speaks of fence *errors*, not of what happens to a pending token on loss.
- §6 and §7 (recovery, loss, token lifetime): no sentence covers a token that is pending when the device is lost. Read from source (`docs/sync-fences.md`, §6 is report wording, §7 lists four open questions, none about loss). The design is silent.
- `SoW.md` §7: "No scanout of a partially rendered/unready buffer" and "Handle ... backend reset" and "Make dropped/overwritten pending frames observable". Quoted. Read from source.

## 3. Do they agree

Yes, there is no contradiction, but the design does not decide the point, so today's behaviour is unwritten policy rather than a requirement. Inferred.

- SoW §7 "no scanout of an unready buffer": met on the fake after recovery (`pending_buffer_stays_pending_and_refused_through_recovery`, `waiting_submission_lost_with_device_is_not_scanned_out_after_recovery`). Host test, fake backend only.
- SoW §7 observable drops: a lost waiting submission is dropped by `reset`; the readiness-specific assertion is missing (§1 gap). Read from source.
- The one soft spot is the producer's side of the token. A token the producer exported before the loss may be meaningless after recovery if it named a resource of the lost device (an imported fence, for example). Today the engine keeps it and the backend must refuse or fail it. This is inferred, and not tested on any backend but the fake, where tokens are plain numbers.

If the owners want the text and the code to say the same thing, the smallest changes are:

1. **Text only (design/proposal).** Add one sentence to `docs/sync-fences.md` §3.1: "Device loss does not change a buffer's readiness; submissions that waited are dropped by the reset, and the caller's token stays until it signals, fails or times out." Effect: none on callers or on the C ABI. Not done here; that file is out of this item.
2. **Engine change, only if a token must not outlive the device (design/proposal).** In `device_lost`, mark every `Pending` entry `Failed` (callers then see `BufferNotReady` until they write the buffer again, as in `token_failing_while_the_device_is_lost_refuses_the_frame`). Effect on callers: a producer that signals after recovery gets a refusal where today it gets a frame through (`token_signalled_after_recovery_lets_the_next_present_through` would change). Effect on the C ABI: no new function or struct; only the status the existing present call returns. A waiting backend would also need `readiness_failed` for each token, which is a behaviour change for the trait contract. Inferred.

## 4. Recommendation (design/proposal)

Treat today's behaviour as **settled, with the text sentence of change 1 added**, and cite the following as **open issues** for fence-docs:

- Settled (host test): a token survives `DeviceLost`; nothing unready is scanned out after recovery.
- Open: whether a token exported by the producer is still valid after the device came back. It depends on the backend, so it belongs to the backend work and to the board checks, not to the core. Not claimed here.
- Open (test gap, host): assert `Dropped` for a lost waiting submission in `readiness_recovery.rs`. Needs a code change, which this item does not make.

Why keep: the core cannot know whether a token died with the device; failing every token would refuse frames that are still valid for CPU-side or device-independent readiness, and would change the behaviour pinned by two existing tests. Inferred.
