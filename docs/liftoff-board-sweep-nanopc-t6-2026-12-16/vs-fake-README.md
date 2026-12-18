# vs-fake joins for the NanoPC-T6 generated sweep (host, 2026-12-18)

The four `vs-fake-{plain,comp}-{full,structural}.md` files in this directory set
the board's class for each generated frame next to the class the fake (host)
model predicts for it. They are the output of
`scripts/liftoff-sweep-vs-fake.py` (see
`scripts/liftoff-sweep-vs-fake-README.md`), with `--max-rows 40` as on the
other board pages, verbatim.

- `vs-fake-plain-full.md`, `vs-fake-plain-structural.md`: board class from
  `run-a/*/result.txt` (plain frames), prediction from `run` on the 14 plain
  chunk files.
- `vs-fake-comp-full.md`, `vs-fake-comp-structural.md`: board class from
  `run-b/*/result.txt` (AFBC composition-layer frames), prediction from `run`
  on the 14 comp variant chunk files.

Tags: the predicted class is **read from source** in the sense of the script
README — the host model's output, no hardware claim; the board class is
**observed (nanopc-t6, 2026-12-16/17)**: the raw files here, from the session
of 2026-12-17 recorded in
[`../liftoff-board-sweep-nanopc-t6-2026-12-16.md`](../liftoff-board-sweep-nanopc-t6-2026-12-16.md).
**No hardware claim and no M1, M2 or M3 claim is made by these files.**

## How the files were made (observed host, 2026-12-18)

Repository commit `e776b6939c90965f2287a3c2d646a888f4eec402` (the workspace
tip of this task). Host x86-64, no device.

```sh
# 1. libliftoff c4226a7, the fake libdrm and the C fake driver
bash tools/liftoff-crosscheck/build-liftoff.sh
#    -> driver at $TMPDIR/liftoff-crosscheck-build/liftoff-xcheck-driver

# 2. regenerate the sweep frames (the command of the baseline page section 1)
cd tools/liftoff-crosscheck
cargo run --release -- sweep topologies/rk3588-nanopc-t6.xcheck \
    --driver <fake driver> --out "$TMPDIR/gen/rk3588-nanopc-t6" \
    --frame-budget-ms 1000
#    -> $TMPDIR/gen/rk3588-nanopc-t6/rk3588-nanopc-t6/*.xcheck (14 chunk files)

# 3. sha256 check before using anything
#    all 14 hashes equal sha256-plain.txt and section 4 of
#    docs/liftoff-sweep-baseline-rk-stm-2026-12-16.md (observed host, 2026-12-18)

# 4. the comp copies, the same command as the board run (session.sh)
for f in "$TMPDIR/gen/rk3588-nanopc-t6/rk3588-nanopc-t6"/*.xcheck; do
    scripts/liftoff-frame-variant.sh --comp \
        --comp-modifier 0x0800000000000001 "$f" \
        "$TMPDIR/gen/rk3588-nanopc-t6/comp/$(basename "$f" .xcheck).comp-afbc01.xcheck"
done
#    all 14 hashes equal sha256-comp.txt (observed host, 2026-12-18)

# 5. the fake prediction per chunk (both model settings are in one run output)
BIN=target/release/liftoff-crosscheck   # cargo build --release in tools/liftoff-crosscheck
for f in "$TMPDIR/gen/rk3588-nanopc-t6/rk3588-nanopc-t6"/*.xcheck; do
    "$BIN" run "$f" --driver <fake driver> --frame-budget-ms 1000 \
        > "$TMPDIR/pred-plain/$(basename "$f" .xcheck).run.txt"
done
for f in "$TMPDIR/gen/rk3588-nanopc-t6/comp"/*.xcheck; do
    "$BIN" run "$f" --driver <fake driver> --frame-budget-ms 1000 \
        > "$TMPDIR/pred-comp/$(basename "$f" .xcheck).run.txt"
done

# 6. the joins (run from the repository top level)
python3 -I scripts/liftoff-sweep-vs-fake.py --model full --max-rows 40 \
    --predicted "$TMPDIR"/pred-plain/*.run.txt \
    --board docs/liftoff-board-sweep-nanopc-t6-2026-12-16/run-a/*/result.txt \
    > docs/liftoff-board-sweep-nanopc-t6-2026-12-16/vs-fake-plain-full.md
# likewise: --model structural -> vs-fake-plain-structural.md;
# --predicted "$TMPDIR"/pred-comp/*.run.txt --board .../run-b/*/result.txt
# -> vs-fake-comp-full.md, vs-fake-comp-structural.md
```

The frame files and the prediction outputs are scratch and stay in `$TMPDIR`;
they are not committed.

## Reading (observed host, 2026-12-18)

- Each file joins **570 board frames, 570 with a prediction** — the full
  generated set, no frame without a prediction. The per-family predicted class
  counts equal section 5 of the baseline page (RK3588: full 213 both-accept /
  352 both-reject / 5 core-only; structural 213 / 348 / 5 / 4 liftoff-only).
- 561 of 570 frames differ in coarse group in all four files: the 9 `fmt`
  frames the board compared (`same-split`, group accept) agree with their
  predicted `both-accept`; every other frame was skipped on the board
  (`not-compared`, group other) against a predicted accept or reject. The
  skip is why almost nothing contradicts the prediction: the board never
  placed those frames (the board page section 2).
- The comp variant lines (`liftoff-composition-layer on`,
  `liftoff-composition-modifier 0x0800000000000001`) do not change the fake
  model's per-frame class: the `run` outputs of plain and comp chunks carry
  the same `model=`/`frame=`/`class=` triples for all 570 frames (observed
  host, 2026-12-18; the only diff is the `input:` path and the chunk tag).
  This matches the board observation that the composition layer was never
  used (board page section 1, run B).
- `run` prints the non-agreement frames twice (once in the frame list, once
  in its findings recap); the script dedupes identical classes, so the
  duplicate lines do not affect the join.