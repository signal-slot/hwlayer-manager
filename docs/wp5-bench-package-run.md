# WP5 host benchmark package: one run

Status: observed 2026-11-28 (host only). Host figures only: they show nothing for any board. Every hardware advantage and every upstream advantage stays **not measured**.

## Run record

- Date: observed 2026-11-28 (host only); the script's manifest stamp is 2026-11-28T22:11:12Z (the session's local date was 2026-11-29).
- Commit (clean checkout of the committed HEAD, the integration tip): `0557412fd93cbe825ec17ae7da92dbaec31ad451`
- rustc: `rustc 1.99.0 (b940084d7 2026-09-28)`; cargo: `cargo 1.99.0 (5f94df478 2026-08-27)` (observed 2026-11-28, host only)
- CPU model string (from the script's manifest): `Intel(R) Core(TM) Ultra 7 155H`; core count (`nproc`, logical): 22 (observed 2026-11-28, host only)
- Command line: `sh scripts/wp5-bench-package.sh OUTDIR` (no `--commit`, no `--dry-run`; `OUTDIR` was a scratch directory inside the task workspace)
- Result: the script exited successfully; all three examples ran (`plan_bench plan_time advise_bench`). No failure to record.

Raw console output of the script (observed 2026-11-28, host only; the output path is shown as `OUTDIR`):

```
wrote OUTDIR/manifest.txt (host only, not a hardware result)
```

### manifest.txt (raw, observed 2026-11-28, host only)

```
# Benchmark package manifest (host only, not a hardware result)
label: host only, not a hardware result
commit: 0557412fd93cbe825ec17ae7da92dbaec31ad451
date: 2026-11-28T22:11:12Z
rustc: rustc 1.99.0 (b940084d7 2026-09-28)
cargo: cargo 1.99.0 (5f94df478 2026-08-27)
cpu: Intel(R) Core(TM) Ultra 7 155H
dry_run: 0
examples: plan_bench plan_time advise_bench
```

### plan_bench.txt (raw, observed 2026-11-28, host only)

```
# host only, not a hardware result
# example: composition-fake/plan_bench (release), commit 0557412fd93cbe825ec17ae7da92dbaec31ad451, 2026-11-28T22:11:12Z
plan_bench: profile=release target=x86_64-linux-gnu iterations=20000
planner + fake backend check only; not DRM TEST_ONLY, not hardware
controller   layers frame    result      min_us median_us    p99_us    max_us
1+3               1 normal   ok           0.384     0.782     0.840   125.453
1+3               1 refused  refused      0.724     0.735     0.770    31.506
1+3               2 normal   ok           0.625     1.224     1.458    42.234
1+3               2 refused  refused      0.694     0.989     1.471    65.431
1+3               4 normal   ok           1.186     1.541     2.385   395.981
1+3               4 refused  refused      1.264     2.506     3.256  1791.608
1+3               8 normal   refused      3.670     3.736     4.983  1036.786
1+3               8 refused  refused      3.678     4.072     4.564  3209.716
1+8 (vkms)        1 normal   ok           0.894     0.911     1.152   163.493
1+8 (vkms)        1 refused  refused      0.865     0.973     1.206   100.210
1+8 (vkms)        2 normal   ok           1.170     1.636     1.875  2477.826
1+8 (vkms)        2 refused  refused      1.976     2.152     2.385    27.050
1+8 (vkms)        4 normal   ok           2.579     2.600     3.041    53.467
1+8 (vkms)        4 refused  refused      9.323    11.374    13.328    83.653
1+8 (vkms)        8 normal   ok           4.864     4.897     5.712   183.103
1+8 (vkms)        8 refused  refused     56.652    59.585    76.232  3812.191
```

### plan_time.txt (raw, observed 2026-11-28, host only)

```
# host only, not a hardware result
# example: composition-fake/plan_time (release), commit 0557412fd93cbe825ec17ae7da92dbaec31ad451, 2026-11-28T22:11:12Z
iterations per case: 20000; times in ns per Engine::validate call
capabilities                layers mix     result          min   median      p99       max
2 planes                         1 plain   ok              490      901      993    329346
2 planes                         1 scaled  ok              550      881     1485   1572687
2 planes                         1 yuv     ok              479      684     1185   1305143
2 planes                         1 alpha   ok              484      715     1168     59381
2 planes                         1 mixed   ok              476      644      984    295545
2 planes                         2 plain   ok             1164     1180     1334     35246
2 planes                         2 scaled  NoPlane        1129     1147     1357     51740
2 planes                         2 yuv     NoPlane        1254     1275     1498    593913
2 planes                         2 alpha   NoPlane        1126     1147     1401     39086
2 planes                         2 mixed   NoPlane        1135     1150     1257     26496
2 planes                         4 plain   NoPlane        1811     1829     1928     33704
2 planes                         4 scaled  NoPlane        1824     1844     2038     20550
2 planes                         4 yuv     NoPlane        1823     1849     1979     24807
2 planes                         4 alpha   NoPlane        1812     1831     1933     31301
2 planes                         4 mixed   NoPlane        1833     1869     2075     22906
2 planes                        16 plain   NoPlane        6398     6466     7556   1573804
2 planes                        16 scaled  NoPlane        6433     6592     7571   4909707
2 planes                        16 yuv     NoPlane        6491     7068     8082    136423
2 planes                        16 alpha   NoPlane        6342     6391     7299   3368968
2 planes                        16 mixed   NoPlane        6807     6935     7900   4622447
4 planes                         1 plain   ok              800      826      979    227797
4 planes                         1 scaled  ok              819      845      997     29714
4 planes                         1 yuv     ok              810      830      912     32616
4 planes                         1 alpha   ok              807      827     1058    134841
4 planes                         1 mixed   ok              799      859     1083     33679
4 planes                         2 plain   ok             1250     1268     1416     91270
4 planes                         2 scaled  ok             1283     1305     1473     23658
4 planes                         2 yuv     ok             1280     1429     1583    204246
4 planes                         2 alpha   ok             1266     1282     1474    134135
4 planes                         2 mixed   ok             1273     1290     1396     79525
4 planes                         4 plain   ok             2157     2178     2401     21099
4 planes                         4 scaled  NoPlane        2750     2934     3532     54097
4 planes                         4 yuv     NoPlane        2778     2951     3217     59876
4 planes                         4 alpha   NoPlane        2729     2893     3281     20440
4 planes                         4 mixed   NoPlane        2784     2955     3225     71424
4 planes                        16 plain   NoPlane        7115     7175     8351     52020
4 planes                        16 scaled  NoPlane        7273     7366     8289    250486
4 planes                        16 yuv     NoPlane        7416     7593     8390     45419
4 planes                        16 alpha   NoPlane        6994     7053     7578    622101
4 planes                        16 mixed   NoPlane        7563     7760     9041    246686
8 planes, DPU-like groups        1 plain   ok              901      927     1059     32072
8 planes, DPU-like groups        1 scaled  ok              941      969     1143     32275
8 planes, DPU-like groups        1 yuv     ok              933     1052     1276     27423
8 planes, DPU-like groups        1 alpha   ok              917     1038     1283   2867509
8 planes, DPU-like groups        1 mixed   ok              899      928     1171    110689
8 planes, DPU-like groups        2 plain   ok             1476     1508     1753     24409
8 planes, DPU-like groups        2 scaled  ok             1541     1594     1917     99691
8 planes, DPU-like groups        2 yuv     ok             1537     1612     1916     40011
8 planes, DPU-like groups        2 alpha   ok             1459     1484     1690     21012
8 planes, DPU-like groups        2 mixed   ok             1514     1547     1750     18720
8 planes, DPU-like groups        4 plain   ok             2566     2609     2838     27413
8 planes, DPU-like groups        4 scaled  ok             2707     2821     3323   1475525
8 planes, DPU-like groups        4 yuv     ok             2675     2846     3359     73226
8 planes, DPU-like groups        4 alpha   ok             2587     2656     2917    149414
8 planes, DPU-like groups        4 mixed   ok             2649     2752     3157     31610
8 planes, DPU-like groups       16 plain   NoPlane        8533     8635    10204    102668
8 planes, DPU-like groups       16 scaled  NoPlane        4748     9010    10185    187634
8 planes, DPU-like groups       16 yuv     NoPlane        9006     9561    11016    200372
8 planes, DPU-like groups       16 alpha   NoPlane        8289     8386     9535    124662
8 planes, DPU-like groups       16 mixed   NoPlane        5603     8016    10596   1129783
max (16 planes, 8 groups)        1 plain   ok              602      874     1506    115878
max (16 planes, 8 groups)        1 scaled  ok              664     1035     1748    714968
max (16 planes, 8 groups)        1 yuv     ok              598     1009     1570    512145
max (16 planes, 8 groups)        1 alpha   ok              460      736     1198    436127
max (16 planes, 8 groups)        1 mixed   ok             1132     1164     1414   1975257
max (16 planes, 8 groups)        2 plain   ok             1846     1892     2328    117248
max (16 planes, 8 groups)        2 scaled  ok             1986     2040     2292    328521
max (16 planes, 8 groups)        2 yuv     ok             1979     2067     2474    277083
max (16 planes, 8 groups)        2 alpha   ok             1879     1913     2166    366603
max (16 planes, 8 groups)        2 mixed   ok             1923     1960     2233     39778
max (16 planes, 8 groups)        4 plain   ok             3280     3356     4029    374466
max (16 planes, 8 groups)        4 scaled  ok             3519     3631     4316    317658
max (16 planes, 8 groups)        4 yuv     ok             3706     3936     4347     70045
max (16 planes, 8 groups)        4 alpha   ok             3343     3376     3888    283050
max (16 planes, 8 groups)        4 mixed   ok             1902     3420     4294    285699
max (16 planes, 8 groups)       16 plain   ok             6827    12045    17249     99742
max (16 planes, 8 groups)       16 scaled  LimitExceeded   164074   270959   383243   1104367
max (16 planes, 8 groups)       16 yuv     LimitExceeded   126414   274335   399707   7215362
max (16 planes, 8 groups)       16 alpha   LimitExceeded   163551   251043   494880  11376397
max (16 planes, 8 groups)       16 mixed   LimitExceeded   136227   224783   363577   8711500
```

### advise_bench.txt (raw, observed 2026-11-28, host only)

```
# host only, not a hardware result
# example: composition-fake/advise_bench (release), commit 0557412fd93cbe825ec17ae7da92dbaec31ad451, 2026-11-28T22:11:12Z
iterations per case: 20000; times in ns per advise call
planes  layers mode             result         median      p99       max
2            2 planes-only      not direct       7589     9270    607866
2            2 compose-allowed  not direct       2577     3084    824762
2            4 planes-only      not direct       2421     2698   2296433
2            4 compose-allowed  not direct      11180    17799   1481057
2            8 planes-only      not direct       4357     6972   2710733
2            8 compose-allowed  not direct      75244   127322   1757981
4            2 planes-only      direct           1643     1853    592052
4            2 compose-allowed  direct           1505     2008   1230089
4            4 planes-only      not direct       3031     4092    301361
4            4 compose-allowed  not direct       5533     6415     79607
4            8 planes-only      not direct       4763     5506     66500
4            8 compose-allowed  not direct      96171   123498   1820333
8            2 planes-only      direct           1879     2135    177993
8            2 compose-allowed  direct           1891     2209    757589
8            4 planes-only      direct           3263     3893   1084894
8            4 compose-allowed  direct           3257     3695   2122501
8            8 planes-only      error          197233   311492   8460577
8            8 compose-allowed  not direct     203977   263681   5918754
```

## Reading the figures

- All numbers above are microseconds (`plan_bench`) or nanoseconds (`plan_time`, `advise_bench`) per call on one x86_64 host, release profile, 20000 iterations per case (observed 2026-11-28, host only). The host was not isolated or pinned. The large `max` values are single outliers of this run and were not investigated (not measured).
- `plan_bench` is the planner plus the fake backend; the script's own header says "not DRM TEST_ONLY, not hardware". `plan_time` times `Engine::validate`; `advise_bench` times `composition_core::advise`.
- In `advise_bench`, the 8-plane, 8-layer, planes-only case reports `error` and several rows report `not direct`. These are results of the example's synthetic capability sets (read from the output, observed 2026-11-28, host only); their meaning was not analysed here.
- The run was made once. Repeatability across runs, hosts or commits: not measured.

## What this does not show

- Timing, memory or any behaviour on the Verdin iMX95, the reTerminal CM4 or any other board: not measured.
- Any advantage over libliftoff, Weston or any other upstream planner (speed, plane usage, quality of assignment): not measured. No libliftoff timing was taken in this run.
- Any acceptance by an upstream project: none is claimed or promised.
