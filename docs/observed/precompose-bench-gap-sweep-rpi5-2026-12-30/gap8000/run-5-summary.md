Table: precompose-bench v1, observed 2026-12-30T18:59:36Z, soc raspberrypi,5-model-b, output 1920x1080, format XR24, 100 iterations per case, paced: gap_us=8000 (idle sleep before each iteration).

| case | dst | src | covered px | path | ns/frame median | ns/frame min-max | ns/covered px |
|---|---|---|---|---|---|---|---|
| 960x540-opaque-shadow-frame-refresh | 960x540 | 960x540 | 518400 | shadow-frame-refresh | 1265585 | 1248419-1431233 | 2.44 |
| 960x540-opaque-shadow-frame-blend | 960x540 | 960x540 | 518400 | shadow-frame-blend | 32700240 | 32625537-33423903 | 63.08 |
| 960x540-opaque-shadow-frame-copy | 960x540 | 960x540 | 518400 | shadow-frame-copy | 443386 | 372980-854644 | 0.86 |
| 960x540-opaque-shadow-frame | 960x540 | 960x540 | 518400 | shadow-frame | 34411267 | 34278806-35268225 | 66.38 |
| 960x540-opaque-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-refresh | 1278622 | 1263104-1361234 | 2.47 |
| 960x540-opaque-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-blend | 4439660 | 4433827-4517882 | 8.56 |
| 960x540-opaque-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-copy | 412405 | 394479-568053 | 0.80 |
| 960x540-opaque-shadow-frame-heapsrc | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc | 6129966 | 6104428-6388261 | 11.82 |
| 960x540-premul100-shadow-frame-refresh | 960x540 | 960x540 | 518400 | shadow-frame-refresh | 1277456 | 1262011-1350733 | 2.46 |
| 960x540-premul100-shadow-frame-blend | 960x540 | 960x540 | 518400 | shadow-frame-blend | 34497491 | 34427973-35298153 | 66.55 |
| 960x540-premul100-shadow-frame-copy | 960x540 | 960x540 | 518400 | shadow-frame-copy | 426645 | 383960-588497 | 0.82 |
| 960x540-premul100-shadow-frame | 960x540 | 960x540 | 518400 | shadow-frame | 36204851 | 36079926-37137660 | 69.84 |
| 960x540-premul100-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-refresh | 1294919 | 1281345-1447640 | 2.50 |
| 960x540-premul100-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-blend | 4925657 | 4908028-5095731 | 9.50 |
| 960x540-premul100-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-copy | 440497 | 427017-548645 | 0.85 |
| 960x540-premul100-shadow-frame-heapsrc | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc | 6660888 | 6633222-7089034 | 12.85 |
| 960x540-premul25-shadow-frame-refresh | 960x540 | 960x540 | 129600 | shadow-frame-refresh | 1275863 | 1259715-1395585 | 9.84 |
| 960x540-premul25-shadow-frame-blend | 960x540 | 960x540 | 129600 | shadow-frame-blend | 12346061 | 12319357-12951613 | 95.26 |
| 960x540-premul25-shadow-frame-copy | 960x540 | 960x540 | 129600 | shadow-frame-copy | 408257 | 373702-790403 | 3.15 |
| 960x540-premul25-shadow-frame | 960x540 | 960x540 | 129600 | shadow-frame | 14030347 | 13968385-14780084 | 108.26 |
| 960x540-premul25-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-refresh | 1286641 | 1273382-1346288 | 9.93 |
| 960x540-premul25-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-blend | 1645343 | 1637602-1731268 | 12.70 |
| 960x540-premul25-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-copy | 426201 | 402776-776477 | 3.29 |
| 960x540-premul25-shadow-frame-heapsrc | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc | 3356574 | 3323722-3726053 | 25.90 |
| 1920x1080-opaque-shadow-frame-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-refresh | 5196026 | 5172361-5233693 | 2.51 |
| 1920x1080-opaque-shadow-frame-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-blend | 131361626 | 131122401-133803334 | 63.35 |
| 1920x1080-opaque-shadow-frame-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-copy | 1381325 | 1323659-1455659 | 0.67 |
| 1920x1080-opaque-shadow-frame | 1920x1080 | 1920x1080 | 2073600 | shadow-frame | 137960309 | 137667364-140321316 | 66.53 |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-refresh | 5208860 | 5197638-5657821 | 2.51 |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-blend | 17479812 | 17468257-17539552 | 8.43 |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-copy | 1333678 | 1311437-1711121 | 0.64 |
| 1920x1080-opaque-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc | 24030739 | 23992203-24494921 | 11.59 |
| 1920x1080-premul100-shadow-frame-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-refresh | 5196879 | 5175361-5935876 | 2.51 |
| 1920x1080-premul100-shadow-frame-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-blend | 138696193 | 138390691-139326074 | 66.89 |
| 1920x1080-premul100-shadow-frame-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-copy | 1381900 | 1322067-1487973 | 0.67 |
| 1920x1080-premul100-shadow-frame | 1920x1080 | 1920x1080 | 2073600 | shadow-frame | 145269433 | 144935472-146029969 | 70.06 |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-refresh | 5219472 | 5207621-5304954 | 2.52 |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-blend | 19283804 | 19261156-19550951 | 9.30 |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-copy | 1342400 | 1325789-1654102 | 0.65 |
| 1920x1080-premul100-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc | 25845787 | 25806733-26196545 | 12.46 |
| 1920x1080-premul25-shadow-frame-refresh | 1920x1080 | 1920x1080 | 518400 | shadow-frame-refresh | 5177250 | 5163454-5474693 | 9.99 |
| 1920x1080-premul25-shadow-frame-blend | 1920x1080 | 1920x1080 | 518400 | shadow-frame-blend | 49354941 | 49276609-50170067 | 95.21 |
| 1920x1080-premul25-shadow-frame-copy | 1920x1080 | 1920x1080 | 518400 | shadow-frame-copy | 1312808 | 1274604-1503714 | 2.53 |
| 1920x1080-premul25-shadow-frame | 1920x1080 | 1920x1080 | 518400 | shadow-frame | 55853647 | 55754519-56702403 | 107.74 |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-refresh | 5213139 | 5198880-5804636 | 10.06 |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-blend | 6649280 | 6634261-6908167 | 12.83 |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-copy | 1307104 | 1287549-1371511 | 2.52 |
| 1920x1080-premul25-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc | 13167746 | 13139430-13887205 | 25.40 |

Verdict: OK, 48 cases parsed from a well-formed v1 log; timings only, not a display result.
