# liftoff-sweep-vs-fake.py

Sets the board's result for each generated sweep frame next to the class the
fake (host) model predicts for it. Python 3 standard library; run with `-I`:

    python3 -I scripts/liftoff-sweep-vs-fake.py [--model full|structural] \
        [--max-rows N] --predicted FILE... --board FILE...

## Exact inputs

- `--predicted`: the stdout of `liftoff-crosscheck run <chunk.xcheck> --driver
  <driver>`, one file per generated chunk file (`sweep` writes them to
  `DIR/<topology>/<topology>.<origin>.<family>.<chunk>.xcheck`). The tool reads
  the lines `[..] model=M frame=NAME class=C ...` (section `== all frames ==`).
  Read from source: the printed `sweep` report carries only class counts per
  family and the first findings per class, not the class of every frame; its
  `findings.txt` lists non-agreement frames only (same line format, accepted
  here, but agreeing frames then show as `no-prediction`). `run` lists every
  frame for both model settings (`src/main.rs`, `run`; `src/compare.rs`,
  `FrameReport::line`). `--model` picks the setting (default `full`). The Rust
  tool is not changed.
- `--board`: result files of `liftoff-crosscheck real` (`frame IDX NAME ...
  advise= engine= liftoff= class=`; a file without `done frames=` is refused).

Frames are joined by name (`<family>.<index>`, unique per topology; use one
topology per call). Family is the name up to the first dot. A board frame
without a prediction is `no-prediction`.

## Output

Markdown: per family a matrix (rows predicted class, columns board class),
then the frames whose coarse group differs (at most `--max-rows`, default 50),
with the board's advise, engine and libliftoff verdicts. The two class sets
differ (`both-accept` against `same-split` and so on), so groups compare:
accept (`both-accept`, `same-split`, `*-more-planes`), reject (`both-reject`),
split (`core-only`, `liftoff-only`, `verdict-disagree`), other. The predicted
class compares the Rust core with libliftoff on the model; the board class
compares Rust `advise` with libliftoff on the device, so they are the same
question asked of two different oracles, not identical definitions.

Exit 0 ok, 2 input error.

## No hardware claim

The output contains no hardware claim and no milestone claim. It repeats what
the given files say; a board figure is only as dated and tagged as its source
page. Tag any use of it `observed (board, date)` or `read from source`.

Test: `bash scripts/liftoff-sweep-vs-fake.test.sh` (synthetic data in
`scripts/testdata/liftoff-sweep-vs-fake/`, not board data).
