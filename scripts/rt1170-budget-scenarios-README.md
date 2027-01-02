# rt1170-budget-scenarios.py

Reads console logs of the RT1170 apps and prints the JSON that
[`precomposition-budget.py`](precomposition-budget-README.md) takes, so that no
figure is copied by hand. The terms are those of
[`docs/precomposition-latch-budget.md`](../docs/precomposition-latch-budget.md) §2.

**Portability and timing evidence only.** It never counts toward M1 to M3 and
does not choose the M3-06 third target. No board log has been read yet
(2027-01-01), and nothing here says whether the blend fits.

```sh
python3 -I scripts/rt1170-budget-scenarios.py \
    --blend blend-bench-720.log 2027-01-10 --producer producer.log 2027-01-10 \
    --engine engine.log 2027-01-10 --frame frame.log 2027-01-10 \
    --latch latch.log 2027-01-11 --vsync vsync.log 2027-01-11 \
    --event-delay event-delay.log 2027-01-12 > scenarios.json
python3 -I scripts/precomposition-budget.py scenarios.json
```

(The names and dates are examples.) Python standard library only.

| Argument | Meaning |
|---|---|
| `--blend`, `--producer`, `--engine`, `--frame`, `--latch`, `--vsync`, `--event-delay`, each `LOG DATE` | Raw console log of that app, one run per file, and the day of the run. Each is optional. Repeat one for several runs **of the same day**: a term carries one date |
| `--period-from vsync\|latch` | The log that gives `T`; default `vsync`. There is no silent change to the other one |
| `--test-logs` | For tests: accept logs of other boards. Every scenario name then starts with `TEST INPUT, NOT AN RT1170 RESULT:` |

**The blend log must be of the 720x1280 build**
(`CONFIG_BLEND_BENCH_OUTPUT_720X1280=y`). The default 1920x1080 build has no
360x640 case: its log gives a note on stderr and no `t_blend`.

## Scenarios

Eleven, always in the same order: a 360x640 overlay (the A1-A6 rule) on the
720x1280 panel, `"producer": "released"`, `"one_cpu": true`. Two buffers and one
core are what the apps have.

- **`frame bench`**, 2: `opaque` and `premul100`, `gradient` redraw. All times but
  `T` and `g` are of the `+draw_clean` cases, whose steps run in sequence. Each
  step finds the caches as a real frame leaves them.
- **`separate benches`**, 9: redraw `fill`, `gradient` or `memcpy`, overlay
  `opaque`, `premul100` or `premul25`. They cover what the frame bench does not.

With a `d`, every name also says which delivery path it is of and from where it
counts, for example `d: client woken by the frame-done handler, counted from the
frame-done flag`; the budget script's terms have no field for a source.

The two families share only `T`, `g` and `d`. A missing log is never replaced by
a figure of the other family.

## Terms and sources

| Term | `frame bench` scenarios | `separate benches` scenarios | Why this source |
|---|---|---|---|
| `T` | vsync probe, `mean_ns` (or `--period-from latch`: `LATCH-CAL t_ns_median`) | the same | The probe made for it. The mean, because the median is one of the two lengths when the interval alternates. `mean_ns` of `VSYNC-NEAREST` is checked against `VSYNC-PARITY`, and that line against `VSYNC-CYCLES`. The latch probe's log has no such mean: **its median can be one of two alternating lengths** |
| `g` | latch probe, `LATCH-RESULT` of the finest pass, `LATCH-CAL irq_latency_ns`, `poll_gap_ns_max`, `LATCH-INFO store_ns_max` | the same | The only app that looks for the latch point. Maximum: `g` of [`rt1170-latch-report.py`](rt1170-latch-report-README.md), the safe side. Minimum: the near end of its widened window |
| `d` | event-delay app, case `woken`: `handler_to_engine`, and `event_to_handler_at_most` where it applies; the latch log says from where to count | the same | The only app that times it. See [How `d`, `g` and `T` fit together](#how-d-g-and-t-fit-together). Not measured without `--event-delay` |
| `r` | not given | not given | `released` means `r = d + p` |
| `p` | frame bench, spans `draw` + `draw_clean` | producer bench, `<op>-720x1280-sdram-draw+clean` | The display is not coherent with the cache, so the producer has to clean all of D. The whole redraw and its clean are `p`, in one place |
| `e` | span `before_blend` | engine bench, span `before_blend`, from the minimum of `composed-present` (warm) to the maximum of `composed-present-cold` | Planning and checks up to the blender's entry. After a real blend the caches are probably between warm and cold (inferred, the app's README) |
| `m_pre` | 0, inferred | 0, inferred | The CPU writes every source, so nothing is invalidated or mapped, and the apps do no such work |
| `t_blend` | span `blend` | blend bench, `360x640-<kind>-blend+sync` | The exact size, in SDRAM. In the separate benches blend and clean come from one reading, so the clean needs no subtraction and no scaling |
| `m_post` | span `clean` | 0, inferred: **the clean is inside `t_blend`** | Counted once in each family |
| `c` | span `after_blend` | engine bench, span `blend_to_commit`, warm minimum to cold maximum | The engine's part only. **No real backend exists**, so its commit is missing; every scenario name says so |

Not read:

- **sync bench:** its overlays are 960x540 and 256x256. For 360x640 its clean
  would have to be scaled, and it is already in `blend+sync` and in `clean`.
- **`path=blend`, `draw` and `draw+clean-all` cases:** the first two leave out a
  clean that the display needs. The last would clean the whole cache before the
  blend, another design than the frame bench's.
- **`composed-validate`:** a client that validates separately adds it to `e`.
  These scenarios are for a client that only presents.
- **Engine spans `blender` and `rest`, frame span `rest`:** the cost of the
  timestamps, and work after the commit callback. So the one-CPU condition
  leaves a little engine work out.

What looks like double work but is not: the rows under the overlay are cleaned by
the producer and again after the blend. Both happen, as in the frame bench.

## How `d`, `g` and `T` fit together

The budget subtracts `g` and `d` from one period `T`, so both must be measured
from the same point of the frame. The event-delay app counts from the frame-done
**handler**, and its log does not say where the latch lies. So **`d` needs a latch
log too** (`--latch`). Three points matter: the frame-done flag, the handler (later
by the interrupt latency) and the latch. Write times of the latch log (`w_ns`) are
relative to the handler, negative before it.

| The latch log says | `T` runs from, `g` back from | `d` | Tag |
|---|---|---|---|
| `g` above 0: the window lies before the flag, or across it | flag | minimum of `handler_to_engine`, to its maximum **plus** the maximum of `event_to_handler_at_most` | `observed`, the event-delay date |
| `g` above 0, but no interrupt latency in any latch log: `g` is then relative to the handler | handler | `handler_to_engine` alone | `observed`, the event-delay date |
| `g` is 0: the whole window lies after the event | latch | minimum of `handler_to_engine` - (`first_no_next_w_ns` + `store_ns_max`), to its maximum - `last_all_next_w_ns` | `inferred`: joins two logs, perhaps of two days |

The `w_ns` figures are those of the finest pass.

**Why nothing is counted twice:**

- **Counted from the flag**, the time from the latch to the flag is already in
  `g`. So `d` leaves it out, and adds only the way from flag to handler. That way
  is known as an upper bound alone, so it adds 0 to the minimum.
- **Counted from the latch**, `g` is 0 and `d` holds the offset. The interrupt
  latency cancels out: the log's write times and `handler_to_engine` are both
  relative to the handler.
- Adding the offset to `d` while `g` is above 0 would subtract it twice.

**A window across the event** keeps the flag as its start. The part after the flag
is not credited (the lower end of `g` is 0), which is the safe side.

**The engine's report must come after the latch.** The app takes the frame event
as the latch. If the latch can come later than that (`first_no_next_w_ns` +
`store_ns_max` above 0), a note says that `d` holds only for a backend that looks
when the client asks, not in the handler. If it can come later than the smallest
`handler_to_engine`, the report may be before the latch, and `d` is not measured.

**`d` stays not measured**, with a note that says what is missing, and is never
set to 0, if there is no latch log, a latch run has no window or no
`store_ns_max`, or the report may be before the latch.

With several runs, each end is taken over all runs of both logs.

**Why the case `woken`.** In these scenarios one core draws, blends and presents,
then has nothing to do until the latch: the client can sleep until the handler
wakes it, and no blend runs at that moment.

- **`poll`** is a client that looks at fixed times. Its wait is up to about one
  polling period, a choice of the application and not a cost of the board.
- **`woken-blend`** has a blend running in another thread when the event comes.
  Here the blend ends before the commit. Its log also has no bound for the way from
  flag to handler.

If the log's report would warn that the `poll` waits cover only a part of their
range, a note says so: their maximum is no bound. `d` does not use them.

**Limits of this `d`:** mostly warm caches, while a real frame has just drawn and
blended, so the maximum is the longest one seen and not a worst case. A real
backend's own check is missing, as in `c`. The old buffer's release reaches the
client through one more `ce_poll_event`, which the app does not time.

## Ranges and tags

- **Costs** go from the lowest minimum to the highest maximum over all runs, so
  one log already gives a range. Where a term is a sum or joins warm and cold, the
  ends are added or joined, which can only widen it.
- **`T`** is a range only if the periods of several runs differ. If a vsync log
  shows an alternation, `T` is still the mean and a note gives the shorter
  length: a frame may have only that much time.
- **`g`** with several runs goes from the lowest near end to the highest `g`.
  - The budget takes no negative time, so an end after the frame-done event
    becomes 0. If the whole window lies after the event, `g` is 0, `inferred`: no
    write before the event came too late. `T` then runs from latch to latch, and
    `d` is counted from the latch too, not from the event.
  - Without a widened window (an old log, or no interrupt latency) the lower end
    is 0.
  - If any run has no latch window, `g` is not measured: the other runs would
    hide that the latch point was not found.
- A figure from a log is `observed` with the date given for that log, also where
  the script added two spans or took the ends of a window. A `d` counted from the
  latch is `inferred`. The zeros are `inferred`, and appear only with the log they
  rest on.
- Notes go to stderr: an unused log, a `g` without a full window,
  `underflow_events` above 0, a frame interval that alternates, late intervals
  that move the mean, and for the event-delay log a `d` that is not measured or
  holds for some backends only, `late` latches, underflows, and `poll` waits that
  cover a part of their range. **Read them before quoting a figure.**

## Refusals

Exit 1, reason on stderr, nothing on stdout:

- a log that its report script refuses
  ([blend](rt1170-blend-bench-report-README.md),
  [engine and producer](rt1170-engine-producer-report-README.md),
  [frame](rt1170-frame-bench-report-README.md),
  [latch](rt1170-latch-report-README.md),
  [vsync](rt1170-vsync-report-README.md),
  [event-delay](rt1170-event-delay-report-README.md)): the same parse and check functions run
  here. So a vsync log without the `VSYNC-PARITY` line is refused;
- a board that is not `mimxrt1170_evk[@<rev>]/mimxrt1176/cm7`, unless
  `--test-logs` is given; a log that names no board, always;
- logs of two boards or revisions in one call, with `--test-logs` too;
- latch and vsync logs of different panels; latch, vsync and event-delay logs not
  of 720x1280, or with frame periods more than 1 % apart. The period of an
  event-delay log is the median `frame_interval` of the case `woken`. **That log
  does not name its panel**, so a build for another panel shows only in the output
  size or the period;
- a log for `T` in which more than 1 % of the intervals are far from the median;
  in a vsync log that alternates, the intervals of the other parity do not count
  if the mean of that parity is itself more than 1 % from the median. The log does
  not give the parity of a far interval, so the script adds as many as the distance
  between the median and the mean of its own parity allows. Far intervals on both
  sides of the median that cancel out in that mean stay unseen;
- runs of one app on different days;
- a case or span that a term needs and the log lacks.

Exit 2: usage error, which includes a missing or impossible date, or a file that
cannot be read.

The event-delay median can be one of two alternating lengths, as the latch
probe's can. Next to a vsync log of such a display the 1 % rule may refuse it.

The script cannot check that a date is true, or that the two runs of one option
are not the same file.

## Test

```sh
sh scripts/rt1170-budget-scenarios.test.sh
```

It reads the committed logs of the emulated apps through `--test-logs`, and
synthetic RT1170 logs made from them with invented figures. None is a board log.
