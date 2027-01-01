# precomposition-max-covered.py

The reverse of [`precomposition-budget.py`](precomposition-budget-README.md):
instead of asking whether one blend time fits before the next latch, it gives
the **largest number of covered pixels** that still fits, from a blend cost per
covered pixel.

A CPU blend is a timing only: it is not hardware composition and never counts
toward M1, M2 or M3.

```
python3 -I scripts/precomposition-max-covered.py FILE [FILE ...]
python3 -I scripts/precomposition-max-covered.py scripts/precomposition-max-covered-example.json
```

Python standard library only. The time left comes from
`precomposition-budget.py` in the same directory, which the script loads. Exit
0: table printed. 1: bad input; reason on stderr, nothing on stdout. 2: usage or
read error. Test: `sh scripts/precomposition-max-covered.test.sh`.

## Input

A JSON file, `{"scenarios": [ ... ]}`. Each scenario is a scenario of the budget
script (`name`, `producer`, `one_cpu`, `terms`; same
[format and rules](precomposition-budget-README.md#input)) with these changes:

| Key | Value |
|---|---|
| `terms` | the budget script's terms **without `t_blend`**; giving `t_blend` is an error |
| `frame` | `{"width": W, "height": H}` in pixels, for the share |
| `cost` | `{"per_pixel": term, "per_call": term}`; `per_call` is optional |

`per_pixel` and `per_call` are written like a term: `value`, or `min` and `max`,
with `unit` (`ns`, `us`, `ms`), `tag` and, when observed, `date`; or the string
`"not measured"`. `per_pixel` is the time per covered pixel, above 0.
`per_call` is a fixed time for one `ce_blend` call; the script assumes **one
call per frame**. For several calls, give their fixed costs added up.

Leaving `per_call` out means that `per_pixel` already holds the whole call (a
total time divided by the covered pixels). Use `"not measured"` for a fixed cost
that exists but has no figure.

## The figure holds for one coverage pattern only

The cost per covered pixel **differs between coverage patterns** (opaque or
premultiplied, the share of transparent pixels, the shape of the covered runs),
and also with the core, the memory of the buffers, the size and the build. A
printed area holds only for the pattern and conditions that its cost was measured
with. Name them in the scenario's `name`. An area larger than the measured one is
an extrapolation.

## Output

One Markdown table, one row per scenario.

| Column | Meaning |
|---|---|
| time left for the blend (ms) | as in the budget script: the smaller of the conditions that apply |
| cost per covered pixel (ns), fixed cost per call (ms) | the inputs |
| covered pixels, worst and best case | `floor((time left - fixed) / per pixel)`. Worst: shortest time left, highest costs. Best: longest time left, lowest costs |
| share of frame | the count against `W x H`, to 0.1 %, rounded down (an upper bound: up). Above 100 % is possible: the count is not capped at the frame |
| tag (weakest input) | weakest tag of the terms and costs used |
| not measured | the terms and costs left out |

- **Anything not measured** (a term, or a cost) makes the time left and the
  counts an `upper bound`. An upper bound never says that an area fits.
- A time left below the fixed cost gives **0** pixels.
- With `T` or `per_pixel` not measured there is no count: `n/a`.
- With nothing missing, the worst-case count gets the verdict `fits` from the
  budget script (`t_blend = fixed + count x per pixel`), and one pixel more does
  not. A figure is still no better than its weakest tag.

## The example

[`precomposition-max-covered-example.json`](precomposition-max-covered-example.json)
holds only figures already published here. Its `producer` and `one_cpu` are
choices made for the example, not board facts. Both rows are upper bounds.

| Figure | Tag | Source |
|---|---|---|
| Pi 5 `T` 16.667 ms | observed 2026-11-29 | [budget page](../docs/precomposition-latch-budget.md) section 3 |
| Pi 5 8.41 ns per covered pixel, refresh 1.275 ms as `m_pre`, copy 0.393 ms as `m_post` | observed 2026-12-30 | `960x540-opaque-shadow-frame-heapsrc-*` rows of [the bench page](../docs/observed/precompose-bench-rpi5-2026-12-30.md). The refresh and copy were timed for the 960x540 rectangle and are held fixed, although they would grow with the area |
| RT1170 `T` 16.035 to 17.041 ms | inferred | [RK055 page](../docs/rt1170-rk055-frame-period-source.md) section 4 |
| RT1170 33.7 to 182 ns per covered pixel | inferred | `360x640-opaque-blend`, 720x1280 build, in [the expectation page](../docs/rt1170-blend-expectation.md) section 6: the floor and the "question above" figure. **Not a measurement**, and the upper figure is not a proven maximum |
