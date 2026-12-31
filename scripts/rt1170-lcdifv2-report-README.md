# rt1170-lcdifv2-report.py

Reads one raw console log of
[`tests/board/rt1170_lcdifv2_latch_probe`](../tests/board/rt1170_lcdifv2_latch_probe/README.md),
checks it and prints, as Markdown, the run facts, one table per sweep and what
the app's README, "Reading the cases", tells the reader to look at. Python
standard library only.

```sh
python3 -I scripts/rt1170-lcdifv2-report.py --date 2026-12-31 console.log
```

`--date` is the date of the run; the log carries none.

**Portability and timing evidence only.** It never counts toward M1 to M3 and
does not choose the M3-06 third target.

## Input

One run per log. CR, LF and CR LF line ends are accepted. NUL bytes and ANSI
colour sequences are removed, anything before a line's first `LCDIFV2-` (a time
stamp, a log prefix, serial noise) and unprintable bytes at its end are dropped,
and lines without `LCDIFV2-` are ignored. A line with it must be one the app
prints, complete; `LCDIFV2-ERROR` lines are not parsed further.

## Output

1. **Run facts:** board, panel, core and pixel clocks, the computed and the
   measured frame period, the D-cache clean time, sweep sizes, totals, uptimes.
2. **Delay sweep** and **phase sweep:** the `LCDIFV2-POINT` figures.
3. **Reading the cases.** The app prints no verdict, and neither does the
   report beyond what the app's README says. A return `at` a boundary is no
   proof of a correct wait, and `off=0` does not exclude case A. Case D is
   excluded by reading the driver; the log is not read for it.
   - **A** (phase sweep): whether the sweep crossed the blanking start, whether
     inside the fine part, and the calls whose `clear_first_ns` stands out.
   - **B** (delay sweep, points of one period and more): `vs_blank_before`,
     `off` returns, those that returned without waiting, and the `off` returns
     with `vs_blank_before=0`, one by one.
   - **C** (`at` returns of the delay sweep): how many calls fit each of the
     README's readings of `SHADOW_LOAD_EN`, with `set_last_ns` and
     `clear_first_ns`. Left out if no delay call returned `at`.

### Thresholds of this script

The app's README gives these readings in words. The numbers are the script's:

| Reading | Test |
|---|---|
| The sweep crossed, "`dur_ns` grows by about `T`" | `dur_ns_min` goes from below to above clean time + `T/2` between neighbouring points |
| The sweep crossed, "`phase_ns` follows `at_ns`" | after a point with `phase_ns_min` within 5 us of 0: a short call with `phase_ns_min` above 5 us and within 10 us of `at_ns` |
| `clear_first_ns` "near `T`" with "a much smaller value" beside it | within `T/4` of `T`, while the median of the other calls of this and the neighbouring points is below `T/2` |
| "`dur_ns` close to the clean time" | at most the median clean time + 5 us |

With the second sign only the first point that shows it is named: within 5 us
of a boundary it cannot show.

### Without CALL lines

A log with no `LCDIFV2-CALL` line (`CONFIG_LCDIFV2_PROBE_PRINT_CALLS=n`) is
reported from the `LCDIFV2-POINT` lines alone, and the report says so. The
header does not name the option, so a log that lost every CALL line looks the
same. Counts are then not checked, single calls cannot be listed, case A uses
the point ranges, and case C lists only the points whose returns are all `at`.

## Checks and exit codes

- 0: report printed. `status=ok` only means that every point was run.
- 1: the log is refused; the reason goes to stderr and nothing to stdout:
  - no header, no `LCDIFV2-DONE`, not `status=ok`, or a `LCDIFV2-ERROR` line;
  - a missing information, calibration or totals line;
  - a malformed or cut line;
  - a second run in the log (repeated lines, lines after `LCDIFV2-DONE`);
  - a point or a call missing or doubled against the header's points and
    repeats, or phase points that are not the app's sequence;
  - with CALL lines: a `LCDIFV2-POINT` count or range that differs from the one
    recomputed from them;
  - `off_returns` of the totals line that differs from the points' sum.
- 2: usage error, or the log cannot be read.

A line cut inside its last number can still look complete. A CALL or POINT
range that no longer agrees is refused; otherwise it goes unnoticed.

## Test

```sh
sh scripts/rt1170-lcdifv2-report.test.sh
```

**The test's logs are synthetic**: every figure in them is made up, none is a
board log or a measurement. The test reads the `printk` formats from the app's
`src/main.c`, fails if one differs from those the report was written for, and
writes its logs through them.
