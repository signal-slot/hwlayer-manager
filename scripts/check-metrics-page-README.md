# check-metrics-page.sh

Mechanical check of observed board-metrics pages. POSIX sh, grep only.

    sh scripts/check-metrics-page.sh docs/observed/<soc>-metrics-YYYY-MM-DD.md [...]

Prints `PASS <page> <check>` or `FAIL <page> <check>` per check. Exit 0 if all
pass, 1 if any fails, 2 on missing arguments. Self-test:
`sh scripts/check-metrics-page.test.sh`.

## A session that was not run

A page with a line that starts at column 0 with `Session: not run (`, followed
by a reason and `)`, records a session that was not run. This is the marker rule
of `check-observed-metrics-layout.sh`
([its README](check-observed-metrics-layout-README.md)).
For such a page the script prints one line
`NOT-RUN <page> not-run page, checks for measured figures skipped` and then:

- requires a non-empty reason (`not-run-reason`);
- keeps `filename`, `logdir`, `not-measured`, `non-milestone` and
  `tag-date (i)` (so the page still needs at least one tagged, dated table row),
  and the guarded-session checks when the raw directory has a `restore.log` with
  `DISPLAY-GUARD` lines;
- skips `kernel`, `driver`, `mode`, `refresh`, `median`, `spread` and
  `n-choice (i)`.

`not-measured` is the only check on the statements about bandwidth, power and
end-to-end latency: it does not look for each of them separately. Whether a
not-run page has run logs or evidence is checked by
`check-observed-metrics-layout.sh`, not here.

Pages without the marker get all the checks below.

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
- Guarded sessions (only when the raw directory next to the page contains
  a `restore.log` with `DISPLAY-GUARD` lines, written by `board-metrics-run.sh -g`;
  pages without one, or with a hand-written `restore.log` that has no such
  lines, get no extra checks):
  - `restore-link`: the page links `restore.log` (a Markdown link whose target
    contains `restore.log`).
  - `restore-statement`: a line says the display units were active again
    (`active again`) or that the restore failed (`restore-failed` or
    `restore failed`), and that same line carries an evidence tag
    (`observed`, `inferred`, `read from source`, `not measured`) and a
    `YYYY-MM-DD` date, for example "Display units were active again
    (observed 2026-12-14)". A failed restore is a finding, not a failure of
    the check, as long as it is stated and tagged.

## Not judged

The figures themselves, table layout, whether the values are plausible, and
whether the raw logs match the page. A page can pass with wrong numbers.
