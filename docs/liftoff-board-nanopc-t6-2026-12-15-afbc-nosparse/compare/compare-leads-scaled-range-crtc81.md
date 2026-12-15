## Comparison: leads-scaled-range-crtc81 -> nosparse-scaled-range-crtc81

### Header

| key | leads-scaled-range-crtc81 | nosparse-scaled-range-crtc81 |
|---|---|---|
| format | liftoff-crosscheck real 1 | liftoff-crosscheck real 1 |
| date | 2026-12-15 | 2026-12-15 |
| kernel | Linux 6.18.55-current-rockchip64 aarch64 | Linux 6.18.55-current-rockchip64 aarch64 |
| driver | rockchip | rockchip |
| device | /dev/dri/card0 | /dev/dri/card0 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck | frames.xcheck |
| origin | synthetic 2026-12-15 hand-made imitation of the RK3588 scaling classes (one plane at 4x, two at 8x, one unscaled primary); no board, no hardware claim | synthetic 2026-12-15 hand-made imitation of the RK3588 scaling classes (one plane at 4x, two at 8x, one unscaled primary); no board, no hardware claim |
| options | profile=Generic scaling=10=none,11=up:0x40000/down:0x40000,12=up:0x80000/down:0x80000,13=up:0x80000/down:0x80000 | profile=Generic scaling=10=none,11=up:0x40000/down:0x40000,12=up:0x80000/down:0x80000,13=up:0x80000/down:0x80000 |
| compose-target | XR24 linear opaque, the size of the output | XR24 linear opaque, the size of the output |
| device-outputs | 81 | 81 |
| device-planes | 33,45,51,57,63,69,75,39 | 33,45,51,57,63,69,75,39 |
| iterations | 100 | 100 |

Timings are not compared. Provenance: old observed (synthetic 2026-12-15 hand-made imitation of the RK3588 scaling classes (one plane at 4x, two at 8x, one unscaled primary); no board, no hardware claim, 2026-12-15), new observed (synthetic 2026-12-15 hand-made imitation of the RK3588 scaling classes (one plane at 4x, two at 8x, one unscaled primary); no board, no hardware claim, 2026-12-15).

### Frames

| frame | name | leads-scaled-range-crtc81 libliftoff | leads-scaled-range-crtc81 placed | leads-scaled-range-crtc81 composed | nosparse-scaled-range-crtc81 libliftoff | nosparse-scaled-range-crtc81 placed | nosparse-scaled-range-crtc81 composed | leads-scaled-range-crtc81 class | nosparse-scaled-range-crtc81 class | leads-scaled-range-crtc81 comp libliftoff/advise | nosparse-scaled-range-crtc81 comp libliftoff/advise | change |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | x2 | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | n/a/63 | n/a/63 | same |
| 1 | x4 | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | n/a/63 | n/a/63 | same |
| 2 | x5 | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | n/a/63 | n/a/63 | same |
| 3 | x8 | accept | 2/2 | - | accept | 2/2 | - | liftoff-more-planes | liftoff-more-planes | n/a/63 | n/a/63 | same |
| 4 | x9 | accept | 0/2 | 0,1 | accept | 0/2 | 0,1 | advise-more-planes | advise-more-planes | n/a/63 | n/a/63 | same |

### Summary

| change | frames |
|---|---|
| same | 5 |
| changed | 0 |
| comp-split | 0 |
| newly-compared | 0 |
| no-longer-compared | 0 |
| only-old | 0 |
| only-new | 0 |
| total | 5 |

