Table: precompose-bench v1, observed 2026-12-30T18:47:49Z, soc raspberrypi,5-model-b, output 1920x1080, format XR24, 100 iterations per case, paced: gap_us=2000 (idle sleep before each iteration).

| case | dst | src | covered px | path | ns/frame median | ns/frame min-max | ns/covered px |
|---|---|---|---|---|---|---|---|
| 960x540-opaque-shadow-frame-refresh | 960x540 | 960x540 | 518400 | shadow-frame-refresh | 1270862 | 1250343-1375695 | 2.45 |
| 960x540-opaque-shadow-frame-blend | 960x540 | 960x540 | 518400 | shadow-frame-blend | 32689668 | 32627505-33403163 | 63.06 |
| 960x540-opaque-shadow-frame-copy | 960x540 | 960x540 | 518400 | shadow-frame-copy | 409812 | 372405-591588 | 0.79 |
| 960x540-opaque-shadow-frame | 960x540 | 960x540 | 518400 | shadow-frame | 34369602 | 34279605-35265114 | 66.30 |
| 960x540-opaque-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-refresh | 1279787 | 1265954-1630137 | 2.47 |
| 960x540-opaque-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-blend | 4427063 | 4419545-4504415 | 8.54 |
| 960x540-opaque-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-copy | 396164 | 387756-533033 | 0.76 |
| 960x540-opaque-shadow-frame-heapsrc | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc | 6100292 | 6083441-6667585 | 11.77 |
| 960x540-premul100-shadow-frame-refresh | 960x540 | 960x540 | 518400 | shadow-frame-refresh | 1270862 | 1253862-1355954 | 2.45 |
| 960x540-premul100-shadow-frame-blend | 960x540 | 960x540 | 518400 | shadow-frame-blend | 34499866 | 34427124-35191028 | 66.55 |
| 960x540-premul100-shadow-frame-copy | 960x540 | 960x540 | 518400 | shadow-frame-copy | 432645 | 377442-584311 | 0.83 |
| 960x540-premul100-shadow-frame | 960x540 | 960x540 | 518400 | shadow-frame | 36191945 | 36084983-37053663 | 69.81 |
| 960x540-premul100-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-refresh | 1294010 | 1278733-1369843 | 2.50 |
| 960x540-premul100-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-blend | 4917042 | 4904839-5096874 | 9.49 |
| 960x540-premul100-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-copy | 438720 | 428998-551237 | 0.85 |
| 960x540-premul100-shadow-frame-heapsrc | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc | 6648197 | 6628234-6974288 | 12.82 |
| 960x540-premul25-shadow-frame-refresh | 960x540 | 960x540 | 129600 | shadow-frame-refresh | 1270269 | 1253807-1818636 | 9.80 |
| 960x540-premul25-shadow-frame-blend | 960x540 | 960x540 | 129600 | shadow-frame-blend | 12354364 | 12333161-13004268 | 95.33 |
| 960x540-premul25-shadow-frame-copy | 960x540 | 960x540 | 129600 | shadow-frame-copy | 389720 | 366219-549367 | 3.01 |
| 960x540-premul25-shadow-frame | 960x540 | 960x540 | 129600 | shadow-frame | 14014372 | 13968724-14904699 | 108.14 |
| 960x540-premul25-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-refresh | 1283455 | 1271955-1325825 | 9.90 |
| 960x540-premul25-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-blend | 1645045 | 1640063-1748340 | 12.69 |
| 960x540-premul25-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-copy | 411423 | 400831-743717 | 3.17 |
| 960x540-premul25-shadow-frame-heapsrc | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc | 3339830 | 3327293-3667958 | 25.77 |
| 1920x1080-opaque-shadow-frame-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-refresh | 5198060 | 5174615-5225783 | 2.51 |
| 1920x1080-opaque-shadow-frame-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-blend | 131373938 | 131071665-132213551 | 63.36 |
| 1920x1080-opaque-shadow-frame-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-copy | 1383769 | 1332677-1521880 | 0.67 |
| 1920x1080-opaque-shadow-frame | 1920x1080 | 1920x1080 | 2073600 | shadow-frame | 137965956 | 137600792-138859324 | 66.53 |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-refresh | 5208932 | 5189060-5280302 | 2.51 |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-blend | 17493469 | 17485209-17542431 | 8.44 |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-copy | 1329436 | 1301456-2252153 | 0.64 |
| 1920x1080-opaque-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc | 24037186 | 23994614-24949886 | 11.59 |
| 1920x1080-premul100-shadow-frame-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-refresh | 5194229 | 5175396-5244378 | 2.50 |
| 1920x1080-premul100-shadow-frame-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-blend | 138744760 | 138453767-139333770 | 66.91 |
| 1920x1080-premul100-shadow-frame-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-copy | 1396770 | 1335937-1476491 | 0.67 |
| 1920x1080-premul100-shadow-frame | 1920x1080 | 1920x1080 | 2073600 | shadow-frame | 145320153 | 144979491-145993954 | 70.08 |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-refresh | 5210508 | 5195267-5257896 | 2.51 |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-blend | 19336114 | 19307631-19657110 | 9.32 |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-copy | 1335011 | 1312715-1415159 | 0.64 |
| 1920x1080-premul100-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc | 25883131 | 25839557-26242591 | 12.48 |
| 1920x1080-premul25-shadow-frame-refresh | 1920x1080 | 1920x1080 | 518400 | shadow-frame-refresh | 5170101 | 5153953-5898318 | 9.97 |
| 1920x1080-premul25-shadow-frame-blend | 1920x1080 | 1920x1080 | 518400 | shadow-frame-blend | 49366672 | 49275190-50175316 | 95.23 |
| 1920x1080-premul25-shadow-frame-copy | 1920x1080 | 1920x1080 | 518400 | shadow-frame-copy | 1311623 | 1282030-1419973 | 2.53 |
| 1920x1080-premul25-shadow-frame | 1920x1080 | 1920x1080 | 518400 | shadow-frame | 55848061 | 55746376-56759200 | 107.73 |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-refresh | 5207953 | 5192341-5708487 | 10.05 |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-blend | 6666945 | 6655963-6932184 | 12.86 |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-copy | 1290900 | 1272012-1400178 | 2.49 |
| 1920x1080-premul25-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc | 13162187 | 13138872-13874128 | 25.39 |

Verdict: OK, 48 cases parsed from a well-formed v1 log; timings only, not a display result.
