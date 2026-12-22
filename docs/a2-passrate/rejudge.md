# A2 picture re-judge of the committed runs, 2026-12-22

Re-judge date: 2026-12-22. Repository commit of the scripts used: `2918ef49`
(`camera-check: judge the A2 (rotate) picture by the per-channel median`).
Item a2-rejudge of plan 480. Background: the 2026-12-21 Pi 5 page,
[`board-regression-rpi5-2026-12-21.md`](../board-regression-rpi5-2026-12-21.md), section
"A2 picture and the A2-only rerun". Nothing on a board was touched; every number below
comes from pictures committed in this repository.

## Method

- **The new judge** is camera-check.py's distance rule with `"stat": "median"` on the A2
  regions (per-channel median of the same 16 x 16 sample grid, same regions, same
  tolerance 48.0 for 1920 x 1080) — read from source (`scripts/camera-check-README.md`,
  "Region statistic", at `2918ef49`).
- **Per picture:** `sh scripts/a2-passrate.sh DIR --width 1920 --height 1080 --capture kvm`
  on the committed JPEGs (the EXPECT is generated as the wrapper does). Output:
  [`rejudge/rpi5-2026-12-21-passrate.txt`](rejudge/rpi5-2026-12-21-passrate.txt).
- **Per run:** `sh scripts/board-regression.sh judge RUNDIR --board rpi5 --commit 8d052963
  --date 2026-12-21 --source board --capture kvm ...` on the run of record (scenarios
  linked from `A1`-`A6`) and on `rerun-A2/` (`--pictures rerun-A2/pictures`, palette
  `harness`, as in the run's `palette` file). The per-picture checks it wrote are
  [`rejudge/rpi5-2026-12-21-record-A2-hold-start-1.check.txt`](rejudge/rpi5-2026-12-21-record-A2-hold-start-1.check.txt),
  [`...-rerun-A2-hold-start-1.check.txt`](rejudge/rpi5-2026-12-21-rerun-A2-hold-start-1.check.txt) and
  [`...-rerun-A2-hold-start-2.check.txt`](rejudge/rpi5-2026-12-21-rerun-A2-hold-start-2.check.txt).
- **What a run can show.** A picture can only be re-judged if the JPEG is committed. The
  other runs commit only the old judge's `A2-hold-start-*.check.txt`; their JPEG is not in
  the repository. For those the table says "not re-judgeable: picture not committed" and
  no median is inferred. — observed 2026-12-22 (searched `docs/board-regression` for
  `A2*` JPEG/PNG/PPM files; found only the three Pi 5 pictures and the imx95 previews
  below).

## Result of the re-judge

| Picture | Old judge (mean) | New judge (median) |
| --- | --- | --- |
| rpi5-2026-12-21 run of record, `pictures/A2-hold-start-1.jpg` (06:45:52 UTC) | FAIL, blue 58.1, red 32.1 | **PASS**, blue 21.1, red 32.2 |
| rpi5-2026-12-21 `rerun-A2/` shot 1 (07:03:02 UTC) | FAIL, blue 58.6, red 36.7 | **PASS**, blue 21.1, red 32.2 |
| rpi5-2026-12-21 `rerun-A2/` shot 2 (07:03:18 UTC) | PASS, blue 39.3, red 36.7 | PASS, blue 21.1, red 32.2 |

Tolerance 48.0 in all rows. The old-judge numbers equal the committed `.check.txt` files
(58.1; 58.6; 39.3). — observed 2026-12-22. The three pictures give the same median
(19, 41, 126 blue; 196, 7, 29 red) wherever the bar is: the verdict no longer follows the
bar (observed 2026-12-22 for these three shots; that it holds for every bar position is
inferred from the median, and is what the host tests of item a2-judge cover).

`board-regression.sh judge`, A2 line, new judge:

| Directory | Line as judged 2026-12-21 | Line from the new judge, picture leg | Row |
| --- | --- | --- | --- |
| run of record | `ROW A2 log=PASS picture=FAIL trace=PASS row=FAIL` | `picture=PASS` (`WHY A2 picture 1 pictures PASS`) | **FAIL -> PASS** |
| `rerun-A2/` | `ROW A2 log=PASS picture=FAIL trace=PASS row=FAIL` | `picture=PASS` (`WHY A2 picture 2 pictures PASS`) | **FAIL -> PASS** |

— observed 2026-12-22. Caveat: run on the committed trees, the wrapper prints
`trace=FAIL` for A2 (`no rotate.trace`), because the raw `A2/rotate.trace` is not committed
for size (`files.sha256.txt`). The log and trace legs are therefore the run's own
(`log=PASS trace=PASS`, from the committed `result.txt` and `rotate.trace-check`); only the
picture leg was re-judged. The same applies to the A5 and A6 log/trace legs, which this
re-judge did not touch. The row verdict is composed as log PASS, picture PASS, trace PASS
(inferred from the two sources).

## Every run with A2 evidence

Runs without a capture path (picture leg `NOT-RUN`) have no A2 picture at all and are
listed in the last line.

| Run (date, board, capture) | Old A2 picture verdict | A2 pictures committed | New verdict |
| --- | --- | --- | --- |
| rpi5-2026-11-29, Pi 5, kvm | FAIL (blue 54.0, tol 48.0) | check.txt only | not re-judgeable: picture not committed |
| rpi5-2026-12-11, Pi 5, kvm | PASS (blue 21.1) | check.txt only | not re-judgeable: picture not committed |
| rpi5-2026-12-12, Pi 5, kvm | PASS (blue 39.0) | check.txt only | not re-judgeable: picture not committed |
| rpi5-2026-12-14, Pi 5, kvm | PASS (blue 38.9) | check.txt only | not re-judgeable: picture not committed |
| rpi5-2026-12-21, Pi 5, kvm (run of record) | FAIL (blue 58.1) | 1 JPEG | **PASS** (blue 21.1); baseline updated |
| rpi5-2026-12-21 `rerun-A2/`, Pi 5, kvm | FAIL 58.6 / PASS 39.3 | 2 JPEGs | **PASS / PASS** (21.1 / 21.1); not a baseline |
| nanopc-t6-2026-12-11, 12-12, 12-15, 12-19, NanoPC-T6, kvm | PASS (blue 3.2 in each) | check.txt only | not re-judgeable: picture not committed |
| ok3572-c-2026-12-13, OK3572-C, kvm | PASS (blue 39.2) | check.txt only | not re-judgeable: picture not committed |
| ok3572-c-2026-12-19, OK3572-C, kvm | PASS (blue 22.3) | check.txt only | not re-judgeable: picture not committed |
| imx95-2026-12-03, i.MX95, camera | FAIL (blue 124.7 / 97.3, tol 61.0; calibrated 104.1 / 72.6) | 480 x 270 thumbnails and 960 x 540 overlays of two shots | not re-judgeable: picture not committed (the committed JPEGs are reduced previews, not the judged camera frames) |
| verdin-am62p-2026-12-13, 12-15, 12-19, AM62P, camera | FAIL, PASS, FAIL (colour expectation, tol 72.0) | check.txt only | not re-judgeable: picture not committed |
| verdin-am62p-nearest-2026-12-19, AM62P, camera | PASS (`--match nearest`, which already uses the median) | check.txt only | not re-judgeable: picture not committed; the nearest rule does not use the mean |
| armadillo-x2-2026-12-11, -12-20; ok3572-c-2026-12-12; reterminal-2026-12-11, -12-12, -12-21; rpi4-2026-12-08, -12-12, -12-21; stm32mp257f-dk-2026-12-11, -12-12, -12-15 | NOT-RUN (no capture path) | none | not applicable |

All "old" values are read from each run's baseline and `A2-hold-start-*.check.txt` —
observed on the run's own date (the date in the run name). The imx95 camera runs and the
AM62P camera runs fail or pass on colour calibration, not on the bar; this page does not
re-judge them.

## Verdicts that moved

Only the Pi 5 run of 2026-12-21 changed (re-judged 2026-12-22, median judge, commit
`2918ef49`):

- A2 picture leg **FAIL -> PASS** and A2 row **FAIL -> PASS** in
  [`board-regression/rpi5-2026-12-21.baseline`](../board-regression/rpi5-2026-12-21.baseline)
  and the run's `summary.txt`, each with a dated note. The two files must stay equal
  (`check-board-regression-all.sh` compares them), so `summary.txt` of that run carries the
  same note; the run's own judgement of 2026-12-21 is kept unchanged as
  [`summary-as-run.txt`](../board-regression/rpi5-2026-12-21/summary-as-run.txt).
- The run now has 24 of 24 legs PASS under the new judge (the 23 legs of 2026-12-21 plus the
  A2 picture) — inferred from the page's 23 of 24.
- Against `rpi5-2026-12-14.baseline` the run is now the same (`compare`: SAME) — observed
  2026-12-22 for the A2 lines; the page's compare output of 2026-12-21 stays as it was.
- `rerun-A2/summary.txt` is a record of the rerun, not a baseline; it is left as judged on
  2026-12-21. Its new judgement is the table above.
- No other baseline changed: no other run has a committed A2 picture.
