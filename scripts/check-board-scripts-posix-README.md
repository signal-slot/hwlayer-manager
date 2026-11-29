# check-board-scripts-posix.sh

Board sessions run helper scripts with the board's `/bin/sh`, often dash.
This check catches bash-only syntax on the host before a session.

    scripts/check-board-scripts-posix.sh [script ...]

With no arguments it checks `scripts/proc-sample.sh`, `drm-info.sh`,
`display-state.sh`, `board-metrics-run.sh`, `drm-holders.sh` and
`cpu-clock-context.sh`. Output, one line per script (or per finding):

- `ok <path>`
- `skip <path>: not present` (not a failure)
- `fail <path>:<line>: <reason>`

Exit status is 1 if any `fail` was printed. Each script is parsed with
`dash -n`; when dash is missing it prints a `note:` line and uses `sh -n`,
which on many hosts is bash and so accepts more than dash does.

Bashism greps (full-line comments skipped): `[[`, `==` inside `[ ]`,
`function name`, `local -`, dollar-single-quote strings, array
assignment/expansion, here-strings, `source `, `echo -e`. They are text
matches, so a match inside a string or heredoc is a false positive; report
it rather than hiding it. The check does not catch dash runtime bugs
(for example `08` read as octal in arithmetic).

Self-test: `sh scripts/check-board-scripts-posix.test.sh` (fixtures in a temp
dir). It does not need dash.
