# rt1170-tcm-compare.py

Puts the two images of
[`tests/board/rt1170_tcm_bench`](../tests/board/rt1170_tcm_bench/README.md)
(code in flash, code in ITCM) into one Markdown table, next to the differences
that table 11.1 of
[`docs/rt1170-blend-expectation.md`](../docs/rt1170-blend-expectation.md) says
to expect.

**The expected ranges are inferred**, worked out before any measurement, and
hold only under the assumptions of that section. **The result is timing evidence
only:** never part of M1 to M3, and not the M3-06 choice.

```
python3 -I scripts/rt1170-tcm-compare.py --flash-rev COMMIT --itcm-rev COMMIT [--page PAGE] LOG LOG
```

Python 3, standard library only. Test: `sh scripts/rt1170-tcm-compare.test.sh`
(**synthetic** logs written by the test, not a board run).

## Input

- `LOG LOG`: the console logs as captured, one per image, in either order. They
  are read by
  [`rt1170-blend-bench-report.py`](rt1170-blend-bench-report-README.md), so a
  failed or unfinished run is refused as there. `extract.sh` output is not
  enough.
- `--flash-rev`, `--itcm-rev`: the repository commit each image was built from,
  7 to 40 hex digits. **The app does not print it**, so the script takes your
  word for it and cannot check it against the log. Note it when you build
  (`git rev-parse HEAD`, with a clean tree). An abbreviated hash matches the
  full one.
- `--page`: default the page in `docs/`. The table is found by its columns
  (`comparison...`, `kind`, `the rest`, `bounds`), not by its place. The script
  holds no range.

## Output

The revisions, board targets and core clock, then one row per pair of
placements. A part that a row of table 11.1 does not name is the same on both
sides and takes each of its values, so the stack and overlay rows appear once
for each image: 26 rows.

| Column | Value |
|---|---|
| `comparison`, `kind` | from table 11.1 |
| `first`, `second` | the two placements; the page's "first minus second" |
| `first ns_median`, `second ns_median` | from the `BENCH` lines |
| `difference ms` | first median minus second median |
| `first spread ms`, `second spread ms` | `ns_max - ns_min` of each case |
| `expected range ms` | the page's `bounds` cell as written |
| `reading` | see below |

| Reading | Meaning |
|---|---|
| `not resolved` | the size of the difference does not exceed the larger of the two spreads |
| `inside the expected range` | resolved, and from the lower to the upper figure, both ends included |
| `outside the expected range (below)`, `(above)` | resolved, and past that end |
| `resolved; the page gives no range` | the cell is `none` |
| `resolved; the page gives no range at this clock` | the logs' clock is not the 996 MHz the page assumes |

Inside a range is not a confirmation. For an outside one, see the "What would
contradict this" tables of section 11. A range marked `refills only` leaves the
load latency out (section 11.3). Section 11.7 says what to check before any
comparison, including the link to `rt1170_blend_bench`, which this script does
not do. It does not apply the floors of section 11.1 either.

## Exit codes

- 0: table printed, whatever the readings.
- 1: the logs are refused; the reason goes to stderr and nothing to stdout:
  - both logs are of the same image;
  - the two revisions differ;
  - the clocks differ;
  - the case sizes or the sets of cases differ (also another
    `CONFIG_TCM_BENCH_BAND_ROWS` in one image);
  - a pair the page names is not in the logs (both images built with other band
    rows than the page's 16);
  - a log that `rt1170-blend-bench-report.py` refuses, or that is not of
    `rt1170_tcm_bench`.
- 2: usage error, a file that cannot be read, or a page whose table is missing
  or not understood.

The board targets are printed and not compared: check that both logs name the
same one.
