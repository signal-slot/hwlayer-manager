# rt1170-frame-bounds.py

Compares one console log of
[`rt1170_frame_bench`](../tests/board/rt1170_frame_bench/README.md),
[`rt1170_engine_bench`](../tests/board/rt1170_engine_bench/README.md) or
[`rt1170_producer_bench`](../tests/board/rt1170_producer_bench/README.md) with
section 12 of
[`docs/rt1170-blend-expectation.md`](../docs/rt1170-blend-expectation.md),
which was worked out before any measurement. The blend bench has its own
script, [`rt1170-blend-bounds.py`](rt1170-blend-bounds-README.md).

**The bounds are inferred, not measured. The result is timing evidence only,
never M1 to M3.** A result outside a bound is a finding about the measurement
or about the expectation, not a failure of the board. A result inside is
plausible, not confirmed. Check the log's `CACHE` line first: the script does
not read it. Section 12.7 of the page says what else to check, and in which
order.

```
python3 -I scripts/rt1170-frame-bounds.py [--page PAGE] LOG
```

Python 3, standard library only. Test: `sh scripts/rt1170-frame-bounds.test.sh`
(**synthetic** logs and relabelled logs of the emulated apps, not a board run).

## Input

`LOG` is the console log of one run of one of the three apps, recognised from
its lines. It is parsed and validated by
[`rt1170-frame-bench-report.py`](rt1170-frame-bench-report-README.md) or
[`rt1170-engine-producer-report.py`](rt1170-engine-producer-report-README.md),
so a log they refuse is refused here.

The bounds come from the tables of the page (`--page`, default the one in
`docs/`): the producer, engine and frame tables (12.3 to 12.5), the limits of
12.6 and the figure table of 12.7. A table is found by its section's heading
and its column names, not by the section number. Figures and statements that
the page has only in prose are in one table in the script (`PROSE`), with their
section; the test checks that the page still says them.

## Output

One Markdown row per case (per case and span for the engine and frame benches),
in the order of the report script's rows: median (ms; us for the engine),
floor, question above, verdict and what the page says.

| Verdict | Meaning |
|---|---|
| `within` | from the floor to question above, both ends included |
| `below the floor` | under the floor |
| `above the question figure` | over the page's pessimistic estimate: explain first |
| `no bound given` | the page has no bound for the row, or no row is compared (below) |

The last column quotes the page for:

- a redraw (producer case, frame `draw` span) below its floor or above its
  question figure; a warm or cold engine row below its floor (12.7);
- a 720x1280 SDRAM `fill` or `gradient` below 9.225 ms, which includes the
  frame `draw` span of every case (a `gradient`): most lines were not read
  before being written. The row can still be `within`, its table floor being
  lower;
- a `gradient` faster than the `fill` of the same D and path;
- the span `blender`, which has no bound;
- `360x640-*+draw_clean`: a `draw` or `blend` over a limit of 12.6 (`blend` per
  covered pixel, 360 x 640), and the whole frame against the two periods;
- comparisons for which the page gives no threshold, shown and **not judged**:
  warm engine case against its cold twin, `clean` of `360x640-premul` against
  `opaque`, the frame `blend` against the blend bench, and the whole frame
  against the single benches.

Only floors and question figures decide the verdict and the exit code; the
quotes in the last column do not.

**No row is compared** when the log's core clock is not 996000000 Hz (the page
gives these bounds as times at that clock only) or its board is not
`mimxrt1170_evk`. A log without a `CLOCK` line or without a board is compared,
and the output says that this is not checked. The page counted board revision B
only; the output says so for revision A.

## Exit codes

- 0: every row is `within`, except the span `blender`.
- 1: a finding: a row below its floor, above its question figure or without a
  bound (other than `blender`), a log that is not compared among them.
- 2: usage or read error; a refused log (unfinished or failed run, error line,
  lost span, lines of two apps, none of the three apps); a page without a
  needed table or row, or with a bound that is not a number.
