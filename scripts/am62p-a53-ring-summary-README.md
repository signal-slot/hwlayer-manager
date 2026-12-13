# am62p-a53-ring-summary.py

Summarises a run of the M3-03 A53-producer ring probe
(`docs/m3-03-a53-producer-design.md` §8, §10 step 3) as a Markdown table.

```
am62p-a53-ring-summary.py RUNLOG PRODLOG
```

- `RUNLOG`: the log of `am62p-r5f-run.sh` (lines `trace: ...`; the prefix is
  optional) or the output of `am62p-trace-extract.py`. Which lines are read:
  - `RESULT` (the scene part): only the text after the last `BEGIN
    hwlayer-manager board test` line, when there is one, so earlier boots do
    not mix in.
  - `SHARED`, `LAT`, `PIXELS` (the ring phase): the ring variant prints them
    *before* the `BEGIN` line (banner `m3-03 link probe, ring variant`, `RING
    cal:`, `SHARED`, `RING waiting for HELLO`, `RING HELLO`, `LAT`, `PIXELS`,
    `RING done`, then `BEGIN` and the scenes). They are read from the last
    ring banner (or last `RING cal:` line, whichever is later) to the end of
    the log, so a repeated ring phase counts only for the last boot. Without
    such a line the scene-part rule above applies (older logs).
- `PRODLOG`: the stdout of the A53 producer.

Exit status: 0 when a `SHARED` line, `LAT` samples for all four direction/mode
pairs, at least one `PIXELS` line (all `ok`), a `RESULT` line and a `PROD
summary` line are present and the producer status is `ok`; 1 otherwise (the
table says what is missing). 2 usage or unreadable input. The `RESULT` line is
required and printed; its PASS or FAIL does not change the exit status.

## Line formats

Every line starts at the beginning of the (prefix-stripped) line, fields are
separated by one space, `KEY=VALUE` fields appear in exactly this order, and
numbers are unsigned. Lines that do not match exactly are ignored, so a corrupt
line is counted as missing, never guessed.

### R5F console (in the trace buffer)

```
SHARED off=0x<hex> size=<dec> attr=<token>
```
Offset of `.m3_shared` inside the carve-out (not a bus address), size in bytes,
and the MPU attribute read back from the R5F's MPU registers (`attr` has no
spaces, e.g. `noncacheable`). Printed once; the first one counts.

```
LAT dir=<a2r|r2a> mode=<busy|vsync> basis=<rt|ow> i=<dec> cyc=<dec> us=<dec>[.<dec>]
```
One sample. `dir=a2r`: an A53 ring write as the R5F reads it; `r2a`: an R5F event
as the A53 sees it. `mode=busy`: the R5F polls continuously; `vsync`: the ring
is drained once per vsync. `basis=rt` the sample is a round trip measured on the
R5F clock; `basis=ow` the R5F computed a one-way time itself. `i` is the sample
index, `cyc` R5F PMU cycles, `us` the same time in microseconds. A group is the
set of samples with the same `dir`, `mode` and `basis`.

```
PIXELS app=<dec> a53=0x<8 lower-case hex> r5f=0x<8 lower-case hex> <ok|FAIL>
```
Application buffer index, checksum the A53 stated, checksum the R5F computed
over the same bytes, and `ok` only if they are equal.

```
RESULT <PASS|FAIL> <free text>
```
The usual M3-03 result line.

### A53 producer (stdout)

```
PROD <host-us> <op> <buf> <seq> [sum=0x<8 lower-case hex>]
```
One line per command sent or event received. `host-us` is the A53's clock in
microseconds, `op` matches `[A-Za-z0-9_-]+`; events are `evt` (or `event`), every
other op counts as a command. `buf` and `seq` are decimal. For op `pixsum` the
`sum=` field gives the A53's checksum of buffer `buf`; the summary compares it
with the `a53=` field of `PIXELS app=<buf>`.

```
PROD summary sent=<dec> recv=<dec> beat=<dec> status=<ok|FAIL>
```
Printed last; `beat` is the final `a53_beat`.

## Latency caveat

The A53 and the R5F clocks are unrelated. The only time base is the R5F PMU, so
every latency is either a round trip seen from the R5F (`rt`; one-way is
inferred as half, assuming symmetry, which is not shown) or a value the R5F
derived itself (`ow`, inferred). The two logs are matched by `seq` and order,
never by time. Cycle counts are observed only if the run is dated in the report.

Nothing here measures a display register: the probe is not a display result and
not an M3 pass.

Test: `sh scripts/am62p-a53-ring-summary.test.sh` (synthetic fixtures).
