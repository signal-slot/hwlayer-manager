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
| 0 | rand.0191 | accept | 1/3 | 1,2 | accept | 0/3 | 0,1,2 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 1 | rand.0192 | accept | 2/2 | - | accept | 2/2 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 2 | rand.0193 | accept | 2/4 | 0,3 | accept | 1/4 | 0,1,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 3 | rand.0194 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 4 | rand.0195 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 5 | rand.0196 | accept | 2/5 | 0,1,4 | accept | 1/5 | 0,1,2,4 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 6 | rand.0197 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 7 | rand.0198 | accept | 1/3 | 1,2 | accept | 0/3 | 0,1,2 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 8 | rand.0199 | accept | 1/2 | 0 | accept | 1/2 | 0 | same-split | same-split | n/a/34 | 34/34 | comp-unknown |

### Summary

| change | frames |
|---|---|
| same | 0 |
| changed | 4 |
| comp-split | 0 |
| comp-unknown | 5 |
| newly-compared | 0 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 9 |

