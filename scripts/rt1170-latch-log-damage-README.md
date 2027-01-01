# rt1170-latch-log-damage.test.sh

A serial console can lose, double, reorder, cut or garble lines. This test
damages complete logs of
[`rt1170_latch_probe`](../tests/board/rt1170_latch_probe/README.md), one damage
per copy, and checks that
[`rt1170-latch-report.py`](rt1170-latch-report-README.md) either refuses the
copy (exit 1, a reason on stderr, nothing on stdout) or prints exactly what it
prints for the whole log.

```sh
sh scripts/rt1170-latch-log-damage.test.sh          # seconds
sh scripts/rt1170-latch-log-damage.test.sh --list   # also each copy within a limit
```

Python standard library only.

**The logs are synthetic.** Their line formats are read from the `printk` calls
of the app's `src/main.c`; every number is made up, and no log is kept. Nothing
here says anything about hardware.

## Logs

| Form | What it is |
|---|---|
| `full` | both passes, with trial and set-up lines, some offsets `mixed` or split |
| `notrials` | the same without `LATCH-TRIAL` lines (`CONFIG_LATCH_PROBE_PRINT_TRIALS=n`) |
| `nolatency` | `irq_latency_ns` unavailable, no set-up lines, `off_by_a_line` not 0 |
| `nofigure` | pass 1 gives no figure, pass 2 skipped |

## Damage

For every line with `LATCH-`:

- removed; doubled; swapped with the next line;
- cut at its middle, with the line end kept, and with it lost (the next line
  follows on the same one);
- the first or the last digit of one number removed, or raised by one (9
  becomes 0): each in its own copy, for every number of the line.

Then, for every check of the reader, one made-up damage that it must refuse for
that reason, so that the test fails when a check is removed. Some of these are
more than one damaged digit or line.

Not tried: two damages in one log, bytes lost elsewhere inside a line, a digit
other than the first or last, a digit changed by more than one.

## Known limits

No removed, doubled, swapped or cut line changes the report. The damaged digits
below can, with exit 0. The list is `LIMITS` in `rt1170-latch-log-damage.py`;
the test also fails if an entry there is no longer needed.

### In the latch figures

**Nothing in the log repeats these, so a garbled digit changes the figure and
nothing shows it.** Read them in the raw log, and compare several runs.

| Line and field | Figures it changes | Why it cannot be noticed |
|---|---|---|
| `CAL irq_latency_ns` | `g`, both ends of the window and of the widened window | one measurement, printed once |
| `CAL poll_gap_ns_max` | the near end of the widened window | only "above 0" |
| `INFO store_ns_max` | the near end of the widened window; "store max ns" | printed once; no trial line bounds it from below |

### In the frame period (`LATCH-CAL frames=`)

| Field | Why |
|---|---|
| `t_ns_median` | its last digits are below what `line_ns` resolves (about 1.3 µs on a 1312-line frame) |
| `t_ns_min`, `t_ns_max` | only their order; with `off_by_a_line=0` also "within a line of the median" |
| `off_by_a_line`, when not 0 | only "at most `frames`, and some time a line or more from the median" |
| `line_ns` | only `t_ns_median` / `vtotal` to a clock cycle and 2 ns. The report's `g` does not use it |

`g` and the window use no figure of this line.

### Elsewhere

| Line and field | Why |
|---|---|
| `PROBE board`, `panel`, `output` | nothing the reader reads repeats them |
| `INFO core_hz` | only "within 1 % of `sys_clock_hw_cycles_per_sec`" |
| `INFO underflow_events` | printed once |
| `SETUP write=` `ns` | printed once per write |
| `OFFSET disagree`, without TRIAL lines | only "at most `n`" (`cur_f1_b` too, which the report does not print) |
| `OFFSET w_ns_min`, `w_ns_max`, without TRIAL lines | only their order and "within 4 lines of the offset". The two that the `RESULT` line repeats, and so `g` and the window, are checked exactly |

With trial lines (the default), every figure of the `LATCH-OFFSET` lines,
including the `mixed` column and the write times, is recomputed from them:
**keep `CONFIG_LATCH_PROBE_PRINT_TRIALS=y`.**

## Older logs

A log without `LATCH-SEQ` and `LATCH-PARITY` lines (an app from before them) is
accepted without `core_hz`, `underflow_events` or `poll_gap_ns_max` lines, so
losing one of those lines from such a log goes unnoticed: the report then says
"not in the log" or gives no widened window. The logs of this test are all from
the current app.
