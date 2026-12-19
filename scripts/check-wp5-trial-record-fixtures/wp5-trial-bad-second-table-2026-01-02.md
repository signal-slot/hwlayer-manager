# Trial record, board-x, 2026-01-02

Weston 13.0.1 as reported by the board (observed 2026-01-02).

Two scene tables. The second one has a row with 4 cells; the checker must not
stop at the first table.

## Scene 1

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| v1 | plane:31 | plane:31 | yes | yes |
| v2 | renderer | compose | yes | yes |

## Scene 2

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| v1 | plane:33 | plane:33 | yes | yes |
| v2 | renderer | compose | yes |

The two state dumps were compared: dumps agree.


## Units before and after

Verdict: SAME