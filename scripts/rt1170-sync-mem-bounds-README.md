# rt1170-sync-mem-bounds.py

Compares a log of
[`tests/board/rt1170_mem_bench`](../tests/board/rt1170_mem_bench/README.md) or
[`tests/board/rt1170_sync_bench`](../tests/board/rt1170_sync_bench/README.md)
with the bounds of
[`docs/rt1170-sync-mem-expectation.md`](../docs/rt1170-sync-mem-expectation.md),
which were worked out before any measurement. Timing evidence only, never M1 to
M3.

**A figure within its bounds is plausible, not confirmed.** For one outside
them, see section 7 of the page.

```
python3 -I scripts/rt1170-sync-mem-bounds.py [--page PAGE] LOG
```

Python 3, standard library only. Test:
`sh scripts/rt1170-sync-mem-bounds.test.sh` (**synthetic** logs written by the
test, and the committed emulator logs for parsing only; not a board run).

## Input

`LOG` is the raw console log of one run of one of the two apps; the script tells
which by its lines. Anything before a line's keyword is ignored. Unknown
`key=value` fields on a line are ignored.

The script has its own parser and does not use the apps' `host/summary.py`. It
does not repeat that script's checks of a sync case's geometry (`covered`,
`ranges`, `range_lines`): run `summary.py` on the log too.

The bounds come only from the page (`--page`, default the one in `docs/`). A
table is found by its heading (`Sync bench: bounds`, `Memory bench: bounds`)
and its column names; all columns of both tables must be there. A blank `case`
cell in the sync table means the case of the row above.

## Output

One Markdown row per figure, in log order: `cycles_median`, the floor and the
question figure in cycles, a verdict and a note.

| Verdict | Meaning |
|---|---|
| `within` | from the floor to the question figure, both ends included |
| `below the floor (wrong)` | under the floor |
| `above the question figure (needs an explanation)` | over it |
| `no bound given` | the page has no row for this case |
| `not below the floor; question figure not compared` | only the floor could be judged |
| `not above the question figure; floor not judged` | only the question figure could be judged |
| `not judged` | neither side could be judged |

What is left out, with the reason printed above the table:

| In the log | Not judged |
|---|---|
| `dcache_bytes` other than 32768 | both sides of every `all` row; every floor that is `set by` memory |
| `core_hz` other than 996000000 | every floor set by memory; every question figure |
| `dcache=off` or `icache=off` | every question figure |
| a board that is not `mimxrt1170_evk` (the emulator logs) | everything |

**`ranges-flush` of an `empty` case** is a call of about 10 instructions, so the
figure is mostly the read of the counter. Its note gives
`read_overhead_cycles` and the median minus it. The question figure is compared
with that difference, the floor with the median itself.

## Exit codes

- 0: every row is `within` and the log has a figure for every row of the page.
- 1: any other verdict, or a row of the page without a figure in the log.
- 2: usage or read error; a page without a needed table or column; a log that
  does not parse or was cut (a malformed, repeated or missing line, no done
  line, a wrong case count) or that reports a failure (an error line,
  `status=fail`, a `check` that is not ok). No table is printed.
