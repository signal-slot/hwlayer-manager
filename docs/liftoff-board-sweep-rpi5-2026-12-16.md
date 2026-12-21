# Generated sweep frames on the Raspberry Pi 5 (BCM2712 / HVS6, vc4), TEST_ONLY, plain and comp, bounded run, 2026-12-16 plan item, board session 2026-12-17

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page is the Pi 5 part of the WP5-04 item "the generated frames on a board" (`docs/open-issues.md` row WP5-04; [`liftoff-board-comparison-2026-12-03.md`](liftoff-board-comparison-2026-12-03.md) §3). It submits the 848 generated sweep frames of `tools/liftoff-crosscheck/topologies/bcm2712.xcheck` to the board, `TEST_ONLY` only, through the Rust planners (`liftoff-crosscheck real`) and the C `driver_real` (libliftoff `c4226a7`), once plain and once with libliftoff's composition layer (`comp`). It is the bounded replacement (item board-rpi5-b) of an earlier attempt that was cancelled: a per-frame libliftoff bound of 50 ms, a wall-clock limit per chunk and a total cap. The host baseline it is read against is [`liftoff-sweep-baseline-bcm-2026-12-16.md`](liftoff-sweep-baseline-bcm-2026-12-16.md) ("the baseline"); the board's 35-frame pages are [`liftoff-board-rpi5-2026-12-15.md`](liftoff-board-rpi5-2026-12-15.md) ("the 35-frame page", plain and comp) and [`liftoff-board-rpi5-comp-timeout-2026-12-15.md`](liftoff-board-rpi5-comp-timeout-2026-12-15.md) ("the comp-timeout page"). None of them is edited here.

**This is portability evidence only. It makes no M1, M2 or M3 claim, and no hardware milestone is claimed. It makes no timing claim and no speed claim for either planner**; libliftoff's own `apply_ns` is used only against the 50 ms bound, to set frames aside as `liftoff-timeout`.

**Date.** The file name keeps the plan's date (2026-12-16). The board session ran on 2026-12-17 (board and host UTC, `header.txt` of every chunk), so board results are tagged **observed (rpi5, 2026-12-17)**. Other tags: **read from source** (file named); **observed host (2026-12-17)** for this session's host fake rerun; **observed host (2026-12-16)** for the baseline's figures; **inferred** for own conclusions that were not run.

Raw files are in `liftoff-board-sweep-rpi5-2026-12-16/` (scrubbed per `docs/board-raw-log-hygiene.md`; no frame files):
- `run-plain/`, `run-comp/`: one directory per chunk with the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err`, `header.txt`, `summary.txt`); per pass `sweep-stdout.txt` / `sweep-stderr.txt` (all 20 wrapper calls, one `== chunk` header each), `chunks.txt` (exit and wall time per chunk, timeouts, chunks not run) and `before.txt` (load and CPU frequency before the pass);
- `leftovers-before.txt`, `conditions-before.txt`, `display-guard.txt`: step 0 (restore first); `conditions-after.txt`, `leftovers-after.txt`, `watchdog-cleanup.txt`, `leftovers-final.txt`, `conditions-final.txt`: after the runs and the final restore;
- `summary-plain.md`, `summary-comp.md`: the tables of §4 and §5 as printed by `summarize.py`; `fake-join.md` (from `fake-join.py`) and `vs-fake-{plain,comp}-{structural,full}.md` (`scripts/liftoff-sweep-vs-fake.py`) for §6; `fake-pred-counts/`: the class counts of each host `run` per chunk (the per-frame host outputs are not kept, they name host paths);
- `sha256.txt`: sha256 and frame count of every chunk file and every comp copy;
- `session.sh`: the exact host-side session.

`summarize.py` and `fake-join.py` are records of how the tables were counted, not repository tools.

## 1. Result in short (observed (rpi5, 2026-12-17) unless tagged)

- **Both passes ran all 20 chunks; every one of the 40 runner calls printed `restore: ok` and `run: ok`.** No chunk hit the 600 s limit, no chunk was left unrun, and the 90 min cap was not reached: the whole session took 470 s (§3). Only `TEST_ONLY` commits were sent; CRTC 94 was `enable=1 active=1` before and after; no display unit was active and none was stopped.
- **Kernel refusals of any planner's final request: none**, in both passes. libliftoff's final `TEST_ONLY` was `accept` on all 735 frames it tested; `advise_refusals` and `engine_refusals` are `-` on every frame. The 40 `engine` rejects are static `NoPlane` (SCALING and/or TRANSFORM), decided before any commit (§5).
- **`liftoff-timeout` (`liftoff_apply_ns >= 50000000`, the `--timeout-ns` passed): 522 of 848 frames plain, 619 comp.** They are counted apart, never as agreements or disagreements (§4).
- **Compared frames, plain:** `same-split` 140, `liftoff-more-planes` 28. **Comp:** `same-split` 63, `liftoff-more-planes` 20. No `advise-more-planes` and no verdict disagreement outside the timeout frames. Not compared because a side skipped the frame: 158 plain, 146 comp.
- **Against the fake model (§6):** every board `same-split` frame is fake `both-accept` in both model settings; the 12 `scale` frames are `liftoff-more-planes` on the board (11 in comp, 1 timeout), as the baseline predicted (inferred there).
- **The bound decides most of the result.** At 50 ms libliftoff's search stops from 5 layers on in plain (`zperm`, `rand`) and from 3 layers in comp; in comp every timeout frame, and only those, carries `comp=83`, the cut-off shape the comp-timeout page found for frame 16 (§7).

## 2. Setup (2026-12-17)

| Item | Value |
| --- | --- |
| Board, kernel | Raspberry Pi 5 Model B (BCM2712, HVS6, vc4), `6.18.50+rpt-rpi-2712`, up 1 day 7 h at the start, not rebooted (`conditions-before.txt`) |
| DRM device | `/dev/dri/card1`, driver `vc4` 0.0.0 (`driver.err`), as on the 35-frame page; blend enum from the device `opaque=2 premul=0 coverage=1` |
| Repository commit | `ca922954236b` (integration tip at the start; both binaries built from it) |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64: libliftoff `c4226a79b7a5` (`c4226a7`), libdrm `libdrm-2.4.123` (`25dec5b9`), Ubuntu clang 18.1.3, GNU ld 2.44, Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19`, fetched by the script into the dependency cache; the script was not changed |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static, rustc 1.100.1 |
| Frames | `liftoff-crosscheck sweep topologies/bcm2712.xcheck --driver <fake driver> --out $TMPDIR/sweep --frame-budget-ms 1000`, default seed and samples (the baseline's §1 command); stopped once the 20 chunk files were written (they are written before the comparison, read from `src/main.rs` `sweep_cmd` per the baseline). **All 20 sha256 and `grep -c '^frame '` counts equal the baseline's §3.1** (checked with `diff`; `sha256.txt`). 848 frames: fill 15, zperm 500, fmt 64, scale 12, tie 12, alpha0 45, rand 200. Every frame names `output=94` |
| Comp copies | `scripts/liftoff-frame-variant.sh --comp` on each chunk file: one `liftoff-composition-layer on` line (and a comment) after `origin`, before the first `frame`; checked: exactly one such line in each of the 20 copies |
| Opt-ins | as on the 35-frame page: no display unit active, CRTC 94 active, so **no `liftoff-modeset`** and no `--display-unit`; pass 1 plain, pass 2 `liftoff-composition-layer on` |
| Runner | `scripts/liftoff-board-sweep.sh` over `scripts/liftoff-board-run.sh`, **one wrapper call per chunk** (each chunk in its own `--sweep-dir`, so a per-chunk limit could apply), `BOARD_SUDO="sudo -n"`, `--device /dev/dri/card1`, `--iterations 1`, **`--timeout-ns 50000000` (50 ms)**; all 40 `header.txt` end `timeout_ns=50000000` |
| Bounds | host: `timeout 600` around each wrapper call; board: a watchdog per chunk (`sleep 610`, then `pkill -KILL` of `driver_real` and `liftoff-crosscheck`), killed after the chunk; total cap: no new chunk after 5400 s from the first chunk. **The plain pass had priority**: it ran all its chunks first, the comp pass had the rest of the 90 min |
| Pass times | plain 14:19:43Z to 14:24:04Z (chunk wall sum 261 s), comp 14:24:04Z to 14:27:31Z (chunk wall sum 207 s); session 470 s (host UTC, 2026-12-17; `chunks.txt`) |
| Host fake rerun | `liftoff-crosscheck run <chunk> --driver <fake driver> --frame-budget-ms 1000`, one process per chunk (three at a time), on this session's x86_64 host with `build-liftoff.sh` (libliftoff `c4226a7`, fake libdrm 2.4.124); used for the per-frame join of §6 (observed host (2026-12-17)) |

## 3. Restore first, session and verdict lines (observed (rpi5, 2026-12-17))

### 3.1 Step 0: board as found (14:16Z to 14:19Z)

- **Leftovers**: no `driver_real`, `liftoff-crosscheck` or `real` process, no `/tmp/liftoff-board.*` directory (`leftovers-before.txt`; also checked by hand at 14:16Z). Nothing had to be killed.
- **Display unit**: the 35-frame page names none (no `--display-unit`; all display units inactive, `getty@tty1` active). Found the same: all sixteen units that `display-guard.sh` knows `inactive`, `getty@tty1` `active`, no display process, no user of `/dev/dri/*` (`conditions-before.txt`); `display-guard.sh detect` printed nothing, `stop` and `restore` printed `DISPLAY-GUARD none` (`display-guard.txt`). Nothing was stopped, so nothing had to be started.
- `card1-HDMI-A-1` connected, first mode 1920x1080; HDMI-A-2 disconnected; `/tmp` a 4.0 GB tmpfs, 0 % used. CRTC state (debugfs): `crtc[59]` and `crtc[78]` and `crtc[106]` `enable=0 active=0`, `crtc[94]` `enable=1 active=1`.

### 3.2 Verdict lines (verbatim from `run-*/sweep-stdout.txt`)

Each chunk was its own wrapper call, so each pass has 20 wrapper verdict blocks; `grep -c '^restore: ok'` and `grep -c '^run: ok'` are 40 per pass (20 runner lines plus 20 wrapper lines), with no `FAILED` line, and every wrapper exited 0 (`chunks.txt`). The last block of each pass:

Plain:

```
== verdicts
chunk bcm2712.observed.zperm.01: restore: ok run: ok exit: 0
restore: ok
run: ok
```

Comp:

```
== verdicts
chunk bcm2712.observed.zperm.01: restore: ok run: ok exit: 0
restore: ok
run: ok
```

### 3.3 Timed-out and unrun chunks (observed (rpi5, 2026-12-17))

None. The longest chunk call took 22 s (comp `zperm.01`), far below the 600 s limit; the session ended at 470 s, below the 5400 s cap. No `timeout-cleanup.txt` was written because no host timeout fired.

### 3.4 Step 4: board after (14:27Z to 14:34Z)

- `conditions-after.txt` (14:27:54Z): units inactive, `getty@tty1` active, no display process, no `/dev/dri` user, `/tmp` 0 % used with 6 entries, no harness directory or process; CRTC state unchanged; only clock, uptime and load differ.
- `watchdog-cleanup.txt`: the 40 board watchdog `sleep 610` processes were still sleeping, all with parent 1 (their shells had been killed after each chunk, so none could reach its `pkill`); removed at 14:28Z, 0 left.
- `leftovers-final.txt`, `conditions-final.txt` (14:33:44Z): no `driver_real`, `liftoff-crosscheck` or `real` process, no harness directory, no watchdog, all display units inactive (the board's state as found), `getty@tty1` active, CRTC 94 `enable=1 active=1`.

restore: ok (the board is as found: no leftover process or directory, display units as found with `getty@tty1` active, CRTC 94 active; observed (rpi5, 2026-12-17))

## 4. Class counts per family, planner pair and pass (observed (rpi5, 2026-12-17))

The classes compare Rust `advise` with libliftoff (`real`'s `class`). `liftoff-timeout` is taken out first: a frame with `liftoff_apply_ns >= 50000000` is counted there whatever `real` printed (the baseline's §5 recommendation). No margin was used; one frame per pass lies between 45 and 50 ms (47.9 ms plain, 49.7 ms comp) and is compared normally; a deadline that fired and ended just under the bound would not be seen (read from source per the baseline's §5).

### 4.1 Plain pass, class table (2026-12-17)

| family | `same-split` | `liftoff-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | `liftoff-timeout` | total |
| --- | --- | --- | --- | --- | --- | --- |
| alpha0 | 27 | | | | 18 | 45 |
| fill | 5 | | | | 10 | 15 |
| fmt | 18 | | 30 | 16 | | 64 |
| rand | 4 | 16 | 15 | 97 | 68 | 200 |
| scale | | 12 | | | | 12 |
| tie | 12 | | | | | 12 |
| zperm | 74 | | | | 426 | 500 |
| total | 140 | 28 | 45 | 113 | 522 | 848 |

### 4.2 Comp pass, class table (2026-12-17)

| family | `same-split` | `liftoff-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | `liftoff-timeout` | total |
| --- | --- | --- | --- | --- | --- | --- |
| alpha0 | 23 | | | | 22 | 45 |
| fill | 3 | | | | 12 | 15 |
| fmt | 18 | | 30 | 16 | | 64 |
| rand | 3 | 9 | 3 | 97 | 88 | 200 |
| scale | | 11 | | | 1 | 12 |
| tie | 6 | | | | 6 | 12 |
| zperm | 10 | | | | 490 | 500 |
| total | 63 | 20 | 33 | 113 | 619 | 848 |

### 4.3 `real`'s own classes (2026-12-17)

`scripts/liftoff-real-table.py --summary` over the 20 `result.txt` of each pass, which knows no timeout class:

| pass | `same-split` | `liftoff-more-planes` | `advise-more-planes` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` | total |
| --- | --- | --- | --- | --- | --- | --- |
| plain | 140 | 38 | 457 | 100 | 113 | 848 |
| comp | 68 | 35 | 532 | 100 | 113 | 848 |

The `real` class of the timeout frames, kept as a note only (their libliftoff result is a cut-off search): plain `advise-more-planes` 457, `liftoff-more-planes` 10, `not-compared(advise-skipped)` 55; comp `advise-more-planes` 532, `liftoff-more-planes` 15, `not-compared(advise-skipped)` 67, `same-split` 5. **Every `advise-more-planes` frame of either pass is a timeout frame.** On the plain timeout frames advise placed 1 to 11 layers more than the cut-off libliftoff result on 457 frames; on the comp timeout frames it placed exactly one layer more on 532.

### 4.4 Where the bound starts (2026-12-17)

Smallest layer count of a timeout frame: plain `zperm` 5, `rand` 5, `fill` 6, `alpha0` 7 (alpha-0 layers need no plane); comp `zperm` 3, `rand` 3, `tie` 3, `fill` 4, `alpha0` 5, `scale` 2 (one frame). Plain `zperm` frames with 6 or more layers never finished within 50 ms; comp `zperm` frames with 4 or more layers never did.

### 4.5 Skipped frames (identical in both passes, 2026-12-17)

- `not-compared(liftoff-skipped)` 113: `driver_real` printed `skipped:unsupported-format` (16 `fmt`, 97 `rand`); the 35-frame page has the same skip on frame 29.
- `not-compared(advise-skipped)`: `real` printed `skipped=buffer-<n>-not-made`, with `unsupported dumb buffer format` notes in its header; 100 frames in `real`'s own count in both passes, of which 55 (plain) and 67 (comp) are timeout frames and counted there. In `fmt` the 30 are the same frames in both passes.

## 5. Final requests and kernel refusals per planner (observed (rpi5, 2026-12-17); identical counts in both passes)

| planner | final verdicts over 848 frames | kernel refusals of the final request |
| --- | --- | --- |
| libliftoff (`driver_real`) | `accept` 735, `skipped:unsupported-format` 113 | **none** (no `reject:<ERRNO>`) |
| `advise` (Rust, `real`) | `accept` 635, skipped (buffer not made) 213 | **none** (`advise_refusals=-` on all frames) |
| `engine` (Rust, `real`) | `accept` 595, `reject:NoPlane(SCALING)` 25, `reject:NoPlane(TRANSFORM)` 13, `reject:NoPlane(SCALING\|TRANSFORM)` 2, skipped 213 | **none** (`engine_refusals=-` on all frames); the 40 rejects are static, before any commit |

`scripts/liftoff-real-table.py --summary` lists these 40 `engine` rejects in its "Kernel refusals of each planner's final request" table (per family: `scale` 12 SCALING; `rand` 13 SCALING, 13 TRANSFORM, 2 SCALING|TRANSFORM, at different layer indices); they are `NoPlane` results of the static planner, not kernel answers. On a timeout frame libliftoff returns its best allocation so far and `driver_real` tests it (read from source, `c/real/driver_real.c` and libliftoff `alloc.c`, as the baseline's §5 says); the kernel accepted every such partial request too.

## 6. Against the fake model

### 6.1 Per family, baseline next to the board (baseline: observed host (2026-12-16); board: observed (rpi5, 2026-12-17))

| family | frames | baseline structural | baseline full | board plain | board comp |
| --- | --- | --- | --- | --- | --- |
| alpha0 | 45 | both-accept 43, both-reject 2 | same | same-split 27, timeout 18 | same-split 23, timeout 22 |
| fill | 15 | both-accept 13, both-reject 2 | same | same-split 5, timeout 10 | same-split 3, timeout 12 |
| fmt | 64 | both-accept 64 | same | same-split 18, advise-skipped 30, liftoff-skipped 16 | same |
| rand | 200 | both-accept 28, both-reject 14, liftoff-only 66, timeout 92 | both-accept 28, both-reject 93, timeout 79 | same-split 4, liftoff-more-planes 16, advise-skipped 15, liftoff-skipped 97, timeout 68 | same-split 3, liftoff-more-planes 9, advise-skipped 3, liftoff-skipped 97, timeout 88 |
| scale | 12 | liftoff-only 12 | both-reject 12 | liftoff-more-planes 12 | liftoff-more-planes 11, timeout 1 |
| tie | 12 | both-accept 12 | same | same-split 12 | same-split 6, timeout 6 |
| zperm | 500 | both-accept 247, both-reject 57, timeout 196 | same | same-split 74, timeout 426 | same-split 10, timeout 490 |
| timeouts | | 288 (1000 ms budget) | 275 | **522** (50 ms bound) | **619** |

The fake classes (`both-accept`, ...) and the board classes (`same-split`, ...) are different scales: the fake one compares the Rust core with libliftoff on the model, the board one Rust `advise` with libliftoff on the device. They are read side by side, not as equal words. The host budget (1000 ms) and the board bound (50 ms) differ by a factor of 20, so the timeout rows are not comparable as counts.

### 6.2 Per frame, joined with a host fake rerun (observed host (2026-12-17) and observed (rpi5, 2026-12-17))

The baseline keeps no per-frame classes, so the fake model was rerun per chunk on this session's host (`fake-pred-counts/`). Its totals differ from the baseline because host timeouts depend on host speed (the baseline's §7): structural `both-accept` 396, `both-reject` 63, `liftoff-only` 58, `not-compared(timeout:liftoff)` 331; full 406, 143, 299 (baseline: 407/75/78/288 and 407/166/275). The full join is in `fake-join.md`; `scripts/liftoff-sweep-vs-fake.py` output (with `real`'s own classes, no timeout class) is in `vs-fake-*.md`.

Plain pass against the rerun, setting `full`:

| board plain \ fake full | `both-accept` | `both-reject` | `not-compared(timeout:liftoff)` | total |
| --- | --- | --- | --- | --- |
| `same-split` | 140 | | | 140 |
| `liftoff-more-planes` | 5 | 23 | | 28 |
| `not-compared(advise-skipped)` | 39 | 6 | | 45 |
| `not-compared(liftoff-skipped)` | 20 | 30 | 63 | 113 |
| `liftoff-timeout` | 202 | 84 | 236 | 522 |
| total | 406 | 143 | 299 | 848 |

Comp pass against the rerun, setting `full`: `same-split` 63 all fake `both-accept`; `liftoff-more-planes` 20 = 2 `both-accept` + 18 `both-reject`; `liftoff-timeout` 619 = 288 `both-accept` + 95 `both-reject` + 236 host timeouts (`fake-join.md`).

Readings:
- **Every board `same-split` frame (140 plain, 63 comp) is a fake `both-accept`** in both settings (observed). No compared board frame contradicts the model's acceptance.
- **`scale` (12): board `liftoff-more-planes`, fake structural `liftoff-only`, full `both-reject`**, as the baseline's §6 predicted (inferred there): the `real` header has `scaling=...=none` for every plane, so the Rust planners refuse any scaled layer statically, while libliftoff places it and the kernel accepts the `TEST_ONLY` (observed).
- **`rand` `liftoff-more-planes`**: in `full` 23 of the 28 plain `liftoff-more-planes` frames are fake `both-reject` (structural: `liftoff-only`), the same shape as `scale`; **5 are fake `both-accept`**, frames where the Rust side reports a static `TRANSFORM` blocker but libliftoff places the layer and the kernel accepts. Why `real` refuses a transform there was not investigated (lead, §9).
- **Timeouts**: all 236 host timeouts that libliftoff searched on the board are board timeouts too, plus 286 frames the host compared (plain). The board bound is 20 times shorter than the host budget, so this says nothing about speed (inferred).

## 7. Against the 35-frame pages of 2026-12-15

| | 35-frame plain (observed (rpi5, 2026-12-15)) | 35-frame comp, 60 s bound (observed (rpi5, 2026-12-15)) | sweep plain, 50 ms bound (observed (rpi5, 2026-12-17)) | sweep comp, 50 ms bound (observed (rpi5, 2026-12-17)) |
| --- | --- | --- | --- | --- |
| frames | 35 | 35 | 848 | 848 |
| `same-split` | 30 | 28 | 140 | 63 |
| `liftoff-more-planes` | 4 (22, 23, 25, 28) | 4 | 28 | 20 |
| `advise-more-planes` | 0 | 2 (16: timeout; 24) | 0 outside timeouts | 0 outside timeouts |
| `not-compared(liftoff-skipped)` | 1 (frame 29) | 1 | 113 | 113 |
| `not-compared(advise-skipped)` | 0 | 0 | 45 | 33 |
| `liftoff-timeout` | 0 | 1 (frame 16) | 522 | 619 |
| kernel refusal of a final request | none | none | none | none |

- **Same shapes** (observed on both dates): scaled layers give `liftoff-more-planes` (frames 22, 23, 28 there; `scale` and most `rand` ones here); unsupported formats give `liftoff-skipped` (frame 29 there; 113 here); no kernel refusal of a final request on either page; CRTC 94 active and no modeset on both. The 35-frame page has no `advise-skipped` frame; the generated `fmt` and `rand` families use formats the Rust side cannot make as dumb buffers (§4.5).
- **Layer count and the bound.** On the 35-frame page (plain, 60 s bound) libliftoff took 8.4 ms for frame 13 (4 layers), 92 ms for frame 14 (5 layers), 1.36 s for frame 15 (6 layers) and 19.1 s for frame 16 (7 layers) (observed (rpi5, 2026-12-15)). With a 50 ms bound the first plain sweep timeouts at 5 layers fit that growth (inferred). The comp search is 13 to 92 times longer per frame on the 35-frame page (observed (rpi5, 2026-12-15)), which fits comp timeouts from 3 layers here (inferred).
- **The frame-16 lesson.** On 2026-12-15 frame 16 in comp stopped at 60 s with `6/7`, layer 0 composed, `comp=83`, class `advise-more-planes`; with an 1800 s bound it finished in 647 s with `7/7`, `comp=-`, `same-split` (the comp-timeout page, observed (rpi5, 2026-12-15)). Here **every comp timeout frame, and only those, has `comp=83`** (619; the other 229 frames have `comp=-`), and on 532 of them advise placed exactly one layer more than libliftoff, the same shape. That is why they are counted as `liftoff-timeout` and not as `advise-more-planes`. No longer bound was run here; which of them would end as `same-split` is not measured.

## 8. Limits (2026-12-17)

- One board, one kernel, one boot; synthetic generated frames on the 2026-11-28 topology record; `--iterations 1`.
- 522 (plain) and 619 (comp) frames are not compared because of the 50 ms bound; nothing is said about libliftoff's answer for them. The bound was chosen to keep the run short and bounded; a larger bound (the cancelled attempt's 1 s, or the 60 s default) was not run in this item.
- 158 (plain) and 146 (comp) frames are not compared because a side skipped them (format, buffer).
- The per-frame fake join uses a host rerun whose timeout counts differ from the baseline's (331 / 299 against 288 / 275); it was not checked frame by frame against the baseline.
- No timing claim: `apply_ns` is used only against the bound; the board ran unpinned on `ondemand` (`run-*/before.txt`: 1600 MHz before plain, 2400 MHz before comp).
- No `--verbose`, no display output, nothing committed to the display, no modeset.
- No M1, M2 or M3 claim; no milestone is claimed.

## 9. Leads (not done here, 2026-12-17)

- `rand` frames with a transform: the Rust planners report a static `TRANSFORM` blocker where the fake model and libliftoff place the layer and the vc4 kernel accepts libliftoff's `TEST_ONLY` (5 plain frames). Check how `real` reads the rotation property of the vc4 planes.
- The formats the Rust side cannot allocate as dumb buffers (§4.5) leave 30 `fmt` frames uncompared on this board.
- A run with a larger `--timeout-ns` (for example 1 s) on the `zperm` chunks would turn many of the 426 / 490 timeout frames into compared frames.
