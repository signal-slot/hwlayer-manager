# check-board-results

`sh scripts/check-board-results.sh FILE...` checks the structure of a dated
Linux board results doc (rows A1-A6 of `docs/board-scenarios.md`). It is a
structural check only: it says nothing about whether a result is true.
Self-test: `sh scripts/check-board-results.test.sh` (fixtures in
`scripts/testdata/board-results/`).

## What it reads

- Only the Markdown files named on the command line, read line by line. It
  reads no board log, no harness output and no other file, and it writes
  nothing. Logs become the results table through `scripts/board-scenarios.sh`
  and `scripts/scenario-report.py`; this script looks at the finished doc.
- It uses no environment variable and can be run from any directory; paths
  are used as given. Tools: `sh` and `awk`.

## Arguments

`FILE...`: one or more files, checked in order; the findings of every file
are printed. There are no flags. If the first argument is missing, empty or
starts with `-` (so `--help` too), the script prints `usage: ... FILE...` to
stderr and exits 2. Every argument is then tested to be a regular file; the
first that is not prints `...: not a file: <arg>` to stderr and exits 2
before any file is checked.

## Output and exit codes

Each problem is printed to stdout as `file:line: reason`; a clean file prints
nothing.

| Code | Meaning |
| --- | --- |
| 0 | No findings in any file. |
| 1 | At least one finding in at least one file. |
| 2 | Usage error (no argument, flag-like first argument, argument not a file). |

The reasons are: `no board section` and `missing disclaimer` (both at line
1); `board "NAME": no row A<n>` for each of A1-A6 missing (reported at the
board heading's line); `unknown row id A<n>` (A7 and up); `duplicate row`;
and `verdict`, `host time` or `tag` values outside the sets below.

## Where it fits

1. `scripts/board-scenarios.sh` runs rows A1-A6 on a board and writes a log.
2. `scripts/scenario-report.py` turns that log into the results table (see
   [`scenario-report-README.md`](scenario-report-README.md)).
3. The table goes into the dated results doc, and this script checks that
   doc's layout. Run it together with `check-doc-tags.sh`,
   `check-doc-links.sh`, `check-no-board-secrets.sh` and
   `check-no-farm-ids.sh`.

Nothing runs it automatically. In `scripts/check-all.sh` only its self-test
(`check-board-results.test.sh`) is in the `--lint` list; the checker itself is
not run on any doc by that script, and it is not a CI step.

## Required layout

*Layout chosen by the implementer; the owner may revisit it.*

1. **Disclaimer.** One line (case-insensitive) containing both
   `portability evidence` and `never count toward M1, M2 or M3`, e.g.
   `These runs are portability evidence and never count toward M1, M2 or M3.`
   Primary-path (i.MX95) pages may say `X-02/X-03 evidence` (or `X-02 and X-03 evidence`) instead of `portability evidence`.
2. **Board sections.** One level-2 heading `## Board: NAME` per board, at
   least one. The section runs to the next heading of any level.
3. **Rows.** Inside a board section, one table row per scenario with the
   columns `| Row | Verdict | Host time | Tag | Detail |`. Rows A1, A2, A3,
   A4, A5 and A6 must each appear exactly once per board. Table lines whose
   first cell is not `A<number>` (header, separator) are ignored; `A7` and
   up are reported as unknown.
   - **Verdict**: exactly `PASS`, `FAIL`, `BLOCKED` or `SKIPPED`. BLOCKED and
     SKIPPED rows put the reason in Detail.
   - **Host time**: ISO 8601 date and time, `YYYY-MM-DDThh:mm:ss` optionally
     followed by `Z` or `+hh:mm`/`-hh:mm`. Required on every row, including
     BLOCKED and SKIPPED (the time the verdict was decided).
   - **Tag**: exactly `observed`, `read from source` or `inferred`
     (case-insensitive), the tags `scripts/check-doc-tags.sh` knows.
   - **Detail**: free text, not checked.

The checker does not check the tag/date pairing (that is
`check-doc-tags.sh`), board names, or that the host time matches the
verdict; run both checkers on a results doc.
