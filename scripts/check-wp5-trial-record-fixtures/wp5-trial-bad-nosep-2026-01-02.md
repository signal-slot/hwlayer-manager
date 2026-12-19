# Trial record, board-x, 2026-01-02

Weston 13.0.1 as reported by the board (observed 2026-01-02).

## Scene 1

The table has no separator row, so its first line is a data row too: it has
4 cells and must be reported.

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
| v1 | a | b | yes |
| v2 | renderer | compose | yes | yes |

The two state dumps were compared: dumps agree.


## Units before and after

Verdict: SAME