# precompose-bench-summary.py

Summarises the output of `drm-harness precompose-bench` (the CPU blend timing
of `docs/precomposition-design.md` §9) as a Markdown table plus a verdict line.

```
python3 -I scripts/precompose-bench-summary.py BENCHLOG
```

Exit 0: the input is well formed, table printed. 1: malformed input, reason on
stderr, nothing on stdout. 2: usage or read error. Test:
`sh scripts/precompose-bench-summary.test.sh` (synthetic fixtures in
`precompose-bench-summary-fixtures/`, not a board run).

## Line format v1

One header, one `BENCH` line per case, one end line. Fields are separated by a
single space, values contain no spaces. Blank lines are ignored; any other line
is refused.

```
PRECOMPOSE-BENCH v1 date=<UTC ISO> soc=<str> output=<WxH> format=<fourcc> iterations=<n>
BENCH case=<name> dst=<WxH> src=<WxH> covered=<pixels> path=<blend|blend+sync|heap> ns_min=<n> ns_median=<n> ns_max=<n>
BENCH-END cases=<n>
```

- `date`: UTC ISO 8601, `YYYY-MM-DDTHH:MM:SS[.fff]Z`. The table caption says
  `observed <date>` using exactly this value.
- `WxH`: decimal width and height, both at least 1.
- `iterations`: timed iterations per case, at least 1.
- `case`: `[A-Za-z0-9_.+-]+`, unique in the log.
- `covered`: pixels the blend writes, at least 1.
- `path`: `blend` is the blend alone; `blend+sync` includes the cache
  maintenance / DMA-BUF sync around it; `heap` is the blend over heap
  memory, the control case with no mapped buffer.
- `ns_*`: whole nanoseconds per frame, `ns_min <= ns_median <= ns_max`,
  median at least 1.
- `BENCH-END cases` must equal the number of `BENCH` lines (at least 1).

## Output

Per case: ns per frame (median, and min-max) and ns per covered pixel
(`ns_median / covered`, two decimals). Last line: `Verdict: OK, <n> cases ...`.

## Refused (exit 1)

Missing header or `BENCH-END`; second header; `BENCH` before the header or
after the end; duplicate case; zero covered; non-numeric or missing fields;
`ns_min <= ns_median <= ns_max` violated; `cases=` not matching; no cases.
