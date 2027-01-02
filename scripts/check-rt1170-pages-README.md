# check-rt1170-pages.sh

Mechanical check of the i.MX RT1170 pages. The file name chooses the shape:

- board session page: `docs/rt1170-board-session-<YYYY-MM-DD>.md`
- bench page: `docs/rt1170-blend-bench-<YYYY-MM-DD>.md`
- results page: `docs/<name>.md`, where `<name>` is exactly one of
  `rt1170-blend-bench-runs`, `rt1170-probes`, `rt1170-sync-bench`,
  `rt1170-engine-producer-bench`, `rt1170-latch-probe`, `rt1170-tcm-bench`,
  `rt1170-lcdifv2-latch-probe`, `rt1170-elcdif-underflow`,
  `rt1170-event-delay`, `rt1170-scanout-bench`, `rt1170-copy-bench`

```
sh scripts/check-rt1170-pages.sh <page.md>...
sh scripts/check-rt1170-pages.test.sh             # self-test, synthetic fixtures
SH=dash dash scripts/check-rt1170-pages.test.sh   # the same, the check run by dash
```

Output is `ok` or one `fail <file>:<line>: <reason>` line per problem. A
missing item is reported at line 1. Exit 0 ok, 1 fail, 2 usage error (no
argument, an argument starting with `-`, an unreadable page). POSIX sh, grep
and `python3` with `precompose-bench-summary.py`. It does not check the figures.

## All shapes

1. The file name is one of those above; any other name fails (only the privacy
   rule is then applied as well).
2. Board session and bench pages only: the first `# ` line contains the file
   name's date.
3. Three statements. Each paragraph is joined into one line first (a sentence may
   wrap; leading `>` and every `*` are removed), and matching ignores case:
   - `portability evidence only`, `timing evidence only`, or both words joined by
     `and`, `or` or `/` before `evidence only`;
   - `never counts toward` (or `count`, `towards`) followed by `M1 to M3`,
     `M1 through M3`, `M1-M3`, `M1–M3`, `M1, M2 or M3` or `M1, M2 and M3`;
   - `M3-06 third target`, then, within 80 characters and with no `.` between,
     `owner's decision` or `owner's choice`.
4. Privacy rule of `check-precompose-page.sh`: no IPv4 address, no `*.local`
   host name, no tailnet host name (a name under the DNS suffix made of `ts` and
   `net`), no `/dev/tty*` path. It applies to linked logs too.

## Board session page

For each item below, one line (or table row) matches the pattern **and** carries
`observed <YYYY-MM-DD>` or `not measured` on the same line. Case is ignored.

| Item | Pattern on the line |
|---|---|
| board | the word `board`, or `MIMXRT1170` |
| board revision | `revision`, or the word `rev` |
| panel | the word `panel` |
| flash path | the word `flash`, `flashed` or `flashing` |
| console | the word `console` |

One line may serve several items.

## Results page

Besides the statements and the privacy rule above:

1. At least one `observed <YYYY-MM-DD>` tag, on one line, with a date that
   exists (2027-02-29 does not). Case is ignored. Other tags are not checked.
2. At least one link (a `](target)` link or a `[label]: target` line) to
   `<name>/<file>.log` or `./<name>/<file>.log`, relative to the page, where
   `<name>` is the page name without `.md` and the file exists. So the raw logs
   of `docs/rt1170-probes.md` are in `docs/rt1170-probes/`, not in a
   subdirectory of it. The privacy rule applies to every such linked log that
   exists; a second link to a missing log is not reported.
3. No line contains `TO FILL` (in capitals). This rule is for results pages
   only: a bench page draft with `TO FILL` lines still passes.

No title date, board fact, summary table or log content is required or checked.

## Bench page

1. The text `PRECOMPOSE-BENCH v1` appears.
2. One line has `core`, `M7` or `CPU` followed by `clock` or `frequency`
   (joined by a space, `-` or nothing) **and** a number followed, with at most
   one space, by `Hz`, `kHz`, `MHz` or `GHz`.
3. There is a summary table: a table whose first header cell is `case` (backticks
   and `**` ignored), with at least one row. A table headed `blend case` is not one.
4. Every row of every such table names `SDRAM`, `OCRAM` (`OCRAM1`, `OCRAM2`) or
   `DTCM`, in capitals, in a cell other than the case name; or its case name is
   covered by a name-to-memory table anywhere on the page.
   - A name-to-memory table has a header cell containing `case`, `name` or
     `suffix` and a header cell containing `mem`. The `dst mem` table of
     `rt1170-blend-bench-report.py` is one.
   - Only its rows that name a memory count. Their names are the `` `quoted` ``
     strings of the row, or the first cell if the row has none.
   - A name is exact (`64x64-opaque-blend.dtcm`), a suffix starting with `.`
     (`.dtcm`), or a pattern in which `<...>` or `*` stands for any text
     (`<size>-<kind>-blend`; it does not cover `...-blend.dtcm`). A name with a
     space in it is ignored.
5. Every linked log `rt1170-blend-bench/bench-*.log` (a `](target)` link or a
   `[label]: target` line, relative to the page) exists, is accepted by
   `python3 -I scripts/precompose-bench-summary.py` with `Verdict: OK`, and has
   at least one `path=blend` case (`blend+sync` does not count).
   So the linked file is the output of the app's `host/extract.sh`, not the raw
   console capture, which the summary script refuses.

Not checked: that a bench page links a log at all, and links with any other
name or directory.
