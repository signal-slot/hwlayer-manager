# trace-events.sh

Counts the X-03 event kinds in CETRACE trace logs (`docs/trace-format.md`),
so a board results page can state which of `validate`, `commit`, `latched`,
`released` and `dropped` a log contains. It only counts: it does not parse
the fields of a line, check the header or compare counts with an expected
value. `scripts/check-trace-log.sh` checks the header rules of the same logs.
It is POSIX sh plus awk and contains no device name, address or credential.

```sh
sh scripts/trace-events.sh [--require <kind,...>] <log>...
```

## Arguments and environment

| Argument | Meaning |
| --- | --- |
| `<log>...` | one or more log files, at least one; each must be a readable regular file |
| `--require <kind,...>` | optional, before the logs; comma-separated list of kinds that must be seen in at least one log |
| `--` | ends the options |

The kinds are exactly `validate`, `commit`, `latched`, `released` and
`dropped`. Any other word in `--require` (for example `hdr`) is a usage
error. `--require` needs a value, and an empty value is a usage error. Any
other argument that starts with `-` is a usage error. The script reads no
environment variable.

## Input

A line is selected when it starts with the token `CETRACE`, followed by a
space or the end of the line. A trailing CR is removed first, so CRLF logs
work. Every other line is ignored: comments such as `# date: ...`, board
output, and lines with anything in front of `CETRACE`.

The event name is the value of the first ` ev=` field of the line (up to the
next space). If it is one of the five kinds, that kind is counted. Any other
known event type counts as `other`: `hdr`, `check`, `compose`, `fill`,
`latch_timeout`, `device_lost` and `caps_changed`. The twelve known types are
the `EVENTS` list in `crates/composition-trace/src/parse.rs`.

Any other name, and a `CETRACE` line with no `ev=` field (empty name), is an
error: stderr gets `trace-events.sh: <file>:<line>: unknown event "<name>"`
for each such line. It is still counted as `other`, the output is printed in
full, and the exit status is 3.

## Output

One line per log, in argument order, on stdout:

    <file>: validate=N commit=N latched=N released=N dropped=N other=N

`<file>` is the path as given. The counts restart for each log. Then two
lines over all logs together:

    SEEN validate,commit,...
    MISSING released,dropped

Both lists use the order validate, commit, latched, released, dropped, comma
separated. An empty list is printed as `none` (`SEEN none`, `MISSING none`).
`MISSING` is printed whether or not `--require` was given. Usage and file
errors go to stderr and nothing is printed to stdout for them.

## Exit codes

- 0: counted. Without `--require`, this is always the result when the
  arguments are valid and the files are readable, even if kinds are missing.
- 1: `--require` was given and at least one of those kinds was seen in none
  of the logs. The output is printed in full first.
- 3: at least one `CETRACE` line has an unknown event name (see Input). This
  wins over 1.
- 2: usage error (no log, unknown option, missing or empty `--require`
  value, unknown kind) or a log that is not a readable regular file. This is
  checked before any output.

## Use with the board runs

Run it over the log of a board scenario run, with `--require` set to the
kinds that run must have produced, and keep the output next to the log.
The exit status is 1 when one of them is absent. A kind counts as seen if
any log given has it, so pass one log per run to get a per-run answer.

At this commit `scripts/board-scenarios.sh` does not call it, and neither
does `scripts/check-all.sh`; it is run by hand or by a caller's own script.
It is not a check of the trace values: the counts can be compared against
the harness' own trace check by the caller.

## Test

    TMPDIR=<dir> sh scripts/trace-events.test.sh

`TMPDIR` must name an existing directory (else exit 2). Fixtures are
generated inline in a directory under it, removed on exit. The test covers
counts, `SEEN`/`MISSING`, `--require` (met, missing, union over two logs),
CRLF, a log with no trace lines, all twelve known types accepted, unknown
event names (plain, CRLF, with `--require`, missing `ev=`), and the exit-2 cases.
