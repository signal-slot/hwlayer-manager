Table: precompose-bench v1, observed 2026-12-30T18:42:26Z, soc raspberrypi,5-model-b, output 1920x1080, format XR24, 100 iterations per case.

| case | dst | src | covered px | path | ns/frame median | ns/frame min-max | ns/covered px |
|---|---|---|---|---|---|---|---|
| 960x540-opaque-shadow-frame-refresh | 960x540 | 960x540 | 518400 | shadow-frame-refresh | 1259472 | 1247583-1365990 | 2.43 |
| 960x540-opaque-shadow-frame-blend | 960x540 | 960x540 | 518400 | shadow-frame-blend | 32684558 | 32640482-33335527 | 63.05 |
| 960x540-opaque-shadow-frame-copy | 960x540 | 960x540 | 518400 | shadow-frame-copy | 437701 | 416367-625347 | 0.84 |
| 960x540-opaque-shadow-frame | 960x540 | 960x540 | 518400 | shadow-frame | 34382633 | 34321414-35184699 | 66.32 |
| 960x540-opaque-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-refresh | 1275584 | 1263843-1528452 | 2.46 |
| 960x540-opaque-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-blend | 4424246 | 4418449-4518449 | 8.53 |
| 960x540-opaque-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-copy | 397553 | 384479-645532 | 0.77 |
| 960x540-opaque-shadow-frame-heapsrc | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc | 6099640 | 6074512-6586378 | 11.77 |
| 960x540-premul100-shadow-frame-refresh | 960x540 | 960x540 | 518400 | shadow-frame-refresh | 1264880 | 1254473-1344805 | 2.44 |
| 960x540-premul100-shadow-frame-blend | 960x540 | 960x540 | 518400 | shadow-frame-blend | 34523871 | 34433126-35200254 | 66.60 |
| 960x540-premul100-shadow-frame-copy | 960x540 | 960x540 | 518400 | shadow-frame-copy | 448219 | 415090-871456 | 0.86 |
| 960x540-premul100-shadow-frame | 960x540 | 960x540 | 518400 | shadow-frame | 36238671 | 36130780-37075921 | 69.90 |
| 960x540-premul100-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-refresh | 1289787 | 1271806-1323750 | 2.49 |
| 960x540-premul100-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-blend | 4903929 | 4894688-5140002 | 9.46 |
| 960x540-premul100-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc-copy | 430793 | 419349-551551 | 0.83 |
| 960x540-premul100-shadow-frame-heapsrc | 960x540 | 960x540 | 518400 | shadow-frame-heapsrc | 6626121 | 6608473-7015303 | 12.78 |
| 960x540-premul25-shadow-frame-refresh | 960x540 | 960x540 | 129600 | shadow-frame-refresh | 1261047 | 1249528-1707284 | 9.73 |
| 960x540-premul25-shadow-frame-blend | 960x540 | 960x540 | 129600 | shadow-frame-blend | 12346378 | 12314045-12911133 | 95.27 |
| 960x540-premul25-shadow-frame-copy | 960x540 | 960x540 | 129600 | shadow-frame-copy | 425368 | 361090-747736 | 3.28 |
| 960x540-premul25-shadow-frame | 960x540 | 960x540 | 129600 | shadow-frame | 14034885 | 13949831-14771120 | 108.29 |
| 960x540-premul25-shadow-frame-heapsrc-refresh | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-refresh | 1281214 | 1273066-1305880 | 9.89 |
| 960x540-premul25-shadow-frame-heapsrc-blend | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-blend | 1644544 | 1638044-1761655 | 12.69 |
| 960x540-premul25-shadow-frame-heapsrc-copy | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc-copy | 407553 | 399516-460682 | 3.14 |
| 960x540-premul25-shadow-frame-heapsrc | 960x540 | 960x540 | 129600 | shadow-frame-heapsrc | 3334237 | 3318960-3516402 | 25.73 |
| 1920x1080-opaque-shadow-frame-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-refresh | 5194338 | 5177745-5316207 | 2.50 |
| 1920x1080-opaque-shadow-frame-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-blend | 131444350 | 131053545-134315419 | 63.39 |
| 1920x1080-opaque-shadow-frame-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-copy | 1398491 | 1332121-1473379 | 0.67 |
| 1920x1080-opaque-shadow-frame | 1920x1080 | 1920x1080 | 2073600 | shadow-frame | 138053536 | 137583485-140835765 | 66.58 |
| 1920x1080-opaque-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-refresh | 5222748 | 5206526-5322691 | 2.52 |
| 1920x1080-opaque-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-blend | 17468046 | 17453954-17522288 | 8.42 |
| 1920x1080-opaque-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-copy | 1327474 | 1305548-2264709 | 0.64 |
| 1920x1080-opaque-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc | 24022638 | 23982843-24962634 | 11.58 |
| 1920x1080-premul100-shadow-frame-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-refresh | 5198955 | 5172767-5860950 | 2.51 |
| 1920x1080-premul100-shadow-frame-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-blend | 138843866 | 138444378-139507632 | 66.96 |
| 1920x1080-premul100-shadow-frame-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-copy | 1400789 | 1351215-1599269 | 0.68 |
| 1920x1080-premul100-shadow-frame | 1920x1080 | 1920x1080 | 2073600 | shadow-frame | 145427308 | 145011639-146137263 | 70.13 |
| 1920x1080-premul100-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-refresh | 5233326 | 5211566-5815249 | 2.52 |
| 1920x1080-premul100-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-blend | 19337922 | 19316293-19748456 | 9.33 |
| 1920x1080-premul100-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc-copy | 1339641 | 1318456-1387974 | 0.65 |
| 1920x1080-premul100-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 2073600 | shadow-frame-heapsrc | 25911816 | 25878651-26597146 | 12.50 |
| 1920x1080-premul25-shadow-frame-refresh | 1920x1080 | 1920x1080 | 518400 | shadow-frame-refresh | 5182068 | 5162123-5244789 | 10.00 |
| 1920x1080-premul25-shadow-frame-blend | 1920x1080 | 1920x1080 | 518400 | shadow-frame-blend | 49392691 | 49305730-50187079 | 95.28 |
| 1920x1080-premul25-shadow-frame-copy | 1920x1080 | 1920x1080 | 518400 | shadow-frame-copy | 1300050 | 1280957-1422771 | 2.51 |
| 1920x1080-premul25-shadow-frame | 1920x1080 | 1920x1080 | 518400 | shadow-frame | 55877895 | 55753292-56699899 | 107.79 |
| 1920x1080-premul25-shadow-frame-heapsrc-refresh | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-refresh | 5229586 | 5210087-5831325 | 10.09 |
| 1920x1080-premul25-shadow-frame-heapsrc-blend | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-blend | 6664136 | 6651265-6964449 | 12.86 |
| 1920x1080-premul25-shadow-frame-heapsrc-copy | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc-copy | 1296568 | 1275938-1371067 | 2.50 |
| 1920x1080-premul25-shadow-frame-heapsrc | 1920x1080 | 1920x1080 | 518400 | shadow-frame-heapsrc | 13189198 | 13157642-13933528 | 25.44 |

Verdict: OK, 48 cases parsed from a well-formed v1 log; timings only, not a display result.
