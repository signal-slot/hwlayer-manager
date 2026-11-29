# redact-board-log.sh

Minimal redaction of a board log before it is quoted in a doc. It reads one
file or stdin and writes the redacted text to stdout. (read from source:
`scripts/redact-board-log.sh`)

    sh scripts/redact-board-log.sh [FILE] > redacted.log
    some-command | sh scripts/redact-board-log.sh > redacted.log

The input is never modified. With no argument it reads stdin. More than one
argument, or a `FILE` that is not readable, is a usage error.

## What it replaces

Each pattern is replaced by a fixed placeholder. The rules run in this order
(read from source):

| Order | Matches | Replaced by |
|---|---|---|
| 1 | A line that starts with `Serial`, `Serial Number`, `serial number` or `serial_no` (leading blanks allowed), then `:` or `=`: the whole value | `<serial>` |
| 2 | `serial number` followed by an optional `is`, `:` or `=` and a word of 6 or more letters or digits | `<serial>` |
| 3 | A line that starts with `Linux <name> <digit>` (the `uname -a` form): the name | `<host>` |
| 4 | A line that starts with `hostname`, `nodename`, `host name`, `Hostname` or `Static hostname`, then `:` or `=`: the value | `<host>` |
| 5 | `user@host` where host starts with a letter and is followed by `:`, `~`, `#`, `$`, a blank or the line end: the host part (the user stays) | `<host>` |
| 6 | `/dev/tty` followed by letters, digits or `_` | `<tty>` |
| 7 | the by-id directory of the serial devices under `/dev`, with the rest of the path | `<tty>` |
| 8 | MAC address, six hex pairs joined by `:` or `-` | `<mac>` |
| 9 | Full IPv6 (eight groups) and compressed IPv6 containing `::` | `<ip6>` |
| 10 | IPv4, four dotted groups of 1 to 3 digits | `<ip>` |

MAC and IPv4 rules run twice, so two matches that are one character apart
are both replaced. The keyword rules (1 to 4) are case sensitive as listed.
IPv4 octets are not range checked, so a dotted four-number version string is
also replaced.

## Lines passed through unchanged

A line that starts with `CETRACE ` or `VERDICT ` is not touched by any rule,
so trace lines and the harness verdict stay parsable. Redact such a line by
hand if it ever holds one of the values above. (read from source)

## What it does NOT redact

The script header lists these as not covered because they are ambiguous:

- bare host names in free text (only the forms in rules 3 to 5 are found)
- IPv6 with an embedded IPv4 tail
- zone ids such as `%eth0` after an address

Beyond that list, nothing else is looked for. Not covered (inferred from the
rules above, not checked on a board):

- credentials, tokens, keys, passwords and user names
- serial numbers not introduced by the keywords of rules 1 and 2, for
  example a bare value after another label
- tty names written without the `/dev/` prefix, and by-path or by-id links
  outside that by-id directory
- MACs written in other forms (for example without separators)
- URLs, domain names and anything else not listed in the table

## Exit codes

- 0: redaction ran (read from source: the last command is `sed`, so its
  status is the script's status)
- 2: usage error (more than one argument) or `FILE` not readable; a message
  goes to stderr and nothing goes to stdout

## How a board run uses it

1. Run the scenarios (`scripts/board-scenarios.sh`) and keep the raw log
   outside the repository, for example under `$TMPDIR`.
2. Redact it: `sh scripts/redact-board-log.sh raw.log > clean.log`.
3. Read `clean.log` by eye. The table above is the whole list, so values in
   the "does not redact" part must be removed by hand.
4. Quote only `clean.log` in a doc. Raw logs never go into the repository.
5. Run the checkers on the doc. A log must pass both
   `scripts/check-no-board-secrets.sh` and `scripts/check-no-farm-ids.sh`,
   and `scripts/check-doc-links.sh` must stay clean. The redaction does not
   guarantee that these pass: a finding there means a value was left in.

## Test

    TMPDIR=<dir> sh scripts/redact-board-log.test.sh

The test is POSIX sh plus sed.
