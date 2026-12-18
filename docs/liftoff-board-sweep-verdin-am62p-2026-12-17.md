# Generated sweep frames on the Verdin AM62P (TI tidss, A53 Linux path), TEST_ONLY, 2026-12-17

This page is the AM62P board run of WP5-04's "generated frames on a board" (plan item `am62p-board-sweep`). It submits the 362 generated sweep frames of the `am62p-verdin` topology, in 10 chunk files, to the Linux `tidss` driver on `/dev/dri/card0` (LVDS-1, 1024x600, CRTC 38, planes 31 and 41), under Torizon OS on the board's A53 cores. Two planners take part: the Rust planners of `liftoff-crosscheck real` and the C `driver_real` (libliftoff c4226a7). Only `TEST_ONLY` requests were sent; nothing was committed to the display.
The date in the file name and heading is the plan's date. The board session ran on **2026-12-18 (UTC)**, and every board claim below carries that date.

**This is A53 portability evidence only, never M3 evidence.** M3 is the AM62P R5F path (remoteproc, yakogl, the M3-03 scenes), and this run used none of it. **No M1, M2 or M3 milestone is claimed**: no milestone is claimed. The page describes one device, one kernel and one boot.

Tags:
- **observed (verdin-am62p, 2026-12-18)**: from the board in this session (host UTC times or board `date -u`).
- **observed host (2026-12-18)**: produced by the tools on the task machine that day, no board involved.
- **read from source**: the named file.
- **inferred**: reasoning from the above, not run.

Raw files: [`liftoff-board-sweep-verdin-am62p-2026-12-17/`](liftoff-board-sweep-verdin-am62p-2026-12-17/). One directory per chunk (`alpha0.00/` … `zperm.00/`, each with the runner's `result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err`, `header.txt`, `summary.txt`), `sweep-stdout.txt` (the wrapper's and runner's stdout with every `restore:` / `run:` line), `sweep-stderr.txt` (empty), `dry-run.txt`, `sha256-check.txt`, `binaries.sha256.txt`, `host-sweep-report-lines.txt`, `conditions-before.txt`, `conditions-after.txt`, `display-stop.txt`, `display-restore.txt`, `container-before.txt`, `container-stop.txt`, `container-after.txt`, `session-log.txt`, `torizon-check.txt`, `real-table-summary.md` (`--summary`), `sweep-vs-fake-full.md`, `sweep-vs-fake-structural.md`, three tallies (`liftoff-tally.txt`, `liftoff-fake-vs-board.txt`, `liftoff-zpos-order.txt`) and `helpers/` (the board and host session scripts as `.txt`). They contain no generated frame file. Every file went through `scripts/redact-board-log.sh` (it changed nothing); the boot id is written `<boot-id-1>`, host paths `$TMPDIR` and `<repo>`, the ssh destination `<board>`.

## Headline (observed (verdin-am62p, 2026-12-18) unless tagged otherwise)

- **sha256: all 10 regenerated chunks equal the baseline.** Every chunk's sha256 and frame count equal [`liftoff-sweep-baseline-am62p-imx95-2026-12-17.md`](liftoff-sweep-baseline-am62p-imx95-2026-12-17.md) §4.1 (observed host (2026-12-18), §2).
- **Every chunk ran**: 10 of 10 chunks, 362 of 362 frames, in 124 s of wall time. **The wrapper printed `restore: ok` and `run: ok`**, and so did every chunk (§3).
- **libliftoff** (`driver_real`) ran 313 frames and answered `accept` on all 313; the kernel accepted every final request. It skipped 49 frames before any `TEST_ONLY`: 43 `skipped:unsupported-format` and **6 `skipped:addfb-EINVAL`**, the only kernel refusal of the run (`DRM_IOCTL_MODE_ADDFB2` returned `EINVAL`, §5).
- **Rust planners** made a request on only **7 of 362 frames**, all single-layer frames, all `same-split`. On 355 frames `liftoff-crosscheck real` could not make a buffer (`skipped=buffer-N-not-made`, `unsupported dumb buffer format`): its dumb buffers cover only RG16, XR24, AR24, XB24 and AB24 (read from source, `crates/composition-drm/src/lib.rs` `create_dumb_buffer`), and the generator's common format on this topology is AR12. This is the same harness limit that plan #465's boards met. **So the generated set gives almost no Rust-against-libliftoff comparison on this board.**
- **Classes** (`scripts/liftoff-real-table.py --summary`): `not-compared(advise-skipped)` 306, `not-compared(liftoff-skipped)` 49, `same-split` 7, total 362 (§4).
- **Timeouts**: `--timeout-ns 1000000000`. The largest libliftoff `apply_ns` was 225 565 ns (0.23 ms); no frame came near the bound.
- **Torizon up after the run** with the same boot id; `slint-fx-demo` running again (§7).

## 1. Setup

| Item | Value |
| --- | --- |
| Repository commit | `e776b6939c90` (main tip at the start of the item), tree clean (observed host (2026-12-18)) |
| `driver_real` | `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode: libliftoff `c4226a79b7a5`, libdrm-2.4.123 (`25dec5b9`), Ubuntu clang 18.1.3, GNU ld (bootstrapped), Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, static aarch64. `scripts/am62p-aarch64-cc.sh` was not needed |
| `liftoff-crosscheck` | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static |
| sha256 of both | [`binaries.sha256.txt`](liftoff-board-sweep-verdin-am62p-2026-12-17/binaries.sha256.txt) (with the driver's `versions` file) |
| Fake driver for the host sweep | `bash tools/liftoff-crosscheck/build-liftoff.sh` (libliftoff c4226a7, fake libdrm) |
| Board | Torizon OS 7.6.1+build.38 (scarthgap), variant Docker; kernel `6.6.138-7.6.1`, the same as on 2026-12-14; `tidss` 1.0.0; 4 cores, governor `schedutil`, not pinned; load average 1.06 before the run ([`conditions-before.txt`](liftoff-board-sweep-verdin-am62p-2026-12-17/conditions-before.txt), observed (verdin-am62p, 2026-12-18)) |
| Blend enum | `pixel blend mode values from the device: opaque=2 premul=0 coverage=1` (every `driver.err`), as on 2026-12-14 |
| `real` header | `options: profile=Generic scaling=31=none,41=up:0x100000/down:0x40000`; `device-outputs: 38`; `device-planes: 31,41` |
| Runner | `scripts/liftoff-board-sweep.sh --sweep-dir <regenerated dir> --out <results> --bin-dir <bin> --device /dev/dri/card0 --iterations 100 --timeout-ns 1000000000`, `BOARD_SSH=<board>` (the ordinary lease user, no `BOARD_SUDO`), no `--display-unit` (as on 2026-12-14). One `--dry-run` first: every chunk `dry-run`, final `restore: ok` / `run: ok` ([`dry-run.txt`](liftoff-board-sweep-verdin-am62p-2026-12-17/dry-run.txt)) |
| Composition-layer pass | not made: `scripts/liftoff-board-run.sh` has no composition option (read from source, its option list), and inserting a directive into a chunk would change the sha256 the item checks |

## 2. Chunk regeneration and sha256 check (observed host (2026-12-18))

Command, exactly the baseline page's (§1 there), from `tools/liftoff-crosscheck/`, output in `$TMPDIR` (not the repository, not `/tmp`):

```
cargo run --release -- sweep topologies/am62p-verdin.xcheck --driver <drv> --out $TMPDIR/sweep/am62p-verdin --frame-budget-ms 1000
```

The report printed `total 362` and the same per-family `full` classes as the baseline §5.2 (`rand both-accept=85 both-reject=103 core-only=12`, …; [`host-sweep-report-lines.txt`](liftoff-board-sweep-verdin-am62p-2026-12-17/host-sweep-report-lines.txt)). The repository commit differs from the baseline's `9395546552ac`; `topologies/am62p-verdin.xcheck` and `src/` are unchanged between the two (`git diff --stat` empty).

[`sha256-check.txt`](liftoff-board-sweep-verdin-am62p-2026-12-17/sha256-check.txt):

| chunk | frames | sha256 (baseline = regenerated) | verdict |
| --- | --- | --- | --- |
| `alpha0.00` | 12 | `bfbbf7cf651944a6…` | equal |
| `fill.00` | 4 | `cfff9ba62639fdb2…` | equal |
| `fmt.00` | 58 | `976a031640166b6a…` | equal |
| `rand.00` | 72 | `e2d584efb255bd01…` | equal |
| `rand.01` | 48 | `33a3b4dd3f3bccdc…` | equal |
| `rand.02` | 55 | `f9b49d2b1fecf611…` | equal |
| `rand.03` | 25 | `95ebcb7487fae838…` | equal |
| `scale.00` | 12 | `11267988a64fe33d…` | equal |
| `tie.00` | 12 | `35d9b9682e1b6e24…` | equal |
| `zperm.00` | 64 | `8e70a68521805a72…` | equal |
| total | 362 | 10 of 10 equal | |

The full 64-digit values of both sides are in the raw file. No mismatch, so the run went ahead.

## 3. Session, display and verdict lines (observed (verdin-am62p, 2026-12-18))

The board was handled as on [`liftoff-board-verdin-am62p-2026-12-14.md`](liftoff-board-verdin-am62p-2026-12-14.md) §3: `scripts/display-guard.sh` and the two board helpers (copies of that page's `helpers/`, unchanged) were put in a `mktemp -d` directory under the board's `/tmp`; a host session script with an `EXIT` trap ran the stop helper, then the sweep wrapper, then the restore helper ([`helpers/`](liftoff-board-sweep-verdin-am62p-2026-12-17/helpers/)). No DRM master was taken beyond what `scripts/liftoff-board-run.sh` does: the container is the only DRM client, `weston` and `display-manager` were `inactive`, and `display-guard.sh detect` printed `DISPLAY-GUARD none`.

Times (host UTC, [`session-log.txt`](liftoff-board-sweep-verdin-am62p-2026-12-17/session-log.txt)): conditions 08:02:26Z; stop 08:02:53Z; sweep 08:03:07Z to 08:05:11Z; restore 08:05:12Z; Torizon check after 08:05:29Z.

**Stop** ([`display-stop.txt`](liftoff-board-sweep-verdin-am62p-2026-12-17/display-stop.txt), [`container-stop.txt`](liftoff-board-sweep-verdin-am62p-2026-12-17/container-stop.txt), verbatim):

```
detect exit 0
DISPLAY-GUARD none
stop exit 0
container slint-fx-demo was running: true
docker stop exit 0
running after stop: false
card0-LVDS-1 status=connected enabled=enabled dpms=On mode=1024x600
card0 openers: 0
```

**Per chunk** (`sweep-stdout.txt`, the wrapper's `== verdicts` block, verbatim):

```
chunk am62p-verdin.observed.alpha0.00: restore: ok run: ok exit: 0
chunk am62p-verdin.observed.fill.00: restore: ok run: ok exit: 0
chunk am62p-verdin.observed.fmt.00: restore: ok run: ok exit: 0
chunk am62p-verdin.observed.rand.00: restore: ok run: ok exit: 0
chunk am62p-verdin.observed.rand.01: restore: ok run: ok exit: 0
chunk am62p-verdin.observed.rand.02: restore: ok run: ok exit: 0
chunk am62p-verdin.observed.rand.03: restore: ok run: ok exit: 0
chunk am62p-verdin.observed.scale.00: restore: ok run: ok exit: 0
chunk am62p-verdin.observed.tie.00: restore: ok run: ok exit: 0
chunk am62p-verdin.observed.zperm.00: restore: ok run: ok exit: 0
```

The wrapper's final verdict lines, as printed by `scripts/liftoff-board-sweep.sh` (wrapper exit 0):

```
restore: ok
run: ok
```

Every `summary.txt` has `STEP driver_real exit=0`, `STEP liftoff-crosscheck exit=0` and `CLEANUP: board work directory removed`; every `crosscheck.err` and `sweep-stderr.txt` is empty. No `--display-unit` was given, so the runner's `restore: ok` covers its own work directory; the container restore is the helper's (below).

**Restore** ([`display-restore.txt`](liftoff-board-sweep-verdin-am62p-2026-12-17/display-restore.txt), [`container-after.txt`](liftoff-board-sweep-verdin-am62p-2026-12-17/container-after.txt), verbatim):

```
DISPLAY-GUARD none
restore exit 0
container slint-fx-demo was running before the run: true
docker start exit 0
running after: true
slint-fx-demo StartedAt 2026-12-18T08:05:12.96340253Z RestartCount 0 Status running
card0-LVDS-1 status=connected enabled=enabled dpms=On
```

`HOST-STOP exit 0` and `HOST-RESTORE exit 0`. `RestartCount` went from 1 to 0, Docker's reset on a manual `docker start` (inferred, as on 2026-12-14). The guard directory was removed and checked gone; the board's `/tmp` then held the same 5 `systemd-private-*` entries as before. No panel picture was taken (not measured).

## 4. Class counts per family (observed (verdin-am62p, 2026-12-18))

`python3 -I scripts/liftoff-real-table.py --summary --board verdin-am62p <10 result.txt>` ([`real-table-summary.md`](liftoff-board-sweep-verdin-am62p-2026-12-17/real-table-summary.md), "Summary of 10 file(s), 362 frames"). The class is the `real` agreement class, Rust `advise` against libliftoff on the device, as the tool prints it:

| family | not-compared(advise-skipped) | not-compared(liftoff-skipped) | same-split | total |
|---|---|---|---|---|
| alpha0 | 12 | 0 | 0 | 12 |
| fill | 4 | 0 | 0 | 4 |
| fmt | 40 | 12 | 6 | 58 |
| rand | 162 | 37 | 1 | 200 |
| scale | 12 | 0 | 0 | 12 |
| tie | 12 | 0 | 0 | 12 |
| zperm | 64 | 0 | 0 | 64 |
| total | 306 | 49 | 7 | 362 |

No `advise-more-planes`, `liftoff-more-planes` or other class occurred. A frame both sides skipped is counted `not-compared(liftoff-skipped)` (the tool's precedence, read from the files: those 49 frames have both `skipped=buffer-N-not-made` and a libliftoff skip).

**Per planner:**

| planner | frames with a request | skipped before a request | accept | reject |
| --- | --- | --- | --- | --- |
| Rust `advise` | 7 (`fmt.0003`, `0007`, `0008`, `0020`, `0021`, `0028`, `rand.0054`; all 1 layer, all on plane 31) | 355 (`buffer-N-not-made`) | 7 | 0 |
| Rust `engine` (plan/validate) | the same 7 | 355 | 7 | 0 |
| libliftoff (`driver_real`) | 313 | 49 (43 `unsupported-format`, 6 `addfb-EINVAL`) | 313 | 0 |

**Why the Rust side skips** (notes observed, cause read from source). The 355 `# note: buffer N not made: unsupported dumb buffer format` lines are for AR12 (94), AB15 (10), XR15 (9), XB30 (9), RX24, AB12, AR30, XR30 (8 each), XR12, BG24 (7), YUYV, RX12, RG24, AR15, XB12 (6), UYVY, AB30, BG16, BX24, RA24, RA12 (5), XB15 (4) and BA24 (2), all linear (counted from the notes and the chunks' `buffer` lines). `create_dumb_buffer` takes only `Rgb565`, `Xrgb8888`, `Argb8888`, `Xbgr8888`, `Abgr8888`; one buffer that cannot be made skips the whole frame on the Rust side. AR12 is the topology's common format, so every `fill`, `tie`, `scale`, `alpha0` and `zperm` frame, and every frame with a common-format base, is skipped.

**libliftoff placements per family** ([`liftoff-tally.txt`](liftoff-board-sweep-verdin-am62p-2026-12-17/liftoff-tally.txt); "all" n = t, "partial" 0 < n < t, "none" n = 0, from `liftoff_placed=n/t`):

| family | ran | accept, all on planes | accept, partial | accept, none | skipped |
| --- | --- | --- | --- | --- | --- |
| alpha0 | 12 | 0 | 9 | 3 | 0 |
| fill | 4 | 2 | 2 | 0 | 0 |
| fmt | 46 | 46 | 0 | 0 | 12 |
| rand | 163 | 74 | 89 | 0 | 37 |
| scale | 12 | 12 | 0 | 0 | 0 |
| tie | 12 | 4 | 8 | 0 | 0 |
| zperm | 64 | 4 | 60 | 0 | 0 |
| total | 313 | 142 | 168 | 3 | 49 |

libliftoff times (C driver's single samples): `apply_ns` 22 475 to 225 565 ns, median 118 990 ns over 313 frames. No frame reached the 1 s bound; `liftoff-timeout` frames: 0.

## 5. Kernel refusals (observed (verdin-am62p, 2026-12-18))

**Rust planners (`real`)**: no refusal. On the 7 frames with a request, `advise` and `engine` were accepted by the kernel; every `advise_refusals` and `engine_refusals` is `-` and every `advise_checks` 1. `--summary`: "No planner's final request was refused."

**libliftoff**: no `TEST_ONLY` refusal of a final request; all 313 frames it ran ended `accept`. The kernel refused framebuffer creation on 6 frames: `liftoff=skipped:addfb-EINVAL` on `rand.0016`, `rand.0055`, `rand.0081`, `rand.0170`, `rand.0180`, `rand.0181`. That is `DRM_IOCTL_MODE_ADDFB2` returning **`EINVAL`** before any atomic request (the `addfb-<errno>` label is set at the AddFB2 step, read from source, `tools/liftoff-crosscheck/c/real/driver_real.c:729`, `777`). Every one of these frames has a buffer only 4 pixels wide (4x4 on 3 frames, 4x3 on 3), and no frame with a 4-pixel-wide buffer got further (counted from the chunks, observed host (2026-12-18)). That the cause is a minimum framebuffer width of the tidss mode config is **inferred**, not read: the tidss source was not read for this page. The other 43 libliftoff skips are `skipped:unsupported-format`, a `driver_real` limit (no kernel call).

**The planners' final requests**: no planner's final request was refused by the kernel (Rust 7 of 7 accepted, libliftoff 313 of 313 accepted). The kernel log was not captured in this session, so intermediate libliftoff `TEST_ONLY` refusals are not counted here (not measured).

**One acceptance beyond the topology's limits.** `scale.0004` (one AR12 layer, 4096x2400 to 256x150, a 16x downscale) and `scale.0010` (the same over a full-screen base) were placed by libliftoff on overlay 41, and the kernel accepted the `TEST_ONLY`. The topology gives plane 41 `down:0x40000` (4x), read from source ([`am62p-dss-limits-source.md`](am62p-dss-limits-source.md)), so the fake model predicts a reject for both (§6). Whether the DSS shows that picture correctly is not measured; a `TEST_ONLY` accept is not a picture.

## 6. Comparison with the fake-model predictions

`python3 -I scripts/liftoff-sweep-vs-fake.py --model full|structural --predicted <run output per chunk> --board <10 result.txt>`; predictions from `liftoff-crosscheck run <chunk> --driver <fake driver>` (observed host (2026-12-18)), whose per-family totals equal the baseline page §5.2 (full: alpha0 a8 r4; fill a2 r2; fmt a58; rand a85 r103 c12; scale a10 r2; tie a4 r8; zperm a4 r60). [`sweep-vs-fake-full.md`](liftoff-board-sweep-verdin-am62p-2026-12-17/sweep-vs-fake-full.md), [`sweep-vs-fake-structural.md`](liftoff-board-sweep-verdin-am62p-2026-12-17/sweep-vs-fake-structural.md).

| family | fake `full` prediction | board class |
| --- | --- | --- |
| alpha0 | a8 r4 | advise-skipped 12 |
| fill | a2 r2 | advise-skipped 4 |
| fmt | a58 | advise-skipped 40, liftoff-skipped 12, same-split 6 |
| rand | a85 r103 c12 | advise-skipped 162, liftoff-skipped 37, same-split 1 |
| scale | a10 r2 | advise-skipped 12 |
| tie | a4 r8 | advise-skipped 12 |
| zperm | a4 r60 | advise-skipped 64 |

The tool reports 355 of 362 frames in a different group, because the board class is `not-compared` there; this is the Rust buffer limit, not a planner disagreement. The 7 `same-split` frames were all predicted `both-accept`, which matches.

A like-for-like comparison is possible on the libliftoff leg alone ([`liftoff-fake-vs-board.txt`](liftoff-board-sweep-verdin-am62p-2026-12-17/liftoff-fake-vs-board.txt)): of the 313 frames libliftoff ran on the board, **311 placed the same number of layers as libliftoff on the fake model (`full`)**, and 2 placed more (`scale.0004`, `scale.0010`, §5). The fake's "both-reject" frames are mostly frames where libliftoff on the fake places only part of the layers; on the board `driver_real` falls back to the composition layer and reports `accept` with the same partial placement (inferred from the placement counts).

## 7. Torizon confirmation (observed (verdin-am62p, 2026-12-18))

[`torizon-check.txt`](liftoff-board-sweep-verdin-am62p-2026-12-17/torizon-check.txt) holds `scripts/am62p-torizon-check.sh` before (08:02:26Z) and after (08:05:29Z) the run, then a plain ssh read after it. Last lines after the run, verbatim:

```
KERNEL 6.6.138-7.6.1
BOOT_ID <boot-id-1>
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
rc=0
```

The plain ssh read printed `6.6.138-7.6.1`, `ID=torizon`, `NAME="Torizon OS"`, `VERSION="7.6.1+build.38 (scarthgap)"`, ` 08:05:31 up 42 min`, `remoteproc0` `offline`, `slint-fx-demo Up 18 seconds`. The boot id before and after was compared as raw values on the host: **equal** (written `<boot-id-1>`). `PROC_UPTIME` went from 2349.92 s to 2532.30 s, and the same ostree deployment (`* torizon ea00696984e9…`, `7.6.1+build.38-tcbuilder.20260708041001`) was booted. **The board was not rebooted and stayed on its Torizon boot chain.** Nothing was installed; the boot chain, U-Boot environment, device tree, remoteproc and R5F were not touched.

## 8. Comparison with the 35-frame run of 2026-12-14

[`liftoff-board-verdin-am62p-2026-12-14.md`](liftoff-board-verdin-am62p-2026-12-14.md) ran 35 hand-made frames on the same board and kernel: `advise-more-planes=34 not-compared(liftoff-skipped)=1` (observed verdin-am62p, 2026-12-14, as that page states).

- **blend=opaque.** On 2026-12-14 libliftoff placed no `blend=opaque` layer (tidss has no `None` blend; `driver_real` asks value 2). The generated set has no opaque layer (baseline §3: 911 `premul`, 47 `coverage`), so that refusal could not recur, and it did not: libliftoff placed at least one layer on 310 of 313 frames (observed (verdin-am62p, 2026-12-18)). The blend enum line is unchanged (`opaque=2 premul=0 coverage=1`), so the 2026-12-14 cause still stands for opaque layers (inferred). This run therefore is the first on this board where libliftoff's allocation on tidss is exercised at all; on the 35-frame run its classes said nothing about it.
- **zpos 0..1 typed Boolean.** The Rust side ran only 7 single-layer frames, so composition-drm's reading of the writable 0..1 zpos as fixed (2026-12-14 §5.3, lead L-b) was not exercised and is neither confirmed nor refuted here. libliftoff placed layers on both planes in 231 frames; in 223 the layer on 31 has the lower `z`, in 8 (`tie.*`) the two `z` are equal, and in none is the layer on 31 above the one on 41 ([`liftoff-zpos-order.txt`](liftoff-board-sweep-verdin-am62p-2026-12-17/liftoff-zpos-order.txt), observed (verdin-am62p, 2026-12-18)). So no crossed zpos was asked of the kernel this time either.
- **Scaling.** 2026-12-14 saw 2x up / 2x down / NV12 2x up accepted on 41. This run adds 4x up and down and a 16x down (§5) accepted on 41; every scaled layer libliftoff placed went to 41, so the lite pipe's scaling refusal (lead L-c) is still untested.
- **Kernel refusals.** 2026-12-14: none. 2026-12-18: none of a final request; 6 `ADDFB2` `EINVAL` on 4-pixel-wide buffers, a case the 35-frame file did not have.
- **Display handling.** The same: container stopped and restarted by the helpers, `DISPLAY-GUARD none`, the CRTC lit throughout (`enabled`, `dpms=On`), one boot.

## 9. Limits

- One run, one boot, one board; observations of this kernel only.
- The Rust planners took part on 7 single-layer frames only. The comparison the generated set was made for (Rust against libliftoff over `zperm`, `alpha0`, `fmt`, `rand`) needs `liftoff-crosscheck real` to make the other formats (a `crates/` / tool change, outside this item).
- libliftoff times are single samples at an unpinned `schedutil` clock.
- The kernel log was not captured, so intermediate libliftoff `TEST_ONLY` refusals are not counted.
- No picture was checked; nothing was committed.
- A53 Linux path only; no R5F, remoteproc, yakogl or M3-03 scene. Portability evidence; no milestone is claimed.

## 10. Method

```
# host (task machine); <board> is the ssh destination from the lease
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh                       # driver_real
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml   # liftoff-crosscheck
bash tools/liftoff-crosscheck/build-liftoff.sh                               # fake driver
(cd tools/liftoff-crosscheck && cargo run --release -- sweep topologies/am62p-verdin.xcheck --driver <drv> --out $TMPDIR/sweep/am62p-verdin --frame-budget-ms 1000)
sha256sum $TMPDIR/sweep/am62p-verdin/am62p-verdin/*.xcheck                  # against baseline §4.1 -> sha256-check.txt
AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh                      # before
BOARD_SSH=<board> bash scripts/liftoff-board-sweep.sh --sweep-dir <dir> --out <res> --bin-dir <bin> \
    --device /dev/dri/card0 --iterations 100 --timeout-ns 1000000000 --dry-run
ssh <board> -- mktemp -d /tmp/lg.XXXXXX                                     # display-guard.sh + helpers copied there
WORK=... BOARD=<board> bash helpers/host-session.sh <repo> <dir> <res> <bin> <guard dir>   # trap restore EXIT; stop; sweep; restore
ssh <board> -- 'rm -rf <guard dir>; ls -d <guard dir>'
AM62P_SSH_DEST=<board> sh scripts/am62p-torizon-check.sh                      # after; plus ssh uname -r, /etc/os-release, uptime
python3 -I scripts/liftoff-real-table.py --summary --board verdin-am62p <10 result.txt>
liftoff-crosscheck run <chunk> --driver <fake driver>                       # per chunk, predictions
python3 -I scripts/liftoff-sweep-vs-fake.py --model full|structural --predicted ... --board ...
# every raw file: paths -> $TMPDIR/<repo>, boot id -> <boot-id-1>, then scripts/redact-board-log.sh
```

`scripts/check-no-board-secrets.sh -- docs/liftoff-board-sweep-verdin-am62p-2026-12-17/` reports `clean (files)`; `scripts/check-no-farm-ids.sh` over the page and every raw file reports `clean`; `scripts/check-no-sweep-frames.sh` is clean.
