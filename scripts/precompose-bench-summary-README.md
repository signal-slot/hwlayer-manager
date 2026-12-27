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
BENCH case=<name> dst=<WxH> src=<WxH> covered=<pixels> path=<blend|blend+sync|heap|shadow-blend|shadow-copy|shadow|shadow-heapsrc-blend|shadow-heapsrc-copy|shadow-heapsrc|shadow-refresh> ns_min=<n> ns_median=<n> ns_max=<n>
BENCH-END cases=<n>
```

- `date`: UTC ISO 8601, `YYYY-MM-DDTHH:MM:SS[.fff]Z`. The table caption says
  `observed <date>` using exactly this value.
- `WxH`: decimal width and height, both at least 1.
- `iterations`: timed iterations per case, at least 1.
- `case`: `[A-Za-z0-9_.+-]+`, unique in the log.
- `covered`: pixels the blend writes (for `path=shadow-refresh`, the pixels
  copied), at least 1.
- `path`: one of ten values, six of the default run and four opt-in ones.
  - `path=blend`: the blend alone, over the dumb-buffer mapping.
  - `path=blend+sync`: the same blend plus the cache maintenance / DMA-BUF
    sync around it.
  - `path=heap`: the control case. It blends the same `--output`-sized
    rectangles in ordinary heap memory, with no mapped buffer, to separate
    the cost of the arithmetic from the cost of the dumb-buffer mapping.
  - `path=shadow`: blend into a cached heap shadow, then copy. The same
    coverage map and blend, with the mapped overlay dumb buffer as source,
    into a heap buffer of the whole output (allocated and filled from the
    base once per case, outside the timing, and reused by every iteration),
    then a row-by-row copy of the overlay's destination rectangle (`dst`)
    from the shadow into the base dumb buffer, mapped once, with no DMA-BUF
    sync brackets. The time is blend plus copy, measured in each iteration.
  - `path=shadow-blend` and `path=shadow-copy`: the two parts of
    `path=shadow`, timed in the same iterations (three clock reads per
    iteration: before the blend, between blend and copy, after the copy).
    Each of the three lines has its own min/median/max over the
    iterations, so the `shadow` median is not the sum of the other two
    medians. `covered` is the blend's pixel count on all three lines; the
    copy moves the whole `dst` rectangle, which for a partly transparent
    overlay is more than `covered`.

  - `path=shadow-heapsrc` (opt-in, `--paths shadow-heapsrc`): `path=shadow`
    with the overlay source in cacheable heap memory, a `Vec<u32>` copy of
    the overlay filled the same way (allocated and filled outside the
    timing), instead of the mapped overlay dumb buffer. The shadow, the copy
    into the base mapping, the three clock reads per iteration and the check
    after the timing are those of `path=shadow`. `path=shadow-heapsrc-blend`
    and `path=shadow-heapsrc-copy` are its two parts, from the same
    iterations, as `shadow-blend` and `shadow-copy` are of `shadow`.
  - `path=shadow-refresh` (opt-in, `--paths shadow-refresh`): the cost of
    refreshing the shadow from the mapped base. Each iteration copies the
    overlay's destination rectangle (`dst`) row by row from the base dumb
    buffer, mapped once with no DMA-BUF sync brackets (a read from the
    mapping), into a heap shadow of the whole output allocated once outside
    the timing. `covered` is the pixels copied: the whole `dst` rectangle,
    the same for every kind (`premul25` included). After the timing the
    bench checks that the shadow equals the mapping over the rectangle.

  `drm-harness precompose-bench` prints, per case, the lines in the order
  `blend`, `blend+sync`, `heap`, `shadow-blend`, `shadow-copy`, `shadow`;
  `--paths shadow` selects the three shadow lines together. Logs written
  before the shadow paths existed (no shadow lines) are still v1 and still
  accepted. The opt-in paths are never in the default run, so a default run
  prints the same lines, in the same order and number, as before they
  existed. Lines come in the order of `--paths`; with
  `--paths blend,blend+sync,heap,shadow,shadow-heapsrc,shadow-refresh` a case
  prints the six default lines and then `shadow-heapsrc-blend`,
  `shadow-heapsrc-copy`, `shadow-heapsrc`, `shadow-refresh`. The header stays
  `PRECOMPOSE-BENCH v1`: the opt-in paths only add `path=` values.
- `ns_*`: whole nanoseconds per frame, `ns_min <= ns_median <= ns_max`,
  median at least 1.
- `BENCH-END cases` must equal the number of `BENCH` lines (at least 1).

## Example

One case over the three paths. `case` must be unique in a log, so each path
gets its own name. The values are illustrative, not a measurement; the format
is that of `precompose-bench-summary-fixtures/good-heap.log`.

```
PRECOMPOSE-BENCH v1 date=2026-12-24T10:00:00Z soc=synthetic output=1920x1080 format=XR24 iterations=100
BENCH case=full-blend dst=1920x1080 src=1920x1080 covered=2073600 path=blend ns_min=9000000 ns_median=10000000 ns_max=12000000
BENCH case=full-blend-sync dst=1920x1080 src=1920x1080 covered=2073600 path=blend+sync ns_min=9500000 ns_median=10500000 ns_max=12500000
BENCH case=full-heap dst=1920x1080 src=1920x1080 covered=2073600 path=heap ns_min=2000000 ns_median=2073600 ns_max=3000000
BENCH-END cases=3
```

With the shadow path (format of `precompose-bench-summary-fixtures/good-shadow.log`,
also illustrative):

```
BENCH case=256x256-opaque-shadow-blend dst=256x256 src=256x256 covered=65536 path=shadow-blend ns_min=1200000 ns_median=1310720 ns_max=1800000
BENCH case=256x256-opaque-shadow-copy dst=256x256 src=256x256 covered=65536 path=shadow-copy ns_min=2500000 ns_median=2621440 ns_max=3000000
BENCH case=256x256-opaque-shadow dst=256x256 src=256x256 covered=65536 path=shadow ns_min=3800000 ns_median=3932160 ns_max=4700000
```

With the opt-in paths (format of
`precompose-bench-summary-fixtures/good-opt-in.log`, also illustrative):

```
BENCH case=256x256-opaque-shadow-heapsrc-blend dst=256x256 src=256x256 covered=65536 path=shadow-heapsrc-blend ns_min=600000 ns_median=655360 ns_max=900000
BENCH case=256x256-opaque-shadow-heapsrc-copy dst=256x256 src=256x256 covered=65536 path=shadow-heapsrc-copy ns_min=2500000 ns_median=2621440 ns_max=3000000
BENCH case=256x256-opaque-shadow-heapsrc dst=256x256 src=256x256 covered=65536 path=shadow-heapsrc ns_min=3200000 ns_median=3276800 ns_max=4000000
BENCH case=256x256-opaque-shadow-refresh dst=256x256 src=256x256 covered=65536 path=shadow-refresh ns_min=1900000 ns_median=1966080 ns_max=2500000
```

## Output

Per case: ns per frame (median, and min-max) and ns per covered pixel
(`ns_median / covered`, two decimals). Last line: `Verdict: OK, <n> cases ...`.

## Refused (exit 1)

Missing header or `BENCH-END`; second header; `BENCH` before the header or
after the end; duplicate case; zero covered; non-numeric or missing fields;
`ns_min <= ns_median <= ns_max` violated; `cases=` not matching; no cases; a
`path=` other than the ten above.
