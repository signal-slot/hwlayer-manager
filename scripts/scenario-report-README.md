# scenario-report

`python3 scripts/scenario-report.py --board NAME [--pictures FILE] [--disclaimer] LOG...`
turns the output of `scripts/board-scenarios.sh` into one board section of a
dated Linux board results doc, in the layout `scripts/check-board-results.sh`
requires (`scripts/check-board-results-README.md`). Python 3, standard library
only. Self-test: `sh scripts/scenario-report.test.sh`.

## Input

- `LOG...`: one or more captures of `board-scenarios.sh` stdout (lines
  `A1 startup PASS`). If a log also contains the `result.txt` text
  (`SCENARIO name RESULT`, then evidence and `failed:` / `BLOCKED:` lines),
  the `failed:` and `BLOCKED:` reasons go into Detail. A later log, or a later
  line, replaces an earlier one for the same row.
- **Per-row host time.** `board-scenarios.sh` records, for every row (also
  BLOCKED, SKIPPED/NOT-RUN and FAIL), `host_start=` and `host_end=` (UTC
  `YYYY-MM-DDThh:mm:ssZ`) and `host_seconds=` (whole seconds, end minus
  start). They are in each row's `result.txt` (one line each, after the
  `SCENARIO` line) and appended to the summary line:
  `A1 startup PASS host_start=... host_end=... host_seconds=9`. The report
  accepts both forms, shows them in Detail, and uses `host_start` as the
  row's Host time unless a prefix or `host time:` line gives one.
- **Trace lines.** The `trace:` evidence lines of a row's `result.txt`
  (`trace: commit=3 latched=3 ...`, or `trace: none (blocked)`) are copied
  verbatim into that row's Detail, after the host-time fields and the
  `failed:` / `BLOCKED:` reasons, in log order. Rows without such lines get
  nothing added. Only lines starting `trace: ` count here.
  A record is well-formed if it is `trace: none ...` or only `key=<digits>`
  pairs. A row with any other `trace:` record (for example `latched=sixty`)
  is flagged invalid: the record is still copied as written, the well-formed
  records keep their counts, and `trace invalid: N malformed` is added after
  them (N = malformed records of that row). Other columns are unchanged.
  A line that does not start `trace: ` is not a trace record and is ignored.
  Test: `sh scripts/scenario-report-trace.test.sh`.
- **Trace failures.** A `trace failure: ...` line (in a row's `result.txt`
  block, or on the summary stream as `A1 startup trace failure: ...`) is
  copied verbatim into that row's Detail after its `trace:` lines, so a row
  that fails only on a trace-count mismatch shows the reason. The same text
  seen in both places is shown once. A `trace failure:` line that belongs to
  no row (before any row header) is ignored, like other stray lines.
- **Host time otherwise.** If the log has no such fields, the caller supplies it,
  either as a prefix (`2026-11-28T10:05:00Z A3 stop-restart PASS`) or as a
  line `host time: 2026-11-28T10:00:00Z` that covers the rows after it. The
  format is ISO 8601 `YYYY-MM-DDThh:mm:ss[Z|+hh:mm]`.
- `--pictures FILE`: `picture-hook.sh`'s `pictures.log`
  (`ROW PHASE TIME FILE VERDICT`). Each line adds `picture PHASE VERDICT` to
  that row's Detail. The file path is dropped, and the picture time is never
  used as the row's host time.

## Output

Markdown on stdout: `## Board: NAME` and a table
`| Row | Verdict | Host time | Tag | Detail |` with rows A1-A6.

- Tag is always `observed` (the row comes from a run's log).
- Verdict: `PASS`, `FAIL`, `BLOCKED`; the script's `NOT-RUN` becomes
  `SKIPPED` (Detail says `not run`).
- A row missing from every log is `BLOCKED`, Detail `not in log`.
- No host time is ever invented. If the log gives none for a row, the cell is
  left empty, Detail ends `host time missing from log`, and the exit status
  is 3 (the checker then also flags the row). Fill the time in by hand from
  your own record, or re-run with times.
- `--disclaimer` first prints the line the checker requires (`portability
  evidence ... never count toward M1, M2 or M3`). Print it once per doc; with
  several boards, give it to the first only.

Trace evidence is scoped per run, not per scenario name: the n-th `SCENARIO`
block and the n-th summary line of one name belong together, and an
`A3 name trace failure:` summary-stream line attaches to the latest summary
line of that name. A log that repeats a scenario gives each row its own
`trace:` and `trace failure:` lines. A re-run of the same row in one log
replaces that row, and the shown row carries only the later run's lines.
Logs with each scenario once are unchanged.

Provoked runs (`board-scenarios.sh --provoke`): the lines `PROVOKE <name>
PASS|FAIL host_start=.. host_end=.. host_seconds=..` and `VERDICT
provoke-<name> PASS|FAIL reason` (names `pending-loss`, `latch-timeout`) add
one row each after A6, called `provoke-<name>`: verdict, host start as the
host time, then host start/end/seconds, the VERDICT reason (the trace count
on PASS, the failure text on FAIL) and any `trace:` lines of a `SCENARIO
provoke-<name>` block. A later provoked run of one name replaces the earlier
one. Logs without these lines give exactly the output as before. Test:
`sh scripts/scenario-report-provoke.test.sh`.

A4 pre-revoke hold: a line `pre_revoke_hold ms=<N> frames=<n>` (the record
`drm-harness revoke --pre-revoke-ms` prints after `before_revoke`) inside a
row's `SCENARIO` block (or just before it) adds `pre_revoke_hold ms=<N>
frames=<n>` to that row's detail, after the reasons and before the `trace:`
lines. Without the record the output is unchanged. Test:
`sh scripts/scenario-report-prehold.test.sh`.

`NAME` is a plain label (letters, digits, `_`, `+`, `-`): no address or host
name.

## Redaction

Copied text (names, reasons, picture verdicts) is scrubbed: IPv4 and MAC
addresses, URLs, `user@host`, dotted host names (names ending in a file
extension such as `rotate.log` are kept), `serial ...` values and
`/dev/tty*`, `/dev/serial*` paths become `<redacted>`. `|` becomes `/`. This
is a heuristic: still run `scripts/check-no-board-secrets.sh` on the doc.

## Exit status

0 clean, 2 usage error (bad `--board`, missing file), 3 some row has no host
time. *The time sources, the SKIPPED mapping and the redaction rules are
choices by the implementer; the owner may revisit them.*
