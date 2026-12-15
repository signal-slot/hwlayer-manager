## Comparison: plain -> modeset

### Header

| key | plain | modeset |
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

| frame | name | plain libliftoff | plain placed | plain composed | modeset libliftoff | modeset placed | modeset composed | plain class | modeset class | change |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | two-planes | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 1 | rotate | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 2 | move-0 | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 3 | move-900 | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 4 | move-1800 | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 5 | move-2700 | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 6 | a-over-b | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 7 | b-over-a | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 8 | alpha-plane | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 9 | alpha-pixel | skipped:crtc-inactive | - | - | accept | 1/2 | 1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 10 | combo-1-layer-full | skipped:crtc-inactive | - | - | accept | 0/1 | 0 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 11 | combo-2-layers | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 12 | combo-3-layers | skipped:crtc-inactive | - | - | accept | 0/3 | 0,1,2 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 13 | combo-4-layers | skipped:crtc-inactive | - | - | accept | 0/4 | 0,1,2,3 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 14 | combo-5-layers | skipped:crtc-inactive | - | - | accept | 0/5 | 0,1,2,3,4 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 15 | combo-6-layers | skipped:crtc-inactive | - | - | accept | 0/6 | 0,1,2,3,4,5 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 16 | combo-7-layers | skipped:crtc-inactive | - | - | accept | 0/7 | 0,1,2,3,4,5,6 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 17 | combo-1-layer-partial | skipped:crtc-inactive | - | - | accept | 0/1 | 0 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 18 | combo-plane-alpha-50 | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 19 | combo-argb-opaque | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 20 | combo-blend-premultiplied | skipped:crtc-inactive | - | - | accept | 1/2 | 0 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 21 | combo-blend-coverage | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 22 | combo-upscale-2x | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 23 | combo-downscale-2x | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 24 | combo-rotate-90 | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 25 | combo-off-screen | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 26 | combo-partly-off-screen | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 27 | combo-nv12 | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 28 | combo-nv12-upscale-2x | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 29 | combo-unsupported-format-HWLX | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | same |
| 30 | zpos-distinct-3 | skipped:crtc-inactive | - | - | accept | 0/3 | 0,1,2 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 31 | zpos-inverted-3 | skipped:crtc-inactive | - | - | accept | 0/3 | 0,1,2 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 32 | zpos-sparse-3 | skipped:crtc-inactive | - | - | accept | 0/3 | 0,1,2 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 33 | zpos-bg-on-top-2 | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 34 | combo-4-layers-beyond-planes | skipped:crtc-inactive | - | - | accept | 0/4 | 0,1,2,3 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |

### Summary

| change | frames |
|---|---|
| same | 1 |
| changed | 0 |
| newly-compared | 34 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 35 |

