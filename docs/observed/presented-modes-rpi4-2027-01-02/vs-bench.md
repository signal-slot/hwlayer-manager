Presented blend: median over runs of the per-run median blend_us, without submission 1. Bench: median over bench logs of ns_median (logs dated 2027-01-02). Differences (presented minus bench), ratios and sums are inferred, as is a figure scaled per pixel. A CPU blend is not hardware composition and never counts toward M1, M2 or M3.

| group | runs presented / bench | presented blend us | bench case and path | bench us | difference us | ratio | presented pixels | bench covered |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| opinplace | 5 / 3 | 61957.0 | 540x540-opaque blend | 60352.5 | +1604.5 | 1.027 | 291600 | 291600 |
| opdirect | 5 / 3 | 2435.0 | 540x540-opaque direct | 1777.6 | +657.4 | 1.370 | 291600 | 291600 |
| opdirect, with map | 5 / 3 | 2435.0 | 540x540-opaque direct+map | 2331.5 (sum, inferred) | +103.5 | 1.044 | 291600 | 291600 |
| pminplace | 5 / 3 | 64701.0 | 540x540-premul100 blend | 62968.3 | +1732.7 | 1.028 | 291600 | 291600 |
| pmshadows1 | 5 / 3 | 51728.0 | 540x540-premul100 shadow-frame | 49808.7 | +1919.3 | 1.039 | 291600 | 291600 |
| pmshadows3 | 5 / 3 | 13472.0 | 540x540-premul100 shadow-frame-copysrc | 11905.2 | +1566.8 | 1.132 | 291600 | 291600 |
