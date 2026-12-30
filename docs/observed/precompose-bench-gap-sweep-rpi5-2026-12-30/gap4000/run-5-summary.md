Table: precompose-bench v1, observed 2026-12-30T18:54:27Z, soc raspberrypi,5-model-b, output 1920x1080, format XR24, 100 iterations per case, paced: gap_us=4000 (idle sleep before each iteration).

| case | dst | src | covered px | path | ns/frame median | ns/frame min-max | ns/covered px |
|---|---|---|---|---|---|---|---|
| 960x540-opaque-shadow-frame-refresh | 960x540 | 960x540 | 518400 | shadow-frame-refresh | 1267940 | 1253329-1369792 | 2.45 |
| 960x540-opaque-shadow-frame-blend | 960x540 | 960x540 | 518400 | shadow-frame-blend | 32702024 | 32637376-33408891 | 63.08 |
| 960x540-opaque-shadow-frame-copy | 960x540 | 960x540 | 518400 | shadow-frame-copy | 442536 | 369351-588202 | 0.85 |
| 960x540-opaque-shadow-frame | 960x540 | 960x540 | 518400 | shadow-frame | 34410462 | 34279333-35257589 | 66.38 |
| 960x540-opaque-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-refresh | 1280033 | 1267533-1919901 | 2.47 |
| 960x540-opaque-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-blend | 4432930 | 4424967-4494004 | 8.55 |
| 960x540-opaque-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-copy | 401221 | 383277-526887 | 0.77 |
| 960x540-opaque-shadow-frame-heapsrc | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc | 6114647 | 6083462-6940792 | 11.80 |
| 960x540-premul100-shadow-frame-refresh | 960x540 | 960x540 | 518400 | shadow-frame-refresh | 1270793 | 1256330-1449736 | 2.45 |
| 960x540-premul100-shadow-frame-blend | 960x540 | 960x540 | 518400 | shadow-frame-blend | 34481388 | 34410388-35195571 | 66.52 |
| 960x540-premul100-shadow-frame-copy | 960x540 | 960x540 | 518400 | shadow-frame-copy | 430869 | 377147-643776 | 0.83 |
| 960x540-premul100-shadow-frame | 960x540 | 960x540 | 518400 | shadow-frame | 36174197 | 36067531-37151842 | 69.78 |
| 960x540-premul100-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-refresh | 1292200 | 1282440-1421125 | 2.49 |
| 960x540-premul100-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-blend | 4928799 | 4917558-5055447 | 9.51 |
| 960x540-premul100-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-copy | 439406 | 429018-633017 | 0.85 |
| 960x540-premul100-shadow-frame-heapsrc | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc | 6660238 | 6637646-6993533 | 12.85 |
| 960x540-premul25-shadow-frame-refresh | 960x540 | 960x540 | 129600 | shadow-frame-refresh | 1272662 | 1258015-1549625 | 9.82 |
| 960x540-premul25-shadow-frame-blend | 960x540 | 960x540 | 129600 | shadow-frame-blend | 12346497 | 12327645-12988180 | 95.27 |
| 960x540-premul25-shadow-frame-copy | 960x540 | 960x540 | 129600 | shadow-frame-copy | 399980 | 370221-572072 | 3.09 |
| 960x540-premul25-shadow-frame | 960x540 | 960x540 | 129600 | shadow-frame | 14022566 | 13971937-14814582 | 108.20 |
| 960x540-premul25-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-refresh | 1284385 | 1274310-1401625 | 9.91 |
| 960x540-premul25-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-blend | 1647050 | 1640550-1760254 | 12.71 |
| 960x540-premul25-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-copy | 420147 | 408091-531202 | 3.24 |
| 960x540-premul25-shadow-frame-heapsrc | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc | 3352267 | 3333174-3634637 | 25.87 |
| 1920x1080-opaque-shadow-frame-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-refresh | 5203391 | 5177835-5979777 | 2.51 |
| 1920x1080-opaque-shadow-frame-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-blend | 131331836 | 131096224-132127426 | 63.34 |
| 1920x1080-opaque-shadow-frame-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-copy | 1378032 | 1326496-1697568 | 0.66 |
| 1920x1080-opaque-shadow-frame | 1920x1080 | 1920x1080 | 2073600 | shadow-frame | 137904258 | 137642723-138866849 | 66.50 |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-refresh | 5208631 | 5195390-5656093 | 2.51 |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-blend | 17480425 | 17469166-20197584 | 8.43 |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-copy | 1319922 | 1298885-1455939 | 0.64 |
| 1920x1080-opaque-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc | 24017090 | 23977645-26702859 | 11.58 |
| 1920x1080-premul100-shadow-frame-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-refresh | 5195483 | 5170119-5884057 | 2.51 |
| 1920x1080-premul100-shadow-frame-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-blend | 138540889 | 138247668-139346514 | 66.81 |
| 1920x1080-premul100-shadow-frame-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-copy | 1382162 | 1327162-1475051 | 0.67 |
| 1920x1080-premul100-shadow-frame | 1920x1080 | 1920x1080 | 2073600 | shadow-frame | 145119330 | 144817221-145963587 | 69.98 |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-refresh | 5223471 | 5212675-5298636 | 2.52 |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-blend | 19309398 | 19284084-19607524 | 9.31 |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-copy | 1329173 | 1307618-2328368 | 0.64 |
| 1920x1080-premul100-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc | 25864949 | 25817061-26865162 | 12.47 |
| 1920x1080-premul25-shadow-frame-refresh | 1920x1080 | 1920x1080 | 518400 | shadow-frame-refresh | 5174139 | 5156861-5627265 | 9.98 |
| 1920x1080-premul25-shadow-frame-blend | 1920x1080 | 1920x1080 | 518400 | shadow-frame-blend | 49348796 | 49284407-50665450 | 95.19 |
| 1920x1080-premul25-shadow-frame-copy | 1920x1080 | 1920x1080 | 518400 | shadow-frame-copy | 1306025 | 1275174-1418728 | 2.52 |
| 1920x1080-premul25-shadow-frame | 1920x1080 | 1920x1080 | 518400 | shadow-frame | 55831067 | 55751642-57204224 | 107.70 |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-refresh | 5211546 | 5197212-5866132 | 10.05 |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-blend | 6655107 | 6645070-6909753 | 12.84 |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-copy | 1288137 | 1269822-1443265 | 2.48 |
| 1920x1080-premul25-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc | 13154271 | 13127809-13972764 | 25.37 |

Verdict: OK, 48 cases parsed from a well-formed v1 log; timings only, not a display result.
