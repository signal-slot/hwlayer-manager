# check-wp5-dates

`scripts/check-wp5-dates.sh [file...]` checks the dated evidence tags in
`docs/wp5-*.md` (or the files given):

- `observed YYYY-MM-DD`
- `read from source (YYYY-MM-DD`
- `measured YYYY-MM-DD`

It reports each date that is not a valid calendar date (leap years handled),
is later than today, or is before 2026-01-01. Today is `date +%F`, or the
environment variable `WP5_DATES_TODAY` (used by the tests).

Exit codes: 0 ok, 1 findings (one `file:line: ...` line each on stdout),
2 a given file is missing. Several tags on one line are all checked.

Test: `sh scripts/check-wp5-dates.test.sh` (fixtures in a temp dir under `$TMPDIR`).
Not wired into `check-all.sh` or CI.
