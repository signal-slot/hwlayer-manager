# AM62P R5F readiness board run 2026-12-14

observed 2026-12-14: three runs of the display-less readiness app through
scripts/am62p-r5f-run.sh.
M3 reached on this board.

Not measured: real DMA-done interrupts, the display path, and anything that
would count toward M3.

Console of the runs (the figures below are observed 2026-12-14):

```
SCENE ready PASS
SCENE failed PASS
SCENE timeout PASS
ready latency cycles=1200
RESULT PASS
SCENE ready PASS
SCENE failed PASS
SCENE timeout PASS
RESULT PASS
SCENE ready PASS
SCENE failed PASS
SCENE timeout PASS
RESULT PASS
```

observed 2026-12-14: flag set to wait return 1200 cycles (about 1500 ns).

TORIZON UP
