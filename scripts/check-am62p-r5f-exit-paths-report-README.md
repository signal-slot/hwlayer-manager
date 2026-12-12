# check-am62p-r5f-exit-paths-report.sh

Mechanical check of the dated run-script exit-paths report
`docs/am62p-r5f-exit-paths-run-report-YYYY-MM-DD.md` (plan #420, item 3).

```sh
sh scripts/check-am62p-r5f-exit-paths-report.sh [REPORT ...]
```

Without arguments it checks every `docs/am62p-r5f-exit-paths-run-report-*.md`
and passes when there is none yet. Per file it prints `ok <file>` or one
`fail <file>: <reason>` per problem. Exit 0 all ok, 1 any fail, 2 usage.

A report passes when:

- the file name is `am62p-r5f-exit-paths-run-report-<valid date>.md` and the
  first `# ` title carries the same date;
- outside code blocks there is exactly one entry (a list item or table row)
  for each of `exit 4`, `exit 129`, `exit 130`, `exit 143`, `failed unbind`
  and `--timeout`. An entry names one case and carries a tag:
  `observed YYYY-MM-DD` (valid date), or `not caused` followed by a reason;
  for `--timeout` the tag `host-covered` is also accepted (as in
  `docs/am62p-r5f-exit-paths-source.md`);
- every observed entry quotes the run script's status as `status N`
  (`exit status 130`); N must be 4, 129, 130, 143, 1 and 1 for the cases in
  that order;
- the last non-blank line, closing code fences ignored, is a bare
  `TORIZON UP`, and `scripts/check-torizon-final.sh` passes;
- no IPv4 address, no `/dev/tty*` path, and no `BOOT_ID` carrying anything
  but `<omitted>`.

Test: `sh scripts/check-am62p-r5f-exit-paths-report.test.sh`, fixtures in
`scripts/testdata/check-am62p-r5f-exit-paths-report/` (one directory per
failure, one report each). The fixtures are synthetic text, not board results.
