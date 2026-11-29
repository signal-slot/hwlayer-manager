# metrics-table.py

Prints a GitHub Markdown table with one row per run from files of `RUN` and
`METRIC` lines, such as the output of `scripts/trace-to-metrics.py` (format in
[`trace-to-metrics-README.md`](trace-to-metrics-README.md)). Meant for the
per-run table of a `docs/observed/<soc>-metrics-<date>.md` page.
Python 3, standard library only. Exit 0 ok, 2 input error.

    python3 -I scripts/trace-to-metrics.py run1.log > run1.txt
    python3 -I scripts/trace-to-metrics.py run2.log > run2.txt
    python3 -I scripts/metrics-table.py run1.txt run2.txt
    python3 -I scripts/metrics-table.py --metrics M-2a.median,M-3.dropped run1.txt run2.txt

## Input

One file per run, rows in the order the files are given. In each file:

- `RUN ... date=YYYY-MM-DD ...` gives the row's date. A file without a `RUN`
  line with a valid date, or with two `RUN` lines of different dates, is exit 2.
  The script never invents a date.
- The row's label is the `run=` field of the first `RUN` line that has one,
  else the file name without its extension (`run1.txt` is `run1`).
- `METRIC id=ID [name="..."] [unit=U] value=V` gives one cell. A `METRIC`
  line without `id=`, or an id repeated within one file, is exit 2.
- Every other line (comments, harness output, `CETRACE` lines) is ignored.

An unreadable file is exit 2.

## Output

    | Run | Date | M-1.median | M-3.dropped |
    | --- | --- | --- | --- |
    | run1 | 2026-01-02 | 16.667000 ms | 0 frames |
    | run2 | 2026-01-02 | not measured | 2 frames |

Columns are the metric ids, by default in the order they first appear over
the files. `--metrics a,b,c` chooses and orders the columns instead (an empty
or repeated id is exit 2); an id that no run has gives a column of
`not measured`. A cell is `value unit` (just `value` without `unit=`). A metric
missing from a run, or with an empty value, prints `not measured`. A `|` in a
label or value is escaped as `\|`.

The script computes no median, spread or verdict
(`scripts/metrics-summary.py` is meant for median and spread) and does not
check that the runs are of the same scene or board; that is the caller's claim.

## Test

`sh scripts/metrics-table.test.sh`. Its fixtures are inline and synthetic
(invented numbers and dates), not board data. It checks the exact table,
including a missing metric, an empty value, a `run=` label, `--metrics`, and
the exit-2 cases.
