# check-m3-03-report

`sh scripts/check-m3-03-report.sh docs/m3-03-am62p-report-<date>.md` checks
that the dated M3-03 board report holds what the acceptance needs. It prints
one `REPORT <check>: ok|MISSING` line per check, then `REPORT PASS` or
`REPORT FAIL`; exit 0 on PASS, 1 on FAIL, 2 on usage errors.

Checks: `name-date` (file name `m3-03-am62p-report-YYYY-MM-DD.md`),
`heading-date`, `scene-9` to `scene-12` (a line starting `SCENE <n>`),
`result-line` (a line starting `RESULT`), `r5f-run-script` (names
`scripts/am62p-r5f-run.sh`), `torizon-up` (the line `TORIZON UP` printed by
`am62p-torizon-check.sh`), `go-bit` and `commit-to-latch` (a line with a
number and unit, or `not measured: <reason>`), `m3-params` (`M3_BURST_N`
followed by a number), `memclr4` (a line with `__aeabi_memclr4` naming an
`.o`/`.a` object, or `not measured: <reason>`), `host-time` (a `host time`
line with seconds/minutes), `tags-present` (observed, read from source and
inferred all occur) and `doc-tags` (`check-doc-tags.sh` passes).

`check-m3-03-report.test.sh` writes a passing and several failing fixtures
into `$TMPDIR` and runs the checker on them.
