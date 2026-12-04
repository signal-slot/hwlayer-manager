# liftoff-report-lint.sh

Lints markdown board cross-check reports (`docs/liftoff-board-*.md` and the comparison note) before they land. Bash, grep and awk only. It is not a `check-*.sh` gate and is not wired into CI.

```sh
scripts/liftoff-report-lint.sh FILE.md [FILE.md ...]
bash scripts/liftoff-report-lint.test.sh      # host test
```

Exit 0: clean. Exit 1: at least one finding, each printed to stderr as `file:line: message`. Exit 2: usage error or a file that does not exist.

## Check (a): timings carry a date or say "not measured"

A line has a timing when it contains a number followed by `us`, `µs`, `ms` or `s` (optional space between), not preceded by a letter, digit, `_` or `.`, and not followed by a letter, digit or `_`. So `412 us`, `1.5ms` and `2 s.` match; `10 sections` and `v2s` do not. Code fences are not treated specially.

A timing line passes when any of these holds:

1. the same line contains an ISO date `YYYY-MM-DD`;
2. it is a table row and the table's header row (first row of the contiguous table) contains an ISO date;
3. the nearest preceding markdown heading (`#`...) contains an ISO date (a heading without a date resets this, so a dated title does not cover a later undated section);
4. the line says `not measured` (any case).

The heuristic is deliberately simple: it does not check that the date is the measurement date, only that one is nearby.

## Check (b): private data

Any line matching one of these extended regexes fails:

- `([0-9]{1,3}\.){3}[0-9]{1,3}`: four dotted groups, i.e. an IPv4 address.
- `/dev/tty(USB|ACM)`: a UART path.
- `@[a-z0-9-]+\.(ts\.net|local)`: a login at a tailnet or mDNS host.

Version strings such as `6.6.23` have only three dotted parts and do not match. A four-part version (three numbers and a fourth dot-separated number) or build id would match; write it with three parts.

## Test data

`scripts/testdata/liftoff-report-lint/`: `pass.md` (dated and `not measured` timings, a version string), `fail-undated.md` (a table row and a sentence without a date), `fail-private.md` (an address, a UART path, two logins). The address, path and hosts there are fake examples.
