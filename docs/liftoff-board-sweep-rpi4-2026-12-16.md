# Generated sweep frames on a real kernel: Raspberry Pi 4 (BCM2711 / HVS5, vc4), TEST_ONLY, plain and comp, 2026-12-16 plan item (run 2026-12-17 UTC)

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page submits the 852 generated sweep frames of `topologies/bcm2711-rpi4.xcheck` to one Raspberry Pi 4 under vc4 KMS, `TEST_ONLY` only, through libliftoff's own allocation (`driver_real`, libliftoff `c4226a7`) and the two Rust planners of `liftoff-crosscheck real` (`composition_core::advise`; `planner::plan` + `Engine::validate`). It closes, for this board, the WP5-04 item "the generated frames on a board" (`docs/open-issues.md`; `liftoff-board-comparison-2026-12-03.md` §3): every earlier Pi 4 run used the 35 hand-made frames ([`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md)).

Two runs over the same frames:
- **Run A, plain**: the generated files unchanged, the like-for-like comparison with the 35-frame page of 2026-12-08 (which had no composition-layer opt-in).
- **Run B, comp**: a copy of every file with `liftoff-composition-layer on` (`scripts/liftoff-frame-variant.sh --comp`), like the latest pages of the other BCM boards.

**It is portability evidence outside milestones M1-M3. No milestone and no hardware milestone is claimed, and there is no timing claim.** Only `TEST_ONLY` commits were sent; nothing was committed to the display.

The page file name carries the plan date 2026-12-16; the board runs took place on 2026-12-17 (UTC, `header.txt`), so board observations are tagged **observed (rpi4, 2026-12-17)**. Other tags: **read from source** (read in the file named), **inferred** (own conclusion, not run), **observed host (2026-12-17)** (a host step of this page).

Raw files are in `liftoff-board-sweep-rpi4-2026-12-16/`:
- `plain/` and `comp/`: one directory per chunk file with the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err`, `header.txt`, `summary.txt`), plus `sweep-stdout.txt` and `sweep-stderr.txt` (everything `scripts/liftoff-board-sweep.sh` printed) and `analysis.txt` (the counts of §4, made from the `result.txt` files on the host);
- `sha256-plain.txt` and `sha256-comp.txt`: the sha256 of the 22 frame files of each run. The frame files themselves are not committed.

Every raw file went through `scripts/redact-board-log.sh`, which changed nothing, and `scripts/check-no-board-secrets.sh -- <every raw file>` reports `clean (files)` (observed host 2026-12-17).

## 1. Versions and setup (run 2026-12-17)

| Item | Value |
| --- | --- |
| Board | Raspberry Pi 4 Model B Rev 1.4 (BCM2711, HVS5), the board of the 2026-12-08 page, observed (rpi4, 2026-12-17) |
| Kernel | `6.12.62+rpt-rpi-v8`, the same as on 2026-12-08 (`header.txt`, observed (rpi4, 2026-12-17)) |
| DRM device | `/dev/dri/card1`, `vc4` 0.0.0 (`driver.err`); the device node of the 2026-12-08 page, checked before the run (`card1` has the `vc4-drm` driver) |
| Blend enum from the device | `opaque=2 premul=0 coverage=1` (`driver.err`), as on 2026-12-08 |
| Output | CRTC 100 (`pixelvalve-2`), `enable=1 active=1` in debugfs `state`, `card1-HDMI-A-1` connected with mode `1080x1080`, read before the run. It is the only active CRTC, and it matches the topology's `output 100 1080 1080`, so no `--crtc` copy was needed and the mode size is the topology's |
| `real` header | `options: profile=Generic scaling=89=none,125=none,...,686=none` (per plane, from the topology's plane lines); `device-outputs: 100`; `device-planes: 89,125,136,147,158,169,180,191,202,213,224,235,246,257,268,686` (16, `MAX_PLANES`) |
| libliftoff | pin `c4226a7` (`c4226a79b7a52f59bb51789b1eda112658609125`) |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64: Ubuntu clang 18.1.3, the bootstrapped GNU ld (binutils-aarch64-linux-gnu 2.44-3, no ld.lld on the build host), Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, libdrm `libdrm-2.4.123` (`25dec5b9`) compiled in (the build's `versions` file, observed host 2026-12-17) |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`: `aarch64-unknown-linux-musl`, release, statically linked (`file`, observed host 2026-12-17) |
| Repository commit | `1f77bc62dae6` (both binaries and the frames were made from it) |
| Runner | `scripts/liftoff-board-sweep.sh` (one `scripts/liftoff-board-run.sh` call per chunk file) with `BOARD_SUDO="sudo -n"`, `--device /dev/dri/card1`, `--iterations 1`, `--timeout-ns 1000000000`, no `--display-unit`, no `--verbose` |
| `header.txt` | `ITERATIONS 1`, `timeout_ns=1000000000` in all 44 chunk runs (observed (rpi4, 2026-12-17)) |

## 2. Frames: regeneration and sha256 check (host, 2026-12-17)

The frames were regenerated with the command of [`liftoff-sweep-baseline-bcm-2026-12-16.md`](liftoff-sweep-baseline-bcm-2026-12-16.md) §1 (defaults for seed and samples, `--frame-budget-ms 1000`) into `$TMPDIR`, outside the repository:

```
tools/liftoff-crosscheck/target/release/liftoff-crosscheck sweep \
    tools/liftoff-crosscheck/topologies/bcm2711-rpi4.xcheck \
    --driver /bin/false --out $TMPDIR/sweep --frame-budget-ms 1000
```

`sweep` writes every chunk file before it starts the comparison (`src/main.rs` `sweep_cmd`, lines 563-568, read from source), so a driver that fails is enough to get the files; the comparison then stopped at the first frame with `driver exited with status 1`, as intended (observed host 2026-12-17). This also avoids the out-of-memory stop of the full Pi 4 sweep that the baseline page reports (§4.2 there).

Check against the baseline's §3.2 (observed host 2026-12-17):
- `sha256sum -c` of all 22 chunk files against the baseline table: **22 of 22 `OK`**.
- `grep -c '^frame '` per file: identical to the baseline's counts; 852 frames in total (fill 16, zperm 500, fmt 64, scale 12, tie 12, alpha0 48, rand 200).
- The sha256 of the plain files are in `sha256-plain.txt`. The comp copies (each with one comment line and `liftoff-composition-layer on` after `origin`, nothing else changed) are in `sha256-comp.txt`.

## 3. Session, display state and verdict lines (2026-12-17)

**Display as found** (before run A, observed (rpi4, 2026-12-17), read only): `display-manager`, `lightdm`, `gdm`, `sddm`, `greetd` and `weston` are all `inactive`; the default target is `multi-user.target`; no weston, labwc, wayfire, Xorg, sway or cage process; `fuser` lists no process on `/dev/dri/card1`; `card1-HDMI-A-1` connected, `1080x1080`; HDMI-A-2 disconnected. This is the state of the 2026-12-08 page, which gave no `--display-unit`; so none was given here, and **no unit was stopped or started**. Every chunk run printed an empty `DISPLAY-ACTIVE-UNITS:` and `mode card1-HDMI-A-1 1080x1080;` (22 of 22 in each run, `sweep-stdout.txt`).

**Runs.** Run A (plain): chunk sessions from 2026-12-17 08:40Z to 08:47Z (host UTC). Run B (comp): 08:51Z to 08:59Z. `STEP driver_real exit=0` and `STEP liftoff-crosscheck exit=0` in all 44 chunk runs; `sweep-stderr.txt` is empty in both runs; every `crosscheck.err` is empty (observed (rpi4, 2026-12-17)).

**The runner's verdict lines.** Each of the 22 chunk calls of each run printed `restore: ok` and `run: ok`; the batch wrapper's own summary, verbatim from `plain/sweep-stdout.txt` (run A, wrapper exit status 0):

```
== verdicts
chunk bcm2711-rpi4.observed.alpha0.00: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.fill.00: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.fmt.00: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.00: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.01: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.02: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.03: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.04: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.05: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.06: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.07: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.08: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.09: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.10: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.11: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.12: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.13: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.rand.14: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.scale.00: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.tie.00: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.zperm.00: restore: ok run: ok exit: 0
chunk bcm2711-rpi4.observed.zperm.01: restore: ok run: ok exit: 0
restore: ok
run: ok
```

Run B (`comp/sweep-stdout.txt`, wrapper exit status 0) printed the same 22 chunk lines, each `restore: ok run: ok exit: 0`, and ended with the same two lines:

```
restore: ok
run: ok
```

One chunk call, verbatim, as an example (run A, `scale.00`):

```
== chunk bcm2711-rpi4.observed.scale.00
SESSION start=2026-12-17 08:44Z (host UTC) kernel=6.12.62+rpt-rpi-v8 device=/dev/dri/card1 iterations=1
DISPLAY-ACTIVE-UNITS: 
mode card1-HDMI-A-1 1080x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 12 frames, 1 iterations, driver vc4, result in result.txt
classes: liftoff-more-planes=12
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

**Post-run state** (after run B, observed (rpi4, 2026-12-17), read only): the six display units still `inactive`, `getty@tty1` `active`; `card1-HDMI-A-1` connected, `1080x1080`; CRTC 100 `enable=1 active=1`; `/tmp` holds the same number of entries as before, none named `liftoff-board.*`; dmesg has 521 lines, as before run A, so the runs added no kernel log line; no `driver_real` or `liftoff-crosscheck` process. **The display is as found**; it was never changed. No reboot, no module load, no DRM, udev, seat or boot configuration change.

## 4. Results (observed (rpi4, 2026-12-17))

Classes are the `class=` of `result.txt` (`real.rs` `classify`, which compares `advise` with libliftoff and does not read `apply_ns`, read from source; baseline §5). Following the baseline's recommendation (§5 there), a frame whose `liftoff_apply_ns >= 1000000000` (the `--timeout-ns` passed) is counted separately as **`liftoff-timeout`**, not as compared: libliftoff's answer is the best allocation found when its deadline hit. Frames already `not-compared` keep that class. A margin of 10 ms (`>= 990000000`) gives the same counts in both runs, so the choice of margin does not matter here; the largest `apply_ns` was 1.000249 s (run A) and 1.000346 s (run B), observed (rpi4, 2026-12-17). Counts made by a host script over the `result.txt` files (output in `analysis.txt`).

### 4.1 Class counts per run and family (observed (rpi4, 2026-12-17))

Run A, plain, 852 frames:

| family | frames | `same-split` | `liftoff-more-planes` | `liftoff-timeout` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` |
| --- | --- | --- | --- | --- | --- | --- |
| alpha0 | 48 | 32 | 0 | 16 | 0 | 0 |
| fill | 16 | 7 | 0 | 9 | 0 | 0 |
| fmt | 64 | 18 | 0 | 0 | 22 | 24 |
| rand | 200 | 6 | 15 | 7 | 34 | 138 |
| scale | 12 | 0 | 12 | 0 | 0 | 0 |
| tie | 12 | 12 | 0 | 0 | 0 | 0 |
| zperm | 500 | 97 | 0 | 403 | 0 | 0 |
| **total** | **852** | **172** | **27** | **435** | **56** | **162** |

Run B, comp (`liftoff-composition-layer on`), 852 frames:

| family | frames | `same-split` | `liftoff-more-planes` | `liftoff-timeout` | `not-compared(advise-skipped)` | `not-compared(liftoff-skipped)` |
| --- | --- | --- | --- | --- | --- | --- |
| alpha0 | 48 | 30 | 0 | 18 | 0 | 0 |
| fill | 16 | 7 | 0 | 9 | 0 | 0 |
| fmt | 64 | 18 | 0 | 0 | 22 | 24 |
| rand | 200 | 5 | 13 | 10 | 34 | 138 |
| scale | 12 | 0 | 12 | 0 | 0 | 0 |
| tie | 12 | 10 | 0 | 2 | 0 | 0 |
| zperm | 500 | 99 | 0 | 401 | 0 | 0 |
| **total** | **852** | **169** | **25** | **440** | **56** | **162** |

The classes as `real` printed them, before the timeout split (`summary.txt` / `classes:` lines summed): run A `advise-more-planes=429 liftoff-more-planes=32 not-compared(advise-skipped)=56 not-compared(liftoff-skipped)=162 same-split=173`; run B `advise-more-planes=431 liftoff-more-planes=31 not-compared(advise-skipped)=56 not-compared(liftoff-skipped)=162 same-split=172`. **Every `advise-more-planes` frame of both runs is a `liftoff-timeout` frame** (429 of 429, 431 of 431): no frame where libliftoff finished its search inside the deadline came out with fewer planes than `advise`.

### 4.2 liftoff-timeout counts (observed (rpi4, 2026-12-17))

| | run A plain | run B comp |
| --- | --- | --- |
| frames with `liftoff_apply_ns >= 1000000000` | **455** | **468** |
| of them already `not-compared(advise-skipped)` | 20 | 28 |
| counted as `liftoff-timeout` in §4.1 | 435 | 440 |
| per family (all 455 / 468) | zperm 403, rand 27, alpha0 16, fill 9 | zperm 401, rand 38, alpha0 18, fill 9, tie 2 |
| layers of the timeout frames | 6 to 16 | 4 to 16 |

What a timeout looks like in `liftoff.out` (observed (rpi4, 2026-12-17)): in both runs, every libliftoff frame that finished before the deadline placed all its layers (`composed=-`: 235 frames in run A, 222 in run B), and every frame that reached the deadline has at least one layer composed (455 and 468). In run B the composition layer was used (`comp=89`, the primary plane) on exactly the 468 timeout frames and on no other frame. libliftoff never reached a split with a composed layer inside 1 s; that is the cut-off search, not a kernel answer (inferred from the counts).

### 4.3 Kernel refusals of each planner's final request (observed (rpi4, 2026-12-17))

| planner | run A plain | run B comp |
| --- | --- | --- |
| `advise` (`advise_refusals`) | 0 of 634 frames with a request | 0 of 634 |
| `Engine::validate` (`engine_refusals`) | 0 of 600 | 0 of 600 |
| libliftoff final `TEST_ONLY` (`liftoff=reject`) | 0 of 690 (162 `skipped:unsupported-format`) | 0 of 690 (162 skipped) |

**The kernel refused no final request of any planner in either run.** `plan=reject` / `engine=reject` on 34 frames per run is the static planner's own refusal (no `TEST_ONLY` sent); `advise` and the engine were not run on the 218 frames whose buffers `real` could not make (56 + 162). `advise` placed 16 of 16 layers on 57 frames per run, and the kernel accepted each of those requests (all 16 planes `real` offers, including cursor 686). libliftoff used overlays 279 or 290, which are not in `device-planes`, on 594 frames per run, all accepted, as on 2026-12-08. `*_stable` is not meaningful at `--iterations 1`.

### 4.4 Where the classes come from (observed (rpi4, 2026-12-17); causes marked)

- **`scale` (12 frames), `liftoff-more-planes` in both runs.** The Rust planners refuse every scaled layer statically (`advise_blockers=...Static(SCALING)`), because the topology says `scaling=none` per plane; libliftoff asks the kernel, which accepted the scaled layers. The same pattern as frames 22, 23 and 28 of the 2026-12-08 page.
- **`rand` `liftoff-more-planes` (15 plain / 13 comp after the timeout split).** The `advise` blockers are `Static(SCALING)` and `Static(TRANSFORM)`. One sampled case, `rand.0071`: layer 0 is a 16x16 NV12 buffer with `transform=flip_v`; `advise` composes it (`Static(TRANSFORM)`), libliftoff put it on overlay 290 and the kernel accepted it. Why the Rust side refuses `flip_v` for this layer although the topology lists `flip_v` for every plane is **not checked** (lead L-1 below).
- **`fmt` and `rand` not-compared.** Two harness gaps, not kernel answers:
  - `not-compared(liftoff-skipped)` 162: `driver_real` reported `skipped:unsupported-format` (it could not make a dumb buffer). In `fmt` these are the frames with YU16, YV16, YU24, YV24, YU12, YV12, RGB8, BGR8, XB12, AB12, BX12 or BA12 (24 frames, alone or over XR24). `real` could not make those buffers either.
  - `not-compared(advise-skipped)` 56: `real` noted `buffer N not made: unsupported dumb buffer format`, but `driver_real` made it and libliftoff placed the layer. In `fmt`: BG16, AR15, XR15, RG24, BG24, XR30, AR30, AB30, XB30, XR12, AR12 (22 frames). Why the two programs differ for these 11 formats is **not checked** (lead L-2).
  - So of the 64 `fmt` frames only the 18 with XR24, AR24, AB24, XB24, RG16, NV12, NV21, NV16 or NV61 were compared, all `same-split`.
- **`zperm`, `alpha0`, `fill`, `tie`.** Every frame that finished inside the deadline is `same-split`. The rest are `liftoff-timeout`.
- **plain against comp.** Per family the totals moved little (alpha0 2 more timeouts, tie 2 more, rand 11 more frames at the deadline: 3 more counted as `liftoff-timeout`, 8 more among the advise-skipped; zperm 2 fewer). Per frame (a host diff of the two `result.txt` sets by frame name) 130 frames changed, and every change involves the deadline: 61 frames went from `same-split` (finished) to `advise-more-planes` at the deadline, 58 the other way, 8 advise-skipped frames reached the deadline only with comp, 1 `liftoff-more-planes` became `same-split` at the deadline, 1 stayed `liftoff-more-planes` but reached the deadline, and 1 timeout frame went from `advise-more-planes` to `same-split`. No frame changed class while finishing inside the deadline in both runs. So near the 1 s bound which frames finish is not repeatable from run to run; the two runs do not show a stable effect of the opt-in on placement (inferred). With comp the deadline was also reached on 4- and 5-layer frames (26 and 15 of them), which never happened in run A.

## 5. Comparison with the host baseline's fake predictions (read from [`liftoff-sweep-baseline-bcm-2026-12-16.md`](liftoff-sweep-baseline-bcm-2026-12-16.md) §4.2; board observed (rpi4, 2026-12-17))

The baseline counts are per family only; the fake model's per-frame classes for the Pi 4 are not in the repository, so this comparison is per family, not per frame. The host classes map to the board classes as `both-accept` ~ `same-split`, `liftoff-only` ~ `liftoff-more-planes`, `not-compared(timeout:liftoff)` ~ `liftoff-timeout` (inferred mapping; the fake kernel and vc4 answer different questions).

| family | fake, structural | fake, full | board run A plain | board run B comp |
| --- | --- | --- | --- | --- |
| alpha0 (48) | both-accept 48 | both-accept 48 | same-split 32, timeout 16 | same-split 30, timeout 18 |
| fill (16) | both-accept 16 | both-accept 16 | same-split 7, timeout 9 | same-split 7, timeout 9 |
| fmt (64) | both-accept 64 | both-accept 64 | same-split 18, not-compared 46 | same-split 18, not-compared 46 |
| rand (200) | both-accept 23, liftoff-only 36, timeout 141 | both-accept 23, both-reject 79, timeout 98 | same-split 6, liftoff-more-planes 15, timeout 7, not-compared 172 | same-split 5, liftoff-more-planes 13, timeout 10, not-compared 172 |
| scale (12) | liftoff-only 12 | both-reject 12 | liftoff-more-planes 12 | liftoff-more-planes 12 |
| tie (12) | both-accept 12 | both-accept 12 | same-split 12 | same-split 10, timeout 2 |
| zperm (500) | both-accept 298, timeout 202 | both-accept 298, timeout 202 | same-split 97, timeout 403 | same-split 99, timeout 401 |
| timeouts total | 343 | 300 | 455 (435 counted) | 468 (440 counted) |

Reading:
- **Agreement where both finished.** Wherever the board and the fake both finished a frame, the verdicts point the same way: no family has a fake `both-accept` that the board turned into a refusal, and the kernel refused nothing (§4.3).
- **`scale`.** The board agrees with the structural setting (`liftoff-only` 12) and not with the full setting (`both-reject` 12): vc4 accepted every scaled layer libliftoff offered. The full model's scaling refusal is stricter than this kernel.
- **More timeouts on the board.** 455 / 468 frames at the deadline against 343 / 300 on the host, mainly zperm (403 / 401 against 202) and new ones in alpha0 and fill (16-18 and 9, none on the host). The baseline expected this ("fewer tests fit into the bound", §5 there, inferred); it is now observed. This is a count of frames at the deadline, not a timing claim.
- **Fewer rand timeouts on the board** (27 / 38 against 141 / 98) because 172 rand frames never reached libliftoff's search or `advise` on the board (formats that could not be allocated, §4.4); the fake driver makes every format.
- **`fmt`.** The fake model accepts all 64; on the board 46 were not compared because of buffer allocation (§4.4), so the fake model's format answers could be checked only for 9 formats.

## 6. Comparison with the 35-frame page of 2026-12-08

Against [`liftoff-board-rpi4-2026-12-08.md`](liftoff-board-rpi4-2026-12-08.md) §4-§5 and [`liftoff-board-comparison-bcm2711-2026-12-08.md`](liftoff-board-comparison-bcm2711-2026-12-08.md) (both observed (rpi4, 2026-12-08)); this run observed (rpi4, 2026-12-17):

| | 35 frames, 2026-12-08 | 852 generated frames, run A plain | run B comp |
| --- | --- | --- | --- |
| board, kernel, device | Pi 4, `6.12.62+rpt-rpi-v8`, `card1` vc4 | same | same |
| libliftoff timeout | driver default (60 s) | 1 s (`--timeout-ns 1000000000`) | 1 s |
| iterations | 100 | 1 | 1 |
| `same-split` | 30 | 172 | 169 |
| `liftoff-more-planes` | 4 (frames 22, 23, 25, 28) | 27 | 25 |
| `advise-more-planes` / `liftoff-timeout` | 0 / not counted | 0 (429 before the split) / 435 | 0 (431 before the split) / 440 |
| `not-compared` | 1 (frame 29, HWLX) | 218 | 218 |
| kernel refusal of a final request, any planner | 0 | 0 | 0 |
| largest frame accepted by all three | 16 layers on 16 planes incl. cursor 686 (frame 34) | `advise` 16 of 16 on 57 frames, all accepted | same |
| overlays 279 / 290 used by libliftoff | yes | yes (594 frames) | yes (594 frames) |

What holds from the 35 frames (observed on both dates):
- **No kernel refusal** of any planner's final request, now over 1704 frame submissions (two runs of 852) instead of 35.
- **Scaled layers:** the Rust planners refuse them statically (`scaling=none`); libliftoff places them and vc4 accepts. Lead L-a of the 2026-12-08 page applies unchanged, now on 12 `scale` frames and part of `rand`.
- **Plane order:** libliftoff takes cursor 686 and the high overlays (279, 290) first; the Rust side the low overlays. Lead L-b (`MAX_PLANES` hides 279 and 290) still applies.

What is new with the generated frames:
- **libliftoff's search at 1 s.** On 2026-12-08 the 6-, 7- and 16-layer frames needed 3.28 s, 44.84 s and 9.49 s with the 60 s default (observed (rpi4, 2026-12-08)); with the 1 s bound, 455 frames of 6 to 16 layers reached the deadline in the plain run, and 429 of them placed fewer layers than `advise`, which shows as `advise-more-planes` in `real`'s own classes. This class did not occur in the 35-frame run.
- **Formats:** 23 of the generated formats cannot be allocated by `real` and 12 not by `driver_real` (§4.4); the 35-frame file had only one such frame (frame 29, an invented fourcc).
- **Transforms on YUV:** a `Static(TRANSFORM)` refusal by `advise` for a `flip_v` NV12 layer that the kernel accepted (§4.4); the 35-frame file had no such layer.

## 7. Leads for the planner (from the run of 2026-12-17, not done here)

- **L-1** `advise` refuses `flip_v` (and possibly other reflections) for at least one NV12 layer statically, although the topology lists `flip_v` for every plane and vc4 accepted libliftoff's placement (`rand.0071`). The rule behind `Static(TRANSFORM)` was not read.
- **L-2** `real` cannot make dumb buffers for BG16, AR15, XR15, RG24, BG24, XR30, AR30, AB30, XB30, XR12 and AR12, which `driver_real` makes on the same device; both cannot make YU16, YV16, YU24, YV24, YU12, YV12, RGB8, BGR8, XB12, AB12, BX12, BA12. Until that is aligned, 218 of the 852 frames are not compared on this board.
- **L-3** At 1 s, libliftoff never finishes a frame whose best split composes a layer; a per-frame repeat with a longer timeout on the timeout frames (or a smaller zperm set) would be needed to compare them.

## 8. Limits of this run (2026-12-17)

- One run of each setting, on one boot of one board. Assignments and verdicts are observations of this kernel only.
- `--iterations 1`: no timing figure of the Rust planners or libliftoff on this page is a measurement for WP5-06; no timing claim is made (not measured as a benchmark).
- No picture was checked (no camera or KVM); a `TEST_ONLY` accept is not a picture.
- The comparison with the fake model is per family only (§5).
- The frame shapes are synthetic, on an observed topology; this is not a compositor workload.

## 9. Method (2026-12-17)

The ssh destination is written `<board>`. Host paths are under `$TMPDIR`.

```
# host
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh            # -> liftoff-real-driver, copied as BIN/driver_real
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml   # -> BIN/liftoff-crosscheck
(cd tools/liftoff-crosscheck && cargo build --release)            # host binary for the frame generation
liftoff-crosscheck sweep topologies/bcm2711-rpi4.xcheck --driver /bin/false --out $TMPDIR/sweep --frame-budget-ms 1000
sha256sum -c (baseline §3.2)                                       # 22 OK
for f in $TMPDIR/sweep/bcm2711-rpi4/*.xcheck; do
    scripts/liftoff-frame-variant.sh --comp $f $TMPDIR/sweep-comp/bcm2711-rpi4/$(basename $f); done
# board, read only: display units, processes, fuser, connectors, debugfs state (CRTC 100 active)
BOARD_SSH=<board> BOARD_SUDO="sudo -n" bash scripts/liftoff-board-sweep.sh \
    --sweep-dir $TMPDIR/sweep/bcm2711-rpi4 --out $TMPDIR/runA --bin-dir BIN \
    --device /dev/dri/card1 --iterations 1 --timeout-ns 1000000000         # run A
BOARD_SSH=<board> BOARD_SUDO="sudo -n" bash scripts/liftoff-board-sweep.sh \
    --sweep-dir $TMPDIR/sweep-comp/bcm2711-rpi4 --out $TMPDIR/runB --bin-dir BIN \
    --device /dev/dri/card1 --iterations 1 --timeout-ns 1000000000         # run B
# board, read only: the same state checks after run B
# host: copy the six fetched files per chunk; scripts/redact-board-log.sh (no change);
#       scripts/check-no-board-secrets.sh -- <files> (clean); counts with a host script into analysis.txt
```
