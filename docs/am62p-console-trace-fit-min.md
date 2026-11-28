# AM62P board-test console lines against the existing trace tools (desk study, bounded)

Date: 2026-11-29. Host output only: no board was used, and this is not a
hardware result. It makes no timing claim.

Question: do `scripts/check-trace-log.sh` and `scripts/trace-to-metrics.py`
accept the console lines that `tests/board/am62p_r5f` prints (SCENE, RESULT,
PANEL and the others)?

## Input

`cargo test -p composition-twoplane board_scenes -- --nocapture` prints the
host stand-in of what the MCU R5F would write into its remoteproc trace
buffer. The lines of that test were saved unchanged (apart from the cargo
and test-harness lines around them) to a scratch file `console.txt`. Two
more scratch files were made from them:

- `mixed.txt`: a few of those lines plus ordinary kernel-log-style lines
  (`[    0.000000] Booting Linux ...`, `remoteproc ...`), since the READMEs
  cover mixed logs. The kernel-style lines are invented here.
- `dated.txt`: a few of those lines under the two header comment lines the
  READMEs ask for (`# date: 2026-11-29` and `# host run, not a hardware
  result`). Not in the READMEs' "as they are" runs, but it shows what the tools
  say once the header is present.

Line kinds printed by the test: `BEGIN`, `SETUP:`, `SCENE n name:`,
`PANEL n:`, `RESULT`. None starts with `CETRACE`.

## Commands and outputs

Run from the repository root; `$S` stands for the scratch directory.

    $ sh scripts/check-trace-log.sh $S/console.txt
    fail $S/console.txt:1: no CETRACE line
    $ python3 -I scripts/trace-to-metrics.py $S/console.txt
    trace-to-metrics: no '# date: YYYY-MM-DD' comment line in the log

    $ sh scripts/check-trace-log.sh $S/mixed.txt
    fail $S/mixed.txt:1: no CETRACE line
    $ python3 -I scripts/trace-to-metrics.py $S/mixed.txt
    trace-to-metrics: no '# date: YYYY-MM-DD' comment line in the log

    $ sh scripts/check-trace-log.sh $S/dated.txt
    fail $S/dated.txt:1: no CETRACE line
    $ python3 -I scripts/trace-to-metrics.py $S/dated.txt
    trace-to-metrics: no CETRACE ev=hdr line

The exit codes were not captured per command. The READMEs give 1 for a failed
log (check-trace-log) and 2 for an input error (trace-to-metrics); the
last command of the sequence was seen to exit 2.

Both tools reject every file as a whole. Neither names a console line as
the cause: the failure is the absence of a `CETRACE` line (and, for
trace-to-metrics, of the date comment and then of `ev=hdr`). The per-line-kind
column below follows the READMEs' stated rules (only `CETRACE` and `#` lines
are read; all others are skipped) and the fact that none of the files'
failures points at a console line.

## Per line kind

| line kind | example (from the output) | check-trace-log | trace-to-metrics |
|---|---|---|---|
| BEGIN | `BEGIN hwlayer-manager board test am62p_r5f` | ignored | ignored |
| SETUP | `SETUP: panel 96x48, safety stride 384, commits 0 latched 0` | ignored | ignored |
| SCENE | `SCENE 2 app-under-safety: status 0 (expected 0), commits 4 latched 4 (+3, expected +3), presented yes, released 1 (expected 1): ok` | ignored | ignored |
| PANEL | `PANEL 2: corner blue, left red, right blue` | ignored | ignored |
| RESULT | `RESULT PASS (8 scenes, vsyncs 61)` | ignored | ignored |
| kernel-log style (mixed file) | `[    1.234567] remoteproc remoteproc0: powering up` | ignored | ignored |

"Ignored" means not read: a console log contains none of the lines the tools
need, so neither tool produces a result for it. No line kind is "accepted"
(none turns into a checked or counted record), and none is "rejected"
individually.

## Verdict

The existing tools do not fit the board test's console lines as they are,
and they are not meant to: both read only `CETRACE v=1` lines (plus `#`
comment lines), and the board test prints a different, free-text format
(`BEGIN`/`SETUP`/`SCENE`/`PANEL`/`RESULT`). Run on the console, both tools
fail the file for lack of a `CETRACE` line, and mixing in kernel-log lines
changes nothing, since both skip lines they do not read. So the tools neither
check nor count anything about the eight scenes: the commit and latched
counts, releases and refusals in the `SCENE` lines remain unread by them. The
console is currently checked only by the board-test comparison scripts, not
by these two. The count in each `SCENE` line is the board test's own
bookkeeping, not an engine `CETRACE` stream.

## Follow-ups (listed, not implemented)

1. If the board run should feed `trace-to-metrics`, the board test would need
   to emit `CETRACE v=1` `hdr`, `commit`, `latched` and `released` lines (via
   composition-trace's `LineTrace`) next to the SCENE lines, plus the two
   header comments added by the session script.
2. Alternatively, a small adapter that turns `SCENE n ...: commits C latched L`
   into `CETRACE` events, with its limits stated: it would restate the
   board test's counts, not independent observations.
3. Document in the board-test doc that the two tools are not part of the
   console check, so a session does not run them on the trace-buffer dump and
   read the failure as a board fault.
