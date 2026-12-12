# AM62P R5F readiness wait on the board, 2026-12-20

Tags: observed YYYY-MM-DD (measured on the board that day), read from source, inferred.
Every figure of this report is tagged observed 2026-12-20 or it is not a figure.
Placeholders are written `<FILL: ...>`; replace every one, delete this line, and
run the checkers named in the README before the report is cited.

## Setup

- Image: tests/board/am62p_r5f_readiness, built like the link probe (observed 2026-12-20): <FILL: west build command and exit status>
- Run through scripts/am62p-r5f-run.sh (observed 2026-12-20): <FILL: exit status per run>
- Cycle counter: R5F PMU cycle counter, flag set to wait return (read from source: docs/am62p-r5f-cycle-counter-source.md); clock <FILL: R5F clock in MHz, from the log>
- Flag set from: <FILL: timer ISR or second thread>

## Not measured

Not measured in this report: real DMA-done interrupts (the flag is set by a
timer ISR or a second thread, never by a DSS or DMA completion), the display
path, and anything that would count toward M3.  No M3 scene ran.

## Run 1

Console log of run 1, observed 2026-12-20:

```
SCENE ready: <FILL: the SCENE line of the ready case>
SCENE failed: <FILL: the SCENE line of the failed case>
SCENE timeout: <FILL: the SCENE line of the timeout case>
RESULT <FILL: PASS or FAIL, as printed>
```

| Case | Flag set to wait return | Tag |
| --- | --- | --- |
| ready | <FILL: n> cycles | observed 2026-12-20 |
| failed | <FILL: n> cycles | observed 2026-12-20 |
| timeout | <FILL: n> cycles | observed 2026-12-20 |

## Run 2

Console log of run 2, observed 2026-12-20:

```
SCENE ready: <FILL: the SCENE line of the ready case>
SCENE failed: <FILL: the SCENE line of the failed case>
SCENE timeout: <FILL: the SCENE line of the timeout case>
RESULT <FILL: PASS or FAIL, as printed>
```

| Case | Flag set to wait return | Tag |
| --- | --- | --- |
| ready | <FILL: n> cycles | observed 2026-12-20 |
| failed | <FILL: n> cycles | observed 2026-12-20 |
| timeout | <FILL: n> cycles | observed 2026-12-20 |

## Run 3

Console log of run 3, observed 2026-12-20:

```
SCENE ready: <FILL: the SCENE line of the ready case>
SCENE failed: <FILL: the SCENE line of the failed case>
SCENE timeout: <FILL: the SCENE line of the timeout case>
RESULT <FILL: PASS or FAIL, as printed>
```

| Case | Flag set to wait return | Tag |
| --- | --- | --- |
| ready | <FILL: n> cycles | observed 2026-12-20 |
| failed | <FILL: n> cycles | observed 2026-12-20 |
| timeout | <FILL: n> cycles | observed 2026-12-20 |

## Spread over the runs

- ready: min <FILL: n> cycles, max <FILL: n> cycles over 3 runs, observed 2026-12-20
- Reading: <FILL: what the spread says, or nothing> (inferred)

## Torizon check after the last action

Output of `scripts/am62p-torizon-check.sh`, run after the last action of the
session (the board is back on its Torizon boot chain, owner rule).  A `BOOT_ID`
line, if kept, reads `BOOT_ID <omitted>`.  The block ends on the bare
`TORIZON UP` line and nothing follows it.

```
<FILL: TORIZON UP>
```
