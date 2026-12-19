# Q-07 decision: buffers after a refused commit that follows a lease or master loss (2026-12-19)

Portability evidence only, never counts toward M1, M2 or M3. This page is a decision record from reading source and the merged 2026-12-08 board record. It ran nothing and touched no board. Tags: **read from source** (file:line at the tip this page was written on), **observed (date, page)** (taken from a merged page, not re-run here), **inferred**.

## Decision

**KEEP.** After a lease or master loss, a refused commit (`Platform(13)` / NotMaster at validate, `Rejected` at the commit after `master_back`) leaves the last latched buffers in `Scanning`. The engine does not release them on the refusal. They are released exactly once, at the first latch of a successful commit after master is back. A real `DeviceLost` still resets the presentation and releases everything.

The current code already does this (see below); **no code change is needed** (inferred from the reading; the pinning tests are planned, not yet in the tree).

## Reasoning

1. A failed commit changes nothing. `Engine::commit` documents that on failure "the display and all buffer states are unchanged" (`crates/composition-core/src/engine.rs:423-425`, **read from source**). The backend call is `self.backend.commit(submission, frame, plan)?` at `engine.rs:483`, before the presentation records the submission (`submit_with`, `engine.rs:533-535`); an error returns at `:483` and nothing is recorded or released (**read from source**). `check_submit_with` at `engine.rs:473-475` is also only a check (**read from source**).
2. Refusals are not losses. `Backend::fail` (`crates/composition-drm/src/lib.rs:1142`) maps EINVAL/ERANGE/NOSPC to `Rejected` (`:1153-1156`, `class_of` at `:1584-1603`) and EACCES/EPERM with the CRTC objects still present to `DrmFailure::NotMaster` -> `Platform(errno)` (`:1157-1164`). The comment at `:1159-1160` says why: master "can change again, so the device is not lost". Only EACCES/EPERM/ENOENT with the objects gone, or ENODEV, give `DeviceLost` (`:1171-1173`) (**read from source**). The check path (validate) goes through `backend.check` (`engine.rs:393`, the call at the `let result = backend.check(frame, candidate)` line) and returns the backend error without touching presentation state (**read from source**).
3. `Scanning` means the hardware may still be reading the buffer. `Presentation::state` reports `Scanning` for any buffer in a current submission (`crates/composition-core/src/presentation.rs:262-267`; state diagram `presentation.rs:6,16`) (**read from source**). With only the CRTC off or master lost, the planes still hold the framebuffers and the kernel may still scan them (**inferred** for LTDC; `docs/stm32mp257-a6-recovery-analysis.md` C2 and `tools/drm-harness/src/recovery.rs:238-246`, `kept`, which accepts exactly the last shown frame). Releasing them would let the app reuse a buffer the display may still read. C2 argues the same (**read from source**, analysis doc, "not supported").
4. Release happens at the next latch. `Presentation::latched` swaps `pending` into `current`, takes the old `current` as `previous`, emits `Presented`, then calls `release_unused(&old.buffers)` (`presentation.rs:585-620`, release at the lines after `emit(Presented)`; `release_unused` at `:793-799`) which emits `Released` only for buffers no longer `in_use`, so a buffer shared with the new frame is not released and each old buffer is released once (**read from source**). Because the refused commits recorded no submission, the old frame is still `current` at that latch (**inferred** from 1 and 4; this is what the planned tests pin).
5. A real loss resets. `Engine::device_lost` (`engine.rs:725-734`) calls `presentation.reset()`, which emits `Dropped` for pending and `Released` once per buffer, then `DeviceLost` (`presentation.rs:627-660`) (**read from source**). `commit` returns `DeviceLost` when backend events lost the device (`engine.rs:451-453`, `:525-526`) (**read from source**). So the "release" path exists and is reserved for losses the backend reports.
6. Costs of the alternative. Releasing on `NotMaster`/`Rejected` would contradict (1) and (2), and would make a transient master change (compositor holds it, lessor drops it) look like a loss. It would also need a presentation operation that is not a latch and not a reset, i.e. new state-machine surface in a crate that keeps no dependencies (**inferred**).

## What the 2026-12-08 board record shows

- A6 on the STM32MP257F-DK (LTDC): script PASS, harness `VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (7,8); a new run latched 177 commits`; `still_busy=7,8 last_shown=7,8 not_released=-` (**observed 2026-12-08**, [board scenarios 2026-12-08](stm32mp257-board-scenarios-2026-12-08.md), A6 summary line and A6 table row).
- The commit after `master_back` was `Rejected`, with no `DeviceLost`; buffers 7 and 8 stayed `Scanning` (**observed 2026-12-08**, same page, as carried in Q-07 of [open questions](stm32mp257-open-questions.md)). This matches the KEEP behaviour in reasoning 1-2.
- The earlier FAILs (2026-11-28, 2026-11-29) were at least partly a too strict check (**observed**, [A6 fail analysis](stm32mp257-a6-fail-analysis.md), [A6 recovery analysis](stm32mp257-a6-recovery-analysis.md) C1; see also [A6 compare](a6-recovery-compare.md)).
- A4 (lease revocation) on the same board reported `DeviceLost` with 0 commit-like records after it (**observed 2026-11-28**, via C2 of the analysis page).

## What is NOT shown

- No board run with a `DeviceLost` after a master loss on the LTDC. The A6 board path never reached `DeviceLost`; the A4 `DeviceLost` is a lease revocation, a different path.
- The board record does not show the buffers released after master is back: the PASS verdict is about the state right after the refusals (7,8 kept) and that new commits latched. The release at the first successful latch is **read from source** only until the planned tests exist.
- The DRM backend's buffer state is not tested on the host: `composition-drm` needs a kernel device, and the engine-level behaviour is what the host tests model. The existing fake test `crates/composition-fake/tests/stm32mp257_a6_refused_commit.rs` says it cannot model `Platform(13)` at validate or `Rejected` at commit (its header, lines 9-16).
- Whether the LTDC really scans the old framebuffers during the refused period is inferred, not measured. No picture verdict exists (KVM away).

## Tests that pin it

Planned by other items of plan #470, named here so they can be found; they may not be in the tree yet:

- `crates/composition-core/tests/q07_refused_commit_after_loss.rs`: a stub backend returning `Platform(13)` at validate and `Rejected` at commit; asserts buffers stay `Scanning` through the refusals, and are released once at the first latch after master is back.
- `crates/composition-fake/tests/q07_master_back_release.rs`: the same sequence on the STM32MP257 topology with the fake's `fail_next_commits` / `lose_device` knobs; also that a `DeviceLost` still resets and releases.

If either test shows the code does NOT match this decision, this page must be corrected and the code change described there.

## Board reruns

Pending. A later item (board A6/A4 `--trace` reruns at the new tip) fills this in.
