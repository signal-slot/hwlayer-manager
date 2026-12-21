# libliftoff comp rerun with a larger driver timeout: Raspberry Pi 5 (BCM2712 / HVS6, vc4), 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page follows up the lead in section 9 of [`liftoff-board-comparison-2026-12-15.md`](liftoff-board-comparison-2026-12-15.md) and section 6 of [`liftoff-board-rpi5-2026-12-15.md`](liftoff-board-rpi5-2026-12-15.md) (cited as "the first 2026-12-15 page"; neither is edited here): the comp run there ran into the driver's 60 s timeout on frame 16, and frame 24 changed class. The prediction it is read against is section 6 of [`liftoff-board-expect-bcm2712-comp-source.md`](liftoff-board-expect-bcm2712-comp-source.md).

**The result describes one device, one kernel and one boot. It is portability evidence only. It makes no M1, M2 or M3 claim, and no hardware milestone is claimed. No speed advantage of either planner is claimed.**

Raw files are in `liftoff-board-rpi5-comp-timeout-2026-12-15/`.

## 1. Result in short

- **Frame 16 `combo-7-layers`: with a 1800 s timeout libliftoff finished in 647.4 s with `placed=7/7`, `composed=-`, `comp=-`, class `same-split`**, the same as the plain run of the first 2026-12-15 page. The `advise-more-planes` and `6/7` of that page were therefore a timeout result, not a property of the composition layer (observed (rpi5, 2026-12-15)). With a 600 s timeout it did **not** finish: the call took 600.000739 s and returned `6/7`, `composed=0`, `comp=83`, the same shape as at 60 s (observed).
- **Frame 24 `combo-rotate-90`: unchanged.** `placed=0/2`, `composed=0,1`, `comp=83`, class `advise-more-planes`, in 0.07 ms (first 2026-12-15 page: 0.07 ms, same result). It is not a timeout case; the composition layer takes both layers (observed).
- Against the first 2026-12-15 comp run (35 frames), 34 frames are the same in assignment and class and 1 changed (frame 16). Class counts: `same-split` 29, `liftoff-more-planes` 4, `advise-more-planes` 1, `not-compared(liftoff-skipped)` 1. Frame 15 finished in both (58.1 s now, 57.8 s then).

## 2. Setup (2026-12-15)

| Item | Value |
| --- | --- |
| Board, kernel | Raspberry Pi 5 Model B, `6.18.50+rpt-rpi-2712`, the same kernel as the first page; up 53 min at the start, not rebooted (`conditions-before.txt`) |
| Build | `build-liftoff-aarch64.sh` and `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml` from commit `7df1a8d0f631` (the integration tip at the start); libliftoff `c4226a7`, libdrm 2.4.123 |
| Frame file | `scripts/liftoff-frame-variant.sh --comp` on `frames/board/rpi5-bcm2712.xcheck`, kept as `rpi5-bcm2712-comp.xcheck`; it differs from the first page's copy only by the variant comment line the script adds |
| Runner | `scripts/liftoff-board-run.sh`, `--iterations 100`, `BOARD_SUDO="sudo -n"`, `--device /dev/dri/card1`. **The repository runner has neither `--timeout-ns` nor `--verbose`**, and cannot select frames. A copy of it with only the `driver_real` command line changed (`--timeout-ns N`, and `--verbose` in run A) was used; the repository was not edited. The whole file ran (35 frames), because the runner cannot run a subset. |
| Timing | governor `ondemand`, CPU 2400 MHz before both runs, unpinned (`run-*/before.txt`); single calls, indicative only |
| Display | `display-guard.sh` detect/stop/restore printed `DISPLAY-GUARD none` (`display-guard.txt`); all display units inactive, `getty@tty1` active, CRTC active as in the first page; nothing stopped, so nothing to restore. All commits were `TEST_ONLY`. |

Origin labels: the runs, times and classes are **observed (rpi5, 2026-12-15)**; the 60 s default timeout is **read from source** (`c/real/driver_real.c`); that frame 16 needs more than 600 s with the composition layer on but about 19 s without is observed; why it is so slow (a larger search once the composition layer is added) is **inferred** and was not read from libliftoff source here.

## 3. Run A: `--timeout-ns 600000000000 --verbose` (failed, restore ok)

Runner output on 2026-12-15 (`run-comp-600s-verbose/script-stdout.txt`):

```
STEP driver_real exit=0
STEP liftoff-crosscheck exit=101
WARN: result.txt or liftoff.out was not fetched
CLEANUP: board work directory removed
restore: ok
run: FAILED
```

`--verbose` made libliftoff print its whole search to `driver.err`: 57,525,838 lines, 4,222,124,032 bytes. The board's work directory is on a 4.0 GB `/tmp` tmpfs, so the log filled it, `liftoff-crosscheck` exited 101 and nothing was fetched through the runner's normal path; the failure of the run is therefore the verbose log (inferred from the sizes; `crosscheck.err` is empty). The driver itself exited 0 and `liftoff.out` was complete (35 frames, written before the log filled), so its per-frame lines are usable; `result.txt` is empty and no class table exists for this run. The restore was ok: the work directory was removed, display state unchanged. The 4.2 GB log is not kept: `driver.err.excerpt.txt` has its first 400 and last 40 lines. Frame 16 in this run: `apply_ns=600000739070`, `placed=6/7`, `composed=0`, `comp=83` (timeout again).

Lesson for later runs: do not use `--verbose` on the whole file on this board; the combo frames print millions of lines each.

## 4. Run B: `--timeout-ns 1800000000000`, no `--verbose` (succeeded)

Runner output on 2026-12-15 (`run-comp-1800s/script-stdout.txt`, runner exit 0, 12 min wall time):

```
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver vc4, result in result.txt
classes: advise-more-planes=1 liftoff-more-planes=4 not-compared(liftoff-skipped)=1 same-split=29
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

Board after (`conditions-after.txt`): units inactive, `getty@tty1` active, no display process, no `/dev/dri` user, no harness directory or process; only clock and load differ.

## 5. Frames 16 and 24 (observed (rpi5, 2026-12-15))

`liftoff_apply_ns` is libliftoff's single allocation call, not repeated.

| Frame | first 2026-12-15 plain | first 2026-12-15 comp, 60 s | run A, 600 s | run B, 1800 s |
| --- | --- | --- | --- | --- |
| 16 `combo-7-layers` | 19.06 s, `7/7`, `same-split` | 60.000 s (timeout), `6/7`, `composed=0`, `comp=83`, `advise-more-planes` | 600.001 s (timeout), `6/7`, `composed=0`, `comp=83` | **647.361 s, `7/7`, `composed=-`, `comp=-`, `same-split`** |
| 24 `combo-rotate-90` | 0.04 ms, `1/2`, `same-split` | 0.07 ms, `0/2`, `composed=0,1`, `comp=83`, `advise-more-planes` | 0.83 ms, same assignment | 0.07 ms, `0/2`, `composed=0,1`, `comp=83`, `advise-more-planes` |

Against the checklist of the prediction page (section 6): point 1 holds for frame 24 (`comp=83`) and **does not hold for frame 16** once the timeout is large enough (`comp=-`); point 2 holds for frame 24 (`0/2`) and **not for frame 16** (`7/7` like plain, the predicted `6/7` was the timeout); point 3 is confirmed in the stronger form: frame 16 took 647 s with the composition layer against 19 s plain, so the allocation search is about 34 times longer there, and the 60 s limit is reached on the way. The prediction's "perhaps 15" does not apply: frame 15 is `6/6` in all runs.

Frame 34 `combo-14-layers-beyond-planes` stays at 0.76 s, `14/14` (first page: 0.75 s). Other per-frame times are within about 1 % of the first comp run, apart from the frame 16 figure (frame 15: 58.1 s against 57.8 s; frame 14: 4.97 s against 5.03 s).

Comparison tables: `compare-1215comp-comp1800.md` (first comp run against run B: same 34, changed 1, frame 16), `compare-plain-comp1800.md` (first plain run against run B: same 34, changed 1, frame 24).

## 6. Limits

- One board, one kernel, one boot; synthetic frame shapes; the 2026-11-28 topology record.
- The 647 s figure is one call on an unpinned `ondemand` board. Not measured: a repeat, a pinned governor, whether the time grows further with layer count, why the composition layer slows the search.
- Run A's class table does not exist, and its `driver.err` is an excerpt only.
- The reTerminal's slow frames are not covered here.
- `--verbose` output was not analysed.
