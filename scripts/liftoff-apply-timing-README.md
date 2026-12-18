# liftoff-apply-timing.py

Tables of libliftoff `apply` timing (driver_real `liftoff-apply-repeat N`) beside the Rust `advise` and `Engine::plan+validate` medians, from run directories of `scripts/liftoff-board-run.sh`. Stdlib only.

```sh
python3 -I scripts/liftoff-apply-timing.py --board NAME --date YYYY-MM-DD [--label L] RUNDIR [[--label L] RUNDIR ...]
```

`--label` names the run directory that follows it (default: the directory's name; labels must be unique). Markdown goes to stdout. Exit 2 with a message on bad arguments or unreadable input.

## Inputs (per run directory)

- `liftoff.out` (required): the driver_real frame lines. Fields read: frame index, name, `verdict=`, and `apply_n= apply_med_ns= apply_min_ns= apply_max_ns= apply_p10_ns= apply_p90_ns=` (`liftoff-crosscheck real` drops them from `result.txt`). `apply_n=0` or absent: no statistics, shown as `-`. `apply_n` below the requested N means a repeat failed (reason in `driver.err`); the `n` column shows it. A run in which no frame has statistics is refused.
- `result.txt`, or `summary.txt` when that is absent (optional): `layers=`, `advise_median_ns=`, `engine_median_ns=` per frame. A missing frame or field shows `-`.

## Output

1. One table per run: frame, name, layers, verdict, libliftoff apply median / p10 / p90 / min / max in ms over `n` repeats, Rust advise median and plan+validate median in µs, and `runs` = the number of given runs that have apply statistics for that frame.
2. One table across runs: per frame, the median of the run medians (mean of the middle two for an even count) and the range (lowest - highest) of the run medians, in ms, and the number of runs used.

Each table's header line carries `observed (<board>, <date>)`. The tables hold figures only: no ratio, no comparison sentence, nothing across boards. Whoever writes a page from them tags the figures with the board and date themselves (the tag is the one given on the command line) and makes no speed claim.

## Test

`scripts/liftoff-apply-timing.test.sh` runs the script on the synthetic fixtures in `scripts/liftoff-apply-timing-fixtures/` (invented numbers, not observed) and checks the rows, the across-runs medians and ranges, the tag on every header line, the absence of comparison wording and ratio columns, and the refusals. It is not registered in `check-all.sh`.
