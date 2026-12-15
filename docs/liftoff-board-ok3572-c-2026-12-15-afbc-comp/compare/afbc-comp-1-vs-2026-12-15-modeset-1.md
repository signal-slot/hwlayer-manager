## Comparison: 2026-12-15 modeset-1 -> 2026-12-15 afbc-comp-1

### Header

| key | 2026-12-15 modeset-1 | 2026-12-15 afbc-comp-1 |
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

| frame | name | 2026-12-15 modeset-1 libliftoff | 2026-12-15 modeset-1 placed | 2026-12-15 modeset-1 composed | 2026-12-15 afbc-comp-1 libliftoff | 2026-12-15 afbc-comp-1 placed | 2026-12-15 afbc-comp-1 composed | 2026-12-15 modeset-1 class | 2026-12-15 afbc-comp-1 class | 2026-12-15 modeset-1 comp libliftoff/advise | 2026-12-15 afbc-comp-1 comp libliftoff/advise | change |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | two-planes | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 1 | rotate | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 2 | move-0 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 3 | move-900 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 4 | move-1800 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 5 | move-2700 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 6 | a-over-b | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 7 | b-over-a | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 8 | alpha-plane | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 9 | alpha-pixel | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 10 | combo-1-layer-full | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | changed |
| 11 | combo-2-layers | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 12 | combo-3-layers | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | changed |
| 13 | combo-4-layers | accept | 4/4 | - | accept | 4/4 | - | same-split | same-split | n/a/- | -/- | changed |
| 14 | combo-5-layers | accept | 5/5 | - | accept | 5/5 | - | same-split | same-split | n/a/- | -/- | changed |
| 15 | combo-6-layers | accept | 5/6 | 0 | accept | 0/6 | 0,1,2,3,4,5 | liftoff-more-planes | advise-more-planes | n/a/59 | -/59 | changed |
| 16 | combo-7-layers | accept | 5/7 | 0,1 | accept | 0/7 | 0,1,2,3,4,5,6 | liftoff-more-planes | advise-more-planes | n/a/59 | -/59 | changed |
| 17 | combo-1-layer-partial | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | n/a/- | -/- | changed |
| 18 | combo-plane-alpha-50 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 19 | combo-argb-opaque | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 20 | combo-blend-premultiplied | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 21 | combo-blend-coverage | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 22 | combo-upscale-2x | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 23 | combo-downscale-2x | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 24 | combo-rotate-90 | accept | 1/2 | 1 | accept | 0/2 | 0,1 | same-split | advise-more-planes | n/a/149 | -/149 | changed |
| 25 | combo-off-screen | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | n/a/- | -/- | changed |
| 26 | combo-partly-off-screen | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 27 | combo-nv12 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 28 | combo-nv12-upscale-2x | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 29 | combo-unsupported-format-HWLX | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | n/a/n/a | -/n/a | changed |
| 30 | zpos-distinct-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | changed |
| 31 | zpos-inverted-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | changed |
| 32 | zpos-sparse-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | n/a/- | -/- | changed |
| 33 | zpos-bg-on-top-2 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | n/a/- | -/- | changed |
| 34 | combo-8-layers-beyond-planes | accept | 5/8 | 0,1,2 | accept | 0/8 | 0,1,2,3,4,5,6,7 | liftoff-more-planes | advise-more-planes | n/a/59 | -/59 | changed |

### Summary

| change | frames |
|---|---|
| same | 0 |
| changed | 35 |
| comp-split | 0 |
| newly-compared | 0 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 35 |

