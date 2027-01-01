# rt1170-blend-bench-report.py

Turns a raw console log of
[`tests/board/rt1170_blend_bench`](../tests/board/rt1170_blend_bench/README.md)
or [`tests/board/rt1170_tcm_bench`](../tests/board/rt1170_tcm_bench/README.md)
into the Markdown tables of a dated board page. It adds the memory, cycle and
sync columns; the acceptance check of a run stays
[`precompose-bench-summary.py`](precompose-bench-summary-README.md) on the
output of `rt1170_blend_bench`'s `host/extract.sh`, which reads both logs.

```
python3 -I scripts/rt1170-blend-bench-report.py [--frame-ms MS]... CONSOLE_LOG
```

Python 3, standard library only. `CONSOLE_LOG` is the console as captured, not
the `extract.sh` output (that has no `CASE-*` or `CLOCK` lines). Test:
`sh scripts/rt1170-blend-bench-report.test.sh` (**synthetic** logs written in
the test, not a board run; the `tcm-bench` ones are filled from the `printk`
formats of its `src/main.c`).

## Input lines

The formats are those of each app's README, "Console output", and `src/main.c`.
CR LF line ends are accepted, and anything before a line's keyword (a Zephyr
log prefix, serial noise) is dropped, as `extract.sh` does. Lines without one
of these keywords are ignored.

| Line | Used for |
|---|---|
| `BENCH-INFO app=<rt1170_blend_bench\|rt1170_tcm_bench> board=<target> ...` | app and board target (other `BENCH-INFO` lines are ignored) |
| `PRECOMPOSE-BENCH v1 date=.. soc=.. output=<WxH> format=.. iterations=<n>` | soc, output, format, iterations (`date=` is not read) |
| `CLOCK m7_root_hz=<n> sys_clock_hw_cycles_per_sec=<n> ...` | the two clock reads |
| `CLOCK ns_from=<source> hz=<n>` | core clock used for ns, and its source |
| `CACHE dcache=<on\|off> icache=<on\|off> ccr=<hex> ...` | cache state |
| `DWT lsr=.. unlocked=.. ctrl=.. count_check_cycles=.. read_overhead_cycles=..` | DWT check |
| `CASE-MEM case=<name> dst=<mem> src=<mem> map=<mem\|none> ...` | memory of each buffer (`rt1170_blend_bench`) |
| `CASE-MEM case=<name> code=<FLASH\|ITCM> stack=<mem> dst=<mem> src=<mem> blend_reads=<mem> map=<mem\|none> ...` | code and stack placement and buffers (`rt1170_tcm_bench`) |
| `CASE-CHECK case=<name> <ok\|fail> ...` | refusal on `fail` |
| `CASE-CYCLES case=<name> covered=<n> min=<c> median=<c> max=<c>` | cycles per covered pixel |
| `BENCH case=<name> dst=<WxH> src=<WxH> covered=<n> path=<blend\|blend+sync> ns_min=.. ns_median=.. ns_max=..` | the timings |
| `BENCH-END cases=<n>`, `BENCH-DONE status=<ok\|fail> errors=<n>` | completeness |
| `BENCH-ERROR ...` | quoted in a refusal |

## Output

Tables in this order. Rows are in the order of the `BENCH` lines.

1. **Run facts** (`fact`, `value`), titled `blend-bench` or `tcm-bench` after
   the app: board target, soc, output and format,
   iterations per case, core clock used for ns with its source, both clock
   reads, cache state, DWT check.
2. **Blend time per case:**

   | Column | Value |
   |---|---|
   | `case` | case name |
   | `overlay` | `dst=` of the `BENCH` line, the clipped overlay rectangle |
   | `code`, `stack` | `tcm-bench` only: memory of `ce_blend`'s code and of the calling thread's stack |
   | `dst mem`, `src mem`, `map mem` | from `CASE-MEM`; `src mem` is where the overlay is stored |
   | `blend_reads` | `tcm-bench` only, after `src mem`: what `ce_blend` reads the overlay from (`DTCM` in the copy cases) |
   | `covered px` | pixels the blend wrote |
   | `path` | `blend` or `blend+sync` |
   | `median ns/frame` | `ns_median`, one blend call |
   | `ns/covered px` | `ns_median / covered`, two decimals |
   | `cycles/covered px` | `CASE-CYCLES` median / `covered`, two decimals |
   | `spread` | `(ns_max - ns_min) / ns_median`, percent |

3. **D-cache sync cost**, one row per pair: `blend case`, `blend+sync case`,
   both medians, `sync cost ns` (blend+sync median minus blend median, negative
   if noise makes it so) and `share of blend` (that difference over the blend
   median). The two medians come from separate calls, and the `blend+sync`
   interval ends with a barrier that `blend` does not have, so the difference
   is the clean plus waiting for the writes (see the app's README). Cases
   without a partner are named below the table; the DTCM cases have none by
   design.
4. **Frame period**, only with `--frame-ms` (repeatable, a positive number of
   ms): per case `yes` if the median is strictly below the period, else `no`.
   Every such answer is **inferred**: blend time only, not a latch verdict.

`date` and the raw log are not in the tables; the page records them.

A `tcm-bench` log is one image, so one value of `code`; run the script once per
log. In its copy cases the time includes the copy and one `ce_blend` call per
band. All its cases are `path=blend`, so there is no sync pair.
[`rt1170-blend-vs-memory.py`](rt1170-blend-vs-memory-README.md), which imports
this script, still refuses a `tcm-bench` log.

## Pairing rule

A `path=blend` case and a `path=blend+sync` case are a pair when their names
give the same key and their `dst`, `src`, `covered` and `CASE-MEM` memories are
equal. The key: split the name at the first `.` (the `.dtcm` / `.ocram`
suffix, which is kept), then remove from the end of the first part one `+sync`
or `-sync`, then one `-blend`. So `64x64-opaque-blend+sync.ocram` (the app and
the harness) and a `full-blend-sync` / `full-blend` pair (the summary README's
example) both match. The `path=` field, not the name, says which side a case
is. A key with more than one case on a side is not paired.

## Exit codes

- 0: tables printed.
- 1: the log is refused; the reason goes to stderr and nothing to stdout:
  - no `BENCH-DONE status=ok` (missing, or `status=fail`);
  - a `CASE-CHECK ... fail`;
  - a `BENCH` line with no `CASE-MEM`, `CASE-CHECK` or `CASE-CYCLES` line, or
    whose `covered` differs from `CASE-CYCLES`;
  - `BENCH-END` missing or its count differs from the `BENCH` lines, or no
    `BENCH` line;
  - a run-fact line missing;
  - two lines that disagree, as after a digit lost on the console: `ns_min`,
    `ns_median` or `ns_max` not what the app computes from the `CASE-CYCLES`
    figure and the `ns_from` clock; that clock not the one on the
    `CLOCK m7_root_hz=` line; `output` or `iterations` of the header not those
    of `BENCH-INFO app=`; `dst` and `src` different;
  - a `CASE-CYCLES` minimum of 0 cycles: the cycle counter had stopped;
  - a malformed line with one of the keywords above, `0 < ns_min <= ns_median
    <= ns_max` violated, or zero `covered`;
  - a repeated line (header, run fact, or the same case twice): more than one
    run in the log. Cut the log to one run.
- 2: usage error, or the log cannot be read.
