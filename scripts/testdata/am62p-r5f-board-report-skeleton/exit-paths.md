# am62p-r5f-run.sh exit paths on the board, 2026-12-20

Tags: observed YYYY-MM-DD (measured on the board that day), read from source, inferred.
Every figure of this report is tagged observed 2026-12-20 or it is not a figure.
Placeholders are written `<FILL: ...>`; replace every one, delete this line, and
run the checkers named in the README before the report is cited.

Each section below is one exit never seen on the board before
(docs/am62p-r5f-unbind-run-report-2026-12-12.md).  Its result line reads
`observed 2026-12-20` with the evidence, or `not caused: <reason>`; nothing else.

## Exit 4

- Result: <FILL: `observed 2026-12-20` or `not caused: reason`>
- Command and exit status: <FILL: the run-script command line (no address) and the status it returned>
- How it was caused: <FILL: how it was caused safely, from docs/am62p-r5f-exit-paths-source.md>
- Message printed: <FILL: the script's message, or none>
- Board state afterwards: <FILL: remoteproc state, firmware restored or not>

## Exit 129 (SIGHUP)

- Result: <FILL: `observed 2026-12-20` or `not caused: reason`>
- Command and exit status: <FILL: the run-script command line (no address) and the status it returned>
- How it was caused: <FILL: signal sent to which process, and when>
- Message printed: <FILL: the script's message, or none>
- Board state afterwards: <FILL: remoteproc state, firmware restored or not>

## Exit 130 (SIGINT)

- Result: <FILL: `observed 2026-12-20` or `not caused: reason`>
- Command and exit status: <FILL: the run-script command line (no address) and the status it returned>
- How it was caused: <FILL: signal sent to which process, and when>
- Message printed: <FILL: the script's message, or none>
- Board state afterwards: <FILL: remoteproc state, firmware restored or not>

## Exit 143 (SIGTERM)

- Result: <FILL: `observed 2026-12-20` or `not caused: reason`>
- Command and exit status: <FILL: the run-script command line (no address) and the status it returned>
- How it was caused: <FILL: signal sent to which process, and when>
- Message printed: <FILL: the script's message, or none>
- Board state afterwards: <FILL: remoteproc state, firmware restored or not>

## Failed unbind

- Result: <FILL: `observed 2026-12-20` or `not caused: reason`>
- Command and exit status: <FILL: the run-script command line (no address) and the status it returned>
- How it was caused: <FILL: which stop-file line, and what the board printed>
- Message printed: <FILL: the script's message, or none>
- Board state afterwards: <FILL: remoteproc state, firmware restored or not>

## `--timeout` expiry

- Result: <FILL: `observed 2026-12-20` or `not caused: reason`>
- Command and exit status: <FILL: the run-script command line (no address) and the status it returned>
- How it was caused: <FILL: the timeout value and what the board printed>
- Message printed: <FILL: the script's message, or none>
- Board state afterwards: <FILL: remoteproc state, firmware restored or not>

## Fixes

- Script bugs found: <FILL: none, or the fix and its test in scripts/am62p-r5f-run.test.sh>

## Torizon check after the last action

Output of `scripts/am62p-torizon-check.sh`, run after the last action of the
session (the board is back on its Torizon boot chain, owner rule).  A `BOOT_ID`
line, if kept, reads `BOOT_ID <omitted>`.  The block ends on the bare
`TORIZON UP` line and nothing follows it.

```
<FILL: TORIZON UP>
```
