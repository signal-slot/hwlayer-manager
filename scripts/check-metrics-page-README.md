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

## Not judged

The figures themselves, table layout, whether the values are plausible, and
whether the raw logs match the page. A page can pass with wrong numbers.
