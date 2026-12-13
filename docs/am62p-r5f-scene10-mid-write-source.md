# Why scene 10 can see a mid-write on the AM62P R5F: read from source

Read-from-source analysis of the one scene 10 mid-write frame start that the M3-03 link probe printed on the board on 2026-12-12. **Nothing is measured here.** No board was run, no code was changed, and no timing was taken for this note. The probe's hardware layer is a stub, so none of this is a display result and none of it counts toward M3.

Tags: **read from source** = stated by the cited file and line; **inferred** = follows from the cited lines and the observation, and is not shown by a run; **observed 2026-12-12** = quoted from [the 2026-12-12 link-probe report](am62p-r5f-link-probe-run-report-2026-12-12.md); **not measured: <reason>** = not shown. Line numbers are those of `main` at the time of writing.

**Superseded claims.** The 20 us bound on W ("W is at most about 20 us", "about zero, one or two `mid-write` offsets", "exactly one 10 us step", "within about 20 us of the boundary") was inferred from one run. Six repeat runs observed 2026-12-12 contradict it. Each place where it appears below is marked **[superseded]** and points to [Board evidence 2026-12-12](#board-evidence-2026-12-12-six-repeat-runs). The original reasoning is kept. The window length W stays open: not measured.

## The observation

Quoted from the report (observed 2026-12-12), one run:

```
SWEEP 10 offset 15940 us: before 0 mid-write 0 dropped 1, busy retries 0: ok
SWEEP 10 offset 15950 us: before 0 mid-write 1 dropped 0, busy retries 0: ok
SWEEP 10 offset 15960 us: before 1 mid-write 0 dropped 0, busy retries 0: ok
SCENE 10 flip-sweep: period 16000 us, offsets 48 x 1, before 24 mid-write 1 dropped 23, busy retries 0, commits 102 latched 102, failed runs 0: ok
```

Offsets 0 to 15940 us (coarse 0 to 14000, then fine 15800 to 15940) all read `dropped 1`; 15950 us reads `mid-write 1`; 15960 us to 16190 us read `before 1` (observed 2026-12-12). So the three outcomes are ordered by offset, and in this one run `mid-write` sat on exactly one 10 us step between the dropped run and the before run (observed 2026-12-12). **[superseded]** as a general claim: the repeat runs observed 2026-12-12 had one to three hit offsets per run; see the Board evidence section. Whether it repeats, and at which offset: not measured: one run only.

## What one sweep run does

(All read from source unless marked.)

1. `sweep_run()` (`tests/board/am62p_r5f_m3_03/src/m3_03_scenes.c:767`) settles, then `wait_vsync()` (`m3_03_scenes.c:471-483`) returns once the vsync counter has changed. It takes `t0 = now_us()` (`m3_03_scenes.c:776`). `t0` is therefore a thread time after the frame start, not the frame start: it lags by the thread's wake-up from the semaphore (`port_wake` gives `vsync_sem`, `src/main.c:60-63`; `env_wait_wake` takes it, `src/main.c:70-73`) and by the settle (inferred).
2. F1 = `{S, X}` is presented (`m3_03_scenes.c:778`). It changes the application buffer only, so it is the application commits (`set_app_buffer`, and `enable_app_plane` when the plane is off) (read from source: `ce_twoplane.c:411-432`, the scene's own comment at `m3_03_scenes.c:761-766`). The scene checks `c1 - c0 == 1` (`m3_03_scenes.c:798`), so on the sweep's runs it is one commit.
3. The thread waits until `offset_us` after `t0`: `env->delay_us()` is `k_busy_wait()` (`src/main.c:80-83`), called at `m3_03_scenes.c:782-784` for the part of the offset not yet used.
4. `l0 = latched_count()` is read (`m3_03_scenes.c:785`): the stub's `stub.latched` (`src/hw_stub.c:106-110`).
5. F2 = `{S', X}` is presented (`m3_03_scenes.c:786`): the safety flip only. In `write_planes()` the application buffer is unchanged and the plane is on, so only `safety_flip()` runs (`ce_twoplane.c:439-444`), which does `stub.back ^= 1; stub.commits++` (`src/hw_stub.c:69-74`). One commit (checked: `c2 - c1 == 1`, `m3_03_scenes.c:798`).
6. Classification (`m3_03_scenes.c:806-812`): `dropped` if the engine reported F1 dropped; else `before` if `reached(l0, c1)`, that is, F1's commit was already latched when step 4 read the count; else `mid-write`. The comment above `sweep_run` says the same: "while F2 was being written (presented, not latched when F2 began)" (`m3_03_scenes.c:764-766`).

## The window

**The k_timer vsync.** The probe's frame start is a `k_timer` with a 16 ms period, started once (`src/main.c:120`); its expiry function `vsync_tick()` calls `hw_stub_vsync()` (`src/main.c:42-46`). Zephyr runs a `k_timer` expiry function in the timer interrupt (read from source: the Zephyr kernel timer API; not re-read for this note). `hw_stub_vsync()` does `stub.latched = stub.commits` and then the backend's callback (`src/hw_stub.c:123-129`). The callback counts the vsync and calls `note_latch()` (`ce_twoplane.c:78-86`). So one vsync latches every commit written so far, F1's and, if it is already written, F2's.

**How F2 is committed.** `twoplane_commit()` checks (`ce_twoplane.c:505-509`) under `irq_lock`, builds `want`, and calls `write_frame()` (`ce_twoplane.c:534`; defined at `ce_twoplane.c:458`). There the writes run with interrupts **unlocked**: `write_planes()` (`ce_twoplane.c:468`). Only afterwards `write_frame()` takes `irq_lock` (`ce_twoplane.c:476`), calls `note_latch()` first (`ce_twoplane.c:481`), and then replaces the pending submission with F2 and reads `commit_count` as F2's `pending_count`. The comment there says why: "The pending submission, if the hardware took it before these writes were complete, was on the panel: report it rather than replace it."

**Which window a vsync can fall into.** Call the stub write `safety_flip()` W, and the lock at `ce_twoplane.c:476` L. F1 is pending and unlatched in the sweep's interesting range (the vsync has not yet come after F1). The vsync interrupt can run at any instruction of the thread except while it holds `irq_lock`. The thread's path from the `l0` read to L is:

| segment | from | to |
| --- | --- | --- |
| a | `latched_count()` read, `m3_03_scenes.c:785` | the `stub.commits++` in `stub_safety_flip` (`hw_stub.c:73`), through `present()`, `ce_present` in the engine, `twoplane_check` and `write_planes` |
| b | `stub.commits++` | L, `ce_twoplane.c:476` |

(Inferred: the length of `ce_present` in the engine between the two points is not read for this note and not measured.)

- A vsync **before step 4** (`l0` read): `l0` already includes F1, `reached(l0, c1)` is true, and the run is `before`.
- A vsync **in segment a**: `stub.latched = stub.commits` takes F1's count only; the callback's `note_latch()` runs, and finds F1 pending and latched, so it moves it to the latched slot (`ce_twoplane.c:60-76`). F2 then writes (`commits` becomes c2), takes L, `note_latch()` finds the slot full and leaves nothing to replace, and F2 becomes pending. Result: F1 is presented, not dropped, and `l0 < c1`: `mid-write`. (Inferred from the lines above.)
- A vsync **in segment b**: the flip is already counted, so `stub.latched` reaches c2, which covers F1 and F2. `note_latch()` in the callback reports F1. The F2 that `write_frame()` then records has `pending_count = c2`, already reached. The run is again `mid-write` (inferred), and F2 is latched at its next check.
- A vsync **while the thread holds `irq_lock`** (from L until the unlock at `ce_twoplane.c:488`): the interrupt is held off and runs after the unlock (inferred from `port_irq_lock`'s use of `irq_lock()`, `src/main.c:50-53`). F1 was replaced at L, `note_latch()` having found nothing latched, so the engine reports F1 dropped: `dropped`.
- A vsync **after F2 is written and the lock is released**, and any time up to the vsync that follows F1: F1 is replaced, so `dropped`.

So the `mid-write` window is exactly the stretch from the `l0` read at `m3_03_scenes.c:785` to the lock at `ce_twoplane.c:476`: the engine's `ce_present` work, the check, and the stub's `safety_flip` write, plus the gap before F2's commit counter moves (inferred). It is unlocked code, so the timer interrupt is not held off in it. In the sense of the task's wording, it is the gap between F1's last write (the application commit counted in `c1`) and F2's write being recorded as pending. Its length: not measured: nothing here timed `ce_present` or the stub write; the only bound is the sweep's own resolution below.

## Why the host reproducer never sees one

`tests/board/am62p_r5f_m3_03_link/host/probe_host.c` includes `src/hw_stub.c` and runs the same scenes with a fake clock. Time moves only in `advance()` (`host/probe_host.c:28-39`), which runs `hw_stub_vsync()` for every frame start inside the step (read from source). The stub writes, and the backend's work between the `l0` read and L, call nothing that advances the clock, so they take zero fake time; the frame start cannot fall inside segment a or b (inferred). `port_irq_lock`/`unlock` are no-ops (`host/probe_host.c:41-49`) but are not needed: there is no asynchronous interrupt. This agrees with the probe README: the host check never sees one (`mid-write 0`) while its own host check has 5 (read from source: the probe README, "Remaining differences from the host check"; the host check is not re-run here). Only the fake clock's own `delay_us` can place a frame start between `l0` and F2, and it places it only at a step boundary, never inside a write (inferred).

## Which offsets near 16000 us make it likelier (inferred)

Only offsets from just under one frame period onward can reach the window, because the sweep must send the `l0` read and F2 across the vsync (read from source: offsets above 14000 us are the fine range `period - 200` to `period + 190` in 10 us steps, `m3_03_scenes.c:849-853`, with `M3_SWEEP_FINE_WINDOW_US` 200 at `m3_03_scenes.c:90-91` and `M3_SWEEP_FINE_STEP_US` 10 at `m3_03_scenes.c:94-95`).

Where the boundary falls (inferred from the observation and the lines above):

- The vsync is at `T_v` after `t0`. Offsets below `T_v` minus the window length put the F2 commit before the vsync: `dropped`. Offsets above `T_v` put the `l0` read after the vsync: `before`. `mid-write` is possible only for offsets in the window `[T_v - W, T_v)`, where W is the time from the `l0` read to L (the length of segments a and b together).
- The report shows the boundary between `dropped` (15940 us) and `mid-write` (15950 us) and between `mid-write` and `before` (15960 us) (observed 2026-12-12). So `T_v` lies in (15950, 15960] us after `t0`, and W is at most about 20 us, and more than 0 (inferred: 15940 dropped means the L point at 15940 + W is still before `T_v`; with `T_v` at most 15960, W < 20 us). **[superseded]** The W < 20 us bound was predicted (read from source, inferred from one run) and is contradicted by the runs observed 2026-12-12 (runs 2, 3 and 6 hit at 15930 us with the boundary at 15960 us); see the Board evidence section. W is not known. The exact figures are not measured: the sweep only has a 10 us grid.
- `T_v` is not 16000 us after `t0` but about 40 to 50 us less (inferred: `t0` is taken after `wait_vsync()` wakes the thread, `m3_03_scenes.c:471-483`, and after the settle). The period itself is the measured mean of eight frames (`m3_03_scenes.c:838-843`; the report prints 16000 us, observed 2026-12-12), so the mean says nothing about jitter in the interrupt or the wake-up.
- So the likeliest offsets are those a little below the printed period: the last few steps before `period` (15900 to 15990 us in the fine range, of which 15950 us was the hit). Offsets of 16000 us and above are `before` whenever the wake-up latency is the same or smaller (inferred). The coarse offsets 0 to 14000 us (`m3_03_scenes.c:850-851`) can never reach the window (inferred: they are 2000 us or more from `T_v`).
- A wider window (a slower `ce_present`, a cache-cold first path) would make the `mid-write` offset range wider; a jittery wake-up moves `T_v` from run to run and moves the offset of the hit with it (inferred). Neither effect is measured.
- Resolution: with a 10 us step and W of at most about 20 us (superseded, see above), a run has about zero, one or two `mid-write` offsets (inferred). **[superseded]** Contradicted by the runs observed 2026-12-12: three runs had three hit offsets; see the Board evidence section. The `now_us()` clock is `k_uptime_ticks()` (`src/main.c:75-78`); the tick rate of this image is not read for this note, so whether `t0` is quantized more coarsely than 10 us is not shown. `k_busy_wait` is a separate path, so the delay itself is not quantized by the tick (read from source: `src/main.c:80-83`; the busy-wait granularity is not read).

## What five or more repeat runs would and would not tell

Would tell (inferred, if the explanation holds):

- Whether `mid-write` recurs at all, that is, how often a run has a `mid-write` count above 0, out of the repeats. The total count over the runs of 48 offsets each gives a rate per offset.
- Where it sits: the explanation predicts the hit lies in the fine range, among the offsets within about 20 us below the point where `before` starts (**[superseded]** the 20 us figure: the runs observed 2026-12-12 hit up to 30 us below it; see the Board evidence section), and that the `before`-to-`dropped` change is always bracketed by it, or by no hit, never the other way round. (inferred)
- How much the boundary moves: the offset where `dropped` turns to `before` per run is a direct reading of the wake-up jitter plus the timer's (inferred).

Would not tell:

- The length of W in microseconds; for that the cycle counter would have to be read inside the window (not measured).
- Anything about the real DSS: the stub latches at its own `k_timer`, not at a display frame start, and it has no GO bit and no shadow-register latency (read from source: `src/hw_stub.c:4-11` and `src/hw_stub.c:119-122`). A mid-write on the display path would depend on the hardware's latch point, which is not measured here.
- Whether the mid-write is harmful: the scene accepts it as `ok` (`m3_03_scenes.c:798-805`, `p1 + d1 == 1`), and the backend handles it by design (the comment at `ce_twoplane.c:478-480`). The runs would not change that.
- A probability for a hit at a given real-time offset. Five runs of 48 offsets are 240 offsets, but only the 10 or so fine offsets near the boundary can hit, and the runs are not independent samples of one fixed distribution (the boot state may differ between runs).

## What would contradict the explanation

Each of these, if seen in the repeats, speaks against the account above (all inferred):

1. A `mid-write 1` at a coarse offset (0 to 14000 us), or anywhere that is not within about 20 us of the `dropped`/`before` boundary of the same run. The window is as wide as W only; a hit far from the boundary needs another cause. (inferred) **[superseded]** The 20 us reading of "far" was contradicted by the runs observed 2026-12-12 (30 us in runs 2, 3 and 6); whether this needs another cause or a wider W is not explained yet. See the Board evidence section.
2. More than two `mid-write` offsets in one run, or two that are not adjacent steps, with the 10 us grid. (inferred) **[superseded]** The first condition was met by the runs observed 2026-12-12 (three hits in runs 2, 3 and 6); see the Board evidence section.
3. `mid-write` in a run whose offsets contain no `dropped`-to-`before` change, or whose order is not `dropped`, then `mid-write`, then `before` in rising offset. The explanation orders them by the position of the vsync.
4. A `mid-write` hit with a `FAIL` on the `ok` condition for it (for example `c2 - c1 != 1`, or a different release count), since the explanation says the run is judged as valid.
5. A hit when `irq_lock` is held across the `l0` read to the pending record, if the probe were changed that way (a change outside this note); the explanation says the window would close.
6. The same hit offset, to the step, in every run: this would point to the offset being set by the code path alone and not by the vsync's phase, which the explanation puts on the thread's wake-up latency and the timer. (A fixed hit offset is allowed by the explanation if the jitter is below 10 us. It would then also not tell the two apart. So treat it as weak.) (inferred)

## Not shown here

- Not measured: the length of the window, the wake-up latency, the tick rate, and the engine's `ce_present` time. All are inferred bounds from one run on a 10 us grid.
- Not measured: repeatability (one run); the repeat sessions are separate board items.
- Not measured: the display, real DMA-done or vsync interrupts, and anything that would count toward M3.

## Board evidence 2026-12-12: six repeat runs

Added after the repeat runs. The text above keeps its original reasoning (read from source or inferred, on one run); the superseded 20 us claims there are marked **[superseded]** and point here. The figures below are quoted from the [link-probe repeat report](am62p-r5f-link-probe-repeat-run-report-2026-12-12.md), not re-measured for this note. The probe's hardware layer is a stub: none of this is a display result and none of it counts toward M3.

What the six runs showed (observed 2026-12-12): all six printed `RESULT PASS`; scene 10 had a mid-write in 6 of 6 runs; the mid-write counts per run were 1, 3, 3, 2, 2 and 3, 14 frames in total, all in the fine range at offsets 15930, 15940 and 15950 us (15930 us in 3 runs, 15940 us in 6 runs, 15950 us in 5 runs). Runs 2, 3 and 6 had three adjacent hit offsets (15930 to 15950 us); their boundary (first `before`) was 15960 us. Runs 4 and 5 had two (15940 and 15950 us), run 1 had one (15940 us, boundary 15950 us). Every mid-write `SWEEP` line ended `ok` (observed 2026-12-12).

Against the "What would contradict the explanation" list:

| Item | Result | Tag |
| --- | --- | --- |
| 1. Hit far from the boundary (more than about 20 us) | **Contradicted.** No coarse hit, but in runs 2, 3 and 6 the lowest hit (15930 us) is 30 us below the boundary (15960 us). Runs 1, 4 and 5 are within 20 us | observed 2026-12-12 |
| 2. More than two hits in a run, or non-adjacent hits | **Contradicted** on the first condition: runs 2, 3 and 6 have three hits. They are adjacent, so the second condition is not met | observed 2026-12-12 |
| 3. Order not `dropped`, `mid-write`, `before`, or no change | **Supported:** every run reads in that order by rising offset | observed 2026-12-12 |
| 4. A hit with a `FAIL` | **Supported:** all 14 hit `SWEEP` lines end `ok` | observed 2026-12-12 |
| 5. Hit with `irq_lock` held across the window | Not tested: it needs a probe change | not measured: no such probe was run |
| 6. Same hit offset in every run | Not seen as a set (three distinct sets in six runs). 15940 us is a hit in all six runs and 15950 us in five. This is the one item the cross-run check flags to look at, and the note already calls it weak | observed 2026-12-12 |

What this means: the contradiction of items 1 and 2 is the window bound. The note's "W is at most about 20 us" and "about zero, one or two `mid-write` offsets" came from one run and do not hold: three runs have three hit offsets. The cause is **not explained yet**. The report states that these runs cannot separate a window wider than 20 us on the 10 us grid from a vsync phase that moves between steps within a run (observed 2026-12-12, in the report). The ordering of the three outcomes and the position of the hits just below the boundary are consistent with the note (items 3 and 4 supported).

### Source-read and inferred claims to revisit

These claims are kept above as written. They need revisiting against the six runs; none is re-read from source for this section.

- "W is at most about 20 us, and more than 0" and "`T_v` lies in (15950, 15960] us after `t0`" (section "Which offsets near 16000 us make it likelier"): the first is contradicted by runs 2, 3 and 6. The second holds for the 2026-12-12 run; the boundary was 15950 us in run 1 and 15960 us in runs 2 to 6 (observed 2026-12-12).
- "A run has about zero, one or two `mid-write` offsets": runs 2, 3 and 6 have three.
- "`mid-write` sits on exactly one 10 us step" (section "The observation"): true of the 2026-12-12 run only, not of the repeats.
- "The window is as wide as W only" and "within about 20 us of the boundary" (contradiction items 1 and 2, and "What five or more repeat runs would tell"): the bound of 20 us (inferred) needs replacing by the observed spread, or by a measurement of W.
- "A jittery wake-up moves `T_v` from run to run and moves the offset of the hit with it": still open. The hit sets differ between runs (observed 2026-12-12), but a window wider than the grid would also explain that. Not explained yet.
- "How much the boundary moves": the repeat gives a direct reading of 15950 or 15960 us across seven runs including the first (observed 2026-12-12). What produces the 10 us spread: not explained yet.
- The segment a and b account of the window (steps 1 to 6 and "The window"): not contradicted by these runs, and not tested by them either. Whether segments a and b can add up to more than 20 us is not measured: nothing timed `ce_present` or the stub write.

Still not measured: the length of W in microseconds (it needs the cycle counter read inside the window), the wake-up latency and timer jitter, a per-offset probability, the display, real DMA-done or vsync interrupts, and anything that would count toward M3.
