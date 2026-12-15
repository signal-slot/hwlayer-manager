## Comparison: 2026-12-15 modeset-1 -> 2026-12-15 modeset-comp

### Header

| key | 2026-12-15 modeset-1 | 2026-12-15 modeset-comp |
|---|---|---|
| format | liftoff-crosscheck real 1 | liftoff-crosscheck real 1 |
| date | 2026-12-15 | 2026-12-15 |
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

Timings are not compared. Provenance: old observed (observed 2026-12-13 fresh read-only probe of the OK3572-C (fixtures/rk3572-<board>-2026-12-13.probe.txt); constraints read from rk3572-display-source.md; frame shapes synthetic, 2026-12-15), new observed (observed 2026-12-13 fresh read-only probe of the OK3572-C (fixtures/rk3572-<board>-2026-12-13.probe.txt); constraints read from rk3572-display-source.md; frame shapes synthetic, 2026-12-15).

### Frames

| frame | name | 2026-12-15 modeset-1 libliftoff | 2026-12-15 modeset-1 placed | 2026-12-15 modeset-1 composed | 2026-12-15 modeset-comp libliftoff | 2026-12-15 modeset-comp placed | 2026-12-15 modeset-comp composed | 2026-12-15 modeset-1 class | 2026-12-15 modeset-comp class | change |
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
| 13 | combo-4-layers | accept | 4/4 | - | accept | 4/4 | - | same-split | same-split | same |
| 14 | combo-5-layers | accept | 5/5 | - | accept | 5/5 | - | same-split | same-split | same |
| 15 | combo-6-layers | accept | 5/6 | 0 | accept | 4/6 | 0,1 | liftoff-more-planes | same-split | changed |
| 16 | combo-7-layers | accept | 5/7 | 0,1 | accept | 4/7 | 0,1,2 | liftoff-more-planes | same-split | changed |
| 17 | combo-1-layer-partial | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | same |
| 18 | combo-plane-alpha-50 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 19 | combo-argb-opaque | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 20 | combo-blend-premultiplied | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 21 | combo-blend-coverage | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 22 | combo-upscale-2x | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 23 | combo-downscale-2x | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 24 | combo-rotate-90 | accept | 1/2 | 1 | accept | 0/2 | 0,1 | same-split | advise-more-planes | changed |
| 25 | combo-off-screen | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | same |
| 26 | combo-partly-off-screen | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 27 | combo-nv12 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 28 | combo-nv12-upscale-2x | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 29 | combo-unsupported-format-HWLX | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | same |
| 30 | zpos-distinct-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | same |
| 31 | zpos-inverted-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | same |
| 32 | zpos-sparse-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | same |
| 33 | zpos-bg-on-top-2 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 34 | combo-8-layers-beyond-planes | accept | 5/8 | 0,1,2 | accept | 4/8 | 0,1,2,3 | liftoff-more-planes | same-split | changed |

### Summary

| change | frames |
|---|---|
| same | 31 |
| changed | 4 |
| newly-compared | 0 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 35 |

