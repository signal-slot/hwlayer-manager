# check-torizon-final.sh

Makes "every board session ended on Torizon" mechanical for markdown board
reports.

```sh
sh scripts/check-torizon-final.sh docs/<report>.md [more.md ...]
```

Per file it prints `ok <file>` or `fail <file>: <reason>`. A file passes when:

1. it has a line that is exactly `TORIZON UP` (the verdict line of
   `scripts/am62p-torizon-check.sh`; `REMOTE-TORIZON ...` lines and prose
   mentions do not count);
2. no line starting `TORIZON NOT-UP` comes after the last `TORIZON UP` (an
   earlier NOT-UP, e.g. before a reboot, is fine);
3. it has no `BOOT_ID` line carrying a value. A redacted `BOOT_ID <omitted>`
   line is allowed (assumption: the reports redact the id that way, and the
   rule is meant to keep real ids out of files).

Exit 0 if all files pass, 1 if any fails (or cannot be read), 2 on usage
errors (no file given). Test: `sh scripts/check-torizon-final.test.sh`
(fixtures in `scripts/testdata/check-torizon-final/`).

## Result on the existing reports

Run on 2026-12-12 (observed 2026-12-12), reports not edited:

| report | result |
|---|---|
| `docs/am62p-r5f-unbind-run-report-2026-12-12.md` | ok (observed 2026-12-12) |
| `docs/am62p-r5f-stop-run-report-2026-12-12.md` | ok (observed 2026-12-12) |
| `docs/am62p-r5f-link-probe-run-report-2026-12-12.md` | ok (observed 2026-12-12) |

All three pass; the stop and link-probe reports contain `BOOT_ID <omitted>`,
which rule 3 accepts. This is a text check of the reports, not a board run.
