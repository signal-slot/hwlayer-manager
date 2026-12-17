## Comparison: runA -> runB

### Header

| key | runA | runB |
|---|---|---|
| format | liftoff-crosscheck real 1 | liftoff-crosscheck real 1 |
| date | 2026-12-13 | 2026-12-13 |
| kernel | Linux 6.6.129 aarch64 | Linux 6.6.129 aarch64 |
| driver | stm | stm |
| device | /dev/dri/card0 | /dev/dri/card0 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck | frames.xcheck |
| origin | observed 2026-12-13 fresh probe of the STM32MP257F-DK (fixtures/<board>-2026-12-13.probe.txt) at commit 57676de; scaling/transforms read from stm32mp257-ltdc-source-full.md and stm32mp257-ltdc-transform-source.md | observed 2026-12-13 fresh probe of the STM32MP257F-DK (fixtures/<board>-2026-12-13.probe.txt) at commit 57676de; scaling/transforms read from stm32mp257-ltdc-source-full.md and stm32mp257-ltdc-transform-source.md |
| options | profile=Generic scaling=34=up:0xffffffff/down:0x10000,42=up:0xffffffff/down:0x10000,49=none | profile=Generic scaling=34=up:0xffffffff/down:0x10000,42=up:0xffffffff/down:0x10000,49=none |
| compose-target | XR24 linear opaque, the size of the output | XR24 linear opaque, the size of the output |
| device-outputs | 41 | 41 |
| device-planes | 34,42,49 | 34,42,49 |
| iterations | 1 | 1 |

Timings are not compared. Provenance: old observed (observed 2026-12-13 fresh probe of the STM32MP257F-DK (fixtures/<board>-2026-12-13.probe.txt) at commit 57676de; scaling/transforms read from stm32mp257-ltdc-source-full.md and stm32mp257-ltdc-transform-source.md, 2026-12-13), new observed (observed 2026-12-13 fresh probe of the STM32MP257F-DK (fixtures/<board>-2026-12-13.probe.txt) at commit 57676de; scaling/transforms read from stm32mp257-ltdc-source-full.md and stm32mp257-ltdc-transform-source.md, 2026-12-13).

### Frames

| frame | name | runA libliftoff | runA placed | runA composed | runB libliftoff | runB placed | runB composed | runA class | runB class | runA comp libliftoff/advise | runB comp libliftoff/advise | change |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | zperm.0000 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 1 | zperm.0001 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 2 | zperm.0002 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 3 | zperm.0003 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 4 | zperm.0004 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 5 | zperm.0005 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 6 | zperm.0006 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 7 | zperm.0007 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 8 | zperm.0008 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 9 | zperm.0009 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 10 | zperm.0010 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 11 | zperm.0011 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 12 | zperm.0012 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 13 | zperm.0013 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 14 | zperm.0014 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 15 | zperm.0015 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 16 | zperm.0016 | accept | 3/4 | 0 | accept | 2/4 | 0,1 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 17 | zperm.0017 | accept | 3/4 | 0 | accept | 2/4 | 0,1 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 18 | zperm.0018 | accept | 3/4 | 0 | accept | 2/4 | 0,1 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 19 | zperm.0019 | accept | 3/4 | 0 | accept | 2/4 | 0,1 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 20 | zperm.0020 | accept | 3/4 | 0 | accept | 2/4 | 0,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 21 | zperm.0021 | accept | 3/4 | 0 | accept | 2/4 | 0,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 22 | zperm.0022 | accept | 3/4 | 0 | accept | 2/4 | 0,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 23 | zperm.0023 | accept | 3/4 | 0 | accept | 2/4 | 0,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 24 | zperm.0024 | accept | 3/4 | 0 | accept | 2/4 | 0,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 25 | zperm.0025 | accept | 3/4 | 0 | accept | 2/4 | 0,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 26 | zperm.0026 | accept | 3/4 | 0 | accept | 2/4 | 0,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 27 | zperm.0027 | accept | 3/4 | 0 | accept | 2/4 | 0,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 28 | zperm.0028 | accept | 3/4 | 1 | accept | 2/4 | 0,1 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 29 | zperm.0029 | accept | 3/4 | 1 | accept | 2/4 | 0,1 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 30 | zperm.0030 | accept | 3/4 | 1 | accept | 2/4 | 0,1 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 31 | zperm.0031 | accept | 3/4 | 1 | accept | 2/4 | 0,1 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 32 | zperm.0032 | accept | 3/4 | 2 | accept | 2/4 | 0,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 33 | zperm.0033 | accept | 3/4 | 2 | accept | 2/4 | 0,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 34 | zperm.0034 | accept | 3/4 | 3 | accept | 2/4 | 0,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 35 | zperm.0035 | accept | 3/4 | 3 | accept | 2/4 | 0,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 36 | zperm.0036 | accept | 3/4 | 2 | accept | 2/4 | 0,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 37 | zperm.0037 | accept | 3/4 | 2 | accept | 2/4 | 0,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 38 | zperm.0038 | accept | 3/4 | 3 | accept | 2/4 | 0,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 39 | zperm.0039 | accept | 3/4 | 3 | accept | 2/4 | 0,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 40 | zperm.0040 | accept | 3/4 | 1 | accept | 2/4 | 1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 41 | zperm.0041 | accept | 3/4 | 1 | accept | 2/4 | 1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 42 | zperm.0042 | accept | 3/4 | 1 | accept | 2/4 | 1,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 43 | zperm.0043 | accept | 3/4 | 1 | accept | 2/4 | 1,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 44 | zperm.0044 | accept | 3/4 | 2 | accept | 2/4 | 1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 45 | zperm.0045 | accept | 3/4 | 2 | accept | 2/4 | 1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 46 | zperm.0046 | accept | 3/4 | 3 | accept | 2/4 | 1,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 47 | zperm.0047 | accept | 3/4 | 3 | accept | 2/4 | 1,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 48 | zperm.0048 | accept | 3/4 | 2 | accept | 2/4 | 2,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 49 | zperm.0049 | accept | 3/4 | 2 | accept | 2/4 | 2,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 50 | zperm.0050 | accept | 3/4 | 3 | accept | 2/4 | 2,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 51 | zperm.0051 | accept | 3/4 | 3 | accept | 2/4 | 2,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 52 | zperm.0052 | accept | 3/4 | 1 | accept | 2/4 | 1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 53 | zperm.0053 | accept | 3/4 | 1 | accept | 2/4 | 1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 54 | zperm.0054 | accept | 3/4 | 1 | accept | 2/4 | 1,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 55 | zperm.0055 | accept | 3/4 | 1 | accept | 2/4 | 1,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 56 | zperm.0056 | accept | 3/4 | 2 | accept | 2/4 | 1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 57 | zperm.0057 | accept | 3/4 | 2 | accept | 2/4 | 1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 58 | zperm.0058 | accept | 3/4 | 3 | accept | 2/4 | 1,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 59 | zperm.0059 | accept | 3/4 | 3 | accept | 2/4 | 1,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 60 | zperm.0060 | accept | 3/4 | 2 | accept | 2/4 | 2,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 61 | zperm.0061 | accept | 3/4 | 2 | accept | 2/4 | 2,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 62 | zperm.0062 | accept | 3/4 | 3 | accept | 2/4 | 2,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 63 | zperm.0063 | accept | 3/4 | 3 | accept | 2/4 | 2,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 64 | zperm.0064 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 65 | zperm.0065 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 66 | zperm.0066 | accept | 3/5 | 3,4 | accept | 2/5 | 2,3,4 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 67 | zperm.0067 | accept | 3/5 | 3,4 | accept | 2/5 | 2,3,4 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 68 | zperm.0068 | accept | 3/5 | 0,4 | accept | 2/5 | 0,1,4 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 69 | zperm.0069 | accept | 3/5 | 0,4 | accept | 2/5 | 0,1,4 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 70 | zperm.0070 | accept | 3/5 | 3,4 | accept | 2/5 | 0,3,4 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 71 | zperm.0071 | accept | 3/5 | 3,4 | accept | 2/5 | 0,3,4 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 72 | zperm.0072 | accept | 3/5 | 2,3 | accept | 2/5 | 2,3,4 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 73 | zperm.0073 | accept | 3/5 | 2,3 | accept | 2/5 | 2,3,4 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 74 | zperm.0074 | accept | 3/5 | 1,2 | accept | 2/5 | 1,2,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 75 | zperm.0075 | accept | 3/5 | 1,2 | accept | 2/5 | 1,2,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 76 | zperm.0076 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 77 | zperm.0077 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 78 | zperm.0078 | accept | 3/5 | 0,2 | accept | 2/5 | 0,1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 79 | zperm.0079 | accept | 3/5 | 0,2 | accept | 2/5 | 0,1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 80 | zperm.0080 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 81 | zperm.0081 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 82 | zperm.0082 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 83 | zperm.0083 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |

### Summary

| change | frames |
|---|---|
| same | 0 |
| changed | 68 |
| comp-split | 0 |
| comp-unknown | 16 |
| newly-compared | 0 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 84 |

