Presented blend: median over runs of the per-run median blend_us, without submission 1. Bench: median over bench logs of ns_median (logs dated 2027-01-02). Differences (presented minus bench), ratios and sums are inferred, as is a figure scaled per pixel. A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

| group | runs presented / bench | presented blend us | bench case and path | bench us | difference us | ratio | presented pixels | bench covered |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| opinplace | 5 / 3 | 114246.0 | 960x540-opaque blend | 110528.1 | +3717.9 | 1.034 | 518400 | 518400 |
| opdirect | 5 / 3 | 4407.0 | 960x540-opaque direct | 2854.0 | +1553.0 | 1.544 | 518400 | 518400 |
| opdirect, with map | 5 / 3 | 4407.0 | 960x540-opaque direct+map | 4028.8 (sum, inferred) | +378.2 | 1.094 | 518400 | 518400 |
| pminplace | 5 / 3 | 119580.0 | 960x540-premul100 blend | 115811.8 | +3768.2 | 1.033 | 518400 | 518400 |
| pmshadows1 | 5 / 3 | 94520.0 | 960x540-premul100 shadow-frame | 91743.9 | +2776.1 | 1.030 | 518400 | 518400 |
| pmshadows3 | 5 / 3 | 24117.0 | 960x540-premul100 shadow-frame-copysrc | 22547.3 | +1569.7 | 1.070 | 518400 | 518400 |
