# check-precompose-page.sh

Mechanical check of the dated Armadillo-X2 pre-composition board page,
`docs/board-regression-armadillo-x2-precompose-<YYYY-MM-DD>.md`.

```
sh scripts/check-precompose-page.sh docs/board-regression-armadillo-x2-precompose-<YYYY-MM-DD>.md
sh scripts/check-precompose-page.test.sh   # self-test, fixtures in check-precompose-page-fixtures/
```

Output is `ok` or one `fail <file>:<line>: <reason>` line per problem.
Exit 0 ok, 1 fail, 2 usage error. POSIX sh plus grep.

## What it checks

1. The file name is `board-regression-armadillo-x2-precompose-<YYYY-MM-DD>.md`;
   the first `# ` title contains that same date and no other date.
2. Exactly one line `ROW A<n> log=... picture=... trace=... row=...` for each of A1 to A6
   (values are single words; any other `ROW ` line is malformed).
3. The sentence `never counts toward M1, M2 or M3`, and a line saying a composed
   frame is not hardware composition.
4. A blend-time table: a caption line starting with `Table` that names blend and
   carries `observed <YYYY-MM-DD>` or `not measured`, plus a table row naming blend
   and pixel or frame.
5. Privacy rule: no IPv4 address, no `*.local` or `*.ts.net` host name, no `/dev/tty*` path.

It does not call `check-board-regression-page.sh`: that one needs an A1-A6 table, a
baseline file and a commit/kernel line, which this page shape does not have.
Not in the default list of `check-board-scripts-posix.sh`; run
`sh scripts/check-board-scripts-posix.sh scripts/check-precompose-page.sh scripts/check-precompose-page.test.sh`.
