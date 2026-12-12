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

Lines may carry a prefix. The last `SCENE 10` and `RESULT` line of a log win.

## Output (stdout)

One row per log: file name, RESULT text, scene 10 before / mid-write /
dropped totals (from the `SCENE 10` line), and the offsets (us) whose `SWEEP`
line had mid-write above 0. Then a total row (runs, runs with any mid-write,
total mid-write frames) and a histogram: mid-write frames per offset over all
logs.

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
are edited copies (synthetic, not board runs). The summary says nothing about
how often mid-write happens beyond the logs it is given.
