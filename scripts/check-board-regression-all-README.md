# check-board-regression-all.sh

Lint of every committed X-05 board-regression record.

```
sh scripts/check-board-regression-all.sh [--root DIR]
sh scripts/check-board-regression-all.test.sh   # self-test
```

Without an argument it works on the repository's `docs/`; `--root DIR` takes
`DIR/docs/` instead (used by the self-test). The helper scripts always come
from this checkout. Output is `ok` or one `fail <file>: <reason>` line per
problem. Exit 0 ok, 1 fail, 2 usage error (bad option, missing directory,
no python3). POSIX sh; `board-regression.sh compare` needs python3.

## What it checks

1. Every `docs/board-regression-*-<YYYY-MM-DD>.md` goes through
   `check-board-regression-page.sh` (its `fail` lines are passed on). The
   method page `docs/board-regression.md` does not match and is skipped.
2. Every `docs/board-regression/<name>.baseline` needs
   `docs/board-regression/<name>/summary.txt`, and
   `board-regression.sh compare summary.txt baseline` must exit 0. The three
   committed bundles (rpi5-2026-11-29, imx95-2026-12-03, rpi4-2026-12-08) all
   store a summary, so a missing one is a failure.
3. If `docs/board-regression/<name>/display-restore.txt` exists it must not
   contain `restore-failed`.

The lint only reads. A dated page, baseline or bundle that fails is a record
to report, not to edit; known FAILs belong in the baseline with their reasons.
`check-all.sh` runs the lint and its self-test.
