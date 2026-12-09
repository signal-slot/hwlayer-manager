# am62p-m3-03-report-skeleton.py: the dated M3-03 board report, drafted

`am62p-m3-03-report-skeleton.py` prints the Markdown skeleton of `docs/m3-03-am62p-report-<date>.md`: every section [check-m3-03-report.sh](check-m3-03-report.sh) looks for, in the line forms it accepts, filled from whatever the session hands it. Run it with `python3 -I`; it uses the standard library only, reads the text files it is given, writes nothing and touches no device. The report file itself is written by the session, by hand, into `docs/`; this tool never does.

**A draft is not a result.** A field whose input was not supplied becomes `not measured: <reason>`, never a guess, and the reason says which tool was not run. Each section ends with the evidence tags it carries, in the form [docs/board-tests.md](../docs/board-tests.md) asks for: observed with a date, read from source, inferred. Nothing in the output is a measurement of this tool's own.

## Use

```sh
python3 -I scripts/am62p-m3-03-report-skeleton.py --date 2026-12-09 \
    --console console.txt --gobit-stats gobit.txt \
    --params-file params.txt --map-symbols map.txt \
    --photo-manifest manifest.txt --camera-check camera-check.txt \
    --torizon-check torizon.txt --host-time "image B=103" \
    > m3-03-am62p-report-2026-12-09.md
```

The date is the only required argument. The names of the files above are placeholders for the session's own files; the report never carries a path, so nothing of the host is printed either.

Pass a flag line with `--params=` and an equals sign: the line starts with `-D`, and `--params -DEXTRA_CFLAGS=...` reads as another option. `--params-file` avoids the question.

| Input | Fills | Tool it comes from |
| --- | --- | --- |
| `--console FILE` | the `SCENE 9` to `SCENE 12` lines, the `RESULT` line, the console block, the HOLD names | [am62p-trace-extract.py](am62p-trace-extract.py) |
| `--gobit-stats FILE` | the GO bit figure and the commit-to-latch figure | [am62p-gobit-stats.py](am62p-gobit-stats.py) |
| `--params LINE`, `--params-file FILE` | the `M3_*` table, `M3_BURST_N` included | the `-D` flag line of [am62p-m3-03-params.py](am62p-m3-03-params.py) |
| `--map-symbols FILE` | which object supplies `__aeabi_memclr4` (M3-05) | [map-symbol-provider.py](map-symbol-provider.py) |
| `--photo-manifest FILE` | the photograph and camera-check lines, and the HOLD coverage against the console | [am62p-photo-manifest.py](am62p-photo-manifest.py) |
| `--camera-check FILE` (repeatable) | a saved verdict, quoted with its failing regions | [camera-check.py](camera-check.py) |
| `--torizon-check FILE` | the `TORIZON UP` verdict line, pasted as the tool printed it | [am62p-torizon-check.sh](am62p-torizon-check.sh) |
| `--host-time LABEL=TEXT` (repeatable) | one `host time per run` line per run; a bare number is read as seconds | the session's own clock |

Exit status: 0 the report was printed (placeholders included), 2 a usage or read error. The count of fields left as placeholders goes to stderr, so a draft that cannot pass the checker is not mistaken for a finished one.

## What a placeholder cannot fill

Three checks of [check-m3-03-report.sh](check-m3-03-report.sh) want a value that no placeholder can stand in for, and a draft with no input fails on exactly those three:

- `torizon-up`: the tool's own verdict line, pasted. Prose about the line does not count, and the draft does not print the words at all until `--torizon-check` is given.
- `m3-params`: `M3_BURST_N` followed by a number, which only the parameter line has.
- `host-time`: a number and a unit, which only the session's clock has.

The other checks accept `not measured: <reason>`, so the structural lines (`SCENE 9` to `SCENE 12`, `RESULT`, the run script, the three evidence tags, the heading date) are in the draft from the first run. A reason must open with a word of three or more characters, because that is what the checker's pattern reads after the separator; the tool refuses to print a shorter one rather than print a line the checker would reject.

`sh scripts/check-m3-03-report.sh FILE` on a finished draft must print `REPORT PASS`. The file has to be named `m3-03-am62p-report-<date>.md` and hold the same date in a heading; the tool prints the date but cannot check the name of the file it is redirected to.

## What it does not do

- It does not write any file, and it does not create anything under `docs/`.
- It does not read a board, run a tool or reach the network; the inputs are files the session already has.
- It does not judge a scene. A `SCENE n` line counts the console lines behind it and says `not run on the board` for a scene the console says was skipped on the host; whether the HOLD is right is for the reader, with the photograph and the register log. A picture is judged together with the console, never alone ([docs/m3-03-session-procedure.md](../docs/m3-03-session-procedure.md)).
- It does not scrub the caller's prose. Every line taken from an input goes through the same redaction as [m3-report-fill.py](m3-report-fill.py) applies, and a redaction is listed at the end of the report so it is never silent; text the session writes into the report itself is not covered.
- It does not fill the sections the checker does not name but a report needs: board, BSP, kernel, panel, firmware image, fixes and repeat runs. Add them by hand, as in [docs/m3-am62p-report.md](../docs/m3-am62p-report.md).

## Test

`sh scripts/am62p-m3-03-report-skeleton.test.sh`: with every fixture input the draft passes [check-m3-03-report.sh](check-m3-03-report.sh), and with no input it fails on `torizon-up`, `m3-params` and `host-time` only. The test also runs the evidence-tag and secret scans on both drafts, checks that a fake address in an input never reaches the report, and checks that no dated report is left in `docs/`. Every fixture and every draft is written into `$TMPDIR` and removed with the test.