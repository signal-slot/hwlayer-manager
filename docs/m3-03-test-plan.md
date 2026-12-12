# M3-03 test plan: safety flip and producer failure on the AM62P R5F and DSS

Status, 2026-12-03: **the plan is written and the draft exists, but nothing has run on a board.** The host-checked firmware draft `tests/board/am62p_r5f_m3_03/`, `scripts/am62p-r5f-run.sh` and the host simulations of the safety flip and producer failure on two-plane are on `main` (status rows, §0); the gaps of the simulations, scene 12 among them, are listed in [`m3-03-host-coverage.md`](m3-03-host-coverage.md). Scenes 9 to 12 have not run on the board and `scripts/am62p-scenes.py` does not yet know them. No board, camera or panel was used for this document, and it makes no hardware claim. Every number below is a parameter the firmware and the board session will use, not a result: where it comes from a file the row says `read from source`, otherwise `inferred`. No value is `measured`: the report of the board run (`docs/m3-am62p-report.md`) is the only place where one can become that.

Update 2026-12-12: §13 states, per scene, the draft's actual `SCENE`/`HOLD`/`RESULT` lines and which measured quantity sets each constant, against the candidate parameters of [`m3-03-param-candidates-2026-12-12.md`](m3-03-param-candidates-2026-12-12.md). Those candidates are inferred from Torizon figures ([`m3-03-am62p-report-2026-12-11.md`](m3-03-am62p-report-2026-12-11.md)); the firmware has not run on the board, so every firmware quantity there is `not measured`. §3 to §12 are unchanged and keep the placeholder values they were written with.

This plan settles what [`m3-03-board-test-design.md`](m3-03-board-test-design.md) left open: pass criteria, repetitions, offsets, timeouts and burst sizes. The design says what each scene is and what it can and cannot show. This plan does not repeat that and does not change it. The format follows [`m3-am62p-test-plan.md`](m3-am62p-test-plan.md): status marks, console lines, per-test pass criteria, a picture-and-log rule, order of work. The open issue is M3-03 in `docs/open-issues.md`.

The plan holds no board address, host name, user, credential, serial path or serial number. Where a command needs the board it says `<board>`.

## 0. Status marks and tags

| Mark | Meaning |
| --- | --- |
| main | exists on `main` today |
| planned | does not exist; the interface here is the intent |
| `read from source` | the value is stated by a file of this repository or by a source study in `docs/` |
| `inferred` | a choice or an estimate; the reason is given |

| Piece | Status |
| --- | --- |
| The eight scenes, `tests/board/am62p_r5f/src/scenes.c`, `scenes.h`, `main.c`, `hw_am62p.c`, `host/fake_panel.c` | main |
| Scenes 9 to 12 of the design: firmware draft `tests/board/am62p_r5f_m3_03/` (`src/m3_03_scenes.c`, `src/main.c`, `host/m3_03_host.c`) | main as a host-checked draft; it has not run on the board (§10) |
| `scripts/camera-check.py`, `scripts/am62p-scenes.py` (`expect`, `summary`) | main; `am62p-scenes.py` knows scenes 1 to 8 only, so scenes 9 to 12 need an extension (§10) |
| `scripts/am62p-r5f-run.sh` | main (`scripts/am62p-r5f-run.sh`, self-test `scripts/am62p-r5f-run.test.sh`); not yet run for scenes 9 to 12 |
| The host simulation of the safety flip and producer failure on two-plane: `backends/twoplane/tests/m3_03_host.rs`, `staleness_monitor_min.rs`, `safety_interleave_min.rs`, `app_disable_min.rs`, `producer_failure_min.rs` | main. These are host simulations behind a fake panel, **not board results**; they show no real GO bit, concurrency or cache behaviour. Gaps, among them scene 12 (no host test): [`m3-03-host-coverage.md`](m3-03-host-coverage.md) |

## 1. What this plan decides, and the unknowns it keeps

Decided here: the repetitions, the offsets, the burst sizes, the timeouts, the console line formats, the photographs, and a verdict rule for each test.

Not decided here, and kept as unknowns the firmware or the board session must fill in:

- **The frame period `T`.** The panel's mode is not read by any document (`docs/am62p-dss-source.md` records the driver's limits, not the Verdin panel; its device-tree rows say no DSS node is enabled in the files read). Offsets are therefore stated as fractions of `T` in permille, and the firmware measures `T` itself (§3). Where an absolute figure is needed for an estimate this plan uses 16.7 ms (60 Hz) and marks it `inferred`.
- **The timer resolution of the R5F.** Not read. Fine offsets (§4.2) are given in microseconds and the firmware refuses any offset smaller than two timer ticks (§3).
- **The trace buffer's size and wrap behaviour.** `docs/am62p-r5f-remoteproc-source.md` §3 says the reader stops at the first NUL byte and that whether the Zephyr RAM console wraps is not read. The plan keeps the console output small (§3.3) and the host polls often.
- **The MPU attributes of the buffers' region** (scene 12) and **the camera's frame rate and exposure** (burst checks of scenes 10 and 11). Both are unknown today; the plan gives the rule for each case.

Verdicts. Each test ends in one of **PASS**, **FAIL** or **INCONCLUSIVE**. INCONCLUSIVE means the test ran correctly and the stress did not reach the case it exists for (for example no trial of scene 10 hit the "dropped" case). It is not a pass, and the report states what is not shown.

## 2. The tests

| Test | Design scene | Parts |
| --- | --- | --- |
| T9 | Scene 9, producer stops mid-sequence and restarts | 9a half-drawn buffer, 9b finished buffer never presented, 9c presented then silence |
| T10 | Scene 10, safety flip issued during an in-flight application commit | offset sweep |
| T11 | Scene 11, back-to-back commits within one frame | burst sizes, within-frame and split bursts |
| T12 | Scene 12, cache maintenance for buffers the DSS reads | 12a drawn and flushed, 12b drawn and not flushed |

Every test starts from the same baseline **B0**: the state of scene 2 (application plane on, blue; safety rectangle on the left, red). The firmware re-establishes B0 through the engine before each test (its commits are counted in the test's first line as `setup`, not in the test's delta). All four tests run once per image, in the order T9, T10, T11, T12, after the eight scenes and their `RESULT` line. Reason (`inferred`): the eight scenes are the baseline evidence; a failure in the new tests must not hide a failure of the old ones.

**Concurrency decision.** The tests use one thread and the vsync interrupt. A second producer thread with a mutex is not part of this plan. Reason (`inferred`): the design notes that the demo's own locking is not in this repository, so a mutex layout chosen now would test the test. The interrupt is the concurrency that `backends/twoplane` documents (`ce_twoplane_port` protects state shared with it). A producer thread is a later extension, listed in §10.

## 3. Common timing, console and measurement rules

### 3.1 Timing parameters

| Parameter | Value | Tag | Reason |
| --- | --- | --- | --- |
| `T`, the frame period | measured by the firmware at the start of T9 as `1000 ms / (vsyncs counted in 1000 ms)`, the draft prints the period it measures in the `SCENE 10 flip-sweep: period <n> us, ...` line (not run) | inferred (the method); the value is a board result | The panel mode is not read. `backend.vsyncs` is incremented in the vsync interrupt (design, `scenes.c`). |
| Placeholder for estimates only | 16.7 ms | inferred | 60 Hz. Used only to estimate run time in §8. |
| Offset origin | the vsync callback (`backend.vsyncs` increments, the port's `wake`) | read from source (`docs/m3-03-board-test-design.md`: "aligned to the vsync callback") | |
| Where the DSS takes the new values | in the vertical front porch, before the vsync interrupt: the page-flip code in `drivers/gpu/drm/tidss/tidss_crtc.c` says new settings are taken at VFP and the GO bit clears then, "before the vblank interrupt" | read from source (`docs/am62p-dss-source.md`, row "Latched count vs commits", Linux tidss, not the R5F driver) | So the latch happens at a phase slightly **before** the callback, `T - d_vfp`. `d_vfp` is the front porch time and is not known (porch limits are in the same document; the panel's value is not). Offsets close to `T` therefore cover the latch (§4.2). Whether the R5F driver's GO bit behaves the same is `inferred`. |
| GO bit | the VP control register's GO bit, shadowed overlay and plane registers, per video port | read from source (`docs/am62p-dss-source.md`) | |
| Timer tick | read by the firmware (`k_cyc_to_ns` or equivalent) and not printed by the draft (it uses `k_uptime_ticks` converted to microseconds) | inferred | Not read. Offsets below two ticks are refused (`SKIP`, counted, §3.3). |
| Wait for a vsync | `wait_wake(ms)` with `ms = 4 * T` as the cap | inferred | Four frames is long past any healthy wait and short against `TEST_HOLD_MS`. |

The firmware places a call at **phase** `p` (permille of `T`, 0 to 999) by waiting for the vsync callback and then busy-waiting `p * T / 1000`. A call whose phase was missed by more than one tick is counted as `late` and the trial is repeated (at most 3 times per trial, then `SKIP`).

### 3.2 Timeouts

| Name | Value | Tag | Reason |
| --- | --- | --- | --- |
| Presented bound | 1000 ms from the submit | read from source (`docs/board-test-am62p-r5f.md`, `docs/m3-am62p-test-plan.md` §2.1 criterion 3) | The existing bound; kept so the same word means the same thing in all twelve scenes. |
| Latch timeout, `ce_set_latch_timeout` and `ce_advance_time` | 200 ms, driven from the firmware's timer with `ce_advance_time(now_ms)` | inferred | About 12 frames at 60 Hz: it does not fire on a healthy GO bit, and it fires well inside the presented bound. **On healthy hardware any `CE_EVENT_LATCH_TIMEOUT` in T9 to T12 is a failure** (§5 to §7). |
| `CE_ERR_BACKEND_BUSY` retry | wait one vsync (`wait_wake(T)`), try again, at most 3 retries per present | inferred | The backend refuses until the previous latch is reported (design); that report comes at the latest one frame later, plus the interrupt. Three retries is three frames. More is a failure. |
| Settle after a trial | until every submission of the trial has `PRESENTED` or `DROPPED`, at most 1000 ms | read from source (presented bound) | |
| Hold for photographs | 5000 ms, `TEST_HOLD_MS` | read from source (`tests/board/am62p_r5f/CMakeLists.txt`) | The existing value; the camera plan of `docs/m3-am62p-test-plan.md` §5 needs three pictures per state inside one hold. |
| Short hold (repetitions without photographs) | 1000 ms | inferred | At least five latch timeouts, so a pending latch timeout would show. |
| Host trace poll | at most 1 s between reads, each read stored with the host's time | inferred | The buffer is a ring of unknown size (§1); a short interval keeps a line from being overwritten between reads. |
| Host watchdog | 300 s without a new trace line, or 300 s after the last scene's start | inferred | The estimated run is about 100 s (§8); three times that means the image is stuck. A watchdog stop is FAIL of the test that was running. |
| `rproc` stop | up to 5000 ms (shutdown handshake) | read from source (`docs/am62p-r5f-remoteproc-source.md` §2 row C) | Applies to the restore (§9), not to any test. A second image needs a reboot. |

### 3.3 Console lines

Four kinds of line, all `printk`-like (`%s %d %u %x` only, as `scenes_env.log`):

1. `SCENE <n> <name>: ... : ok|FAIL`, **one per part**, in the family of the existing line, so `scripts/am62p-scenes.py summary` can read it (once extended, §10). The parts are named `producer-stop-a`, `producer-stop-b`, `producer-stop-c` (scene 9), `flip-during-commit` (10), `burst` (11, one line per burst size and class), `cache-flushed` and `cache-unflushed` (12).
2. The draft prints per-trial detail as `SWEEP 10 offset <us> us rep <r>: ...` (one per trial) and `SWEEP 10 offset <us> us: before ... mid-write ... dropped ...` (one per offset), `BURST 11 rep <r>: ...`, `HOLD <n> <name>: ...`, `FLUSH 12 <name>: ...`, `DRAW <n>: ...`, `PANEL <n> <name>: ...` (host program) and `SETUP: ...`. The names `STEP` and `HIST` that earlier versions of this plan used are **not printed by the draft**; wherever §5 to §8 below show a `HIST` or `STEP` line, read it as the intended content of the draft's `SWEEP 10` and `BURST 11` lines. The trace budget limit on such lines is **not implemented** in the draft (it prints every trial).
3. `RESULT PASS (scenes 9-12, flush errors <n>, vsyncs <n>)` or `RESULT FAIL (<n> checks failed, flush errors <n>, vsyncs <n>)` or `RESULT FAIL (setup)`, printed once, after the last part. There is no `RESULT M3-03` line and no INCONCLUSIVE value in the draft's final line: an INCONCLUSIVE verdict is the report's, from the `SCENE` lines.

Trace budget: at most 60 lines and about 6 KiB for T9 to T12 together on a healthy run (`inferred`; the buffer's size is not read, and the report states it once read from the image's resource table). A line that would exceed the budget is dropped and counted, and the final line would then say `trace_dropped <k>`; a non-zero count makes the run INCONCLUSIVE at best. The draft has no such counter (see item 2).

Common fields of a `SCENE` line, written `<common>` below:

```
status <s> (expected <s>), commits <c> latched <l> (+<d>, expected +<d>), events <e> latch_timeouts <t>
```

## 4. Offsets, repetitions and burst sizes: the rules behind the numbers

### 4.1 Repetitions

The repetition counts follow one rule (`inferred`): with `n` trials of a case and zero failures, the 95% upper bound on the failure rate is about `3/n` (the "rule of three"). A hazard that occurs in a fraction `q` of trials is missed with probability `(1 - q)^n`. For `n = 20`: `q = 0.2` is missed 1% of the time, `q = 0.1` is missed 12% of the time, and the bound on an unseen failure is 15%. For `n = 30` the bound is 10%. The plan uses 20 per offset (T10), 30 per burst case (T11), and says in the report what the bound is. It does not claim more. A race that happens in one trial in a thousand is outside what this plan can show; that is stated in §11.

Deterministic cases (T9, whose path the host tests already cover) get 3 repetitions at three phases, not a statistical count.

### 4.2 Offsets for T10

The first present of a trial is issued at phase 50 permille of the frame in which the trial starts. The second present is issued at the offsets of the table below, measured from the same vsync callback, so "offset" is the time between the two presents' phase origin. Offsets 1 to 7 are fractions of `T`; offsets 8 to 13 are given as `T - d` in microseconds to land around the inferred latch point (§3.1: before the callback by the front porch time, `d_vfp` unknown); offset 14 is in the next frame.

| # | Offset | Tag | What it covers |
| --- | --- | --- | --- |
| 1 | 100 permille | inferred | second present early in the frame, long before the latch |
| 2 | 250 permille | inferred | |
| 3 | 500 permille | inferred | |
| 4 | 750 permille | inferred | |
| 5 | 900 permille | inferred | |
| 6 | 950 permille | inferred | |
| 7 | 980 permille | inferred | close to the end of the frame |
| 8 | `T - 2000 us` | inferred | the latch point is probably within a few front-porch widths of the callback; a log-spaced approach (2 ms down to 50 us) is the cheapest way to cross it without knowing `d_vfp` |
| 9 | `T - 1000 us` | inferred | |
| 10 | `T - 500 us` | inferred | |
| 11 | `T - 250 us` | inferred | |
| 12 | `T - 100 us` | inferred | |
| 13 | `T - 50 us` | inferred | skipped (counted) if below two timer ticks |
| 14 | `T + 20 permille` | inferred | after the callback: the first commit is already latched, the second is an ordinary commit ("latched before") |

14 offsets times 20 repetitions is 280 trials. Reason for 20: §4.1. Reason for the spread: the hazard of interest is the latch landing before, between and after the second commit's writes (design, scene 10); the fraction offsets show the two safe sides, the microsecond offsets look for the boundary.

### 4.3 Burst sizes for T11

| Class | N | Start phase | Repetitions | Required | Tag |
| --- | --- | --- | --- | --- | --- |
| within-frame | 2 | 100 permille and 400 permille | 30 each | yes | inferred |
| within-frame | 3 | 100 and 400 permille | 30 each | yes | inferred |
| within-frame | 8 | 100 and 400 permille | 30 each | yes | inferred |
| split by a frame start | 3 | 900, 950, 980 permille | 20 each | yes | inferred |
| split by a frame start | 8 | 900, 950, 980 permille | 20 each | yes | inferred |
| large | 32 | 100 permille | 10 | recorded | inferred |
| large | 64 | 100 permille | 10 | recorded | inferred |

Reasons: N=2 is the smallest merge; N=3 is the design's example (application buffer 1, buffer 2, buffer 1 again, with a flip in between); N=8 is a producer that outruns the display by 8 to 1. The event queue holds `MAX_EVENTS = 4 * (2 * 16 + 1) + 16 = 148` events (read from source: `crates/composition-core/src/limits.rs`). A dropped submission produces a dropped event and releases, so about 3 to 4 events per present (`inferred` from the design's event order); 32 stays below the queue limit when polled, 64 is meant to reach it when the producer does not poll inside the burst. `CE_ERR_EVENT_QUEUE_FULL` at N=64 is recorded and not required (design: "Recorded, not required"). Whether a burst of N stays within one frame depends on how long a `ce_present` takes on the R5F, which is not known; the vsync count before and after each burst decides the class (§6). A "within-frame" burst that crossed a frame start is moved to the "split" class and counted as such, not discarded.

## 5. T9: producer stops mid-sequence and restarts

*Scenario.* Three sub-tests (design scene 9). Stop points: **9a** after `ce_begin_write` of an application buffer, half drawn (the first half of the buffer is painted with a marker colour, magenta `0xF81F` in RGB565, `inferred`), before `ce_finish_write`; **9b** after `ce_finish_write`, no `ce_present`; **9c** after a `ce_present` that was presented, no further call. Restart: finish the write if open, then `ce_present` a frame with a new application colour (yellow, `0xFFE0`, `inferred`: a third colour, so stale and new differ).

*Repetitions.* 3 per sub-test, at stop phases 100, 500 and 900 permille (`inferred`: three phases of the frame, deterministic path). The first repetition holds 5000 ms and is photographed; repetitions 2 and 3 hold 1000 ms and are not.

*Stop duration.* The stop lasts the hold (5000 ms or 1000 ms), which is at least five latch timeouts. During the stop the firmware does nothing but wait; the vsync interrupt keeps running.

*Expected console lines*, one per sub-test, after its three repetitions (`R` is the repetitions run, `V` the vsyncs counted):

```
SCENE 9 producer-stop-a: <common>, state writable (expected writable), vsyncs +<V> (min <M>), restart status 0 (expected 0), restart commits +1 (expected +1), presented yes, released 1 (expected 1), reps 3: ok
SCENE 9 producer-stop-b: <common>, vsyncs +<V> (min <M>), restart status 0 (expected 0), restart commits +1 (expected +1), presented yes, released 1 (expected 1), reps 3: ok
SCENE 9 producer-stop-c: <common>, vsyncs +<V> (min <M>), reps 3: ok
```

In 9a the `<common>` block is the **stop**: `status -33 (expected -33)` (`CE_ERR_BUFFER_NOT_READY`, read from source: `composition_engine.h`), `+0 (expected +0)` commits, `events 0`. In 9b and 9c the stop has no engine call, so `status` is `0 (expected 0)` for the last call before the stop and `+0` commits during it. `M` is `0.9 * hold_ms / T`, rounded down (`inferred`: 10% allowance for the measurement of `T` and the phase of the first and last frame; its purpose is to show the interrupt kept running, not to measure `T`).

*Pass rule.* A sub-test passes when, in all 3 repetitions:

1. 9a: `ce_present` of the half-drawn buffer returns `CE_ERR_BUFFER_NOT_READY`, `commit_count` is unchanged, `ce_buffer_state` is `WRITABLE`, no event is reported.
2. 9b and 9c: `commit_count` and `latched_count` are unchanged during the stop, no event is reported during the stop (in particular `latch_timeouts 0`).
3. `V >= M`: the vsync interrupt ran during the stop.
4. After restart (9a, 9b): status `CE_OK`, exactly one commit (+1: the application buffer; the plane is already on), `latched == commits`, exactly one `PRESENTED`, no `DROPPED`, the previous application buffer released once, and only after the `PRESENTED`.
5. The photographs below pass.

Any single violation is FAIL. A missing `SCENE 9` line is FAIL of that sub-test and of the sub-tests after it (as in `docs/m3-am62p-test-plan.md` §2.1). 9c's `CE_EVENT_LATCH_TIMEOUT` is **not** tested on the board: the design says there is no way to withhold the GO bit, so it stays a host-only check (`adv_latch_timeout_cycle`). The report says so.

*Photograph.* Per sub-test, repetition 1 only, three pictures of each state, judged with `scripts/camera-check.py` (median verdict, as `docs/m3-am62p-test-plan.md` §5):

- **During the stop:** EXPECT = B0 (blue, red rectangle on the left), and `--compare` against the B0 picture taken just before the test, every region `"same"`. In 9a the marker colour (magenta) must be absent from every region; a pixel set of that colour is FAIL.
- **After the restart:** EXPECT = yellow application plane, red rectangle on the left.

Pass rule for the photographs: `VERDICT: PASS` for all six states of the three sub-tests (during, after), and `"same"` for the three comparisons. A photograph that fails is FAIL of the sub-test, and the picture-and-log rule applies: both must hold.

## 6. T10: safety flip during an in-flight application commit

*Scenario.* Per trial, from B0 or its mirror: present 1 changes the application buffer (blue to green); present 2, at the offset of §4.2, changes the application colour as well and flips the safety rectangle (left to right). The trial alternates direction (green to blue, right to left) so that B0 comes back every second trial; the firmware makes the number of trials per offset even and ends with an explicit present of the end frame (green, rectangle on the right) before the hold. Present 2 may report `CE_ERR_BACKEND_BUSY`; the firmware waits one vsync and retries (§3.2) and counts the retries.

*Repetitions and offsets.* 14 offsets times 20 trials (§4.2, §4.1). 

*Per-trial invariants* (from the design's firmware check; each is a test of the firmware's own reading of the engine):

- **I1** every `ce_present` returns `CE_OK` or `CE_ERR_BACKEND_BUSY`; a retry loop ends within 3 retries.
- **I2** each submission ends with exactly one `PRESENTED` or `DROPPED`, within 1000 ms, never both, never neither.
- **I3** `PRESENTED + DROPPED` equals the number of successful presents.
- **I4** `latched_count` reaches `commit_count` within 1000 ms and never exceeds it.
- **I5** a buffer is released once, and only after the `PRESENTED` of the submission that replaced it, or at the `DROPPED` of a submission that never latched; no buffer is `SCANNING` and released.
- **I6** after the trial, the buffers of the last submission are `SCANNING`.
- **I7** `CE_EVENT_LATCH_TIMEOUT` is not reported.
- **I8** the last submission of the trial ends `PRESENTED`, never `DROPPED` (nothing replaces it).

*Outcome classes* (counted per offset, from the events and `backend.pending`; read from the design): `before` (first presented, second an ordinary commit), `dropped` (first dropped, second carries both), `mid` (the latch landed while the second present's writes were in flight: first presented, second pending). Which class a trial lands in is a **result**, not a requirement, except for coverage (pass rule 3).

*Expected console lines:*

```
HIST 10 flip-during-commit: offset <k> phase_pm <p> reps 20 before <b> dropped <d> mid <m> busy_retries <r> late <l> skipped <s>
SCENE 10 flip-during-commit: <common>, trials <n>, violations <v>, classes before <b> dropped <d> mid <m>, busy_retries <r>: ok
```

One `HIST` line per offset (14 lines). `<common>` here is the sum over all trials: `status 0 (expected 0)` is the last present's; `commits ... (+<d>, expected +<d>)` is the sum of the trials' writes against the expected sum; `events <e>` is the total, expected `2 * trials` terminal events plus releases. A violating trial adds a `STEP 10 flip-during-commit: trial <i> offset <k> invariant <Ik>` line.

*Pass rule.* **PASS** when all of these hold:

1. `violations 0`: no trial broke I1 to I8, and `commits` equals the expected sum.
2. `latch_timeouts 0`.
3. Coverage: at least one trial in class `dropped` and at least one in class `before`. (The class `mid` is not required.)
4. `skipped` is at most 2 of the 14 offsets (only offsets 12 and 13 may be skipped for the tick limit, §3.1) and `late` is at most 10% of trials.
5. The end-state photographs pass (below).

**FAIL** if rule 1, 2 or 5 is not met. **INCONCLUSIVE** if only rule 3 or 4 is not met (the sweep did not reach the case; the report names which and gives the `HIST` lines). A `mid` count above zero is **recorded** in the report with its offsets and is not a failure: the engine's contract is about the reported latch (design, scene 10).

*Photograph.* The held end frame (green, red rectangle on the right), three pictures, EXPECT from the extended `am62p-scenes.py` (§10): the application plane green and the rectangle on the right. The end state is one of the two defined states, never one plane new and one old; a picture showing green with the rectangle on the left, or blue with it on the right, is FAIL (that end state means the last frame did not reach one plane). Mixed-state burst scan (design): **only if** the camera probe has shown that the AM62P camera resolves single panel frames (frame rate and exposure measured, not known today). In that case a burst of at least `4 * T` around trial offset 12 and 13 is scanned for any frame whose safety rectangle and application colour disagree with both B0 and the end state; one such frame is recorded as **atomicity not shown** and makes the claim "no visible intermediate state" FAIL, but not the firmware part. Without the capability the report says: "the end state was judged; intermediate states were not."

## 7. T11: back-to-back commits within one frame

*Scenario.* A burst of `N` presents with no wait between them, each a different frame (application buffers 1, 2, 1, ..., with a flip in the middle; the colours of the intermediate frames differ from the last: blue, green, then yellow). The burst's start phase is given in §4.3. The firmware counts the vsyncs before the first and after the last present, and classes the burst **within** (`vsyncs delta 0`) or **split** (`delta >= 1`) by that count, not by the intended class.

*Expected console lines:*

```
HIST 11 burst: n <N> class within|split start_pm <p> reps <R> within <w> split <s> dropped_sum <d> presented_sum <p> busy <b> queue_full <q>
SCENE 11 burst: n <N> class within, <common>, bursts <R>, dropped <N-1 per burst>, presented 1 per burst, releases <r> (expected <r>), violations <v>: ok
SCENE 11 burst: n <N> class split, <common>, bursts <R>, presented <k> (max <delta+1>), violations <v>: ok
```

One `SCENE 11 burst` line per row of §4.3 with `Required` yes (five lines: N=2, 3 and 8 within-frame, N=3 and 8 split), and one `HIST` per row (seven). The large bursts print a `HIST` line and a `SCENE` line whose ending is `recorded`, not `ok`/`FAIL`: `SCENE 11 burst: n 64 ... queue_full <q>: recorded`.

*Pass rule per required row.* All bursts of the row satisfy:

1. **Within-frame bursts** (vsync delta 0): exactly `N - 1` `DROPPED`, exactly one `PRESENTED`, and it is for the last submission; `commit_count` rose by the writes of the `N` frames; after the next frame start `latched_count == commit_count` (the jump of `latched_count` equals the number of commits of the burst); every buffer of a dropped frame that is not carried into the last frame is released once, after its `DROPPED`; a buffer carried into the last frame is not released; no `CE_ERR_BACKEND_BUSY` (if it happens it is counted and polled and retried as in §3.2, and the row's `busy` count is reported, but a burst that needed a retry is moved out of the row's strict count and checked as split).
2. **Split bursts** (vsync delta `k >= 1`): `PRESENTED + DROPPED == N`; `1 <= PRESENTED <= k + 1`; the last submission ends `PRESENTED`; the releases follow I5 of §6; `latched_count == commit_count` after settle.
3. `latch_timeouts 0` and no `CE_ERR_EVENT_QUEUE_FULL` for `N <= 32` (queue limit 148, §4.3). A `CE_ERR_EVENT_QUEUE_FULL` at `N <= 32` is FAIL (the queue size or the polling is wrong).
4. A row with fewer than 20 bursts of its intended class after reclassification (a "within" row where more than a third of bursts split, or a "split" row whose burst never crossed) is **INCONCLUSIVE** for that row. The report says how many of each class ran.

**PASS** of T11 when every required row passes (rules 1 to 3) and the photographs pass. **FAIL** when any burst of any required row violates a rule. **INCONCLUSIVE** when every violation count is zero but a row fell under rule 4. The `recorded` rows (N=32 and N=64) never decide the verdict; a `CE_ERR_EVENT_QUEUE_FULL` at N=64 is reported with the count.

*Photograph.* Two held end states: the last burst of N=3 and of N=8 (within-frame, start phase 100 permille). Three pictures each, EXPECT from §10: the last frame (yellow application plane, rectangle on its final side). The intermediate colours (blue, green) are absent: a photograph that shows blue or green where yellow is expected is FAIL (the panel stayed on a dropped frame). If the burst-capable camera is available, a burst photographed during the stress is scanned for a dropped frame's colour appearing for one panel frame; one such frame is recorded as "the driver took a commit the engine reported as dropped" and makes the T11 verdict FAIL. Without the capability: "only the held end state was judged."

## 8. T12: cache maintenance for buffers the DSS reads

*Scenario.* **12a**: draw the application buffer, `env->flush(base, height * stride)`, present (the existing behaviour). **12b**: draw a new colour into the buffer **without** the flush and present. The design explains why 12b is a control, and that "no difference" is an answer. 12c is not in this plan (it is M3-05's).

*Repetitions.* 12a: 1 run with the 5000 ms hold and three pictures. 12b: 5 trials, each with a different pair of colours (blue to yellow, yellow to green, green to blue, blue to green, green to yellow; `inferred`: the cache state at the draw differs from trial to trial, because lines can be evicted at any time, so a single run would not show whether the outcome is stable), 2000 ms hold each (`inferred`: shorter than `TEST_HOLD_MS` because only one picture per trial is taken, but longer than the camera's settling), one picture each, plus three pictures of trial 1.

*Expected console lines:*

```
SCENE 12 cache-flushed: <common>, flush calls <k> (expected <k>), flush base <x> len <u> (expected len <u>), line aligned yes, region cacheable <0|1|unknown>: ok
SCENE 12 cache-unflushed: <common>, trials 5, flush calls 0 (expected 0), region cacheable <0|1|unknown>: recorded
```

`cacheable` is what the firmware reads from its own MPU configuration (§10); `unknown` is allowed until that code exists and is reported as such. `<common>` of 12b shows `status 0 (expected 0)`, `+1 (expected +1)` commits per trial, presented yes. The counts say nothing about caches (design); they are there to show the scene ran.

*Pass rule.*

- **12a PASS** when: `status 0`, one commit per present, `latched == commits`, presented within 1000 ms, the flush was called once per fill with `base` equal to the buffer's base and `len` equal to `height * stride`, both aligned to the cache line size the firmware reports (`inferred`: the line size is read from the core; not read here), and the three photographs `VERDICT: PASS` (flat colour, the exact colour of the new frame). **FAIL** otherwise.
- **12b is an observation, not a test of the firmware.** It is **PASS** when the trials ran, each trial's counts are consistent, and each picture was judged with the same EXPECT as 12a's new colour and classified `same` (full new colour) or `differs` (a mixture of old and new, a band or a pattern; `camera-check.py` fails a flat-colour test when old and new mix and does not describe the pattern). The classification of all five trials and the region's `cacheable` value go into the report side by side. **FAIL** only if a count rule of the common line is broken. **INCONCLUSIVE** if `differs` is seen and `cacheable` is `0` or `unknown`, or if the trials disagree with each other (some `same`, some `differs`) and the report cannot state a rule. These are findings to investigate, not results to hide.

*Photograph.* 12a paints the new application colour (yellow) over B0 (blue, red rectangle on the left), so EXPECT is a yellow application plane with the rectangle still on the left. 12b: the same EXPECT for the colour of that trial's frame.

## 9. Verdict, restore and evidence

*Overall.* **M3-03 board part PASS** when T9, T10, T11 and T12 are PASS, and the eight scenes of the earlier plan passed. It is **FAIL** if any test is FAIL, **INCONCLUSIVE** if none is FAIL and any is INCONCLUSIVE. The report gives one line per test with the evidence reference, and the lines of "what was not shown": the A53 as producer, burst-resolution camera frames if absent, `CE_EVENT_LATCH_TIMEOUT` on hardware, and the race rate below the bound of §4.1.

*What the report must hold for M3-03,* in addition to `docs/m3-am62p-test-plan.md` §8: the measured period of the `SCENE 10 flip-sweep` line; every `SWEEP 10` and `BURST 11` line; the final `RESULT` line; the photographs (used and discarded) with EXPECT, check output and the 12b classification; the trace buffer unedited with the read times; the count of dropped trace lines; and the open-issues text for M3-03 that follows from the verdicts. The report holds no board address, user, credential, serial path or serial number.

*Restore.* Unchanged from `docs/m3-am62p-test-plan.md` §7: every session ends with the remote processor stopped (stop up to 5000 ms), what was stopped or unbound restored in reverse order, the board rebooted into its Torizon boot chain, and Torizon confirmed up over ssh. A second image of the board test needs a reboot (`docs/am62p-r5f-remoteproc-source.md` §2). This plan adds nothing to it.

*Run time (inferred, not measured).* With `T` = 16.7 ms and a trial settle of four frames (67 ms): T9 about 21 s (three photographed holds of 5 s, six of 1 s), T10 about 19 s plus a 5 s end hold, T11 about 21 s of trials plus two 5 s holds, T12 about 15 s. About 100 s in all, so the 300 s watchdog of §3.2 is three times the estimate. The estimate is replaced by the report's value once there is one.

## 10. What the board firmware in tests/board/am62p_r5f must add later

Nothing here exists, and this plan does not change the firmware. For whoever writes scenes 9 to 12 (the host check first, then the firmware, as the design orders):

1. **A `scenes_m3_03.c`** (or the same file) with the four tests, in the host-compilable style of `scenes.h`: only `struct scenes_env` as the world. Needed additions to `scenes_env`: a microsecond clock with its tick (`now_ticks`, `tick_ns`), a busy-wait, a read of `backend.vsyncs` with the vsync wake (`wait_wake` exists), and a call that returns the instant of the last vsync.
2. **Phase placement** (§3.1): `wait_phase(permille)`, counting `late`, refusing offsets of less than two ticks.
3. **Measurement of `T`** at the start of T9, printed in the `SCENE 10 flip-sweep: period <n> us` line (the draft has no `T_us` or `tick_ns` token).
4. **Latch timeout wiring:** `ce_set_latch_timeout(200 ms)` and `ce_advance_time` from the timer, and the counter `latch_timeouts`.
5. **The console lines of §3.3 to §8**, the final `RESULT` line (the `STEP` limit, the trace budget counter and a `RESULT M3-03` line are not in the draft). All lines use `%s %d %u %x` only.
6. **Colours:** a marker colour for the half-drawn buffer (magenta) and a third application colour (yellow), as `SCENES_*` constants next to the existing four.
7. **A record of flush calls** in the host fake (`host/fake_panel.c`): every call's base and length, compared with what each scene drew (design, scene 12); and the same check in the firmware for the line size alignment.
8. **The region's MPU attribute** printed as `cacheable <0|1|unknown>`: read from the Zephyr configuration or the core's registers (not read yet; design scene 12).
9. **Host checks first**, none of them duplicated here: the offset sweep, the three stop points, the burst of N at and across a frame start, and flush recording, on `board_scenes_behind_a_fake_panel` in `backends/twoplane/tests/twoplane.rs`. The host simulation of M3-03 now on main (`backends/twoplane/tests/m3_03_host.rs` and the `*_min.rs` tests; coverage and gaps in `m3-03-host-coverage.md`, scene 12 has no host test; they are not board results) covers the same ground; these plan numbers are the parameters (14 offsets, 20 trials; the burst rows of §4.3; 3 repetitions of T9) so the host and the board run the same trials.
10. **Scripts:** `scripts/am62p-scenes.py` needs the scenes 9 to 12 (names `producer-stop-a/b/c`, `flip-during-commit`, `burst`, `cache-flushed`, `cache-unflushed`; EXPECT from B0 and the third colour), a `summary` that reads `SCENE`, `SWEEP`, `BURST` and `RESULT`, and accepts a name with a dash and a letter. `scripts/check-m3-report.sh` may need an M3-03 section check once the report has one. Until then the EXPECT files are written by hand from §5 to §8 and kept in the evidence directory.
11. **A second producer thread** with its mutex (design, "what concurrent can mean") and the A53 producer are not in this plan; they are listed in §11.

If the final `scenes.c` changes a name or a count of the eight scenes, the file wins and this plan follows.

## 11. What this plan does not cover

| Item | Status |
| --- | --- |
| A real A53 producer, the link to it, and the safety layer's behaviour when that producer dies | Not covered. M3-05 and the remaining part of M3-03. |
| A second producer thread in the R5F firmware, with its mutex | Not covered; §2 gives the reason. |
| Hardware atomicity of the GO bit against a frame start in the middle of one commit | Covered only as far as the end state and, if the camera can, a burst scan (§6). The firmware cannot see what the DSS scanned. |
| A race rarer than the bound of §4.1 (about 10% to 15% at 95% confidence for 20 to 30 trials) | Not covered. Zero violations is not "never". |
| `CE_EVENT_LATCH_TIMEOUT` on real hardware | Not covered (no way to withhold the GO bit); host-only. |
| Cache coherence between the R5F and the DSS as a property of the hardware | Not claimed; 12b is an observation (§8). |
| Throughput, latency to light, CPU and memory | Not covered. |
| Safety claims | None. The "safety plane" is a layer role of the test (SoW §7). |

## 12. Order of work

1. Host checks for T9 to T12 (the item that simulates M3-03, plus the flush recording), run in `cargo test --workspace`.
2. Firmware additions of §10 on top of the merged eight scenes; host build of `host/fake_panel.c` with the same code; the C compile check for the R5F.
3. Image build on a node with the board environment.
4. Board session after the eight scenes of `docs/m3-am62p-test-plan.md`: record, run, photograph, judge, report, restore, confirm Torizon.
5. Update the M3-03 text of `docs/open-issues.md` and `docs/sow-traceability.md` by the report's verdicts, and no more.

## 13. Pass criteria against the candidate parameters (2026-12-12)

Status: **candidates, not chosen, not measured on the board (inferred).** The source of the figures is [`m3-03-param-candidates-2026-12-12.md`](m3-03-param-candidates-2026-12-12.md); the constants live in `tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c` and are unchanged by this section (read from source). §3 to §12 above are the plan as written on 2026-12-03; where the draft's lines differ from §5 to §8, the draft wins (§3.3 says so for `HIST` and `STEP`), and this section lists the draft's lines.

### 13.1 The three measured quantities and what each sets

| Quantity | Meaning | Value | Tag | Sets |
| --- | --- | --- | --- | --- |
| Frame period `T` | spacing of the GO-bit set edges | 16960 us (58.961 Hz) | observed 2026-12-11 under Torizon with `tidss` as producer; the firmware's own `T` is not measured | `M3_VSYNC_TIMEOUT_MS` (4 `T`, 68), `M3_POLL_MS` (16), `M3_STOP_FRAMES` (61), the coarse offsets (`T / M3_SWEEP_COARSE_STEPS * i`) |
| GO bit right after a commit, and the GO-set duration `G` | whether the GO bit is set at once and for how long | `G` at most 16933 us | observed 2026-12-11 under Torizon with `tidss`; the firmware's GO bit after a commit is not measured | recorded only: the params tool says `G` sizes no parameter |
| Commit-to-latch latency `L` | GO write to GO clear | under 7 us up to 16933 us, never more (upper bound 16933 us) | observed 2026-12-11 under Torizon with `tidss`, which is not synchronised to the frame; the firmware's `L` is not measured | `M3_LATCH_TIMEOUT_MS` (204 = max(200, 12 `T`, 5 (`L` + `T`))), `M3_STOP_C_MS` (1020 = max(1000, 5 latch timeouts)) |
| Latch-to-callback time `D` | latch to the vsync callback the firmware sees | not measured (needs firmware); source-based range 320-620 us, inferred, not measured (`docs/m3-03-latch-callback-source.md`) | not measured | `M3_SWEEP_FINE_WINDOW_US` and `M3_SWEEP_FINE_STEP_US`: they stay at the placeholders 200 us and 10 us until `D` is given to `scripts/am62p-m3-03-params.py`. At the top of the inferred range (620 us) the tool gives step 70 us and window 1260 us (inferred). The firmware's `D` measured on the board replaces the range |

The candidate flag set differs from the placeholders in `M3_VSYNC_TIMEOUT_MS` 68, `M3_POLL_MS` 16, `M3_LATCH_TIMEOUT_MS` 204, `M3_STOP_C_MS` 1020, `M3_STOP_FRAMES` 61 and `M3_SWEEP_REPS` 20, `M3_BURST_REPS` 30 (inferred; read from source: the candidates file). The burst sizes (`M3_BURST_N` 3, `M3_BURST_LONG_N` 64, flip at 1) and `M3_CACHE_LINE_BYTES` 32 are the placeholders kept; the line size is to be read on the board (not measured).

### 13.2 Scene 9 (producer stop)

Constants: `M3_STOP_FRAMES` 61 (from `T`) for 9a and 9b, `M3_STOP_C_MS` 1020 and `M3_LATCH_TIMEOUT_MS` 204 (from `L` and `T`) for 9c (inferred). The scene needs `M3_STOP_C_MS` above the latch timeout (static assert, read from source).

Expected lines, from the draft (read from source); the figures after `+` are the draft's expectations, not results:

```
SCENE 9 producer-stop-a: stopped for <n> vsyncs, commits <c> latched <l> (+0, expected +0), events 0 (expected 0), buffer <id> state <WRITABLE> (expected <WRITABLE>): ok
HOLD 9 producer-stop-a: expect app <colour>, safety rect <side>; the magenta half-drawn frame must not appear
HOLD 9 producer-stop-a-restart: expect app <colour>, safety rect <side>
SCENE 9 producer-stop-b: stopped for <n> vsyncs, ..., (expected READY): ok
HOLD 9 producer-stop-b: expect app <colour>, safety rect <side>; the yellow frame must not appear
SCENE 9 producer-stop-c: stopped for <n> vsyncs, ... (expected SCANNING): ok
HOLD 9 producer-stop-c: ...
HOLD 9 producer-stop-c-restart: ...
```

The colour names in the `HOLD` lines come from the firmware's colour table; the line is what `scripts/am62p-scenes.py` reads, and the colour in it is the EXPECT, judged only together with the console and register log. `n` must be at least the frames the stop spans, `61` under the candidates (`T` observed, firmware `T` not measured). `latch_timeouts 0` and `events 0` are required (§5). The old `3 repetitions at 3 phases` of §5 is not in the draft: it runs one stop per sub-test (read from source); the plan's repetition rule stays the intent (inferred).

Board figures: vsync count during the stop, the 9c latch behaviour: not measured.

### 13.3 Scene 10 (flip sweep)

Constants: `T` sets the coarse offsets (8 of them, `T / 8 * i`); `L` and `D` set the fine window (`period - window` to `period + window - step`, `2 * window / step` offsets); `M3_SWEEP_REPS` 20. With the placeholders 200 us and 10 us the sweep has 8 + 40 = 48 offsets, 960 trials, about 65 s at four frames per trial (inferred; the candidates file). `L` observed to be bounded by one frame says the latch can fall anywhere in the frame for a producer not synchronised to it; it does not place the latch relative to the callback, so the window is not moved until `D` is measured (inferred). Not measured: the offset at which the latch falls, `D`, the firmware's `T`.

Expected lines (read from source):

```
SWEEP 10 offset <us> us: before <b> mid-write <m> dropped <d> busy retries <r>: ok      (48 lines)
SCENE 10 flip-sweep: period <us> us, offsets 48 x 20, before <b> mid-write <m> dropped <d>, busy retries <r>, commits <c> latched <l>, failed runs 0: ok
HOLD 10 flip-sweep: expect app <colour>, safety rect <side>
```

Pass: `failed runs 0`, `commits == latched`, no `FAIL` line, the end-state photograph passes together with the console. `period` must be near 16960 us if the firmware's mode equals Linux's; a different value is a finding, not a failure (inferred). Which of `before`, `mid-write`, `dropped` occur is a result (§6); a sweep with `dropped 0` or `before 0` is INCONCLUSIVE by §6 rule 3.

### 13.4 Scene 11 (burst)

Constants: `M3_BURST_N` 3, `M3_BURST_FLIP_AT` 1, `M3_BURST_REPS` 30 and `M3_BURST_LONG_N` 64 are placeholders kept by the candidates; none follows from `T`, `L` or `D` (inferred). Whether a burst crosses a frame start depends on the duration of `ce_present` on the R5F: not measured. The class (within or split) is counted by the firmware from the vsyncs, not set by a constant.

Expected lines (read from source):

```
BURST 11 rep <r>: presents 3, crossed a frame start <yes|no>, dropped <d> presented <p>, released <n> (expected <n>), commits +<c> (expected +<c>), busy retries <b>: ok   (30 lines)
SCENE 11 burst: 30 bursts of 3, <x> crossed a frame start: ok
HOLD 11 burst: expect app <colour>, safety rect <side>; the other application colour must not stay on
SCENE 11 burst-long: presents 64, accepted <a>, busy <b>, queue full <q>, other 0 (expected 0), commits <c> latched <l>: ok
HOLD 11 burst-long: ...
```

`released 4 (expected 3)` seen in a link-probe run is under review in another item and is not judged here. Pass: no `FAIL`, `other 0`, `commits == latched` after settle. `queue full` for 64 presents is recorded, not required (design). Not measured: the burst classes, the event-queue behaviour.

### 13.5 Scene 12 (cache)

Constants: `M3_CACHE_LINE_BYTES` 32 is the placeholder (Cortex-R5 line, to be read on the board); no measured quantity sets it, and none of `T`, `L`, `D` does (inferred). The scene has no timing constants beyond the hold.

Expected lines (read from source):

```
FLUSH 12 cache-flush: <bytes> bytes, start aligned yes, length aligned yes (line 32 bytes), returned 0: ok
SCENE 12 cache-flush: ...: ok
HOLD 12 cache-flush: expect app <colour>, safety rect <side>
SCENE 12 cache-no-flush: ...
HOLD 12 cache-no-flush: expect app white, ...; photograph decides: all white = no difference from 12a; the old colour or bands of it = the buffer is cached and the clean is needed
FLUSH 12 cache-no-flush: cleaned after the photograph, returned 0
```

On the host the draft prints `SCENE 12 skipped (host): cache-no-flush: ...` instead; that line is host only. 12b is an observation (§8): the verdict is the photograph together with the console, never the photograph alone. Not measured: whether the region is cached, and the result of 12b.

### 13.6 The final line

```
RESULT PASS (scenes 9-12, flush errors <n>, vsyncs <n>)
```

or `RESULT FAIL (<n> checks failed, flush errors <n>, vsyncs <n>)` or `RESULT FAIL (setup)` (read from source). The host reference prints `RESULT PASS (scenes 9-12, 12b skipped on the host, flush errors 0, vsyncs 277)` (observed 2026-12-11, host, not a board result). On the board no `RESULT` line exists yet: not measured.

### 13.7 What this section does not show

- Nothing here ran on the MCU R5F. Every value is a candidate (inferred) or a quotation of the draft's source (read from source).
- `D`, the firmware's `T`, `L`, GO bit after a commit, burst classes and cache behaviour: not measured.
- `docs/m3-03-session-procedure.md` and the other documents remain as they are.
