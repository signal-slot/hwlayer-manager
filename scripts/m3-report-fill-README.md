# m3-report-fill

`m3-report-fill.py` (Python 3, standard library only) fills
`docs/m3-am62p-report-template.md` from the files of a board session and writes
the report to stdout. It reads no board and writes no file. It never invents a
value: a `<...>` it cannot fill stays, and each one is listed on stderr.

```sh
python3 -I scripts/m3-report-fill.py --date 2026-12-01 \
  --console trace-console.txt \
  --board-info board-info.md \
  --torizon-check torizon-check.txt \
  --photos session/photos --verdicts session/verdicts \
  > docs/m3-am62p-report.md
sh scripts/check-m3-report.sh
```

Exit: 0 everything filled, 1 placeholders remain, 2 input error (missing
`--date`, unreadable file, bad option).

## Inputs

| Option | Content | Fills |
| --- | --- | --- |
| `--date` | `YYYY-MM-DD` of the run (required) | Date |
| `--console` | extracted trace console; `SCENE 1..8` and `RESULT PASS/FAIL` lines, optionally behind a `[...]` prefix; NUL bytes dropped; the last line per scene wins | console block, commits/latched table and its explanation, releases, refused scenes |
| `--board-info` | output of `am62p-board-info.sh` (markdown table) | Board, BSP, Kernel, Panel (first `connected` DRM connector) |
| `--torizon-check` | output of `am62p-torizon-check.sh` | restore date (from `DATE`), "Torizon up over ssh" |
| `--photos DIR` | one image per scene, `photo-sceneN.png` (also `.jpg`, `.jpeg`, `sceneN.*`) | the `Photo N:` lines, as links |
| `--verdicts DIR` | per scene a file `sceneN.txt` (also `.json/.log/.out/.md`, `scene-N`, `scene_N`) holding the `camera-check.py` output (text ending in `VERDICT: PASS|FAIL`, or `--json`), or a line `SKIP <reason>` / `BLOCKED <reason>` written by the operator | the `Scene N: camera-check` lines |
| `--photo-link-base PATH` | prefix for the photo links (default: `--photos` as given) | link text |
| `--text KEY=VALUE` | author text for what no tool produces; KEY is one of `image`, `route`, `build-inputs`, `composition`, `fixes`, `stopped`, `restored`, `rebooted` | the matching placeholder |

Photo links are written as `[name](PATH)` and `check-m3-report.sh` resolves
them relative to the report or the repository root, so give `--photos` (or
`--photo-link-base`) as a path relative to where the report will live.

## What it does not fill, on purpose

Image, route and build inputs, the two-plane composition text, the fixes, what
was stopped and restored, and "rebooted" are not in any session file, so they
stay as placeholders unless given with `--text`. The releases section states
the released counts from the console and says nothing about a leaked plane.
A missing photograph or an unreadable verdict is left as a placeholder, not
turned into SKIP. A torizon-check that is not `TORIZON UP` is written as `NO,
...` and noted on stderr.

Values taken from inputs are made one line, `<`/`>` become parentheses, and
IPv4/IPv6/MAC addresses, tty paths and `user@host` strings are replaced by
`[redacted]` (with a note on stderr). Still read the report before committing.
The template's preamble and "Filled by" lines are dropped from the output.

## Test

```sh
sh scripts/m3-report-fill.test.sh
```

Synthetic inputs in `$TMPDIR`; the test checks values, exit codes 0/1/2, the
redaction, and that `check-m3-report.sh` accepts the filled temporary file. It
does not write `docs/m3-am62p-report.md`. Like the other script tests it is not
in `check-all.sh`'s list.
