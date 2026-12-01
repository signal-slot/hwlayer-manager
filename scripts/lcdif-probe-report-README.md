# lcdif-probe-report

Turns the saved stdout of `lcdif_probe` runs (Armadillo-X2) into Markdown
tables for `docs/imx8mp-x2-board.md`. Python 3, standard library only. It
reads files only and touches no board.

    python3 -I scripts/lcdif-probe-report.py --date YYYY-MM-DD [--expect FILE] [--strict] RUN.txt...

- One table per mode (`testonly-formats`, `pitch`, `alpha`); the mode comes
  from the `RESULT <mode> ...` lines, since the probe does not print it.
- Every result cell ends `(observed <date>)`; `--date` is the day of the
  board run, not of the report.
- `vs expect` is `match`, `differs`, `no expectation` (key absent) or
  `missing` (a run has no lines of that mode).
- `pitch=` and `seconds=` are shown but not compared.
- `CARD`, `MODE`, `RESTORE` and `VERDICT` lines are listed under Run
  context. Any other line, or a malformed `RESULT`, is listed under
  Unparsed lines. Nothing is dropped.
- `--strict` exits 1 if any row differs or is missing or any line is
  unparsed. Exit 2 is a usage or file error.

Expectations come from `scripts/lcdif-probe-expect.py` (`--expect` to
override). The report loads it with `runpy` and uses either a function
`expected(key)` or a dict `EXPECT`; the key is `<mode> <key fields>`, e.g.
`testonly format=RG16`, `pitch step=wide testonly=0 allow_modeset=1`,
`alpha format=AR24`, and the value the compared fields, e.g.
`addfb=ok commit=ok`. If the file is absent or has neither, the column
says `no expectation`. **That file was not in the tree when this was
written; the interface above is an assumption and may need a small
adapter.**

Test: `sh scripts/lcdif-probe-report.test.sh` (fixtures in
`scripts/testdata/lcdif-probe-report/`, made-up output, no hardware).
