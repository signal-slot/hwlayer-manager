# Trial record, board-x, 2026-01-02

Weston 13.0.1 as reported by the board (observed 2026-01-02).

## Scene 1

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| v1 | plane:31 | plane:31 | yes | yes |
| v2 | renderer | compose | yes | not measured |

The two state dumps were compared: dumps agree.
TEST_ONLY not run: display not leased.

## Units before and after

Verdict: SAME
