# Measured blender modes against the predictions: reTerminal CM4, A72

A CPU blend is not hardware composition: non-milestone evidence that never counts toward M1, M2 or M3. The verdicts judge the predictions, not the board, and choose no default mode.

Refresh period given: 16666.667 us. Logs read: without a tag. Periods are from flip timestamps; both measured figures are the median of the run medians over the steady frames (submission 1 left out).

| set | runs | predicted periods | other possible periods | measured median periods | blend refuted outside ms | measured median blend ms | verdict |
|---|---|---|---|---|---|---|---|
| opinplace | 5 | 8 | none | 8 | 108.0 to 119.3 | 114.246 | as predicted |
| opdirect | 5 | 1 | none | 1 | 2.9 to 4.3 | 4.407 | refuted |
| pminplace | 5 | 8 | none | 8 | 113.3 to 125.2 | 119.580 | as predicted |
| pmshadows1 | 5 | 6 | 7 | 7 | 90.2 to 100.8 | 94.520 | possible |
| pmshadows3 | 5 | 2 | none | 2 | 22.4 to 25.8 | 24.117 | as predicted |
