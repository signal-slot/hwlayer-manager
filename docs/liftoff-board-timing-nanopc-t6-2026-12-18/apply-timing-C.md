### Run C-run-01: libliftoff apply over n repeats and Rust medians, observed (nanopc-t6, 2026-12-18)

| frame | name | layers | verdict | apply median ms | p10 ms | p90 ms | min ms | max ms | n | advise median us | plan+validate median us | runs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | two-planes | 2 | accept | 0.072 | 0.025 | 0.083 | 0.025 | 0.123 | 50 | 27.1 | 17.8 | 3 |
| 1 | rotate | 2 | accept | 0.020 | 0.020 | 0.020 | 0.019 | 0.025 | 50 | 16.9 | 17.5 | 3 |
| 2 | move-0 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.019 | 0.022 | 50 | 14.6 | 15.2 | 3 |
| 3 | move-900 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.023 | 50 | 14.6 | 15.2 | 3 |
| 4 | move-1800 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.047 | 50 | 14.6 | 15.2 | 3 |
| 5 | move-2700 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.6 | 15.2 | 3 |
| 6 | a-over-b | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.021 | 50 | 14.6 | 15.2 | 3 |
| 7 | b-over-a | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.6 | 15.2 | 3 |
| 8 | alpha-plane | 2 | accept | 0.020 | 0.020 | 0.080 | 0.020 | 0.192 | 50 | 14.6 | 15.5 | 3 |
| 9 | alpha-pixel | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.026 | 50 | 14.6 | 15.2 | 3 |
| 10 | combo-1-layer-full | 1 | accept | 0.010 | 0.010 | 0.010 | 0.010 | 0.014 | 50 | 11.7 | 12.0 | 3 |
| 11 | combo-2-layers | 2 | accept | 0.020 | 0.020 | 0.020 | 0.019 | 0.023 | 50 | 14.7 | 15.2 | 3 |
| 12 | combo-3-layers | 3 | accept | 0.032 | 0.032 | 0.033 | 0.032 | 0.040 | 50 | 28.0 | 28.6 | 3 |
| 13 | combo-4-layers | 4 | accept | 0.046 | 0.045 | 0.047 | 0.045 | 0.061 | 50 | 20.1 | 21.0 | 3 |
| 14 | combo-5-layers | 5 | accept | 0.217 | 0.216 | 0.219 | 0.215 | 0.230 | 50 | 59.2 | 9.9 | 3 |
| 15 | combo-6-layers | 6 | accept | 0.341 | 0.339 | 0.347 | 0.338 | 0.359 | 50 | 97.3 | 11.1 | 3 |
| 16 | combo-7-layers | 7 | accept | 0.518 | 0.510 | 0.759 | 0.508 | 5.853 | 50 | 143.3 | 12.2 | 3 |
| 17 | combo-1-layer-partial | 1 | accept | 0.010 | 0.010 | 0.010 | 0.010 | 0.013 | 50 | 12.0 | 12.2 | 3 |
| 18 | combo-plane-alpha-50 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.024 | 50 | 14.6 | 15.2 | 3 |
| 19 | combo-argb-opaque | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.048 | 50 | 14.9 | 15.5 | 3 |
| 20 | combo-blend-premultiplied | 2 | accept | 0.020 | 0.020 | 0.021 | 0.020 | 0.042 | 50 | 23.9 | 24.5 | 3 |
| 21 | combo-blend-coverage | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.029 | 50 | 23.6 | 24.5 | 3 |
| 22 | combo-upscale-2x | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.027 | 50 | 14.6 | 15.5 | 3 |
| 23 | combo-downscale-2x | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.042 | 50 | 14.9 | 15.2 | 3 |
| 24 | combo-rotate-90 | 2 | accept | 0.007 | 0.007 | 0.007 | 0.007 | 0.008 | 50 | 16.0 | 2.3 | 3 |
| 25 | combo-off-screen | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 11.7 | 12.0 | 3 |
| 26 | combo-partly-off-screen | 2 | accept | 0.020 | 0.020 | 0.080 | 0.020 | 5.429 | 50 | 14.3 | 14.9 | 3 |
| 27 | combo-nv12 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.3 | 14.9 | 3 |
| 28 | combo-nv12-upscale-2x | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.3 | 14.9 | 3 |
| 29 | combo-unsupported-format-HWLX | 2 | skipped:unsupported-format | - | - | - | - | - | - | - | - | 0 |
| 30 | zpos-distinct-3 | 3 | accept | 0.033 | 0.032 | 0.033 | 0.032 | 0.036 | 50 | 16.9 | 18.1 | 3 |
| 31 | zpos-inverted-3 | 3 | accept | 0.032 | 0.032 | 0.033 | 0.032 | 0.038 | 50 | 17.2 | 18.4 | 3 |
| 32 | zpos-sparse-3 | 3 | accept | 0.033 | 0.032 | 0.033 | 0.032 | 0.035 | 50 | 17.2 | 18.1 | 3 |
| 33 | zpos-bg-on-top-2 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.026 | 50 | 14.3 | 14.9 | 3 |
| 34 | combo-8-layers-beyond-planes | 8 | accept | 0.066 | 0.065 | 0.067 | 0.065 | 0.071 | 50 | 156.9 | 6.1 | 3 |

### Run C-run-02: libliftoff apply over n repeats and Rust medians, observed (nanopc-t6, 2026-12-18)

| frame | name | layers | verdict | apply median ms | p10 ms | p90 ms | min ms | max ms | n | advise median us | plan+validate median us | runs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | two-planes | 2 | accept | 0.082 | 0.081 | 0.111 | 0.080 | 0.182 | 50 | 24.5 | 15.2 | 3 |
| 1 | rotate | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.6 | 15.2 | 3 |
| 2 | move-0 | 2 | accept | 0.020 | 0.020 | 0.076 | 0.020 | 0.127 | 50 | 14.6 | 15.2 | 3 |
| 3 | move-900 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.6 | 15.2 | 3 |
| 4 | move-1800 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.024 | 50 | 14.6 | 15.2 | 3 |
| 5 | move-2700 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.6 | 15.2 | 3 |
| 6 | a-over-b | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.9 | 15.5 | 3 |
| 7 | b-over-a | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.027 | 50 | 14.6 | 15.2 | 3 |
| 8 | alpha-plane | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.021 | 50 | 14.6 | 15.5 | 3 |
| 9 | alpha-pixel | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.025 | 50 | 14.9 | 15.5 | 3 |
| 10 | combo-1-layer-full | 1 | accept | 0.010 | 0.010 | 0.010 | 0.010 | 0.012 | 50 | 11.7 | 12.2 | 3 |
| 11 | combo-2-layers | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.021 | 50 | 14.6 | 15.2 | 3 |
| 12 | combo-3-layers | 3 | accept | 0.032 | 0.032 | 0.033 | 0.032 | 0.038 | 50 | 26.5 | 27.1 | 3 |
| 13 | combo-4-layers | 4 | accept | 0.061 | 0.047 | 0.062 | 0.046 | 0.094 | 50 | 20.1 | 21.3 | 3 |
| 14 | combo-5-layers | 5 | accept | 0.219 | 0.218 | 0.220 | 0.217 | 0.230 | 50 | 61.0 | 9.9 | 3 |
| 15 | combo-6-layers | 6 | accept | 0.343 | 0.341 | 0.355 | 0.341 | 0.389 | 50 | 97.1 | 11.1 | 3 |
| 16 | combo-7-layers | 7 | accept | 0.519 | 0.513 | 0.525 | 0.512 | 0.534 | 50 | 145.0 | 12.2 | 3 |
| 17 | combo-1-layer-partial | 1 | accept | 0.010 | 0.010 | 0.011 | 0.010 | 0.013 | 50 | 12.0 | 12.2 | 3 |
| 18 | combo-plane-alpha-50 | 2 | accept | 0.020 | 0.020 | 0.021 | 0.020 | 0.024 | 50 | 14.6 | 15.5 | 3 |
| 19 | combo-argb-opaque | 2 | accept | 0.020 | 0.020 | 0.021 | 0.020 | 0.025 | 50 | 14.9 | 15.7 | 3 |
| 20 | combo-blend-premultiplied | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.023 | 50 | 26.2 | 25.7 | 3 |
| 21 | combo-blend-coverage | 2 | accept | 0.021 | 0.020 | 0.111 | 0.020 | 0.192 | 50 | 25.4 | 25.7 | 3 |
| 22 | combo-upscale-2x | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.6 | 15.5 | 3 |
| 23 | combo-downscale-2x | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.024 | 50 | 14.9 | 15.5 | 3 |
| 24 | combo-rotate-90 | 2 | accept | 0.007 | 0.007 | 0.007 | 0.006 | 0.008 | 50 | 16.0 | 2.3 | 3 |
| 25 | combo-off-screen | 2 | accept | 0.020 | 0.020 | 0.020 | 0.019 | 0.021 | 50 | 11.7 | 12.0 | 3 |
| 26 | combo-partly-off-screen | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.4 | 14.9 | 3 |
| 27 | combo-nv12 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.3 | 14.9 | 3 |
| 28 | combo-nv12-upscale-2x | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.023 | 50 | 14.3 | 15.2 | 3 |
| 29 | combo-unsupported-format-HWLX | 2 | skipped:unsupported-format | - | - | - | - | - | - | - | - | 0 |
| 30 | zpos-distinct-3 | 3 | accept | 0.032 | 0.032 | 0.033 | 0.032 | 0.046 | 50 | 17.2 | 18.1 | 3 |
| 31 | zpos-inverted-3 | 3 | accept | 0.032 | 0.032 | 0.033 | 0.032 | 0.034 | 50 | 17.5 | 18.1 | 3 |
| 32 | zpos-sparse-3 | 3 | accept | 0.033 | 0.032 | 0.122 | 0.032 | 0.191 | 50 | 17.2 | 18.1 | 3 |
| 33 | zpos-bg-on-top-2 | 2 | accept | 0.020 | 0.020 | 0.021 | 0.020 | 0.034 | 50 | 14.3 | 14.9 | 3 |
| 34 | combo-8-layers-beyond-planes | 8 | accept | 0.066 | 0.065 | 0.066 | 0.065 | 0.072 | 50 | 157.2 | 6.4 | 3 |

### Run C-run-03: libliftoff apply over n repeats and Rust medians, observed (nanopc-t6, 2026-12-18)

| frame | name | layers | verdict | apply median ms | p10 ms | p90 ms | min ms | max ms | n | advise median us | plan+validate median us | runs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | two-planes | 2 | accept | 0.020 | 0.019 | 0.111 | 0.019 | 0.343 | 50 | 31.2 | 20.1 | 3 |
| 1 | rotate | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 19.2 | 19.8 | 3 |
| 2 | move-0 | 2 | accept | 0.020 | 0.019 | 0.020 | 0.019 | 0.021 | 50 | 14.6 | 15.2 | 3 |
| 3 | move-900 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.6 | 15.2 | 3 |
| 4 | move-1800 | 2 | accept | 0.021 | 0.020 | 0.113 | 0.020 | 15.925 | 50 | 14.6 | 15.2 | 3 |
| 5 | move-2700 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.6 | 15.2 | 3 |
| 6 | a-over-b | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.023 | 50 | 14.9 | 15.5 | 3 |
| 7 | b-over-a | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.023 | 50 | 14.9 | 15.2 | 3 |
| 8 | alpha-plane | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.040 | 50 | 14.9 | 15.5 | 3 |
| 9 | alpha-pixel | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.023 | 50 | 14.9 | 15.5 | 3 |
| 10 | combo-1-layer-full | 1 | accept | 0.010 | 0.010 | 0.010 | 0.010 | 0.012 | 50 | 11.7 | 12.2 | 3 |
| 11 | combo-2-layers | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.9 | 15.2 | 3 |
| 12 | combo-3-layers | 3 | accept | 0.033 | 0.032 | 0.033 | 0.032 | 0.042 | 50 | 26.5 | 27.1 | 3 |
| 13 | combo-4-layers | 4 | accept | 0.046 | 0.046 | 0.047 | 0.046 | 0.056 | 50 | 20.1 | 21.3 | 3 |
| 14 | combo-5-layers | 5 | accept | 0.216 | 0.215 | 0.400 | 0.214 | 11.823 | 50 | 61.8 | 9.9 | 3 |
| 15 | combo-6-layers | 6 | accept | 0.340 | 0.338 | 0.345 | 0.337 | 0.371 | 50 | 97.1 | 11.1 | 3 |
| 16 | combo-7-layers | 7 | accept | 0.512 | 0.510 | 0.524 | 0.510 | 0.533 | 50 | 145.5 | 12.2 | 3 |
| 17 | combo-1-layer-partial | 1 | accept | 0.010 | 0.010 | 0.010 | 0.010 | 0.013 | 50 | 11.7 | 12.0 | 3 |
| 18 | combo-plane-alpha-50 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.023 | 50 | 14.6 | 15.2 | 3 |
| 19 | combo-argb-opaque | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.9 | 15.5 | 3 |
| 20 | combo-blend-premultiplied | 2 | accept | 0.020 | 0.020 | 0.020 | 0.019 | 0.024 | 50 | 23.6 | 23.9 | 3 |
| 21 | combo-blend-coverage | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.021 | 50 | 24.2 | 24.5 | 3 |
| 22 | combo-upscale-2x | 2 | accept | 0.020 | 0.020 | 0.020 | 0.019 | 0.028 | 50 | 14.6 | 15.5 | 3 |
| 23 | combo-downscale-2x | 2 | accept | 0.020 | 0.020 | 0.020 | 0.019 | 0.037 | 50 | 14.9 | 15.5 | 3 |
| 24 | combo-rotate-90 | 2 | accept | 0.007 | 0.006 | 0.007 | 0.006 | 0.008 | 50 | 16.0 | 2.3 | 3 |
| 25 | combo-off-screen | 2 | accept | 0.020 | 0.020 | 0.020 | 0.019 | 0.022 | 50 | 11.7 | 12.2 | 3 |
| 26 | combo-partly-off-screen | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.024 | 50 | 14.6 | 14.9 | 3 |
| 27 | combo-nv12 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.022 | 50 | 14.3 | 15.2 | 3 |
| 28 | combo-nv12-upscale-2x | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.023 | 50 | 14.6 | 15.2 | 3 |
| 29 | combo-unsupported-format-HWLX | 2 | skipped:unsupported-format | - | - | - | - | - | - | - | - | 0 |
| 30 | zpos-distinct-3 | 3 | accept | 0.033 | 0.033 | 0.034 | 0.032 | 0.041 | 50 | 17.2 | 18.1 | 3 |
| 31 | zpos-inverted-3 | 3 | accept | 0.033 | 0.032 | 0.033 | 0.032 | 0.035 | 50 | 17.5 | 67.1 | 3 |
| 32 | zpos-sparse-3 | 3 | accept | 0.033 | 0.033 | 0.034 | 0.032 | 0.069 | 50 | 25.7 | 26.8 | 3 |
| 33 | zpos-bg-on-top-2 | 2 | accept | 0.020 | 0.020 | 0.020 | 0.020 | 0.030 | 50 | 21.3 | 15.9 | 3 |
| 34 | combo-8-layers-beyond-planes | 8 | accept | 0.066 | 0.065 | 0.099 | 0.065 | 0.469 | 50 | 156.9 | 6.4 | 3 |

### Across 3 run(s): median and range of the run apply medians, observed (nanopc-t6, 2026-12-18)

| frame | name | median of run medians ms | range of run medians ms | runs |
|---|---|---|---|---|
| 0 | two-planes | 0.072 | 0.020 - 0.082 | 3 |
| 1 | rotate | 0.020 | 0.020 - 0.020 | 3 |
| 2 | move-0 | 0.020 | 0.020 - 0.020 | 3 |
| 3 | move-900 | 0.020 | 0.020 - 0.020 | 3 |
| 4 | move-1800 | 0.020 | 0.020 - 0.021 | 3 |
| 5 | move-2700 | 0.020 | 0.020 - 0.020 | 3 |
| 6 | a-over-b | 0.020 | 0.020 - 0.020 | 3 |
| 7 | b-over-a | 0.020 | 0.020 - 0.020 | 3 |
| 8 | alpha-plane | 0.020 | 0.020 - 0.020 | 3 |
| 9 | alpha-pixel | 0.020 | 0.020 - 0.020 | 3 |
| 10 | combo-1-layer-full | 0.010 | 0.010 - 0.010 | 3 |
| 11 | combo-2-layers | 0.020 | 0.020 - 0.020 | 3 |
| 12 | combo-3-layers | 0.032 | 0.032 - 0.033 | 3 |
| 13 | combo-4-layers | 0.046 | 0.046 - 0.061 | 3 |
| 14 | combo-5-layers | 0.217 | 0.216 - 0.219 | 3 |
| 15 | combo-6-layers | 0.341 | 0.340 - 0.343 | 3 |
| 16 | combo-7-layers | 0.518 | 0.512 - 0.519 | 3 |
| 17 | combo-1-layer-partial | 0.010 | 0.010 - 0.010 | 3 |
| 18 | combo-plane-alpha-50 | 0.020 | 0.020 - 0.020 | 3 |
| 19 | combo-argb-opaque | 0.020 | 0.020 - 0.020 | 3 |
| 20 | combo-blend-premultiplied | 0.020 | 0.020 - 0.020 | 3 |
| 21 | combo-blend-coverage | 0.020 | 0.020 - 0.021 | 3 |
| 22 | combo-upscale-2x | 0.020 | 0.020 - 0.020 | 3 |
| 23 | combo-downscale-2x | 0.020 | 0.020 - 0.020 | 3 |
| 24 | combo-rotate-90 | 0.007 | 0.007 - 0.007 | 3 |
| 25 | combo-off-screen | 0.020 | 0.020 - 0.020 | 3 |
| 26 | combo-partly-off-screen | 0.020 | 0.020 - 0.020 | 3 |
| 27 | combo-nv12 | 0.020 | 0.020 - 0.020 | 3 |
| 28 | combo-nv12-upscale-2x | 0.020 | 0.020 - 0.020 | 3 |
| 29 | combo-unsupported-format-HWLX | - | - | 0 |
| 30 | zpos-distinct-3 | 0.033 | 0.032 - 0.033 | 3 |
| 31 | zpos-inverted-3 | 0.032 | 0.032 - 0.033 | 3 |
| 32 | zpos-sparse-3 | 0.033 | 0.033 - 0.033 | 3 |
| 33 | zpos-bg-on-top-2 | 0.020 | 0.020 - 0.020 | 3 |
| 34 | combo-8-layers-beyond-planes | 0.066 | 0.066 - 0.066 | 3 |

Figures are observed (nanopc-t6, 2026-12-18): libliftoff apply times are CLOCK_MONOTONIC wall times of driver_real (`apply_*_ns`, the repeats only); Rust medians are from `liftoff-crosscheck real`. `-` means no figure for that frame.
