Table: precompose-bench v1, observed 2026-12-30T18:41:34Z, soc raspberrypi,5-model-b, output 1920x1080, format XR24, 100 iterations per case.

| case | dst | src | covered px | path | ns/frame median | ns/frame min-max | ns/covered px |
|---|---|---|---|---|---|---|---|
| 960x540-opaque-shadow-frame-refresh | 960x540 | 960x540 | 518400 | shadow-frame-refresh | 1258701 | 1247238-1571181 | 2.43 |
| 960x540-opaque-shadow-frame-blend | 960x540 | 960x540 | 518400 | shadow-frame-blend | 32695365 | 32644030-40590659 | 63.07 |
| 960x540-opaque-shadow-frame-copy | 960x540 | 960x540 | 518400 | shadow-frame-copy | 439407 | 417517-702239 | 0.85 |
| 960x540-opaque-shadow-frame | 960x540 | 960x540 | 518400 | shadow-frame | 34392844 | 34326603-42728302 | 66.34 |
| 960x540-opaque-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-refresh | 1270941 | 1259646-1897977 | 2.45 |
| 960x540-opaque-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-blend | 4432842 | 4426119-4492693 | 8.55 |
| 960x540-opaque-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-copy | 392222 | 380185-517647 | 0.76 |
| 960x540-opaque-shadow-frame-heapsrc | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc | 6097596 | 6079856-6908317 | 11.76 |
| 960x540-premul100-shadow-frame-refresh | 960x540 | 960x540 | 518400 | shadow-frame-refresh | 1262589 | 1249441-1345182 | 2.44 |
| 960x540-premul100-shadow-frame-blend | 960x540 | 960x540 | 518400 | shadow-frame-blend | 34475420 | 34419381-37263357 | 66.50 |
| 960x540-premul100-shadow-frame-copy | 960x540 | 960x540 | 518400 | shadow-frame-copy | 431907 | 370036-639832 | 0.83 |
| 960x540-premul100-shadow-frame | 960x540 | 960x540 | 518400 | shadow-frame | 36172286 | 36089954-39040168 | 69.78 |
| 960x540-premul100-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-refresh | 1289960 | 1283645-1902885 | 2.49 |
| 960x540-premul100-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-blend | 4925267 | 4908063-5159044 | 9.50 |
| 960x540-premul100-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-copy | 436981 | 426277-540666 | 0.84 |
| 960x540-premul100-shadow-frame-heapsrc | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc | 6654467 | 6624540-7485483 | 12.84 |
| 960x540-premul25-shadow-frame-refresh | 960x540 | 960x540 | 129600 | shadow-frame-refresh | 1266238 | 1255571-1355071 | 9.77 |
| 960x540-premul25-shadow-frame-blend | 960x540 | 960x540 | 129600 | shadow-frame-blend | 12338158 | 12321362-12978990 | 95.20 |
| 960x540-premul25-shadow-frame-copy | 960x540 | 960x540 | 129600 | shadow-frame-copy | 373332 | 351296-575406 | 2.88 |
| 960x540-premul25-shadow-frame | 960x540 | 960x540 | 129600 | shadow-frame | 13979635 | 13948524-14806633 | 107.87 |
| 960x540-premul25-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-refresh | 1280719 | 1277368-1297127 | 9.88 |
| 960x540-premul25-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-blend | 1645645 | 1637460-1741403 | 12.70 |
| 960x540-premul25-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-copy | 409407 | 399554-527573 | 3.16 |
| 960x540-premul25-shadow-frame-heapsrc | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc | 3336770 | 3323511-3566103 | 25.75 |
| 1920x1080-opaque-shadow-frame-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-refresh | 5196582 | 5169878-5992895 | 2.51 |
| 1920x1080-opaque-shadow-frame-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-blend | 131357822 | 131066236-132215028 | 63.35 |
| 1920x1080-opaque-shadow-frame-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-copy | 1376274 | 1323516-1469978 | 0.66 |
| 1920x1080-opaque-shadow-frame | 1920x1080 | 1920x1080 | 2073600 | shadow-frame | 137925215 | 137588335-138852033 | 66.51 |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-refresh | 5223546 | 5208397-5650452 | 2.52 |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-blend | 17478855 | 17469577-17548207 | 8.43 |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-copy | 1320701 | 1294071-1429497 | 0.64 |
| 1920x1080-opaque-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc | 24026472 | 23987453-24516452 | 11.59 |
| 1920x1080-premul100-shadow-frame-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-refresh | 5198786 | 5173732-5917063 | 2.51 |
| 1920x1080-premul100-shadow-frame-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-blend | 138820669 | 138464424-139550413 | 66.95 |
| 1920x1080-premul100-shadow-frame-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-copy | 1387220 | 1313109-1440016 | 0.67 |
| 1920x1080-premul100-shadow-frame | 1920x1080 | 1920x1080 | 2073600 | shadow-frame | 145408655 | 145006689-146179791 | 70.12 |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-refresh | 5222268 | 5209491-5830193 | 2.52 |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-blend | 19336928 | 19314280-19781891 | 9.33 |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-copy | 1333757 | 1315961-1494053 | 0.64 |
| 1920x1080-premul100-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc | 25899583 | 25857065-26593878 | 12.49 |
| 1920x1080-premul25-shadow-frame-refresh | 1920x1080 | 1920x1080 | 518400 | shadow-frame-refresh | 5183861 | 5164977-5912973 | 10.00 |
| 1920x1080-premul25-shadow-frame-blend | 1920x1080 | 1920x1080 | 518400 | shadow-frame-blend | 49403177 | 49314951-50196411 | 95.30 |
| 1920x1080-premul25-shadow-frame-copy | 1920x1080 | 1920x1080 | 518400 | shadow-frame-copy | 1303471 | 1274989-1458173 | 2.51 |
| 1920x1080-premul25-shadow-frame | 1920x1080 | 1920x1080 | 518400 | shadow-frame | 55894605 | 55779511-56918002 | 107.82 |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-refresh | 5224645 | 5203071-5398848 | 10.08 |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-blend | 6673542 | 6658986-6947262 | 12.87 |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-copy | 1287954 | 1271768-1990411 | 2.48 |
| 1920x1080-premul25-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc | 13187843 | 13154344-13889653 | 25.44 |

Verdict: OK, 48 cases parsed from a well-formed v1 log; timings only, not a display result.
