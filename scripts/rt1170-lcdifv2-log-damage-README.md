# rt1170-lcdifv2-log-damage.test.sh

A serial console can lose, double, reorder or cut lines. This test damages a
complete log of
[`rt1170_lcdifv2_latch_probe`](../tests/board/rt1170_lcdifv2_latch_probe/README.md),
one damage per copy, and checks that
[`rt1170-lcdifv2-report.py`](rt1170-lcdifv2-report-README.md) either refuses the
copy (exit 1, a reason on stderr, nothing on stdout) or prints exactly what it
prints for the whole log.

```sh
sh scripts/rt1170-lcdifv2-log-damage.test.sh          # well under two minutes
sh scripts/rt1170-lcdifv2-log-damage.test.sh --list   # also each copy within a limit
```

Python standard library only.

**The input is an emulator's log, not a board's.** Nothing here says anything
about hardware.

## Input

The newest
[`qemu-run-*.txt`](../tests/board/mps2_an500_lcdifv2_latch_probe/) of the
emulated probe, in four forms:

| Form | What it is |
|---|---|
| `calls` | the log as committed |
| `nocalls` | without its `LCDIFV2-CALL` lines |
| `late` | **made up** from it: every load after the return, so that `set_last_ns` and `clear_first_ns` have values and the report lists single calls |
| `late-nocalls` | `late` without its `LCDIFV2-CALL` lines |

## Damage

For every line with `LCDIFV2-`:

- removed; doubled; swapped with the next line;
- cut at its middle, with the line end kept, and with it lost (the next line
  follows on the same one);
- one digit of one number removed: for each number of the line, its first digit
  in one copy and its last in another.

Not tried: two damages in one log, bytes lost elsewhere inside a line, a digit
changed, a digit other than the first or last.

## Known limits

No removed, doubled, swapped or cut line changes the report. These lost digits
can, with exit 0. The list is `LIMITS` in `rt1170-lcdifv2-log-damage.py`.

| Line | Field | Why it cannot be noticed |
|---|---|---|
| `PROBE` | `board` | a name; nothing repeats it |
| `PROBE` | `period_ns_computed` | from the devicetree clock, which no line prints |
| `PROBE` | `core_hz`, without CALL lines | only `dur_ns` of a CALL line, with its two counter values, repeats it |
| `INFO dsi_dpi` | `dsi_dpi_root_hz_before` | nothing repeats it |
| `INFO at=` | `uptime_ms` | only "the end is not before the start" is checked |
| `INFO calls=` | `calls` | only a lower bound (one anchor call per measured one); a run with many anchor retries can lose a digit and stay above it. Not seen with this log |
| `CAL clean_ns` | any of the three | only their order and "median at most half of T"; a smaller `min` keeps both |
| `CAL calls=` | `irregular`, `t_ns_min`, `t_ns_max` | when `irregular` is not 0, the count and the two extremes are not repeated. Not seen with this log (`irregular=0`) |
| `CALL` | `set_last_ns`, `clear_first_ns` | the `POINT` line repeats only the extremes of `clear_first_ns` and nothing repeats `set_last_ns`; they feed the spans of cases B and C and the selection of case A. Only `set_last_ns` <= `clear_first_ns` is checked |
| `POINT`, without CALL lines | `dur_ns`, `phase_ns` and `clear_first_ns` ranges | only `min` <= `max`; the calls they sum up are not in the log |
| `POINT`, without CALL lines | `vs_blank_before`, `sle_ret`, `sle_frame`, `sle_cleared` | only "at most `n`", and `sle_cleared` 0 exactly when there is no `clear_first_ns`. With this log's 3 repeats they are one digit, whose loss is refused |

The larger limit is therefore the log **without** CALL lines
(`CONFIG_LCDIFV2_PROBE_PRINT_CALLS=n`): keep the CALL lines.

## Checks this test added to the reader

Beyond those in the reader's README, it now refuses a log where:

- `panel` does not give the `bytes` of the buffers;
- `dsi_dpi_root_hz` is not `lcdifv2_root_hz`;
- `period_ns_from_root` is more than 10 % from `htotal` x `vtotal` at
  `lcdifv2_root_hz` (the app computes it exactly; the bound is wide for the
  made-up figures of `rt1170-log-pipeline.test.sh`);
- the calibration's `calls` or `tol_ns` are not the app's, a `min`, `median`,
  `max` are out of order, or `irregular` does not go with them;
- the totals' `calls` is below what the points need, or `at=end` is before
  `at=start`;
- the delay points are not the app's 18, in eighths of `t_ns_median`;
- `sle_cleared` does not go with the `clear_first_ns` range;
- in a CALL line, `dur_ns` does not follow from `entry_cyc`, `ret_cyc` and
  `core_hz`, `pos` does not go with `phase_ns`, or `set_last_ns` is after
  `clear_first_ns`;
- in a call that the report lists by itself, `phase_ns` does not follow from
  `entry_ns`, `dur_ns`, `boundary` and `t_ns_median`.
