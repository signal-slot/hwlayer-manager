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
| 0 | rand.0144 | accept | 3/5 | 0,2 | accept | 2/5 | 0,2,4 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 1 | rand.0145 | accept | 2/4 | 0,2 | accept | 1/4 | 0,2,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 2 | rand.0146 | skipped:addfb-EINVAL | - | - | skipped:addfb-EINVAL | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 3 | rand.0147 | accept | 2/4 | 1,3 | accept | 1/4 | 0,1,3 | same-split | advise-more-planes | n/a/42 | 34/42 | changed |
| 4 | rand.0148 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 5 | rand.0149 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,3 | liftoff-more-planes | liftoff-more-planes | n/a/34 | 34/34 | changed |
| 6 | rand.0150 | accept | 3/5 | 2,4 | accept | 2/5 | 0,2,4 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 7 | rand.0151 | accept | 1/4 | 0,1,2 | accept | 0/4 | 0,1,2,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 8 | rand.0152 | accept | 3/5 | 1,4 | accept | 2/5 | 0,1,4 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 9 | rand.0153 | accept | 3/5 | 1,4 | accept | 2/5 | 0,1,4 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 10 | rand.0154 | accept | 1/2 | 0 | accept | 1/2 | 0 | same-split | same-split | n/a/34 | 34/34 | comp-unknown |
| 11 | rand.0155 | accept | 3/5 | 0,4 | accept | 2/5 | 0,2,4 | liftoff-more-planes | liftoff-more-planes | n/a/34 | 34/34 | changed |
| 12 | rand.0156 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 13 | rand.0157 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 14 | rand.0158 | accept | 0/1 | 0 | accept | 0/1 | 0 | same-split | same-split | n/a/34 | 34/34 | comp-unknown |
| 15 | rand.0159 | accept | 3/4 | 0 | accept | 2/4 | 0,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 16 | rand.0160 | accept | 2/5 | 1,2,4 | accept | 1/5 | 1,2,3,4 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 17 | rand.0161 | accept | 3/5 | 1,3 | accept | 2/5 | 1,3,4 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 18 | rand.0162 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 19 | rand.0163 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 20 | rand.0164 | accept | 2/3 | 1 | accept | 2/3 | 1 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | comp-unknown |
| 21 | rand.0165 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 22 | rand.0166 | accept | 3/4 | 0 | accept | 2/4 | 0,1 | liftoff-more-planes | liftoff-more-planes | n/a/34 | 34/34 | changed |
| 23 | rand.0167 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 24 | rand.0168 | accept | 3/5 | 1,4 | accept | 2/5 | 1,2,4 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 25 | rand.0169 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 26 | rand.0170 | skipped:addfb-EINVAL | - | - | skipped:addfb-EINVAL | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 27 | rand.0171 | accept | 3/3 | - | accept | 3/3 | - | liftoff-more-planes | liftoff-more-planes | n/a/34 | -/34 | comp-unknown |
| 28 | rand.0172 | accept | 3/4 | 0 | accept | 2/4 | 0,1 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 29 | rand.0173 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 30 | rand.0174 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 31 | rand.0175 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 32 | rand.0176 | accept | 3/4 | 3 | accept | 2/4 | 2,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 33 | rand.0177 | accept | 3/5 | 1,2 | accept | 2/5 | 1,2,4 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 34 | rand.0178 | accept | 3/4 | 0 | accept | 2/4 | 0,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 35 | rand.0179 | accept | 3/3 | - | accept | 3/3 | - | liftoff-more-planes | liftoff-more-planes | n/a/42 | -/42 | comp-unknown |
| 36 | rand.0180 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 37 | rand.0181 | skipped:addfb-EINVAL | - | - | skipped:addfb-EINVAL | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 38 | rand.0182 | skipped:addfb-EINVAL | - | - | skipped:addfb-EINVAL | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 39 | rand.0183 | accept | 1/2 | 1 | accept | 1/2 | 1 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | comp-unknown |
| 40 | rand.0184 | skipped:addfb-EINVAL | - | - | skipped:addfb-EINVAL | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 41 | rand.0185 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 42 | rand.0186 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 43 | rand.0187 | accept | 3/4 | 0 | accept | 2/4 | 0,2 | liftoff-more-planes | same-split | n/a/42 | 34/42 | changed |
| 44 | rand.0188 | accept | 1/3 | 0,1 | accept | 0/3 | 0,1,2 | same-split | advise-more-planes | n/a/42 | 34/42 | changed |
| 45 | rand.0189 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 46 | rand.0190 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |

### Summary

| change | frames |
|---|---|
| same | 0 |
| changed | 20 |
| comp-split | 0 |
| comp-unknown | 27 |
| newly-compared | 0 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 47 |

