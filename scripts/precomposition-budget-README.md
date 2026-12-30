# precomposition-budget.py

Computes the latch budget of a blended frame from its terms, as set out in
[`docs/precomposition-latch-budget.md`](../docs/precomposition-latch-budget.md)
§2. It only does the arithmetic on the figures it is given. A CPU blend is a
timing only: a result is not hardware composition and never counts toward M1,
M2 or M3.

```
python3 -I scripts/precomposition-budget.py FILE [FILE ...]
python3 -I scripts/precomposition-budget.py scripts/precomposition-budget-example.json
```

Python standard library only. Exit 0: table printed. 1: bad input; reason on
stderr, nothing on stdout. 2: usage or read error. Test:
`sh scripts/precomposition-budget.test.sh`.

## The two conditions

For the blend of frame k+1 to latch at the next boundary:

1. **latch**: `t_blend <= T - g - max(d, r) - e - m_pre - m_post - c`
2. **one-CPU**, to keep every refresh on one CPU:
   `p + e + m_pre + t_blend + m_post + c <= T`

| Term | Meaning |
|---|---|
| `T` | frame period of the mode |
| `t_blend` | the blend |
| `g` | latch window before the boundary |
| `d` | from the latch until the engine knows of it |
| `r` | time after the latch at which all buffers are ready |
| `p` | the producer's time to redraw the destination buffer |
| `e` | engine work before the blend |
| `m_pre`, `m_post` | cache or mapping work before and after the blend |
| `c` | from the blend's return until the hardware holds the new state |

## Input

A JSON file, `{"scenarios": [ ... ]}`. An example, with figures already on the
budget page, is
[`precomposition-budget-example.json`](precomposition-budget-example.json).
Its `producer` and `one_cpu` are choices made for the example, not board facts.

Each scenario has:

| Key | Value |
|---|---|
| `name` | one line |
| `producer` | `released`: the producer redraws the buffer that the last latch released, so `r = d + p` and `max(d, r) = d + p`; do not give `r`. `advance`: the buffer is drawn in advance; give `r` |
| `one_cpu` | `true`: one CPU produces and blends at every refresh, so condition 2 applies too. `false`: it does not |
| `terms` | `T`, `t_blend`, `g`, `d`, `e`, `m_pre`, `m_post`, `c`; `p` when `producer` is `released` or `one_cpu` is `true`; `r` when `producer` is `advance` |

A term is the string `"not measured"`, or an object:

```
{"value": 93.7, "unit": "us", "tag": "observed", "date": "2026-12-14"}
{"min": 16.035, "max": 17.041, "unit": "ms", "tag": "inferred"}
```

`unit` is `ns`, `us` or `ms`. `tag` is `observed` (with `date`, YYYY-MM-DD),
`read from source` or `inferred`. Values are not negative; `T` is above 0.
A term that the scenario needs and the file leaves out is an error: it is never
taken as zero. A term that is given but not needed is checked and then ignored.
Unknown and duplicate keys are errors.

A zero is a claim like any other value and needs a tag. For example, a
`blend+sync` figure already holds the sync work, so its `m_pre` and `m_post` can
be 0, `inferred`; a mapping cost outside the figure still belongs in them.

## Output

One Markdown table, one row per scenario, all times in ms (3 to 6 decimals).

| Column | Meaning |
|---|---|
| `T` to `c` | the terms; `lo to hi` for a range, `n/a` for one that the scenario does not use |
| latch condition, one-CPU condition | time left for the blend, margin (left minus `t_blend`) and verdict of that condition |
| time left for the blend | the smaller of the conditions that apply |
| margin, verdict | of the scenario |
| tag (weakest input) | weakest of the tags of the terms used: `observed` (the dates), then `read from source`, then `inferred`. The budget page tags its own remainders `inferred` (arithmetic); quote them so in a page |
| not measured | the terms left out of the arithmetic |

- **A range** gives `worst` (smallest `T`, largest costs) and `best`.
- **A term not measured** makes every time left and margin an `upper bound`
  (rounded up), and the scenario gets no `fits` verdict.
- `does not fit`: even the best case of the known terms exceeds the period.
- `no verdict`: a term is not measured and the known ones do not exceed it.
- `depends on the range`: all terms known; the best case fits, the worst not.
- `fits`: all terms known and the worst case fits (equality fits).
- With `T` not measured there is no time left to print: `n/a`.
