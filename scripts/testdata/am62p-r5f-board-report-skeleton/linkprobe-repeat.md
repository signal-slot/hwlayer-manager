# M3-03 link probe, repeat runs on the board, 2026-12-20

Tags: observed YYYY-MM-DD (measured on the board that day), read from source, inferred.
Every figure of this report is tagged observed 2026-12-20 or it is not a figure.
Placeholders are written `<FILL: ...>`; replace every one, delete this line, and
run the checkers named in the README before the report is cited.

Addendum to docs/am62p-r5f-link-probe-run-report-2026-12-12.md: the same image,
5 more runs, to see how often scene 10 sees a mid-write (read from source:
docs/am62p-r5f-scene10-mid-write-source.md).  The link probe has no display; the stub
hardware layer is the one under test.

## Per-run scene 10 mid-write count

Counts read off each run's console log, observed 2026-12-20.

| Run | RESULT | Scene 10 mid-write count | Tag |
| --- | --- | --- | --- |
| 1 | <FILL: PASS or FAIL> | <FILL: count> | observed 2026-12-20 |
| 2 | <FILL: PASS or FAIL> | <FILL: count> | observed 2026-12-20 |
| 3 | <FILL: PASS or FAIL> | <FILL: count> | observed 2026-12-20 |
| 4 | <FILL: PASS or FAIL> | <FILL: count> | observed 2026-12-20 |
| 5 | <FILL: PASS or FAIL> | <FILL: count> | observed 2026-12-20 |

Runs with a mid-write: <FILL: n> of 5, observed 2026-12-20.

## Not measured

Not measured: display, real DMA-done interrupts, and anything counting toward M3.

## Torizon check after the last action

Output of `scripts/am62p-torizon-check.sh`, run after the last action of the
session (the board is back on its Torizon boot chain, owner rule).  A `BOOT_ID`
line, if kept, reads `BOOT_ID <omitted>`.  The block ends on the bare
`TORIZON UP` line and nothing follows it.

```
<FILL: TORIZON UP>
```
