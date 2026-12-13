# M3-03 test plan: safety flip and producer failure on the AM62P R5F and DSS

Status, 2026-12-03: **the plan is written and the draft exists, but nothing has run on a board.** The host-checked firmware draft `tests/board/am62p_r5f_m3_03/`, `scripts/am62p-r5f-run.sh` and the host simulations of the safety flip and producer failure on two-plane are on `main` (status rows, §0); the gaps of the simulations, scene 12 among them, are listed in [`m3-03-host-coverage.md`](m3-03-host-coverage.md). Scenes 9 to 12 have not run on the board and `scripts/am62p-scenes.py` does not yet know them. No board, camera or panel was used for this document, and it makes no hardware claim. Every number below is a parameter the firmware and the board session will use, not a result: where it comes from a file the row says `read from source`, otherwise `inferred`. No value is `measured`: the report of the board run (`docs/m3-am62p-report.md`) is the only place where one can become that.

Update 2026-12-12: §13.1 states which measured quantity sets each constant, against the candidate parameters of [`m3-03-param-candidates-2026-12-12.md`](m3-03-param-candidates-2026-12-12.md). Those candidates are inferred from Torizon figures ([`m3-03-am62p-report-2026-12-11.md`](m3-03-am62p-report-2026-12-11.md)); the firmware has not run on the board, so every firmware quantity there is `not measured`. §5 to §8 were rewritten on 2026-12-12 to the draft's real lines; §13 now only holds the candidate parameters. The other sections keep the placeholder values they were written with.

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

1. `SCENE <n> <name>: ... : ok|FAIL`, **one per part**, in the family of the existing line, so `scripts/am62p-scenes.py summary` can read it (once extended, §10). The parts are named `producer-stop-start`, `producer-stop-a`, `producer-stop-a-restart`, `producer-stop-b`, `producer-stop-c`, `producer-stop-c-restart` (scene 9), `flip-sweep` (10), `burst` and `burst-long` (11), `cache-flush` and `cache-no-flush` (12), as the draft prints them (§5 to §8).
2. The draft prints per-trial detail as `SWEEP 10 offset <us> us rep <r>: ...` (one per trial) and `SWEEP 10 offset <us> us: before ... mid-write ... dropped ...` (one per offset), `BURST 11 rep <r>: ...`, `HOLD <n> <name>: ...`, `FLUSH 12 <name>: ...`, `DRAW <n>: ...`, `PANEL <n> <name>: ...` (host program) and `SETUP: ...`. Earlier versions of this plan used `STEP` and `HIST` lines; the draft does not print them and §5 to §8 now show the draft's lines. The trace budget limit on such lines is **not implemented** in the draft (it prints every trial).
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

*Status of this section.* Rewritten on 2026-12-12 to the draft's real output (`tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c`, `scene9`, read from source; the lines below were also read from a host run of `scripts/check-am62p-m3-03-c.sh`, observed 2026-12-12, host, fake panel, not a board result). Earlier versions of this section described three repetitions per sub-test at three phases, a `<common>` block with `vsyncs +<V> (min <M>)`, and a magenta/yellow restart. The draft does none of that. Nothing here ran on the board; every board quantity is `not measured`.

*Scenario (read from source).* Scene 9 runs **one stop per sub-test**, in this order, from B0 (safety rectangle left, application blue on `APP_1`):

- **start**: `producer-stop-start` presents `{A, APP_1}`: two commits (the buffer and the plane's enable), nothing released.
- **9a**: `ce_begin_write(APP_2)`, its first half painted magenta (`M3_APP_MAGENTA`), then `ce_present` of the half-drawn buffer, which must be refused before the driver is touched; then the producer is stopped for `M3_STOP_FRAMES` vsyncs, with `ce_poll_event` only. Restart: the write is completed in green, `ce_finish_write`, one present.
- **9b**: `APP_1` drawn yellow and finished, never presented; stopped for `M3_STOP_FRAMES` vsyncs.
- **9c**: `ce_set_latch_timeout(M3_LATCH_TIMEOUT_MS)`, `APP_1` presented and latched, then nothing for `M3_STOP_C_MS` ms (a static assert keeps this above the latch timeout). Restart: safety rectangle flipped to the right and `APP_2` drawn blue, one present with two commits.

The draft has no repetitions, no phase placement and no `<common>`/`vsyncs +<V> (min <M>)` fields. The placeholder constants are `M3_STOP_FRAMES` 10, `M3_LATCH_TIMEOUT_MS` 200 and `M3_STOP_C_MS` 1000; the candidates of §13 are 61, 204 and 1020 (inferred).

*Expected console lines*, in order (read from source; the numbers are the draft's expectations on the host with the placeholder constants, not board results):

```
SCENE 9 producer-stop-start: status 0 (expected 0), commits 2 latched 2 (+2, expected +2), presented yes, released 0 (expected 0), busy retries 0: ok
SCENE 9 producer-stop-a: status -33 (expected -33), commits 2 (+0, expected +0): ok
SCENE 9 producer-stop-a: stopped for 10 vsyncs, commits 2 latched 2 (+0, expected +0), events 0 (expected 0), buffer 2 state 0 (expected 0): ok
HOLD 9 producer-stop-a: expect app blue, safety rect left; the magenta half-drawn frame must not appear
SCENE 9 producer-stop-a-restart: status 0 (expected 0), commits 3 latched 3 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
HOLD 9 producer-stop-a-restart: expect app green, safety rect left
SCENE 9 producer-stop-b: stopped for 10 vsyncs, commits 3 latched 3 (+0, expected +0), events 0 (expected 0), buffer 1 state 1 (expected 1): ok
HOLD 9 producer-stop-b: expect app green, safety rect left; the yellow frame must not appear
SCENE 9 producer-stop-c: status 0 (expected 0), commits 4 latched 4 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
SCENE 9 producer-stop-c: stopped for 63 vsyncs, commits 4 latched 4 (+0, expected +0), events 0 (expected 0), buffer 1 state 3 (expected 3): ok
HOLD 9 producer-stop-c: expect app yellow, safety rect left
SCENE 9 producer-stop-c-restart: status 0 (expected 0), commits 6 latched 6 (+2, expected +2), presented yes, released 2 (expected 2), busy retries 0: ok
HOLD 9 producer-stop-c-restart: expect app blue, safety rect right
```

`status -33` is `CE_ERR_BUFFER_NOT_READY` (read from source: `composition_engine.h`); buffer states are the engine's `ce_buffer_state` values (0 writable, 1 ready, 3 scanning). `PANEL` lines in the host run come from the fake panel and do not exist on the board. The `63 vsyncs` of 9c is the host's count for `M3_STOP_C_MS` ms and depends on the host's clock; on the board it is a figure to record, not a criterion (the draft does not judge it).

*Pass rule (what the draft judges, read from source).* A line ends `ok` or `FAIL`; the scene passes when every line is `ok`, every `HOLD` was printed and the commit count did not change while it was held (otherwise `SCENE 9 <name>: commits changed while held: <a> -> <b>: FAIL`).

1. 9a refusal: `status -33` and no commit.
2. Each stop line: every vsync wait succeeded (`wait_vsync` within `M3_VSYNC_TIMEOUT_MS`), `commits` unchanged during the stop, `latched == commits`, no event at all (`events 0`, in particular no latch timeout) and the watched buffer in the expected state (9a writable, 9b ready, 9c scanning). The stop line does **not** compare the printed vsync count with a minimum; the count is there to be read.
3. Each restart and the `start` and 9c-present steps: `status 0`, the stated commits, `latched == commits`, exactly one `PRESENTED` and no `DROPPED`, the stated number of releases, both buffers of the frame `SCANNING`, and no event of another kind. 9a restart expects +1 and one release; 9c restart expects +2 and two releases.
4. A `SCENE 9 ... stray events before the step: FAIL` line means events were left over from an earlier step.

Any `FAIL` line is FAIL of T9; a missing line is FAIL of that sub-test and the ones after it. T9 has no INCONCLUSIVE outcome in the draft. 9c's `CE_EVENT_LATCH_TIMEOUT` is **not** tested on the board (the design says there is no way to withhold the GO bit); a latched frame must raise no event, which is what the 9c stop line shows. The report says so.

*Photograph.* One state per `HOLD` line (read from source): the line names the application colour and the rectangle side, so the EXPECT is that line's. Five states: 9a (blue, left; magenta absent), 9a-restart (green, left), 9b (green, left; yellow absent), 9c (yellow, left), 9c-restart (blue, right). The `start` frame is not held. The hold is `env->hold_ms` (the existing 5000 ms; `inferred`: three pictures fit). `scripts/camera-check.py` judges them with the EXPECT from `scripts/am62p-scenes.py`, always together with the console and register log, never alone. A photograph showing magenta in 9a, or yellow in 9b, is FAIL. The colours in a `HOLD` line are what the host run printed; on the board the line is what decides, since it is printed from the firmware's own state.

## 6. T10: safety flip during an in-flight application commit

*Status of this section.* Rewritten on 2026-12-12 to the draft's real output (`scene10`, `sweep_run`, read from source; host run observed 2026-12-12). The draft prints no `HIST` line and no `STEP` line, no per-offset `reps`/`late`/`skipped` fields, and its second present does not change the application colour. Nothing here ran on the board.

*Scenario (read from source).* Per trial, from the state the previous trial left (the first trial from the end of scene 9: rectangle right, application blue): present 1 is `{S, X}`, the application buffer only (the other application buffer, `X`); then at `offset_us` after the vsync, present 2 is `{S', X}`, the safety flip only. The state alternates, so the buffers swap roles each trial. A refusal with `CE_ERR_BACKEND_BUSY` is retried after a poll, at most `M3_BUSY_RETRIES_MAX` (8) times per trial; the retries are counted. The offsets are measured from the vsync the trial waited for, minus the time present 1 took; an offset shorter than that time is not delayed (the second present follows at once).

*Offsets and repetitions (read from source).* The firmware measures the frame period over `M3_PERIOD_FRAMES` (8) vsyncs and prints it in the `SCENE 10` line. The offsets are `M3_SWEEP_COARSE_STEPS` (8) coarse offsets `period / 8 * i` and `2 * M3_SWEEP_FINE_WINDOW_US / M3_SWEEP_FINE_STEP_US` fine offsets from `period - window` in steps of the step, so with the placeholders (200 us, 10 us) 8 + 40 = 48 offsets; each runs `M3_SWEEP_REPS` times (placeholder 1; candidates 20). The 14 offsets and 20 trials of §4.2 are the plan's intent and are **not** what the draft prints; the draft's spacing replaces §4.2's list for the board session. The fine window and step are sized from `D` (§13.1; `D` is not measured, the inferred range 320 to 620 us is a source reading).

*Per-trial judgement (read from source).* A trial is ok when both presents return `CE_OK`, each adds exactly one commit, `latched == commits` after the second ends, the first submission ends once (`PRESENTED` or `DROPPED`), the second ends `PRESENTED` and never `DROPPED`, no event of another kind, exactly two releases (one of each replaced buffer), the safety buffer released only after the second's `PRESENTED`, and the final buffers `SCANNING`, the replaced ones `READY`. A failing trial prints `SWEEP 10 offset <us> us rep <r>: status <a>/<b>, commits +<x>/+<y>, first presented <p> dropped <d>, second presented <p> dropped <d>, released <n> (expected 2), commits <c> latched <l>: FAIL`.

*Outcome classes (read from source).* Counted per trial: `dropped` (the first submission was dropped), `before` (the first was latched before the second was called: `latched_count` had reached the first's commits), `mid-write` (otherwise: the first was presented but not yet latched when the second began). Which class occurs is a **result**; the draft requires none of them.

*Expected console lines* (read from source; the figures are the host's, with period 16000 us and the placeholder constants):

```
SWEEP 10 offset 0 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
...                                                     (one line per offset, 48 with the placeholders)
SWEEP 10 offset 15940 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15950 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 16000 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SCENE 10 flip-sweep: period 16000 us, offsets 48 x 1, before 20 mid-write 5 dropped 23, busy retries 0, commits 102 latched 102, failed runs 0: ok
HOLD 10 flip-sweep: expect app blue, safety rect right
```

The host class boundaries (dropped below 15950 us, mid-write 15950 to 15990 us, before from 16000 us) are the fake panel's latch model, not a board property. If the clock cannot give a usable period the line is `SCENE 10 flip-sweep: no usable frame period (vsyncs <seen|missing>, <n> us): FAIL`. (not measured on a board)

*Pass rule (what the draft judges, read from source).* **PASS** when `failed runs 0` (every `SWEEP` line `ok`), `commits == latched` in the `SCENE 10` line and the hold's commit count did not change. **FAIL** otherwise. The draft has no INCONCLUSIVE value and does not require a `dropped` or `before` count. As a plan rule (`inferred`, the report's, not the firmware's): a sweep with `before 0` or `dropped 0` in total did not reach the case it exists for and is reported INCONCLUSIVE, with the `SWEEP` lines. A non-zero `mid-write` is **recorded** with its offsets and is not a failure (the engine's contract is about the reported latch).

*Photograph.* The held end state (host: blue, rectangle right; the `HOLD` line decides), three pictures, EXPECT from `scripts/am62p-scenes.py`. The end state is one of the two defined states; the application colour with the rectangle on the wrong side is FAIL. Mixed-state burst scan: only if the camera probe has shown that the camera resolves single panel frames (not known today); without it the report says: "the end state was judged; intermediate states were not."

## 7. T11: back-to-back commits within one frame

*Status of this section.* Rewritten on 2026-12-12 to the draft's real output (`burst`, `burst_long`, `scene11`, read from source; host run observed 2026-12-12). The draft has no `HIST 11` line, no burst-size table, no start phases and no split-burst rows: it runs `M3_BURST_REPS` bursts of one size `M3_BURST_N`, then one long burst. Nothing here ran on the board.

*Scenario (read from source).* `scene11` draws the application buffer not on the panel in a colour the panel does not show, then runs `M3_BURST_REPS` bursts. A burst waits for a vsync, then makes `M3_BURST_N` presents with no wait between them: the safety buffer flips after frame `M3_BURST_FLIP_AT`, and the application buffer alternates. The firmware compares the vsync count before and after: `crossed a frame start yes` or `no`; the class is counted, not chosen. Placeholders: `M3_BURST_N` 3, `M3_BURST_FLIP_AT` 1, `M3_BURST_REPS` 4 (candidates 30), `M3_BURST_LONG_N` 64. The long burst makes `M3_BURST_LONG_N` presents, polling only when refused and every 16 presents, counting `CE_ERR_BACKEND_BUSY` and `CE_ERR_EVENT_QUEUE_FULL` without retry. Burst sizes 2 and 8, start phases and the split rows of §4.3 are the plan's intent and are not in the draft.

*Expected console lines* (read from source; the figures are the host's):

```
BURST 11 rep 0: presents 3, crossed a frame start no, dropped 2 presented 1, released 3 (expected 3), commits +4 (expected +4), busy retries 0: ok
...                                                     (one line per repetition, 4 with the placeholders)
SCENE 11 burst: 4 bursts of 3, 0 crossed a frame start: ok
HOLD 11 burst: expect app blue, safety rect right; the other application colour must not stay on
SCENE 11 burst-long: presents 64, accepted 64, busy 0, queue full 0, other 0 (expected 0), commits 203 latched 203: ok
HOLD 11 burst-long: expect app blue, safety rect left
```

When a burst crossed a frame start, `released <n> (expected <n>)` prints the observed value twice (that count is not judged).

*Pass rule (what the draft judges, read from source).*

1. Every burst: all presents accepted, the last submission `PRESENTED`, every submission ended exactly once (`PRESENTED` or `DROPPED`), `commits == latched` after settle, the commit rise equal to the writes the frames imply, the last frame's buffers `SCANNING`, no event of another kind.
2. A burst that did **not** cross a frame start also needs: exactly `M3_BURST_N - 1` `DROPPED`, exactly one `PRESENTED`, and every release equal to the count the frame sequence owes, buffer by buffer. A burst that crossed a frame start is judged by rule 1 only, which is why the `SCENE 11 burst` line counts how many crossed.
3. Long burst: `other 0` (every status one the caller can act on), at least one presented, the last accepted `PRESENTED`, `commits == latched`. `busy` and `queue full` are **recorded, not required**.

Any `FAIL` line is FAIL of T11. The draft has no INCONCLUSIVE value. As a plan rule (`inferred`, the report's): if every burst crossed a frame start, or none did on a board run whose purpose was the split case, the report says which class did not run; the row-count rule of §4.3 (20 bursts per class) is not enforced by the firmware. A link-probe run printed `released 4 (expected 3)` in a burst line; that is under review in another item and is not judged here.

*Photograph.* Two held end states (read from source): `HOLD 11 burst` (host: blue, rectangle right; the other application colour must not stay on) and `HOLD 11 burst-long` (host: blue, rectangle left). EXPECT from `scripts/am62p-scenes.py`; the `HOLD` line decides the colour. A photograph showing the stale application colour is FAIL (the panel stayed on a dropped frame). Intermediate frames during the burst are not photographed: "only the held end states were judged."

## 8. T12: cache maintenance for buffers the DSS reads

*Status of this section.* Rewritten on 2026-12-12 to the draft's real output (`scene12`, read from source; host run observed 2026-12-12). The draft has one flushed run and one unflushed run, not five trials of 12b; the line names are `cache-flush` and `cache-no-flush`, not `cache-flushed` and `cache-unflushed`; and it prints no `cacheable` field and no flush-base field. Nothing here ran on the board.

*Scenario (read from source).* **12a `cache-flush`**: draw the application buffer not on the panel in blue or green (the one the panel does not show), clean the data cache for it (`env->flush`, recorded as `last_flush_rc`), present. **12b `cache-no-flush`** (board only): draw a **white** frame (`M3_APP_WHITE`) into the next application buffer **without** the cache clean, present, and hold; after the photograph the firmware cleans the buffer so the panel is left clean. On the host (`env->host_fake`) 12b is not run, because the fake panel reads the buffers directly. 12c is not in this plan (M3-05's).

*Expected console lines* (read from source; host figures):

```
FLUSH 12 cache-flush: 9216 bytes, start aligned yes, length aligned yes (line 32 bytes), returned 0: ok
SCENE 12 cache-flush: status 0 (expected 0), commits 204 latched 204 (+1, expected +1), presented yes, released 1 (expected 1), busy retries 0: ok
HOLD 12 cache-flush: expect app green, safety rect left
```

then, on the host only:

```
SCENE 12 skipped (host): cache-no-flush: the fake panel reads the buffers directly, so a missing cache clean cannot show
```

and on the board instead (the line formats are read from source; none of these ran):

```
SCENE 12 cache-no-flush: status 0 (expected 0), commits <c> latched <l> (+1, expected +1), presented yes, released 1 (expected 1), busy retries <b>: ok
HOLD 12 cache-no-flush: expect app white, safety rect <side>; photograph decides: all white = no difference from 12a; the old colour or bands of it = the buffer is cached and the clean is needed
FLUSH 12 cache-no-flush: cleaned after the photograph, returned <rc>
```

`bytes` is `height * stride` of the panel the firmware set up (9216 on the 96x48 host panel); `line 32 bytes` is `M3_CACHE_LINE_BYTES`, a placeholder read from no register (not measured). The firmware does not print the buffer's base, and it does not print whether the region is cacheable; the report takes the region's attribute from the image's configuration separately, or says `unknown`.

*Pass rule (what the draft judges, read from source).*

- **12a** is ok when the cache clean returned 0, the buffer's start and length are multiples of the line size, and the present step passes (`status 0`, `+1` commit, `latched == commits`, `presented yes`, one release, `SCANNING`). A `FAIL` on either line is FAIL of T12; a non-zero `flush errors` shows in the `RESULT` line.
- **12b is an observation, not a test of the firmware.** Its `SCENE` line passing means only that the scene ran with consistent counts (the counts say nothing about caches, design). The result is the photograph judged together with the console: all white means no visible difference from 12a; the old colour or bands of it means the buffer is cached and the clean is needed. The plan's classification (`same` or `differs`, reported side by side with the region's cacheable value; INCONCLUSIVE when `differs` is seen and the attribute is `0` or unknown) is the report's, not the firmware's (`inferred`). One run only: whether the outcome is stable across runs is not shown.

*Photograph.* 12a: the `HOLD` line's colour (host: green, rectangle left), three pictures. 12b: white application plane; EXPECT from `scripts/am62p-scenes.py`; three pictures, and `camera-check.py` fails a flat-colour test when old and new mix without describing the pattern.

## 9. Verdict, restore and evidence

*Overall.* **M3-03 board part PASS** when T9, T10, T11 and T12 are PASS, and the eight scenes of the earlier plan passed. It is **FAIL** if any test is FAIL, **INCONCLUSIVE** if none is FAIL and any is INCONCLUSIVE. The report gives one line per test with the evidence reference, and the lines of "what was not shown": the A53 as producer, burst-resolution camera frames if absent, `CE_EVENT_LATCH_TIMEOUT` on hardware, and the race rate below the bound of §4.1.

*What the report must hold for M3-03,* in addition to `docs/m3-am62p-test-plan.md` §8: the measured period of the `SCENE 10 flip-sweep` line; every `SWEEP 10` and `BURST 11` line; the final `RESULT` line; the photographs (used and discarded) with EXPECT, check output and the 12b classification; the trace buffer unedited with the read times; the count of dropped trace lines; and the open-issues text for M3-03 that follows from the verdicts. The report holds no board address, user, credential, serial path or serial number.

*Restore.* Unchanged from `docs/m3-am62p-test-plan.md` §7: every session ends with the remote processor stopped (stop up to 5000 ms), what was stopped or unbound restored in reverse order, the board rebooted into its Torizon boot chain, and Torizon confirmed up over ssh. A second image of the board test needs a reboot (`docs/am62p-r5f-remoteproc-source.md` §2). This plan adds nothing to it. (5000 ms is a plan value, not measured)

*Run time (inferred, not measured).* With `T` = 16.7 ms and a trial settle of four frames (67 ms): T9 about 21 s (three photographed holds of 5 s, six of 1 s), T10 about 19 s plus a 5 s end hold, T11 about 21 s of trials plus two 5 s holds, T12 about 15 s. About 100 s in all, so the 300 s watchdog of §3.2 is three times the estimate. The estimate is replaced by the report's value once there is one.

## 10. What the board firmware in tests/board/am62p_r5f must add later

Nothing here exists, and this plan does not change the firmware. For whoever writes scenes 9 to 12 (the host check first, then the firmware, as the design orders):

1. **A `scenes_m3_03.c`** (or the same file) with the four tests, in the host-compilable style of `scenes.h`: only `struct scenes_env` as the world. Needed additions to `scenes_env`: a microsecond clock with its tick (`now_ticks`, `tick_ns`), a busy-wait, a read of `backend.vsyncs` with the vsync wake (`wait_wake` exists), and a call that returns the instant of the last vsync.
2. **Phase placement** (§3.1): `wait_phase(permille)`, counting `late`, refusing offsets of less than two ticks.
3. **Measurement of `T`** at the start of T9, printed in the `SCENE 10 flip-sweep: period <n> us` line (the draft has no `T_us` or `tick_ns` token).
4. **Latch timeout wiring:** `ce_set_latch_timeout(200 ms)` and `ce_advance_time` from the timer, and the counter `latch_timeouts`. (200 ms is a plan value, not measured)
5. **The console lines of §3.3 to §8**, the final `RESULT` line (the `STEP` limit, the trace budget counter and a `RESULT M3-03` line are not in the draft). All lines use `%s %d %u %x` only.
6. **Colours:** a marker colour for the half-drawn buffer (magenta) and a third application colour (yellow), as `SCENES_*` constants next to the existing four.
7. **A record of flush calls** in the host fake (`host/fake_panel.c`): every call's base and length, compared with what each scene drew (design, scene 12); and the same check in the firmware for the line size alignment.
8. **The region's MPU attribute** printed as `cacheable <0|1|unknown>`: read from the Zephyr configuration or the core's registers (not read yet; design scene 12).
9. **Host checks first**, none of them duplicated here: the offset sweep, the three stop points, the burst of N at and across a frame start, and flush recording, on `board_scenes_behind_a_fake_panel` in `backends/twoplane/tests/twoplane.rs`. The host simulation of M3-03 now on main (`backends/twoplane/tests/m3_03_host.rs` and the `*_min.rs` tests; coverage and gaps in `m3-03-host-coverage.md`, scene 12 has no host test; they are not board results) covers the same ground; these plan numbers are the parameters (14 offsets, 20 trials; the burst rows of §4.3; 3 repetitions of T9) so the host and the board run the same trials.
10. **Scripts:** `scripts/am62p-scenes.py` needs the scenes 9 to 12 (the draft's names: see §3.3; EXPECT from B0 and the third colour), a `summary` that reads `SCENE`, `SWEEP`, `BURST` and `RESULT`, and accepts a name with a dash and a letter. `scripts/check-m3-report.sh` may need an M3-03 section check once the report has one. Until then the EXPECT files are written by hand from §5 to §8 and kept in the evidence directory.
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

### 13.1 The measured quantities and what each sets

| Quantity | Meaning | Value | Tag | Sets |
| --- | --- | --- | --- | --- |
| Frame period `T` | spacing of the GO-bit set edges | 16960 us (58.961 Hz) | observed 2026-12-11 under Torizon with `tidss` as producer; the firmware's own `T` is not measured | `M3_VSYNC_TIMEOUT_MS` (4 `T`, 68), `M3_POLL_MS` (16), `M3_STOP_FRAMES` (61), the coarse offsets (`T / M3_SWEEP_COARSE_STEPS * i`) |
| GO bit right after a commit, and the GO-set duration `G` | whether the GO bit is set at once and for how long | `G` at most 16933 us | observed 2026-12-11 under Torizon with `tidss`; the firmware's GO bit after a commit is not measured | recorded only: the params tool says `G` sizes no parameter |
| Commit-to-latch latency `L` | GO write to GO clear | under 7 us up to 16933 us, never more (upper bound 16933 us) | observed 2026-12-11 under Torizon with `tidss`, which is not synchronised to the frame; the firmware's `L` is not measured | `M3_LATCH_TIMEOUT_MS` (204 = max(200, 12 `T`, 5 (`L` + `T`))), `M3_STOP_C_MS` (1020 = max(1000, 5 latch timeouts)) |
| Latch-to-callback time `D` | latch to the vsync callback the firmware sees | not measured (needs firmware); source-based range 320-620 us, inferred, not measured (`docs/m3-03-latch-callback-source.md`) | not measured | `M3_SWEEP_FINE_WINDOW_US` and `M3_SWEEP_FINE_STEP_US`: they stay at the placeholders 200 us and 10 us until `D` is given to `scripts/am62p-m3-03-params.py`. At the top of the inferred range (620 us) the tool gives step 70 us and window 1260 us (inferred). The firmware's `D` measured on the board replaces the range |

The candidate flag set differs from the placeholders in `M3_VSYNC_TIMEOUT_MS` 68, `M3_POLL_MS` 16, `M3_LATCH_TIMEOUT_MS` 204, `M3_STOP_C_MS` 1020, `M3_STOP_FRAMES` 61 and `M3_SWEEP_REPS` 20, `M3_BURST_REPS` 30 (inferred; read from source: the candidates file). The burst sizes (`M3_BURST_N` 3, `M3_BURST_LONG_N` 64, flip at 1) and `M3_CACHE_LINE_BYTES` 32 are the placeholders kept; the line size is to be read on the board (not measured).

### 13.2 Note: the sections follow the draft

§5 to §8 now show the draft's real `SCENE`, `SWEEP`, `BURST`, `FLUSH` and `HOLD` lines and the pass rules the firmware applies (read from source and from a host run of `scripts/check-am62p-m3-03-c.sh`, 2026-12-12). Where the plan's earlier intent differs from the draft (repetitions, offsets, burst rows, 12b trials), §5 to §8 say so. The final lines are `RESULT PASS (scenes 9-12, flush errors <n>, vsyncs <n>)`, `RESULT FAIL (<n> checks failed, flush errors <n>, vsyncs <n>)` or `RESULT FAIL (setup)`; on the host a skipped 12b adds `, 12b skipped on the host`. Nothing ran on the MCU R5F: `D`, the firmware's `T`, `L`, the GO bit after a commit, burst classes and cache behaviour are not measured.
