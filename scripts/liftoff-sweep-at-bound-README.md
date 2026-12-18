# liftoff-sweep-at-bound.py

Re-buckets committed generated-sweep `result.txt` files at one libliftoff
per-frame bound, so board runs that used different `--timeout-ns` values can be
put next to each other. Python 3 standard library; run with `-I`:

    python3 -I scripts/liftoff-sweep-at-bound.py --bound-ns B [--summary] PATH...

`PATH` is a `result.txt` file or a directory, which is searched recursively for
`result.txt` (one per frame chunk; `scripts/liftoff-board-run.sh` writes one
directory per frame, each with its own `header.txt` and `result.txt`). Each
`PATH` argument is one input set, normally one board's committed raw tree, and
the sets are reported separately and combined.

## Why it exists

The generated-sweep board runs of 2026-12-16/17 used a different libliftoff
per-frame bound each: the `header.txt` of every frame directory carries
`timeout_ns=<N>`. `real`'s `class=` does not read the apply time (read from
source, `src/real.rs` `classify`), so the class counts of the board pages are
not comparable across boards: a board run at 50 ms sets far more frames aside
as `liftoff-timeout` than one run at 1 s. This script re-counts the committed
frames at a bound the caller chooses, without touching any file.

## Rule

For every frame the script prints the class as recorded and an **at-bound**
class:

- a frame whose `liftoff_apply_ns` is at least B, or whose recorded class is
  already `liftoff-timeout`, becomes `liftoff-timeout`;
- every other frame keeps its recorded class (a frame libliftoff skipped or
  never ran has no `liftoff_apply_ns` and always keeps its class).

A frame that hit a recorded bound **below** B cannot be re-bucketed: what
libliftoff would do with more time is not measured. Such frames stay
`liftoff-timeout (below bound, unknown at B)` and are counted apart in their own
column. Frames whose recorded bound is **not recorded** (no `header.txt` beside
the `result.txt`) are counted as such; `timeout_ns=default` is read as the C
driver's own 60 s default. A file whose `done frames=` count does not match its
frame lines is refused, as in `liftoff-real-table.py`.

## The at-bound classes are inferred, not observed

No board was run to produce them. libliftoff with a **shorter** deadline may
return a different partial allocation, not only time out (read from source: the
C driver keeps the best allocation found when its deadline hits), so a frame
counted as `liftoff-timeout` at B says only that its recorded apply time reached
B. A frame that kept its class did so because its recorded apply time is below
B and below its recorded bound. Tag any use `inferred from observed (<board>,
<date>) apply times`, never `observed` for the at-bound figure itself.

## Output

Markdown: per input set the recorded bound(s), the class counts as recorded per
family, the at-bound class counts per family, and the below-bound count; then
the input sets combined and per family across all of them; then, unless
`--summary` is given, one row per frame (file, frame, family, recorded class,
`apply_ns`, at-bound class, and why). Times are printed in ns only, so the
output carries no undated timing. A column appears only when a frame carries
that class.

Exit 0 ok, 2 input error.

## No hardware claim

Portability evidence only: no M1, M2 or M3 claim, no hardware milestone claim,
no timing claim. The script writes nothing and reads only the files it is given.

Test: `bash scripts/liftoff-sweep-at-bound.test.sh` (synthetic fixtures in
`scripts/testdata/liftoff-sweep-at-bound/`: hand-written result lines, no board
identifier, no board data).