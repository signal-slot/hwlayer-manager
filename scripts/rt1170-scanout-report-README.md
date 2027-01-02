# rt1170-scanout-report.py

Reads one raw console log of
[`tests/board/rt1170_scanout_bench`](../tests/board/rt1170_scanout_bench/README.md),
checks it and prints a Markdown report. Python standard library only.

```sh
python3 -I scripts/rt1170-scanout-report.py --date YYYY-MM-DD console.log
```

`--date` is the date of the run; the log carries none.

**Timing and portability evidence only.** It never counts toward M1 to M3 and
does not choose the M3-06 third target.

## Emulated logs: no figures

**An emulator's cycle counts are not timing evidence.** For a board other than
`mimxrt1170_evk[@rev]/mimxrt1176/cm7` the report is titled
`NOT AN RT1170 RESULT` and prints no clock, cycle count, time or register, only
which cases ran and their underflow counts. The logs of
[`mps2_an500_scanout_bench`](../tests/board/mps2_an500_scanout_bench/README.md)
are such logs. All checks below apply to them too.

## Output

- **Before the figures:** what the app README's "How to read a result" says to
  look at first (below).
- **Run:** board, panel, buffer on screen, clocks, caches, measured and computed
  frame period.
- **SDRAM settings:** the SEMC clock root and the registers of `SCANOUT-BUS`.
- **Times:** per case minimum, median and maximum for pre, off and on, in
  microseconds and cycles.
- **Differences of the medians:** on - off, off - pre, the ratio on / off, and the
  underflows.
- **The read case:** 1 - off / on, a lower limit for the scanout's share of the
  bus. It is never called a blend time.

Every ns value and difference is computed from the cycles and `core_hz`, and has
to be what the app printed.

### When something is "not small"

**A difference counts as an effect only if it is larger than the spread**: the
larger max - min of the two sides. That is the app README's rule. One slow
outlier makes the spread large and can hide an effect, so look at the minimum
and median too. The report says so in words when

- `off_minus_pre` is larger than the spread (then it also gives on - pre);
- `on_minus_off` of the DTCM control is larger than the spread;
- a case had underflows with the scanout on: it **starved the panel**;
- an underflow flag was set while the scanout was off;
- the frame CRC differs between on blocks without underflows;
- the D-cache was off.

None of these refuses the log.

## Input

One run per log. CR, LF and CR LF line ends are accepted. NUL bytes and ANSI
colour sequences are removed; what comes before `SCANOUT-` on a line (a time
stamp, serial noise) and unprintable bytes at its end are dropped; other lines
are ignored. Every line of a good run must be there once, complete and in the
app's order; the header gives the number of blocks. Optional are `SCANOUT-BOOT`,
printed before the 45 s wait, and `display_blanking_off returned`.

## Checks

| Line | Check |
|---|---|
| `SCANOUT-BENCH` | samples and blocks the app can have; a known panel with its size; the SoC of an RT1170 board |
| `SCANOUT-CLOCK` | no clock is 0; `core_hz` and the system clock agree to 0.1 %, since the app holds the counter against the second and computes ns from the first |
| `SCANOUT-CACHE`, `SCANOUT-DWT` | on and off as the bits of `ccr`; the counter is there, enabled, and counted |
| `SCANOUT-STATE` | `run` and `dotclk` as in `ctrl`, and as the moment asks; the started controller is on `scan_buf` |
| `SCANOUT-FRAME` | 120 frames; bytes from size and format; `nominal_ns` recomputed from the panel's timing in Zephyr v4.5.0; `period_ns` within 1 % of it |
| `SCANOUT-MEM`, `SCANOUT-CHECK` | memory, place, map size, covered pixels and pixels as the case has them; no wrong pixel |
| `SCANOUT-BLOCK` | order off, on, on, off; `state_ok`, `CTRL` at both ends and `frame_done` fit the scan; no bus error; `n` as the header; no more underflows than calls; the mean lies between min and max |
| `SCANOUT-CASE` | `n` and `covered`; min, median, max in order; each ns value recomputed; the three values allow the sum of the block means |
| `SCANOUT-DIFF` | cycles, ns and permille recomputed from the medians |
| uptimes | the time between them holds all timed calls and waits |
| `SCANOUT-DONE` | `status=ok`, 0 errors |

## Known limits

No other line of the log repeats these values, so a damage to one of them can
change the report unnoticed. The test removes, doubles, swaps, joins and cuts
every line of a good synthetic log and loses or changes each character, one
damage per copy. **It fails if a damage outside this list changes the report**, or
if one of these is never reached. Two damages in one log are not tried.

| Line | What can be wrong |
|---|---|
| `SCANOUT-BENCH` | `board`: a name. If it no longer names an RT1170, the report has no figures, but the wrong name |
| `SCANOUT-CLOCK` | `semc_root_hz`; the last digit of `lcdif_root_hz` |
| `SCANOUT-BUS` | any hex digit of a register |
| `display_blanking_off` | the line lost or no longer known, or its code: the app prints it only when that call failed |
| `SCANOUT-FRAME` | `period_ns`, by less than 1 % |
| `SCANOUT-BLOCK` | `underflow_calls` and `underflow_gaps`, up to `n`, including 0 for a count; `crc`, which only makes the report say that the CRCs differ |

**No time, difference or ratio of a case is in this list.** For the figures in it,
compare a second run or the raw log.

## Exit codes

- 0: report printed.
- 1: the log is refused; the reason, with the line number where a line is at
  fault, goes to stderr and nothing to stdout. A `SCANOUT-ERROR` line is given
  before any other reason.
- 2: usage error, or the log cannot be read.

## Test

```sh
sh scripts/rt1170-scanout-report.test.sh          # about 10 s on 8 cores
sh scripts/rt1170-scanout-report.test.sh --list   # also the damage within a limit
```

**The hand-written logs of the test are synthetic.** It fails if a `printk`
format of the app's `src/main.c` differs from those the report was written for.
Its real inputs are the two committed logs of **emulated** runs: the good one,
and the one of a controller that never stops, which must be refused.
