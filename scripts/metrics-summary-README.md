# metrics-summary.py

Median and spread over repeated runs. Reads the `RUN` and `METRIC` lines that
`scripts/trace-to-metrics.py` prints (see `trace-to-metrics-README.md`) for
several runs of `crates/composition-drm/examples/m2scene.rs`, from files or
stdin. Python 3, standard library only. Exit 0 ok, 2 input error.

    python3 -I scripts/metrics-summary.py run1.txt run2.txt run3.txt
    cat run*.txt | python3 -I scripts/metrics-summary.py

It computes figures from logs only. It makes no hardware claim and no
milestone claim (M1, M2, M3) on its own; what the numbers mean depends on the
runs that produced them.

## Input grammar

- `RUN date=YYYY-MM-DD key=value ...` starts a run. `date=` is required.
  A `variant=LABEL` field (or an `alpha=A` field, as `m2scene` writes for
  `--plane-alpha`) labels the run as a variant; `alpha=A` becomes the label
  `alpha=A`. A `top_format=F` field (`m2scene --top-format`) is added to the
  label as `top_format=F`, after a comma if there is one already (for example
  `alpha=0xffff,top_format=NV12`), so each combination is its own group.
  Files can be concatenated: each `RUN` line starts a new run.
- `METRIC id=ID name="..." [unit=U] value=V` belongs to the latest `RUN`.
  `id` and `value` are required. The same `id` twice in one run is an error.
- Fields are `key=value`, separated by spaces. A value with spaces is quoted
  (`name="..."`), except the `value=` of a `METRIC`, which may also be
  unquoted, as `trace-to-metrics.py` prints it for `M-5.plane`
  (`value=layer 0 plane 34 zpos 0, layer 1 plane 42 zpos 1`). Such a value
  runs to the next ` key=` or to the end of the line, so any words after an
  unquoted `value=` are part of it and the metric is `skipped=non-numeric`.
  Text before the first key, or stray text after any other field or after a
  quoted value, is malformed.
- Blank lines and `#` comments are ignored. Any other line, a malformed
  field, a `METRIC` before any `RUN`, a `RUN` without a date, an unreadable
  file, or input without any `METRIC` line is exit 2 with a message on
  stderr and nothing on stdout.

## Grouping

Runs are grouped per variant label (runs without one are `variant=none`);
runs with different labels are never mixed. Within a variant, values are
grouped by metric `id` and `unit`.

## Output

One header per variant, then one line per metric sorted by `id`, then unit:

    SUMMARY dates=D1,D2 runs=N variant=none|LABEL
    METRIC id=ID name="..." [unit=U] n=K median=.. min=.. max=.. spread=.. [iqr=..] [missing=M]

- `dates` are the distinct run dates, sorted. `runs` is the run count of the
  variant.
- `n` counts the runs that have the metric. When `n < runs`, `missing=runs-n`
  is added: the metric was absent from some runs and the statistics cover
  only the runs that have it.
- `median` is `statistics.median`. `min`, `max` as given. `spread` is
  `max - min`, the full range over the runs, not a confidence interval; one
  outlier run widens it. `iqr` (inclusive quartiles, `q3 - q1`) is printed
  only when `n >= 4` and is less sensitive to a single outlier.
- Values are printed with six decimals.
- A metric whose value is not a plain number in some run (for example
  `M-5.plane`) is printed as `n=K skipped=non-numeric` without statistics.

## Test

`sh scripts/metrics-summary.test.sh` runs the script on the fixtures in
`scripts/testdata/metrics-summary/` (three runs, four runs, a run missing a
metric, a variant run, a malformed line, an `M-5.plane` value with spaces,
an empty input, a missing file) and diffs against the `expected-*.out` files.
It also summarises the output of `trace-to-metrics.py` on
`scripts/testdata/trace-to-metrics/linux-ok.log`. The fixtures are **synthetic**
(invented numbers), not board data.
