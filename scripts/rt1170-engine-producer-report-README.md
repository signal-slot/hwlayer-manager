# rt1170-engine-producer-report.py

Turns raw console logs of
[`tests/board/rt1170_engine_bench`](../tests/board/rt1170_engine_bench/README.md)
or
[`tests/board/rt1170_producer_bench`](../tests/board/rt1170_producer_bench/README.md)
into the Markdown tables of a dated board page. It gives no verdict on whether
a frame fits before the latch.

```
python3 -I scripts/rt1170-engine-producer-report.py --date YYYY-MM-DD CONSOLE_LOG...
```

Python 3, standard library only. All logs of one call are of one app, which is
recognised from the `ENGINE-BENCH v1` or `PRODUCER-BENCH v1` header line.
`--date` is the date of the run, for the captions; the logs carry none. Test:
`sh scripts/rt1170-engine-producer-report.test.sh` (**synthetic** logs written
in the test, not a board run).

## Input lines

The formats are those of the apps' READMEs and `src/main.c`. CR, LF and CR LF
line ends are accepted. NUL bytes and ANSI colour sequences are removed, bytes
that are not UTF-8 are replaced, and anything before a line's keyword (a Zephyr
log prefix, serial noise) is dropped. Lines without one of these keywords are
ignored.

| Line | Used for |
|---|---|
| `ENGINE-BENCH v1 soc=.. output=.. overlay=.. iterations=<n>` | app, iterations |
| `ENGINE-INFO app=rt1170_engine_bench board=<target> ...` | board target |
| `ENGINE-CASE case=<name> cycles_min=.. .. ns_max=..` | a row |
| `ENGINE-SPAN case=<name> span=<name> cycles_min=.. .. ns_max=..` | a row below its case |
| `ENGINE-INFO at=end .. main_stack_size=<n> main_stack_unused=<n>` | stack table |
| `PRODUCER-BENCH v1 board=<target> iterations=<n>` | app, board, iterations |
| `PRODUCER-CASE case=<name> op=.. path=.. size=.. bytes=.. dst=.. src=..` | what a row is |
| `PRODUCER-CHECK case=<name> <ok\|fail> ...` | refusal on `fail` |
| `PRODUCER-RESULT case=<name> .. ns_per_px_median=<n.nnn>` | the timings of a row |
| `CLOCK ns_from=<source> hz=<n>` | core clock used for ns |
| `ENGINE-DONE` / `PRODUCER-DONE status=<ok\|fail> cases=<n> errors=<n>` | completeness |
| `ENGINE-ERROR` / `PRODUCER-ERROR ...` | refusal, quoted in the reason |

Other lines, `ENGINE-SCENE` among them, are not read. No case name, span name
or number of cases is built into the script.

## Output

Rows are in the order of the log. File names are shown without their directory.

1. **Run facts**, one row per log: board, iterations, core clock used for ns
   with its source, cases.
2. **Main stack** (engine), one row per log: size and unused, in bytes.
3. **Time per case**, one table per log.
   - Engine: `case`, `span` (`-` for the whole call), minimum, median and
     maximum in ns, then in cycles.
   - Producer: `case`, `op`, `path`, `size`, `dst mem`, `src mem`, minimum,
     median and maximum ns, and `ns/px`: the app's `ns_per_px_median`.
4. **Spread of the medians**, only with several logs: per case (and span), the
   number of logs that have it, the lowest and highest median ns, their
   difference, and that difference in percent of the lowest. Logs of different
   boards or iteration counts are not refused; the run facts show them.

## Exit codes

- 0: tables printed.
- 1: a log is refused; the reason goes to stderr and nothing to stdout:
  - no DONE line, or not `status=ok`;
  - DONE `cases=` differs from the number of `ENGINE-CASE` or
    `PRODUCER-RESULT` lines, or there is none;
  - an `ERROR` line, or a `PRODUCER-CHECK ... fail`;
  - a minimum of 0 cycles, of a case or a span;
  - no header line, or no `ENGINE-INFO at=end` line (engine);
  - a span without its case; a producer case missing its `PRODUCER-CASE`,
    `PRODUCER-CHECK` or `PRODUCER-RESULT` line;
  - a malformed line that is read, or minimum, median and maximum out of order;
  - no `CLOCK ns_from=` line;
  - two figures that disagree, as after a digit lost on the console: ns that
    the app would not compute from those cycles at that clock; engine:
    `iterations` of the header and of `ENGINE-INFO app=`; producer: a case
    name that does not match `op`, `size`, `dst` and `path`, or an
    `ns_per_px_median` that does not follow from `ns_median` and `size`;
  - a `composed-present` or `composed-present-cold` case that lacks one of its
    four `ENGINE-SPAN` lines;
  - a repeated line: more than one run in the log. Cut the log to one run;
  - lines of both apps in one log, or logs of different apps in one call.
- 2: usage error, or a log cannot be read.
