## Comparison: premul -> premul-comp

### Header

| key | premul | premul-comp |
|---|---|---|
| format | liftoff-crosscheck real 1 | liftoff-crosscheck real 1 |
| date | 2026-12-11 | 2026-12-11 |
| kernel | Linux 6.6.129 aarch64 | Linux 6.6.129 aarch64 |
| driver | stm | stm |
| device | /dev/dri/card0 | /dev/dri/card0 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck | frames.xcheck |
| origin | observed 2026-12-13 fresh probe of the STM32MP257F-DK (fixtures/<board>-2026-12-13.probe.txt); constraints read from stm32mp257-ltdc-source-full.md and stm32mp257-ltdc-transform-source.md; frame shapes synthetic | observed 2026-12-13 fresh probe of the STM32MP257F-DK (fixtures/<board>-2026-12-13.probe.txt); constraints read from stm32mp257-ltdc-source-full.md and stm32mp257-ltdc-transform-source.md; frame shapes synthetic |
| options | profile=Generic scaling=34=up:0xffffffff/down:0x10000,42=up:0xffffffff/down:0x10000,49=none | profile=Generic scaling=34=up:0xffffffff/down:0x10000,42=up:0xffffffff/down:0x10000,49=none |
| compose-target | XR24 linear opaque, the size of the output | XR24 linear opaque, the size of the output |
| device-outputs | 41 | 41 |
| device-planes | 34,42,49 | 34,42,49 |
| iterations | 100 | 100 |

Timings are not compared. Provenance: old observed (observed 2026-12-13 fresh probe of the STM32MP257F-DK (fixtures/<board>-2026-12-13.probe.txt); constraints read from stm32mp257-ltdc-source-full.md and stm32mp257-ltdc-transform-source.md; frame shapes synthetic, 2026-12-11), new observed (observed 2026-12-13 fresh probe of the STM32MP257F-DK (fixtures/<board>-2026-12-13.probe.txt); constraints read from stm32mp257-ltdc-source-full.md and stm32mp257-ltdc-transform-source.md; frame shapes synthetic, 2026-12-11).

### Frames

| frame | name | premul libliftoff | premul placed | premul composed | premul-comp libliftoff | premul-comp placed | premul-comp composed | premul class | premul-comp class | change |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | two-planes | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 1 | rotate | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 2 | move-0 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 3 | move-900 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 4 | move-1800 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 5 | move-2700 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 6 | a-over-b | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 7 | b-over-a | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 8 | alpha-plane | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 9 | alpha-pixel | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 10 | combo-1-layer-full | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | same |
| 11 | combo-2-layers | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 12 | combo-3-layers | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | same |
| 13 | combo-4-layers | accept | 3/4 | 0 | accept | 2/4 | 0,1 | liftoff-more-planes | same-split | changed |
| 14 | combo-5-layers | accept | 3/5 | 0,1 | accept | 2/5 | 0,1,2 | liftoff-more-planes | same-split | changed |
| 15 | combo-6-layers | accept | 3/6 | 0,1,2 | accept | 2/6 | 0,1,2,3 | liftoff-more-planes | same-split | changed |
| 16 | combo-7-layers | accept | 3/7 | 0,1,2,3 | accept | 2/7 | 0,1,2,3,4 | liftoff-more-planes | same-split | changed |
| 17 | combo-1-layer-partial | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | same |
| 18 | combo-plane-alpha-50 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 19 | combo-argb-opaque | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 20 | combo-blend-premultiplied | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 21 | combo-blend-coverage | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 22 | combo-upscale-2x | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 23 | combo-downscale-2x | accept | 1/2 | 1 | accept | 0/2 | 0,1 | same-split | advise-more-planes | changed |
| 24 | combo-rotate-90 | accept | 1/2 | 1 | accept | 0/2 | 0,1 | same-split | advise-more-planes | changed |
| 25 | combo-off-screen | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | same |
| 26 | combo-partly-off-screen | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 27 | combo-nv12 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 28 | combo-nv12-upscale-2x | accept | 1/2 | 1 | accept | 0/2 | 0,1 | same-split | advise-more-planes | changed |
| 29 | combo-unsupported-format-HWLX | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | same |
| 30 | zpos-distinct-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | same |
| 31 | zpos-inverted-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | same |
| 32 | zpos-sparse-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | same |
| 33 | zpos-bg-on-top-2 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 34 | combo-4-layers-beyond-planes | accept | 3/4 | 0 | accept | 2/4 | 0,1 | liftoff-more-planes | same-split | changed |

### Summary

| change | frames |
|---|---|
| same | 27 |
| changed | 8 |
| newly-compared | 0 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 35 |

