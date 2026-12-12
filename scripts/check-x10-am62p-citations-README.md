# check-x10-am62p-citations.sh

    sh scripts/check-x10-am62p-citations.sh [--require] [repo-root]

Finds links to `am62p-r5f-readiness-*.md`, `am62p-r5f-exit-paths-run-report-*.md`
and `am62p-r5f-link-probe-repeat-run-report-*.md` in the X-10 row of
`docs/open-issues.md`, `docs/fences/status.md` and `docs/m3-remaining-roadmap.md`.

Fails (exit 1) when
- a linked file does not exist (resolved from the citing doc's directory, or
  from the repo root for `docs/...` paths);
- a linked report fails `scripts/check-torizon-final.sh`;
- the citing sentence claims a result (observed, pass, fail, result, measured,
  timing, latency, ran/run; "not measured" is ignored) without a `YYYY-MM-DD`
  date. A sentence runs between `|`, `;` or `. ` boundaries around the link.

`--require` also fails when no readiness report is cited yet (acceptance c5).
Without it, a tree with no citations passes. Exit 2 on usage errors.
Test: `sh scripts/check-x10-am62p-citations.test.sh` (fixtures in
`scripts/testdata/check-x10-am62p-citations/`).
