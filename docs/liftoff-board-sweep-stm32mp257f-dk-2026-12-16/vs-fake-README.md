# vs-fake joins for the STM32MP257F-DK generated sweep (Part II, modeset+comp run)

The two files in this directory, `vs-fake-full.md` and `vs-fake-structural.md`,
set the board's class for each generated frame next to the class the fake
(host) model predicts for it. They are the output of
`scripts/liftoff-sweep-vs-fake.py` (see
`scripts/liftoff-sweep-vs-fake-README.md`), with `--max-rows 60`, verbatim.
This README only describes them; it did not regenerate them.

Files (the only `vs-fake-*` files in this directory):

| file | fake model setting | producing command |
| --- | --- | --- |
| `vs-fake-full.md` | `full` | `python3 -I scripts/liftoff-sweep-vs-fake.py --model full --max-rows 60 --predicted pred/*.txt --board modeset-comp/*/result.txt` |
| `vs-fake-structural.md` | `structural` | the same with `--model structural` |

Tags: the predicted class is **read from source** in the sense of the script
README (the host model's output, no hardware claim). The board class is
**observed (stm32mp257f-dk, 2026-12-18)**: the `modeset-comp/*/result.txt`
files of this directory, from Part II of
[`../liftoff-board-sweep-stm32mp257f-dk-2026-12-16.md`](../liftoff-board-sweep-stm32mp257f-dk-2026-12-16.md).
**No hardware milestone claim and no M1, M2 or M3 claim is made by these
files.**

## Commands (from the board page, Part II, section 2 and the command list at its end)

```sh
# frames, regenerated on the host (baseline page section 1)
liftoff-crosscheck sweep topologies/stm32mp257f-dk.xcheck \
    --driver <fake driver> --out $TMPDIR/sweep --frame-budget-ms 1000
# fake prediction per generated chunk file (11 chunks, unchanged, no opt-ins)
liftoff-crosscheck run <each generated chunk> --driver <fake driver> > pred/<chunk>.txt
# joins (repository top level)
python3 -I scripts/liftoff-sweep-vs-fake.py --model full --max-rows 60 \
    --predicted pred/*.txt --board modeset-comp/*/result.txt > vs-fake-full.md
python3 -I scripts/liftoff-sweep-vs-fake.py --model structural --max-rows 60 \
    --predicted pred/*.txt --board modeset-comp/*/result.txt > vs-fake-structural.md
```

The redirection to the two file names is the form implied by the page, which
lists the join command with `--model full|structural`; the page does not print
the redirect itself. `<fake driver>` is the driver of
`tools/liftoff-crosscheck/build-liftoff.sh` (libliftoff `c4226a7` on the fake
libdrm). The prediction outputs are scratch and are not committed.

## Which classes

The board class column is the **raw `real` agreement class** (`result.txt`
`class=`, from `real.rs` `classify`: Rust `advise` against libliftoff), as the
header line of both files says. It is **not** the page's timeout-split class:
no frame hit the 50 ms libliftoff timeout (largest `liftoff_apply_ns`
30932700 ns, rand.0018; observed (stm32mp257f-dk, 2026-12-18)), so no frame
would be moved to `liftoff-timeout` and the raw and split counts are equal.

## Headline counts (read from the existing files)

- Each file joins **376 board frames, 376 with a prediction**, the full
  generated set; no frame lacks a prediction (observed (stm32mp257f-dk,
  2026-12-18) for the board side, read from source for the prediction).
- Both files list **277 frames whose coarse group differs**, of which 60 rows
  are printed and 217 are not (`--max-rows 60`) (observed (stm32mp257f-dk,
  2026-12-18)). The page (Part II section 5) splits the 277 as 149 not-compared
  frames, 126 predicted `both-reject` frames the board accepted and 2
  predicted `core-only` frames compared as `same-split`.
- Predicted class counts per family, `full`, as in `vs-fake-full.md`
  (read from source): alpha0 13 accept / 2 reject, fill 3 / 2, fmt 48 accept,
  rand 66 accept / 129 reject / 5 core-only, scale 6 / 6, tie 8 / 4,
  zperm 16 / 68. `vs-fake-structural.md` shows the same except that
  `liftoff-only` rows appear (for example rand both-reject 115 instead of 129,
  scale `liftoff-only` 6) (read from source).
- Board classes, `fmt` family: 14 `same-split`, 30 `not-compared(advise-skipped)`,
  4 `not-compared(liftoff-skipped)` of 48 (observed (stm32mp257f-dk,
  2026-12-18)).

Full per-family tables are in the two files; page-level class totals
(`same-split` 206, `advise-more-planes` 12, `liftoff-more-planes` 9,
`not-compared` 149, `liftoff-timeout` 0) are on the board page, Part II
(observed (stm32mp257f-dk, 2026-12-18)).
