# Fixtures for scripts/am62p-sweep-summary.py

All files here are **synthetic or edited copies**. They are test inputs, never
board results; do not cite them as such. `synthetic-crossrun-shifted.log` is
the report fixture with the mid-write moved from 15950 us to 15940 us (for the
`--cross-run` contradiction case).

`synthetic-runscript-result.log` is `pass-none.log` with the run script's
own `result: RESULT line seen after 54 trace copies` line appended after the
probe's RESULT line, as the 2026-12-12 repeat logs have it (synthetic).
