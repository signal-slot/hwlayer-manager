# rt1170-event-delay-report.py

Reads one raw console log of
[`tests/board/rt1170_event_delay`](../tests/board/rt1170_event_delay/README.md),
checks it and prints a Markdown report. Python standard library only.

```sh
python3 -I scripts/rt1170-event-delay-report.py --date YYYY-MM-DD console.log
```

`--date` is the date of the run; the log carries none.

**Timing and portability evidence only.** It never counts toward M1 to M3 and
does not choose the M3-06 third target.

## Emulated logs: no figures

**An emulator's cycle counts are not timing evidence.** For a board other than
`mimxrt1170_evk[@rev]/mimxrt1176/cm7` the report is titled
`NOT AN RT1170 RESULT` and prints no clock, cycle count or time, only the
counts that show which paths ran. The logs of
[`mps2_an500_event_delay`](../tests/board/mps2_an500_event_delay/README.md) are
such logs. All checks below apply to them too.

## Output

- board, output size, frames, core and LCDIF clock, caches, polling period;
- per case: `late`, `empty_wakes`, `inside_poll` and `underflows`;
- per case and span: minimum, median and maximum in microseconds and cycles.

**The times count from the frame-done handler, not from the latch.** The offset
between the two is not in this log; the app's README says how to add it, and how
not to count it twice. `event_to_handler_at_most` is an upper bound only.

If the frame interval is so close to a multiple of the polling period that the
event does not pass once through the whole period during the case, the report
says so: the `poll` waits are then a part of the possible range.

Underflows do not refuse a log; the report states them above the figures.

## Input

One run per log. CR, LF and CR LF line ends are accepted. NUL bytes and ANSI
colour sequences are removed; what comes before the app's text on a line (a time
stamp, serial noise) and unprintable bytes at its end are dropped; other lines
are ignored. Every line of a good run must be there once, complete and in the
app's order. Optional are `EVENT-DELAY-BOOT`, printed before the 45 s wait, and
`display_blanking_off returned`.

## Checks

| Line | Check |
|---|---|
| `EVENT-DELAY v1` | 100 to 2000 frames, 4 warm-up frames, overlay half the output |
| `CLOCK` | `hz` is the M7 root, or the system clock if that reads 0; not 0 |
| `CACHE` | `dcache` and `icache` as bits 16 and 17 of `ccr` |
| `DWT` | the counter is there, enabled, and counted |
| `EVENT-DELAY-POLL` | `ticks` and `period_ns` recomputed |
| `EVENT-DELAY-RUN` | `rounds` not 0; `late` and `inside_poll` at most `frames`; the minimum, median and maximum of `handler_to_thread` are 0 exactly where `inside_poll` zero samples put them; `late` is 0 exactly when no latch took longer than a frame (to 1 %, and not checked with underflows) |
| `EVENT-DELAY-CASE` | `count` as the header; min, median, max in order; each ns value recomputed from its cycles; no span but `handler_to_thread` is 0 |
| `handler_to_engine` | each value within what the two parts allow, since it is their sum frame by frame |
| uptimes | the time between them holds the measured frame intervals, and is not longer than the cycle values can account for |
| `EVENT-DELAY-DONE` | `status=ok`, 3 cases, 0 errors |

A wrong digit in any figure of an `EVENT-DELAY-CASE` line is always noticed; the
test tries each one. **Not noticed**, because no other line determines them:
damage to `rounds`, `empty_wakes`, `underflows`, `lcdif_root_hz`, `lsr`,
`read_overhead_cycles`, the stack values, a small change of an uptime, and a
`late` or `inside_poll` that is wrong but still not 0 (for `inside_poll`: and on
the same side of half the frames). Nor a few other things that
[`rt1170-event-delay-log-damage.test.sh`](rt1170-event-delay-log-damage-README.md)
finds; its README has the full list.

## Exit codes

- 0: report printed.
- 1: the log is refused; the reason, with the line number where a line is at
  fault, goes to stderr and nothing to stdout. An `EVENT-DELAY-ERROR` line, such
  as a stopped cycle counter, is given before any other reason.
- 2: usage error, or the log cannot be read.

## Test

```sh
sh scripts/rt1170-event-delay-report.test.sh
```

**The hand-written logs of the test are synthetic.** It fails if a `printk`
format of the app's `src/main.c` differs from those the report was written for.
Its real inputs are the two committed logs of **emulated** runs. For those it
also checks that the app's values lie between the true times that the
simulation printed (`EMU-TRUTH`).
