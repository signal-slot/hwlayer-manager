# check-metrics-page.sh

Mechanical check of observed board-metrics pages. POSIX sh, grep only.

    sh scripts/check-metrics-page.sh docs/observed/<soc>-metrics-YYYY-MM-DD.md [...]

Prints `PASS <page> <check>` or `FAIL <page> <check>` per check. Exit 0 if all
pass, 1 if any fails, 2 on missing arguments. Self-test:
`sh scripts/check-metrics-page.test.sh`.

## Checks

- `filename`: name matches `*-metrics-YYYY-MM-DD.md`.
- `logdir`: a directory with the same stem (no `.md`) exists next to the page.
- `kernel`, `driver`, `mode`, `refresh`: each word appears (case-insensitive).
- `median`, `spread`: each word appears.
- `not-measured`: "not measured" or "not available" appears.
- `non-milestone`: "non-milestone" or "say nothing about M1" appears.
- `tag-date (i)`: every row of every table whose last header column is `Tag`
  carries a tag word (`observed`, `inferred` or `not measured`) and a
  `YYYY-MM-DD` date, and at least one such row exists. Tables without a `Tag`
  column (for example the per-run table) are not figure rows and are skipped.
- `n-choice (i)`: the page says how N, the number of repeated runs, was chosen,
  for example "N was chosen as 3 runs: ..." or "how N was chosen" (also "the
  number of runs was chosen", "why the runs ..."). Check (i) follows
  `docs/board-metrics.md` (every figure dated and tagged; the page states how N
  was chosen).

## Not judged

The figures themselves, table layout, whether the values are plausible, and
whether the raw logs match the page. A page can pass with wrong numbers.
