# am62p-matrix-facts

Writes the facts file for `scripts/am62p-matrix-fill.py` from an M3 session
directory, so the facts are not typed by hand after the board session. Python 3,
standard library only; run it as `python3 -I`. It reads files only. It never
touches a device and never edits the matrix.

    python3 -I scripts/am62p-matrix-facts.py SESSION_DIR [--matrix MATRIX] [-o FILE]

`--matrix` defaults to `docs/am62p-imx95-matrix.md`. The facts go to stdout, or
to `FILE`. Then:

    python3 -I scripts/am62p-matrix-facts.py S >facts.txt
    python3 -I scripts/am62p-matrix-fill.py docs/am62p-imx95-matrix.md facts.txt \
        --date YYYY-MM-DD >new.md

## Session directory

Same layout as `scripts/check-m3-session-dir.sh`:

| File | Used for |
| --- | --- |
| `trace.txt` (or `trace0.txt`, `trace.log`, `console.txt`) | `SCENE n ...` and `RESULT ...` lines (a leading marker like `[trace] ` is fine). The last line per scene wins. |
| `verdicts/sceneN.txt` or `.json` | camera-check verdict per scene (`VERDICT: PASS/FAIL`, or the `pass` field) |
| `board-info.md` | scanned only; no matrix row takes board, BSP, kernel or panel, so it is not mapped (a warning says so) |
| `facts-extra.txt` | optional, hand-written rows in the fill tool's `label = value | tag` syntax |

## Rows written

All with the tag `observed` (the fill tool adds the date). A row is written
only if the session holds what it needs.

| Row | Needs |
| --- | --- |
| `Planes (count, type)` | scene 2 with status 0, presented |
| `Planes and overlay` | the same; adds the scene 2 camera verdict if there is one |
| `Commit / latch model` | at least one SCENE line: last commits and latched, scenes where they are equal, releases per scene, refused scenes (status not 0) |
| `` `latched_count` follows `` | at least one SCENE line; says the comparison is of console counters, the GO bit register is not read |
| `VSYNC reporting` | a RESULT line with `vsyncs N` |
| `Board test` | a RESULT line and SCENE lines |

Each row that is not written gets a warning on stderr naming its label. A
missing file only gives warnings; the exit status stays 0.

## Safety

- A line in any input that holds an IPv4 address, MAC address, 32-digit hex id,
  `/dev/tty*` or `/dev/serial*` path, a Toradex-style host name, a serial
  number or `user@host` is dropped before reading, with a warning that gives the
  file and line number but not the text.
- The output is checked again before it is written.
- A label that is in more than one AM62P table (today `Engine backend`) is
  refused with exit 2 unless written `label@N` (N = 1-based AM62P table
  number). This applies to rows from `facts-extra.txt`; the built-in rows are
  not ambiguous. A label that is not in the matrix is left out with a warning.

## Exit status

0 facts written (also with warnings). 2 usage error, bad `facts-extra.txt`,
unreadable matrix, or an ambiguous label.

## Test

    sh scripts/am62p-matrix-facts.test.sh

Fixtures in `scripts/testdata/am62p-matrix-facts/` are synthetic and hold no
board data; see the README there. The test also runs the output through
`am62p-matrix-fill.py` on a copy of the matrix, and builds the IPv4 case at
run time.
