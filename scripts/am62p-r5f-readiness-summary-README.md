# am62p-r5f-readiness-summary

`am62p-r5f-readiness-summary.py` **summarises; it does not measure.** It reads console logs of several board runs of
`tests/board/am62p_r5f_readiness/` (the same logs `host/check-readiness-log.sh` checks) and prints a per-case table.
Standard library only; run with `-I`:

    python3 -I scripts/am62p-r5f-readiness-summary.py LOG [LOG...]

Exit: 0 every log has a complete `RESULT PASS|FAIL` line (a FAIL is shown, not an error); 1 some log lacks a `RESULT`
line or its `RESULT` is cut short (`INCOMPLETE`); 2 usage or unreadable file. It is not a verdict: use
`check-readiness-log.sh` for that.

## Input read

- `RESULT PASS|FAIL ...`, `SCENE n name: ... ok|FAIL`, `CLOCK ... measured_hz N`.
- `TIME n scene metric: count N cycles min a max b mean c ns ...`: the app's per-run min/max/mean over its reps, in
  `PMCCNTR` cycles. Cases: ready = `ready-isr`, `ready-thread`; failed = `failed-isr`, `failed-thread`;
  timeout = `timeout`.
- Optional extras on a `TIME` line, as the cyclecounter-source handoff asks the app to print: `ticks min a max b mean c`
  (25 MHz `k_cycle_get_32` ticks; `ref` is accepted for `ticks`) and `ovf 0|1` (also `overflow`, `pmovsr`).
  **The format of these extras is assumed**: the readiness-pmu item had not merged when this was written. Lines
  that do not match are ignored or noted, never guessed.
- Optional `CAL ... pmu_delta=N ref_delta=M [overflow=K]` (k_busy_wait calibration) and `OVERHEAD ... pmu_delta=N`
  (back-to-back read pair), also assumed key=value forms.

## Output

Per case/scene/metric across runs: number of runs with the line; cycles as min of the runs' mins, median of the runs'
means, max of the runs' maxes; the same for ticks where printed; microseconds likewise. Flags: `MISSING-IN-n-RUN(S)`
(a run lacks the line; a scene with no line at all prints `MISSING-LINES`), `OVERFLOW` (`ovf` set), `NO-OVF-INFO`,
`NO-TICKS`, `NON-PASS-RUN`, `NO-US` (no calibration), `CAL-<flag>` (flag from pmu-calib, e.g. `CAL-DISAGREE`),
`MISSING-RESULT` (per run).

## Microseconds

Per run, the tool writes the run's min/mean/max spans in the input format of `scripts/am62p-r5f-pmu-calib.py` and calls it
(pmu-calib has merged); `f_core` and the overhead come from it. Calibration source per run, printed in the output:
`CAL` lines if the app printed them; otherwise the app's own `CLOCK` line, `measured_hz` as a one-second span against
25 000 000 ticks (`pmu_delta=measured_hz ref_delta=25000000`); with neither, no microseconds (`NO-US`). The `CLOCK` figure
is the app's own calibration over 100 ms of `k_cycle_get_32`; the assumed 800 MHz is never used. Follow
`docs/am62p-r5f-cycle-counter-source.md`: PMCR.D must be 0 (the app sets it so); the reference ticks every 40 ns, so a
`CAL-DISAGREE` on a span of a few microseconds is quantisation, only millisecond spans (timeout) cross-check meaningfully.

Fixtures in `scripts/testdata/am62p-r5f-readiness-summary/` are synthetic, not board data. Test:
`sh scripts/am62p-r5f-readiness-summary.test.sh`.
