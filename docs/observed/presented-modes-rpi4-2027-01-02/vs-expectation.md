# Measured blender modes against the predictions: Raspberry Pi 4, A72

A CPU blend is not hardware composition: non-milestone evidence that never counts toward M1, M2 or M3. The verdicts judge the predictions, not the board, and choose no default mode.

Refresh period given: 16647.522 us. Logs read: without a tag. Periods are from flip timestamps; both measured figures are the median of the run medians over the steady frames (submission 1 left out).

| set | runs | predicted periods | other possible periods | measured median periods | blend refuted outside ms | measured median blend ms | verdict |
|---|---|---|---|---|---|---|---|
| opinplace | 5 | 5 | none | 5 | 58.6 to 63.8 | 61.957 | as predicted |
| opdirect | 5 | 1 | none | 1 | 1.5 to 2.2 | 2.435 | refuted |
| pminplace | 5 | 5 | none | 5 | 61.1 to 66.6 | 64.701 | as predicted |
| pmshadows1 | 5 | 4 | none | 4 | 48.4 to 53.2 | 51.728 | as predicted |
| pmshadows3 | 5 | 2 | none | 2 | 11.2 to 12.6 | 13.472 | refuted |
