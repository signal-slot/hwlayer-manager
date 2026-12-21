# libliftoff cross-check on a real kernel: NanoPC-T6 (RK3588 / VOP2), composition layer with an AFBC composition buffer (lead L-d), 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page runs the board check of [`liftoff-afbc-composition-buffer-design.md`](liftoff-afbc-composition-buffer-design.md) §8 ("the design"). The frame file has `liftoff-composition-layer on` plus `liftoff-composition-modifier 0x0800000000000041`, so `driver_real` makes the composition framebuffer as Arm AFBC (16x16, SPARSE) XR24 instead of linear XR24. The question is whether libliftoff then puts the composition layer on primary Cluster 33 (`comp=33`). The driver code for that opt-in is commit `8b18d552` (spec: `tools/liftoff-crosscheck/c/real/PROTOCOL-real.md` "Composition modifier"). The comparison baseline is the linear comp run of [`liftoff-board-nanopc-t6-2026-12-14-b.md`](liftoff-board-nanopc-t6-2026-12-14-b.md) §5.2 ("page `-b`") and of [`liftoff-board-nanopc-t6-2026-12-15.md`](liftoff-board-nanopc-t6-2026-12-15.md) ("the 2026-12-15 page").

**Answer (observed (nanopc-t6, 2026-12-15)):**
- With the AFBC composition buffer, **libliftoff puts the composition layer on Cluster 33 on frames 14, 15, 16, 24 and 34 (`comp=33`)**. Every other frame is unchanged with `comp=-`. No frame gives `skipped:addfb-*` or `skipped:comp-layout`.
- On frames 14, 15, 16 and 34, libliftoff places **3** layers, on Esmart 63, 69 and 75, not the 4 the design predicted. In every trial that adds Esmart 57 as a fifth active plane next to Cluster 33 and Esmart 63, 69 and 75, the kernel refuses the `TEST_ONLY` commit with `EINVAL` (libliftoff's `--verbose` log, §5).
- Frame 24 gives `placed=0/2 comp=33`, as predicted.

The session ran on the same FriendlyElec NanoPC-T6, kernel and frame file, on 2026-12-15 from 12:03:16Z to 12:04:06Z (board UTC), all in one boot. Four DRM sessions ran, all `TEST_ONLY` only:
- three runner runs: the unchanged frame file (`run-plain`), its linear composition-layer copy (`run-comp-linear`) and its AFBC composition-layer copy (`run-comp-afbc41`);
- one direct `driver_real --verbose` run on frames 14, 24 and 34 of the AFBC copy (`verbose-afbc`).

Nothing was committed to the display. **All three runs of `scripts/liftoff-board-run.sh` printed `restore: ok` and `run: ok` and exited 0. The display guard restore printed `DISPLAY-GUARD none` and `restore exit 0`** (§2).

The result describes one device, one kernel and one boot. **It is portability evidence only and says nothing about M1, M2 or M3. No milestone claim is made, and no hardware milestone is claimed.** The composition buffer is zero-filled and never committed, so **nothing here is about scanout or AFBC content**: only `TEST_ONLY` accepted it. No speed claim is made for either planner.

Raw files are in `liftoff-board-nanopc-t6-2026-12-15-afbc-comp/`:
- `run-plain/`, `run-comp-linear/`, `run-comp-afbc41/` hold the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt`, `summary.txt`), plus:
  - `script-stdout.txt`, `script-stderr.txt` (empty) and `script-exit.txt`;
  - `before.txt`: board UTC, load and CPU frequencies just before the run.
- `verbose-afbc/` holds:
  - `nanopc-t6-rk3588-comp-afbc41-f14-f24-f34.xcheck`, the trimmed AFBC copy;
  - `liftoff.out`;
  - `driver.err`, libliftoff's debug log (1240 lines);
  - `session.txt`;
  - `tally.py` and `tally.txt`, the per-plane trial tally of §5.
- `nanopc-t6-rk3588-comp.xcheck` is the linear composition copy (`scripts/liftoff-frame-variant.sh --comp`). `nanopc-t6-rk3588-comp-afbc41.xcheck` is the same copy plus the modifier line (§7).
- `conditions-before.txt` and `conditions-after.txt` hold the read-only board state. `display-stop.txt` and `display-restore.txt` hold the output of `scripts/display-guard.sh`.
- `compare/` holds the `scripts/liftoff-real-compare.py` outputs (§4).
- `session.sh` is the exact host-side session.

Every board output went through the session's scrub (ssh target words to `<board>`) and `scripts/redact-board-log.sh`. Every file of the directory was then passed through `scripts/redact-board-log.sh` again and came out unchanged. `scripts/check-no-board-secrets.sh` reports the page and the directory clean. As on the earlier pages, the board's product slug equals the ssh host word, so the fixture path in `result.txt` reads `fixtures/rk3588-<board>-2026-12-13.probe.txt`. The verbose log's `Layer 0x…` values are libliftoff's heap pointers in the `driver_real` process.

## 1. Versions and setup (2026-12-15)

| Item | Value |
| --- | --- |
| Board | FriendlyElec NanoPC-T6 (RK3588, VOP2), the same unit and Armbian image as on the earlier NanoPC-T6 pages |
| Kernel | `6.18.55-current-rockchip64` (`conditions-before.txt`, runner `header.txt`) |
| Boot | btime 2026-12-15 01:54:09Z, boot-id prefix `eb15071d9da4`, up 10 h 09 min at the start and at the end. This is the same boot as the 2026-12-15 page (06:31Z) and as the `-leads` session of the same day (11:43Z to 11:46Z, on its branch, not yet merged). The board was not rebooted; console, KVM and power were not used. Observed (nanopc-t6, 2026-12-15) |
| DRM driver | `rockchip` 1.0.0 on `/dev/dri/card0`. Blend enum `opaque=2 premul=0 coverage=1` (every `driver.err`) |
| libliftoff, libdrm | libliftoff pin `c4226a7` (commit `c4226a79b7a5`); `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver |
| Repository commit | **`db3953f4a2e4`**, the `main` tip of this task's workspace. It contains `8b18d552` (L-d driver code) and the L-e commits. No file under `tools/liftoff-crosscheck/` or `scripts/` was changed |
| Driver build | `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64. Toolchain: Ubuntu clang 18.1.3 and GNU ld from the bootstrapped `binutils-aarch64-linux-gnu 2.44-3`. Debian arm64 sysroot: `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19`. The script fetched all of these into a fresh dependency cache. **At this commit the unchanged script fails** with clang 18: there are 6 `-Wsometimes-uninitialized` errors under `-Werror` in the `--composition-layout` branch of `main()` in `driver_real.c` (lines 1264-1271). The variables `w`, `h` and `m` are flagged after `usage()`, which exits but is not marked `noreturn` (read from source). The driver was built from the unchanged source and unchanged script, with a host `clang` wrapper first on `PATH`. The wrapper appends `-Wno-error=sometimes-uninitialized`, so the 6 diagnostics stay warnings. The board runs never take that code path (read from source). The `-leads` page met the same failure (via `CCC_OVERRIDE_OPTIONS`) |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static, rustc 1.100.1 (`20ddd0171` 2026-11-25) |
| Frame files | **plain**: `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck`, unchanged (35 frames, `output=81`, `profile generic`). **Linear comp**: `nanopc-t6-rk3588-comp.xcheck`, the same file plus `liftoff-composition-layer on` and one variant comment after `origin`. **AFBC comp**: `nanopc-t6-rk3588-comp-afbc41.xcheck`, the linear comp copy plus the line `liftoff-composition-modifier 0x0800000000000041` right after `liftoff-composition-layer on`. The frame-variant script of this commit has no `--comp-modifier` option. **Verbose**: lines 1-306 of the AFBC copy (header, both directives, topology, buffers), one comment, then frames `combo-5-layers` (14), `combo-rotate-90` (24) and `combo-8-layers-beyond-planes` (34), unchanged, as frames 0, 1 and 2 |
| Runner options | login as root, so no `BOARD_SUDO`; `--device /dev/dri/card0`, `--iterations 100`. No `--display-unit`, because no display unit was active (§2.1) |
| Output | CRTC 81 (`video_port0`, HDMI-A-1), 1920x1080. HDMI-A-2 disconnected. Observed (nanopc-t6, 2026-12-15) |
| Timing conditions | Governor `ondemand` on all three policies, **not changed**; runs unpinned. 1-minute load 0.10 before the session, 0.09-0.16 just before each runner run, 0.21 after. No compositor, display manager or GL client. `fuser` lists no process on `/dev/dri/*`. Observed (nanopc-t6, 2026-12-15) |

The composition buffer of the AFBC run is defined in `PROTOCOL-real.md` "Composition modifier" (read from source). For 1920x1080 and `0x…41` (16x16 blocks), its layout gives `aligned 1920x1088`, `n = 8160` blocks, `afbc_size = 8486400` bytes, and a dumb buffer of 1920 x 1105 at 32 bpp (inferred from the formula; the design §3.1 gives the same 8486400). `run-comp-afbc41/driver.err` names the modifier (`composition-modifier: 0x0800000000000041`) and holds no error line. The driver made the framebuffer on every frame: no `skipped:` line other than frame 29's `unsupported-format`. Observed (nanopc-t6, 2026-12-15).

## 2. Session, display state and verdict lines (2026-12-15)

### 2.1 Board as found (observed (nanopc-t6, 2026-12-15), 12:03:16Z, read only)

From `conditions-before.txt`:
- All sixteen display units known to `display-guard.sh` are `inactive`; `getty@tty1` is `active`.
- No display process is running, and `fuser` lists no process on `/dev/dri/*`.
- `card0-HDMI-A-1` is `connected` with first mode `1920x1080`; `card0-HDMI-A-2` is `disconnected`.
- debugfs `state`: plane 33 (`Cluster0-win0`) is on `video_port0` with fb 90, "allocated by [fbcon]"; CRTC 81 shows `enable=1 active=1`.
- Governor `ondemand` on policy0, policy4 and policy6.
- dmesg has 1301 lines; `/tmp` has 6 entries; there is no harness directory and no harness process.

**Display guard around the whole session**, as on the earlier pages: `scripts/display-guard.sh` was copied to its own `mktemp -d /tmp/lg.XXXXXX` directory on the board. It ran before the first DRM program and after the last. `display-stop.txt` (12:03:19Z) shows `detect exit 0`, `DISPLAY-GUARD none`, `stop exit 0` and `state file bytes: 0`. `display-restore.txt` (12:04:05Z), verbatim:

```
DISPLAY-GUARD none
restore exit 0
after: display-manager inactive
after: gdm inactive
after: lightdm inactive
after: sddm inactive
after: greetd inactive
after: weston inactive
getty tty1: active
exact-name harness processes: 0 0
guard directory removed
```

### 2.2 The runner's output (verbatim)

`run-comp-afbc41/script-stdout.txt` (runner exit 0):

```
SESSION start=2026-12-15 12:03Z (host UTC) kernel=6.18.55-current-rockchip64 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card0-HDMI-A-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver rockchip, result in result.txt
classes: advise-more-planes=1 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=32
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

`run-plain` and `run-comp-linear` printed the same lines except for the `classes:` line, which was `advise-more-planes=1 liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=28` for plain and `advise-more-planes=5 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=28` for linear comp. The verdict lines, one per runner run, give the last two lines of `script-stdout.txt` and `script-exit.txt`:

```
run-plain: restore: ok run: ok runner exit 0
run-comp-linear: restore: ok run: ok runner exit 0
run-comp-afbc41: restore: ok run: ok runner exit 0
```

Every `script-stderr.txt` and `crosscheck.err` is empty. Each runner `driver.err` holds the driver and blend-enum lines, plus the `composition-modifier:` line in the AFBC run. The verbose run (`verbose-afbc/session.txt`, 12:04:00Z to 12:04:02Z host UTC) printed `driver_real exit 0` and `work directory removed`. The runner does not forward `--verbose`, so `driver_real` ran directly over ssh in its own `mktemp -d /tmp/lv.XXXXXX` directory, inside the same display guard.

### 2.3 Board after the session (observed (nanopc-t6, 2026-12-15), 12:04:06Z, read only)

`diff conditions-before.txt conditions-after.txt` shows only the date, the uptime line and the load average. **Same boot:** btime `1797299649` (2026-12-15 01:54:09Z) and `boot-id-sha256-12 eb15071d9da4` are identical in both files. The following are also unchanged:
- the units and `getty@tty1`;
- no display process and no `/dev/dri` user;
- both connectors and the mode;
- plane 33 still on the fbcon fb 90, and CRTC 81 `enable=1 active=1`;
- the governors and frequency limits;
- 1301 dmesg lines, so the kernel printed no message during the session, including for the `EINVAL` refusals of §5;
- 6 `/tmp` entries, with no harness directory and no harness process.

**The board was left as found.** Nothing was installed. The board was not rebooted and no module was loaded. The governor, DRM, udev, seat and boot configuration were not changed.

## 3. Per-frame results (observed (nanopc-t6, 2026-12-15))

### 3.1 Frames 14, 15, 16, 24 and 34

From `liftoff.out` of each run. `comp` is the plane of libliftoff's composition layer; the plain run has no composition layer.

| frame | name | plain | linear comp | AFBC comp (`0x…41`) | design §8 expected | `comp=33` held | `advise` (AFBC run) | class: plain / linear / AFBC |
|---|---|---|---|---|---|---|---|---|
| 14 | `combo-5-layers` | 4/5 on 57, 63, 69, 75 | 0/5, `comp=-` | **3/5 on 63, 69, 75, layers 0-1 composed, `comp=33`** | 4/5 on 57-75, `comp=33` | **yes** (placement 3, not 4) | 3/5 on 63, 69, 75, target 57 | `liftoff-more-planes` / `advise-more-planes` / **`same-split`** |
| 15 | `combo-6-layers` | 4/6 on 57-75 | 0/6, `comp=-` | **3/6 on 63, 69, 75, layers 0-2 composed, `comp=33`** | 4/6, `comp=33` | **yes** (placement 3, not 4) | 3/6 on 63, 69, 75, target 57 | `liftoff-more-planes` / `advise-more-planes` / **`same-split`** |
| 16 | `combo-7-layers` | 4/7 on 57-75 | 0/7, `comp=-` | **3/7 on 63, 69, 75, layers 0-3 composed, `comp=33`** | 4/7, `comp=33` | **yes** (placement 3, not 4) | 3/7 on 63, 69, 75, target 57 | `liftoff-more-planes` / `advise-more-planes` / **`same-split`** |
| 24 | `combo-rotate-90` | 0/2 | 0/2, `comp=-` | **0/2, both composed, `comp=33`** | 0/2, `comp=33` | **yes** | 1/2 on 57, target 63 | `advise-more-planes` in all three |
| 34 | `combo-8-layers-beyond-planes` | 4/8 on 57-75 | 0/8, `comp=-` | **3/8 on 63, 69, 75, layers 0-4 composed, `comp=33`** | 4/8, `comp=33` | **yes** (placement 3, not 4) | 3/8 on 63, 69, 75, target 57 | `liftoff-more-planes` / `advise-more-planes` / **`same-split`** |

Every verdict in the three runs is `accept`, apart from frame 29. `run-comp-afbc41/liftoff.out`, verbatim, for the five frames:

```
frame 14 combo-5-layers liftoff verdict=accept placed=3/5 planes=0:-,1:-,2:63,3:69,4:75 composed=0,1 apply_ns=8746435 test_ns=68247 comp=33
frame 15 combo-6-layers liftoff verdict=accept placed=3/6 planes=0:-,1:-,2:-,3:63,4:69,5:75 composed=0,1,2 apply_ns=17914895 test_ns=44914 comp=33
frame 16 combo-7-layers liftoff verdict=accept placed=3/7 planes=0:-,1:-,2:-,3:-,4:63,5:69,6:75 composed=0,1,2,3 apply_ns=44531310 test_ns=45206 comp=33
frame 24 combo-rotate-90 liftoff verdict=accept placed=0/2 planes=0:-,1:- composed=0,1 apply_ns=39081 test_ns=7000 comp=33
frame 34 combo-8-layers-beyond-planes liftoff verdict=accept placed=3/8 planes=0:-,1:-,2:-,3:-,4:-,5:63,6:69,7:75 composed=0,1,2,3,4 apply_ns=184034 test_ns=12541 comp=33
```

### 3.2 The other frames

Frames 0-13, 17-23 and 25-33 of the AFBC run are the same as in the linear comp run in every field `scripts/liftoff-real-compare.py` compares: 31 frames are `same` (§4). All have `comp=-`: `run-comp-afbc41/liftoff.out` has 30 lines with `comp=-` and 5 with `comp=33`. Frame 29 stays `skipped:unsupported-format` (unknown fourcc), with `comp=-` as the protocol says for skipped lines. No line in any run is `skipped:addfb-*` or `skipped:comp-layout`.

## 4. Comparisons (observed (nanopc-t6, 2026-12-15))

`scripts/liftoff-real-compare.py`, run unchanged; outputs in `compare/`:

| Comparison | same | changed | File |
| --- | --- | --- | --- |
| 2026-12-15 page plain-1 → this plain | 35 | 0 | `compare-12-15-plain-1-plain.md` |
| 2026-12-15 page comp → this linear comp | 35 | 0 | `compare-12-15-comp-comp-linear.md` |
| page `-b` comp (2026-12-14) → this linear comp | 35 | 0 | `compare-12-14-b-comp-comp-linear.md` |
| this linear comp → this AFBC comp | 31 | 4 (14, 15, 16, 34) | `compare-comp-linear-comp-afbc41.md` |
| this plain → this AFBC comp | 31 | 4 (14, 15, 16, 34) | `compare-plain-comp-afbc41.md` |

| Class (`advise` against libliftoff) | plain (2026-12-15) | linear comp (2026-12-15) | AFBC comp (2026-12-15) |
| --- | --- | --- | --- |
| `same-split` | 28 | 28 | **32** (adds 14, 15, 16, 34) |
| `liftoff-more-planes` | 5 (14, 15, 16, 25, 34) | 1 (25) | 1 (25) |
| `advise-more-planes` | 1 (24) | 5 (14, 15, 16, 24, 34) | 1 (24) |
| `not-compared(liftoff-skipped)` | 1 (29) | 1 (29) | 1 (29) |

- The plain and linear comp runs reproduce the earlier pages exactly. The linear comp run gives `placed=0/n`, `comp=-` on 14, 15, 16 and 34, as on page `-b` §5.2 and on the 2026-12-15 page §3.
- In the AFBC run, libliftoff and `advise` make **the same split** on 14, 15, 16 and 34. Both put the top three layers on 63, 69 and 75 and compose the rest. libliftoff composes into its composition layer on Cluster 33; `advise` composes into its target on Esmart 57 (`advise_target=57`, blockers `Combination`). The comparison script compares placed and composed layers, not the composition target's plane, so these frames are `same-split`.
- Frame 24 stays `advise-more-planes`. `advise` places the unrotated layer on 57 and composes the rotated one into its target on 63. libliftoff composes both into Cluster 33, because `plane_apply` refuses `rot90` on every Esmart plane (`incompatible properties`, §5).

## 5. libliftoff's plane choice: the `--verbose` run of frames 14, 24 and 34 (observed (nanopc-t6, 2026-12-15))

`verbose-afbc/liftoff.out`, verbatim. The trimmed file numbers frames 14, 24 and 34 as 0, 1 and 2:

```
frame 0 combo-5-layers liftoff verdict=accept placed=3/5 planes=0:-,1:-,2:63,3:69,4:75 composed=0,1 apply_ns=11399327 test_ns=44915 comp=33
frame 1 combo-rotate-90 liftoff verdict=accept placed=0/2 planes=0:-,1:- composed=0,1 apply_ns=796218 test_ns=36165 comp=33
frame 2 combo-8-layers-beyond-planes liftoff verdict=accept placed=3/8 planes=0:-,1:-,2:-,3:-,4:-,5:63,6:69,7:75 composed=0,1,2,3,4 apply_ns=3066750 test_ns=47248 comp=33
done frames=3
```

These are the same placements as in the runner run. The `apply_ns` values include writing the debug log and are not timing samples.

**Plane 33 now takes the composition layer.** Frame 14's search starts as follows (`driver.err` lines 101-116; the composition layer is `0x107d800`, FB 98, 1920x1080, zpos 0):

```
libliftoff: Performing allocation for plane 33 (1/7)
libliftoff:  Layer 0x107d800 -> plane 33: success
libliftoff:   Performing allocation for plane 75 (2/7)
libliftoff:    Layer 0x107d390 -> plane 75: success
libliftoff:     Performing allocation for plane 69 (3/7)
libliftoff:      Layer 0x107cf20 -> plane 69: success
libliftoff:       Performing allocation for plane 51 (4/7)
libliftoff:        Layer 0x107c230 -> plane 51: has composited layer on top
libliftoff:       Performing allocation for plane 45 (5/7)
libliftoff:        Layer 0x107c230 -> plane 45: has composited layer on top
libliftoff:       Performing allocation for plane 63 (6/7)
libliftoff:        Layer 0x107cab0 -> plane 63: success
libliftoff:         Performing allocation for plane 57 (7/7)
libliftoff:          Layer 0x107c670 -> plane 57: test-only commit failed (Invalid argument)
libliftoff:          Layer 0x107c230 -> plane 57: has composited layer on top
libliftoff:         Found a better allocation with score=3
```

On the 2026-12-15 page the same step printed no line for plane 33: libliftoff skipped it silently for the linear buffer. Here `Layer … -> plane 33: success` printed once per frame. So `plane_check_layer_fb` now passes plane 33 for the AFBC framebuffer, and the kernel accepted a `TEST_ONLY` commit with it (each `success` line follows an accepted `device_test_commit`, read from source, libliftoff `c4226a7` `alloc.c` `output_choose_layers`).

**The searches end with** (lines 784-788, 882-883, 1236-1240):

```
libliftoff: Found plane allocation for output 81 (score: 3, candidate planes: 7, tests: 137):
libliftoff:   Layer 0x107d800 -> plane 33
libliftoff:   Layer 0x107d390 -> plane 75
libliftoff:   Layer 0x107cf20 -> plane 69
libliftoff:   Layer 0x107cab0 -> plane 63
libliftoff: Found plane allocation for output 81 (score: 0, candidate planes: 7, tests: 1):
libliftoff:   Layer 0x107cf20 -> plane 33
libliftoff: Found plane allocation for output 81 (score: 3, candidate planes: 7, tests: 11):
libliftoff:   Layer 0x1082bb0 -> plane 33
libliftoff:   Layer 0x1082770 -> plane 75
libliftoff:   Layer 0x107e470 -> plane 69
libliftoff:   Layer 0x107c230 -> plane 63
```

**Why 3 and not 4: the kernel refuses Esmart 57 as the fifth plane.** `verbose-afbc/tally.txt` (`tally.py`) counts each trial line by the planes already allocated in its branch:

| Trial (frames 14 / 34) | result | count f14 | count f34 |
|---|---|---|---|
| 57 with 33, 63, 69, 75 already allocated | `test-only commit failed (Invalid argument)` | 24 | 1 |
| 57 with 63, 69, 75 (no 33) | `success` | 24 | 1 |
| 63 with 33, 69, 75 | `success` | 24 | 1 |
| 69 with 33, 75, and 75 with 33 | `success` | 12 + 4 | 1 + 1 |

- Every trial with Cluster 33 (AFBC) and four Esmart planes failed with `EINVAL`: 25 of 25. Every trial with 33 and up to three Esmart planes, or with four Esmart planes and no 33, was accepted. Observed (nanopc-t6, 2026-12-15).
- Four Esmart planes alone are accepted: frame 13 gives 4/4 on 57-75 in all three runs. Four Esmart planes without 33 are refused by libliftoff itself (`Cannot skip composition: some layers are missing a plane`, 24 times for frame 14, once for frame 34), not by the kernel.
- So the best valid allocation is the composition layer on 33 plus the top three layers on 75, 69 and 63, with score 3. The search then stops early (`Early-exit because 3 is the best possible score`, 42 times for frame 14 and 8 times for frame 34).
- **Why the kernel refuses this combination is not checked.** dmesg printed nothing (1301 lines before and after), the kernel's DRM debug output was not enabled, and the VOP2 source of this kernel was not read for this page. Whether the limit is the number of active windows on one video port, an AFBC-related limit for Cluster 0 together with Esmart 0 (plane 57), or a bandwidth check is open (not checked).
- **No `test-only commit failed` other than plane 57** printed. No line names plane 39, which is still not among the 7 candidate planes, as before. Clusters 45 and 51 refuse every frame layer with `has composited layer on top` (frame 14: 61 and 63 times). This is the same zpos rule the 2026-12-15 page §5.2 read from source.

**Frame 24.** Every Esmart plane refuses the `rot90` layer with `incompatible properties` (`plane_apply` returns `EINVAL` before any commit; read from source). The full-screen layer under it is refused with `has composited layer on top`. The search makes one test, the composition layer alone on 33, which is accepted. That gives `score: 0`, which beats `-1`, so it is valid (design §8, read from source there).

## 6. The design's predictions (design §8), point by point (2026-12-15)

| Design §8 | What it predicted (inferred, design) | What was observed (nanopc-t6, 2026-12-15) | Held? |
|---|---|---|---|
| all frames | no `skipped:addfb-*`, no `comp-layout` | none on any frame; `driver.err` without error lines | **held** |
| 14, 15, 16, 34 | `placed=4/n` on 57, 63, 69, 75, rest composed, `comp=33`, accept | `placed=3/n` on 63, 69, 75, rest composed, `comp=33`, accept | **`comp=33` held; 4 Esmart layers did not** (57 refused by `TEST_ONLY` `EINVAL` next to AFBC 33 and three Esmart planes) |
| 24 | `placed=0/2`, `comp=33` | `placed=0/2`, `comp=33` | **held** |
| 0-13, 17-23, 25-28, 30-33 | unchanged, `comp=-` | unchanged against the linear comp run (31 frames `same`), `comp=-` | **held** |
| 29 | unchanged (skipped) | `skipped:unsupported-format`, `comp=-` | **held** |

The three questions of design §8:
- **(a) Does the kernel accept a dumb-backed AFBC framebuffer at ADDFB2? Yes.** There is no `skipped:addfb-EINVAL` on any frame, so the design's fallback `0x0800000000000001` was not needed and not run. Libliftoff's `--verbose` log shows plane 33 accepting the framebuffer in a `TEST_ONLY` commit. Observed (nanopc-t6, 2026-12-15). This says nothing about AFBC content or scanout: the buffer is zero-filled and never committed.
- **(b) Does `TEST_ONLY` accept the composition layer on 33 next to 4 Esmart layers? No; next to 3, yes.** With 33 and four Esmart planes, the commit fails with `EINVAL` on plane 57 (25 of 25 trials, frames 14 and 34). With three Esmart planes it succeeds. libliftoff then settles on `comp=33` plus 3 layers. Observed (nanopc-t6, 2026-12-15). The cause of the refusal is not checked (§5).
- **(c) The like-for-like comparison with `advise`.** The design inferred that frames 14-16 and 34 "may turn to `liftoff-more-planes`". **They turned to `same-split`.** libliftoff places the same 3 layers on the same planes (63, 69, 75) as `advise`, and composes the same lower layers. The difference is only where the composition goes: Cluster 33 (AFBC) for libliftoff, Esmart 57 for `advise`. Frame 24 stays `advise-more-planes`. Observed (nanopc-t6, 2026-12-15).
- **Timing (design: "`apply_ns` should grow"): not settled, and no speed claim.** The AFBC run's single samples for frames 14 / 15 / 16 / 34 were 8.75 / 17.91 / 44.53 / 0.18 ms. The linear comp run in the same boot gave 2.01 / 4.92 / 57.90 / 0.20 ms, and the plain run 0.25 / 0.38 / 0.55 / 0.09 ms (n=1 each, observed (nanopc-t6, 2026-12-15)). The searches differ: the AFBC search makes 137 tests for frame 14, the 2026-12-15 page's linear comp search 208. So these figures compare different work and say nothing about either planner's speed.

## 7. Method (2026-12-15)

The ssh destination is written `<board>`; it was taken from the lease environment and not written to any file.

```
# host, repository root at db3953f4a2e4
PATH=<dir with a clang wrapper appending -Wno-error=sometimes-uninitialized>:$PATH \
  bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh                        # -> liftoff-real-driver
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml    # -> liftoff-crosscheck
# BIN: driver_real (= liftoff-real-driver), liftoff-crosscheck
R=docs/liftoff-board-nanopc-t6-2026-12-15-afbc-comp
F=tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck
scripts/liftoff-frame-variant.sh --comp $F $R/nanopc-t6-rk3588-comp.xcheck
awk '{print} /^liftoff-composition-layer on$/{print "liftoff-composition-modifier 0x0800000000000041"}' \
    $R/nanopc-t6-rk3588-comp.xcheck > $R/nanopc-t6-rk3588-comp-afbc41.xcheck
# trimmed verbose file: lines 1-306 of the AFBC copy, one comment, lines 379-386, 440-444, 497-507
#   -> $R/verbose-afbc/nanopc-t6-rk3588-comp-afbc41-f14-f24-f34.xcheck
BOARD_SSH=<board> BIN=BIN bash $R/session.sh state $R/conditions-before.txt
BOARD_SSH=<board> BIN=BIN bash $R/session.sh guard-stop     # display-guard detect + stop (none active)
BOARD_SSH=<board> BIN=BIN bash $R/session.sh plain          # runner, unchanged frame file
BOARD_SSH=<board> BIN=BIN bash $R/session.sh comp-linear    # runner, linear comp copy
BOARD_SSH=<board> BIN=BIN bash $R/session.sh comp-afbc      # runner, AFBC comp copy
BOARD_SSH=<board> BIN=BIN bash $R/session.sh verbose        # driver_real --device /dev/dri/card0 --verbose, trimmed file
BOARD_SSH=<board> BIN=BIN bash $R/session.sh guard-restore  # display-guard restore, remove the guard directory
BOARD_SSH=<board> BIN=BIN bash $R/session.sh state $R/conditions-after.txt
# runner options in all runs: --device /dev/dri/card0 --iterations 100 (no --display-unit)
P=docs/liftoff-board-nanopc-t6-2026-12-15
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-15-plain-1 --new-label 2026-12-15-afbc-plain \
    $P/run-plain-1/result.txt $R/run-plain/result.txt > $R/compare/compare-12-15-plain-1-plain.md
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-15-comp --new-label 2026-12-15-afbc-comp-linear \
    $P/run-comp/result.txt $R/run-comp-linear/result.txt > $R/compare/compare-12-15-comp-comp-linear.md
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-14-b-comp --new-label 2026-12-15-afbc-comp-linear \
    docs/liftoff-board-nanopc-t6-2026-12-14-b/run-comp/result.txt $R/run-comp-linear/result.txt > $R/compare/compare-12-14-b-comp-comp-linear.md
python3 -I scripts/liftoff-real-compare.py --old-label comp-linear --new-label comp-afbc41 \
    $R/run-comp-linear/result.txt $R/run-comp-afbc41/result.txt > $R/compare/compare-comp-linear-comp-afbc41.md
python3 -I scripts/liftoff-real-compare.py --old-label plain --new-label comp-afbc41 \
    $R/run-plain/result.txt $R/run-comp-afbc41/result.txt > $R/compare/compare-plain-comp-afbc41.md
python3 -I $R/verbose-afbc/tally.py $R/verbose-afbc/driver.err > $R/verbose-afbc/tally.txt
# every file through scripts/redact-board-log.sh (no file changed), then
scripts/check-no-board-secrets.sh -- docs/liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md $(find $R -type f)
scripts/liftoff-report-lint.sh docs/liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md
```

## 8. Limits of this run (2026-12-15)

- One boot of one board, one mode (1920x1080) and one modifier (`0x0800000000000041`). Each run is one sample per frame; the verbose run covers frames 14, 24 and 34 only. Frames 15 and 16 were not logged. Their `comp=33` with 3 layers is observed in the runner run, and the reason (57 refused) is inferred to be the same.
- `TEST_ONLY` only. The AFBC buffer is zero-filled, nothing was committed and no picture was looked at: no scanout claim and no AFBC-content claim.
- The cause of the `EINVAL` on plane 57 next to AFBC 33 and three Esmart planes is not checked (§5).
- The driver was built with one warning downgraded from an error (§1). The source and the build script are unchanged.

## 9. Leads for the planner (not done here, 2026-12-15)

- **`driver_real.c` does not build with the cross script's `-Werror` under clang 18** at `8b18d552` and later (§1). Marking `usage()` `__attribute__((noreturn))`, or initialising `w`, `h` and `m`, would fix it. The `-leads` page reports the same failure.
- **Why VOP2 refuses AFBC Cluster 33 plus four Esmart planes** (`EINVAL`, no dmesg line). A rerun with `drm.debug` set for atomic checks, or a reading of this kernel's `rockchip_drm_vop2.c` `atomic_check` paths, would name the limit. Changing `drm.debug` is a board-state change and would need restoring.
- **Fallback modifier `0x0800000000000001`** was not needed and was not run. A run with it would show whether the 57 refusal depends on SPARSE or on AFBC at all.
- **`advise` and libliftoff differ only in where the composition goes** on frames 14-16 and 34 (Esmart 57 against Cluster 33). The comparison script does not compare the composition target's plane, so the class hides this.
- `scripts/liftoff-frame-variant.sh` has no `--comp-modifier` option on this commit (design §6.3, last row). The copy here was made with `awk` (§7).
