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
| 0 | rand.0097 | accept | 1/3 | 0,2 | accept | 1/3 | 0,1 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 1 | rand.0098 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 2 | rand.0099 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 3 | rand.0100 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 4 | rand.0101 | accept | 2/5 | 0,3,4 | accept | 1/5 | 0,2,3,4 | same-split | advise-more-planes | n/a/34 | 34/34 | changed |
| 5 | rand.0102 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 6 | rand.0103 | accept | 1/1 | - | accept | 1/1 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 7 | rand.0104 | accept | 3/5 | 3,4 | accept | 2/5 | 2,3,4 | liftoff-more-planes | same-split | n/a/49 | 34/49 | changed |
| 8 | rand.0105 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,2 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 9 | rand.0106 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 10 | rand.0107 | skipped:addfb-EINVAL | - | - | skipped:addfb-EINVAL | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 11 | rand.0108 | accept | 2/5 | 1,3,4 | accept | 1/5 | 0,1,3,4 | same-split | advise-more-planes | n/a/49 | 34/49 | changed |
| 12 | rand.0109 | skipped:addfb-EINVAL | - | - | skipped:addfb-EINVAL | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 13 | rand.0110 | accept | 2/2 | - | accept | 2/2 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 14 | rand.0111 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 15 | rand.0112 | accept | 2/5 | 1,2,4 | accept | 1/5 | 1,2,3,4 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 16 | rand.0113 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 17 | rand.0114 | accept | 3/4 | 2 | accept | 2/4 | 1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 18 | rand.0115 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 19 | rand.0116 | accept | 3/3 | - | accept | 3/3 | - | liftoff-more-planes | liftoff-more-planes | n/a/34 | -/34 | comp-unknown |
| 20 | rand.0117 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 21 | rand.0118 | accept | 1/2 | 0 | accept | 0/2 | 0,1 | same-split | advise-more-planes | n/a/42 | 34/42 | changed |
| 22 | rand.0119 | accept | 3/4 | 3 | accept | 2/4 | 1,3 | liftoff-more-planes | same-split | n/a/42 | 34/42 | changed |
| 23 | rand.0120 | skipped:addfb-EINVAL | - | - | skipped:addfb-EINVAL | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 24 | rand.0121 | accept | 3/4 | 1 | accept | 2/4 | 1,3 | liftoff-more-planes | same-split | n/a/49 | 34/49 | changed |
| 25 | rand.0122 | accept | 3/4 | 3 | accept | 2/4 | 0,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 26 | rand.0123 | accept | 1/1 | - | accept | 1/1 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 27 | rand.0124 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 28 | rand.0125 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 29 | rand.0126 | accept | 1/1 | - | accept | 1/1 | - | liftoff-more-planes | liftoff-more-planes | n/a/34 | -/34 | comp-unknown |
| 30 | rand.0127 | accept | 3/4 | 1 | accept | 2/4 | 0,1 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 31 | rand.0128 | accept | 3/4 | 1 | accept | 2/4 | 1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 32 | rand.0129 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 33 | rand.0130 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 34 | rand.0131 | accept | 2/4 | 0,1 | accept | 1/4 | 0,1,2 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 35 | rand.0132 | accept | 3/4 | 1 | accept | 2/4 | 0,1 | liftoff-more-planes | same-split | n/a/42 | 34/42 | changed |
| 36 | rand.0133 | accept | 3/4 | 1 | accept | 2/4 | 1,2 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 37 | rand.0134 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 38 | rand.0135 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 39 | rand.0136 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 40 | rand.0137 | accept | 3/5 | 3,4 | accept | 2/5 | 1,3,4 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 41 | rand.0138 | accept | 1/2 | 1 | accept | 0/2 | 0,1 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 42 | rand.0139 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 43 | rand.0140 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 44 | rand.0141 | accept | 3/4 | 1 | accept | 2/4 | 1,2 | liftoff-more-planes | same-split | n/a/49 | 34/49 | changed |
| 45 | rand.0142 | accept | 3/4 | 3 | accept | 2/4 | 1,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 46 | rand.0143 | accept | 3/4 | 0 | accept | 2/4 | 0,2 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |

### Summary

| change | frames |
|---|---|
| same | 0 |
| changed | 22 |
| comp-split | 0 |
| comp-unknown | 25 |
| newly-compared | 0 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 47 |

