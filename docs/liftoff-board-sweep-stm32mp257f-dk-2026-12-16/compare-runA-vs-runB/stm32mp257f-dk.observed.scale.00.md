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
| 0 | scale.0000 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 1 | scale.0001 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 2 | scale.0002 | accept | 0/1 | 0 | accept | 0/1 | 0 | same-split | same-split | n/a/34 | 34/34 | comp-unknown |
| 3 | scale.0003 | accept | 0/1 | 0 | accept | 0/1 | 0 | same-split | same-split | n/a/34 | 34/34 | comp-unknown |
| 4 | scale.0004 | skipped:dumb-ENOMEM | - | - | skipped:dumb-ENOMEM | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 5 | scale.0005 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 6 | scale.0006 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 7 | scale.0007 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 8 | scale.0008 | accept | 1/2 | 1 | accept | 0/2 | 0,1 | same-split | advise-more-planes | n/a/42 | 34/42 | changed |
| 9 | scale.0009 | accept | 1/2 | 1 | accept | 0/2 | 0,1 | same-split | advise-more-planes | n/a/42 | 34/42 | changed |
| 10 | scale.0010 | skipped:dumb-ENOMEM | - | - | skipped:dumb-ENOMEM | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 11 | scale.0011 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |

### Summary

| change | frames |
|---|---|
| same | 0 |
| changed | 2 |
| comp-split | 0 |
| comp-unknown | 10 |
| newly-compared | 0 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 12 |

