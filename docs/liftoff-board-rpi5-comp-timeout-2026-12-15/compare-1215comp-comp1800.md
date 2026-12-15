## Comparison: old -> new

### Header

| key | old | new |
|---|---|---|
| format | liftoff-crosscheck real 1 | liftoff-crosscheck real 1 |
| date | 2026-12-15 | 2026-12-15 |
| kernel | Linux 6.18.50+rpt-rpi-2712 aarch64 | Linux 6.18.50+rpt-rpi-2712 aarch64 |
| driver | vc4 | vc4 |
| device | /dev/dri/card1 | /dev/dri/card1 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck | frames.xcheck |
| origin | observed 2026-11-28 docs/platform-capabilities.md at commit eab4162; constraints read from hvs-backend-design.md | observed 2026-11-28 docs/platform-capabilities.md at commit eab4162; constraints read from hvs-backend-design.md |
| options | profile=Generic scaling=48=none,67=none,83=none,95=none,107=none,118=none,129=none,140=none,151=none,162=none,173=none,184=none,195=none,206=none,217=none,228=none | profile=Generic scaling=48=none,67=none,83=none,95=none,107=none,118=none,129=none,140=none,151=none,162=none,173=none,184=none,195=none,206=none,217=none,228=none |
| compose-target | XR24 linear opaque, the size of the output | XR24 linear opaque, the size of the output |
| device-outputs | 94 | 94 |
| device-planes | 83,107,118,129,140,151,162,173,184,195,206,217,228,239,250,657 | 83,107,118,129,140,151,162,173,184,195,206,217,228,239,250,657 |
| iterations | 100 | 100 |

Timings are not compared. Provenance: old observed (observed 2026-11-28 docs/platform-capabilities.md at commit eab4162; constraints read from hvs-backend-design.md, 2026-12-15), new observed (observed 2026-11-28 docs/platform-capabilities.md at commit eab4162; constraints read from hvs-backend-design.md, 2026-12-15).

### Frames

| frame | name | old libliftoff | old placed | old composed | new libliftoff | new placed | new composed | old class | new class | change |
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
| 15 | combo-6-layers | accept | 6/6 | - | accept | 6/6 | - | same-split | same-split | same |
| 16 | combo-7-layers | accept | 6/7 | 0 | accept | 7/7 | - | advise-more-planes | same-split | changed |
| 17 | combo-1-layer-partial | accept | 1/1 | - | accept | 1/1 | - | same-split | same-split | same |
| 18 | combo-plane-alpha-50 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 19 | combo-argb-opaque | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 20 | combo-blend-premultiplied | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 21 | combo-blend-coverage | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 22 | combo-upscale-2x | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | same |
| 23 | combo-downscale-2x | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | same |
| 24 | combo-rotate-90 | accept | 0/2 | 0,1 | accept | 0/2 | 0,1 | advise-more-planes | advise-more-planes | same |
| 25 | combo-off-screen | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | same |
| 26 | combo-partly-off-screen | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 27 | combo-nv12 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 28 | combo-nv12-upscale-2x | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | same |
| 29 | combo-unsupported-format-HWLX | skipped:unsupported-format | - | - | skipped:unsupported-format | - | - | not-compared(liftoff-skipped) | not-compared(liftoff-skipped) | same |
| 30 | zpos-distinct-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | same |
| 31 | zpos-inverted-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | same |
| 32 | zpos-sparse-3 | accept | 3/3 | - | accept | 3/3 | - | same-split | same-split | same |
| 33 | zpos-bg-on-top-2 | accept | 2/2 | - | accept | 2/2 | - | same-split | same-split | same |
| 34 | combo-14-layers-beyond-planes | accept | 14/14 | - | accept | 14/14 | - | same-split | same-split | same |

### Summary

| change | frames |
|---|---|
| same | 34 |
| changed | 1 |
| newly-compared | 0 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 35 |

