# rt1170-elcdif-underflow-log-damage.test.sh

A serial console can lose, double, reorder or cut lines. This test damages
complete logs of
[`rt1170_elcdif_underflow_probe`](../tests/board/rt1170_elcdif_underflow_probe/README.md),
one damage per copy, and checks that
[`rt1170-elcdif-underflow-report.py`](rt1170-elcdif-underflow-report-README.md)
either refuses the copy (exit 1, a reason on stderr, nothing on stdout) or prints
exactly what it prints for the whole log.

```sh
sh scripts/rt1170-elcdif-underflow-log-damage.test.sh          # a few seconds on 8 or more cores
sh scripts/rt1170-elcdif-underflow-log-damage.test.sh --list   # also each copy within a limit
```

Python standard library only.

**No input is a board's log.** Nothing here says anything about hardware.

## Input

| Form | What it is |
|---|---|
| `plain` | **synthetic**, written through the `printk` formats of the app's `src/main.c`: no real underflow |
| `underflow` | **synthetic**: underflows in part 5, during the D-cache clean (`cb_call`) and in the wait (`cb_wait`), some counts of two digits, and an early return after one; a `display_blanking_off` line, an irregular calibration interval and one trial not in step |
| `qemu` | the newest [`qemu-run-*.txt`](../tests/board/mps2_an500_elcdif_underflow_probe/) of the emulated probe |

## Damage

For every line with `ELCDIF-UF`:

- removed; doubled; swapped with the next line;
- cut at its middle, with the line end kept, and with it lost (the next line
  follows on the same one);
- one digit of one number removed: for each number of the line, its first digit
  in one copy and its last in another. A cut inside the last number of a line is
  the second of these.

Not tried: two damages in one log, bytes lost elsewhere inside a line, a digit
changed, a digit other than the first or last.

## Known limits

No doubled, swapped or cut line changes the report, and the only removed line
that does is `display_blanking_off`. No limit changes a word of a reading: the
test compares the readings with their digits masked, so the early-return
verdicts and the underflow counts cannot change within one. Figures quoted in a
reading (the clean time in part 3) can.

The list is `LIMITS` in `rt1170-elcdif-underflow-log-damage.py`. All of these
exit 0 with a changed report.

| Line | Damage | Why it cannot be noticed |
|---|---|---|
| `PROBE` | a digit of `board` or `panel` | names; nothing repeats them |
| `INFO core_hz=` | a digit of `core_hz` | every time is printed in ns; no line repeats the core clock |
| `INFO display_blanking_off` | the line removed | the app prints it only when the call failed, so its absence is a normal log; the report then says "no line (returned 0)" |
| `INFO display_blanking_off` | a digit of the return code | nothing repeats it |
| `INFO at=start` | a digit of `uptime_ms` | an earlier start still leaves room for the trials |
| `CAL clean_ns_min=` | a digit of `clean_ns_min` | a smaller minimum keeps the order. It also lowers the bound on `dur_ns` |
| `CAL buffers=` | a digit of `ns_min`, or of `irregular`, when `irregular` is not 0 | the count and the extremes are not repeated |
| `FOLLOW gap=short`, `seq=4` | a digit of `dur_ns` | the last write of a sequence: no later `gap_ns` or `to_boundary_ns` depends on it, and the `SUMMARY` line holds no duration of part 4 |

Possible in another log, although no copy of these three changes the report:

| Line | Damage | Why it cannot be noticed |
|---|---|---|
| `CAL clean_ns_min=` | a digit of `clean_ns_median` or `clean_ns_max` | only their order and "median below `T`" |
| `CAL buffers=` | a digit of `ns_max`, when `irregular` is not 0 | as `ns_min` |
| `DELAY` | a digit of `dur_ns` | the `SUMMARY` line repeats only the extremes of each kind; a value that stays within them and above half of `clean_ns_min` changes the range of its delay unseen. With `rep` of 20 most values are not extremes |
| `FOLLOW gap=long`, `seq=4` | a digit of `dur_ns` | as `gap=short` |
| `SUMMARY part=natural` | a digit of `ms` | only a lower bound, the writes and waits of the part; a run that spent much longer between them can lose a digit and stay above it |
| `INFO at=end` | a digit of `uptime_ms` or `calls` | only lower bounds: the time of the trials, and one write per trial line. A run with a long wait at some point, or many writes to get in step, can stay above them |
| `PROBE` | a digit of `<frames>` in `flag=<repeats>x<frames>_frames`, with 10 or more | `wait_ns` only bounds it from above |

The `dur_ns` of a `NATURAL` line is not among these: the report prints only the
shortest and the longest, and the `SUMMARY` line repeats both.
