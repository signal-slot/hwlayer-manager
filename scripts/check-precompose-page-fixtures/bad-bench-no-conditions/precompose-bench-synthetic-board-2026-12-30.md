# precompose-bench on a synthetic board (Cortex-A53), observed 2026-12-30

SYNTHETIC FIXTURE for check-precompose-page.test.sh: made-up numbers, not a board run.
Tags: **observed 2026-12-30**, **inferred**, **not measured**.

**A CPU blend is not hardware composition and never counts toward M1, M2 or M3.**

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Clock | 1200000 kHz before, 1600000 kHz during, 1200000 kHz after | observed 2026-12-30 |

## Results

Table 1: blend time per frame and per covered pixel, 5 runs, observed 2026-12-30.

| overlay | covered px | blend ns/px | heap ns/px | shadow-blend ns/px | shadow-copy ns/px | shadow ns/px |
| --- | --- | --- | --- | --- | --- | --- |
| 256x256 opaque | 65536 | 200.0 | 20.0 | 20.0 | 40.0 | 60.0 |

The shadow path beats the mapped blend here (inferred from one synthetic table).
