# rt1170-frame-bench-report.py

Turns raw console logs of
[`tests/board/rt1170_frame_bench`](../tests/board/rt1170_frame_bench/README.md)
into the Markdown tables of a dated board page. It gives no verdict on whether
a frame fits before the latch.

```
python3 -I scripts/rt1170-frame-bench-report.py --date YYYY-MM-DD CONSOLE_LOG...
```

Python 3, standard library only. `--date` is the date of the run, for the
captions; the logs carry none. Test:
`sh scripts/rt1170-frame-bench-report.test.sh` (**synthetic** logs written in
the test, not a board run).

## Input lines

The formats are those of the app's README and `src/main.c`. CR, LF and CR LF
line ends are accepted. NUL bytes and ANSI colour sequences are removed, bytes
that are not UTF-8 are replaced, and anything before a line's keyword (a Zephyr
log prefix, serial noise) is dropped. Lines without one of these keywords are
ignored.

| Line | Used for |
|---|---|
| `FRAME-BENCH v1 soc=.. output=.. iterations=<n>` | iterations |
| `FRAME-INFO app=rt1170_frame_bench board=<target> ...` | board target |
| `CLOCK ns_from=<source> hz=<n>` | core clock used for ns |
| `FRAME-CHECK case=<name> <ok\|fail> ...` | refusal on `fail` |
| `FRAME-CASE case=<name> cycles_min=.. .. ns_max=..` | the whole frame |
| `FRAME-SPAN case=<name> span=<name> cycles_min=.. .. ns_max=..` | a span of that case |
| `FRAME-ERROR ...` | refusal, quoted in the reason |
| `FRAME-DONE status=<ok\|fail> cases=<n> errors=<n>` | completeness |

Other lines, `FRAME-SCENE` among them, are not read. The number of cases is not
built into the script, but the case names and the spans of each are: no line of
the log says how many `FRAME-SPAN` lines a case has. The table
(`SPANS_OF_CASE`) repeats `cases[]`, `span_name[]` and `span_used()` of the
app's `src/main.c`, and the test fails when the two differ.

| Case | Spans |
|---|---|
| with an overlay | `draw`, `before_blend`, `blend`, `clean`, `after_blend`, `rest` |
| `no-overlay` | `draw`, `engine`, `rest` |
| `...+draw_clean` | the same as without it, and `draw_clean` |

## Output

Rows are in the order of the log. File names are shown without their directory.

1. **Run facts**, one row per log: board, iterations, core clock used for ns
   with its source, cases.
2. **Time per case**, one table per log: `case`, `span`, `min ns`, `median ns`,
   `max ns`, `share`.
   - The row with span `-` is the whole frame: minimum, median and maximum.
   - A span row has its median and `share`: that median in percent of the
     case's median frame in the same log. Its minimum and maximum are not shown.
   - Medians of the spans need not add up to the median frame, so the shares
     need not add up to 100 %. A line under each table says so.
3. **Spread of the medians**, only with several logs: per case and span, the
   number of logs that have it, the lowest and highest median ns, their
   difference, and that difference in percent of the lowest. Logs of different
   boards or iteration counts are not refused; the run facts show them.

## Exit codes

- 0: tables printed.
- 1: a log is refused; the reason goes to stderr and nothing to stdout:
  - no `FRAME-DONE` line, or not `status=ok`;
  - `cases=` differs from the number of `FRAME-CASE` lines, or there is none;
  - a `FRAME-ERROR` line, or a `FRAME-CHECK ... fail`;
  - a minimum of 0 cycles or ns, of a frame or a span;
  - no `FRAME-BENCH v1` header line, or no `CLOCK ns_from=` line;
  - ns that the app would not compute from those cycles at that clock, or
    `iterations` that differ between `FRAME-INFO app=` and `FRAME-BENCH`;
  - a case without its `FRAME-CHECK` line, or a span without its case;
  - a case that lacks the `FRAME-SPAN` line of one of its spans (the reason
    names the case and the spans), or a case name the app does not have;
  - a malformed line that is read, or minimum, median and maximum out of order;
  - a repeated line, a doubled `FRAME-SPAN` among them (the reason names the
    case and the span): more than one run in the log, or a line that the
    console or the capture doubled. Cut the log to one run, or rerun.
- 2: usage error, or a log cannot be read.
