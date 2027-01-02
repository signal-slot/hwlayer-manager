# Refresh periods from flip timestamps

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666.7 us. Steady frames compared: 7475. Left out: submission 1, the modeset frame (25), and frames that cannot be compared (0).

| log | frames | periods (value: frames) | offset (value: frames) | verdict of this log |
|---|---|---|---|---|
| opdirect-run1.log | 299 | 1: 299 | 1: 299 | constant offset 1 |
| opdirect-run2.log | 299 | 1: 299 | 1: 299 | constant offset 1 |
| opdirect-run3.log | 299 | 1: 299 | 1: 299 | constant offset 1 |
| opdirect-run4.log | 299 | 1: 299 | 1: 299 | constant offset 1 |
| opdirect-run5.log | 299 | 1: 299 | 1: 299 | constant offset 1 |
| opinplace-run1.log | 299 | 8: 299 | 1: 299 | constant offset 1 |
| opinplace-run2.log | 299 | 8: 299 | 1: 299 | constant offset 1 |
| opinplace-run3.log | 299 | 8: 299 | 1: 299 | constant offset 1 |
| opinplace-run4.log | 299 | 8: 299 | 1: 299 | constant offset 1 |
| opinplace-run5.log | 299 | 8: 299 | 1: 299 | constant offset 1 |
| pminplace-run1.log | 299 | 8: 295, 9: 4 | 1: 299 | constant offset 1 |
| pminplace-run2.log | 299 | 8: 295, 9: 4 | 1: 299 | constant offset 1 |
| pminplace-run3.log | 299 | 8: 295, 9: 4 | 1: 299 | constant offset 1 |
| pminplace-run4.log | 299 | 8: 298, 9: 1 | 1: 299 | constant offset 1 |
| pminplace-run5.log | 299 | 8: 298, 9: 1 | 1: 299 | constant offset 1 |
| pmshadows1-run1.log | 299 | 6: 299 | 1: 299 | constant offset 1 |
| pmshadows1-run2.log | 299 | 6: 299 | 1: 299 | constant offset 1 |
| pmshadows1-run3.log | 299 | 6: 299 | 1: 299 | constant offset 1 |
| pmshadows1-run4.log | 299 | 6: 299 | 1: 299 | constant offset 1 |
| pmshadows1-run5.log | 299 | 6: 299 | 1: 299 | constant offset 1 |
| pmshadows3-run1.log | 299 | 4: 299 | 1: 299 | constant offset 1 |
| pmshadows3-run2.log | 299 | 4: 299 | 1: 299 | constant offset 1 |
| pmshadows3-run3.log | 299 | 4: 299 | 1: 299 | constant offset 1 |
| pmshadows3-run4.log | 299 | 4: 299 | 1: 299 | constant offset 1 |
| pmshadows3-run5.log | 299 | 4: 299 | 1: 299 | constant offset 1 |

Periods (value: frames): 1: 1495, 4: 1495, 6: 1495, 8: 2976, 9: 14
Median periods: 6
Sequence difference minus periods (value: frames): 1: 7475
Largest distance from a whole number of periods: 0.0191
Frames with a distance above 0.10 periods: 0

Verdict: constant offset 1
