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
| 0 | rand.0000 | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,4 | liftoff-more-planes | same-split | n/a/42 | 34/42 | changed |
| 1 | rand.0001 | accept | 3/5 | 1,2 | accept | 2/5 | 0,1,2 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 2 | rand.0002 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 3 | rand.0003 | accept | 3/4 | 0 | accept | 2/4 | 0,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 4 | rand.0004 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 5 | rand.0005 | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | n/a/34 | -/34 | comp-unknown |
| 6 | rand.0006 | accept | 3/4 | 3 | accept | 2/4 | 2,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 7 | rand.0007 | accept | 1/4 | 0,1,2 | accept | 0/4 | 0,1,2,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 8 | rand.0008 | accept | 3/5 | 0,2 | accept | 2/5 | 0,1,2 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 9 | rand.0009 | accept | 3/4 | 2 | accept | 2/4 | 1,2 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 10 | rand.0010 | accept | 3/5 | 0,2 | accept | 2/5 | 0,1,2 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 11 | rand.0011 | accept | 1/1 | - | accept | 1/1 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 12 | rand.0012 | accept | 1/3 | 1,2 | accept | 0/3 | 0,1,2 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 13 | rand.0013 | accept | 3/5 | 1,3 | accept | 2/5 | 1,3,4 | liftoff-more-planes | same-split | n/a/49 | 34/49 | changed |
| 14 | rand.0014 | accept | 1/2 | 1 | accept | 1/2 | 0 | same-split | same-split | n/a/42 | 34/42 | changed |
| 15 | rand.0015 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 16 | rand.0016 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 17 | rand.0017 | accept | 3/4 | 3 | accept | 2/4 | 1,3 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 18 | rand.0018 | accept | 2/5 | 0,1,4 | accept | 1/5 | 0,1,2,4 | same-split | advise-more-planes | n/a/49 | 34/49 | changed |
| 19 | rand.0019 | skipped:dumb-ENOMEM | - | - | skipped:dumb-ENOMEM | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 20 | rand.0020 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 21 | rand.0021 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 22 | rand.0022 | accept | 3/5 | 0,2 | accept | 2/5 | 0,2,4 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 23 | rand.0023 | accept | 1/1 | - | accept | 1/1 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 24 | rand.0024 | accept | 2/5 | 0,1,4 | accept | 1/5 | 0,1,3,4 | same-split | advise-more-planes | n/a/42 | 34/42 | changed |
| 25 | rand.0025 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 26 | rand.0026 | accept | 1/3 | 1,2 | accept | 0/3 | 0,1,2 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 27 | rand.0027 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 28 | rand.0028 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 29 | rand.0029 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 30 | rand.0030 | accept | 3/4 | 0 | accept | 2/4 | 0,1 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 31 | rand.0031 | accept | 3/5 | 1,2 | accept | 2/5 | 1,2,4 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 32 | rand.0032 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 33 | rand.0033 | accept | 2/4 | 0,2 | accept | 1/4 | 0,2,3 | same-split | advise-more-planes | n/a/49 | 34/49 | changed |
| 34 | rand.0034 | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 35 | rand.0035 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 36 | rand.0036 | accept | 1/1 | - | accept | 1/1 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 37 | rand.0037 | accept | 3/4 | 2 | accept | 2/4 | 2,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 38 | rand.0038 | accept | 2/5 | 0,1,2 | accept | 1/5 | 0,1,2,3 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 39 | rand.0039 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 40 | rand.0040 | accept | 3/4 | 1 | accept | 2/4 | 0,1 | liftoff-more-planes | same-split | n/a/34 | 34/34 | changed |
| 41 | rand.0041 | accept | 1/3 | 0,2 | accept | 1/3 | 0,1 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 42 | rand.0042 | accept | 3/4 | 0 | accept | 2/4 | 0,1 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 43 | rand.0043 | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 44 | rand.0044 | accept | 3/4 | 1 | accept | 2/4 | 1,3 | liftoff-more-planes | same-split | n/a/49 | 34/49 | changed |
| 45 | rand.0045 | accept | 3/3 | - | accept | 3/3 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 46 | rand.0046 | skipped:addfb-EINVAL | - | - | skipped:addfb-EINVAL | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | comp-unknown |
| 47 | rand.0047 | accept | 3/4 | 0 | accept | 2/4 | 0,1 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 48 | rand.0048 | accept | 3/4 | 1 | accept | 2/4 | 1,2 | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | 34/n/a | changed |
| 49 | rand.0049 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | comp-unknown |
| 50 | rand.0050 | accept | 2/2 | - | accept | 2/2 | - | not-compared(advise-skipped) | not-compared(advise-skipped) | n/a/n/a | -/n/a | comp-unknown |

### Summary

| change | frames |
|---|---|
| same | 0 |
| changed | 27 |
| comp-split | 0 |
| comp-unknown | 24 |
| newly-compared | 0 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 51 |

