# libliftoff comp rerun with a 600 s timeout: Seeed reTerminal (CM4, BCM2711 / HVS5), 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

The comp run of [`liftoff-board-reterminal-2026-12-15.md`](liftoff-board-reterminal-2026-12-15.md) ("the 2026-12-15 page") changed frames 15, 16 and 24, and frames 15 and 16 stopped at the driver's default 60 s `--timeout-ns` (§7 of that page; follow-up named in §9 of [`liftoff-board-comparison-2026-12-15.md`](liftoff-board-comparison-2026-12-15.md)). This page reruns the same comp frame file on the same board with `--timeout-ns` 600 s (`600000000000`), to see whether the three frames change when the search is no longer cut at 60 s. The prediction page is [`liftoff-board-expect-bcm2711-comp-source.md`](liftoff-board-expect-bcm2711-comp-source.md) (§5, §6).

**This is portability evidence only, outside milestones M1-M3. No M1, M2 or M3 claim is made, and no hardware milestone is claimed.** One session, `TEST_ONLY` only, nothing was committed to the display. The board was not reset or power-cycled.

**The runner's verdict lines were (`run-comp/script-stdout.txt`, as printed):**

```
restore: ok
run: ok
```

Raw files are in `liftoff-board-reterminal-comp-timeout-2026-12-15/`: `run-comp/` (runner's `result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt`, `summary.txt`, `script-stdout.txt`, `script-stderr.txt` (empty), `script-exit.txt`, `before.txt`), `display-stop.txt`, `display-restore.txt`, `conditions-before.txt`, `conditions-after.txt`, `reterminal-cm4-comp.xcheck`, `driver-wrapper-head.sh`, `session.sh`, and two `scripts/liftoff-real-compare.py` outputs, `compare-12-15-comp-vs-600s.md` (the 2026-12-15 comp run against this one) and `compare-plain-comp600.md` (the 2026-12-15 plain run against this one).

## 1. Setup (2026-12-15)

| Item | Value |
| --- | --- |
| Board | the same reTerminal (Compute Module 4, vc4 KMS), kernel `6.12.47+rpt-rpi-v8`, reached over ssh; up 7 min at the start, another boot than the 2026-12-15 page's (observed (reterminal, 2026-12-15)) |
| Repository commit | `7df1a8d0` (integration tip at the start); both binaries built from it, as on the 2026-12-15 page (`tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, `scripts/cross-aarch64.sh`; libliftoff `c4226a7`, libdrm 2.4.123) |
| Frame file | `scripts/liftoff-frame-variant.sh --comp` on `tools/liftoff-crosscheck/frames/board/reterminal-cm4.xcheck`. It differs from the 2026-12-15 page's comp file only in two comment lines (checked with `diff`); same 35 frames, same `liftoff-composition-layer on` |
| Runner | `scripts/liftoff-board-run.sh --device /dev/dri/card0 --iterations 100`, no `--display-unit` (no display unit was active), unchanged |
| Timeout | **`--timeout-ns 600000000000`**. The runner has no option to pass it and starts `./driver_real --device ... frames.xcheck`. So `driver_real` in the bin directory was a small shell stand-in (`driver-wrapper-head.sh`, 418 bytes) followed by the real static driver; it unpacks the driver next to itself and `exec`s it with `--timeout-ns 600000000000`. The payload was checked byte for byte against the built driver. The runner and the driver source were not changed. |
| `--verbose` | **Not used.** The runner has no option for it either, and libliftoff's debug log of a 600 s search on frame 16 would be very large (unbounded, on the board's eMMC). So the reason for each result stays **inferred**, not observed (§5). |
| Timing conditions | governor `ondemand`, not changed, runs unpinned; policy0 800 MHz before and 1.5 GHz after; load average 0.00 / 0.14 / 0.11 just before the run (`run-comp/before.txt`); no compositor, no process on `/dev/dri/*` |
| Session time | start 07:32Z (UTC) to about 07:46Z; the runner took 790 s of wall clock (`script-exit.txt`) |

## 2. Origin labels (2026-12-15)

| Data | Origin label |
| --- | --- |
| Verdicts, placements, `comp=`, times in `run-comp/` | **observed (reterminal, 2026-12-15)** |
| 2026-12-15 plain and 60 s comp figures | **observed (reterminal, 2026-12-15)**, from that page's `result.txt` files |
| Predicted placements | **read from source** (`liftoff-board-expect-bcm2711-comp-source.md`; its reasoning is **inferred**) |
| That frame 16 stopped on the deadline | **read from source** (`driver_real.c` passes `--timeout-ns` to libliftoff, whose `alloc.c` keeps the best valid allocation at the deadline); apply time 600.000134 s is **observed**; the search itself was not traced (no `--verbose`) |

## 3. Session, display state and verdict lines (2026-12-15)

- `display-stop.txt`: `detect exit 0`, `DISPLAY-GUARD none`, `stop exit 0`, state file 0 bytes: no display unit was active, none was stopped.
- Runner output (`run-comp/script-stdout.txt`), verbatim:

```
SESSION start=2026-12-15 07:32Z (host UTC) kernel=6.12.47+rpt-rpi-v8 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card0-DSI-1 720x1280;mode card0-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver vc4, result in result.txt
classes: advise-more-planes=2 liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=27
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
runner exit 0
wall seconds 790
```

- `display-restore.txt`: `DISPLAY-GUARD none`, `restore exit 0`, the guard's directory gone.
- `diff conditions-before.txt conditions-after.txt`: only the date, uptime, load average and the current CPU frequency differ. Connectors and modes, units, 670 dmesg lines and 9 `/tmp` entries are the same; no harness directory remains. The board was left as found: nothing installed, no reboot, no module loaded.

## 4. Frames 15, 16 and 24 (observed (reterminal, 2026-12-15))

`apply` is libliftoff's `liftoff_output_apply` time for the frame, one sample; the three columns are the 2026-12-15 plain run, the 2026-12-15 comp run with the 60 s default, and this run (600 s).

| Frame | plain: placed, class, apply | comp 60 s: placed, `comp`, class, apply | **comp 600 s: placed, `comp`, class, apply** | Predicted (expect page §5) |
| --- | --- | --- | --- | --- |
| 15 `combo-6-layers` | 6/6, same-split, 3.953 s | 5/6 (layer 0 composed), advise-more-planes, 60.000 s | **6/6, `comp=-`, same-split, 166.214 s** | accept 6/6, `comp=-`, same |
| 16 `combo-7-layers` | 7/7, same-split, 54.445 s | 6/7 (layer 0 composed), `comp=91`, advise-more-planes, 60.000 s | **6/7 (layer 0 composed), `comp=91`, advise-more-planes, 600.000 s** | accept 7/7, `comp=-`, same (at risk: timeout, §6) |
| 24 `combo-rotate-90` | 1/2, same-split, 0.146 ms | 0/2 (both composed), `comp=91`, advise-more-planes, 0.243 ms | **0/2 (both composed), `comp=91`, advise-more-planes, 0.255 ms** | accept **0/2**, `comp=91`, differs |

- **Frame 15 finished and agrees with the prediction.** With 600 s the search ran for 166.2 s (about 2.8 times the old limit), found the all-direct allocation, and the frame is the plain run's: 6/6 on 91, 259, 270, 281, 292, 688, `comp=-`, `same-split`. So the 60 s result (5/6) was a deadline result and not a verdict about the kernel. The cause (the deadline cut the search) is **inferred** from the changed outcome with only the timeout changed; no `--verbose` trace.
- **Frame 16 did not finish: it again ended at the deadline.** `apply` took 600.000134 s, the new limit, and the result is the same as at 60 s: 6/7, layer 0 composed, `comp=91`, `advise-more-planes`. The predicted 7/7 with `comp=-` was not reached in 600 s. The plain run needed 54.4 s here; the comp run's search did not end within ten times that (observed). Whether it would end at all, or how long it would take, is **not measured**. The expectation page's §6 risk (a timeout leaves a valid allocation with the composition layer on 91 and layers without a plane) is what was seen, at both limits; that this is what the search did internally is **inferred**.
- **Frame 24 is the same at both limits and matches the prediction.** 0/2, both layers composed, `comp=91`, in 0.26 ms, so no deadline was involved. This is the one difference the expectation page predicted (§5.1: "comp=91 on frame 24"): observed. The explanation there (the composition buffer takes the primary plane, the rotated layer is composed) stays **inferred**.

## 5. Whole run (observed (reterminal, 2026-12-15))

- Classes: same-split 27, liftoff-more-planes 5, advise-more-planes 2, not-compared(liftoff-skipped) 1 (the 60 s comp run: 26, 5, 3, 1). The one change is frame 15 (`compare-12-15-comp-vs-600s.md`: same 34, changed 1).
- Against the plain run (`compare-plain-comp600.md`): same 33, changed 2 (frames 16 and 24).
- Frame 29 (`combo-unsupported-format-HWLX`) is skipped for `unsupported-format`, as before. No frame was skipped for `crtc-inactive`.
- The other 32 frames place the same layers as in the 60 s comp run (`compare-12-15-comp-vs-600s.md`); the Rust planners' columns are unchanged in kind.
- The sum of the libliftoff `apply` times is 782 s, which with the 600 s on frame 16 accounts for the runner's 790 s.
- The whole expectation page §5 table: with the larger timeout, 34 of 35 frames match it; frame 16 does not (timeout again).

## 6. Limits (2026-12-15)

- One run, one boot, single samples per frame. No timing here is a speed claim, and the 166 s of frame 15 is not a cost figure for the composition layer on any other board.
- Frame 16 is unresolved: 600 s was not enough. A longer `--timeout-ns` or a `--verbose` trace on that frame alone would be needed, and was not run.
- No `--verbose` run, so no search trace; the reasons given are inferred or read from source.
- Every buffer is linear (dumb); nothing here concerns AFBC or rotation hardware. A `TEST_ONLY` accept is not a picture.

## 7. Method (2026-12-15)

The ssh destination is written `<board>` and was taken from the lease environment.

```
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh --build-dir <build>        # driver
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml       # liftoff-crosscheck
cat driver-wrapper-head.sh <driver> > <bin>/driver_real                            # wrapper + payload
scripts/liftoff-frame-variant.sh --comp <reterminal-cm4.xcheck> reterminal-cm4-comp.xcheck
export BOARD_SSH="-o User=<user> <board>" BOARD_SUDO="sudo -n" BIN=<bin>
session.sh state conditions-before.txt; session.sh guard-stop    # scripts/display-guard.sh detect + stop
session.sh comp                                                  # scripts/liftoff-board-run.sh, 100 iterations
session.sh guard-restore; session.sh state conditions-after.txt
```
