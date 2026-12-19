# STM32MP257F-DK A6 display recovery FAIL: host-only analysis (2026-11-28)

Host-only reading of the recorded A6 FAIL. No board access and no new hardware result. Portability evidence only; it never counts toward M1, M2 or M3. Tags: **observed** (from the board record, dated), **read from source** (code on the tip, 2026-11-28), **inferred**.

> **Superseded by the 2026-12-08 rerun (note added 2026-12-08).** The FAIL analysed below no longer stands as the current state. The rerun on main `eee299cb` (after the A6 `still_busy` change of `52dbfb7`) printed `A6 display-recovery PASS` (observed 2026-12-08), see [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md). Whether the engine should release buffers that stay `Scanning` after the refused commit is not decided here: it stays open as in that file and in [`a6-recovery-compare.md`](a6-recovery-compare.md). The text below is the record of its date and is not rewritten.

> **Resolved by the Q-07 decision (note added 2026-12-19).** Argument C2 below (do not release the on-screen buffers on `NotMaster` or `Refused`) is now the recorded decision: **KEEP**. The engine leaves the last latched buffers `Scanning` after a refused commit following a loss, and releases them once at the first latch after master is back; a real `DeviceLost` still resets and releases (read from source; the release at that latch is inferred until the host tests of plan #470 merge). Reasoning and limits: [`stm32mp257-q07-refused-commit-decision.md`](stm32mp257-q07-refused-commit-decision.md). The text below is the record of 2026-11-28 and is not rewritten.

## Short answer

- The FAIL most likely came from a scenario check that was too strict, and the harness has already been fixed. The board binary was built from `e4fc84a`; commit `21cd12a` ("drm-harness: recovery: hold only the last latched frame against the engine") is a descendant of `e4fc84a` and changes exactly that check (read from source, `git merge-base --is-ancestor`, 2026-11-28).
- The engine (`composition-drm`, `composition-core`) behaves as its documented contract says. No engine defect is shown by the record (inferred).
- Proposed owner: plan 461's harness (`tools/drm-harness/**`), as a re-run, not a code change. Nothing is proposed for `composition-drm`.

## What A6 checks

Read from source, `tools/drm-harness/src/scenarios.rs:1784-1790` and `tools/drm-harness/src/recovery.rs:1-25, 177-222`:

1. Commit the two-planes picture for `--seconds`.
2. Lose the display. `--loss master` (default): the engine's descriptor drops DRM master, a second descriptor takes it and sets `ACTIVE=0`. `--loss disable`: `ACTIVE=0` on the engine's own descriptor.
3. Offer a frame; the engine must report the loss (error, `DeviceLost`, `LatchTimeout` or `Dropped`) within `RECOVERY_BUDGET` of 2 s (`scenarios.rs:1668`, `loss_attempt` at `scenarios.rs:1689`).
4. `judge` then requires: the loss was made; the frame after it did not latch and was not silent; no buffer other than the last latched frame is still `Submitted` or `Scanning` (`kept`, `recovery.rs:168-176`); master back worked; the new engine run latched at least one commit; the CRTC is on at the end.

## What the record shows

All observed 2026-11-28 in `stm32mp257-board-scenarios-2026-11-28-trace.md` (second run, host UTC 10:45-10:47), harness built from `e4fc84a`:

- `--loss master`: `reported=true`, first frame `error:validate:Backend(Platform(13))`, second `error:commit:Backend(Rejected)`, `master_back=ok`, `relatched=177`, `crtc_active_end=true`, `still_busy=5,6`. Verdict line: `buffers 5,6 still submitted or scanning after the loss was reported: the engine did not release them`.
- `--loss disable` (extra run): first `error:commit:Backend(Rejected)`, `reported=true`, `still_busy=5,6`, `relatched=177`, `crtc_active_end=true`, same verdict.
- Every other A6 condition passed in both runs. The only failing condition was the busy-buffer one (observed 2026-11-28, [trace record](stm32mp257-board-scenarios-2026-11-28-trace.md), second run).
- The two busy buffers are the two on-screen buffers of the pre-loss two-planes frame (the record says they are "the two buffers on screen", in state `Scanning`). The record does not print the harness's `last_shown` field, because the binary predates it (inferred: the pre-loss frame used two layers, and 5,6 are two buffers).
- The trace counts for A6 (359 commits, 358 ok, 1 error; 0 `device_lost`) agree with `DeviceLost` never being emitted (observed 2026-11-28, [trace record](stm32mp257-board-scenarios-2026-11-28-trace.md), second run).

## Candidate causes

### C1. The scenario check was too strict (supported)

- Before `21cd12a`, `judge` failed on any non-empty `f.busy` (the diff removes `if !f.busy.is_empty()`; read from source, `git show 21cd12a`). After an error report the last latched frame is by design still `Scanning`, so the rule could not pass whenever the loss was reported as an error. The commit message says it failed "on every driver, not only on vkms" and that vkms gives PASS for both losses after the fix, with `busy=5,6` equal to `last_shown=5,6` (read from source, commit message; vkms is not hardware).
- The engine contract: `Engine::commit` doc, `crates/composition-core/src/engine.rs:273-276`: "On failure the display and all buffer states are unchanged". Only `device_lost` (`engine.rs:514-521`) calls `presentation.reset()` and emits `DeviceLost`. So a loss reported as a plain error must leave 5,6 `Scanning` (read from source).
- The record matches: the loss was reported as `Platform(13)` and `Rejected`, never `DeviceLost` (observed 2026-11-28), so no reset was due, and the busy set equals the expected last frame (inferred).
- The fixed rule is pinned on the host by `tools/drm-harness/src/recovery.rs:436-483` (`the_last_frame_still_scanning_after_an_error_report_passes`, `buffers_beyond_the_last_frame_or_after_device_lost_fail`).

### C2. The engine should release the on-screen buffers on NotMaster or Refused (not supported)

- `Backend::fail`, `crates/composition-drm/src/lib.rs:1094-1131`: `Busy` and `Refused` (EINVAL, ERANGE, NOSPC; `class_of`, `lib.rs:1448-1456`) log and return `BackendError::Busy` or `Rejected`. `Permission` (EACCES, EPERM) with the objects still there logs `DrmFailure::NotMaster` (`lib.rs:1114`) and returns `Platform(errno)`. Only `Permission` or `Missing` with the CRTC objects gone, or `Gone`, mark the device lost and return `DeviceLost` (`lib.rs:1120-1122`). The comment at `lib.rs:1110-1112` states the intent: not master "can change again, so the device is not lost" (read from source).
- Releasing the buffers on `NotMaster` would contradict that intent and the `Engine::commit` contract. The frame on the planes is still what the kernel scans when only the CRTC is off, and the framebuffers stay on the planes (read from source, `recovery.rs:160-166`; inferred for LTDC hardware). Releasing early would let an app reuse buffers the display may still read.
- Not shown on this board: a loss that the engine classifies as `DeviceLost` (a lease revocation, as in A4, where `device_lost_events=1` and 0 commit-like records followed, observed 2026-11-28).

### C3. A loss reported as the wrong class on LTDC (open, minor)

- On the `stm` driver the first answer after losing master was `EACCES` at `validate` (errno 13), the next `EINVAL` at `commit` once master was back and the CRTC off (observed 2026-11-28). The harness commit message reports the same two errnos from the DRM core on other drivers (read from source), so this looks driver-independent (inferred).
- Whether the engine *should* call `DeviceLost` for a master loss with a dead CRTC is a design question, not a defect shown here. The current design answers no (`lib.rs:1110-1112`).

### C4. The board binary was not the fixed harness (supports C1)

- Observed 2026-11-28: the harness was built from `e4fc84a`. Read from source: `21cd12a` came after it, and `git log e4fc84a..HEAD -- tools/drm-harness` lists the fix. The A6 verdict text in the record is the pre-fix wording's behaviour (`still_busy` equal to the whole busy set) (inferred).

## Which cause the evidence supports

C1 with C4. The failure is a stale check, already corrected on main, and the on-board behaviour (error report, master back, 177 of 177 commits relatched, CRTC on) is the recovery working. Confidence: medium-high. It is inferred, not observed, because no run with a binary at or after `21cd12a` exists on this board. The vkms result in the commit message is the only post-fix evidence, and it is not hardware.

## Proposed fix and owner

| Item | Owner | Action |
| --- | --- | --- |
| A6 verdict | plan 461 (`tools/drm-harness/**`, `scripts/board-scenarios*.sh`) | No code change. Re-run A6 on the board with a harness built at or after `21cd12a`, both `--loss master` and `--loss disable`, and record `last_shown` against `still_busy`. Expect PASS with `busy == last_shown`. |
| Engine | composition-drm | None proposed. If a re-run still fails with `busy` larger than `last_shown`, that is the engine-side defect to open. |
| Docs | the item that records the re-run | Replace "A6 FAIL, a new defect" in `stm32mp257-board-scenarios-2026-11-28-trace.md` with a pointer to this analysis once the re-run exists. This item does not edit it. |

## Host test that would pin it

A host test in `crates/composition-drm/tests/lost_master.rs` style (already holds a master-loss model, read from source, lines 185-218) or on `composition-fake`:

1. Commit a two-layer frame and let it latch, so its two buffers are `Scanning`.
2. Make the backend fail the next `validate` with `Platform(13)` and the next `commit` with `Rejected`, never `DeviceLost`.
3. Assert both buffers are still `Scanning` afterwards (the engine contract), and that no `DeviceLost` event appeared.
4. Then inject `DeviceLost` and assert both buffers are released.

Step 3 pins the "engine must not release on `NotMaster` or `Refused`" side; step 4 pins the other side that the harness `kept` rule relies on. The harness side is already pinned by the two unit tests in `recovery.rs` named above. The test files would be held by plan 461 or a `composition-drm` item; this analysis adds none.

## What this analysis does not show

- No hardware result newer than the 2026-11-28 second run.
- No A6 run with the fixed harness on this board.
- No comparison with an NXP A6 run: none exists in this record.
