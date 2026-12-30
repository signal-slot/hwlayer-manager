# precompose-frame-fit.py

Does one pre-composed frame, refreshed, blended and copied back in one timed
iteration (`drm-harness precompose-bench`, the opt-in paths `shadow-frame`,
`shadow-frame-heapsrc` and `shadow-frame-copysrc`,
`docs/precomposition-design.md` §9), fit the board's
frame period? Takes 2 or more logs of one set of runs in the PRECOMPOSE-BENCH v1
format (`precompose-bench-summary-README.md`) and the refresh rate in Hz.

```
python3 -I scripts/precompose-frame-fit.py --refresh-hz H LOG LOG [LOG ...]
```

`--refresh-hz` comes first. Exit 0: table printed. 1: logs refused, or no
one-frame lines in them; reason on stderr, nothing on stdout. 2: usage or read
error. Test: `sh scripts/precompose-frame-fit.test.sh`. The fixtures in
`precompose-frame-fit-fixtures/` are SYNTHETIC (`soc=synthetic`, made-up
numbers), not a board run.

## Input

One-frame lines: `path=shadow-frame-refresh`, `shadow-frame-blend`,
`shadow-frame-copy` and `shadow-frame` (the total) for the mapped overlay
source, the same four with `shadow-frame-heapsrc` for the cacheable heap source.
`shadow-frame-copysrc` (the mapped overlay copied to heap memory first) has five:
`-refresh`, `-source` (that copy), `-blend`, `-copy` and the total.
Each has the case name `<W>x<H>-<kind>-<path>` (kind `opaque`, `premul100`,
`premul25`), and a case has all lines of a path or none. Other `path=` values are those of
`precompose-bench-runs.py`. The `map` and `direct` lines (`map-unmap`,
`map-touch`, `map`, `direct`, `direct-heapsrc`) are accepted and checked like
any line, but not used: the table and the fits stay those of the one-frame lines
alone, without the mapping cost.

Refused as by `precompose-bench-runs.py`: a malformed log (missing header or
`BENCH-END`, bad line, unknown path, duplicate (case, path),
`ns_min <= ns_median <= ns_max` violated, `cases=` mismatch); headers that
disagree on `soc`, `output`, `format`, `iterations` or `gap_us` (so a paced log,
`--gap-us`, is not combined with a back-to-back one or another gap); a (case, path) present in
some logs but not others; different `covered`. Also refused: different `dst` or
`src` between runs, different `dst` among the lines of one path of a case.

## Output

A `Table:` caption with the header dates, then one row per size, kind and source:

| column | meaning |
| --- | --- |
| size asked, dst, kind, source | `<W>x<H>` of the case name; size after clipping to the output; `mapped` (`shadow-frame`), `heap` (`shadow-frame-heapsrc`) or `copysrc` (`shadow-frame-copysrc`) |
| refresh, blend, copy, total ms | median over runs of the per-run `ns_median` |
| shadow-frame source ms | only in a table with `copysrc` rows, between refresh and blend: the same median of the overlay copy; `n/a` in the `mapped` and `heap` rows, which have no such part |
| total spread % | `(max-min)/median` of the total's per-run medians, as in `precompose-bench-runs.py` |
| total ns_max ms | the largest `ns_max` of the total over all runs |
| frame period ms | `1000 / H` |
| median fits, max fits | `yes` if the median total, or that largest `ns_max`, is at most the period |
| separate sum ms | `shadow-refresh` + `shadow-blend` + `shadow-copy` medians (heap: the `shadow-heapsrc-` blend and copy) from the same logs; `n/a` unless all three are there, and always for `copysrc`: no path times the overlay copy alone |
| total vs sum % | `(total - sum) / sum` |

For paced logs the caption ends with `, paced: gap_us=<n> (idle sleep before each
iteration)` and the fit line says `by size asked for, gap_us=<n>:`; without them
the runs were back to back. The gap is not part of any time in the table.

Logs without `shadow-frame-copysrc` lines give the caption `(refresh, blend,
copy)` and no `shadow-frame source ms` column; with them the caption says
`(refresh, source, blend, copy)`.

The parts are medians of their own, so they need not add up to the total.
Then a line naming, per kind and source, the sizes (as asked for) whose median
total fits, and a line saying that sums, differences and fits are inferred and
that a CPU blend timing is not a display result and never counts toward M1, M2
or M3.
