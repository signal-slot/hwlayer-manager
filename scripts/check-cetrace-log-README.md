# check-cetrace-log.sh

Checks that one raw `m2scene` log is complete enough to feed
`scripts/trace-to-metrics.py` (formats: `docs/trace-format.md`,
`scripts/trace-to-metrics-README.md`).

    sh scripts/check-cetrace-log.sh LOG [MIN_FRAMES]

`MIN_FRAMES` defaults to 300. Per log it checks:

- a `# date: YYYY-MM-DD` line is present (repeats must agree);
- there are `CETRACE` lines and every one starts with `CETRACE v=1 `;
- at least `MIN_FRAMES` `ev=latched` events;
- exactly one `RESULT` line carrying `committed=`, `latched=`, `dropped=`
  and `timeouts=`.

Output is `OK <log> frames=<n>` (exit 0), or one `FAIL <log>: <reason>`
line per problem (exit 1). Usage errors exit 2. POSIX sh with `tr` and
`awk` only.

## What it does not say

It checks the **form** of the log, not hardware truth. It does not check
that the numbers are plausible, that the run was on a board, that the
scene was on the panel, or that the figures mean anything for M1, M2 or
M3 (they do not: these are non-milestone figures). Whether a log counts
as a hardware result stays with its `# not a hardware result` comment and
the observed page.

Self-test: `sh scripts/check-cetrace-log.test.sh`.
