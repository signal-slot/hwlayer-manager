# rt1170-elcdif-underflow-report.py

Reads one raw console log of
[`tests/board/rt1170_elcdif_underflow_probe`](../tests/board/rt1170_elcdif_underflow_probe/README.md),
checks it and prints, as Markdown, the run facts, the calibration values, one
table per part and the reading that the app's README, "Reading the outcomes",
gives for each part. Python standard library only.

```sh
python3 -I scripts/rt1170-elcdif-underflow-report.py --date 2026-12-31 console.log
```

`--date` is the date of the run; the log carries none.

**Portability and timing evidence only.** It never counts toward M1 to M3 and
does not choose the M3-06 third target.

## Input

One run per log. CR, LF and CR LF line ends are accepted. NUL bytes and ANSI
colour sequences are removed, anything before a line's first `ELCDIF-UF` (a time
stamp, a log prefix, serial noise) and unprintable bytes at its end are dropped,
and lines without `ELCDIF-UF` are ignored. A line with it must be one the app
prints, complete. The `ELCDIF-UF-BOOT` line may be missing.

## Output

1. **Run facts** and **calibration**. Buffer addresses and device names are not
   printed; `CUR_BUF` and `NEXT_BUF` are shown as `a`, `b`, `address 0` or `?`.
2. **Parts 1 to 5**, in numeric order (the app runs 1, 2, 5, 3, 4): a table and
   the reading. Parts 2 and 3 have one row per delay and one for all; part 4 one
   row per position in the sequence.

Where a part gives no answer the reading says **Not settled**. That includes an
injection that had no effect or was never tried (parts 3 and 4), no natural
underflow (part 5), a part 2 without a control free of early returns (parts 3
and 4), and any mix of results for which the app's README gives no reading.

### Choices of this script

The app's README gives the readings in words. These are the script's:

| Reading | Test |
|---|---|
| Part 1, "counted trials" | locked, no underflow seen, frame-done enable clear |
| Part 1, "`uf_seen` or `unlocked` in most trials" | more than half of all trials |
| Parts 1 and 3, "the path does not exist" | part 1 reads "(a) does not hold", an injection of part 3 ran, no trial line of parts 3, 4 or 5 (counted in the summaries or not) has an early return, and no injection of part 3 or 4 that ran found the frame-done flag pending; part 3 also needs `used` above 0 and part 2 without early returns |
| Part 3, "the path exists" | `fd1` above 0, all of them not latched, `fd0_not_latched` = 0, part 2 without early returns, and part 1 not "(a) does not hold"; a flag pending against that reading of part 1 is reported as a contradiction |
| Part 4, `follow-short`, second write judged by its duration | it returned early if `dur_ns` + `T`/16 is below `to_boundary_ns` |
| Part 5, "No underflow was seen" | `cb_writes=0`, the count of the driver's handler, and `underflow_writes=0`. The second alone would miss underflows during the D-cache clean of `display_write`. Only the second above 0 is a contradiction: not settled |
| Part 5, "the path exists on real hardware events" | an early return, a line with `cb_wait` above 0 before the first one, part 2 without early returns, `locked=1`, and part 1 not "(a) does not hold" |

## Checks and exit codes

- 0: report printed. `status=ok` only means that every part ran.
- 1: the log is refused; the reason goes to stderr and nothing to stdout:
  - no header, no `ELCDIF-UF-DONE`, a status other than `ok`, `errors` other
    than 0, or an `ELCDIF-UF-ERROR` line;
  - a missing information, calibration, summary or injection line;
  - a malformed or cut line;
  - a second run in the log (a second `ELCDIF-UF-BOOT` or header, a repeated
    line, lines after `ELCDIF-UF-DONE`);
  - trial lines of a part missing, doubled or out of order against its
    `SUMMARY` line and the header's sizes;
  - `cases` of the `DONE` line other than the number of trials (one per `FLAG`,
    `DELAY` and `NATURAL` line, one per follow-on sequence);
  - a `SUMMARY` or `INJECTION` value other than the one recomputed from the
    trial lines.
- 2: usage error, or the log cannot be read.

It also refuses (exit 1) values that the app's code rules out:

- `ready=0` with `status=ok`; `bytes` other than two per pixel of `output`;
  `period_ns_from_root` times `lcdif_root_hz` outside one to two times the
  pixels of `output`; `settled calls` other than 8;
- `clean_ns` min, median, max out of order or a median not below `T`;
  calibration `calls` other than 120, `ns` min, median, max out of order, an
  `irregular` that does not go with min and max, or more than 12 for
  `buffers=same`; `period_ns` other than the `ns_median` of `buffers=same`;
  a `latch_frames` that does not go with the `ns_median` of `buffers=other`;
- in the trial lines: a `wait_ns` shorter than the app waits; a `dur_ns` below
  half of `clean_ns_min` (`display_write` cleans the buffer first); in part 2
  and 3 an `entry_ns` before `delay8`, or `entry_ns` and `to_boundary_ns` that
  do not add up to a multiple of `T`; in part 4 the same for the sum of the
  `gap_ns` and `dur_ns` of a sequence;
- a part 5 `ms` shorter than its writes and waits; an `uptime_ms` at the end too
  soon after the one at the start; fewer `calls` than the writes with a line.

These rest on the app's own arithmetic, not on how the controller behaves.

Not recomputed, because the trial lines do not hold it: `locked` of the natural
part, and its `ms` beyond the lower bound above. `before_boundary` is checked to
within 3 ns per call, because the times in the lines are rounded.
[`rt1170-elcdif-underflow-log-damage-README.md`](rt1170-elcdif-underflow-log-damage-README.md)
lists the damage that stays unnoticed.

A log of the app from before it had the callback (no `cb_...` fields) is refused
as malformed: it cannot show an underflow during the clean.

## Test

```sh
sh scripts/rt1170-elcdif-underflow-report.test.sh
```

**The test's logs are synthetic**: every figure in them is made up, none is a
board log or a measurement. The test reads the `printk` formats from the app's
`src/main.c`, fails if one differs from those the report was written for, and
writes its logs through them. It also checks the constants and conditions of the
source that the report repeats.
