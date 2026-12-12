All logs here are **synthetic**: invented numbers in the app's console format, written for the summary tool's test.
They are not board results and must not be cited as such.
`run1`-`run3`: three-run set (run3 lacks ready-thread). `ticks1`: with `CAL`, `OVERHEAD`, `ticks`, `ovf`.
`ovf`: overflow, FAIL result, no CLOCK. `noresult`, `partial`: no or cut-short `RESULT`.
`pmu-pass`: copy of the app's QEMU fixture `pass-pmu.log` (synthetic, not a board log) with `PMU` lines. `pmu-bit31-clear`: the same with `pmcntenset` bit 31 cleared, synthetic.
`pmu-span-board`: run 1 of the 2026-12-12 readiness report rebuilt in the app's line format (`TIME` + `PMU span ... ticks25`, no `ticks` on `TIME`); not a raw board log.
