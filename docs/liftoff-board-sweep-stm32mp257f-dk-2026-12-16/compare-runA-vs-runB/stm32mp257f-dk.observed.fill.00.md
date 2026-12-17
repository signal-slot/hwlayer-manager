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
| 0 | fill.0000 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 1 | fill.0001 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 2 | fill.0002 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 3 | fill.0003 | accept | 3/4 | 0 | accept | 2/4 | 0,1 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 4 | fill.0004 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,2 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |

### Summary

| change | frames |
|---|---|
| same | 0 |
| changed | 2 |
| comp-split | 0 |
| comp-unknown | 3 |
| newly-compared | 0 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 5 |

