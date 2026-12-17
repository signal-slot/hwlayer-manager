# Generated sweep frames on a real kernel: STM32MP257F-DK (ST LTDC), TEST_ONLY, `liftoff-modeset on` + `liftoff-composition-layer on`, bounded run, 2026-12-16 plan item (run 2026-12-17 UTC)

This page submits the 376 generated sweep frames of `tools/liftoff-crosscheck/topologies/stm32mp257f-dk.xcheck` to the STM32MP257F-DK, `TEST_ONLY` only, through libliftoff's own allocation (`driver_real`, libliftoff `c4226a7`) and the two Rust planners of `liftoff-crosscheck real` (`composition_core::advise`; `planner::plan` + `Engine::validate`).
It closes, for this board, the WP5-04 item "the generated frames on a board" (`docs/open-issues.md`; `liftoff-board-comparison-2026-12-03.md` §3): every earlier run on this board used the 35 hand-made frames ([`liftoff-board-stm32mp257f-dk-2026-12-15.md`](liftoff-board-stm32mp257f-dk-2026-12-15.md), [`liftoff-board-stm32mp257f-dk-premul-2026-12-15.md`](liftoff-board-stm32mp257f-dk-premul-2026-12-15.md)).
It replaces an earlier attempt of this plan item on this board that was cancelled after hanging for more than 8 hours; nothing of that attempt was kept (read from the plan, not observed here).

**It is portability evidence outside milestones M1-M3. No milestone and no hardware milestone is claimed, and there is no timing claim.** Only `TEST_ONLY` commits were sent (with `DRM_MODE_ATOMIC_ALLOW_MODESET` from `liftoff-modeset on`); nothing was committed to the display by the two programs. No picture was captured or looked at.

The page file name carries the plan date 2026-12-16; the board run took place on 2026-12-17 (host UTC, `header.txt`), so board observations are tagged **observed (stm32mp257f-dk, 2026-12-17)**. The board clock read 2026-12-14, so the `date` line of every `result.txt` says 2026-12-14 (it runs behind, as on the 2026-12-15 pages). Other tags: **read from source** (read in the file named), **inferred** (own conclusion, not run), **observed host (2026-12-17)** (a host step of this page).

**Result in short** (observed (stm32mp257f-dk, 2026-12-17)): all 11 chunks ran to the end, `restore: ok` and `run: ok`; no chunk hit the wall-clock limit, no frame hit the 50 ms libliftoff timeout (largest `apply_ns` 21.16 ms, zperm.0066), no chunk was left unrun. The kernel refused **no** libliftoff final request (0 of 338) and **no** `Engine::validate` request (0 of 95); it refused **one** `advise` request (rand.0145, `EINVAL,EINVAL`, a 4x-upscaled NV12 layer, the same kind of refusal as frame 28 `combo-nv12-upscale-2x` of the 35-frame pages). Classes: `same-split` 206, `advise-more-planes` 12, `liftoff-more-planes` 9, `not-compared` 149 (buffer allocation gaps of either program), `liftoff-timeout` 0.

Raw files are in [`liftoff-board-sweep-stm32mp257f-dk-2026-12-16/`](liftoff-board-sweep-stm32mp257f-dk-2026-12-16/):
- `modeset-comp/`: one directory per chunk file with the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err`, `header.txt`, `summary.txt`); `sweep-stdout.txt` and `sweep-stderr.txt` (everything `scripts/liftoff-board-sweep.sh` and the per-chunk wrapper printed; stderr is empty); `analysis.txt` (the counts of §4, from `analyse.py.txt`); `real-table-summary.md` (`scripts/liftoff-real-table.py --summary`);
- `vs-fake-full.md` and `vs-fake-structural.md`: `scripts/liftoff-sweep-vs-fake.py` for both fake-model settings (§5);
- `sha256-generated.txt` (the 11 generated chunk files, equal to the host baseline) and `sha256-modeset-comp.txt` (the 11 opt-in copies that were submitted); the frame files themselves are not committed;
- `binaries.sha256.txt`; `board-state.txt` (step 0 and step 4 restore checks);
- `chunk-run.sh.txt` (the per-chunk wall-clock wrapper given to the batch runner as `LIFTOFF_BOARD_RUN`, task scratch, not a repository script; its one host path is replaced) and `analyse.py.txt` (the host count script).

The runner's fetched files went through its own `scripts/redact-board-log.sh` pass; `scripts/check-no-board-secrets.sh` and `scripts/check-no-farm-ids.sh` were run over the page and the raw directory (§9).

## 1. Versions and setup (observed (stm32mp257f-dk, 2026-12-17) unless tagged)

| Item | Value |
| --- | --- |
| Board | STM32MP257F-DK, OpenSTLinux Starter Package (st-image-weston) on the microSD, as leased; the board of the 2026-12-15 pages |
| Kernel | `6.6.129` (`header.txt`), the kernel of the 2026-12-15 pages |
| DRM device | `/dev/dri/card0`, `stm` 1.0.0 (`driver.err`) |
| Blend enum from the device | `opaque=2 premul=0 coverage=1` kernel defaults (`driver.err`): no plane has the `pixel blend mode` property, as on 2026-12-15 |
| Output | `card0-HDMI-A-1` connected, first mode `1920x1080`, CRTC 41; with Weston stopped the CRTC has no mode, so `liftoff-modeset on` was used (as on 2026-12-15) and `driver.err` prints `TEST_ONLY modeset of CRTC 41 to connector 32 mode 1920x1080` per asked frame |
| `real` header | `profile=Generic scaling=34=up:0xffffffff/down:0x10000,42=up:0xffffffff/down:0x10000,49=none`; `device-outputs: 41`; `device-planes: 34,42,49` (as on 2026-12-15) |
| libliftoff | pin `c4226a7` (`c4226a79b7a52f59bb51789b1eda112658609125`) |
| Driver build | `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64: Ubuntu clang 18.1.3, GNU ld from the bootstrapped `binutils-aarch64-linux-gnu 2.44-3`, Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, libdrm `libdrm-2.4.123` (`25dec5b9`) compiled in (the build's `versions` file, observed host (2026-12-17)) |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`: `aarch64-unknown-linux-musl`, release, statically linked (`file`, observed host (2026-12-17)) |
| Binary hashes | `driver_real` `8ca58778130b...`, `liftoff-crosscheck` `dd8d25f6a94e...` (full values in `binaries.sha256.txt`) |
| Repository commit | `84654688746d` (binaries and frames made from it) |
| Runner | `scripts/liftoff-board-sweep.sh` with `LIFTOFF_BOARD_RUN=chunk-run.sh` (one `scripts/liftoff-board-run.sh` call per chunk file inside the wall-clock wrapper of §3), root login so no `BOARD_SUDO`, `--device /dev/dri/card0`, `--iterations 1`, `--display-unit weston-graphical-session`, `--timeout-ns 50000000` |
| `header.txt` | `ITERATIONS 1`, `timeout_ns=50000000` in all 11 chunk runs |
| Board reset | **not used**; the board answered over ssh the whole session |

**Why `--timeout-ns 50000000` (50 ms).** The plan item asks for about 50 ms unless the latest page of this board suggests otherwise. The largest libliftoff `apply_ns` on the 2026-12-15 modeset page was 1.28 ms (`modeset/liftoff.out` of that page, observed (stm32mp257f-dk, 2026-12-15)), and LTDC has only 3 planes, so 50 ms leaves a wide margin (inferred). It is about 20 times shorter than the 1 s used on the Pi 4 sweep page.

**Why `--display-unit weston-graphical-session`.** The 2026-12-15 pages stopped `display-manager`, `weston-graphical-session` and `seatd-weston` with `scripts/display-guard.sh` and passed `--display-unit display-manager`. On this board `display-manager.service` is a systemd alias of `weston-graphical-session.service` (`systemctl show -p Id,Names display-manager`: `Id=weston-graphical-session.service`, observed (stm32mp257f-dk, 2026-12-17)). This run let the runner stop and restart only that unit per chunk; `seatd-weston` stayed up. Stopping Weston was enough for `driver_real` to become DRM master: every chunk printed `STEP driver_real exit=0`.

**Opt-ins.** The latest pages of this board (2026-12-15, `modeset+comp` and `premul+comp`) used `liftoff-modeset on` and `liftoff-composition-layer on`. Both were inserted into a copy of each chunk with `scripts/liftoff-frame-variant.sh --comp --modeset` (one comment line, then the two directives right after `origin` and before the first `frame`, each once; the frames and topology are unchanged). Only one run was made (no plain pass): the plain pass would give `skipped:crtc-inactive` on every frame, as the 2026-12-15 `plain` run did (inferred from that page).

## 2. Frames: regeneration and sha256 check (observed host (2026-12-17))

The frames were regenerated at commit `84654688746d` into `$TMPDIR`, outside the repository, with the defaults of [`liftoff-sweep-baseline-rk-stm-2026-12-16.md`](liftoff-sweep-baseline-rk-stm-2026-12-16.md) §1 (`DEFAULT_SEED`, `DEFAULT_SAMPLES`, `--frame-budget-ms 1000`; generator header `GEN_VERSION=1 seed=0x5eed11f70ffc4226 samples=200 edge=off`):

```
tools/liftoff-crosscheck/target/release/liftoff-crosscheck sweep \
    tools/liftoff-crosscheck/topologies/stm32mp257f-dk.xcheck \
    --driver /bin/false --out $TMPDIR/sweep --frame-budget-ms 1000
```

`sweep` writes every chunk file before the comparison starts, so a failing driver is enough to get the files (as on the Pi 4 sweep page; the fake-model prediction was made separately, §5).

Check against the baseline's §4 table:
- `sha256sum -c` of the 11 chunk files: **11 of 11 `OK`** (`sha256-generated.txt`).
- `grep -c '^frame '` per file equals the baseline on every file: alpha0.00 15, fill.00 5, fmt.00 48, rand.00 51, rand.01 46, rand.02 47, rand.03 47, rand.04 9, scale.00 12, tie.00 12, zperm.00 84; 376 frames in total.
- All layers are `blend=premul` (1239 layer lines), all buffers linear (modifier `0x0`). Transforms over the layers: `normal` 1076, `rot90` 27, `rot180` 24, `rot270` 26, `flip_h` 23, `flip_v` 30 (counted in the files).

## 3. Session, bounds, display state and verdict lines (2026-12-17)

**Step 0, restore first** (observed (stm32mp257f-dk, 2026-12-17), `board-state.txt`): no `liftoff-crosscheck`, `driver_real` or `real` process was left from the cancelled attempt, so nothing was killed. `display-manager` (= `weston-graphical-session`) and `seatd-weston` were `active`, three Weston processes ran, `card0-HDMI-A-1` was `connected`, `enabled`, `1920x1080`; no `/tmp/liftoff-board.*` or `/tmp/guard.*` directory. Nothing had to be started.

**Bounds of the run** (the wrapper `chunk-run.sh.txt`):
- per-frame libliftoff limit: `--timeout-ns 50000000` passed to `driver_real`;
- host wall-clock limit per chunk: `timeout -k 30 600` around `scripts/liftoff-board-run.sh`;
- board-side limit per chunk: a watchdog started over ssh before each chunk (`sleep 570`, then `pkill` of `./driver_real --device` and `./liftoff-crosscheck real`), killed after the chunk;
- total cap: no new chunk after 90 minutes from the first;
- a chunk that hits a wall-clock limit is killed, the board is cleaned up (leftover processes, work directory, unit `active`), it is recorded as an observed timeout finding with the last frame reached, and the next chunk runs.

**Run.** Host 2026-12-17 23:22:28Z to 23:25:31Z, about 3 minutes for all 11 chunks (wrapper lines `WRAP: ... wall=14 s` to `wall=22 s` per chunk, observed (stm32mp257f-dk, 2026-12-17); these are wall times of the whole runner call including copies and the Weston stop/start, not a benchmark).
Every chunk printed `UNIT weston-graphical-session.service: active before the run`, `STEP driver_real exit=0`, `STEP liftoff-crosscheck exit=0`, `UNIT weston-graphical-session.service: active again` and `CLEANUP: board work directory removed`. No watchdog fired (no `WRAP-BOARD-WATCHDOG` line), no wrapper timeout line, `sweep-stderr.txt` is empty and every `crosscheck.err` is empty.

**Timeout findings: none.** No chunk hit the 600 s host limit or the 570 s board limit; no chunk was left unrun by the 90-minute cap.

| chunk | frames | runner wall (2026-12-17) | timeout finding | not run |
| --- | --- | --- | --- | --- |
| alpha0.00 | 15 | 14 s | none | no |
| fill.00 | 5 | 14 s | none | no |
| fmt.00 | 48 | 18 s | none | no |
| rand.00 | 51 | 18 s | none | no |
| rand.01 | 46 | 17 s | none | no |
| rand.02 | 47 | 17 s | none | no |
| rand.03 | 47 | 18 s | none | no |
| rand.04 | 9 | 14 s | none | no |
| scale.00 | 12 | 14 s | none | no |
| tie.00 | 12 | 14 s | none | no |
| zperm.00 | 84 | 22 s | none | no |

**The batch wrapper's verdicts**, verbatim from `modeset-comp/sweep-stdout.txt` (wrapper exit status 0):

```
== verdicts
chunk stm32mp257f-dk.observed.alpha0.00: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.fill.00: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.fmt.00: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.rand.00: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.rand.01: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.rand.02: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.rand.03: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.rand.04: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.scale.00: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.tie.00: restore: ok run: ok exit: 0
chunk stm32mp257f-dk.observed.zperm.00: restore: ok run: ok exit: 0
restore: ok
run: ok
```

One chunk call, verbatim (`zperm.00`):

```
== chunk stm32mp257f-dk.observed.zperm.00
SESSION start=2026-12-17 23:25Z (host UTC) kernel=6.6.129 device=/dev/dri/card0 iterations=1
DISPLAY-ACTIVE-UNITS: display-manager.service weston-graphical-session.service seatd-weston.service
UNIT weston-graphical-session.service: active before the run
mode card0-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 84 frames, 1 iterations, driver stm, result in result.txt
classes: same-split=84
STEP liftoff-crosscheck exit=0
UNIT weston-graphical-session.service: active again
CLEANUP: board work directory removed
restore: ok
run: ok
WRAP: stm32mp257f-dk.observed.zperm.00 runner exit=0 wall=22 s
```

**Step 4, final restore** (observed (stm32mp257f-dk, 2026-12-17), `board-state.txt`): no `driver_real`, `liftoff-crosscheck` or watchdog process; `display-manager` (= `weston-graphical-session`) `active`, `seatd-weston` `active`, Weston running again (new PID, started by the runner after the last chunk); `card0-HDMI-A-1` `connected`, `enabled`, `1920x1080`; no `/tmp/liftoff-board.*` and no watchdog file; no reboot (uptime continued). The board was not reset, no module was loaded and no DRM, udev, seat or boot configuration was changed.

restore: ok

## 4. Results (observed (stm32mp257f-dk, 2026-12-17))

Classes are the `class=` of `result.txt` (`real.rs` `classify`, which compares `advise` with libliftoff and does not read `apply_ns`, read from source; baseline §6). As the baseline recommends, a compared frame whose `liftoff_apply_ns >= 50000000` (the `--timeout-ns` passed) would be counted as **`liftoff-timeout`** instead of its class. **No frame qualified**: the largest `liftoff_apply_ns` was 21162725 ns (zperm.0066), so the counts below equal the classes `real` printed.

### 4.1 Class counts per family, `advise` against libliftoff (observed (stm32mp257f-dk, 2026-12-17))

From `scripts/liftoff-real-table.py --summary` (`modeset-comp/real-table-summary.md`) and `analysis.txt`; one run, `modeset+comp`, 376 frames:

| family | frames | `same-split` | `advise-more-planes` | `liftoff-more-planes` | `liftoff-timeout` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| alpha0 | 15 | 15 | 0 | 0 | 0 | 0 | 0 |
| fill | 5 | 5 | 0 | 0 | 0 | 0 | 0 |
| fmt | 48 | 14 | 0 | 0 | 0 | 30 | 4 |
| rand | 200 | 68 | 10 | 9 | 0 | 81 | 32 |
| scale | 12 | 8 | 2 | 0 | 0 | 0 | 2 |
| tie | 12 | 12 | 0 | 0 | 0 | 0 | 0 |
| zperm | 84 | 84 | 0 | 0 | 0 | 0 | 0 |
| **total** | **376** | **206** | **12** | **9** | **0** | **111** | **38** |

libliftoff column (`liftoff.out`): `accept` 338, `skipped:unsupported-format` 23, `skipped:addfb-EINVAL` 12, `skipped:dumb-ENOMEM` 3, `reject:*` 0, `skipped:crtc-inactive` 0. Of the 338 accepts libliftoff placed every layer on 144, some layers on 176 and none on 18; it used the composition layer (`comp=34`, the primary plane) on 181 frames, the frames with a composed layer.
Rust side: `advise` ran on 227 frames (95 with every layer placed); `planner::plan` refused 132 frames statically (`NoPlane{...;reasons:IN_USE}` 116, `SCALING` 8, `TRANSFORM` 4, `SCALING|TRANSFORM` 4), so `Engine::validate` sent a `TEST_ONLY` request on 95 frames.

### 4.2 Kernel refusals of each planner's final request (observed (stm32mp257f-dk, 2026-12-17))

The Rust planners (`real`) and libliftoff, counting only the final `TEST_ONLY` request each sent to the kernel:

| planner | final requests sent | kernel refusals | frames |
| --- | --- | --- | --- |
| `advise` (`advise_refusals`) | 227 | **1** | rand.0145: `EINVAL,EINVAL` |
| `Engine::validate` (`engine_refusals`) | 95 | **0** | - |
| libliftoff final `TEST_ONLY` (`liftoff=reject`) | 338 | **0** | - |

- **rand.0145** (4 layers): layer 2 is a 160x90 NV12 buffer scaled 4x to 640x360. `advise` tried it on a plane, the kernel answered `EINVAL` twice, and `advise` composed it (`advise_blockers=...2:Backend`) and ended with 1 of 4 layers on plane 42, `accept`. libliftoff also placed 1 of 4 (on plane 49) and the frame is `same-split`. This is the refusal the 35-frame pages saw on frame 28 `combo-nv12-upscale-2x` (4 `EINVAL` for `advise`, observed (stm32mp257f-dk, 2026-12-15)); now seen on a generated frame too.
- The `engine plan/validate` rows of `real-table-summary.md` (132 frames, `NoPlane{...}`) are the static planner's own refusals; no `TEST_ONLY` was sent for them (`plan=reject` equals `engine=reject` on each), so they are not kernel refusals (read from `result.txt`).
- **Buffer set-up refusals (not a planner's request).** 15 frames could not be set up on the device by `driver_real`, and are `not-compared(liftoff-skipped)`:
  - `skipped:addfb-EINVAL` on 12 `rand` frames (0046, 0052, 0064, 0089, 0107, 0109, 0120, 0146, 0170, 0181, 0182, 0184). Each has a buffer 2560 or more pixels wide (2560x1440, 2564x1444, 3840x2160, 7680x4320). The ST `drv.c` sets `mode_config.max_width/height` to `STM_MAX_FB_WIDTH/HEIGHT` 2048 (read from source in [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md), "Framebuffer size cap"), so `ADDFB2` refusing these is the expected framebuffer cap (inferred). The topology says `max_source=none` for every plane, so the fake model does not know this cap.
  - `skipped:dumb-ENOMEM` on 3 frames (scale.0004, scale.0010, rand.0019): each has a 7680x4320 AR24 buffer (about 132 MB). The dumb buffer allocation failed with `ENOMEM`; that the contiguous memory pool is too small for it is inferred, not checked.
  - `real` hit the same two limits on its side (`buffer N not made: Invalid argument` 6 times, `Out of memory` 2 times, and `framebuffer: Invalid argument` once for an NV12 buffer, `result.txt` notes).

### 4.3 Where the classes come from (observed (stm32mp257f-dk, 2026-12-17); causes marked)

- **`alpha0`, `fill`, `tie`, `zperm` (116 frames): all `same-split`.** With the composition layer on plane 34, frames with more layers than the 3 planes are accepted by both sides with the same number of placed layers; the kernel accepted every request.
- **`fmt` and `rand` not-compared (149 frames), harness gaps, not kernel answers:**
  - `not-compared(advise-skipped)` 111: `real` noted `buffer N not made: unsupported dumb buffer format` for AR12, AR15, BA24, BG16, BG24, BX24, RA24, RG24, RX24, UYVY, VYUY, XR12, XR15, YUYV and YVYU, which `driver_real` made and libliftoff placed (counted over the `result.txt` notes and the chunk files). In `fmt` that is 30 of 48 frames.
  - `not-compared(liftoff-skipped)` 38: `skipped:unsupported-format` 23 (YU12 and YV12, three-plane YUV, which neither program makes; the baseline §7 predicted exactly 23 such frames, fmt 4 and rand 19), plus the 15 buffer set-up refusals of §4.2.
  - So of the 48 `fmt` frames only 14 were compared, all `same-split`.
- **`advise-more-planes` 12 (rand 10, scale 2).** `advise` placed one layer more than libliftoff. On scale.0008, scale.0009, rand.0118 and rand.0188, `advise` put the unscaled layer on plane 34 and composed the scaled one, while libliftoff composed every layer and put its composition buffer on 34 (`placed=0/2 ... comp=34`); on the other eight, `advise` used 2 planes and libliftoff 1 plus the composition layer. Both answers were accepted by the kernel. Why libliftoff's search prefers to give plane 34 to the composition layer here is **not checked** (lead L-3).
- **`liftoff-more-planes` 9 (rand).** `advise` refused a layer with `Static(TRANSFORM)` or `Static(SCALING|TRANSFORM)` that libliftoff placed and the kernel accepted. Examples: rand.0126, one 1920x1080 XR24 layer with `transform=flip_v`, libliftoff `placed=1/1` on plane 34, `accept`; rand.0179, a `flip_h` AR24 layer on plane 42; rand.0005, a 2x-scaled `flip_v` AR24 layer on plane 34, and rand.0171 a `rot180` layer on plane 34. The topology lists `flip_h` and `flip_v` for all three planes and `rot180` for plane 34. Why `advise` refuses these statically is **not checked** (lead L-1; the Pi 4 sweep page has the same lead for `flip_v`). A `TEST_ONLY` accept says nothing about the picture.

## 5. The fake model's prediction next to the board (read from the host files; board observed (stm32mp257f-dk, 2026-12-17))

The per-frame prediction is the stdout of `liftoff-crosscheck run <chunk> --driver <fake driver>` for each of the 11 generated chunk files (unchanged, without the opt-ins: the fake model has no composition-layer or modeset directive), made with the fake driver of `tools/liftoff-crosscheck/build-liftoff.sh` (libliftoff `c4226a7` on the fake libdrm), observed host (2026-12-17). Its per-family counts equal the baseline's §5 for both settings (full: alpha0 a13 r2, fill a3 r2, fmt a48, rand a66 r129 c5, scale a6 r6, tie a8 r4, zperm a16 r68). `scripts/liftoff-sweep-vs-fake.py` joined 376 board frames with 376 predictions (`vs-fake-full.md`, `vs-fake-structural.md`).

Setting `full`, predicted class (rows) against board class (`vs-fake-full.md`):

| family | predicted `both-accept` on the board | predicted `both-reject` on the board | predicted `core-only` on the board |
| --- | --- | --- | --- |
| alpha0 | 13: same-split 13 | 2: same-split 2 | - |
| fill | 3: same-split 3 | 2: same-split 2 | - |
| fmt | 48: same-split 14, advise-skipped 30, liftoff-skipped 4 | - | - |
| rand | 66: same-split 35, liftoff-more-planes 4, advise-skipped 25, liftoff-skipped 2 | 129: same-split 31, advise-more-planes 10, liftoff-more-planes 5, advise-skipped 53, liftoff-skipped 30 | 5: same-split 2, advise-skipped 3 |
| scale | 6: same-split 6 | 6: same-split 2, advise-more-planes 2, liftoff-skipped 2 | - |
| tie | 8: same-split 8 | 4: same-split 4 | - |
| zperm | 16: same-split 16 | 68: same-split 68 | - |

Reading:
- **Every frame the fake model predicts `both-accept` and that the board compared is accepted by both sides on the board** (same-split or *-more-planes; 0 refusals). No predicted accept turned into a kernel refusal.
- **Predicted `both-reject` became accepts on the board** on every compared frame (alpha0 2, fill 2, tie 4, zperm 68, rand 46, scale 4). The cause is the opt-in, not the kernel (inferred): the fake run has no composition layer, so a frame with more layers than planes is rejected by both sides on the host; on the board `liftoff-composition-layer on` and `advise`'s own composition target let both sides compose the rest. `liftoff-sweep-vs-fake.py` therefore lists 277 frames whose coarse group differs; 149 of them are the not-compared frames, 126 are these predicted-reject frames that the board accepted, and 2 are predicted `core-only` frames that the board compared as `same-split`.
- **`scale`.** The fake `full` setting rejects 6 scale frames, `structural` lists them as `liftoff-only`; on the board 2 are `advise-more-planes`, 2 `same-split` and 2 not compared (7680x4320 buffers). The predicted refusal of the scaled layers did not occur on this kernel for the frames that could be set up.
- **Not predicted by the fake model:** the 2048 framebuffer cap (12 frames) and the `ENOMEM` on 7680x4320 buffers (3), because the topology has `max_source=none` and the fake libdrm allocates anything; the `real` format gap (111 frames).
- **Timeouts:** neither the fake run (baseline §5: none at 1000 ms) nor the board (none at 50 ms) had one.

## 6. Comparison with the 35-frame pages of this board (2026-12-15)

Against [`liftoff-board-stm32mp257f-dk-2026-12-15.md`](liftoff-board-stm32mp257f-dk-2026-12-15.md) (`modeset` and `modeset+comp` runs) and [`liftoff-board-stm32mp257f-dk-premul-2026-12-15.md`](liftoff-board-stm32mp257f-dk-premul-2026-12-15.md) (`premul+comp`), both observed (stm32mp257f-dk, 2026-12-15); this run observed (stm32mp257f-dk, 2026-12-17):

| | 35 frames `modeset+comp` (2026-12-15) | 35 frames `premul+comp` (2026-12-15) | 376 generated frames `modeset+comp` (2026-12-17) |
| --- | --- | --- | --- |
| board, kernel, device | DK, `6.6.129`, `card0` stm | same | same |
| layer blend | mixed (opaque, coverage, premul) | all `premul` | all `premul` (generator) |
| libliftoff timeout | driver default (60 s) | driver default | 50 ms |
| iterations | 100 | 100 | 1 |
| `same-split` | 0 | 30 | 206 |
| `advise-more-planes` | 34 | 3 | 12 |
| `liftoff-more-planes` | 0 | 1 | 9 |
| `not-compared` | 1 (frame 29) | 1 (frame 29) | 149 |
| `liftoff-timeout` | not counted | not counted | 0 |
| libliftoff `reject` | 0 | 0 | 0 of 338 |
| kernel refusal of a Rust final request | `advise` and engine on frame 28 (NV12 2x upscale) | as `modeset+comp` | `advise` on rand.0145 (NV12 4x upscale); engine 0 |
| composition layer | plane 34 | plane 34 | plane 34 (181 frames) |

What holds from the 35 frames (observed on both dates):
- **libliftoff's `TEST_ONLY` requests are never refused** by this kernel with `liftoff-modeset on`, now over 338 generated frames instead of 34.
- **An upscaled NV12 layer is refused** by the kernel when `advise` tries it on a plane (frame 28 on 2026-12-15, rand.0145 here).
- **The composition layer goes to the primary plane 34.**
- **With all layers `premul`, libliftoff places layers on several planes** (the premul page's main result): here it placed every layer on 144 frames, up to 3 layers. The 32 `placed=0` frames of the mixed-blend `modeset` run have no counterpart, because the generator writes `blend=premul` on every layer (inferred from §2).

What is new with the generated frames:
- **The 2048 framebuffer cap and a memory limit** stop 15 frames before any planner runs; the 35-frame file had no buffer above 1920x1080 wide.
- **Pixel formats:** 15 formats that `driver_real` makes and `real` cannot (111 frames not compared), and YU12 / YV12 that neither makes (23 frames); the 35-frame file had only one unsupported fourcc (frame 29).
- **Reflections and `rot180`:** `advise` refuses them statically while libliftoff places them and the kernel accepts (9 `liftoff-more-planes` frames); the 35-frame pages had no such class on this board (the premul page's 1 `liftoff-more-planes` frame aside, which was not looked at here).
- **No libliftoff timeout** at 50 ms over 338 searches on 3 planes.

## 7. Leads for the planner (from the run of 2026-12-17, not done here)

- **L-1** `advise` refuses `flip_h`, `flip_v` and `rot180` layers statically (`Static(TRANSFORM)`) on planes whose topology line lists them, and the kernel accepts libliftoff's placement (rand.0005, 0126, 0171, 0179 and others). The rule behind `Static(TRANSFORM)` was not read. Same lead as L-1 of the Pi 4 sweep page.
- **L-2** `real` cannot make dumb buffers for 15 formats that `driver_real` makes on the same device (§4.3); 111 of 376 frames are not compared until that is aligned.
- **L-3** With the composition layer on, libliftoff sometimes composes every layer and keeps plane 34 for the composition buffer where `advise` places one layer on 34 (scale.0008/0009, rand.0118/0188); not looked at.
- **L-4** The topology's `max_source=none` misses the 2048x2048 framebuffer cap of `drv.c`; a `max_source` (or a framebuffer limit) in `topologies/stm32mp257f-dk.xcheck` would let the fake model and the generator see it. Not changed here (tools are out of scope for this item).

## 8. Limits of this run (2026-12-17)

- One run, one setting (`modeset+comp`), one boot of one board. Assignments and verdicts are observations of this kernel only.
- `--iterations 1`: no figure on this page is a WP5-06 timing measurement; the per-chunk wall times and the largest `apply_ns` are given only to show that the bounds were not reached (not measured as a benchmark).
- No picture was checked; a `TEST_ONLY` accept is not a picture.
- The frame shapes are synthetic, on an observed topology; this is not a compositor workload.

## 9. Method (2026-12-17)

The ssh destination is written `<board>`; host paths are under `$TMPDIR`.

```
# host
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh           # -> liftoff-real-driver, copied as BIN/driver_real
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml   # -> BIN/liftoff-crosscheck
(cd tools/liftoff-crosscheck && cargo build --release)           # host binary for the generation
liftoff-crosscheck sweep topologies/stm32mp257f-dk.xcheck --driver /bin/false --out $TMPDIR/sweep --frame-budget-ms 1000
sha256sum -c (baseline §4)                                        # 11 OK; grep -c '^frame ' equal
for f in $TMPDIR/sweep/stm32mp257f-dk/*.xcheck; do
    scripts/liftoff-frame-variant.sh --comp --modeset $f $TMPDIR/sweep-mc/stm32mp257f-dk/$(basename $f); done
# board, step 0: leftover processes, unit states, connector, /tmp (board-state.txt)
START_FILE=... BOARD_SSH=<board> LIFTOFF_BOARD_RUN=chunk-run.sh \
  bash scripts/liftoff-board-sweep.sh --sweep-dir $TMPDIR/sweep-mc/stm32mp257f-dk --out $TMPDIR/run/modeset-comp \
    --bin-dir BIN --device /dev/dri/card0 --iterations 1 --display-unit weston-graphical-session --timeout-ns 50000000
# board, step 4: the same checks (board-state.txt)
# host
python3 -I scripts/liftoff-real-table.py --summary --board stm32mp257f-dk modeset-comp/*/result.txt
python3 -I analyse.py modeset-comp 50000000                       # analysis.txt
bash tools/liftoff-crosscheck/build-liftoff.sh                    # fake driver
liftoff-crosscheck run <each generated chunk> --driver <fake driver> > pred/<chunk>.txt
python3 -I scripts/liftoff-sweep-vs-fake.py --model full|structural --max-rows 60 --predicted pred/*.txt --board modeset-comp/*/result.txt
scripts/check-no-board-secrets.sh, scripts/check-no-farm-ids.sh, scripts/check-no-sweep-frames.sh (clean)
```
