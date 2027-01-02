# rt1170-copy-report.py

Reads one raw console log of
[`tests/board/rt1170_copy_bench`](../tests/board/rt1170_copy_bench/README.md),
checks it and prints a Markdown report: for each case the time of `ce_blend`
next to that of `ce_blend_copy_opaque`. Python standard library only.

```sh
python3 -I scripts/rt1170-copy-report.py --date YYYY-MM-DD console.log
```

`--date` is the date of the run; the log carries none.

**Timing and portability evidence only.** It never counts toward M1 to M3 and
does not choose the M3-06 third target.

## Emulated logs: no figures

**An emulator's cycle counts are not timing evidence.** For a board other than
`mimxrt1170_evk[@rev]/mimxrt1176/cm7` the report is titled
`NOT AN RT1170 RESULT` and prints no clock, cycle count, time or ratio, only
which cases ran in which memory. The log of
[`mps2_an500_copy_bench`](../tests/board/mps2_an500_copy_bench/README.md) is
such a log. All checks below apply to it too.

## Output

- board, full frame size, timed calls per run, core clock, caches;
- per case: where the buffers are, the overlay and its covered pixels;
- per run (`blend`, `copy`, `blend+sync`, `copy+sync`): minimum, median and
  maximum in ns per frame, in ns per covered pixel and in cycles. DTCM has no
  `+sync` runs;
- the ratio of the medians, `blend / copy` and `blend+sync / copy+sync`. Above 1
  the copy is faster. If the medians differ by no more than the larger min to
  max spread of the two runs, the row says **no: not an effect**.

ns are recomputed from the cycle counts and the core clock; a log whose printed
ns differ is refused.

## Input

One run per log. CR, LF and CR LF line ends are accepted. NUL bytes and ANSI
colour sequences are removed; what comes before the app's text on a line (a time
stamp, serial noise) and unprintable bytes at its end are dropped; other lines
are ignored. Every line of a good run must be there once, complete and in the
app's order.

The `PRECOMPOSE-BENCH v1`, `BENCH` and `BENCH-END` lines are parsed by
[`precompose-bench-summary.py`](precompose-bench-summary-README.md), which this
script loads from its own directory. The app prints `date=@DATE@`; the script
puts `--date` there for that parser. A log in which it was already replaced, such
as the output of `extract.sh`, is refused.

## Checks

| Line | Check |
|---|---|
| `BENCH-INFO app=`, header | output 1280x720, 1 to 1000 iterations, the same on both lines; `soc` belongs to the board target |
| `CLOCK` | `hz` is the M7 root, or the system clock if that reads 0; not 0 |
| `CACHE` | `dcache` and `icache` as bits 16 and 17 of `ccr`; the D-cache is on, since the app refuses the `+sync` runs without it |
| `DWT` | the counter is there, enabled, and counted; `unlocked` as `lsr` asks for |
| `CASE-MEM`, `CASE-CHECK`, `CASE-SYNC`, `CASE-RESULT` | exactly the text of a good run of that case |
| `CASE-CYCLES`, `BENCH`, `COPY-BENCH` | size, covered pixels and path as the case; min, median, max in order, not 0, possible for the number of samples and no longer than the app accepts; each ns value as its cycle count gives |
| uptimes | the time between them holds all the timed calls |
| `BENCH-END`, `copy_lines` | 9 and 9 |
| `COPY-BENCH-DONE` | `status=ok`, 0 errors |

## Limits

The test loses, doubles and swaps every line of a good log, cuts it at every
place and replaces every character. Damage to a line is always refused, except
in these fields, which no other line determines:

- **The report changes:** `board`. Another revision letter is printed as it is;
  another board name gives `NOT AN RT1170 RESULT`.
- **The report stays the same**, since these are not printed:
  - addresses: `sdram_dst`, `sdram_src`, `ref`, `dtcm_dst`, `dtcm_src`,
    `ocram_dst`, `ocram_src`, `ce_blend`, `ce_blend_copy_opaque`, `main_stack`;
  - `SystemCoreClock`, `count_check_cycles`, `read_overhead_cycles`, and the
    bits of `ccr`, `lsr` and `ctrl` that are not checked;
  - `sys_clock_hw_cycles_per_sec` (unless the M7 root reads 0) and `uptime_ms`,
    as long as the timed calls still fit.

Two damaged places that agree with each other are not noticed. The script
cannot tell whether the core clock register reading is the real clock.

## Exit codes

- 0: report printed.
- 1: the log is refused; the reason, with the line number where a line is at
  fault, goes to stderr and nothing to stdout. What the app itself reported
  (`BENCH-ERROR`, a `CASE-CHECK` or `CASE-RESULT` with `fail`) is given before
  any other reason.
- 2: usage error, or the log cannot be read.

## Test

```sh
sh scripts/rt1170-copy-report.test.sh
```

**The logs that the test writes are synthetic.** It fails if a `printk` format
of the app's `src/main.c` differs from those the report was written for, or if
the limits it finds are not those listed above. Its one real input is the
committed log of an **emulated** run; no figure of that log may appear in the
report.
