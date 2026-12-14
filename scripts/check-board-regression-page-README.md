# check-board-regression-page.sh

Mechanical check of a dated board-regression page and its baseline.

```
sh scripts/check-board-regression-page.sh docs/board-regression-<board>-<YYYY-MM-DD>.md
sh scripts/check-board-regression-page.test.sh   # self-test
```

Output is `ok` or one `fail <file>:<line>: <reason>` line per problem.
Exit 0 ok, 1 fail, 2 usage error (not exactly one argument, unreadable file).
Same style as `scripts/check-trace-log.sh`. POSIX sh plus awk and grep.

## What it checks

1. The file name is `board-regression-<board>-<YYYY-MM-DD>.md` and
   `board-regression/<board>-<same date>.baseline` exists next to it
   (in `docs/`). Exemption: if every Log, Picture and Trace cell of all six
   rows A1-A6 starts with `not run`, the page records a session where
   nothing ran, no baseline exists to compare, and none is required. All
   other checks still apply. One run cell with any other content ends the
   exemption.
2. A markdown table with log, picture and trace columns has exactly one row
   for each of A1 to A6 (first cell starts with the row id).
3. Each log, picture and trace cell of those rows carries a tag:
   `observed <YYYY-MM-DD>`, `read from source`, `inferred` or `not measured`.
4. The page names the tested commit (7 to 40 hex chars on a line with
   "commit"), the kernel (a version after "kernel"), and has a line saying
   the runs never count toward M1, M2 or M3.
5. No line holds an IPv4 address (0.0.0.0 and 127.0.0.1 allowed), a MAC
   address, `user@host`, `/dev/tty*` or `/dev/serial/*`. The patterns are
   copied from `scripts/check-no-board-secrets.sh`, which is not changed.
   One narrow exception: a systemd unit instance of `getty@`, `serial-getty@`
   or `autovt@` followed by a tty name (for example `getty@tty1 active`) is
   not a login and is not reported as `user@host`.

The baseline file's content is not checked here; the wrapper's baseline diff
does that.
