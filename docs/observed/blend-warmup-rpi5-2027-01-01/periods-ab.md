# Refresh periods from flip timestamps

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666 us. Steady frames compared: 1794. Left out: submission 1, the modeset frame (6), and frames that cannot be compared (0).

| log | frames | periods (value: frames) | offset (value: frames) | verdict of this log |
|---|---|---|---|---|
| card-run1.log | 299 | 7: 292, 8: 5, 10: 1, 12: 1 | 0: 299 | agree |
| card-run3.log | 299 | 7: 293, 8: 5, 9: 1 | 0: 299 | agree |
| card-run5.log | 299 | 7: 293, 8: 4, 9: 1, 10: 1 | 0: 299 | agree |
| mem-run2.log | 299 | 7: 299 | 0: 299 | agree |
| mem-run4.log | 299 | 7: 299 | 0: 299 | agree |
| mem-run6.log | 299 | 7: 299 | 0: 299 | agree |

Periods (value: frames): 7: 1775, 8: 14, 9: 2, 10: 2, 12: 1
Median periods: 7
Sequence difference minus periods (value: frames): 0: 1794
Largest distance from a whole number of periods: 0.0398
Frames with a distance above 0.10 periods: 0

Verdict: agree
