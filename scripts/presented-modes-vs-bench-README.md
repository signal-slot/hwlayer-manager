# presented-modes-vs-bench.py

Sets the blend time inside presented composed frames beside the figures of
`drm-harness precompose-bench`, as a Markdown table. Python 3, standard library
only; it reads logs and imports no other script.

**A CPU blend is not hardware composition and never counts toward M1, M2 or
M3.**

    python3 -I scripts/presented-modes-vs-bench.py [--per-pixel] GROUP...

    GROUP: --group LABEL --presented LOG... --bench LOG... --case CASE
           --path PATH [--add-path PATH]

| Argument | Meaning |
|---|---|
| `--group LABEL` | starts a group, one table row; labels are unique, without `\|` |
| `--presented LOG...` | one set: each log the complete standard output of one `drm-harness ... --precompose --frame-records ... rotate` run |
| `--bench LOG...` | [`PRECOMPOSE-BENCH v1`](precompose-bench-summary-README.md) logs |
| `--case CASE` | the bench case without its path, e.g. `960x540-opaque` |
| `--path PATH` | the bench path, e.g. `direct`: the line `case=CASE-PATH path=PATH` of every bench log |
| `--add-path PATH` | a second path whose time is added, e.g. `map`; the sum is marked inferred |
| `--per-pixel` | for groups whose pixel counts differ, scale the bench figure by presented pixels / bench covered, and mark it |

Example (Raspberry Pi 5, 2026-12-31):

    d=docs/observed/presented-compose-rpi5-2026-12-31
    python3 -I scripts/presented-modes-vs-bench.py \
        --group 'rpi5 performance in place' --presented $d/perf-run?.log \
        --bench $d/bench-perf?.log --case 960x540-opaque --path blend

## Figures

- Presented: per log the median `blend_us` of the composed frames
  (`result=ok`) after submission 1, then the median over the logs.
- Bench: per path the median over the bench logs of `ns_median`, in us; with
  `--add-path` the sum of the two medians.
- Pixels: `pixels=` of the compose records against `covered=` of the bench
  line. A `map*` line counts the pixels of the rectangle, so in a sum `covered`
  is that of the other path.
- Bench dates are in the caption. Presented logs hold no date: a page that
  quotes the table adds it.

Unknown extra `key=value` fields in compose records are accepted. `path=` of a
compose record is not compared with `--path`.

## Refused (exit 1, nothing on stdout)

- Presented log: a malformed `compose` record or one without `result=`; a
  composed frame without numeric `submission`, `pixels` or `blend_us`; a
  submission twice; no composed frame after submission 1; not exactly one
  `rotate_result` record (a cut or joined log).
- Group: `mode=` differs between compose records, or only some have it;
  `pixels=` differs between frames.
- Bench log: malformed by the v1 format (the list of `path=` values is not
  checked); logs of a group that differ in `soc`, `output`, `format` or
  `gap_us`; the case and path missing; `covered` differing.
- Pixel counts differ without `--per-pixel`, or with it and a `map*` path,
  whose time is not per pixel.

Exit 0: table printed. Exit 2: usage or read error.

## Test

    sh scripts/presented-modes-vs-bench.test.sh

The logs it writes are **synthetic**, not board results.
