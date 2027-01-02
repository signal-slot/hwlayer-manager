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
    --latch latch.log 2027-01-11 --vsync vsync.log 2027-01-11 > scenarios.json
python3 -I scripts/precomposition-budget.py scenarios.json
```

(The names and dates are examples.) Python standard library only.

| Argument | Meaning |
|---|---|
| `--blend`, `--producer`, `--engine`, `--frame`, `--latch`, `--vsync`, each `LOG DATE` | Raw console log of that app, one run per file, and the day of the run. Each is optional. Repeat one for several runs **of the same day**: a term carries one date |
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

The two families share only `T`, `g` and `d`. A missing log is never replaced by
a figure of the other family.

## Terms and sources

| Term | `frame bench` scenarios | `separate benches` scenarios | Why this source |
|---|---|---|---|
| `T` | vsync probe, `mean_ns` (or `--period-from latch`: `LATCH-CAL t_ns_median`) | the same | The probe made for it. The mean, because the median is one of the two lengths when the interval alternates. `mean_ns` of `VSYNC-NEAREST` is checked against `VSYNC-PARITY`, and that line against `VSYNC-CYCLES`. The latch probe's log has no such mean: **its median can be one of two alternating lengths** |
| `g` | latch probe, `LATCH-RESULT` of the finest pass, `LATCH-CAL irq_latency_ns`, `poll_gap_ns_max`, `LATCH-INFO store_ns_max` | the same | The only app that looks for the latch point. Maximum: `g` of [`rt1170-latch-report.py`](rt1170-latch-report-README.md), the safe side. Minimum: the near end of its widened window |
| `d` | not measured | not measured | No app times latch to engine. `irq_latency_ns` is only its first part, and the polls in the span `rest` of the frame bench follow a fake latch |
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
    `d` has to be counted from the latch too, not from the event.
  - Without a widened window (an old log, or no interrupt latency) the lower end
    is 0.
  - If any run has no latch window, `g` is not measured: the other runs would
    hide that the latch point was not found.
- A figure from a log is `observed` with the date given for that log, also where
  the script added two spans or took the ends of a window. The zeros are
  `inferred`, and appear only with the log they rest on.
- Notes go to stderr: an unused log, a `g` without a full window,
  `underflow_events` above 0, a frame interval that alternates, late intervals
  that move the mean. **Read them before quoting a figure.**

## Refusals

Exit 1, reason on stderr, nothing on stdout:

- a log that its report script refuses
  ([blend](rt1170-blend-bench-report-README.md),
  [engine and producer](rt1170-engine-producer-report-README.md),
  [frame](rt1170-frame-bench-report-README.md),
  [latch](rt1170-latch-report-README.md),
  [vsync](rt1170-vsync-report-README.md)): the same parse and check functions run
  here. So a vsync log without the `VSYNC-PARITY` line is refused;
- a board that is not `mimxrt1170_evk[@<rev>]/mimxrt1176/cm7`, unless
  `--test-logs` is given; a log that names no board, always;
- logs of two boards or revisions in one call, with `--test-logs` too;
- latch and vsync logs of different panels, or not 720x1280, or with frame
  periods more than 1 % apart;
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

The script cannot check that a date is true, or that the two runs of one option
are not the same file.

## Test

```sh
sh scripts/rt1170-budget-scenarios.test.sh
```

It reads the committed logs of the emulated apps through `--test-logs`, and
synthetic RT1170 logs made from them with invented figures. None is a board log.
