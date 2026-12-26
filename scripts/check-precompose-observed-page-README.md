# check-precompose-observed-page

`sh scripts/check-precompose-observed-page.sh docs/observed/<board>-precompose-fill-multi-YYYY-MM-DD.md`

Prints one `CHECK <rule> ok` or `CHECK <rule> FAIL: <why>` line per rule.
Exit 0 when all pass, 1 on any failure, 2 on a usage error. POSIX sh.

Rules:

- `name-date`: the file name ends `-precompose-fill-multi-YYYY-MM-DD.md`.
- `cpu-blend-statement`: the page contains `non-milestone`, `CPU blend` and
  `not hardware composition` (case-insensitive).
- `observed-tag`: an `observed YYYY-MM-DD` tag.
- `rows`: rows A1-A6 and a fill row (a line starting with `fill` or
  `stopped-producer`, after table or list markers) each carry `VERDICT` or
  `not run` on the same line.
- `no-milestone-claim`: no line mentions M1, M2 or M3 together with
  met/achieved/reached/satisfied/passed/complete/done unless the line also
  negates it (not, no, never, without, ...). This is a heuristic.
- `no-secrets`: `scripts/check-no-board-secrets.sh <page>` is clean.

Test: `sh scripts/check-precompose-observed-page.test.sh` (synthetic pages in
`$TMPDIR`).
