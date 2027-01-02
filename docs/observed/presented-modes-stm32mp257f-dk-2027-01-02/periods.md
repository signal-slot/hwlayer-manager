# Refresh periods from flip timestamps

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

Refresh period given: 16666 us. Steady frames compared: 7475. Left out: submission 1, the modeset frame (25), and frames that cannot be compared (0).

| log | frames | periods (value: frames) | offset (value: frames) | verdict of this log |
|---|---|---|---|---|
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/opdirect-run1.log | 299 | 2: 299 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/opdirect-run2.log | 299 | 2: 299 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/opdirect-run3.log | 299 | 2: 299 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/opdirect-run4.log | 299 | 2: 299 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/opdirect-run5.log | 299 | 2: 299 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/opinplace-run1.log | 299 | 11: 297, 12: 2 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/opinplace-run2.log | 299 | 11: 296, 12: 1, 13: 1, 14: 1 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/opinplace-run3.log | 299 | 11: 294, 12: 4, 13: 1 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/opinplace-run4.log | 299 | 11: 295, 12: 3, 13: 1 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/opinplace-run5.log | 299 | 11: 297, 12: 1, 13: 1 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pminplace-run1.log | 299 | 11: 288, 12: 10, 13: 1 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pminplace-run2.log | 299 | 11: 289, 12: 9, 13: 1 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pminplace-run3.log | 299 | 11: 289, 12: 10 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pminplace-run4.log | 299 | 11: 294, 12: 4, 14: 1 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pminplace-run5.log | 299 | 11: 289, 12: 9, 14: 1 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pmshadows1-run1.log | 299 | 8: 295, 9: 2, 10: 2 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pmshadows1-run2.log | 299 | 8: 294, 9: 5 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pmshadows1-run3.log | 299 | 8: 294, 9: 5 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pmshadows1-run4.log | 299 | 8: 294, 9: 4, 10: 1 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pmshadows1-run5.log | 299 | 8: 297, 9: 2 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pmshadows3-run1.log | 299 | 5: 296, 6: 3 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pmshadows3-run2.log | 299 | 5: 298, 7: 1 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pmshadows3-run3.log | 299 | 5: 298, 6: 1 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pmshadows3-run4.log | 299 | 5: 297, 6: 2 | 0: 299 | agree |
| docs/observed/presented-modes-stm32mp257f-dk-2027-01-02/pmshadows3-run5.log | 299 | 5: 296, 6: 3 | 0: 299 | agree |

Periods (value: frames): 2: 1495, 5: 1485, 6: 9, 7: 1, 8: 1474, 9: 18, 10: 3, 11: 2928, 12: 53, 13: 6, 14: 3
Median periods: 8
Sequence difference minus periods (value: frames): 0: 7475
Largest distance from a whole number of periods: 0.0020
Frames with a distance above 0.10 periods: 0

Verdict: agree
