# am62p-observed-fill

Drafts `docs/platform-capabilities.md` (TI AM62P section) from an M3 AM62P session directory, for the
desk step after the board session (item `am62p-observed-matrix`). Python 3,
standard library only, run with `-I`.

    python3 -I scripts/am62p-observed-fill.py SESSION_DIR YYYY-MM-DD [--template FILE] > docs/platform-capabilities.md (TI AM62P section)

It prints the template `docs/platform-capabilities.md` (TI AM62P section) (or `--template`)
with every row filled from the session files. Exit 0 ok, 2 usage or input
error. It never reads a board and never writes a file.

## Session directory

All files are optional; a missing one leaves its rows `not recorded`.

| File (alternatives) | Content | Rows it fills |
|---|---|---|
| `console.txt` (`console.log`, `trace.txt`) | any text holding the board test's `SETUP`, `SCENE` and `RESULT` lines (a raw trace-buffer dump with prefixes works) | Console, `latched_count` follows, Board test, one "Scene N name" row each, Refused scenes, panel size, vsyncs |
| `board-info.md` (`board-info.txt`) | output of `scripts/am62p-board-info.sh` | Board, BSP, Kernel, Panel, Firmware image, CRTCs / outputs |
| `state-before.txt` (`state-snapshot.txt`) | `am62p-state-snapshot.sh snapshot` before the session | Display controller (tidss binding), Weston on the board |
| `state-after.txt` | the same after the Torizon reboot | row "State snapshot after the reboot" (SAME or differs; needs both) |

If a scene appears twice in the console, the last line wins.

## Output rules

- A filled row carries the tag `observed (DATE)` and the report section
  (`§name`) the template names. The date is the second argument.
- A row without data says `not recorded` in value and tag. Nothing is
  guessed, and nothing is carried over from the matrix or the source studies.
- No row is tagged `read from source` or `inferred`: those are judgements and
  the person finishing the file adds them. The draft header says so; replace
  the header and read every row before committing.
- Rows the template has no label for (per scene results) go into "Rows added
  by the board run".
- Lines of the input that look like IPv4 addresses, host names (a known
  domain suffix, `hostname:`, `user@host`), serial numbers or `/dev/tty` and
  `/dev/serial` paths are dropped before use. stderr lists the count per file
  and kind, never the text. A dropped line can cost a row (it then reads
  `not recorded`); the patterns are deliberately wide, so a version string of
  four dotted numbers is dropped too.
- stderr ends with `N field(s) filled, M not recorded`.

## Test

    sh scripts/am62p-observed-fill.test.sh

Uses the synthetic session in `scripts/testdata/am62p-observed-fill/session`
(labelled synthetic, no addresses). Fake values to be dropped are built at run
time in the test.
