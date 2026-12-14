## Comparison: 2026-12-13 -> 2026-12-14 plain

### Header

| key | 2026-12-13 | 2026-12-14 plain |
|---|---|---|
| format | liftoff-crosscheck real 1 | liftoff-crosscheck real 1 |
| date | 2026-12-13 | 2026-12-14 |
| kernel | Linux 6.12.58 aarch64 | Linux 6.12.58 aarch64 |
| driver | rockchip | rockchip |
| device | /dev/dri/card0 | /dev/dri/card0 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck | frames.xcheck |
| origin | observed 2026-12-13 fresh read-only probe of the OK3572-C (fixtures/rk3572-<board>-2026-12-13.probe.txt); constraints read from rk3572-display-source.md; frame shapes synthetic | observed 2026-12-13 fresh read-only probe of the OK3572-C (fixtures/rk3572-<board>-2026-12-13.probe.txt); constraints read from rk3572-display-source.md; frame shapes synthetic |
| options | profile=Generic scaling=up:0x80000/down:0x80000 | profile=Generic scaling=59=up:0x80000/down:0x80000,106=up:0x80000/down:0x80000,149=up:0x80000/down:0x40000,167=up:0x80000/down:0x40000,184=up:0x80000/down:0x80000,203=up:0x80000/down:0x80000,77=none,124=none |
| compose-target | XR24 linear opaque, the size of the output | XR24 linear opaque, the size of the output |
| device-outputs | 94,141 | 94,141 |
| device-planes | 59,106,149,167,184,203,77,124 | 59,106,149,167,184,203,77,124 |
| iterations | 100 | 100 |

Timings are not compared. Provenance: old observed (observed 2026-12-13 fresh read-only probe of the OK3572-C (fixtures/rk3572-<board>-2026-12-13.probe.txt); constraints read from rk3572-display-source.md; frame shapes synthetic, 2026-12-13), new observed (observed 2026-12-13 fresh read-only probe of the OK3572-C (fixtures/rk3572-<board>-2026-12-13.probe.txt); constraints read from rk3572-display-source.md; frame shapes synthetic, 2026-12-14).

### Frames

| frame | name | 2026-12-13 libliftoff | 2026-12-13 placed | 2026-12-13 composed | 2026-12-14 plain libliftoff | 2026-12-14 plain placed | 2026-12-14 plain composed | 2026-12-13 class | 2026-12-14 plain class | change |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | two-planes | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 1 | rotate | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 2 | move-0 | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 3 | move-900 | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 4 | move-1800 | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 5 | move-2700 | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 6 | a-over-b | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 7 | b-over-a | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 8 | alpha-plane | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 9 | alpha-pixel | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 10 | combo-1-layer-full | accept | 1/1 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 11 | combo-2-layers | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 12 | combo-3-layers | accept | 3/3 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 13 | combo-4-layers | accept | 4/4 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 14 | combo-5-layers | accept | 5/5 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 15 | combo-6-layers | accept | 5/6 | 0 | skipped:crtc-inactive | - | - | liftoff-more-planes | not-compared(liftoff-skipped) | changed |
| 16 | combo-7-layers | accept | 5/7 | 0,1 | skipped:crtc-inactive | - | - | liftoff-more-planes | not-compared(liftoff-skipped) | changed |
| 17 | combo-1-layer-partial | accept | 1/1 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 18 | combo-plane-alpha-50 | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 19 | combo-argb-opaque | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 20 | combo-blend-premultiplied | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 21 | combo-blend-coverage | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 22 | combo-upscale-2x | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 23 | combo-downscale-2x | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 24 | combo-rotate-90 | accept | 1/2 | 1 | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 25 | combo-off-screen | accept | 2/2 | - | skipped:crtc-inactive | - | - | liftoff-more-planes | not-compared(liftoff-skipped) | changed |
| 26 | combo-partly-off-screen | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 27 | combo-nv12 | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 28 | combo-nv12-upscale-2x | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 29 | combo-unsupported-format-HWLX | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | same |
| 30 | zpos-distinct-3 | accept | 3/3 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 31 | zpos-inverted-3 | accept | 3/3 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 32 | zpos-sparse-3 | accept | 3/3 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 33 | zpos-bg-on-top-2 | accept | 2/2 | - | skipped:crtc-inactive | - | - | same-split | not-compared(liftoff-skipped) | changed |
| 34 | combo-8-layers-beyond-planes | accept | 5/8 | 0,1,2 | skipped:crtc-inactive | - | - | liftoff-more-planes | not-compared(liftoff-skipped) | changed |

### Summary

| change | frames |
|---|---|
| same | 1 |
| changed | 34 |
| only-old | 0 |
| only-new | 0 |
| total | 35 |

