# STM32MP257F-DK A6 "still Scanning" FAIL: candidate paths (2026-11-29)

Host-only reading of the recorded A6 FAIL. No board, KVM or console access, no code change, no new hardware result. Portability evidence only; it never counts toward M1, M2 or M3. Tags: **observed** (from the board record of 2026-11-28, which this file does not repeat in full), **read from source** (file:line on current main, 2026-11-29), **inferred**.

It adds to [`stm32mp257-a6-recovery-analysis.md`](stm32mp257-a6-recovery-analysis.md) (same record, earlier note) in three ways: it lists every candidate path, it uses the trace counts to rule one out, and it sets the fake-backend test beside the board record.

> **Superseded by the 2026-12-08 rerun (note added 2026-12-08).** The A6 FAIL analysed below no longer stands as the current state; D1's re-run is done. The rerun on main `eee299cb` (after the A6 `still_busy` change of `52dbfb7`) printed `A6 display-recovery PASS` (observed 2026-12-08), see [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md). Whether the engine should release buffers that stay `Scanning` after the refused commit is not decided here: it stays open as in that file and in [`a6-recovery-compare.md`](a6-recovery-compare.md). The text below is the record of its date and is not rewritten.

> **Resolved by the Q-07 decision (note added 2026-12-19).** The release-or-keep question left open above (defect D2, path P1) is decided: **KEEP**. After a lease or master loss, a refused commit (`Platform(13)` at validate, `Rejected` at commit) leaves the last latched buffers `Scanning`; they are released once at the first latch after master is back, and only a real `DeviceLost` resets and releases at once (read from source, no code change needed; the pinning host tests are planned in plan #470, so the release at the first latch is inferred until they merge). Reasoning and limits: [`stm32mp257-q07-refused-commit-decision.md`](stm32mp257-q07-refused-commit-decision.md). The D2 text below is the record of 2026-11-29 and is not rewritten.

## What the board run showed

From [`stm32mp257-board-scenarios-2026-11-28-trace.md`](stm32mp257-board-scenarios-2026-11-28-trace.md), `--loss master`, harness built from `e4fc84a` (observed 2026-11-28):

```
loss=master made=ok crtc_active_after_loss=false
first=error:validate:Backend(Platform(13)) first_ms=0 second=error:commit:Backend(Rejected) master_back=ok
reported=true still_busy=5,6 relatched=177 crtc_active_end=true
VERDICT recovery FAIL buffers 5,6 still submitted or scanning after the loss was reported: the engine did not release them
```

- `--loss disable` failed the same way, with `first=error:commit:Backend(Rejected)` (observed 2026-11-28).
- Trace counts of the A6 run: 359 commits (358 ok, 1 error), 358 latched, 712 released, `device_lost` 0, `dropped` 0, `latch_timeout` 0 (observed 2026-11-28). The 712 releases equal the releases of two ordinary runs of 181 and 177 latched commits (2 buffers per latch, the first latch releases nothing: 2 x 180 + 2 x 176; inferred by arithmetic). No release came from a loss.
- "Reported" in the record means only that `validate`, `commit` or the event poll returned an error, or a `DeviceLost`, `LatchTimeout` or `Dropped` event arrived (read from source: `tools/drm-harness/src/recovery.rs:64-83`, `report_of` at 86-100). `reported=true` here came from the two errors, not from an event.

## Candidate paths from the injected loss to buffers left Scanning

The injected event: the engine's descriptor drops DRM master, a second descriptor takes it and turns the CRTC off (`master`), or the engine's own descriptor turns the CRTC off (`disable`) (read from source: `tools/drm-harness/src/scenarios.rs:1851-1869`, the `Loss::Master` and `Loss::Disable` arms of `recovery`).

### P1. The engine only saw refused requests, and keeps the on-screen frame by contract (read from source)

1. `validate` after the loss: the TEST_ONLY commit fails with EACCES. `DrmBackend::fail` classes it as `Permission`; the CRTC objects still exist, so it logs `NotMaster`, does not mark the device lost, and returns `Platform(13)` (`crates/composition-drm/src/lib.rs:1118-1121`, class at 1502). In `check` the error comes from `fail` at `lib.rs:1339`.
2. The engine treats any error other than `Rejected` as fatal for planning and returns it (`crates/composition-core/src/engine.rs:386-395`). No buffer state is touched.
3. `--loss disable`: validate passes, because the master is still ours. `commit` has `modeset_done` set, so it is a nonblocking page flip without ALLOW_MODESET on an inactive CRTC (`lib.rs:1171`, `1362-1366`). The kernel refuses it with EINVAL, classed `Refused`, returned as `Rejected` (`lib.rs:1111-1114`, `1367-1379`; the errno of the real kernel is inferred, the record shows only `Rejected`).
4. `Engine::commit` returns the backend error with `?` before it records anything (`engine.rs:464`), and its documentation says "On failure the display and all buffer states are unchanged" (`engine.rs:402-407`). The last latched frame is `current` in the presentation slot, which `state()` reports as `Scanning` (`crates/composition-core/src/presentation.rs:264-272`).
5. The harness reads the states after both attempts and lists every `Submitted` or `Scanning` buffer as `still_busy` (`scenarios.rs:1900-1910`). Those are the two buffers of the last latched frame, 5 and 6 (`before_loss` shows the on-screen pair; observed 2026-11-28 only through the `still_busy` value, the `before_loss` line is not in the record: inferred that the pair is the same).
6. The check that failed. On `e4fc84a` `judge` failed on any non-empty `busy` (`git show e4fc84a:tools/drm-harness/src/recovery.rs`, line 175, read from source). Commit `21cd12a` (an ancestor of current main, a descendant of `e4fc84a`; read from source with `git merge-base --is-ancestor`) replaced it with `kept`, which excludes the last latched frame unless a `DeviceLost` was reported (`tools/drm-harness/src/recovery.rs:168-177`, used at `199-205`).

Result: buffers stay `Scanning`, by the engine's contract, and the old check called that a failure. This path matches every observed field, including `device_lost` 0 in the trace.

### P2. The engine polled a `DeviceLost`, and still showed Scanning (read from source, ruled out by the record)

- `mark_lost` queues `DeviceLost` only from `probe_device` (`lib.rs:925-935`), from a hang-up or `ENODEV` while reading events (`lib.rs:1009-1031`), or from `fail` when a Permission or Missing errno comes with the CRTC objects gone (`lib.rs:1128-1131`, `objects_gone` at 945-951).
- The engine answers a polled `DeviceLost` with `device_lost`, which calls `Presentation::reset`: every pending and current submission is forgotten and every buffer gets `Released` (`engine.rs:661-668`, `presentation.rs:619-652`).
- The fake test shows the same on the modelled topology: after a polled loss the scanning buffers go to `Ready` and a later commit works (`crates/composition-fake/tests/stm32mp257_recovery_a6.rs:240-250`, test at 251; host result on a model).
- So P2 would not leave buffers `Scanning`. The board trace has `device_lost` 0 and no `Released` caused by a loss (observed 2026-11-28), so P2 did not happen in this run. If it ever happens and buffers stay `Scanning`, that would be a new engine defect, which no source read supports.

### P3. The loss never reaches the engine as `DeviceLost`, because the CRTC still exists (read from source for the backend, inferred for the kernel)

- Turning the CRTC off, or taking master, removes neither the CRTC object nor the device. `objects_gone` asks `get_crtc` and only `ENOENT` or `ENODEV` count (`lib.rs:945-951`). A lease revocation would give that; this scenario does not (A4 does, and reports `device_lost_events=1`, observed 2026-11-28).
- The device probe at a latch timeout runs only when a submission is pending and overdue (`lib.rs:1067-1084`). After the loss no commit is accepted, so nothing is pending (`lib.rs:1395-1400` sets `pending` only on success). The probe never runs.
- That the kernel's `get_crtc` succeeds on the STM32 `stm` driver without master is inferred: the record shows no `device_lost` and no `Lost` entry, but the `backend_failures` field of the `loss_attempt` lines is not in the record.
- P3 is the reason P2 did not happen and P1 did. It is not a separate cause of the FAIL.

### P4. A frame the backend accepted but the display never latched (read from source, not seen)

- If a commit had been accepted while the CRTC was off, its buffers would be `Submitted` and the old frame `Scanning`; `LatchTimeout` would follow once the timeout elapsed (`presentation.rs:659-688`, `lib.rs:1067-1094`). Neither a `Dropped` nor a `LatchTimeout` is in the trace (0 each, observed 2026-11-28), and both attempts returned errors. Excluded by the record.

### P5. Buffers held by readiness bookkeeping (read from source, no evidence)

- A pending readiness token keeps a buffer out of `Ready`, not out of `Scanning` (`presentation.rs:324-360`). The A6 run uses plain buffers (no token is mentioned in the record). Excluded by inference.

## The board observation that tells them apart

Re-run A6 (both `--loss master` and `--loss disable`) with `--trace` on a harness built from current main, then read these fields:

| Field in the A6 output | P1 (contract, old check) | P2 (polled loss, buffers kept) | P3/P4 |
| --- | --- | --- | --- |
| `recovery_result` `not_released` (list produced by `kept`, `scenarios.rs:1982-1985`) | empty | non-empty | non-empty only if a frame was accepted |
| `recovery_result` `still_busy` against `last_shown` | equal (5,6 or the same pair) | busy buffers not equal to `last_shown`, or a `DeviceLost` was reported | `Submitted` buffers outside `last_shown` |
| `loss_attempt` `device_lost`, `events` and `backend_failures` (`scenarios.rs:1744-1755`) | `device_lost=false`, `NotMaster` / `Refused` in `backend_failures`, no events | `device_lost=true`, `DeviceLost` in `events` | `pending_latch=true`, `LatchTimeout` |
| Trace `device_lost`, `dropped`, `latch_timeout` counts | 0, 0, 0 | `device_lost` at least 1 | `latch_timeout` or `dropped` at least 1 |
| Verdict line | `PASS` | `FAIL ... not release` | `FAIL` |

The single deciding observation: with the fixed harness, `not_released` is empty and the verdict is PASS while `still_busy` equals `last_shown` and `device_lost` stays `false`. That confirms P1. A FAIL with a non-empty `not_released`, or a trace `device_lost` of 1 with buffers still `Scanning` in `buffers_after_loss`, means P1 is wrong and the engine has a defect the fake does not show.

The old record cannot decide between P1 and an engine defect by itself: `before_loss`, `buffers_after_loss` and the `loss_attempt` lines are not copied into the repository (`backend_failures` and `device_lost` are the missing pieces). A re-run should keep the full harness output with the trace (inferred need).

## Defect notes

- **D1 (suspected, already fixed on main): the A6 check was too strict in the build run on the board.** Evidence: P1. Fix options: (a) re-run on current main and record the result (nothing to change) (**done**: the 2026-12-08 re-run PASSed, see [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md)); (b) none else, `kept` is the fix. The recorded FAIL is then a scenario defect, not an engine one. It does not stand for the c2 and c3 acceptance until the re-run is recorded (inferred).
- **D2 (suspected, design question, not shown to be a defect): after the CRTC is turned off by someone else, the backend never does another modeset, so every later commit on that engine is refused.** Read from source: `modeset_done` is set once (`lib.rs:1396`) and never cleared, and `check` refuses a frame that works only with a modeset (`lib.rs:1327-1338`, `NeedsModeset` logged). The second attempt in the `master` run fails this way (`Rejected`; the kernel errno is inferred). The harness recovers with a new engine, whose first commit is a modeset, which the record shows working (`relatched=177`). Fix options: (a) keep it, and document that recovery is a new engine run (this is what A6 tests); (b) clear `modeset_done` when a refused commit follows a CRTC found inactive, so the same engine recovers; (c) report `DeviceLost` when the CRTC is found off after a refusal, so the engine releases its buffers and the application restarts. Choosing between them is a design decision for the owner of `composition-drm`; no option is applied here.
- **D3 (gap, not a defect): the fake cannot inject `Platform(13)` at check or `Rejected` at commit** (`stm32mp257_recovery_a6.rs:12-17`). The host test therefore shows the engine's rules, not the exact board sequence.

## Not done

No hardware was touched. The scenario was not re-run. Nothing in `crates/`, `tools/` or `scripts/` was changed. Files held by other plans (the harness, the scenario scripts, the board scenario docs) were read only.
