## Comparison: 2026-12-14 plain -> 2026-12-15 modeset-comp

### Header

| key | 2026-12-14 plain | 2026-12-15 modeset-comp |
|---|---|---|
| format | liftoff-crosscheck real 1 | liftoff-crosscheck real 1 |
| date | 2026-12-14 | 2026-12-15 |
| kernel | Linux 6.12.58 aarch64 | Linux 6.12.58 aarch64 |
| driver | rockchip | rockchip |
| device | /dev/dri/card0 | /dev/dri/card0 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck | frames.xcheck |
| origin | observed 2026-12-13 fresh read-only probe of the OK3572-C (fixtures/rk3572-<board>-2026-12-13.probe.txt); constraints read from rk3572-display-source.md; frame shapes synthetic | observed 2026-12-13 fresh read-only probe of the OK3572-C (fixtures/rk3572-<board>-2026-12-13.probe.txt); constraints read from rk3572-display-source.md; frame shapes synthetic |
| options | profile=Generic scaling=59=up:0x80000/down:0x80000,106=up:0x80000/down:0x80000,149=up:0x80000/down:0x40000,167=up:0x80000/down:0x40000,184=up:0x80000/down:0x80000,203=up:0x80000/down:0x80000,77=none,124=none | profile=Generic scaling=59=up:0x80000/down:0x80000,106=up:0x80000/down:0x80000,149=up:0x80000/down:0x40000,167=up:0x80000/down:0x40000,184=up:0x80000/down:0x80000,203=up:0x80000/down:0x80000,77=none,124=none |
| compose-target | XR24 linear opaque, the size of the output | XR24 linear opaque, the size of the output |
| device-outputs | 94,141 | 94,141 |
| device-planes | 59,106,149,167,184,203,77,124 | 59,106,149,167,184,203,77,124 |
| iterations | 100 | 100 |

Timings are not compared. Provenance: old observed (observed 2026-12-13 fresh read-only probe of the OK3572-C (fixtures/rk3572-<board>-2026-12-13.probe.txt); constraints read from rk3572-display-source.md; frame shapes synthetic, 2026-12-14), new observed (observed 2026-12-13 fresh read-only probe of the OK3572-C (fixtures/rk3572-<board>-2026-12-13.probe.txt); constraints read from rk3572-display-source.md; frame shapes synthetic, 2026-12-15).

### Frames

| frame | name | 2026-12-14 plain libliftoff | 2026-12-14 plain placed | 2026-12-14 plain composed | 2026-12-15 modeset-comp libliftoff | 2026-12-15 modeset-comp placed | 2026-12-15 modeset-comp composed | 2026-12-14 plain class | 2026-12-15 modeset-comp class | change |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | two-planes | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 1 | rotate | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 2 | move-0 | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 3 | move-900 | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 4 | move-1800 | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 5 | move-2700 | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 6 | a-over-b | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 7 | b-over-a | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 8 | alpha-plane | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 9 | alpha-pixel | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 10 | combo-1-layer-full | skipped:crtc-inactive | - | - | accept | 1/1 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 11 | combo-2-layers | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 12 | combo-3-layers | skipped:crtc-inactive | - | - | accept | 3/3 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 13 | combo-4-layers | skipped:crtc-inactive | - | - | accept | 4/4 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 14 | combo-5-layers | skipped:crtc-inactive | - | - | accept | 5/5 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 15 | combo-6-layers | skipped:crtc-inactive | - | - | accept | 4/6 | 0,1 | not-compared(liftoff-skipped) | same-split | newly-compared |
| 16 | combo-7-layers | skipped:crtc-inactive | - | - | accept | 4/7 | 0,1,2 | not-compared(liftoff-skipped) | same-split | newly-compared |
| 17 | combo-1-layer-partial | skipped:crtc-inactive | - | - | accept | 1/1 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 18 | combo-plane-alpha-50 | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 19 | combo-argb-opaque | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 20 | combo-blend-premultiplied | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 21 | combo-blend-coverage | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 22 | combo-upscale-2x | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 23 | combo-downscale-2x | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 24 | combo-rotate-90 | skipped:crtc-inactive | - | - | accept | 0/2 | 0,1 | not-compared(liftoff-skipped) | advise-more-planes | newly-compared |
| 25 | combo-off-screen | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | liftoff-more-planes | newly-compared |
| 26 | combo-partly-off-screen | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 27 | combo-nv12 | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 28 | combo-nv12-upscale-2x | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 29 | combo-unsupported-format-HWLX | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | same |
| 30 | zpos-distinct-3 | skipped:crtc-inactive | - | - | accept | 3/3 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 31 | zpos-inverted-3 | skipped:crtc-inactive | - | - | accept | 3/3 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 32 | zpos-sparse-3 | skipped:crtc-inactive | - | - | accept | 3/3 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 33 | zpos-bg-on-top-2 | skipped:crtc-inactive | - | - | accept | 2/2 | - | not-compared(liftoff-skipped) | same-split | newly-compared |
| 34 | combo-8-layers-beyond-planes | skipped:crtc-inactive | - | - | accept | 4/8 | 0,1,2,3 | not-compared(liftoff-skipped) | same-split | newly-compared |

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

