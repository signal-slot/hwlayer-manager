# Board-vs-fake join of the rpi4 generated sweep frames (host, 2026-12-18)

Four per-frame joins: for every generated sweep frame, the class the fake
model predicts on a host next to the class the board showed. The board side
is the committed `plain/*/result.txt` and `comp/*/result.txt` of this
directory, observed (rpi4, 2026-12-17), i.e. the runs of
[`../liftoff-board-sweep-rpi4-2026-12-16.md`](../liftoff-board-sweep-rpi4-2026-12-16.md);
§5 of that page could compare with the fake model only per family, these
files are per frame. The host steps of this page are observed host
(2026-12-18); *read from source* names the file read; *inferred* is an own
conclusion, not run.

The joins are raw output of `scripts/liftoff-sweep-vs-fake.py` (its README
explains the coarse groups; the join itself makes no hardware claim). The
board class is the raw `class=` of `result.txt`: a frame whose libliftoff
search reached the 1 s bound shows here as `advise-more-planes` — every such
frame of both runs is a `liftoff-timeout` frame of page §4 (read from
source; page §4.2 splits the class and lists the few `same-split` frames that
also reached the bound). Like the page and the baseline, this directory is
portability evidence: no M1, M2 or M3 claim and no timing claim.

## Files

| file | board run | fake model setting | frames joined | frames with a prediction | group differs |
|---|---|---|---|---|---|
| `vs-fake-plain-full.md` | A, plain | `full` | 852 | 852 | 395 |
| `vs-fake-plain-structural.md` | A, plain | `structural` | 852 | 852 | 350 |
| `vs-fake-comp-full.md` | B, comp | `full` | 852 | 852 | 355 |
| `vs-fake-comp-structural.md` | B, comp | `structural` | 852 | 852 | 312 |

All 852 board frames of each run have a prediction (no `no-prediction` row;
observed host 2026-12-18).

## Method (observed host 2026-12-18)

Host paths are under `$TMPDIR`; the ssh login of the 2026-12-17 board runs
never enters these files.

1. Build. `cd tools/liftoff-crosscheck && cargo build --release` (host
   binary). `bash tools/liftoff-crosscheck/build-liftoff.sh` builds libliftoff
   `c4226a7` on the fake libdrm 2.4.124; the last line it prints is the fake
   driver path (under `$TMPDIR/liftoff-crosscheck-build/`), called `$DRIVER`
   below.

2. Regenerate the 22 chunk files with the command of the page's §2 (baseline
   §1, defaults for seed and samples):

   ```
   tools/liftoff-crosscheck/target/release/liftoff-crosscheck sweep \
       tools/liftoff-crosscheck/topologies/bcm2711-rpi4.xcheck \
       --driver /bin/false --out $TMPDIR/sweep --frame-budget-ms 1000
   ```

   `sha256sum -c` of all 22 files against the table of
   [`../liftoff-sweep-baseline-bcm-2026-12-16.md`](../liftoff-sweep-baseline-bcm-2026-12-16.md)
   §3.2: 22 of 22 OK; `grep -c '^frame '`: 852 frames in total (fill 16,
   zperm 500, fmt 64, scale 12, tie 12, alpha0 48, rand 200).

3. Comp copies with the opt-in run B used (page §2, §9 —
   `scripts/liftoff-frame-variant.sh --comp`, which adds one comment line and
   `liftoff-composition-layer on` after `origin`; no `--modeset`: the board's
   CRTC 100 was active, page §1):

   ```
   for f in $TMPDIR/sweep/bcm2711-rpi4/*.xcheck; do
       scripts/liftoff-frame-variant.sh --comp $f \
           $TMPDIR/sweep-comp/bcm2711-rpi4/$(basename $f); done
   ```

   `sha256sum -c` of the 22 regenerated comp files against `sha256-comp.txt`
   of this directory: 22 of 22 OK — the comp predictions below are for
   exactly the frames the board ran.

4. Predictions. One `liftoff-crosscheck run` process per input file,
   `--frame-budget-ms 1000`, like the baseline's §4.2 (there a whole
   250-frame `zperm` chunk exceeded the memory of its 11.9 GB host; to stay
   inside this host's ~11 GiB, each of the four zperm chunk files of the two
   passes was cut into 25 pieces of 10 frames each, frame blocks unchanged —
   the pieces are derived files, not hashed, never committed):

   ```
   liftoff-crosscheck run IN.xcheck --driver $DRIVER \
       --frame-budget-ms 1000 > OUT 2> ERR
   ```

   70 inputs per pass (20 whole chunk files + 50 zperm pieces), all exit
   status 0, run sequentially on an ~11 GiB host. The `== all frames ==`
   lines `model=... frame=... class=...` of these outputs are the join's
   `--predicted` input.

5. Joins (repository root):

   ```
   python3 -I scripts/liftoff-sweep-vs-fake.py --model full --predicted "$TMPDIR"/pred/plain.*.out \
       --board docs/liftoff-board-sweep-rpi4-2026-12-16/plain/*/result.txt \
       > docs/liftoff-board-sweep-rpi4-2026-12-16/vs-fake-plain-full.md
   python3 -I scripts/liftoff-sweep-vs-fake.py --model structural --predicted "$TMPDIR"/pred/plain.*.out \
       --board docs/liftoff-board-sweep-rpi4-2026-12-16/plain/*/result.txt \
       > docs/liftoff-board-sweep-rpi4-2026-12-16/vs-fake-plain-structural.md
   python3 -I scripts/liftoff-sweep-vs-fake.py --model full --predicted "$TMPDIR"/pred/comp.*.out \
       --board docs/liftoff-board-sweep-rpi4-2026-12-16/comp/*/result.txt \
       > docs/liftoff-board-sweep-rpi4-2026-12-16/vs-fake-comp-full.md
   python3 -I scripts/liftoff-sweep-vs-fake.py --model structural --predicted "$TMPDIR"/pred/comp.*.out \
       --board docs/liftoff-board-sweep-rpi4-2026-12-16/comp/*/result.txt \
       > docs/liftoff-board-sweep-rpi4-2026-12-16/vs-fake-comp-structural.md
   ```

## Predicted per-family totals (observed host 2026-12-18)

From the `== all frames ==` lines of the run outputs; the baseline's
predictions for the same 852 frames are §4.2 of the BCM baseline page
(observed host 2026-12-16).

| family | plain, structural | plain, full | comp, structural | comp, full |
|---|---|---|---|---|
| alpha0 | both-accept 48 | both-accept 48 | both-accept 48 | both-accept 48 |
| fill | both-accept 16 | both-accept 16 | both-accept 16 | both-accept 16 |
| fmt | both-accept 64 | both-accept 64 | both-accept 64 | both-accept 64 |
| rand | both-accept 23, liftoff-only 35, timeout 142 | both-accept 23, both-reject 76, timeout 101 | both-accept 23, liftoff-only 34, timeout 143 | both-accept 23, both-reject 75, timeout 102 |
| scale | liftoff-only 12 | both-reject 12 | liftoff-only 12 | both-reject 12 |
| tie | both-accept 12 | both-accept 12 | both-accept 12 | both-accept 12 |
| zperm | both-accept 261, timeout 239 | both-accept 259, timeout 241 | both-accept 298, timeout 202 | both-accept 298, timeout 202 |
| timeouts total | 381 | 342 | 345 | 304 |

(`timeout` = `not-compared(timeout:liftoff)`.) The baseline's plain-setting
counts are structural 343 / full 300 timeouts; the same 1000 ms bound lands
on more frames on this host (§7 of the baseline: the bound's outcome depends
on host speed). With `liftoff-composition-layer on` the bound releases this
host's fake search instead: between the two passes 76 frames go from
`not-compared(timeout:liftoff)` to `both-accept` and 2 into timeout (a host
diff of the two prediction sets, observed host 2026-12-18). Why the
composition opt-in speeds up the fake search while it raised the number of
board frames at the bound (page §4.4) was **not checked**.

## What the joins show (read from the four files; board observed (rpi4, 2026-12-17))

- **Nothing on the board opposes a completed fake verdict.** No matrix has
  a board refusal column (page §4.3: the kernel refused no final request).
  A `both-accept` prediction ends on the board `same-split`, `*-more-planes`
  or a harness `not-compared` cell; a `both-reject` prediction (`full`) ends
  `liftoff-more-planes` or in a harness `not-compared` cell, never a board
  refusal.
- **`scale` (12 frames).** `full` predicts `both-reject` and the board shows
  `liftoff-more-planes` in both runs: vc4 accepted every scaled layer
  libliftoff offered (page §4.4). `structural` predicts `liftoff-only` — the
  same direction as the board. This is the per-frame form of the page's §5
  reading.
- **`fmt` (64 frames).** The fake accepts all 64; the board left 46
  `not-compared` (22 `advise-skipped` + 24 `liftoff-skipped`) — the buffer
  harness gaps L-2 of the page, now visible frame by frame: they are exactly
  the frames the fake accepts.
- **Frames the fake could not compare land on the board at the bound.**
  Every `zperm` frame predicted `not-compared(timeout:liftoff)` is
  `advise-more-planes` on the board (239/241 in the plain joins, 202 in the
  comp joins; zero `same-split`), i.e. a libliftoff search cut off at 1 s —
  no zperm frame finished inside the bound against a fake timeout.
- **The board's bound is wider than the fake's.** The board had 403/401
  `zperm` frames at the bound (page §4.2) against 239/241 (plain) and 202
  (comp) fake timeouts: the board's `TEST_ONLY` is slower than the fake
  kernel, as the baseline expected (§5 there); the joins localize it to
  frames.
- **`rand`.** Predicted `both-reject` frames (76 plain / 75 comp, full) meet
  on the board `liftoff-more-planes` 13 (vc4 placed what the fake model
  refuses) and harness `not-compared` cells; predicted `liftoff-only` frames
  (structural, 35 plain / 34 comp) meet `liftoff-more-planes` 13 in both
  runs, a few completed splits, and harness `not-compared` cells. The causes
  are the page's §4.4 (static `SCALING`/`TRANSFORM` blockers), not re-checked
  here.

## Limits

- Predicted classes for frames near the 1 s bound (2026-12-18 host, 2026-12-17
  board) depend on host speed (the baseline's §7); the tables above and §4.2
  of the baseline differ exactly there, not in the rules (the two settings'
  family shapes match).
- Predicted and board classes answer the same question of two different
  oracles with two vocabularies; the coarse groups of the script's README
  are what the diff rows use.
- The prediction outputs and the zperm pieces are working files under
  `$TMPDIR`, not committed; generated `.xcheck` files must never be
  committed (`scripts/check-no-sweep-frames.sh`).
