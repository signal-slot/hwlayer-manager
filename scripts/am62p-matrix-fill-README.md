# am62p-matrix-fill

Sets the AM62P cells of `docs/am62p-imx95-matrix.md` (M3-04) from a facts
file, so the edit after a board session is mechanical and reviewable. Python 3,
standard library only. It never writes the matrix: it prints the result.

    python3 scripts/am62p-matrix-fill.py MATRIX FACTS [--date YYYY-MM-DD] [--check]

Facts file: one `row key = value | tag` per line; blank lines and `#` lines are
ignored.

- The row key is the matrix row label (first cell), matched exactly, in tables
  that have a header cell starting with `AM62P`. A label used in several such
  tables (for example `Engine backend`) must be written `label@N`, N being the
  1-based number of the AM62P table.
- Tags: `observed`, `read from source`, `inferred`, `not recorded`.
- `observed` needs `--date`; the cell becomes `value; observed (YYYY-MM-DD)`,
  which `check-am62p-matrix.sh` accepts. Other tags give `value; tag`.
  `not recorded` takes no value and gives `not recorded`.
- A value must not contain `|`. Duplicate keys are rejected.

Only the named rows' AM62P cells change; the i.MX95 column and all other text
stay byte-identical (an empty facts file reproduces the matrix exactly).

`--check` prints nothing and exits 1 if the output would differ from the
matrix, 0 if not. Errors (unknown row key, bad tag, `observed` without a date,
ambiguous key, bad syntax) exit 2.

Example, writing the result in place after review:

    python3 scripts/am62p-matrix-fill.py docs/am62p-imx95-matrix.md facts.txt \
        --date 2026-11-30 >new.md && mv new.md docs/am62p-imx95-matrix.md

Test: `sh scripts/am62p-matrix-fill.test.sh` (synthetic data in
`scripts/testdata/am62p-matrix-fill/`, plus the real matrix with empty facts).
