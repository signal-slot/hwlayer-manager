# libliftoff cross-check on a real kernel: NanoPC-T6 (RK3588 / VOP2), lead L-a and repeated timings, 2026-12-14

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page follows up the first RK3588 run, [`liftoff-board-nanopc-t6-2026-12-13.md`](liftoff-board-nanopc-t6-2026-12-13.md) (cited below as "the 2026-12-13 page"; it is not edited here). It does two things on the same FriendlyElec NanoPC-T6, kernel and frame file:

1. **Lead L-a** (2026-12-13 page §5.3): why libliftoff took no Cluster plane (row B4). One `driver_real --verbose` run on a one-frame file holding only `combo-1-layer-full`, `TEST_ONLY` only, captured libliftoff's per-plane debug log (§3).
2. **WP5-06 next step 2**: the libliftoff times of 2026-12-13 were one sample per frame. The full 35-frame run was repeated 21 times through `scripts/liftoff-board-run.sh` (`driver_real` plus `liftoff-crosscheck real --iterations 100`), and `driver_real` alone 100 more times, so every libliftoff figure below is a median over 21 to 121 runs. `advise` and `Engine::plan+validate` medians are given across the 21 runner runs. The 22-23 µs `advise` outliers of frames 0, 20, 21, 24, 26 and 28 were looked into with pinned and sampled runs and a reordered frame file (§4.3).

**Every runner run printed `restore: ok` and `run: ok` (21 of 21), and the display guard printed `DISPLAY-GUARD none` and `restore exit 0`** (§2). Only `TEST_ONLY` commits were sent, and nothing was committed to the display.

The result describes one device, one kernel and one boot. **It is portability evidence outside milestones M1-M3. It is never claimed for a milestone, and no hardware milestone is claimed.** No speed advantage of either planner is claimed.

Raw files are in `liftoff-board-nanopc-t6-2026-12-14/`:
- `session.sh`: the host-side session, kept as the exact record of every board command (phases `state`, `guard-stop`, `la`, `runs`, `driver-only`, `pinned`, `sampled`, `guard-restore`). It reads the login from `BOARD_SSH` and writes it nowhere.
- `conditions-before.txt`, `conditions-after.txt`: the read-only board state before and after (time, uptime, load, governor and frequency per policy, CPU parts, display units, connectors, debugfs plane 33 and CRTC 81, dmesg line count, `/tmp` entries).
- `display-stop.txt`, `display-restore.txt`: `scripts/display-guard.sh` stop and restore around the whole session.
- `la-verbose/`: lead L-a. `combo-1-layer-full.xcheck` (the one-frame copy), `liftoff.out`, `driver.err` (the libliftoff debug log) and `session.txt`.
- `runs/run-01` to `runs/run-21`: one directory per runner run, with the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err`, `header.txt`, `summary.txt`), its stdout and stderr (`script-stdout.txt`, `script-stderr.txt`, empty), its exit status (`script-exit.txt`) and the load and frequencies read just before it (`before.txt`).
- `driver-only/`: 100 back-to-back `driver_real` runs on the full file in one board work directory (`liftoff-all.out`, `driver.err`, `session.txt`).
- `pinned/cpu0-01..05`, `pinned/cpu4-01..05`: `taskset -c 0` (Cortex-A55) and `taskset -c 4` (Cortex-A76) runs of `driver_real` and `liftoff-crosscheck real --iterations 100`.
- `sampled/run-01..05`: the same, unpinned, with the core of `liftoff-crosscheck` sampled every 20 ms (`psr.txt`).
- `order-probe/`: `order-probe.xcheck` (10 frames of the full file, unchanged, in another order) and five `taskset -c 4` runs of it.
- `medians.py` and its output `medians.md`: every median, p99 and range on this page, computed on the host with `python3 -I docs/liftoff-board-nanopc-t6-2026-12-14/medians.py docs/liftoff-board-nanopc-t6-2026-12-14 > docs/liftoff-board-nanopc-t6-2026-12-14/medians.md`.

Every board output went through the runner's own scrub (runner runs) or the same scrub in `session.sh`, and then `scripts/redact-board-log.sh`; running `scripts/redact-board-log.sh` again over every file of the directory changed nothing. As on 2026-12-13 the scrub replaces the ssh target's host word by `<board>`, which also shows in the fixture path of the `origin` line of each `result.txt`. `scripts/check-no-board-secrets.sh -- docs/liftoff-board-nanopc-t6-2026-12-14.md docs/liftoff-board-nanopc-t6-2026-12-14` reports `clean (files)`.

## 1. Versions, setup and conditions (2026-12-14)

| Item | Value |
| --- | --- |
| Board | FriendlyElec NanoPC-T6 (RK3588, VOP2), the same unit and Armbian image as on 2026-12-13 |
| Kernel | `6.18.55-current-rockchip64` (`conditions-before.txt`, runner `header.txt`), as on 2026-12-13 |
| DRM driver | `rockchip` 1.0.0 on `/dev/dri/card0` (`driver.err`); blend enum from the device `opaque=2 premul=0 coverage=1`, as on 2026-12-13 |
| libliftoff | pin `c4226a7` (commit `c4226a79b7a5`); libdrm `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64. Ubuntu clang 18.1.3, the bootstrapped GNU ld 2.44 (`binutils-aarch64-linux-gnu 2.44-3`), Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19`, fetched by the script into the dependency cache; the script was not changed |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static, rustc 1.100.1 (`20ddd0171` 2026-11-25), rust-lld |
| Repository commit | `a5dd97cf72c1` (both binaries built from it). Against the 2026-12-13 build commit `c792348f9e67`, `git diff` shows no change in `tools/liftoff-crosscheck/src`, `tools/liftoff-crosscheck/c`, its build script, `crates/composition-core`, `crates/composition-drm`, `Cargo.lock` or the NanoPC-T6 frame file; `crates/composition-fd` (a dependency of `composition-drm`) gained a `vgem` module that the cross-check does not call |
| Frame file | `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck`, 35 frames, `output=81`; for L-a, its one-frame copy `la-verbose/combo-1-layer-full.xcheck` |
| Runner options | login as root, so no `BOARD_SUDO`; `--device /dev/dri/card0`, `--iterations 100`, no `--display-unit` (no display unit was active) |
| CPU | 8 cores: cpu0-3 Cortex-A55 (`CPU part 0xd05`), cpu4-7 Cortex-A76 (`0xd0b`); observed (nanopc-t6, 2026-12-14) |
| Governor | `ondemand` on all three policies: policy0 (cpu0-3) 408-1800 MHz, policy4 (cpu4-5) and policy6 (cpu6-7) 408-2400 MHz. **Not changed.** Runner runs unpinned; the pinned runs used `taskset` on the two programs only (§4.3); observed (nanopc-t6, 2026-12-14) |
| Uptime and load | up 18 h 15 min at the start (04:20Z); load average 0.19 / 0.20 / 0.17 before, 0.38 to 0.96 (1-minute) just before each runner run, 0.35 / 0.44 / 0.31 after (04:27Z); observed (nanopc-t6, 2026-12-14) |
| Other activity | No compositor, display manager or GL client; `fuser` listed no process on `/dev/dri/*`; `getty@tty1` active; observed (nanopc-t6, 2026-12-14) |
| Session time | 2026-12-14 04:20Z to 04:27Z (host and board UTC) |

## 2. Session, display state and verdict lines (2026-12-14)

**Display as found** (04:20Z, read only, `conditions-before.txt`): all sixteen units `display-guard.sh` knows are `inactive`; no display process; no process on `/dev/dri/*`; `card0-HDMI-A-1` connected, first mode 1920x1080; HDMI-A-2 disconnected; CRTC 81 (`video_port0`) `enable=1 active=1`; plane 33 (`Cluster0-win0`) holds the fbcon framebuffer, XR24, modifier `0x0`; dmesg 900 lines; `/tmp` 6 entries.

**Display guard around the whole session.** `scripts/display-guard.sh` was copied to its own `mktemp -d /tmp/lg.XXXXXX` directory on the board and run before the first and after the last DRM program. `display-stop.txt` (04:20:09Z): `detect exit 0`, `DISPLAY-GUARD none`, `stop exit 0`, `state file bytes: 0`. `display-restore.txt` (04:27:25Z), verbatim:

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

**The runner's verdict lines.** Each of the 21 runner runs printed, as its last two lines (`runs/run-NN/script-stdout.txt`):

```
restore: ok
run: ok
```

21 of 21 runs exited 0 and printed `STEP driver_real exit=0`, `STEP liftoff-crosscheck exit=0`, `CLEANUP: board work directory removed` and `classes: advise-more-planes=1 liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=28`, the 2026-12-13 counts. `script-stderr.txt` is empty in every run.

**Sessions outside the runner** (the runner has no `--verbose` and no `taskset`). Each used its own `mktemp -d` directory on the board (`/tmp/la.XXXXXX` for L-a, `/tmp/lt.XXXXXX` for the timing variants), inside the display guard above, ran only `driver_real` and `liftoff-crosscheck real` (both send only `TEST_ONLY` commits), fetched the outputs and removed the directory; each printed `work directory removed`. Every `driver_real` exited 0 and every `liftoff-crosscheck` exited 0, except five order-probe attempts on a first probe file with a duplicated frame name, which `liftoff-crosscheck` refused while parsing (`duplicate frame two-planes`, exit 1, before opening the device for its planners); those outputs were discarded and the probe was rerun on the corrected file (§4.3).

**Post-run state** (04:27Z, read only, `conditions-after.txt`): identical to the state as found except time, uptime, load and the current frequency of policy6: units inactive, `getty@tty1` active, no harness process or directory, mode 1920x1080, CRTC 81 `enable=1 active=1`, plane 33 still the fbcon framebuffer (XR24, modifier `0x0`, 1920x1080), dmesg 900 lines (the session added no kernel log line), `/tmp` 6 entries.

The display is as found; it was never changed. Nothing was installed on the board. The board was not rebooted, no module was loaded, and no DRM, udev, seat, boot or cpufreq setting was changed.

## 3. Lead L-a: why libliftoff takes no Cluster plane (2026-12-14)

### 3.1 What ran (2026-12-14)

```
# host: la-verbose/combo-1-layer-full.xcheck = lines 1-303 (header, planes, buffers) and
#       354-357 (comment and frame combo-1-layer-full) of frames/board/nanopc-t6-rk3588.xcheck
ssh <board> -- mktemp -d /tmp/la.XXXXXX                                    # -> $W
scp driver_real la-verbose/combo-1-layer-full.xcheck <board>:$W/
ssh <board> -- 'cd $W && ./driver_real --device /dev/dri/card0 --verbose combo-1-layer-full.xcheck > liftoff.out 2> driver.err'
ssh <board> -- 'cat $W/liftoff.out'; ssh <board> -- 'cat $W/driver.err'    # -> la-verbose/
ssh <board> -- 'rm -rf $W'
```

(`session.sh la`; inside the display guard of §2.) `driver_real` registers the 7 planes whose `possible_crtcs` include CRTC 81 (default `--register crtc`) and sets on the one layer `FB_ID`, `SRC_*`, `CRTC_*`, `zpos` 0, `alpha` 65535, `pixel blend mode` 2 (opaque) and `rotation` 1. It sends no commit without `DRM_MODE_ATOMIC_TEST_ONLY`.

### 3.2 The log (observed (nanopc-t6, 2026-12-14))

`la-verbose/liftoff.out`:

```
frame 0 combo-1-layer-full liftoff verdict=accept placed=1/1 planes=0:75 composed=- apply_ns=346486 test_ns=32373
done frames=1
```

`la-verbose/driver.err`, the allocation part verbatim (the layer's property dump above it lists exactly the values of §3.1):

```
libliftoff: Disabling plane 33
libliftoff: Disabling plane 75
libliftoff: Disabling plane 69
libliftoff: Disabling plane 51
libliftoff: Disabling plane 45
libliftoff: Disabling plane 63
libliftoff: Disabling plane 57
libliftoff: Performing allocation for plane 33 (1/7)
libliftoff: Performing allocation for plane 75 (2/7)
libliftoff:  Layer 0x2ea5da70 -> plane 75: success
libliftoff:   Performing allocation for plane 69 (3/7)
libliftoff:   Performing allocation for plane 51 (4/7)
libliftoff:   Performing allocation for plane 45 (5/7)
libliftoff:   Performing allocation for plane 63 (6/7)
libliftoff:   Performing allocation for plane 57 (7/7)
libliftoff:   Found a better allocation with score=1
libliftoff: Performing allocation for plane 69 (3/7)
libliftoff: Early-exit because 1 is the best possible score
libliftoff: Found plane allocation for output 81 (score: 1, candidate planes: 7, tests: 1):
libliftoff:   Layer 0x2ea5da70 -> plane 75
```

The same assignment (layer 0 on Esmart 75) as on 2026-12-13 and in all 121 timing runs of §4.

**Per-plane result for plane 33 (observed (nanopc-t6, 2026-12-14)):** libliftoff started the allocation for plane 33 (`Performing allocation for plane 33 (1/7)`) and printed **no line for the layer on plane 33**: no `success`, no `test-only commit failed (<errno>)`, no `incompatible properties`, no zpos message. The allocation made **one** `TEST_ONLY` commit in total (`tests: 1`), and that one is the `success` on plane 75. So **no `TEST_ONLY` request with the layer on plane 33 was sent, and there is no kernel result or errno for plane 33.** The other Cluster planes, 45 and 51, are never reached for this layer: libliftoff's search descends from plane 75 with the layer already placed, and the search with plane 75 left empty stops at plane 69 (`Early-exit because 1 is the best possible score`). So their result is "not tried" in this frame (observed).

### 3.3 Why (read from source and inferred, 2026-12-14)

- **Read from source** (libliftoff `c4226a7` `alloc.c` `output_choose_layers`): after the `Performing allocation for plane` line, a layer is passed over **without a log line** only when (a) it already has a plane, (b) it is not visible, (c) it is already allocated in this branch (`check_layer_plane_compatible` returns false without logging only for this case), or (d) after a successful `plane_apply` and `layer_add_candidate_plane`, `layer->force_composition || !plane_check_layer_fb(plane, layer)`, in which case the request cursor is reset and the loop continues without a test commit. Every other way out logs a line (zpos checks, `has composited layer on top`, `incompatible properties` for `-EINVAL` from `plane_apply`, `Deadline exceeded`, `Early-exit`, `test-only commit failed`), and any other `plane_apply` error aborts the whole allocation.
- **Inferred from the log and that source:** (a) to (c) do not hold for plane 33 at depth 1 (the layer has no plane yet, is visible since it is placed on 75 right after, and nothing is allocated yet), and `driver_real` never sets `force_composition`. So **`plane_check_layer_fb(33, layer)` returned false**.
- **Read from source** (`plane.c` `plane_check_layer_fb`, `layer.c` `layer_cache_fb_info`): the check uses `layer->fb_info`, which libliftoff reads back from the kernel with `drmModeGetFB2`. It skips the format list only if the fb info lacks `DRM_MODE_FB_MODIFIERS` or the plane has no `IN_FORMATS` blob. Otherwise it needs the (format, modifier) pair in the plane's `IN_FORMATS`.
- **Read from source** (Linux `v6.18` `drivers/gpu/drm/drm_framebuffer.c` `drm_mode_getfb2_ioctl`): `r->flags |= DRM_MODE_FB_MODIFIERS` whenever the driver supports modifiers (`!fb_modifiers_not_supported`), and the modifier returned is `fb->modifier`. So for `rockchip` the flag is set **whether or not the buffer was added with it**. The 2026-12-13 page's reading (§5.2 row B4: "`driver_real.c` adds buffers with `drmModeAddFB2` (no modifiers flag), and `plane_check_layer_fb` then returns true") missed this read-back, and the prediction's B4 consequence (a) rests on the same reading.
- **Read from source and observed earlier:** plane 33's `IN_FORMATS` pairs XR24 only with the nine AFBC modifiers and has no `0x0` (`docs/rk3588-vop2-formats-source.md`, "Agreements and differences with the recorded IN_FORMATS", observed 2026-11-27: 9 Cluster modifiers, no `0x0`). The dumb buffer is XR24 with modifier 0 (linear), the same pair the debugfs state shows for the fbcon framebuffer on plane 33.
- **Conclusion (inferred, consistent with every observed line):** libliftoff passes over every Cluster plane for a linear buffer **before any `TEST_ONLY`**, for the same reason the Rust planners name `FORMAT` for them: the advertised `IN_FORMATS` has no linear pair on the Cluster planes. It is not a kernel refusal and not a `plane_apply` property refusal. Both planners follow the advertised list, while the kernel itself accepts linear XR24 on `Cluster0-win0` in a real commit through raw properties (observed 2026-11-30, `docs/rk3588-vop2-session-commit-2026-11-30.md` §4.1) and scans the fbcon framebuffer from it (observed again 2026-12-14, §2).
- Not checked: a build of libliftoff with an extra log line in `plane_check_layer_fb`, or a frame whose buffer is AFBC (lead L-d), would show the false return directly. Neither was done: the first needs a patched libliftoff, the second needs AFBC frames (L-d, outside this item).

**Consequences for the 2026-12-13 rows (proposals, inferred):**
- Row B4 / G2 (2026-12-13 §5.2): from **open** to **prediction wrong** for libliftoff. libliftoff does read the format list for these buffers, so it cannot use the Cluster planes for linear buffers, exactly like core.
- Frames 14-16 and 34 (2026-12-13 §5.1): libliftoff stopped at 4 placed layers because of the format list, not because of a kernel 4-plane cap. B2 / R1 stays **open**: no planner sent a 5-plane request.
- Frame 24 `combo-rotate-90`: the "cause open" note becomes this one. No Cluster plane (the only planes with ROTATE_90, R5) is a candidate for a linear buffer, so libliftoff composes both layers.
- The libliftoff plane order of this log (33 first as the primary, then 75, 69, 51, 45, 63, 57) is observed. Why 51 and 45 come between 69 and 63 is not looked into here.

## 4. Repeated timings for WP5-06 (2026-12-14)

### 4.1 Method (2026-12-14)

- **Runner runs:** `session.sh runs 1 21` called `scripts/liftoff-board-run.sh --bin-dir BIN --frames tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck --device /dev/dri/card0 --out runs/run-NN --iterations 100` 21 times in a row (04:21Z to 04:24Z). Each run copies the binaries afresh, runs `driver_real` once (one libliftoff sample per frame) and then `liftoff-crosscheck real` (100 iterations per frame for `advise` and for `Engine::plan+validate`, giving a median and p99 per run).
- **Driver-only runs:** `session.sh driver-only 100`: 100 back-to-back `driver_real` runs on the full file in one board directory (04:24Z, about 30 s in total), giving 100 more libliftoff samples per frame. They are reported separately because they ran without the gaps between runner runs.
- **Pinned and sampled runs:** `session.sh pinned 0 5`, `pinned 4 5` and `sampled 5`: five runs each of `driver_real` then `liftoff-crosscheck real --iterations 100` under `taskset -c 0` (A55), `taskset -c 4` (A76) and unpinned, the last with `/proc/PID/stat` field 39 (last CPU) of `liftoff-crosscheck` read every 20 ms. `taskset` changes only the affinity of these two processes; the governor and every system setting stayed as found.
- **Order probe:** `FRAMES=order-probe/order-probe.xcheck OUTSUB=order-probe session.sh pinned 4 5` (§4.3).
- **Statistics:** host only, `medians.py` (in the raw directory, run with `python3 -I`). Median of an even count is the mean of the two middle values. p99 is by nearest rank and is given only for the 100 driver-only samples; with 21 samples a p99 would be the maximum, so the runner columns give medians only. For `advise` and the engine, each runner run already gives a 100-iteration median and p99; the tables give the median over the 21 runs of each, and the range of the per-run medians.
- **Stability (observed (nanopc-t6, 2026-12-14)):** every verdict, assignment and class was the same in all 21 runner runs, and all 100 driver-only runs gave the same libliftoff verdict and planes, the same as on 2026-12-13 for every frame.

### 4.2 libliftoff per frame, medians over repeated runs (observed (nanopc-t6, 2026-12-14))

`apply` is the driver's wall time around `liftoff_output_apply` (libliftoff's whole search with its own `TEST_ONLY` commits); `test` is the driver's one final `TEST_ONLY` of the chosen split. Every figure in this table is observed (nanopc-t6, 2026-12-14). "runner" = 21 samples, one per runner run; "driver-only" = 100 samples; "all" = both, 121 samples. Frame 29 is skipped by design (unknown fourcc), as on 2026-12-13.

| frame | name | layers | runner n | runner apply median | runner test median | driver-only n | driver-only apply median | driver-only apply p99 | driver-only test median | driver-only test p99 | all n | all apply median | all test median | apply min-max (all) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | `two-planes` | 2 | 21 | 125.1 us | 42.6 us | 100 | 125.3 us | 476.9 us | 42.3 us | 192.2 us | 121 | 125.1 us | 42.3 us | 110.5 us - 531.4 us |
| 1 | `rotate` | 2 | 21 | 184.0 us | 56.3 us | 100 | 47.5 us | 146.4 us | 10.5 us | 35.9 us | 121 | 47.8 us | 10.5 us | 42.9 us - 355.2 us |
| 2 | `move-0` | 2 | 21 | 154.3 us | 51.3 us | 100 | 43.7 us | 88.4 us | 9.6 us | 26.8 us | 121 | 44.0 us | 9.6 us | 39.1 us - 224.3 us |
| 3 | `move-900` | 2 | 21 | 136.8 us | 37.9 us | 100 | 42.0 us | 104.7 us | 9.3 us | 29.7 us | 121 | 42.3 us | 9.3 us | 38.2 us - 173.2 us |
| 4 | `move-1800` | 2 | 21 | 104.4 us | 33.5 us | 100 | 41.7 us | 58.0 us | 9.0 us | 11.1 us | 121 | 42.0 us | 9.3 us | 37.9 us - 188.1 us |
| 5 | `move-2700` | 2 | 21 | 101.5 us | 33.2 us | 100 | 41.3 us | 84.9 us | 9.0 us | 25.7 us | 121 | 41.4 us | 9.0 us | 37.9 us - 181.7 us |
| 6 | `a-over-b` | 2 | 21 | 82.2 us | 25.4 us | 100 | 39.7 us | 56.6 us | 9.0 us | 10.5 us | 121 | 39.7 us | 9.0 us | 36.2 us - 174.1 us |
| 7 | `b-over-a` | 2 | 21 | 78.5 us | 25.4 us | 100 | 37.9 us | 52.8 us | 9.0 us | 10.5 us | 121 | 37.9 us | 9.0 us | 34.4 us - 145.0 us |
| 8 | `alpha-plane` | 2 | 21 | 78.5 us | 25.1 us | 100 | 37.0 us | 63.6 us | 8.8 us | 10.8 us | 121 | 37.3 us | 8.8 us | 34.1 us - 143.8 us |
| 9 | `alpha-pixel` | 2 | 21 | 77.9 us | 24.2 us | 100 | 37.0 us | 52.5 us | 8.8 us | 10.2 us | 121 | 37.3 us | 8.8 us | 34.4 us - 186.1 us |
| 10 | `combo-1-layer-full` | 1 | 21 | 34.7 us | 8.2 us | 100 | 28.6 us | 43.5 us | 7.9 us | 9.9 us | 121 | 28.9 us | 7.9 us | 26.0 us - 100.0 us |
| 11 | `combo-2-layers` | 2 | 21 | 42.0 us | 9.3 us | 100 | 40.8 us | 56.6 us | 9.0 us | 11.1 us | 121 | 40.8 us | 9.0 us | 38.5 us - 130.1 us |
| 12 | `combo-3-layers` | 3 | 21 | 56.6 us | 12.2 us | 100 | 55.6 us | 128.3 us | 12.0 us | 32.1 us | 121 | 55.7 us | 12.0 us | 52.5 us - 211.7 us |
| 13 | `combo-4-layers` | 4 | 21 | 77.6 us | 12.8 us | 100 | 70.6 us | 213.8 us | 12.5 us | 47.0 us | 121 | 70.9 us | 12.5 us | 68.2 us - 389.9 us |
| 14 | `combo-5-layers` | 5 | 21 | 252.9 us | 12.8 us | 100 | 246.4 us | 860.1 us | 12.5 us | 47.5 us | 121 | 246.4 us | 12.8 us | 240.6 us - 1.297 ms |
| 15 | `combo-6-layers` | 6 | 21 | 380.6 us | 12.5 us | 100 | 369.2 us | 1.307 ms | 12.5 us | 46.1 us | 121 | 369.5 us | 12.5 us | 363.7 us - 1.967 ms |
| 16 | `combo-7-layers` | 7 | 21 | 546.3 us | 12.5 us | 100 | 541.0 us | 1.955 ms | 12.2 us | 46.1 us | 121 | 541.3 us | 12.5 us | 534.3 us - 2.926 ms |
| 17 | `combo-1-layer-partial` | 1 | 21 | 15.7 us | 7.9 us | 100 | 15.2 us | 53.1 us | 7.9 us | 28.6 us | 121 | 15.5 us | 7.9 us | 14.0 us - 82.5 us |
| 18 | `combo-plane-alpha-50` | 2 | 21 | 40.2 us | 9.3 us | 100 | 37.9 us | 100.9 us | 9.3 us | 35.0 us | 121 | 38.2 us | 9.3 us | 33.2 us - 183.2 us |
| 19 | `combo-argb-opaque` | 2 | 21 | 42.0 us | 9.6 us | 100 | 40.5 us | 147.3 us | 9.3 us | 50.5 us | 121 | 40.8 us | 9.3 us | 35.3 us - 188.4 us |
| 20 | `combo-blend-premultiplied` | 2 | 21 | 43.7 us | 9.3 us | 100 | 40.8 us | 157.2 us | 9.0 us | 52.2 us | 121 | 41.1 us | 9.0 us | 34.1 us - 191.0 us |
| 21 | `combo-blend-coverage` | 2 | 21 | 42.3 us | 9.3 us | 100 | 40.8 us | 153.4 us | 9.0 us | 51.0 us | 121 | 40.8 us | 9.0 us | 35.6 us - 192.8 us |
| 22 | `combo-upscale-2x` | 2 | 21 | 43.2 us | 9.3 us | 100 | 40.5 us | 147.6 us | 9.0 us | 49.6 us | 121 | 40.5 us | 9.0 us | 35.9 us - 179.1 us |
| 23 | `combo-downscale-2x` | 2 | 21 | 42.0 us | 9.0 us | 100 | 40.8 us | 146.7 us | 9.0 us | 49.3 us | 121 | 41.1 us | 9.0 us | 34.7 us - 155.5 us |
| 24 | `combo-rotate-90` | 2 | 21 | 14.0 us | 18.4 us | 100 | 13.6 us | 49.0 us | 17.8 us | 51.0 us | 121 | 13.7 us | 17.8 us | 12.5 us - 58.3 us |
| 25 | `combo-off-screen` | 2 | 21 | 42.9 us | 9.3 us | 100 | 41.1 us | 173.8 us | 9.0 us | 55.7 us | 121 | 41.4 us | 9.0 us | 35.3 us - 177.3 us |
| 26 | `combo-partly-off-screen` | 2 | 21 | 42.0 us | 9.0 us | 100 | 40.8 us | 80.2 us | 9.0 us | 24.5 us | 121 | 41.1 us | 9.0 us | 36.2 us - 191.0 us |
| 27 | `combo-nv12` | 2 | 21 | 43.7 us | 9.3 us | 100 | 41.1 us | 82.8 us | 9.0 us | 24.8 us | 121 | 41.1 us | 9.0 us | 36.2 us - 158.4 us |
| 28 | `combo-nv12-upscale-2x` | 2 | 21 | 42.6 us | 9.3 us | 100 | 41.1 us | 80.5 us | 9.0 us | 24.5 us | 121 | 41.1 us | 9.0 us | 36.7 us - 190.7 us |
| 29 | `combo-unsupported-format-HWLX` | 2 | 0 | skipped | skipped | 0 | - | - | - | - | 0 | - | - | - |
| 30 | `zpos-distinct-3` | 3 | 21 | 57.7 us | 11.7 us | 100 | 55.0 us | 117.5 us | 11.4 us | 30.9 us | 121 | 55.1 us | 11.4 us | 49.0 us - 239.7 us |
| 31 | `zpos-inverted-3` | 3 | 21 | 57.5 us | 11.1 us | 100 | 54.5 us | 118.1 us | 10.9 us | 30.0 us | 121 | 54.5 us | 11.1 us | 46.4 us - 222.5 us |
| 32 | `zpos-sparse-3` | 3 | 21 | 56.6 us | 10.8 us | 100 | 54.5 us | 116.4 us | 10.8 us | 29.5 us | 121 | 54.8 us | 10.8 us | 51.3 us - 285.2 us |
| 33 | `zpos-bg-on-top-2` | 2 | 21 | 43.5 us | 9.3 us | 100 | 41.1 us | 54.0 us | 9.0 us | 24.8 us | 121 | 41.1 us | 9.0 us | 37.0 us - 163.0 us |
| 34 | `combo-8-layers-beyond-planes` | 8 | 21 | 96.2 us | 13.1 us | 100 | 92.3 us | 151.1 us | 12.8 us | 13.4 us | 121 | 92.5 us | 12.8 us | 88.4 us - 490.0 us |

Summary of the table, observed (nanopc-t6, 2026-12-14), medians over all 121 runs:
- `apply`: 15.5 µs (frame 17) and 28.9 µs (frame 10) for 1 layer; 37.3-47.8 µs for the 2-layer frames 1-9, 11, 18-23, 25-28 and 33; 54.5-55.7 µs for 3 layers; 70.9 µs for 4; 246.4 / 369.5 / 541.3 µs for 5 / 6 / 7 layers (4 placed); 92.5 µs for 8 layers (4 placed). Frame 24 (`combo-rotate-90`, both layers composed) 13.7 µs.
- **Frame 0 is slow in every run:** 125.1 µs median `apply` and 42.3 µs `test`, against 47.8 µs and 10.5 µs for frame 1, which has the same layers. Frame 0 is the first frame each `driver_real` process runs. That this is a per-process first-use cost (first `GETFB2`, first atomic request, caches) is **inferred**, not checked.
- `test` (the final `TEST_ONLY` alone): 7.9 µs for 1 layer, 8.8-10.5 µs for 2 layers (frame 0: 42.3 µs; frame 24: 17.8 µs), 10.8-12.0 µs for 3, 12.5-12.8 µs for 4 to 8 layers.
- **p99 over the 100 driver-only runs:** 476.9 µs `apply` on frame 0, 860.1 µs on frame 14, 1.307 ms on frame 15 and 1.955 ms on frame 16; 43.5-213.8 µs on every other frame. The p99 is 1.4 to 4.3 times the median, so single samples on this board scatter widely.
- **Runner runs against driver-only runs:** frames 1-9 have runner medians of 77.9-184.0 µs against 37.0-47.5 µs driver-only; from frame 10 on, the two agree within 7 µs (5-7 layer frames within 12 µs). In a runner run `driver_real` starts after the copy and the display check, so its first frames run before the CPU is busy; in the driver-only loop the runs follow each other with no pause. The pinned runs (§4.4) give 100-128 µs on frames 0-9 on an A55 at its `ondemand` clock. That the early runner frames ran on a small core or a low clock is **inferred** from these, not measured per frame.
- **The 2026-12-13 single samples for 5-7 layers (1.68 / 4.63 / 11.02 ms) are not reproduced.** Today's medians are 0.246 / 0.370 / 0.541 ms, and today's largest of 121 samples are 1.297 / 1.967 / 2.926 ms. Pinned to an A55 the medians are 0.923 / 1.434 / 2.091 ms (§4.4). Why the 2026-12-13 samples were higher (that boot had been up 7 min; one sample) is **not measured**.

### 4.3 advise and Engine::plan+validate, medians across the 21 runner runs (observed (nanopc-t6, 2026-12-14))

Each cell is the median over the 21 runs of that run's 100-iteration median (or p99), and the range of the 21 per-run medians; times in µs; every figure observed (nanopc-t6, 2026-12-14).

| frame | name | layers | n | advise median of medians | advise per-run median range | advise median of p99 | engine median of medians | engine per-run median range | engine median of p99 |
|---|---|---|---|---|---|---|---|---|---|
| 0 | `two-planes` | 2 | 21 | 22.5 | 22.2-121.9 | 34.7 | 15.2 | 14.9-83.7 | 20.7 |
| 1 | `rotate` | 2 | 21 | 14.6 | 14.6-81.4 | 15.2 | 15.2 | 14.9-84.0 | 15.7 |
| 2 | `move-0` | 2 | 21 | 14.6 | 14.3-80.2 | 15.5 | 14.9 | 14.9-82.8 | 15.2 |
| 3 | `move-900` | 2 | 21 | 14.6 | 14.3-80.2 | 14.9 | 14.9 | 14.9-82.8 | 15.5 |
| 4 | `move-1800` | 2 | 21 | 14.6 | 14.6-80.4 | 14.9 | 14.9 | 14.9-82.2 | 15.5 |
| 5 | `move-2700` | 2 | 21 | 14.6 | 14.3-79.9 | 14.9 | 14.9 | 14.9-82.2 | 15.5 |
| 6 | `a-over-b` | 2 | 21 | 14.6 | 14.6-80.5 | 15.2 | 15.2 | 14.9-55.7 | 15.5 |
| 7 | `b-over-a` | 2 | 21 | 14.6 | 14.6-53.7 | 14.9 | 14.9 | 14.9-55.4 | 15.2 |
| 8 | `alpha-plane` | 2 | 21 | 14.6 | 14.3-53.7 | 14.9 | 15.2 | 14.9-56.0 | 15.5 |
| 9 | `alpha-pixel` | 2 | 21 | 14.6 | 14.6-54.0 | 15.2 | 15.2 | 14.9-55.7 | 15.7 |
| 10 | `combo-1-layer-full` | 1 | 21 | 11.7 | 11.7-42.9 | 12.2 | 12.0 | 11.7-43.7 | 12.2 |
| 11 | `combo-2-layers` | 2 | 21 | 14.6 | 14.6-54.0 | 15.5 | 14.9 | 14.9-55.1 | 15.2 |
| 12 | `combo-3-layers` | 3 | 21 | 17.2 | 17.2-64.7 | 19.2 | 17.8 | 17.8-66.2 | 18.4 |
| 13 | `combo-4-layers` | 4 | 21 | 20.1 | 19.8-74.4 | 22.2 | 20.7 | 20.7-76.4 | 21.6 |
| 14 | `combo-5-layers` | 5 | 21 | 58.8 | 58.3-215.4 | 67.7 | 9.3 | 9.3-34.7 | 10.8 |
| 15 | `combo-6-layers` | 6 | 21 | 94.8 | 94.2-348.5 | 103.8 | 10.5 | 10.5-10.5 | 11.7 |
| 16 | `combo-7-layers` | 7 | 21 | 140.0 | 139.4-141.7 | 149.3 | 11.7 | 11.7-11.7 | 12.8 |
| 17 | `combo-1-layer-partial` | 1 | 21 | 11.7 | 11.7-12.0 | 12.8 | 12.0 | 11.7-12.2 | 12.2 |
| 18 | `combo-plane-alpha-50` | 2 | 21 | 14.6 | 14.3-14.6 | 15.2 | 14.9 | 14.9-15.2 | 15.5 |
| 19 | `combo-argb-opaque` | 2 | 21 | 14.6 | 14.6-14.9 | 15.2 | 15.2 | 14.9-15.5 | 15.5 |
| 20 | `combo-blend-premultiplied` | 2 | 21 | 23.0 | 22.7-23.9 | 31.5 | 23.3 | 23.0-24.5 | 31.8 |
| 21 | `combo-blend-coverage` | 2 | 21 | 22.7 | 22.7-23.9 | 31.2 | 23.3 | 23.0-24.5 | 31.8 |
| 22 | `combo-upscale-2x` | 2 | 21 | 14.6 | 14.3-14.9 | 19.8 | 15.2 | 14.9-15.5 | 15.7 |
| 23 | `combo-downscale-2x` | 2 | 21 | 14.6 | 14.6-14.9 | 14.9 | 15.2 | 14.9-15.5 | 15.5 |
| 24 | `combo-rotate-90` | 2 | 21 | 22.3 | 21.9-24.5 | 32.1 | 2.0 | 2.0-2.0 | 2.3 |
| 25 | `combo-off-screen` | 2 | 21 | 11.7 | 11.7-12.0 | 12.5 | 12.0 | 12.0-12.2 | 12.5 |
| 26 | `combo-partly-off-screen` | 2 | 21 | 22.6 | 22.5-23.5 | 30.9 | 14.9 | 14.9-15.2 | 15.5 |
| 27 | `combo-nv12` | 2 | 21 | 14.3 | 14.3-14.6 | 15.2 | 14.9 | 14.9-15.2 | 15.5 |
| 28 | `combo-nv12-upscale-2x` | 2 | 21 | 22.7 | 22.5-23.6 | 31.2 | 14.9 | 14.9-82.2 | 15.5 |
| 29 | `combo-unsupported-format-HWLX` | 2 | 0 | skipped | - | - | - | - | - |
| 30 | `zpos-distinct-3` | 3 | 21 | 16.9 | 16.9-94.2 | 18.1 | 17.8 | 17.5-65.0 | 18.1 |
| 31 | `zpos-inverted-3` | 3 | 21 | 17.2 | 17.2-63.9 | 17.8 | 17.8 | 17.8-65.9 | 18.4 |
| 32 | `zpos-sparse-3` | 3 | 21 | 17.2 | 17.2-63.6 | 17.8 | 17.8 | 17.8-65.9 | 18.4 |
| 33 | `zpos-bg-on-top-2` | 2 | 21 | 14.3 | 14.3-53.1 | 16.9 | 14.9 | 14.6-54.5 | 15.2 |
| 34 | `combo-8-layers-beyond-planes` | 8 | 21 | 153.4 | 152.8-566.4 | 160.4 | 5.8 | 5.8-21.6 | 6.1 |

Summary, observed (nanopc-t6, 2026-12-14):
- `advise` medians: 11.7 µs for 1 layer; 14.3-14.6 µs for the 2-layer frames except frame 25 (11.7 µs, one layer is off screen and dropped) and the six of §4.4 (22.3-23.0 µs); 16.9-17.2 µs for 3; 20.1 µs for 4; 58.8 / 94.8 / 140.0 / 153.4 µs for 5 / 6 / 7 / 8 layers (3 direct planes plus the composition target). Every frame's median is within 1.1 µs of its 2026-12-13 single-run median (largest difference: frame 24); the engine medians are within 0.3 µs.
- `Engine::plan+validate` medians: 12.0 µs for 1 layer; 14.9-15.2 µs for 2 (frame 25: 12.0 µs; frames 20 and 21: 23.3 µs); 17.8 µs for 3; 20.7 µs for 4; static refusals 2.0 µs (frame 24), 5.8 µs (frame 34) and 9.3-11.7 µs (frames 14-16).
- **Per-run spikes at the start of a run:** in 7 of the 21 runs (03, 07, 08, 09, 13, 18, 19) the first 4 to 12 frames had `advise` medians of 40.0-121.9 µs, about 2.7 to 5.5 times the usual value, and the engine likewise (up to 84.0 µs); the later frames of the same runs are normal. The per-run table is in `medians.md` ("Per-run advise medians of the 2-layer frames"). In 3 of the 5 sampled runs `liftoff-crosscheck` was first seen on an A55 (cpu2, cpu1, cpu3) and from the next sample (20 ms later) on an A76 (cpu4) for the rest of its run (`sampled/run-0N/psr.txt`; the other two ran on cpu4 then cpu5, and on cpu7, throughout). Start on a small core, then migration, is the likely cause of the spikes; this is **inferred** from the sampled runs, which are not the runner runs.

### 4.4 The 22-23 µs advise outliers (frames 0, 20, 21, 24, 26, 28) (observed (nanopc-t6, 2026-12-14))

Median of five runs' 100-iteration medians per placement, µs, observed (nanopc-t6, 2026-12-14); the last three columns are libliftoff `apply` medians of the same runs:

| frame | name | layers | advise cpu0 | advise cpu4 | advise unpinned-sampled | engine cpu0 | engine cpu4 | engine unpinned-sampled | liftoff apply cpu0 | liftoff apply cpu4 | liftoff apply unpinned-sampled |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | `two-planes` | 2 | 86.5 | 22.7 | 22.5 | 55.7 | 15.2 | 15.2 | 128.0 us | 196.0 us | 124.5 us |
| 1 | `rotate` | 2 | 53.4 | 14.9 | 14.9 | 55.4 | 15.2 | 15.2 | 116.4 us | 156.6 us | 182.6 us |
| 2 | `move-0` | 2 | 52.8 | 14.6 | 14.6 | 54.8 | 15.2 | 14.9 | 117.5 us | 150.8 us | 149.0 us |
| 3 | `move-900` | 2 | 53.1 | 14.6 | 14.6 | 54.8 | 15.2 | 14.9 | 119.0 us | 104.7 us | 149.6 us |
| 4 | `move-1800` | 2 | 53.1 | 14.6 | 14.6 | 55.0 | 15.2 | 14.9 | 119.0 us | 128.6 us | 146.1 us |
| 5 | `move-2700` | 2 | 52.8 | 14.6 | 14.6 | 54.8 | 15.2 | 15.2 | 117.0 us | 103.0 us | 146.7 us |
| 6 | `a-over-b` | 2 | 53.4 | 14.9 | 14.6 | 55.4 | 15.2 | 15.2 | 107.0 us | 99.5 us | 144.7 us |
| 7 | `b-over-a` | 2 | 53.4 | 14.9 | 14.6 | 55.1 | 15.2 | 15.2 | 103.0 us | 39.7 us | 100.0 us |
| 8 | `alpha-plane` | 2 | 53.1 | 14.6 | 14.6 | 55.7 | 15.2 | 15.2 | 101.2 us | 37.6 us | 99.5 us |
| 9 | `alpha-pixel` | 2 | 54.0 | 14.9 | 14.6 | 55.9 | 15.2 | 15.2 | 100.0 us | 37.3 us | 42.0 us |
| 10 | `combo-1-layer-full` | 1 | 42.6 | 11.7 | 11.7 | 43.7 | 12.0 | 12.0 | 70.9 us | 29.2 us | 29.7 us |
| 11 | `combo-2-layers` | 2 | 53.7 | 14.9 | 14.6 | 54.8 | 15.2 | 14.9 | 112.6 us | 43.5 us | 43.5 us |
| 12 | `combo-3-layers` | 3 | 62.9 | 17.2 | 17.5 | 65.3 | 18.1 | 18.1 | 167.4 us | 56.9 us | 56.9 us |
| 13 | `combo-4-layers` | 4 | 71.7 | 20.4 | 20.1 | 74.7 | 21.0 | 20.7 | 222.2 us | 71.5 us | 72.0 us |
| 14 | `combo-5-layers` | 5 | 196.4 | 59.2 | 58.9 | 29.5 | 9.3 | 9.3 | 922.5 us | 254.0 us | 251.4 us |
| 15 | `combo-6-layers` | 6 | 302.2 | 95.4 | 94.8 | 32.4 | 10.5 | 10.5 | 1.434 ms | 369.5 us | 369.8 us |
| 16 | `combo-7-layers` | 7 | 425.7 | 140.9 | 140.6 | 35.3 | 11.7 | 11.7 | 2.091 ms | 539.0 us | 547.1 us |
| 17 | `combo-1-layer-partial` | 1 | 42.9 | 11.7 | 11.7 | 44.0 | 12.0 | 12.0 | 46.7 us | 15.5 us | 16.6 us |
| 18 | `combo-plane-alpha-50` | 2 | 52.2 | 14.6 | 14.6 | 54.2 | 14.9 | 15.2 | 116.7 us | 37.3 us | 38.2 us |
| 19 | `combo-argb-opaque` | 2 | 53.5 | 14.6 | 14.9 | 55.7 | 15.2 | 15.2 | 114.9 us | 41.1 us | 41.4 us |
| 20 | `combo-blend-premultiplied` | 2 | 89.5 | 23.9 | 23.0 | 91.7 | 24.5 | 23.6 | 114.9 us | 40.5 us | 41.1 us |
| 21 | `combo-blend-coverage` | 2 | 89.5 | 23.9 | 22.8 | 91.6 | 24.5 | 23.6 | 114.9 us | 40.5 us | 41.7 us |
| 22 | `combo-upscale-2x` | 2 | 52.8 | 14.6 | 14.6 | 55.7 | 15.2 | 15.2 | 115.2 us | 40.2 us | 41.1 us |
| 23 | `combo-downscale-2x` | 2 | 53.7 | 14.9 | 14.9 | 55.4 | 15.2 | 15.2 | 114.6 us | 40.8 us | 41.4 us |
| 24 | `combo-rotate-90` | 2 | 87.1 | 23.9 | 22.3 | 5.8 | 2.0 | 2.0 | 35.9 us | 13.7 us | 13.4 us |
| 25 | `combo-off-screen` | 2 | 42.9 | 12.0 | 11.7 | 44.0 | 12.2 | 12.2 | 116.7 us | 41.4 us | 43.2 us |
| 26 | `combo-partly-off-screen` | 2 | 88.4 | 23.3 | 22.9 | 54.5 | 14.9 | 14.9 | 115.5 us | 41.1 us | 42.6 us |
| 27 | `combo-nv12` | 2 | 52.8 | 14.6 | 14.6 | 54.8 | 14.9 | 14.9 | 116.1 us | 41.1 us | 42.9 us |
| 28 | `combo-nv12-upscale-2x` | 2 | 89.0 | 23.3 | 23.0 | 55.1 | 15.2 | 15.2 | 117.5 us | 41.1 us | 41.7 us |
| 29 | `combo-unsupported-format-HWLX` | 2 | - | - | - | - | - | - | - | - | - |
| 30 | `zpos-distinct-3` | 3 | 61.5 | 17.2 | 17.2 | 64.2 | 17.8 | 17.8 | 169.7 us | 54.2 us | 54.0 us |
| 31 | `zpos-inverted-3` | 3 | 62.4 | 17.2 | 17.5 | 65.5 | 18.1 | 17.8 | 170.0 us | 54.8 us | 54.2 us |
| 32 | `zpos-sparse-3` | 3 | 62.4 | 17.2 | 17.2 | 65.2 | 18.1 | 18.1 | 168.9 us | 55.1 us | 55.7 us |
| 33 | `zpos-bg-on-top-2` | 2 | 52.5 | 14.6 | 14.6 | 54.2 | 14.9 | 14.9 | 116.1 us | 42.0 us | 40.8 us |
| 34 | `combo-8-layers-beyond-planes` | 8 | 447.1 | 153.7 | 153.7 | 16.3 | 5.8 | 5.8 | 299.8 us | 93.9 us | 91.3 us |

Order probe, `order-probe/order-probe.xcheck` (10 frames of the full file, unchanged, reordered), five runs pinned to cpu4, observed (nanopc-t6, 2026-12-14):

| probe position | name | full-file frame | advise (probe) | engine (probe) | advise (full file, cpu4) | engine (full file, cpu4) |
|---|---|---|---|---|---|---|
| 0 | `rotate` | 1 | 14.3 | 14.6 | 14.9 | 15.2 |
| 1 | `two-planes` | 0 | 14.3 | 14.6 | 22.7 | 15.2 |
| 2 | `combo-2-layers` | 11 | 14.3 | 14.9 | 14.9 | 15.2 |
| 3 | `combo-partly-off-screen` | 26 | 14.6 | 14.9 | 23.3 | 14.9 |
| 4 | `combo-nv12` | 27 | 14.6 | 14.9 | 14.6 | 14.9 |
| 5 | `combo-nv12-upscale-2x` | 28 | 14.3 | 15.2 | 23.3 | 15.2 |
| 6 | `combo-upscale-2x` | 22 | 14.6 | 14.9 | 14.6 | 15.2 |
| 7 | `combo-argb-opaque` | 19 | 14.6 | 14.9 | 14.6 | 15.2 |
| 8 | `combo-blend-premultiplied` | 20 | 14.3 | 14.9 | 23.9 | 24.5 |
| 9 | `combo-blend-coverage` | 21 | 14.6 | 14.9 | 23.9 | 24.5 |

What the runs show, observed (nanopc-t6, 2026-12-14):
- **The six frames are slow in every run:** frames 0, 20, 21, 24, 26 and 28 had an `advise` median above 18 µs in 21 of 21 runner runs (no other 2-layer frame had one except in the start-of-run spikes of §4.3 and once frame 33, run 16).
- **Not the governor and not core placement:** pinned to an A76 (cpu4), the six frames take 22.7-23.9 µs against 14.6-14.9 µs for the other 2-layer frames with both layers placed; pinned to an A55 (cpu0), 86.5-89.5 µs against 52.2-54.0 µs. The ratio (about 1.5 to 1.7) is about the same on both core types. So the difference is extra CPU work, not waiting, and it is there with no migration.
- **Not more planner work:** every one of the six frames has `advise_candidates=1` and `advise_checks=1`, the same as the fast frames (`result.txt`).
- **Not the frame shape:** frame 0 (`two-planes`) and frame 1 (`rotate`) have identical layers, but only frame 0 is slow. In the order probe, five of the six shapes (`two-planes`, `combo-partly-off-screen`, `combo-nv12-upscale-2x`, `combo-blend-premultiplied`, `combo-blend-coverage`; `combo-rotate-90` was not in the probe) take 14.3-14.6 µs, the same as the other frames of the probe.
- On frames 20 and 21 `Engine::plan+validate` is slow too (23.3 µs); on frames 0, 26 and 28 it is not (14.9-15.2 µs). In the probe, both are fast.

Reading (**inferred**, not checked): the extra ~8 µs (on an A76) depends on where the frame sits in the 35-frame run of this file, not on the frame, the kernel answer, the clock or the core. A per-process effect of the harness (for example memory placement or alignment of per-frame data, which changes with the file) fits all observations; it was not instrumented, because that would need a change to `tools/liftoff-crosscheck`, which this item does not make. **Proposal:** for WP5-06, read the 2-layer `advise` cost on this board as 14.3-14.6 µs (A76, `ondemand`) and treat the 22-23 µs values of these six frames as a harness artefact until it is instrumented.

## 5. Summary for WP5-06 next step 2 (observed (nanopc-t6, 2026-12-14))

| Layers (frames) | libliftoff `apply`, median of 121 runs | libliftoff final `TEST_ONLY`, median of 121 runs | `advise`, median of 21 run medians | `Engine::plan+validate`, median of 21 run medians |
| --- | --- | --- | --- | --- |
| 1 (10, 17) | 28.9 µs, 15.5 µs | 7.9 µs | 11.7 µs | 12.0 µs |
| 2, all placed (1-9, 11, 18-23, 25-28, 33) | 37.3-47.8 µs | 8.8-10.5 µs | 14.3-14.6 µs (11.7 µs on frame 25; 22.3-23.0 µs on frames 20, 21, 26, 28, §4.4) | 14.9-15.2 µs (23.3 µs on frames 20, 21) |
| 2, frame 0 (first frame of each process) | 125.1 µs | 42.3 µs | 22.5 µs | 15.2 µs |
| 3 (12, 30-32) | 54.5-55.7 µs | 10.8-12.0 µs | 16.9-17.2 µs | 17.8 µs |
| 4 (13) | 70.9 µs | 12.5 µs | 20.1 µs | 20.7 µs |
| 5 / 6 / 7 (14-16; 4 placed by libliftoff, 3 plus target by `advise`, engine refuses) | 246.4 / 369.5 / 541.3 µs | 12.5-12.8 µs | 58.8 / 94.8 / 140.0 µs | 9.3 / 10.5 / 11.7 µs (refusal) |
| 8 (34) | 92.5 µs | 12.8 µs | 153.4 µs | 5.8 µs (refusal) |

All figures observed (nanopc-t6, 2026-12-14), governor `ondemand`, unpinned, one boot, release builds as in §1. The libliftoff and Rust columns measure different things: libliftoff's `apply` covers its whole search with all its `TEST_ONLY` commits, and the final `TEST_ONLY` is separate; `advise` and the engine include their one `TEST_ONLY`. They are given side by side, not as a comparison of planners; no advantage is claimed.

## 6. Proposals (not applied, 2026-12-14)

These are proposals for the planner. None of the files named below was edited by this item.

**Status of the leads of the 2026-12-13 page §5.3 (proposed):**
- **L-a settled** (§3): libliftoff passes over the Cluster planes for linear buffers in `plane_check_layer_fb`, before any `TEST_ONLY`, because `drmModeGetFB2` reports `DRM_MODE_FB_MODIFIERS` with modifier 0 and the Cluster `IN_FORMATS` has no linear pair. The skip is observed (no line and no test for plane 33 in the log); the cause is read from source and inferred.
- **L-b unchanged, but sharper:** both planners now exclude the Cluster planes for the same reason, the advertised list. Allowing LINEAR on RK3588 Cluster planes would be a core-only deviation from `IN_FORMATS` (libliftoff `c4226a7` cannot follow it without a patch). It remains a design question.
- **L-c unchanged** (no RK3588 profile in `real.rs`; no frame scaled beyond 2x).
- **L-d unchanged in content; now the only route:** a 5-plane request on CRTC 81 needs a planner that can use a Cluster plane, and both planners need AFBC buffers for that.
- **New lead L-e:** instrument the `advise` timing of `liftoff-crosscheck real` (time the `TEST_ONLY` ioctl separately) to explain the position-dependent 22-23 µs frames of §4.4. Tooling change, not done here.

**Proposed edits to `docs/platform-capabilities.md`** (RK3588 section):
- Row "`TEST_ONLY` cross-check against libliftoff (35 frames)": replace "and libliftoff did not (cause not established)" by "and libliftoff did not either: it skips them in `plane_check_layer_fb` before any `TEST_ONLY`, because `drmModeGetFB2` reports the modifiers flag and the Cluster `IN_FORMATS` has no linear pair (observed log 2026-12-14, `docs/liftoff-board-nanopc-t6-2026-12-14.md` §3; cause read from source)". Add "21 repeated runs on 2026-12-14 gave the same verdicts, assignments and classes" to the evidence column.
- Row "Planner and libliftoff wall time on the NanoPC-T6": replace the libliftoff part by "libliftoff `apply` medians over 121 runs: 15.5-28.9 µs for 1 layer, 37.3-47.8 µs for 2 (125.1 µs on the first frame of a process), 70.9 µs for 4, 246.4 / 369.5 / 541.3 µs for 5 / 6 / 7 layers, 92.5 µs for 8; p99 over 100 runs up to 1.955 ms (observed 2026-12-14)", and the `advise` part by "`advise` medians over 21 runs: 11.7 µs for 1 layer, 14.3-14.6 µs for 2 (22.3-23.0 µs on six frames, a position effect of the harness, inferred), 58.8 / 94.8 / 140.0 / 153.4 µs for 5 / 6 / 7 / 8 layers (observed 2026-12-14)". Keep "Governor `ondemand`, not pinned; one boot; no advantage claimed".
- Consequence paragraph ("Why libliftoff took no Cluster plane is not established (open)"): replace by the L-a result above. Remove "Cluster-plane use by libliftoff (cause open)" from the "not measured" list and the L-a bullet ("A rerun of `driver_real --verbose` ... would show ...").

**Proposed edits to `docs/open-issues.md`:**
- WP5-04 row: replace "the 4-plane ceiling and Cluster-plane use by libliftoff are not settled" by "the 4-plane ceiling is not settled; libliftoff takes no Cluster plane for linear buffers because the Cluster `IN_FORMATS` has no linear pair (observed log, 2026-12-14)", and in the next-steps column drop "why libliftoff takes no Cluster plane on RK3588 (...L-a)" and "fair repeated timing" for RK3588.
- WP5-06 row: add "NanoPC-T6 repeated timings: libliftoff medians over 121 runs and p99 over 100, `advise` and engine medians over 21 runs (nanopc-t6, 2026-12-14; [report](liftoff-board-nanopc-t6-2026-12-14.md) §5)". Replace "A repeated libliftoff timing ... not measured" by "A repeated libliftoff timing: measured on the NanoPC-T6 only (2026-12-14); other boards not measured". Keep "no advantage claimed".
- Prediction page `liftoff-board-expect-rk3588-source.md` §1 B4 consequence (a) ("libliftoff skips the format list for dumb buffers"): proposed note that it is wrong for `rockchip` because of the `GETFB2` read-back (this page §3.3); the page itself is not edited here.

## 7. Limits of this run (2026-12-14)

- One board, one boot, one kernel. Every timing is wall time at an unpinned `ondemand` clock unless the row says pinned; frequencies were not logged per frame.
- 21 runner samples per frame are enough for a median, not for a p99; the p99 figures come from the 100 driver-only runs, which ran back to back and so may run warmer than a compositor's single frames.
- The core sampler ran only for the five sampled runs, at 20 ms, and only for `liftoff-crosscheck`; the core of `driver_real` was not sampled in any run.
- L-a used one frame and one buffer type (linear XR24). The false return of `plane_check_layer_fb` is inferred from the absence of log lines and from the source; it was not logged directly.
- Every buffer is linear; nothing here is about Cluster scaling, rotation or AFBC. No picture was checked and nothing was committed.
- The frame shapes are synthetic; this is not a compositor workload.

## 8. Method (2026-12-14)

The ssh destination is written `<board>`; `BIN` is the host directory with `driver_real` (= `liftoff-real-driver`) and `liftoff-crosscheck`.

```
# host
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh                            # cross mode -> liftoff-real-driver
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml      # -> liftoff-crosscheck
R=docs/liftoff-board-nanopc-t6-2026-12-14
BOARD_SSH=<board> BIN=BIN bash $R/session.sh state $R/conditions-before.txt
BOARD_SSH=<board> BIN=BIN bash $R/session.sh guard-stop                           # display-guard detect + stop
BOARD_SSH=<board> BIN=BIN bash $R/session.sh la                                   # §3
BOARD_SSH=<board> BIN=BIN bash $R/session.sh runs 1 21                            # scripts/liftoff-board-run.sh x21
BOARD_SSH=<board> BIN=BIN bash $R/session.sh driver-only 100
BOARD_SSH=<board> BIN=BIN bash $R/session.sh pinned 0 5
BOARD_SSH=<board> BIN=BIN bash $R/session.sh pinned 4 5
BOARD_SSH=<board> BIN=BIN bash $R/session.sh sampled 5
FRAMES=$R/order-probe/order-probe.xcheck OUTSUB=order-probe BOARD_SSH=<board> BIN=BIN bash $R/session.sh pinned 4 5
BOARD_SSH=<board> BIN=BIN bash $R/session.sh guard-restore                        # display-guard restore, rm guard dir
BOARD_SSH=<board> BIN=BIN bash $R/session.sh state $R/conditions-after.txt
python3 -I $R/medians.py $R > $R/medians.md
# every file: scripts/redact-board-log.sh (no change); scripts/check-no-board-secrets.sh -- <page> $R
```
