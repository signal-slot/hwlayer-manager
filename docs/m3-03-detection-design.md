# M3-03 detection design: how the engine side detects a stalled or failed R5F producer

Status, 2026-11-29: **a desk design. Nothing in it is implemented, run or measured.** No board, camera or panel was used, no code was changed, and the document makes no hardware claim. Every timing value below is **not measured**: it is a parameter proposed for the firmware and the board session, tagged `inferred` (a choice, with its reason) or `read from source` (a file of this repository states it). A value can only become measured in the report of the board run.

It builds on [`m3-03-test-plan.md`](m3-03-test-plan.md) (scenes T9 to T12, timeouts, console lines), [`m3-03-board-test-design.md`](m3-03-board-test-design.md) (what each scene can and cannot show) and the host simulation `backends/twoplane/tests/m3_03_host.rs`. It reads `crates/composition-core/src/engine.rs` and `backend.rs`; it changes none of them. The open issue is M3-03 in `docs/open-issues.md`, which this document does not edit.

The document holds no board address, host name, user, credential or serial path.

## 1. What the engine can and cannot see

Read from `crates/composition-core/src/engine.rs` and `backend.rs`:

- The engine has **no clock**. `advance_time(now)` is how the client tells it the time, in ticks of the client's choice ("milliseconds, vsync counts, ..."). `set_latch_timeout(Some(t))` makes `poll_event` report `LatchTimeout` for a submission still waiting for its latch after `t` ticks.
- The latch timeout watches **the backend** (a commit that the hardware does not latch). It says nothing about the producer. A producer that stops calling the engine produces no submission, so nothing is overdue, and no event of any kind occurs. The test plan says the same for scene 9c: no latch timeout is expected during the stop (§5).
- The engine holds no heartbeat, no per-producer identity and no "last present" time. A buffer opened with `begin_write` and never closed stays `Writable`; `present` of it returns `CE_ERR_BUFFER_NOT_READY` (test plan §5, 9a).
- What stays on the panel when a producer stops is **the last committed frame, both planes**: the application plane keeps scanning its last presented buffer, the safety plane keeps its rectangle. Both are stale in the sense of "no longer updated" but the safety plane's content is only wrong if the producer is also the one that updates it.

Consequence: stall detection cannot be an engine event today. It has to be a **monitor outside the engine core** that uses the engine's existing, observable counters, driven by the vsync interrupt the firmware already has. The engine is unchanged; the monitor is firmware (or, on the host, test-harness) code. This document proposes the monitor; it does not write it.

## 2. Proposed mechanism

Two signals, one required and one optional.

### 2.1 Required: frame-counter staleness (producer-side commits)

The monitor keeps one counter, `stale_vsyncs`: the number of vsyncs since the producer last made a **successful** `present` (status `CE_OK`; `CE_ERR_BACKEND_BUSY` and `CE_ERR_BUFFER_NOT_READY` do not reset it). The vsync callback increments it; a successful present sets it to 0. Unit: vsyncs, the unit the firmware already counts (`backend.vsyncs`). The counter needs no timer resolution and is independent of the panel's frame period, which the test plan says is not read (§1 there).

Why this and not the commit count: `commit_count` also rises on safety flips, so it cannot separate "the application producer is alive" from "the safety layer is alive". The monitor therefore counts only the application producer's presents.

Limit, stated plainly: staleness cannot tell a **stalled** producer from one that **has nothing to draw**. A static screen legitimately produces no presents for a long time. The mechanism is therefore only valid with a producer that presents at a known minimum rate (a "keep-alive" present of an unchanged frame is a legal commit, so the contract is "present at least every `S_fail` vsyncs"). That is a producer contract, not something the engine can enforce.

### 2.2 Optional: heartbeat counter

A producer that is a separate execution context (a second task, or another core in M3-03's later extension; the test plan keeps one thread for now, §2 there) increments a word in a shared region once per its own loop. The monitor samples it at every vsync and treats "unchanged for `H_fail` vsyncs" as a stall. It detects a producer that is alive but blocked **before** it can present (for example in a drawing loop, scene 9a), which staleness also catches, only later. It adds a shared-memory word and therefore a memory-ordering question (scene 12's source study, being written elsewhere); it is **not** needed for the board scenes 9 to 12 as planned, where the producer is the test firmware itself. Recommendation: do not implement it for the first M3-03 run; staleness covers every scene.

### 2.3 Not used

- **Latch timeout as a stall detector.** Wrong object (backend, not producer), see §1. It stays the detector of a backend that does not latch; on healthy hardware any `CE_EVENT_LATCH_TIMEOUT` in T9 to T12 is a failure (test plan §3.2).
- **A hardware watchdog on the R5F.** Not read; out of scope for this design. Linux-side remoteproc state is a separate signal (what Linux sees when the R5F dies is the subject of the fault-source study, `docs/m3-03-r5f-fault-source.md`, which is not merged at the time of writing and is not relied on here).

## 3. Thresholds (all not measured)

All in vsyncs. The healthy producer's present rate on the board and the panel's frame period are not known (test plan §1: `T` is measured by the firmware at the start of T9). Absolute times below use 60 Hz only as a placeholder and are `inferred`, as in test plan §3.1.

| Name | Meaning | Proposed value | Tag | Reason |
| --- | --- | --- | --- | --- |
| `S_warn` | `stale_vsyncs` at which the monitor records "producer late" and does nothing else | 6 vsyncs (about 100 ms at 60 Hz) | inferred, not measured | A few frames of jitter must not warn; it stays below the latch timeout so the two are distinguishable. |
| `S_fail` | `stale_vsyncs` at which the producer is declared stalled and the safety action of §4 runs | 30 vsyncs (about 500 ms at 60 Hz) | inferred, not measured | Half the 1000 ms presented bound (read from source: `docs/board-test-am62p-r5f.md`, test plan §3.2), so detection finishes before a trial's own bound runs out. |
| `S_clear` | consecutive vsyncs after a successful present before "stalled" is cleared | 1 (the present itself) | inferred | A producer that presents again is alive; hysteresis here would only delay recovery. Revisit if scene 9 shows flapping. |
| latch timeout (existing) | backend overdue | 200 ms in the test plan | inferred (test plan §3.2) | Unchanged. Shown for comparison: `S_fail` is **not** the latch timeout. |
| `H_fail` (optional heartbeat) | heartbeat unchanged | equal to `S_fail` | inferred | Only if §2.2 is implemented. |

In scene 9 the stop lasts the hold, 5000 ms or 1000 ms (test plan §5). With `S_fail` at about 500 ms the 5000 ms stops cross it and the 1000 ms stops cross it too; both are meant to, so the run shows detection at all three stop points. These ratios depend on the unmeasured `T` and must be recomputed from the board's `T_us` before the run's numbers are judged. (the 5000 ms, 1000 ms and 500 ms figures are plan values, not measured)

## 4. What the safety layer does on detection

Rule: **detection never removes or blanks the safety plane, and never stops the vsync handling.** The safety rectangle is the thing the layer exists to keep correct; the producer failing must not change it.

| Step | Action | Basis |
| --- | --- | --- |
| On `S_warn` | Record a counter and one console line. No engine call. | Cheap and reversible. |
| On `S_fail` | Set a "producer stalled" flag; keep committing safety updates through the same engine as before. The stale application picture stays as it is (the last good frame). Record the vsync count of detection. | The stale last frame is defined and harmless to the engine; replacing it is a policy decision (below). |
| Optional policy on `S_fail` (not part of the first run) | Present one frame with the application layer replaced by a fixed placeholder (for example an opaque fill), the safety layer unchanged, so the operator can see the stall instead of a frozen picture. It is one ordinary commit and must pass the same checks as any other. | Needs a placeholder buffer registered in advance (a registered buffer is the only way to present without drawing, which is the point: the failed producer cannot be asked to draw). Whether it is wanted is an owner decision. |
| On a later successful present | Clear the flag, record the recovery in vsyncs. | Matches scene 9's restart (test plan §5). |

What the layer does **not** do: tear down or re-initialise the backend (a second R5F image needs a reboot, so re-init is not a recovery path on this board), force a latch, or reuse the producer's half-drawn buffer. A `Writable` buffer cannot be presented, so a half-drawn frame never reaches the panel by the engine's own rule.

The scene-9 photographs in the test plan already assert exactly this: during the stop the panel equals B0, and in 9a the marker colour is absent.

## 5. Map of scenes 9 to 12

Scene numbers and parts are the test plan's (T9 to T12). Host tests are in `backends/twoplane/tests/m3_03_host.rs` (a C program on a fake panel, run by `cargo test`); "fake engine" means `crates/composition-fake/tests`. Status values: **exists** (a test that runs on the host today), **partial**, **missing**. None of these tests measures timing or touches hardware.

| Scene | Failure | Mechanism | What the board shows | Existing host test | Missing host test |
| --- | --- | --- | --- | --- | --- |
| 9a, producer stops after `begin_write`, half drawn | producer stalled inside a draw | Engine rule (`CE_ERR_BUFFER_NOT_READY`) keeps the half-drawn buffer off the panel. Staleness (§2.1) detects the stop at `S_fail`. | status -33, no commit, `V >= M` vsyncs, B0 on the panel, marker colour absent, restart `+1` commit | `scene9_producer_stops_and_restarts` (exists; checks the refusal, no commit, restart) | The **staleness counter and the `S_warn`/`S_fail` crossing** are not tested anywhere: the host test has no monitor. A monitor-in-harness test over a fake clock counted in vsyncs is missing. |
| 9b, stops after `finish_write`, no present | producer stalled before present | Staleness at `S_fail`. Nothing for the engine to refuse. | no commit change during the stop, no event, `V >= M`, B0 on the panel | `scene9_producer_stops_and_restarts` (exists) | Same missing monitor test. |
| 9c, stops after a presented frame | producer stalled after present | Staleness at `S_fail`. A `LatchTimeout` is **not** expected (nothing is overdue). | `latched == commits`, no event, last frame stays | `scene9_producer_stops_and_restarts` (exists). Host-only: the latch-timeout path via `adv_latch_timeout_cycle`-style cases in `crates/composition-fake/tests` and `producer_latch_timeout` | Test that a stall does **not** produce `LatchTimeout` while a withheld latch **does** (the two detectors do not alias): missing as one test. |
| 10, safety flip during an in-flight application commit | not a producer failure: a race between the two commit sources | No detector. The engine's presentation bookkeeping (`PRESENTED`/`DROPPED`, one release) is the mechanism under test. A stall flag set during the sweep would be a bug in the monitor, since presents continue. | invariants I1 to I8, outcome classes `before`/`dropped`/`mid`, end-state photographs | `scene10_safety_flip_during_app_commit` (exists, offset sweep over the fake panel) | A check that the staleness counter never reaches `S_warn` during the sweep (presents are frequent): missing, and only meaningful once the monitor exists. |
| 11, back-to-back commits in one frame | not a producer failure: overload | No detector. `DROPPED` for superseded frames; `CE_ERR_EVENT_QUEUE_FULL` is the engine's own overload signal at large N (test plan §7: queue limit 148). | within/split classes, dropped counts, last frame on the panel | `scene11_back_to_back_commits` (exists) | The **overload that is the opposite of a stall** (a producer that presents faster than events are polled until the queue is full) has only the large-N record; no host assertion that the monitor's `stale_vsyncs` resets on every success in a burst. Missing, monitor-dependent. |
| 12a/12b, cache maintenance | stale **memory** (the DSS reads old pixels), not a stalled producer | **No detector is proposed.** Staleness and heartbeat both look healthy while the pixels are wrong. The mechanism is the flush call, whose arguments the firmware records (test plan §8). | flush calls, base, length, line alignment, photographs of 12a; 12b recorded as an observation | none: the fake reads no memory (`m3_03_host.rs` header says so) | Nothing can be tested on the host. The cache study (`docs/m3-03-cache-coherency-source.md`, in progress elsewhere) is the input; a missing-flush argument-check test (flush base and length equal the buffer) could exist at the C-glue level and does not. |
| Producer bad hand-over, latch timeout (not a numbered scene) | backend never latches, or producer hands over a bad buffer | `LatchTimeout` from the engine (backend detector) and the engine's rejection | host only | `producer_failure_does_not_touch_the_safety_plane` (exists); `interleaved_producer_and_latch_events` (exists) | none beyond the monitor tests above |

Reading of the table: the staleness monitor is the **only new thing** the design needs, and **no host test of it exists**. Scenes 10 and 11 do not need it; scene 12 cannot use it.

## 6. What is missing, in order

1. A monitor model in the host harness: `stale_vsyncs` driven by simulated vsyncs, with `S_warn` and `S_fail` as parameters, tested at the three stop points of scene 9, over a seeded interleaving, and checked for aliasing with `LatchTimeout`. Host-only, no engine change; belongs next to `m3_03_host.rs` or in `crates/composition-fake/tests`. The running item `twoplane-producer-failure` (`backends/twoplane/tests/producer_failure.rs`) and the fake-engine items `am62p-fake-safety` and `am62p-fake-recovery` may already cover part of this; **this design read none of them** because they were not merged, so check them before writing anything.
2. A decision on the placeholder-frame policy of §4 (owner).
3. Firmware code for the monitor and its console lines (`WARN`/`STALL` lines would extend test plan §3.3; that plan is not edited here).
4. Replacement of every number in §3 by a board measurement, starting with `T_us`.

## 7. Not shown by this design

- Anything about real R5F/DSS concurrency, interrupt latency, GO-bit timing or caches.
- That 6 and 30 vsyncs are good thresholds: they are placeholders chosen against the unmeasured 60 Hz assumption. (not measured)
- What Linux observes when the R5F actually faults or hangs (`docs/m3-03-r5f-fault-source.md`, not merged when this was written).
