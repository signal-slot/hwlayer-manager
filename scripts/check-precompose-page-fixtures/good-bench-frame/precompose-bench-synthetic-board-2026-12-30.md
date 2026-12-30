# precompose-bench on a synthetic board (Cortex-A53), observed 2026-12-30

SYNTHETIC FIXTURE for check-precompose-page.test.sh: made-up numbers, not a board run.
Tags: **observed 2026-12-30**, **inferred**, **not measured**.

**A CPU blend is not hardware composition and never counts toward M1, M2 or M3.**

## Session

| Item | Value | Tag |
| --- | --- | --- |
| cpufreq | governor `ondemand` before and after; pinned `performance` for the runs, then restored | observed 2026-12-30 |
| Clock | 1200000 kHz before, 1600000 kHz during, 1200000 kHz after | observed 2026-12-30 |
| Temperature | 41.2 °C before, 47.9 °C after (thermal_zone0) | observed 2026-12-30 |
| Dumb-buffer mapping attribute | the kernel does not expose it | not measured |

## Results

Table 1: blend time per frame and per covered pixel, 5 runs, observed 2026-12-30.

| overlay | covered px | blend ns/px | heap ns/px | shadow-blend ns/px | shadow-copy ns/px | shadow ns/px |
| --- | --- | --- | --- | --- | --- | --- |
| 256x256 opaque | 65536 | 200.0 | 20.0 | 20.0 | 40.0 | 60.0 |

The shadow path beats the mapped blend here (inferred from one synthetic table).

## One frame

The one-frame path (shadow-frame). The frame period is 16.667 ms (60 Hz). SYNTHETIC numbers.

| overlay | path | total ms |
| --- | --- | --- |
| 256x256 opaque | shadow-frame | 4.6 |
| 1920x1080 opaque | shadow-frame | 34.7 |

The median total fits the frame period for 256x256 and not for 1920x1080 (inferred).
