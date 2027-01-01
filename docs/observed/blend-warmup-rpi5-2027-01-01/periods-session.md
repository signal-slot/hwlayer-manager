# Refresh periods from flip timestamps

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666 us. Steady frames compared: 7475. Left out: submission 1, the modeset frame (25), and frames that cannot be compared (0).

| log | frames | periods (value: frames) | offset (value: frames) | verdict of this log |
|---|---|---|---|---|
| warm-run01.log | 299 | 7: 292, 8: 5, 10: 1, 11: 1 | 0: 299 | agree |
| warm-run02.log | 299 | 7: 292, 8: 4, 9: 1, 10: 2 | 0: 299 | agree |
| warm-run03.log | 299 | 7: 293, 8: 4, 9: 1, 10: 1 | 0: 299 | agree |
| warm-run04.log | 299 | 7: 294, 8: 3, 10: 1, 11: 1 | 0: 299 | agree |
| warm-run05.log | 299 | 7: 292, 8: 1, 9: 4, 10: 2 | 0: 299 | agree |
| warm-run06.log | 299 | 7: 292, 8: 3, 9: 2, 10: 1, 31: 1 | 0: 299 | agree |
| warm-run07.log | 299 | 7: 292, 8: 1, 9: 3, 10: 1, 28: 1, 46: 1 | 0: 299 | agree |
| warm-run08.log | 299 | 7: 293, 8: 2, 9: 2, 10: 2 | 0: 299 | agree |
| warm-run09.log | 299 | 7: 293, 8: 1, 9: 2, 10: 2, 11: 1 | 0: 299 | agree |
| warm-run10.log | 299 | 7: 292, 8: 4, 9: 1, 10: 1, 11: 1 | 0: 299 | agree |
| warm-run11.log | 299 | 7: 293, 8: 2, 9: 3, 13: 1 | 0: 299 | agree |
| warm-run12.log | 299 | 7: 292, 8: 5, 9: 1, 12: 1 | 0: 299 | agree |
| warm-run13.log | 299 | 7: 293, 8: 1, 9: 2, 10: 2, 13: 1 | 0: 299 | agree |
| warm-run14.log | 299 | 7: 293, 8: 3, 9: 2, 11: 1 | 0: 299 | agree |
| warm-run15.log | 299 | 7: 291, 8: 3, 9: 2, 10: 2, 12: 1 | 0: 299 | agree |
| warm-run16.log | 299 | 7: 293, 8: 1, 9: 4, 10: 1 | 0: 299 | agree |
| warm-run17.log | 299 | 7: 297, 8: 1, 10: 1 | 0: 299 | agree |
| warm-run18.log | 299 | 7: 292, 8: 3, 9: 2, 11: 2 | 0: 299 | agree |
| warm-run19.log | 299 | 7: 292, 8: 2, 9: 3, 10: 1, 12: 1 | 0: 299 | agree |
| warm-run20.log | 299 | 7: 293, 8: 3, 9: 3 | 0: 299 | agree |
| cool-run1.log | 299 | 7: 292, 8: 3, 9: 2, 10: 1, 11: 1 | 0: 299 | agree |
| cool-run2.log | 299 | 7: 292, 8: 1, 9: 1, 10: 4, 12: 1 | 0: 299 | agree |
| cool-run3.log | 299 | 7: 293, 8: 2, 9: 2, 10: 2 | 0: 299 | agree |
| cool-run4.log | 299 | 7: 293, 8: 4, 9: 2 | 0: 299 | agree |
| cool-run5.log | 299 | 7: 291, 8: 1, 9: 1, 10: 1, 12: 1, 24: 1, 25: 1, 33: 1, 36: 1 | 0: 299 | agree |

Periods (value: frames): 7: 7315, 8: 63, 9: 46, 10: 29, 11: 8, 12: 5, 13: 2, 24: 1, 25: 1, 28: 1, 31: 1, 33: 1, 36: 1, 46: 1
Median periods: 7
Sequence difference minus periods (value: frames): 0: 7475
Largest distance from a whole number of periods: 0.0401
Frames with a distance above 0.10 periods: 0

Verdict: agree
