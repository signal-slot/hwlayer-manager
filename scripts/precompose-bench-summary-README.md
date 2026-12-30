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
PRECOMPOSE-BENCH v1 date=<UTC ISO> soc=<str> output=<WxH> format=<fourcc> iterations=<n>[ gap_us=<n>]
BENCH case=<name> dst=<WxH> src=<WxH> covered=<pixels> path=<blend|blend+sync|heap|shadow-blend|shadow-copy|shadow|shadow-heapsrc-blend|shadow-heapsrc-copy|shadow-heapsrc|shadow-refresh|shadow-frame-refresh|shadow-frame-blend|shadow-frame-copy|shadow-frame|shadow-frame-heapsrc-refresh|shadow-frame-heapsrc-blend|shadow-frame-heapsrc-copy|shadow-frame-heapsrc|shadow-frame-copysrc-refresh|shadow-frame-copysrc-source|shadow-frame-copysrc-blend|shadow-frame-copysrc-copy|shadow-frame-copysrc|map-unmap|map-touch|map|direct|direct-heapsrc> ns_min=<n> ns_median=<n> ns_max=<n>
BENCH-END cases=<n>
```

- `date`: UTC ISO 8601, `YYYY-MM-DDTHH:MM:SS[.fff]Z`. The table caption says
  `observed <date>` using exactly this value.
- `WxH`: decimal width and height, both at least 1.
- `iterations`: timed iterations per case, at least 1.
- `gap_us` (optional, last): the log is a paced run (`--gap-us N`): the bench
  slept that many microseconds, at least 1, before each timed iteration, outside
  the timing. Without the field the iterations ran back to back; the bench never
  prints `gap_us=0` and it is refused. The version stays v1: only a paced log has
  the field, and a parser of the format without it refuses such a log instead of
  taking it for a back-to-back run. The sleep ends right before the first clock
  read of the iteration; `tools/drm-harness/README.md` says where the untimed
  work is.
- `case`: `[A-Za-z0-9_.+-]+`, unique in the log.
- `covered`: pixels the blend writes (for `path=shadow-refresh`, the pixels
  copied; for the three `map` lines, the pixels of the `dst` rectangle), at
  least 1.
- `path`: one of twenty-eight values, six of the default run and twenty-two opt-in
  ones.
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
  - `path=shadow-frame` (opt-in, `--paths shadow-frame`): one whole
    pre-composed frame per iteration. The overlay's destination rectangle
    (`dst`) is read from a mapped, unblended base into a heap shadow of the
    whole output (refresh); the coverage map and the blend of the mapped
    overlay go into the shadow; the rectangle is copied from the shadow into
    the base dumb buffer. No DMA-BUF sync brackets, as on the other shadow
    paths. `path=shadow-frame-refresh`, `path=shadow-frame-blend` and
    `path=shadow-frame-copy` are its three parts, from the same iterations
    (four clock reads per iteration). Each of the four lines has its own
    min/median/max, so the `shadow-frame` median is not the sum of the three
    part medians. `covered` is the blend's pixel count on all four lines; the
    refresh and the copy move the whole `dst` rectangle, which for a partly
    transparent overlay is more than `covered`.
  - `path=shadow-frame-heapsrc` (opt-in, `--paths shadow-frame-heapsrc`): the
    same with the overlay read from a heap copy, filled the same way outside
    the timing. Its parts are `path=shadow-frame-heapsrc-refresh`,
    `path=shadow-frame-heapsrc-blend` and `path=shadow-frame-heapsrc-copy`.
  - `path=shadow-frame-copysrc` (opt-in, `--paths shadow-frame-copysrc`):
    `path=shadow-frame` with the overlay first copied out of its mapping, the
    source option S3 of `docs/drm-blender-shadow-options.md` §7. Its four
    parts, from the same iterations (five clock reads per iteration), are in
    this order: `path=shadow-frame-copysrc-refresh`;
    `path=shadow-frame-copysrc-source`, the overlay copied row by row from the
    mapped overlay dumb buffer into a heap buffer;
    `path=shadow-frame-copysrc-blend`, from that heap buffer into the shadow;
    `path=shadow-frame-copysrc-copy`, from the shadow into the base dumb
    buffer. The total is timed from the first clock read to the last in each
    iteration, so its median is not the sum of the part medians. `covered` is
    the blend's pixel count on all five lines; the overlay copy moves the whole
    overlay. The heap buffer is allocated once per case, outside the timing,
    and filled with a value that no overlay holds; after the timing the case
    also fails unless it equals the mapped overlay.

  - `path=map` (opt-in, `--paths map`): what `DrmBlender` adds to every blend
    of one operation by mapping its dumb buffers again; the other paths map
    once, outside the timing. Each iteration maps the base, then the overlay
    (one `MAP_DUMB` ioctl and one `mmap` each), touches both mappings, then
    unmaps the overlay, then the base. Three lines from the same iterations
    (four clock reads per iteration):
    - `path=map-unmap`: the two maps plus the two unmaps, without the touch;
    - `path=map-touch`: the touch alone, that is one word read in each page
      the overlay's pixels lie on and one word written in each page its
      rectangle in the base lies on: the page faults plus these accesses;
    - `path=map`: all of it.

    The unmap follows the touch, so it includes tearing down the touched
    pages. Nothing is blended. `covered` is the pixels of the `dst` rectangle,
    the same for every kind, so `ns/covered px` is only the time divided by
    the overlay's size.
  - `path=direct` (opt-in, `--paths direct`): a direct copy for opaque
    overlays. Each iteration writes `source | 0xFF000000` row by row over the
    `dst` rectangle of the base dumb buffer, from the mapped overlay, and
    never loads the destination. Both buffers are mapped once, with no
    DMA-BUF sync brackets. After the timing the case fails unless the
    rectangle equals the normal opaque blend, computed apart in heap memory.
  - `path=direct-heapsrc` (opt-in, `--paths direct-heapsrc`): the same with
    the overlay read from a heap copy, filled outside the timing.

  The two direct paths have lines for the `opaque` kind only; the premultiplied
  kinds need the destination and print no line, so a log has fewer `direct`
  lines than lines of another path. `BENCH-END cases` counts the lines printed.
  The parts of `map` cannot be selected alone.

  The refresh of the one-frame paths never reads an earlier result. The base
  dumb buffer is written by the other paths of the same run, so a run that
  selects a one-frame path (and only such a run) allocates one more dumb
  buffer at the output size, fills it with the base colour, maps it once and
  then only reads it: it is the refresh source, and the base dumb buffer is the
  target of the copy. This is like a double-buffered client whose producer's
  frame stays intact; no restore step sits between the timed iterations. Before
  the timing the shadow and the target's rectangle are filled with a value that
  is neither the base colour nor a blend result. After it the case fails unless
  the target's rectangle equals exactly one blend of the overlay over the base
  colour, computed apart in heap memory, and the refresh source still holds the
  base colour there. The parts of a one-frame path cannot be selected alone.

  `drm-harness precompose-bench` prints, per case, the lines in the order
  `blend`, `blend+sync`, `heap`, `shadow-blend`, `shadow-copy`, `shadow`;
  `--paths shadow` selects the three shadow lines together. Logs written
  before the shadow paths existed (no shadow lines) are still v1 and still
  accepted. The opt-in paths are never in the default run, so a default run
  prints the same lines, in the same order and number, as before they
  existed. Lines come in the order of `--paths`; with
  `--paths blend,blend+sync,heap,shadow,shadow-heapsrc,shadow-refresh` a case
  prints the six default lines and then `shadow-heapsrc-blend`,
  `shadow-heapsrc-copy`, `shadow-heapsrc`, `shadow-refresh`; with
  `,shadow-frame,shadow-frame-heapsrc` added, then the four lines of each:
  refresh, blend, copy, total; with `,shadow-frame-copysrc` added, then its
  five: refresh, source, blend, copy, total; with `,map,direct,direct-heapsrc` added, then
  `map-unmap`, `map-touch`, `map` and, for `opaque`, `direct` and
  `direct-heapsrc`. The header stays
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

With the opt-in one-frame paths (format of
`precompose-bench-summary-fixtures/good-frame.log`, also illustrative):

```
BENCH case=256x256-premul25-shadow-frame-refresh dst=256x256 src=256x256 covered=16384 path=shadow-frame-refresh ns_min=1900000 ns_median=1966080 ns_max=2500000
BENCH case=256x256-premul25-shadow-frame-blend dst=256x256 src=256x256 covered=16384 path=shadow-frame-blend ns_min=300000 ns_median=327680 ns_max=500000
BENCH case=256x256-premul25-shadow-frame-copy dst=256x256 src=256x256 covered=16384 path=shadow-frame-copy ns_min=2500000 ns_median=2621440 ns_max=3000000
BENCH case=256x256-premul25-shadow-frame dst=256x256 src=256x256 covered=16384 path=shadow-frame ns_min=4800000 ns_median=4915200 ns_max=5900000
BENCH case=256x256-premul25-shadow-frame-heapsrc-refresh dst=256x256 src=256x256 covered=16384 path=shadow-frame-heapsrc-refresh ns_min=1900000 ns_median=1966080 ns_max=2500000
BENCH case=256x256-premul25-shadow-frame-heapsrc-blend dst=256x256 src=256x256 covered=16384 path=shadow-frame-heapsrc-blend ns_min=150000 ns_median=163840 ns_max=300000
BENCH case=256x256-premul25-shadow-frame-heapsrc-copy dst=256x256 src=256x256 covered=16384 path=shadow-frame-heapsrc-copy ns_min=2500000 ns_median=2621440 ns_max=3000000
BENCH case=256x256-premul25-shadow-frame-heapsrc dst=256x256 src=256x256 covered=16384 path=shadow-frame-heapsrc ns_min=4600000 ns_median=4751360 ns_max=5700000
```

With the opt-in `shadow-frame-copysrc` (format of
`precompose-bench-summary-fixtures/good-copysrc.log`, also illustrative):

```
BENCH case=256x256-premul25-shadow-frame-copysrc-refresh dst=256x256 src=256x256 covered=16384 path=shadow-frame-copysrc-refresh ns_min=1900000 ns_median=1966080 ns_max=2500000
BENCH case=256x256-premul25-shadow-frame-copysrc-source dst=256x256 src=256x256 covered=16384 path=shadow-frame-copysrc-source ns_min=1800000 ns_median=1802240 ns_max=2400000
BENCH case=256x256-premul25-shadow-frame-copysrc-blend dst=256x256 src=256x256 covered=16384 path=shadow-frame-copysrc-blend ns_min=150000 ns_median=163840 ns_max=300000
BENCH case=256x256-premul25-shadow-frame-copysrc-copy dst=256x256 src=256x256 covered=16384 path=shadow-frame-copysrc-copy ns_min=2500000 ns_median=2621440 ns_max=3000000
BENCH case=256x256-premul25-shadow-frame-copysrc dst=256x256 src=256x256 covered=16384 path=shadow-frame-copysrc ns_min=6400000 ns_median=6553600 ns_max=8100000
```

With the opt-in mapping and direct paths (format of
`precompose-bench-summary-fixtures/good-map-direct.log`, also illustrative):

```
BENCH case=256x256-opaque-map-unmap dst=256x256 src=256x256 covered=65536 path=map-unmap ns_min=30000 ns_median=32768 ns_max=90000
BENCH case=256x256-opaque-map-touch dst=256x256 src=256x256 covered=65536 path=map-touch ns_min=60000 ns_median=65536 ns_max=120000
BENCH case=256x256-opaque-map dst=256x256 src=256x256 covered=65536 path=map ns_min=90000 ns_median=98304 ns_max=200000
BENCH case=256x256-opaque-direct dst=256x256 src=256x256 covered=65536 path=direct ns_min=1200000 ns_median=1310720 ns_max=1800000
BENCH case=256x256-opaque-direct-heapsrc dst=256x256 src=256x256 covered=65536 path=direct-heapsrc ns_min=300000 ns_median=327680 ns_max=500000
```

## Output

Per case: ns per frame (median, and min-max) and ns per covered pixel
(`ns_median / covered`, two decimals). The caption of a paced log ends with
`, paced: gap_us=<n> (idle sleep before each iteration).`; that of a
back-to-back log names no gap. Last line: `Verdict: OK, <n> cases ...`.

## Refused (exit 1)

Missing header or `BENCH-END`; malformed header (`gap_us=0` included); second header; `BENCH` before the header or
after the end; duplicate case; zero covered; non-numeric or missing fields;
`ns_min <= ns_median <= ns_max` violated; `cases=` not matching; no cases; a
`path=` other than the twenty-eight above.
