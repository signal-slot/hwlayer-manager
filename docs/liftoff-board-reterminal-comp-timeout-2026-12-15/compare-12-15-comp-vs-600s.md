## Comparison: 2026-12-15 comp (60 s) -> this run comp (600 s)

### Header

| key | 2026-12-15 comp (60 s) | this run comp (600 s) |
|---|---|---|
| format | liftoff-crosscheck real 1 | liftoff-crosscheck real 1 |
| date | 2026-12-15 | 2026-12-15 |
| kernel | Linux 6.12.47+rpt-rpi-v8 aarch64 | Linux 6.12.47+rpt-rpi-v8 aarch64 |
| driver | vc4 | vc4 |
| device | /dev/dri/card0 | /dev/dri/card0 |
| libliftoff | c4226a7 (v0.5.0), joined from the C driver's output | c4226a7 (v0.5.0), joined from the C driver's output |
| input | frames.xcheck | frames.xcheck |
| origin | observed 2026-12-14 fresh read-only probe of the Seeed CM4 board, two active CRTCs (HDMI-A-1, DSI-1); transforms and max_source read from bcm2711-plane-count-source.md and hvs-backend-design.md | observed 2026-12-14 fresh read-only probe of the Seeed CM4 board, two active CRTCs (HDMI-A-1, DSI-1); transforms and max_source read from bcm2711-plane-count-source.md and hvs-backend-design.md |
| options | profile=Generic scaling=79=none,91=none,127=none,138=none,149=none,160=none,171=none,182=none,193=none,204=none,215=none,226=none,237=none,248=none,677=none,688=none | profile=Generic scaling=79=none,91=none,127=none,138=none,149=none,160=none,171=none,182=none,193=none,204=none,215=none,226=none,237=none,248=none,677=none,688=none |
| compose-target | XR24 linear opaque, the size of the output | XR24 linear opaque, the size of the output |
| device-outputs | 102,90 | 102,90 |
| device-planes | 79,91,127,138,149,160,171,182,193,204,215,226,237,248,677,688 | 79,91,127,138,149,160,171,182,193,204,215,226,237,248,677,688 |
| iterations | 100 | 100 |

Timings are not compared. Provenance: old observed (observed 2026-12-14 fresh read-only probe of the Seeed CM4 board, two active CRTCs (HDMI-A-1, DSI-1); transforms and max_source read from bcm2711-plane-count-source.md and hvs-backend-design.md, 2026-12-15), new observed (observed 2026-12-14 fresh read-only probe of the Seeed CM4 board, two active CRTCs (HDMI-A-1, DSI-1); transforms and max_source read from bcm2711-plane-count-source.md and hvs-backend-design.md, 2026-12-15).

### Frames

| frame | name | 2026-12-15 comp (60 s) libliftoff | 2026-12-15 comp (60 s) placed | 2026-12-15 comp (60 s) composed | this run comp (600 s) libliftoff | this run comp (600 s) placed | this run comp (600 s) composed | 2026-12-15 comp (60 s) class | this run comp (600 s) class | change |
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
| 15 | combo-6-layers | accept | 5/6 | 0 | accept | 6/6 | - | advise-more-planes | same-split | changed |
| 16 | combo-7-layers | accept | 6/7 | 0 | accept | 6/7 | 0 | advise-more-planes | advise-more-planes | same |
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
| 34 | combo-16-layers-beyond-planes | accept | 16/16 | - | accept | 16/16 | - | liftoff-more-planes | liftoff-more-planes | same |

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

