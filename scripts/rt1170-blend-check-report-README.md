# rt1170-blend-check-report.py

Reads one console log of
[`tests/board/rt1170_blend_check`](../tests/board/rt1170_blend_check/README.md),
checks it against the app's sources and prints a short Markdown report: board
target, cases per memory placement, the verdict and each failing case with its
expected and printed CRC and count. Python standard library only.

```sh
python3 -I scripts/rt1170-blend-check-report.py --date 2027-01-01 blend-check.log
python3 -I scripts/rt1170-blend-check-report.py --date 2027-01-01 --ram blend-check-ram.log
```

`--date` is the date of the run; the log carries none. `--ram` is for a log of
the RAM image (`ram.overlay`), which has no SDRAM: it labels the cases without a
suffix as OCRAM instead of SDRAM. The log does not say which image ran, so
the script cannot check the option.

**Portability evidence only.** It never counts toward M1 to M3 and does not
choose the M3-06 third target.

## What is compared

At run time the script reads the seed, the case names, CRCs and pixel counts
from the app's `src/vectors.h`, and the placements and the repeat rule from its
`src/main.c`. It therefore needs the tree the image was built from: a log of
another table is refused where the two differ. If the two files are not in the
form the script reads, it exits 2.

## Input

One run per log. CR, LF and CR LF line ends are accepted. NUL bytes and ANSI
colour sequences are removed, anything before a line's first `BLEND-CHECK` or
`CHECK` (a time stamp, serial noise) and unprintable bytes at its end are
dropped.

**Harmless lines:** every line without `CHECK` is ignored, for example Zephyr's
`*** Booting Zephyr OS ... ***` and `delaying boot` lines. Removing one changes
nothing in the report. Every line with `CHECK` must be a complete line of the
app; removing any one of them from a complete log gets it refused.

## Checks and exit codes

- 0: the log is complete and reported. **The cases may have failed: read the
  verdict.** A log with `abi_check_blend=0` and no case is reported as failed.
- 1: the log is refused; the reason goes to stderr and nothing to stdout:
  - no header or no `CHECK-DONE`;
  - a malformed, cut or joined line;
  - a case missing, repeated, unknown or out of the app's order;
  - a second run (a second header, or a `CHECK` line after `CHECK-DONE`);
  - `seed`, `table` or a case's `expected` that differs from `vectors.h`;
  - a `result` that does not go with the line's CRC and count;
  - `CHECK-DONE` totals or status that disagree with the `CHECK` lines.
- 2: usage error, or the log or an app source cannot be read.

The log has no checksum. In a failing line, a printed CRC or count garbled into
another well-formed value goes unnoticed and is reported as it stands. The
board target is printed as the log has it.

## Test

```sh
sh scripts/rt1170-blend-check-report.test.sh
```

**The test's logs are synthetic**, generated from `vectors.h` and marked so in
their first line: none is a board log or a result of a run. The test fails if a
`printk` format of `src/main.c` differs from those the report was written for.
