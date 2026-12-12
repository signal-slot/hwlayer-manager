# am62p-r5f-pmu-calib

`am62p-r5f-pmu-calib.py` **computes; it does not measure.** It takes PMU cycle deltas and 25 MHz reference deltas that
someone else recorded, derives `f_core` from calibration spans, and converts spans to microseconds. `f_core` is only
what the input gives; the script states no clock frequency of its own. Source of the method:
`docs/am62p-r5f-cycle-counter-source.md`. Standard library only; run with `-I`:

    python3 -I scripts/am62p-r5f-pmu-calib.py [--tolerance PCT] [--overhead CYC] [--ref-hz HZ] [--strict] [FILE...]

Input is read from the files, or stdin if none (or `-`). `#` lines and blank lines are ignored.

## Input

Two equivalent forms, auto-detected from the first record: CSV with a header line, or one `key=value` record per line
(space or comma separated). Fields:

| field | records | meaning |
|---|---|---|
| `kind` | all | `cal` (calibration span, e.g. a `k_busy_wait`), `span` (timed span), `overhead` |
| `name` | all | label, optional |
| `pmu_delta` | all | PMU cycle delta (`PMCCNTR` end - start, unsigned); for `overhead`, the back-to-back read delta |
| `ref_delta` | cal, span | `k_cycle_get_32()` delta in ticks of the reference counter (25 MHz by default, `--ref-hz`); must be >= 1 for `cal` |
| `overflow` | cal, span | `PMOVSR` bit 31 after the span, 0 or 1 |
| `overhead` | optional, span | read overhead in PMU cycles for this span |

CSV needs at least the `kind` and `pmu_delta` columns; unused columns may be left empty.

## What it computes

- `f_core` per calibration span = `pmu_delta * ref_hz / ref_delta`; reported as mean, min, max and spread
  (`(max-min)/mean`). Calibration spans with `overflow=1` are excluded and listed.
- Per span: `us_pmu = (pmu_delta - overhead) / f_core`, `us_ref = ref_delta / ref_hz` (the reference is not
  overhead-corrected). Overhead precedence: the span's own `overhead`, else the minimum of `kind=overhead` records, else
  `--overhead`, else 0.
- `diff%` = `|us_pmu - us_ref| / us_ref`. Flags: `OVERFLOW`, `DISAGREE` (diff above `--tolerance`, default 5),
  `REF0` (ref delta 0, no comparison), `OVERHEAD>DELTA`. The reference ticks are 40 ns; for spans of a few
  microseconds a disagreement is quantisation, not a fault.

Exit status: 0 ok, 1 flagged spans with `--strict`, 2 malformed input (bad integer, overflow not 0/1, wrong field count,
unknown kind or field, missing columns, no usable calibration, no spans) or bad usage. Errors go to stderr.

## Mapping a readiness log

The readiness-summary tool or a hand edit of the app's log maps onto the format by writing one line per timed span, e.g.
`kind=span name=ready_isr pmu_delta=... ref_delta=... overflow=0`. This script does not parse the app's console format.
Fixtures in `scripts/testdata/am62p-r5f-pmu-calib/` are synthetic numbers, not board data. Test: `sh scripts/am62p-r5f-pmu-calib.test.sh`.
