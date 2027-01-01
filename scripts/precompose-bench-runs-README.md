# precompose-bench-runs.py

Median and spread over repeated `drm-harness precompose-bench` runs
(`docs/precomposition-design.md` §9). Takes 2 or more logs, one per run, each in
the PRECOMPOSE-BENCH v1 format described in `precompose-bench-summary-README.md`.

```
python3 -I scripts/precompose-bench-runs.py [--pair-cases] RUN1.log RUN2.log [RUN3.log ...]
```

Exit 0: table printed. 1: input refused, reason on stderr, nothing on stdout.
2: usage (fewer than 2 logs, an option argument other than `--pair-cases`) or read error. Test:
`sh scripts/precompose-bench-runs.test.sh`. The fixtures in
`precompose-bench-runs-fixtures/` are SYNTHETIC (`soc=synthetic`, made-up
numbers), not a board run.

## Accepted

Paths `blend`, `blend+sync`, `heap`, `shadow-blend`, `shadow-copy`, `shadow`,
and the opt-in ones (printed only with `--paths`, see
`precompose-bench-summary-README.md`) `shadow-heapsrc-blend`,
`shadow-heapsrc-copy`, `shadow-heapsrc`, `shadow-refresh`,
`shadow-frame-refresh`, `shadow-frame-blend`, `shadow-frame-copy`,
`shadow-frame`, `shadow-frame-heapsrc-refresh`, `shadow-frame-heapsrc-blend`,
`shadow-frame-heapsrc-copy`, `shadow-frame-heapsrc`,
`shadow-frame-copysrc-refresh`, `shadow-frame-copysrc-source`,
`shadow-frame-copysrc-blend`, `shadow-frame-copysrc-copy`,
`shadow-frame-copysrc`, `map-unmap`, `map-touch`,
`map`, `direct`, `direct-heapsrc`: twenty-eight in all; any other path is
refused. The two `direct` paths exist for the `opaque` kind only. The opt-in rows get no ratio column of their own: the two ratio
columns stay `shadow` and `heap` over `blend+sync`. A case is keyed by (case, path), so one case name may
carry several paths. A log may lack some paths, but every log must have the same
(case, path) set and the same covered pixels.

## Refused (exit 1)

Headers that disagree on `soc`, `output`, `format`, `iterations` or `gap_us`
(`date` may differ): a paced log (`--gap-us`) is not combined with a
back-to-back one, nor with one of another gap; a malformed log (missing header or `BENCH-END`, bad line, duplicate
(case, path), `ns_min <= ns_median <= ns_max` violated, `cases=` mismatch, no
cases); a (case, path) present in some logs but not others.

## Output

```
Table: precompose-bench over N runs, observed <first date> to <last date>

| case | path | covered px | runs | median ms | min-max ms | spread % | ns/covered px | shadow : blend+sync | heap : blend+sync |
...
Verdict: OK, N runs, M cases
```

Per row, over the per-run `ns_median` values: `median ms` is their median,
`min-max ms` their range, `spread %` is `(max-min)/median`, `ns/covered px` is
the median over `covered`. The two ratio columns are the medians of the case's
`shadow` and `heap` rows divided by its `blend+sync` median (same for all rows
of the case); `n/a` when either path is missing for that case. Without
`--pair-cases` they only fill in when the paths share a case name. For paced logs the caption ends with
`, paced: gap_us=<n> (idle sleep before each iteration)`; without it the runs
were back to back. Dates are the header dates, one value when all
are equal.

## `--pair-cases`

`drm-harness precompose-bench` puts the path into the case name
(`case=64x64-opaque-heap path=heap`, `case=64x64-opaque-shadow path=shadow`,
`case=64x64-opaque-blend+sync path=blend+sync`), so no two paths of a real log
share a case name and both ratio columns are `n/a`. With `--pair-cases` each row
gets a pairing key: its case name without the suffix `-<path>`, where `<path>` is
that row's own `path=` value, or the whole case name if it does not end so. Both
ratios are then taken from the medians that share the key, and every row with
that key shows them (`64x64-opaque` above). A missing partner is still `n/a`.
Two rows with the same key and path (for example `case=a path=heap` and
`case=a-heap path=heap`) are refused (exit 1).

Only the two ratio columns change: the `case` column and the verdict's case count
keep the names as printed. The flag is opt-in so that the `runs-table.md` files
committed under `docs/observed/`, made without it, can be reproduced byte for
byte.
