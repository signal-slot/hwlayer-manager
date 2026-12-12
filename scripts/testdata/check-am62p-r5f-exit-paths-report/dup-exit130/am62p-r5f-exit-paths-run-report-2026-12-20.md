# AM62P R5F run-script exit paths, board session 2026-12-20

SYNTHETIC fixture: made-up text, not a board result.

| Case | Result |
| --- | --- |
| exit 4 | not caused: no harmless way to fail the restore from outside the script |
| exit 129 (HUP) | observed 2026-12-20: run script exit status 129, restored line present |
| exit 130 (INT) | observed 2026-12-20: run script exit status 130 |
| exit 130 (INT) | observed 2026-12-20: run script exit status 130 |
| exit 143 (TERM) | observed 2026-12-20: run script exit status 143 |
| failed unbind | observed 2026-12-20: run script exit status 1, FAIL unbind line |
| --timeout expiry | host-covered: not causable on the board, see the host test |

BOOT_ID <omitted>

```
TORIZON UP
```
