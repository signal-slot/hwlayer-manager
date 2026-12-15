## Comparison: 2026-12-15-plain-1 -> 2026-12-15-leads-modeset-crtc82

### Header

| key | 2026-12-15-plain-1 | 2026-12-15-leads-modeset-crtc82 |
|---|---|---|
| format | liftoff-crosscheck real 1 | liftoff-crosscheck real 1 |
| date | 2026-12-15 | 2026-12-15 |
| kernel | Linux 6.18.55-current-rockchip64 aarch64 | Linux 6.18.55-current-rockchip64 aarch64 |
| driver | rockchip | rockchip |
| device | /dev/dri/card0 | /dev/dri/card0 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck | frames.xcheck |
| origin | observed 2026-12-13 fresh probe of the NanoPC-T6 (fixtures/rk3588-<board>-2026-12-13.probe.txt); constraints read from rk3588-backend-design.md; frame shapes synthetic | observed 2026-12-13 fresh probe of the NanoPC-T6 (fixtures/rk3588-<board>-2026-12-13.probe.txt); constraints read from rk3588-backend-design.md; frame shapes synthetic |
| options | profile=Generic scaling=33=up:0x40000/down:0x40000,39=up:0x40000/down:0x40000,45=up:0x40000/down:0x40000,51=up:0x40000/down:0x40000,57=up:0x80000/down:0x80000,63=up:0x80000/down:0x80000,69=up:0x80000/down:0x80000,75=up:0x80000/down:0x80000 | profile=Generic scaling=33=up:0x40000/down:0x40000,39=up:0x40000/down:0x40000,45=up:0x40000/down:0x40000,51=up:0x40000/down:0x40000,57=up:0x80000/down:0x80000,63=up:0x80000/down:0x80000,69=up:0x80000/down:0x80000,75=up:0x80000/down:0x80000 |
| compose-target | XR24 linear opaque, the size of the output | XR24 linear opaque, the size of the output |
| device-outputs | 81 | 81 |
| device-planes | 33,45,51,57,63,69,75,39 | 33,45,51,57,63,69,75,39 |
| iterations | 100 | 100 |

Timings are not compared. Provenance: old observed (observed 2026-12-13 fresh probe of the NanoPC-T6 (fixtures/rk3588-<board>-2026-12-13.probe.txt); constraints read from rk3588-backend-design.md; frame shapes synthetic, 2026-12-15), new observed (observed 2026-12-13 fresh probe of the NanoPC-T6 (fixtures/rk3588-<board>-2026-12-13.probe.txt); constraints read from rk3588-backend-design.md; frame shapes synthetic, 2026-12-15).

### Frames

| frame | name | 2026-12-15-plain-1 libliftoff | 2026-12-15-plain-1 placed | 2026-12-15-plain-1 composed | 2026-12-15-leads-modeset-crtc82 libliftoff | 2026-12-15-leads-modeset-crtc82 placed | 2026-12-15-leads-modeset-crtc82 composed | 2026-12-15-plain-1 class | 2026-12-15-leads-modeset-crtc82 class | change |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | two-planes | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 1 | rotate | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 2 | move-0 | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 3 | move-900 | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 4 | move-1800 | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 5 | move-2700 | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 6 | a-over-b | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 7 | b-over-a | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 8 | alpha-plane | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 9 | alpha-pixel | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 10 | combo-1-layer-full | accept | 1/1 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 11 | combo-2-layers | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 12 | combo-3-layers | accept | 3/3 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 13 | combo-4-layers | accept | 4/4 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 14 | combo-5-layers | accept | 4/5 | 0 | skipped:no-mode | - | - | liftoff-more-planes | not-compared(liftoff-skipped) | no-longer-compared |
| 15 | combo-6-layers | accept | 4/6 | 0,1 | skipped:no-mode | - | - | liftoff-more-planes | not-compared(liftoff-skipped) | no-longer-compared |
| 16 | combo-7-layers | accept | 4/7 | 0,1,2 | skipped:no-mode | - | - | liftoff-more-planes | not-compared(liftoff-skipped) | no-longer-compared |
| 17 | combo-1-layer-partial | accept | 1/1 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 18 | combo-plane-alpha-50 | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 19 | combo-argb-opaque | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 20 | combo-blend-premultiplied | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 21 | combo-blend-coverage | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 22 | combo-upscale-2x | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 23 | combo-downscale-2x | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 24 | combo-rotate-90 | accept | 0/2 | 0,1 | skipped:no-mode | - | - | advise-more-planes | not-compared(liftoff-skipped) | no-longer-compared |
| 25 | combo-off-screen | accept | 2/2 | - | skipped:no-mode | - | - | liftoff-more-planes | not-compared(liftoff-skipped) | no-longer-compared |
| 26 | combo-partly-off-screen | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 27 | combo-nv12 | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 28 | combo-nv12-upscale-2x | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 29 | combo-unsupported-format-HWLX | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | same |
| 30 | zpos-distinct-3 | accept | 3/3 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 31 | zpos-inverted-3 | accept | 3/3 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 32 | zpos-sparse-3 | accept | 3/3 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 33 | zpos-bg-on-top-2 | accept | 2/2 | - | skipped:no-mode | - | - | same-split | not-compared(liftoff-skipped) | no-longer-compared |
| 34 | combo-8-layers-beyond-planes | accept | 4/8 | 0,1,2,3 | skipped:no-mode | - | - | liftoff-more-planes | not-compared(liftoff-skipped) | no-longer-compared |

### Summary

| change | frames |
|---|---|
| same | 1 |
| changed | 0 |
| newly-compared | 0 |
| no-longer-compared | 34 |
| only-old | 0 |
| only-new | 0 |
| total | 35 |

