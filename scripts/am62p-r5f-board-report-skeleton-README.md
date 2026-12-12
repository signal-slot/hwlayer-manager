# am62p-r5f-board-report-skeleton.py: skeletons for the AM62P R5F board reports

```sh
python3 -I scripts/am62p-r5f-board-report-skeleton.py {readiness|exit-paths|linkprobe-repeat} --date YYYY-MM-DD [--runs N]
```

Prints a Markdown skeleton on stdout. It reads no file, writes no file (the report is written by hand into `docs/`) and touches no board. Standard library only. Exit 0 printed, 2 usage error (bad kind, bad or missing date, `--runs` below the minimum, `--runs` with `exit-paths`).

| Kind | Report it drafts | Runs |
| --- | --- | --- |
| `readiness` | `docs/fences/am62p-r5f-readiness-<date>.md` | at least 3 (default 3); each run has a fenced console block with `SCENE ready`, `SCENE failed`, `SCENE timeout` and `RESULT` lines, and a cycle table |
| `exit-paths` | `docs/am62p-r5f-exit-paths-run-report-<date>.md` | one section each: exit 4, exit 129, 130, 143, failed unbind, `--timeout` expiry; each result is `observed <date>` or `not caused: reason` |
| `linkprobe-repeat` | `docs/am62p-r5f-link-probe-repeat-run-report-<date>.md` | at least 5 (default 5); per-run table of the scene 10 mid-write count |

Every value is a `<FILL: ...>` placeholder; nothing is invented. Every skeleton:

- uses the evidence tags of [check-evidence-tags.sh](check-evidence-tags.sh) and [check-doc-tags.sh](check-doc-tags.sh) (`observed <date>` on each tagged figure, with the session date in the text);
- states, in the readiness kind, that real DMA-done interrupts, display and anything counting toward M3 are not measured (the other kinds say it too, in their own words);
- ends with a section for the `TORIZON UP` line of [am62p-torizon-check.sh](am62p-torizon-check.sh), run after the session's last action. The placeholder `<FILL: TORIZON UP>` stands where the bare line goes; an unfilled skeleton therefore fails [check-torizon-final.sh](check-torizon-final.sh). A kept `BOOT_ID` line must read `BOOT_ID <omitted>`.
- holds no board address, host name, IP, serial number or UART path.

The tag text says "observed <date>" for the figures; the session deletes any line it did not observe. The skeleton states nothing as measured.

## Before citing a report

```sh
sh scripts/check-am62p-r5f-readiness-report.sh docs/fences/am62p-r5f-readiness-<date>.md   # readiness only
sh scripts/check-torizon-final.sh docs/<report>.md
sh scripts/check-doc-tags.sh docs/<report>.md
sh scripts/check-no-board-secrets.sh -- docs/<report>.md
```

## Test

`sh scripts/am62p-r5f-board-report-skeleton.test.sh` compares each kind with its golden file in `testdata/am62p-r5f-board-report-skeleton/` (date 2026-12-20), checks bad arguments, runs the tag and secret checkers, and fills the readiness skeleton with a fixture value (every placeholder `1234`, the Torizon placeholder `TORIZON UP`) to check that it passes `check-am62p-r5f-readiness-report.sh`. Regenerate the golden files after an intended change with the command above and `--date 2026-12-20`.
