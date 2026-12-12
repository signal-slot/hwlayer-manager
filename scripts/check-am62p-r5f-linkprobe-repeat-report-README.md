# check-am62p-r5f-linkprobe-repeat-report

`sh scripts/check-am62p-r5f-linkprobe-repeat-report.sh [REPORT ...]` checks the
dated addendum report of the M3-03 link-probe repeat runs,
`docs/am62p-r5f-link-probe-repeat-run-report-YYYY-MM-DD.md`. With no argument
it checks every such file under `docs/` and passes when there is none; with
arguments it checks the files given.

Per report:

- the file name carries a valid date;
- at least five run blocks (fenced code blocks), each with a `RESULT PASS|FAIL`
  line and a `SCENE 10` line that has `mid-write <n>`. The mid-write count of a
  run is read from that line (format of the
  [2026-12-12 report](../docs/am62p-r5f-link-probe-run-report-2026-12-12.md) and
  [am62p-sweep-summary-README.md](am62p-sweep-summary-README.md));
- each run block is tagged `observed <date>` (date of the file name) on the
  line before the block or on its opening line;
- a link to `am62p-r5f-link-probe-run-report-2026-12-12.md`;
- passes [`check-torizon-final.sh`](check-torizon-final-README.md);
- no IPv4 address, no `/dev/tty*` path, no `BOOT_ID` value other than `<omitted>`.

Output: `ok FILE` or one `fail FILE: reason` per problem. Exit 0 all ok, 1 any
fail (also an unreadable file), 2 for an option argument.

Test: `sh scripts/check-am62p-r5f-linkprobe-repeat-report.test.sh`. Fixtures in
`scripts/testdata/check-am62p-r5f-linkprobe-repeat-report/` are synthetic, not
board runs; the has-ip and has-tty ones hold an example address and path on
purpose.
