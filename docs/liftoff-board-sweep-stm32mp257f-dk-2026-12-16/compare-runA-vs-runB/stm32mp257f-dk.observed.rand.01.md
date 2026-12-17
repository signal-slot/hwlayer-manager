## Comparison: runA -> runB

### Header

| key | runA | runB |
|---|---|---|
| format | liftoff-crosscheck real 1 | liftoff-crosscheck real 1 |
| date | 2026-12-14 | 2026-12-14 |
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

Timings are not compared. Provenance: old observed (observed 2026-12-13 fresh probe of the STM32MP257F-DK (fixtures/<board>-2026-12-13.probe.txt) at commit 57676de; scaling/transforms read from stm32mp257-ltdc-source-full.md and stm32mp257-ltdc-transform-source.md, 2026-12-14), new observed (observed 2026-12-13 fresh probe of the STM32MP257F-DK (fixtures/<board>-2026-12-13.probe.txt) at commit 57676de; scaling/transforms read from stm32mp257-ltdc-source-full.md and stm32mp257-ltdc-transform-source.md, 2026-12-14).

### Frames

| frame | name | runA libliftoff | runA placed | runA composed | runB libliftoff | runB placed | runB composed | runA class | runB class | runA comp libliftoff/advise | runB comp libliftoff/advise | change |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | rand.0051 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 1 | rand.0052 | skipped:addfb-EINVAL | - | - | skipped:addfb-EINVAL | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 2 | rand.0053 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 3 | rand.0054 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 4 | rand.0055 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 5 | rand.0056 | accept | 1/1 | - | accept | 1/1 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 6 | rand.0057 | accept | 3/4 | 3 | accept | 2/4 | 1,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 7 | rand.0058 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 8 | rand.0059 | accept | 3/4 | 3 | accept | 2/4 | 2,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 9 | rand.0060 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 10 | rand.0061 | accept | 3/4 | 1 | accept | 2/4 | 1,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 11 | rand.0062 | accept | 1/2 | 1 | accept | 1/2 | 0 | same-split | same-split | n/a/34 | 34/34 | changed |
| 12 | rand.0063 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,4 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 13 | rand.0064 | skipped:addfb-EINVAL | - | - | skipped:addfb-EINVAL | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 14 | rand.0065 | accept | 3/5 | 3,4 | accept | 2/5 | 0,3,4 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 15 | rand.0066 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 16 | rand.0067 | accept | 3/5 | 0,2 | accept | 2/5 | 0,1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 17 | rand.0068 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 18 | rand.0069 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 19 | rand.0070 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 20 | rand.0071 | accept | 3/5 | 1,3 | accept | 2/5 | 0,1,3 | liftoff-more-planes | liftoff-more-planes | n/a/34 | 34/34 | changed |
| 21 | rand.0072 | accept | 2/4 | 0,2 | accept | 1/4 | 0,2,3 | same-split | advise-more-planes | n/a/49 | 34/49 | changed |
| 22 | rand.0073 | accept | 3/5 | 1,3 | accept | 2/5 | 1,3,4 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 23 | rand.0074 | accept | 1/1 | - | accept | 1/1 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 24 | rand.0075 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 25 | rand.0076 | accept | 1/2 | 0 | accept | 1/2 | 0 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | comp-unknown |
| 26 | rand.0077 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 27 | rand.0078 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 28 | rand.0079 | accept | 3/4 | 0 | accept | 2/4 | 0,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 29 | rand.0080 | accept | 2/5 | 2,3,4 | accept | 1/5 | 0,2,3,4 | same-split | advise-more-planes | n/a/34 | 34/34 | changed |
| 30 | rand.0081 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 31 | rand.0082 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 32 | rand.0083 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 33 | rand.0084 | accept | 2/4 | 2,3 | accept | 1/4 | 1,2,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 34 | rand.0085 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 35 | rand.0086 | accept | 2/5 | 0,3,4 | accept | 2/5 | 2,3,4 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 36 | rand.0087 | accept | 3/4 | 2 | accept | 2/4 | 0,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 37 | rand.0088 | accept | 3/4 | 3 | accept | 2/4 | 2,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 38 | rand.0089 | skipped:addfb-EINVAL | - | - | skipped:addfb-EINVAL | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 39 | rand.0090 | accept | 3/4 | 0 | accept | 2/4 | 0,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 40 | rand.0091 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 41 | rand.0092 | accept | 3/5 | 0,3 | accept | 2/5 | 0,1,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 42 | rand.0093 | accept | 3/5 | 2,4 | accept | 2/5 | 0,2,4 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 43 | rand.0094 | accept | 3/4 | 2 | accept | 2/4 | 0,2 | liftoff-more-planes | same-split | n/a/42 | 34/42 | changed |
| 44 | rand.0095 | accept | 2/2 | - | accept | 2/2 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 45 | rand.0096 | accept | 3/5 | 2,3 | accept | 2/5 | 1,2,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |

### Summary

| change | frames |
|---|---|
| same | 0 |
| changed | 22 |
| comp-split | 0 |
| comp-unknown | 24 |
| newly-compared | 0 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 46 |

