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
| 0 | alpha0.0000 | accept | 1/2 | - | accept | 1/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 1 | alpha0.0001 | accept | 1/2 | - | accept | 1/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 2 | alpha0.0002 | accept | 0/2 | - | accept | 0/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 3 | alpha0.0003 | accept | 2/3 | - | accept | 2/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 4 | alpha0.0004 | accept | 2/3 | - | accept | 2/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 5 | alpha0.0005 | accept | 2/3 | - | accept | 2/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 6 | alpha0.0006 | accept | 0/3 | - | accept | 0/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 7 | alpha0.0007 | accept | 3/4 | - | accept | 3/4 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 8 | alpha0.0008 | accept | 3/4 | - | accept | 3/4 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 9 | alpha0.0009 | accept | 3/4 | - | accept | 3/4 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 10 | alpha0.0010 | accept | 3/4 | - | accept | 3/4 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 11 | alpha0.0011 | accept | 0/4 | - | accept | 0/4 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 12 | alpha0.0012 | accept | 3/5 | 1 | accept | 2/5 | 1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 13 | alpha0.0013 | accept | 3/5 | 0 | accept | 2/5 | 0,1 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 14 | alpha0.0014 | accept | 0/5 | - | accept | 0/5 | - | same-split | same-split | n/a/- | -/- | comp-unknown |

### Summary

| change | frames |
|---|---|
| same | 0 |
| changed | 2 |
| comp-split | 0 |
| comp-unknown | 13 |
| newly-compared | 0 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 15 |

