# check-scenario-rows.sh

Guards that the scenario rows A1-A6 do not drift apart between the three
files that define, run and report them. POSIX `sh`, needs `grep`, `sed`,
`sort`, `tr` (busybox is enough).

    scripts/check-scenario-rows.sh
    scripts/check-scenario-rows.sh SH PY MD     # fixtures, in this order

The optional arguments are `board-scenarios.sh`, `scenario-report.py` and
`docs/board-scenarios.md`; each defaults to the repository file.

## Where row ids are read

A row id is `A` followed by digits.

| file | place |
|---|---|
| `board-scenarios.sh` | the `rows=` default; the `default LIST` in the `--rows` usage text; the first `for r in …` loop |
| `scenario-report.py` | the `ROWS = [...]` list |
| `docs/board-scenarios.md` | table lines that start `\| A<n> \|` |

The docs table is the definition. Each other place is compared with it, and
every row it lacks or adds is printed.

## Output and exit codes

One line per place with its row set, then `FAIL: <place> is missing row A3
(in board-scenarios.md)` or `… has extra row A7 (not in board-scenarios.md)`
on stderr, or `ok: rows agree: A1 A2 …`.

| exit | meaning |
|---|---|
| 0 | all places have the same rows |
| 1 | the sets differ, or a place yielded no rows (its pattern changed) |
| 2 | a file argument is not a file, or too many arguments |

If a place is reworded so that its pattern no longer matches, the check
fails with an empty set rather than passing silently.

## Self-test

`sh scripts/check-scenario-rows.test.sh` runs the check on the repository,
then on fixtures it creates under `$TMPDIR`: a consistent set, a row missing
from the Python list, an extra row in the shell script, a row only in the
docs, drift in the usage text alone, a missing file and an empty source. It
prints `all tests passed` on success.
