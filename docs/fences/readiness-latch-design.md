# Design: readiness timeout against latch timeout on a held commit (F5 `readiness-latch`)

Plan #482, item `rl-design`, 2026-12-23. **Host-only design note, from source only.** No board was
touched, no code was written and nothing here was run. It is portability evidence only, makes no
milestone claim and never counts toward M1, M2 or M3. Whether `LatchTimeout` should be suspended while
a frame waits on an acquire fence (open question Q4 in [open-questions.md](open-questions.md)) stays
the owner's decision. Nothing below decides it, and no result here is a recommendation for it.

## 0. What this note is for

Q4 records that F4 (`fence-timeout`, `tools/drm-harness/src/fences.rs`) shows a false `LatchTimeout`.
The engine reports it while the kernel holds a commit on a real GPU in-fence, and the commit stays
pending. Q4 also records that no board run set the engine's readiness timeout
(`Engine::set_readiness_timeout`), so how the two timers interact on a board is not measured. The new
scenario F5 `readiness-latch` runs three cases with hold `H`, latch timeout `L` and readiness timeout
`R`:

| Case | Order | Short form |
|---|---|---|
| `below-latch` | `R < L < H` | the readiness timeout fires first, before the latch timeout and before the signal |
| `above-latch` | `L < R < H` | the latch timeout fires first, then the readiness timeout, both before the signal |
| `above-hold` | `L < H < R` | the latch timeout fires before the signal, and the signal comes before the readiness timeout |

This note works out what the merged source predicts for each case (§3 to §5), the limits of each
fence source and the valid `(H, L, R)` ranges (§6, §7), and the rules F5 judges by (§8, §9). Every
board result is **not measured**. The board pages `readiness-latch-<board>-<date>.md` will supply
them.

## 1. Statement tags

- `read from source` means read in this repository at the tip this note was written against (`main`
  at `cc15e164`). File and function are named, and line numbers are those of that tip. A
  kernel reading quoted from another page in `docs/fences` names that page and keeps its own tag
  (mostly "read from source (Linux v6.18)").
- `inferred` means a conclusion drawn from tagged statements. It was not read directly and was not
  run.
- `not measured` means no value exists yet. A board run must supply it.
- `observed <date>` means quoted from a dated board page and not repeated here.

## 2. What the source says (the rules every case uses)

| # | Rule | Tag | Where |
|---|---|---|---|
| S1 | `Engine::advance_time(now)` sets the time, **first** runs the latch-timeout report (`report_overdue(L)`), and **then** fails every expired readiness token through `fail_readiness(token, true)` | read from source | `crates/composition-core/src/engine.rs:182-199` |
| S2 | `report_overdue` emits `DisplayEvent::LatchTimeout` once per pending submission whose `now - submitted_at >= L`. It looks at the submission's time stamp only, not at readiness or fences. It sets `overdue` so the report is not repeated, and the submission stays pending. A slot with no pending submission is skipped | read from source | `crates/composition-core/src/presentation.rs:727-747` |
| S3 | `submitted_at` is the time of the latest `set_time` when the submission is recorded (`submit_with`) | read from source | `presentation.rs:537-550`, `:716-723` |
| S4 | `finish_write_pending(buffer, token)` stamps the token with the latest `set_time` value (`readiness.set_pending(buffer, token, self.now)`). It does not read a clock of its own | read from source | `presentation.rs:312-320`; `engine.rs:201-209` (doc of `set_readiness_timeout`: "counted from the latest time given before the write was finished") |
| S5 | `expired_readiness(R)` gives a token that is still pending with `now - since >= R` | read from source | `presentation.rs:334-336`; `crates/composition-core/src/readiness.rs:358-363` |
| S6 | `fail_readiness(token, timed_out)`: if the backend waits for readiness and a pending submission shows a buffer on the token, it **first** records the latches the backend has already queued (`collect_latches_before_drop`). A submission found latched is `Presented` and is no longer withdrawn. Then it checks that the events fit, calls the backend's `readiness_failed(token)`, and calls `Presentation::readiness_failed`. That withdraws each pending submission that shows such a buffer (`Dropped`, then `Released` for its unused buffers) and marks the buffers `TimedOut` (or `Failed`) | read from source | `engine.rs:304-333`, `:613-635`; `presentation.rs:357-386`; `readiness.rs` module doc, "Failure, timeout and latch" |
| S7 | `DisplayEvent::Dropped` carries no reason. In the trace, a drop caused by a readiness failure or timeout is recorded as `DropReason::Replaced`, the only other value being `DeviceLost`. The cause can be read from `Engine::readiness(buffer) == Some(TimedOut(token))` | read from source | `engine.rs:329-331`; `crates/composition-core/src/trace.rs:26-31` |
| S8 | A signal after the timeout changes nothing (`readiness_signalled` gives 0). A `TimedOut` buffer is refused (`BufferNotReady`) until it is written again | read from source | `engine.rs:266-285`; `readiness.rs` module doc and example |
| S9 | A latch of a pending submission (`Presentation::latched`) makes it current, emits `Presented` and removes the pending readiness of its buffers. A later readiness timeout then finds no pending token for them. A latch for a submission that is not pending fails with `PresentError::UnexpectedLatch` | read from source | `presentation.rs:585-615` |
| S10 | The readiness contract says that once the backend is told `readiness_failed`, it "must never latch" the withdrawn submission. A latch it still reports is `UnexpectedLatch`, because the dropped frame's buffers were already released | read from source | `readiness.rs` module doc, "Failure, timeout and latch" |
| S11 | DRM backend: `waits_for_readiness` is true when some plane lists `IN_FENCE_FD`. `readiness_failed(token)` only closes the token's descriptor and the duplicates it gave to buffers (`FenceTable::readiness_failed`). It does **not** clear the output's `pending` submission and cannot withdraw a commit already in the kernel | read from source | `crates/composition-drm/src/fence.rs:332-334`, `:395-404`; `crates/composition-drm/src/lib.rs:1472-1492`, `:1462-1468` (`pending = Some(submission)` at commit) |
| S12 | The kernel takes its own reference to the in-fence during the commit ioctl, so closing the backend's descriptors does not end the hold | read from source | `fence.rs` module doc, "Ownership" |
| S13 | On a page-flip event the DRM backend takes `output.pending` and queues `BackendEvent::Latched { submission }` for whatever submission it still has there | read from source | `lib.rs:1075-1103` (`read_events`) |
| S14 | Engine: a backend latch that reaches `poll_event` goes through `apply_backend_event` → `latched`. For a submission that is not pending, `poll_event` returns `Err(UnexpectedLatch)`. Only while a commit or a readiness drop is collecting events is such a latch held back in `unexpected` and reported later | read from source | `engine.rs:567-590`, `:637-674`, `:613-635` |
| S15 | The DRM backend keeps its own latch timeout (`DEFAULT_LATCH_TIMEOUT`, 1 s). When a commit's page-flip is late it logs `DrmFailure::LatchTimeout` once. That is a backend log line, separate from the engine's `DisplayEvent::LatchTimeout`. Because `pending` survives a readiness drop (S11), the log line also appears for a dropped submission | read from source (timer, log); inferred (that it fires after a drop) | `lib.rs:189-191`, `:909-920`, `:1108-1130` |
| S16 | Kernel (helper-based drivers): the nonblocking commit worker waits on plane in-fences with an untimed `dma_fence_wait`, and the helper never reads `fence->error`. So a fence that ends with an error still lets the commit run | read from source (Linux v6.18), quoted | [drm-core-atomic-helper.md](drm-core-atomic-helper.md) §1 rows "Timeout?", "A fence that carries an error"; [errored-fence.md](errored-fence.md) |
| S17 | Kernel: while that commit has not reached `flip_done`, another nonblocking commit on the same CRTC fails with `-EBUSY` | read from source (Linux v6.18), quoted | [drm-core-atomic-helper.md](drm-core-atomic-helper.md), caveat `-EBUSY` and "Previous-commit limits" |
| S18 | vop2 (NanoPC-T6) and vc4 (reTerminal) commit through `drm_atomic_helper_commit`, whose nonblocking worker runs the S16 wait. For the board kernels this is a reading of the pinned trees, not of the exact board build | read from source (pinned trees), quoted; inferred (board builds) | [rk3588-vop2-infence-v6.18.md](rk3588-vop2-infence-v6.18.md) §1; [vc4-source.md](vc4-source.md) lines 61-93 |
| S19 | That these three displays hold a fenced commit until the signal is what F4 showed: B latched only after the signal | observed 2026-12-19 (NanoPC-T6), observed 2026-12-20 (reTerminal), observed 2026-12-21 (OK3572-C) | [NanoPC-T6 run](panthor-producer-run-nanopc-t6-2026-12-19.md), [reTerminal run](v3d-producer-run-reterminal-2026-12-20.md), [OK3572-C kbase page](kbase-kcpu-fences-ok3572-c-2026-12-21.md) |

The consequence that matters most here: **the engine can withdraw a submission, but the kernel cannot
be told to.** By S11, S12, S13 and S16, a commit the engine drops on a readiness timeout is still
in the kernel. The kernel flips it once the fence signals, and the DRM backend reports that flip
as a latch of the dropped submission. The engine then reports `UnexpectedLatch` (S14), which is the
contract break S10 describes. Inferred from S10 to S16. This is the same open point as
[timeout-policy.md](timeout-policy.md) (d) 2: "does the pending kernel commit keep the CRTC busy
after the core drops the frame? What must the backend do to cancel it?". F5 is built to show it on
a board.

## 3. Timers and their origins (point (e))

| Timer | Counts from | Fires when | Tag |
|---|---|---|---|
| Readiness `R` | `t_fwp`: the latest `advance_time` value before `finish_write_pending` (S4) | the first `advance_time` with `now - t_fwp >= R` (S5) | read from source |
| Latch `L` | `t_submit`: the latest `advance_time` value before the commit is recorded (S3) | the first `advance_time` with `now - t_submit >= L` (S2) | read from source |
| Hold `H` | F5's choice. Like F4, the harness waits `H` after the commit returns and then signals | the harness calls `signal_to` | read from source (F4: `timeout_run`, `fences.rs:1509-1545`); F5 follows it by design |
| Source end | fence creation, or for panthor the start of the GPU job, which the harness does not see | the source's own limit (§6) | read from source (`fence_source.rs`) |
| Backend log | the backend's commit (`pending_since`) | 1 s (S15) | read from source |

Points that follow from this. All are inferred from the rows above.

- **`t_fwp <= t_submit`.** The shared helper `commit_with_token` (`fences.rs:1216-1252`) calls
  `finish_write_pending` **before** its `s.tick()`, so `t_fwp` is the previous tick. That can be the
  last `drain` after frame A was presented, which may be much earlier than the commit. So `R`
  effectively starts earlier than `L`, by `d = t_submit - t_fwp`. F5 must call `s.tick()` (that is,
  `advance_time`) **immediately before** `finish_write_pending`, so that `d` is a few ms. It must log
  both ticks, and judge the drop time against `t_fwp + R`, not against `t_submit + R`.
- **Granularity.** The engine has no clock of its own and sees time only at `advance_time`, which the
  harness calls from `Session::drain` (`session.rs:883-885`, read from source). `collect` waits at
  most 20 ms between drains (`fences.rs:1259-1281`, read from source). A timer is therefore seen up
  to about 20 ms late, plus the time to process events.
- **Same-call order.** If `L` and `R` both expire within one `advance_time`, `LatchTimeout` is queued
  before `Dropped` (S1). In `below-latch` this happens only when `d > L - R`. The margins in §7
  rule that out.
- **Tick units.** Engine ticks are milliseconds since the session clock, plus `skew`
  (`Session::tick`, `ticks_since`, `session.rs:594-598`, `:1025-1027`, read from source). Event times
  in `collect` are monotonic nanoseconds (`now_ns`). F5 logs both (§9).

## 4. The three cases

`A` is the frame on screen and `B` the fenced frame, committed with `IN_FENCE_FD` through the
readiness API (`commit_fenced`). The display holds B until the harness signals at `t_commit + H`.

### 4.1 `below-latch`: `R < L < H`

| Point | Expectation | Tag |
|---|---|---|
| (a) Drop | at the first drain with `now >= t_fwp + R`, B is `Dropped`, followed by `Released` for B's buffers. In the trace the drop is recorded as `Replaced` (S7); B's buffers read `TimedOut(token)`. `collect_latches_before_drop` finds no latch first, because the fence is unsignalled and the display holds B (S6, S19) | read from source (engine path); inferred (no latch queued, from S19) |
| (b) `LatchTimeout` | **not reported**. By the time `t_submit + L` comes, the slot has no pending submission, and `report_overdue` skips it (S2). It is not reported later either. The backend log line of S15 still appears after 1 s if `H > 1 s`, and it is not a `DisplayEvent` | read from source (S2, S6); inferred (backend log, S15) |
| (c) Engine side | no `Presented` for B at any time. After the signal the kernel flips B (S12, S16). The backend still has B in `output.pending` (S11) and queues `Latched { B }` (S13). The next `poll_event` returns `Err(UnexpectedLatch { B })` (S14). The engine keeps A as current | inferred from S11 to S16 |
| (c) Kernel side | the commit stays held in the kernel until the signal, then flips: B is scanned out. Between the drop and the flip, any further nonblocking commit on that CRTC fails `-EBUSY` (S17) | inferred (S12, S16, S17); not measured |
| (c) Agreement | **the engine and the screen disagree** after the flip. The screen shows B while the engine says A is on screen. B's buffers were reported `Released` while they are scanned out, and they read `TimedOut`, so the engine refuses to show them again until they are rewritten. A producer that rewrote them on `Released` would draw into the scanned-out buffer | inferred |

### 4.2 `above-latch`: `L < R < H`

| Point | Expectation | Tag |
|---|---|---|
| (a) Drop | B is `Dropped` at `t_fwp + R`, as in 4.1 (S6). The drop comes **after** the `LatchTimeout`. The gap is about `R - L - d` | read from source (path); inferred (gap) |
| (b) `LatchTimeout` | **reported once**, at `t_submit + L`, while B is pending and held (S2). This is F4's false report. No second report, because after the drop nothing is pending | read from source |
| (c) Engine side | as in 4.1: no `Presented`. After the signal, `Err(UnexpectedLatch { B })` | inferred (S11 to S14) |
| (c) Kernel side | as in 4.1: held until the signal, then B flips. `-EBUSY` for another commit in between | inferred; not measured |
| (c) Agreement | as in 4.1, the engine and the screen disagree after the flip | inferred |

### 4.3 `above-hold`: `L < H < R`

| Point | Expectation | Tag |
|---|---|---|
| (a) Drop | **none**. The signal at `t_commit + H` releases the flip, and the latch reaches the engine as `Presented { B }` before `t_fwp + R`. The latch removes the pending readiness of B's buffers (S9), so the readiness timer finds no pending token when it comes (S5). If `R` were to fire after the signal and after the flip, but before the engine polled the flip, `collect_latches_before_drop` would still record the latch first and nothing is dropped (S6) | read from source (S6, S9); inferred (timing) |
| (b) `LatchTimeout` | **reported once**, at `t_submit + L`, before the signal. No second report. This is F4's "below" run | read from source (S2); observed 2026-12-19, observed 2026-12-20, observed 2026-12-21 for F4's equivalent (S19) |
| (c) Engine side | `Presented { B }` after the signal, then `Released` for A's buffers. `readiness_signalled(token)` afterwards gives 0, because the latch already ended the pending state (S9) | read from source |
| (c) Kernel side | held until the signal, then B flips | inferred (S16, S19) |
| (c) Agreement | the engine and the screen agree | inferred |
| Hazard | if the signal-to-latch time exceeds `R - H`, `R` fires while the kernel has not flipped yet. B is then `Dropped`, and the flip that follows is `UnexpectedLatch`, so the case turns into 4.1's outcome. §7 sets `R >= H + 1000` to keep clear of that | inferred |

### 4.4 Summary

| Case | Drop of B | `LatchTimeout` for B | Engine after the signal | Kernel after the signal | Engine and screen | Board result |
|---|---|---|---|---|---|---|
| `below-latch` (`R < L < H`) | yes, at `t_fwp + R` (trace `Replaced`, buffers `TimedOut`) | no | `Err(UnexpectedLatch{B})`, A stays current | B flips | disagree | not measured |
| `above-latch` (`L < R < H`) | yes, at `t_fwp + R`, after the report | yes, once, at `t_submit + L`, before the drop | `Err(UnexpectedLatch{B})`, A stays current | B flips | disagree | not measured |
| `above-hold` (`L < H < R`) | no | yes, once, at `t_submit + L`, before the signal | `Presented{B}` | B flips | agree | not measured |

Tag of the table: read from source for the engine rows, inferred for the kernel rows and the agreement
column, and not measured for every board result.

## 5. If `R` or the source's own limit fires before the signal

| Event before the signal | Engine | Kernel | Tag |
|---|---|---|---|
| `R` fires (cases 4.1, 4.2) | `Dropped`, buffers `TimedOut`. A later `readiness_signalled` gives 0 (S8) | still held. It flips once the fence ends, by signal **or** by the source's own end | read from source (engine); inferred (kernel) |
| The source's own end, panthor (`ETIMEDOUT`, about 5000 ms after the job starts) or kbase-kcpu (force-signal `-ETIMEDOUT` after `fence_signal_timeout_ms`), with no `R` yet | the engine is not told. The fence ends with an error, the helper does not check it (S16), and the commit flips, so the engine sees `Presented { B }` for a frame whose fence errored. Nothing in the engine refuses it, because the harness token is still pending at the engine and the latch ends it (S9) | B flips with content that the producer never completed. Here that is the harness's own picture, so the screen does not change visibly | inferred (S9, S16); panthor and kbase ends: read from source (§6) |
| The source's own end, v3d (run-out: a plain signal) | `Presented { B }`, indistinguishable from a harness signal except by its time | B flips | inferred (V3D run-out: read from source, §6) |
| Both: `R` fired first, then the source ends | `UnexpectedLatch { B }` at the flip, as after a signal | B flips | inferred |

So F5 must keep `H` below each source's hold limit (the harness refuses longer holds, §6), and must
check the fence's state just before it signals. A fence found already ended means the source's limit
fired, not the display's behaviour: BLOCKED (§8). Inferred.

## 6. Fence sources and their own limits

| Source | Fence | Own end | Hold limit in the harness | Tag |
|---|---|---|---|---|
| `panthor` (NanoPC-T6) | a GPU job's fence | the kernel ends a job still waiting `JOB_TIMEOUT_MS` = 5000 ms after it started with `-ETIMEDOUT` (an error, not a signal). On boards it ended 5093.532 ms after submit on the NanoPC-T6 and 5096.681 ms on the NanoPC-T6-2 | `PANTHOR_HOLD_LIMIT_MS` = 5000 - 1000 = **4000 ms**. `hold_over_limit` refuses `--hold-ms` above it (BLOCKED, "holds up to 4000 ms") | read from source (`fence_source.rs:367-381`, `hold_end`, test at `:4207-4215`); observed 2026-12-19 (T6), observed 2026-12-15 (NanoPC-T6-2), see Q4 row "The producer's own limit" |
| `v3d` (reTerminal) | the render-job fence of a `SUBMIT_CL` gated by CPU stores | a job nobody releases runs out with a **plain signal** after about `V3D_RUNOUT_MS` = 12000 ms. The chain is sized for 1.25 x 12000 = 15000 ms ("a hold chain runs out after about 15000 ms", Q4) | `V3D_HOLD_LIMIT_MS` = 12000 - 2000 = **10000 ms** (F4 BLOCKED at `--hold-ms 12000`) | read from source (`fence_source.rs:898-916`, `:844-846`, test at `:4881-4886`); observed 2026-12-20 (BLOCKED at 12000, Q4) |
| `kbase-kcpu` (OK3572-C) | **not a GPU job fence.** A KCPU `FENCE_SIGNAL` held behind a `FENCE_WAIT` on a `sw_sync` **gate fence** the harness controls. One KCPU queue per point. `signal_to` signals the gate, and the kernel's KCPU work queue then signals the exported fence | kbase force-signals every pending `FENCE_SIGNAL` of a queue with `-ETIMEDOUT` `fence_signal_timeout_ms` after its enqueue (10000 by default, 10000 and enabled on the OK3572-C) | `kbase_hold_limit_ms(live)` = live value - 1000, or `KBASE_KCPU_HOLD_LIMIT_MS` = **9000 ms** when debugfs cannot be read | read from source (`fence_source.rs:42-52`, `:1478-1516`; [kbase-kcpu-fence-design.md](kbase-kcpu-fence-design.md) §3, §4); observed 2026-12-19 / 2026-12-21 (timeout 10000, enabled; [kbase page](kbase-kcpu-fences-ok3572-c-2026-12-21.md)) |

More per-source points:

- panthor: the job's 5000 ms counts from when the job **starts on the GPU**, which comes before
  `t_fwp` and `t_submit`. The 1000 ms margin covers that. Read from source (`fence_source.rs:371-375`
  comments).
- kbase-kcpu: the gate-to-signal hop is a work queue. The self-test's `release_ms` was 0.026 to
  0.032 ms (observed 2026-12-21). So the time from `signal_to` to the fence signal is small next to the
  margins of §7, but it is part of F5's signal-to-latch time. The 3000 ms KCPU debug timer only
  prints dmesg warnings during a long `FENCE_WAIT`. That is expected and not a failure (design §4,
  read from source).
- kbase-kcpu: a PASS shows the display driver's handling of a foreign `sync_file` that stays pending,
  not GPU completion (design §0, read from source). The same caveat applies to every F5 result with
  this source.
- v3d's run-out ends the fence with a success status, so a run-out before the signal cannot be told
  from a signal by the fence status. It can only be told by its time (§9, `fence_state_before_signal`
  and the times). Inferred.

## 7. Valid `(H, L, R)` and proposed defaults

Margins, inferred. Each choice is the harness's, not a kernel value.

- `M = 500 ms` between any two of `R`, `L` and `H` in the cases where they must be ordered. That
  covers the 20 ms drain period, the gap `d` (§3) when the harness ticks just before
  `finish_write_pending`, and a vblank or two.
- `R >= H + 1000 ms` in `above-hold`. That covers the signal-to-latch time. 1000 ms is also the
  window F4 already waits after the signal (`LATCH_TIMEOUT`, `session.rs:32`).
- `H <= hold_limit` of the source (§6).
- `R` should also stay below the source's own end, so that a harness signal that fails shows up
  as a drop (a clear FAIL or BLOCKED) instead of a `Presented` caused by the source's own end. This
  is a recommendation, not a validity rule.

| Case | Constraint |
|---|---|
| `below-latch` | `R + M <= L` and `L + M <= H` |
| `above-latch` | `L + M <= R` and `R + M <= H` |
| `above-hold` | `L + M <= H` and `R >= H + 1000` |

So `H >= 1000 + R_min` for the two drop cases, which is easy to meet. Per source, with the limits of §6:

| Source | Valid `H` | Valid `R` in `above-hold` | Recommended upper bound for `R` | Tag |
|---|---|---|---|---|
| `panthor` | `1500 <= H <= 4000` | `R >= H + 1000` | `R <= 4500`: below the job end of about 5000 ms from job start | inferred (bounds) from read-from-source limits |
| `v3d` | `1500 <= H <= 10000` | `R >= H + 1000` | `R <= 10000`: the hold limit, below the about 12000 ms run-out target | inferred |
| `kbase-kcpu` | `1500 <= H <= limit` (`limit` = live `fence_signal_timeout_ms - 1000`, 9000 by default) | `R >= H + 1000` | `R <= limit` | inferred |

Proposed defaults (inferred; the board items may change them within the ranges above and must
print what they used):

| Board, source | `H` | `below-latch` (`R`, `L`) | `above-latch` (`L`, `R`) | `above-hold` (`L`, `R`) |
|---|---|---|---|---|
| NanoPC-T6, `panthor` | 3000 | R=1000, L=2000 | L=1000, R=2000 | L=1500, R=4500 |
| OK3572-C, `kbase-kcpu` | 5000 | R=1500, L=2500 | L=2500, R=4000 | L=2500, R=7000 |
| reTerminal CM4, `v3d` | 5000 | R=1500, L=2500 | L=2500, R=4000 | L=2500, R=7000 |

`L = 2500` with `H = 5000` is F4's "below" value on those sources (observed 2026-12-20 reTerminal,
observed 2026-12-21 OK3572-C), so F5's `above-hold` case is close to F4's run with `R` added. Inferred.

## 8. F5 judgement: PASS, FAIL, BLOCKED (point (d))

What a verdict means: **PASS means that what the board did matches this note's reading.** It does not
mean the behaviour is right. In particular, the predicted `UnexpectedLatch` of 4.1 and 4.2 is the
contract break of §2 (S10), and F5 records it as a finding with its own fields. Whether that break,
or the false `LatchTimeout`, should change the code is the owner's decision (Q4, and
[timeout-policy.md](timeout-policy.md) (d) 2). Inferred (design choice of this note).

Tolerance `T = 100 ms` for "the drop came at `t_fwp + R`", and `T_L = 100 ms` for "the report came at
`t_submit + L`". Both cover the 20 ms drain period and event handling. Inferred.

| Case | PASS when all hold | FAIL when any holds |
|---|---|---|
| `below-latch` | B `Dropped` with `0 <= t_drop - (t_fwp + R) <= T`. B's buffers `TimedOut`. No `LatchTimeout` for B in the whole case. No `Presented{B}`. Within 1000 ms after the signal the engine reports `UnexpectedLatch{B}` (that is, the backend saw the flip) | `Presented{B}` at any time; a `LatchTimeout` for B; no drop, or a drop outside the tolerance; no `UnexpectedLatch{B}` and no flip within 1000 ms after the signal (the kernel did not flip a dropped commit: against S16, so a reading to correct); any other engine error |
| `above-latch` | one `LatchTimeout{B}` with `0 <= t_report - (t_submit + L) <= T_L`, **before** the drop. B `Dropped` at `t_fwp + R` within `T`. B's buffers `TimedOut`. No second `LatchTimeout`. No `Presented{B}`. `UnexpectedLatch{B}` within 1000 ms after the signal | no report, a report after the drop, or two reports; the drop conditions of `below-latch`; no flip after the signal; `Presented{B}` |
| `above-hold` | one `LatchTimeout{B}` before the signal, within `T_L` of `t_submit + L`. No `Dropped{B}`. `Presented{B}` after the signal and before `t_fwp + R`. No `UnexpectedLatch`. No second `LatchTimeout`. No `Dropped{B}` up to `t_fwp + R + T` | `Presented{B}` before the signal (the hold failed: F1's fault, reported as in F4); `Dropped{B}`; no `Presented{B}` within 1000 ms after the signal; a missing or repeated report |
| all | | `Presented{B}` while the fence is unsignalled; a harness error other than the expected `UnexpectedLatch{B}` |

BLOCKED (any case), in this order:

1. No fence source opened, or the source's self-test failed (`FENCE-SOURCE <name> reason=...` not
   `opened`), as F1 to F4 do. Read from source (F1 to F4 behaviour).
2. The fenced plane has no `IN_FENCE_FD` (`fence_judge::blocked_missing_plane`). Read from source.
3. `H` above the source's hold limit (`hold_over_limit`, reason naming the limit). Read from source.
4. `(H, L, R)` breaks a constraint of §7 for the case: blocked by design, naming the rule, with nothing
   committed. Inferred (design).
5. The fence was found already ended (signalled or errored) just before the harness signals, so the
   source's own limit fired first (§5). Inferred.
6. The previous case's held commit has not flipped by the time the next case starts (a commit returns
   `-EBUSY`, S17): the remaining cases are BLOCKED, naming the case that left the CRTC held.
   Inferred.

Run order and recovery (inferred). Run `below-latch`, `above-latch` and `above-hold` in that order,
each from a fresh frame A that is `Presented` before its fence is created. After 4.1 and 4.2 the engine
believes the old A is current while the screen shows B. The harness must not `begin_write` B's buffers
until a later flip has taken them off screen. The next case should use newly drawn buffers (a fresh
`setup`), not B's or A's buffers. Whether the engine accepts the old A's buffers again while it
believes A is current was not checked here (host test for `rl-harness`).

Output, per the plan's shared contract: one `VERDICT readiness-latch-<case> <PASS|FAIL|BLOCKED>
<reason>` line per case, and a `FENCE-SOURCE` line as F1 to F4 print. F5 runs on its own, outside the
`fences` group.

## 9. What the harness must log (point (e))

One record per case (a `Record` line like F4's `fence_timeout`). The field names are a proposal for
`rl-harness` (inferred):

| Field | Meaning |
|---|---|
| `case`, `hold_ms`, `latch_timeout_ms`, `readiness_timeout_ms`, `source` | the parameters |
| `create_ns` | monotonic time the fence was created (origin of the source's own limit) |
| `fwp_tick`, `fwp_ns` | the engine tick that `finish_write_pending` used (origin of `R`), and its monotonic time |
| `submit_tick`, `commit_ns` | the engine tick that the submission was stamped with (origin of `L`), and when `commit` returned |
| `latch_timeout_ns` / `latch_timeout_tick` | when `LatchTimeout{B}` was taken, or `none` |
| `dropped_ns` / `dropped_tick` | when `Dropped{B}` was taken, or `none`, plus `readiness_after` (`TimedOut`, `Failed`, `none`) |
| `fence_state_before_signal` | the `sync_file` status just before `signal_to` (pending / signalled / error and errno) |
| `signal_ns` | when `signal_to` returned |
| `presented_ns` or `unexpected_latch_ns` | when the engine reported B's latch, or the `UnexpectedLatch{B}` error |
| `flip_sequence`, `flip_timestamp` | the kernel's page-flip sequence and time stamp of B's flip (the backend's latch log, `LatchInfo`) |
| `backend_latch_timeout_logged` | whether the backend logged `DrmFailure::LatchTimeout` (S15), so it is not confused with the engine event |
| `ebusy_before_flip` | only if the harness probes it: whether a commit between the drop and the flip returned `-EBUSY` |
| `screen` | what the KVM or a human saw after the flip (`B`, `A`, `unobserved`). The disagreement of 4.1 and 4.2 can only be confirmed on screen |

Implementation notes for `rl-harness` (inferred from §2 and §3):

- Call `s.tick()` immediately before `finish_write_pending` (§3), or log the gap `d` and judge with it.
- `Session::drain` turns an engine error into `Err(String)`, and the events already taken in that
  call are lost (`session.rs:883-889`, read from source). F5 expects `UnexpectedLatch{B}` as an
  outcome, so it must poll the engine in its own loop (in its own module) and keep events and the
  error with their times, instead of using `collect`'s `?`.
- Set the readiness timeout back to `None` (and the latch timeout as F4 does) on every exit path, so
  that later scenarios run as before.

## 10. What this note does not show

- Any board result: every row of §4.4 is **not measured**.
- Whether the board kernels (vendor 6.x builds) flip a commit whose fence ended with an error, or a
  commit whose sync_file descriptors userspace has closed: read for v6.18 helpers only (S16, S18),
  inferred for the boards.
- How the backend could cancel a commit already in the kernel. There is no uAPI for that in the files
  read. Read from source (the absence, in the pages cited); inferred (that none exists).
- Any change to `LatchTimeout`, the readiness timeout or the DRM backend. Those are decisions of the
  owner, not of this note.
