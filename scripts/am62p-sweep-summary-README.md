# am62p-sweep-summary

`scripts/am62p-sweep-summary.py` turns captured logs of the M3-03 link probe
([`tests/board/am62p_r5f_m3_03_link`](../tests/board/am62p_r5f_m3_03_link/README.md))
into a markdown table of scene 10 (flip sweep) results. Python 3, standard
library only. It only reads the logs.

```
python3 -I scripts/am62p-sweep-summary.py LOG [LOG ...]
```

Line formats are those of the
[2026-12-12 run report](../docs/am62p-r5f-link-probe-run-report-2026-12-12.md):

- `SWEEP 10 offset <n> us: before <a> mid-write <b> dropped <c>, busy retries <d>: ok`
- `SCENE 10 flip-sweep: ... before <a> mid-write <b> dropped <c> ...`
- `RESULT ...`

Lines may carry a prefix. The last `SCENE 10` line wins. For RESULT the last `RESULT PASS|FAIL ...` line wins; a line like the run script's `result: RESULT line seen ...` is used only if there is no PASS/FAIL line.

## Output (stdout)

One row per log: file name, RESULT text, scene 10 before / mid-write /
dropped totals (from the `SCENE 10` line), and the offsets (us) whose `SWEEP`
line had mid-write above 0. Then a total row (runs, runs with any mid-write,
total mid-write frames) and a histogram: mid-write frames per offset over all
logs.

## `--boundary` (opt-in)

`python3 -I scripts/am62p-sweep-summary.py --boundary LOG [LOG ...]` adds two
columns, then one line per run after the histogram. Without the flag the
output is unchanged (the test compares it with stored goldens).

- boundary (us): the lowest `SWEEP 10` offset whose line reads `before`
  (`-` if none); the point where `dropped` turns into `before`.
- mid-write distance: each mid-write offset minus the boundary, e.g. `-10`.
- check line `NAME: CONSISTENT` or `NAME: CONTRADICTS item N[, M]`, with N the
  number in the "What would contradict the explanation" list of
  [the scene 10 note](../docs/am62p-r5f-scene10-mid-write-source.md):
  1 a mid-write at a coarse offset (<= 14000 us) or more than 20 us below the
  boundary; 2 more than two mid-write offsets or not adjacent (10 us step);
  3 no `dropped` or no boundary, or offsets not ordered dropped, mid-write,
  before; 4 a mid-write `SWEEP` line whose status is not `ok`. Items 5 and 6
  are not checked (5 is a code change; 6 is weak and needs several runs). A
  run without mid-write is CONSISTENT. The check is a screen against the
  note's inferred explanation, not a proof.

Exit codes are unchanged; a CONTRADICTS line does not change them.

## `--cross-run` (opt-in)

Combinable with `--boundary`. Appends one line after everything else, for
item 6 of the note (the same hit offset in every run). A run's hit offsets are
its sorted mid-write offsets; runs with a mid-write are compared as sets:

- `CROSSRUN CONSISTENT (hit offsets us: LOG: OFF[,OFF]; ...; distinct N of M runs)`: the runs' offset sets are not all equal.
- `CROSSRUN CONTRADICTS item 6 (...)`: two or more runs have a mid-write and all share the same offsets (`distinct 1`).
- `CROSSRUN INSUFFICIENT n`: fewer than two logs have a mid-write (n of them do). Not an error.

The note calls item 6 weak (a fixed offset is allowed if jitter is below
10 us), so CONTRADICTS item 6 is a flag to look, not a refutation. Without the
flag the output is unchanged; exit codes are unchanged. Fixture
`synthetic-crossrun-shifted.log` is synthetic.

## Exit status

- 0: every log has a `RESULT` line and a `SCENE 10` line.
- 1: at least one is missing; stderr has `missing RESULT line in NAME` or
  `missing SCENE 10 line in NAME`. The table is still printed.
- 2: no argument or an unreadable file.

## Test

`sh scripts/am62p-sweep-summary.test.sh`. Fixtures in
`scripts/testdata/am62p-sweep-summary/`: `report-2026-12-12.log` is the
SWEEP, SCENE 10 and RESULT lines copied from the 2026-12-12 report (totals
`before 24 mid-write 1 dropped 23`, mid-write at 15950 us);
`pass-one-midwrite.log` is a copy of it; `pass-none.log` and `truncated.log`
are edited copies (synthetic, not board runs). The `synthetic-*.log` fixtures (coarse, three-mid, no-boundary, order, fail,
two-adjacent) are **synthetic**, edited from the report fixture for the
boundary test; they are not board results and must not be cited as such.
`default-*.golden` are the default outputs. The summary says nothing about
how often mid-write happens beyond the logs it is given.
