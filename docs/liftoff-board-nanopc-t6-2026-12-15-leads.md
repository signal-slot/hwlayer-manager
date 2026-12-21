# libliftoff cross-check on a real kernel: NanoPC-T6 (RK3588 / VOP2), leads session L-e, L-c, GETFB2 and frames 14-16, 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page answers four leads of [`liftoff-board-nanopc-t6-2026-12-15.md`](liftoff-board-nanopc-t6-2026-12-15.md) ("the 2026-12-15 page") §8 on the same FriendlyElec NanoPC-T6, kernel and frame file:

1. **L-e, `liftoff-modeset on`** (§2): the board frame file with the modeset opt-in, alone and with the composition layer, plus a copy of it retargeted to the inactive CRTC 82;
2. **L-c, `calibration/scaled-range`** (§3): the calibration file as committed, and a copy on the board's active CRTC 81, with one `--verbose` run of that copy;
3. **GETFB2 side check** (§4): what the kernel's `GETFB2` reports for a framebuffer made with `drmModeAddFB2` and flags 0;
4. **frames 14-16** (§5): a `--verbose` plain run of frames 14, 15 and 16, and timed runner runs of the full file with uptime, boot and build commit beside each run, including three runs with a driver built from the 2026-12-15 page's commit.

It ran on 2026-12-15 from 11:43:03Z to 11:46:46Z (board UTC), all in one boot, which is **the same boot as the 2026-12-15 page** (btime 2026-12-15 01:54:09Z, boot-id prefix `eb15071d9da4`; that page ran at 06:31-06:32Z, this one about 5 h 12 min later). Sixteen DRM sessions ran: fourteen runs of `scripts/liftoff-board-run.sh`, two direct `driver_real --verbose` runs and one run of a GETFB2 probe. Every `driver_real` commit was `TEST_ONLY` (with `DRM_MODE_ATOMIC_ALLOW_MODESET` added only in the modeset runs, where no frame reached a modeset, §2); the probe made no commit at all. Nothing was committed to the display.

**All fourteen runner runs printed `restore: ok` and `run: ok` and exited 0; both display-guard restores printed `DISPLAY-GUARD none` and `restore exit 0`** (§1.2). The board's read-only conditions after each guard block match those before it apart from the clock, uptime, load and current CPU frequencies (§1.3).

The result describes one device, one kernel and one boot. **It is portability evidence only and says nothing about M1, M2 or M3. No milestone claim is made, and no hardware milestone is claimed.** No speed advantage of either planner is claimed; the timings compare libliftoff with itself across runs and builds.

Raw files are in `liftoff-board-nanopc-t6-2026-12-15-leads/`:
- `run-modeset/`, `run-modeset-comp/`, `run-modeset-crtc82/`, `run-scaled-range/`, `run-scaled-range-crtc81/`, `run-plain-1/` … `run-plain-6/`, `run-plain-cd0ec411-1/` … `-3/`: the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt`, `summary.txt`), plus `script-stdout.txt`, `script-stderr.txt` (empty), `script-exit.txt` and `before.txt` (board UTC, uptime, btime, boot-id prefix, load, CPU frequencies and the build commit, just before the run);
- `verbose-plain-f14-f16/`, `verbose-scaled-range-crtc81/`: `liftoff.out`, `driver.err` (libliftoff debug log), `session.txt`, `before.txt`; the first also holds the trimmed frame file;
- `getfb2/`: `getfb2_probe.c` (the probe source, a session artefact), `probe.out`, `probe.err` (empty), `session.txt`, `before.txt`;
- frame-file copies: `nanopc-t6-rk3588-modeset.xcheck`, `nanopc-t6-rk3588-modeset-comp.xcheck` (`scripts/liftoff-frame-variant.sh`), `nanopc-t6-rk3588-modeset-crtc82.xcheck`, `scaled-range-crtc81.xcheck` (hand-made, one comment line each naming the change);
- `conditions-before.txt`, `conditions-after.txt` (first guard block), `conditions-before-2.txt`, `conditions-after-2.txt` (second); `display-stop.txt`, `display-restore.txt`, `display-stop-2.txt`, `display-restore-2.txt`;
- `compare/`: `scripts/liftoff-real-compare.py` outputs; `timings.md`, `timings.py`: the tables of §5 and the host script that made them;
- `session.sh`: the exact host-side session.

Every board output went through the session's scrub (ssh target words to `<board>`) and `scripts/redact-board-log.sh`; `scripts/check-no-board-secrets.sh` reports the page and every file of the directory clean. As on the earlier pages, the board's product slug equals the ssh host word, so the scrub writes `<board>` for it in captured text (e.g. `fixtures/rk3588-<board>-2026-12-13.probe.txt` in `result.txt`). The verbose logs' `Layer 0x…` values are libliftoff's heap pointers in the `driver_real` process.

## 1. Versions, session and verdict lines (2026-12-15)

### 1.1 Versions and setup

| Item | Value |
| --- | --- |
| Board | FriendlyElec NanoPC-T6 (RK3588, VOP2), the same unit and Armbian image as on the earlier NanoPC-T6 pages |
| Kernel | `6.18.55-current-rockchip64` (`conditions-before.txt`, runner `header.txt`) |
| Boot | btime 2026-12-15 01:54:09Z, boot-id prefix `eb15071d9da4`, up 9 h 48 min at the start and 9 h 52 min at the end; the same boot as the 2026-12-15 page (same btime and prefix in its `conditions-*.txt`). Not rebooted; console, KVM and power were not used. Observed (nanopc-t6, 2026-12-15) |
| DRM driver | `rockchip` 1.0.0 on `/dev/dri/card0`; blend enum `opaque=2 premul=0 coverage=1` (every `driver.err`) |
| libliftoff, libdrm | pin `c4226a7` (commit `c4226a79b7a5`); `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver and the probe |
| Repository commit | **`77d73e521b29`**, the `main` tip of this task's workspace; it holds the L-e commits (`7f634122`, `3fa5ccc1`) and the L-d commit `8b18d552`. No file under `tools/liftoff-crosscheck/` or `scripts/` was changed |
| Driver build | `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64, Ubuntu clang 18.1.3, GNU ld from the bootstrapped `binutils-aarch64-linux-gnu 2.44-3`, Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19`, fetched by the script into a fresh dependency cache. **At `77d73e521b29` the unchanged script fails** with clang 18: `-Wsometimes-uninitialized` under `-Werror` in the `--composition-layout` branch of `main()` in `driver_real.c` (`w`, `h`, `m` after `usage()`, which exits but is not marked `noreturn`; 6 errors). The driver was built from the unchanged source and script with `CCC_OVERRIDE_OPTIONS=+-Wno-error=sometimes-uninitialized` (clang appends the flag; the 6 diagnostics stay as warnings). The warning is in a code path the board runs never take (read from source) |
| Old-build driver | the same script, unchanged, in a worktree at `cd0ec411a73d` (the 2026-12-15 page's build commit), no override needed; used only for `run-plain-cd0ec411-*` (§5), with the `77d73e521b29` `liftoff-crosscheck` |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static, rustc 1.100.1 (`20ddd0171` 2026-11-25), at `77d73e521b29` |
| Probe build | `getfb2/getfb2_probe.c`, same clang, sysroot, GNU ld and the same five libdrm objects as the driver, `-std=c11 -Wall -Wextra -Werror -O2 -static` |
| Runner options | login as root (no `BOARD_SUDO`); `--device /dev/dri/card0`, `--iterations 100`; no `--display-unit`, no display unit was active |
| Display | CRTC 81 (`video_port0`) active, HDMI-A-1 connected at 1920x1080 on it; CRTC 82 (`video_port1`) `enable=0 active=0`; HDMI-A-2 disconnected, `crtc=(null)`. Observed (nanopc-t6, 2026-12-15), debugfs `state` in `conditions-before.txt` |
| Timing conditions | governor `ondemand` on all three policies, not changed, runs unpinned; load average 0.21 / 0.18 / 0.16 at the start, 0.19 to 0.68 (1-minute) before the runs; no compositor, display manager or GL client, `fuser` lists no process on `/dev/dri/*`. Observed (nanopc-t6, 2026-12-15) |

### 1.2 Display guard and verdict lines (verbatim, observed (nanopc-t6, 2026-12-15))

Two guard blocks ran: the first (11:43:09Z to 11:44:45Z) around §2, §3 runner runs, §4, the verbose plain run and `run-plain-1` … `-4`; the second (11:45:55Z to 11:46:45Z), added after the first block's timings (§5), around the scaled-range verbose run, `run-plain-cd0ec411-1` … `-3` and `run-plain-5`, `-6`. Each time `scripts/display-guard.sh` was copied to its own `mktemp -d /tmp/lg.XXXXXX` directory and run before the first and after the last DRM program. `display-stop.txt` and `display-stop-2.txt`: `detect exit 0`, `DISPLAY-GUARD none`, `stop exit 0`, `state file bytes: 0`. `display-restore.txt` (11:44:45Z), and `display-restore-2.txt` (11:46:45Z) identical apart from the date:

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
exact-name harness processes: 0 0 0
guard directory removed
```

The runner's verdict lines, one per run (session summary line: the last two lines of `script-stdout.txt` and `script-exit.txt`), in run order:

```
run-modeset: restore: ok run: ok runner exit 0
run-modeset-comp: restore: ok run: ok runner exit 0
run-modeset-crtc82: restore: ok run: ok runner exit 0
run-scaled-range: restore: ok run: ok runner exit 0
run-scaled-range-crtc81: restore: ok run: ok runner exit 0
run-plain-1: restore: ok run: ok runner exit 0
run-plain-2: restore: ok run: ok runner exit 0
run-plain-3: restore: ok run: ok runner exit 0
run-plain-4: restore: ok run: ok runner exit 0
run-plain-cd0ec411-1: restore: ok run: ok runner exit 0
run-plain-cd0ec411-2: restore: ok run: ok runner exit 0
run-plain-cd0ec411-3: restore: ok run: ok runner exit 0
run-plain-5: restore: ok run: ok runner exit 0
run-plain-6: restore: ok run: ok runner exit 0
```

Every `script-stderr.txt` and `crosscheck.err` is empty; every runner `driver.err` holds only the driver and blend-enum lines (2 lines). The two verbose runs printed `driver_real exit 0` and `work directory removed`, the probe `getfb2_probe exit 0` and `work directory removed` (`session.txt`); the runner does not forward `--verbose` (`scripts/liftoff-board-run-README.md`), so these ran directly over ssh in their own `mktemp -d` directories inside the guard blocks.

### 1.3 Board after the session (observed (nanopc-t6, 2026-12-15), read only)

`diff conditions-before.txt conditions-after.txt` and `diff conditions-before-2.txt conditions-after-2.txt` show only the date, the uptime line, the load average and the current frequency of policy4 and policy6. Same btime and boot-id prefix throughout; the units, `getty@tty1`, no display process, no `/dev/dri` user, both connectors, plane 33 on the fbcon fb 90, CRTC 81 `enable=1 active=1`, CRTC 82 `enable=0 active=0`, the governors and limits, 1301 dmesg lines (no kernel message during the session), 6 `/tmp` entries, no harness directory and no harness process are the same. The dmesg count was 1239 at the 2026-12-15 page's session; the 62 lines in between came before this session and were not looked at.

**The board was left as found.** Nothing was installed; no reboot, no module loading, no governor change, no DRM, udev, seat or boot configuration change.

## 2. L-e: `liftoff-modeset on` (observed (nanopc-t6, 2026-12-15))

Which CRTC each frame maps to: every one of the 35 frames of `frames/board/nanopc-t6-rk3588.xcheck` has `output=81`, the active CRTC. The modeset opt-in only acts on a frame whose CRTC has no mode (`c/real/PROTOCOL-real.md`, "Modeset opt-in"), so on the unchanged frames it is expected to change nothing (read from source). To reach the modeset path at all, `nanopc-t6-rk3588-modeset-crtc82.xcheck` is the `--modeset` copy with every frame on CRTC 82, the board's other CRTC (`video_port1`, off).

| Run | Frame file | classes (runner) | modeset lines in `driver.err` | skipped / reject |
| --- | --- | --- | --- | --- |
| 2026-12-15 page, each of 8 plain runs | unchanged | `advise-more-planes=1 liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=28` | (no opt-in) | 29 `skipped:unsupported-format` |
| `run-modeset` | `--modeset` copy | `advise-more-planes=1 liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=28` | none | 29 `skipped:unsupported-format`; no `skipped:no-mode`, no `reject:*` |
| 2026-12-15 page, comp run | `--comp` copy | `advise-more-planes=5 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=28` | (no opt-in) | 29 `skipped:unsupported-format` |
| `run-modeset-comp` | `--modeset --comp` copy | `advise-more-planes=5 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=28` | none | 29 `skipped:unsupported-format`; no `reject:*` |
| `run-modeset-crtc82` | `--modeset` copy on CRTC 82 | `not-compared(liftoff-skipped)=35` | none | 34 frames `skipped:no-mode`, frame 29 `skipped:unsupported-format`; no `reject:*` |

- **`run-modeset` equals the plain run, `run-modeset-comp` equals the comp run.** `scripts/liftoff-real-compare.py`: 2026-12-15 plain-1 → `run-modeset` 35 same, 0 changed; 2026-12-15 comp → `run-modeset-comp` 35 same, 0 changed (`compare/compare-12-15-plain-1-modeset.md`, `compare-12-15-comp-modeset-comp.md`). The classes by frame are those of the 2026-12-15 page §3: plain `liftoff-more-planes` on 14, 15, 16, 25, 34 and `advise-more-planes` on 24; with comp `advise-more-planes` on 14, 15, 16, 24, 34 and `liftoff-more-planes` on 25; `comp=-` on all 35 frames of `run-modeset-comp`, and frames 14, 15, 16 and 34 `placed=0/n` as before.
- **No `TEST_ONLY modeset of CRTC … to connector … mode …` line printed in any run.** The frames on CRTC 81 never reach the modeset path (the CRTC has a mode), so the opt-in was a no-op there, as expected from source.
- **On CRTC 82 the opt-in finds no connector: `skipped:no-mode` on 34 frames**, frame 29 keeps its earlier `skipped:unsupported-format` (the format check comes first, read from source). `no-mode` means that no connected connector with a mode has an encoder whose `possible_crtcs` includes CRTC 82's index (`find_modeset` in `driver_real.c`, read from source); it is not `modeset-no-free-connector`, which the driver gives when a connector could drive the CRTC but is bound to another active CRTC. HDMI-A-2 is disconnected, so HDMI-A-1's encoder does not list CRTC 82 (inferred from the verdict and the source). No modeset was sent, so nothing was tested. On the Rust side these frames are `skipped=unknown-output`: `liftoff-crosscheck real` lists only the active CRTC as a device output (`# device-outputs: 81` in every `result.txt`).
- **L-e on this board, as connected: the opt-in leaves active-CRTC frames unchanged and cannot test the second CRTC** (observed (nanopc-t6, 2026-12-15)). A `TEST_ONLY` modeset on RK3588 needs a sink on HDMI-A-2 (or another connector routed to `video_port1`); that was not available here.

## 3. L-c: `calibration/scaled-range` on the board (observed (nanopc-t6, 2026-12-15))

The committed file is synthetic: `output 1` (640x480) and planes 10 to 13 (a 4x plane and two 8x planes). `driver_real` takes CRTCs and planes from the device and ignores the file's `output` and `plane` records (`PROTOCOL-real.md`, read from source).

- **As committed (`run-scaled-range`)**: CRTC 1 does not exist on the device; all five frames are `skipped:unknown-output` on both sides, `classes: not-compared(liftoff-skipped)=5`. CRTC 1 is not an inactive CRTC, so a `--modeset` copy would not change this (the driver's unknown-output check comes before the modeset; read from source) and was not run.
- **On CRTC 81 (`scaled-range-crtc81.xcheck`, `run-scaled-range-crtc81`)**: the same frames with `output=81` and the `output 81` record. Layer 0 is the 640x480 AR24 buffer unscaled at z=0, layer 1 the 32x32 AR24 buffer scaled up to 64, 128, 160, 256 and 288 pixels square.

| frame | libliftoff (`liftoff.out`) | layer 1 (scaled) | layer 0 | `TEST_ONLY` refusals in the verbose log | class (runner) | `.expect` (fake, not a board prediction) |
| --- | --- | --- | --- | --- | --- | --- |
| x2 | accept 2/2 | plane 75 (Esmart3) | plane 69 (Esmart2) | none | `liftoff-more-planes` | structural/full `both-accept` |
| x4 | accept 2/2 | plane 75 (Esmart3) | plane 69 (Esmart2) | none | `liftoff-more-planes` | `both-accept` |
| x5 | accept 2/2 | plane 75 (Esmart3) | plane 69 (Esmart2) | none | `liftoff-more-planes` | `both-accept` |
| x8 | accept 2/2 | plane 75 (Esmart3) | plane 69 (Esmart2) | none | `liftoff-more-planes` | `both-accept` |
| x9 | accept 0/2 (`composed=0,1`) | none | none | layer 1 on planes 75, 69, 63, 57: `test-only commit failed (Numerical result out of range)` | `advise-more-planes` | structural `liftoff-only`, full `both-reject` |

(Plane names from debugfs `state`: 33/39/45/51 `Cluster0`-`3-win0`, 57/63/69/75 `Esmart0`-`3-win0`. Layer-to-plane mapping of the verbose run checked against the layer dump: the `Layer` with `zpos = 0` and `CRTC_W = 640` is layer 0.)

- **Esmart (the 8x class): upscales of 2x, 4x, 5x and 8x were taken by Esmart3 (plane 75)** in both the runner run and the verbose run, with 2 `TEST_ONLY` tests per frame and no refusal; **9x was refused by the kernel on all four Esmart planes with `ERANGE`** (`verbose-scaled-range-crtc81/driver.err` lines 277-290, 4 refusals, `tests: 4`). This matches an 8x upscale limit on Esmart planes for a 32x32 source (observed (nanopc-t6, 2026-12-15), one source size, upscale only, no downscale frame).
- **Cluster (the 4x class): no layer reached a Cluster plane.** The verbose log has no `success`, `test-only commit failed` or `incompatible properties` line for planes 33, 45 or 51 (plane 39 is not among the 7 candidate planes, as on the 2026-12-15 page). The buffers are linear AR24; Cluster planes list ARGB/XRGB formats only with AFBC modifiers (2026-12-14 page §3.3), and §4 below shows the kernel reports these framebuffers with modifier 0, so libliftoff's `plane_check_layer_fb` skips the Cluster planes silently (inferred from §4 and the 2026-12-15 page §5.2). **The Cluster 4x limit is not observed by this run**; it needs AFBC frame-layer buffers, which `driver_real` does not make (the L-d opt-in covers the composition buffer only, read from source).
- **x9 without a composition layer**: libliftoff placed neither layer (`placed=0/2`), not only the scaled one. Layer 0 was refused on every plane with `has composited layer on top` (lines 278-291): the unplaced layer 1 lies above it (read from the log; libliftoff's rule as on the 2026-12-15 page §5.2).
- **Against the `.expect`**: the expectation is the fake DRM model's (planes 10-13), not a board prediction. On the board, the libliftoff side behaved like `full` for the 8x class (x2-x8 accepted, x9 rejected). The classes differ from the expectation because the Rust side of `liftoff-crosscheck real` applied the file's `scaling=` map, which names planes 10-13 (`# options: profile=Generic scaling=10=none,11=…,12=…,13=…` in `result.txt`), to device planes 33-75, which it does not cover: `advise` placed layer 0 on plane 57 and refused layer 1 everywhere with `Static(SCALING)` (`advise_blockers=1:Static(SCALING)`, all five frames). So `liftoff-more-planes` (x2-x8) and `advise-more-planes` (x9) describe the Rust side's missing scaling map, not a disagreement about the hardware (inferred from `result.txt`). The board frame file `nanopc-t6-rk3588.xcheck` carries a map for planes 33-75 (`scaling=33=up:0x40000/…,57=up:0x80000/…` in its `result.txt` header); the calibration copy does not.

## 4. GETFB2 side check (observed (nanopc-t6, 2026-12-15))

`getfb2/getfb2_probe.c` opens `/dev/dri/card0`, makes one 64x64 linear XR24 dumb buffer (32 bpp), calls `drmModeAddFB2` with flags 0, reads it back with `drmModeGetFB2`, prints the flags and modifier, then removes the framebuffer, closes the GEM handles `GETFB2` returned, destroys the dumb buffer and closes the card. It sets no client capability and makes no atomic or legacy commit. It ran at 11:44:01Z under the first guard block. `getfb2/probe.out`, verbatim:

```
cap DRM_CAP_ADDFB2_MODIFIERS=1
dumb 64x64 bpp=32 pitch=256 size=16384
addfb2 flags=0 format=XR24 ok
getfb2 64x64 pixel_format=0x34325258 flags=0x2
getfb2 flags & DRM_MODE_FB_MODIFIERS = set
getfb2 modifier=0x0000000000000000
getfb2 pitches[0]=256 offsets[0]=0
rmfb ok
destroy_dumb ok
probe exit 0
```

**Answer: yes. For a `drmModeAddFB2` framebuffer made without the modifier flag, this kernel's `GETFB2` reports `DRM_MODE_FB_MODIFIERS` (flags `0x2`) with modifier 0 (`DRM_FORMAT_MOD_LINEAR`).** This is the step the 2026-12-15 page §5.2 inferred: libliftoff's `layer_cache_fb_info` reads these flags, and with the flag set `plane_check_layer_fb` looks the pair (XR24, LINEAR) up in each plane's `IN_FORMATS`, which on the Cluster planes lists XR24 only with AFBC modifiers (2026-12-14 page §3.3) (the libliftoff side read from source at `c4226a7` on the 2026-12-15 page; the reply observed here). `probe.err` is empty.

## 5. Frames 14-16 (2026-12-15)

### 5.1 The `--verbose` plain run (observed (nanopc-t6, 2026-12-15), `verbose-plain-f14-f16/`)

`nanopc-t6-rk3588-f14-f16.xcheck`: lines 1-304 of the unchanged frame file (header, topology, buffers), one comment, then frames `combo-5-layers`, `combo-6-layers` and `combo-7-layers` (frames 14-16, lines 376-402) unchanged; no opt-in. Run at 11:44:06Z, uptime 9:49, build `77d73e521b29` (`before.txt`). `liftoff.out`, verbatim (frame 0 here is frame 14):

```
frame 0 combo-5-layers liftoff verdict=accept placed=4/5 planes=0:-,1:57,2:63,3:69,4:75 composed=0 apply_ns=2369694 test_ns=48415
frame 1 combo-6-layers liftoff verdict=accept placed=4/6 planes=0:-,1:-,2:57,3:63,4:69,5:75 composed=0,1 apply_ns=5324448 test_ns=74664
frame 2 combo-7-layers liftoff verdict=accept placed=4/7 planes=0:-,1:-,2:-,3:57,4:63,5:69,6:75 composed=0,1,2 apply_ns=7274742 test_ns=72914
done frames=3
```

The placements equal the plain runs'. libliftoff's search summary per frame (`driver.err` lines 232, 549, 963):

| frame | name | `tests:` | score | candidate planes |
| --- | --- | --- | --- | --- |
| 14 | `combo-5-layers` | 22 | 4 | 7 |
| 15 | `combo-6-layers` | 32 | 4 | 7 |
| 16 | `combo-7-layers` | 44 | 4 | 7 |

All 98 trial commits succeeded (98 `success` lines, 0 `test-only commit failed`, 0 `incompatible properties`); the refusals are 176 `has composited layer on top`, which need no commit. These `apply_ns` include writing the debug log and are not timing samples. For reference, the 2026-12-15 page's verbose comp run had `tests: 208` for frame 14 (observed (nanopc-t6, 2026-12-15), that page §5.1).

### 5.2 Timed runner runs with uptime and build commit (observed (nanopc-t6, 2026-12-15))

libliftoff `apply` in ms, one sample per frame and run (`liftoff.out`); boot `eb15071d9da4` for every row. Full table with the final `TEST_ONLY` times: `timings.md` table 1.

| run (board UTC, 2026-12-15) | uptime | driver build | 14 | 15 | 16 | 34 | final `TEST_ONLY` 14 / 15 / 16 (us) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| modeset (11:43:10) | 9:49 | `77d73e521b29` | 0.246 | 0.370 | 0.536 | 0.096 | 12.8 / 12.5 / 12.2 |
| plain-1 (11:44:09) | 9:49 | `77d73e521b29` | 0.250 | 0.367 | 0.537 | 0.092 | 12.8 / 12.2 / 12.2 |
| plain-2 (11:44:17) | 9:50 | `77d73e521b29` | 0.668 | 0.367 | 0.537 | 0.091 | 35.9 / 12.5 / 12.2 |
| plain-3 (11:44:27) | 9:50 | `77d73e521b29` | 0.860 | 1.332 | 0.537 | 0.092 | 47.8 / 45.8 / 12.2 |
| plain-4 (11:44:36) | 9:50 | `77d73e521b29` | 0.864 | 1.416 | 0.544 | 0.423 | 46.7 / 47.5 / 12.5 |
| plain-cd0ec411-1 (11:46:00) | 9:51 | `cd0ec411a73d` | 0.244 | 0.371 | 0.530 | 0.218 | 12.5 / 12.2 / 12.2 |
| plain-cd0ec411-2 (11:46:09) | 9:51 | `cd0ec411a73d` | 0.241 | 0.360 | 0.530 | 0.091 | 12.2 / 12.2 / 12.0 |
| plain-cd0ec411-3 (11:46:18) | 9:52 | `cd0ec411a73d` | 0.834 | 1.284 | 0.531 | 0.420 | 45.8 / 44.6 / 12.2 |
| plain-5 (11:46:26) | 9:52 | `77d73e521b29` | 0.891 | 0.454 | 0.537 | 0.093 | 48.4 / 12.8 / 12.5 |
| plain-6 (11:46:35) | 9:52 | `77d73e521b29` | 0.245 | 0.370 | 0.539 | 0.092 | 12.5 / 12.2 / 12.5 |
| modeset+comp (11:43:19) | 9:49 | `77d73e521b29` | 2.088 | 5.112 | 10.859 | 0.211 | 6.7 / 6.4 / 6.4 |

Plain-run medians of `apply` in ms by group (`timings.md` table 2):

| group (all boot `eb15071d9da4`, 2026-12-15) | n | 14 | 15 | 16 | 14 / 15 / 16 min-max |
| --- | --- | --- | --- | --- | --- |
| 2026-12-15 page, 06:31-06:32Z, up 4:36-4:38, build `cd0ec411a73d` | 8 | 1.697 | 4.631 | 11.158 | 1.641-6.118 / 4.596-21.675 / 10.887-60.818 |
| this page, 11:44-11:46Z, up 9:49-9:52, build `77d73e521b29` | 6 | 0.764 | 0.412 | 0.537 | 0.245-0.891 / 0.367-1.416 / 0.537-0.544 |
| this page, 11:46Z, up 9:51-9:52, build `cd0ec411a73d` | 3 | 0.244 | 0.371 | 0.530 | 0.241-0.834 / 0.360-1.284 / 0.530-0.531 |

Every plain and modeset run kept the same verdicts, placements and classes as the 2026-12-15 page's plain-1 (`compare/compare-12-15-plain-1-leads-plain-*.md`, `…-cd0ec411-*.md`: 35 same, 0 changed each).

### 5.3 Conclusion (2026-12-15)

- **The slow level is not a property of the boot.** The 2026-12-15 page took 1.70 / 4.63 / 11.16 ms (medians, n=8) on frames 14-16 in this same boot at uptime 4:36-4:38; this session, 5 h later in the same boot, took 0.24-0.25 / 0.36-0.37 / 0.53-0.54 ms in its fastest runs and never more than 0.89 / 1.42 / 0.54 ms (n=11 runs including modeset), the level of the 2026-12-14 page (runner medians 0.253 / 0.381 / 0.546 ms, observed (nanopc-t6, 2026-12-14)). Observed (nanopc-t6, 2026-12-15). Grouping runs by boot does not separate the levels; the 2026-12-15 page's §4.2 reading "this boot is slow throughout" holds only for its own hour.
- **Not the build either.** The driver built from the 2026-12-15 page's commit `cd0ec411a73d` gave the fast level now (0.244 / 0.371 / 0.530 ms median, n=3), the same as the `77d73e521b29` build (observed (nanopc-t6, 2026-12-15)).
- **A second, smaller excess inside the fast level**: in 4 of 6 `77d73e521b29` plain runs and 1 of 3 `cd0ec411a73d` runs, frame 14 (and in 2+1 of them frame 15) took 0.67-0.89 ms (1.28-1.42 ms), and in exactly those samples the final `TEST_ONLY` took 36-48 µs instead of about 12 µs; frame 16 never did. This is the same pairing of a slow `apply` with a slow final `TEST_ONLY` as the 2026-12-15 page §4.2 outliers, at a lower level (observed (nanopc-t6, 2026-12-15), n=9). Cause not checked.
- **Search size against time per test (inferred).** On this fast occasion the plain search of frames 14/15/16 made 22/32/44 trial commits (§5.1) in about 0.25/0.37/0.54 ms, about 11-12 µs per trial, close to the final `TEST_ONLY` of about 12 µs. The comp runs, whose frame-14 search made 208 trials (2026-12-15 page §5.1), took 2.09 ms here and 2.33 ms on the 2026-12-15 page, about 10-11 µs per trial on both occasions. The 2026-12-15 page's slow plain level (1.70 ms on frame 14) would need about 150 trials at that rate, or about 77 µs per trial with 22 trials; its final `TEST_ONLY` stayed at about 12 µs. Which of the two it was is **not measured**: no `--verbose` plain run exists from a slow occasion. The figures fit a larger search on the slow occasion better than slower trials, but that is an inference from timings only.
- **Comp level unchanged**: `modeset+comp` 2.09 / 5.11 / 10.86 ms against 2.33 / 6.04 / 13.82 ms in the 2026-12-15 page's comp run (n=1 each). No cost of the composition layer is derived from it.

## 6. Limits of this run (2026-12-15)

- One board, one kernel, one boot; 11 timed runs of the full file with the plain path (6 + 3 plain, 1 modeset) and one with comp, one sample per frame and run. Unpinned, governor `ondemand`; the CPU each run used was not recorded (not measured).
- §2: no modeset was tested; the only inactive CRTC has no usable connector. §3: upscale only, one source size (32x32), one format (AR24 linear); no Cluster plane was reached. §4: one framebuffer, one format.
- §5: the slow and fast levels were seen at different times of one boot; what changed between 06:32Z and 11:43Z was not looked at (the 62 dmesg lines between the sessions were not read; not checked).
- No picture was checked: a `TEST_ONLY` accept is not a picture, and nothing was committed.

## 7. Method (2026-12-15)

The ssh destination is written `<board>`; it was taken from the lease environment and not written to any file.

```
# host, at 77d73e521b29
CCC_OVERRIDE_OPTIONS=+-Wno-error=sometimes-uninitialized bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh  # -> driver_real
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml                                      # -> liftoff-crosscheck
# old driver: git worktree at cd0ec411a73d, bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh --build-dir <TMPDIR dir>
# probe: clang --target=aarch64-linux-gnu --sysroot=<deps>/aarch64-toolchain/sysroot -std=c11 -Wall -Wextra -Werror -O2 \
#   -I<deps>/libdrm -I<deps>/libdrm/include/drm --ld-path=<deps>/aarch64-toolchain/host/usr/bin/aarch64-linux-gnu-ld \
#   -static -o getfb2_probe getfb2/getfb2_probe.c <driver build dir>/drm-obj/*.o
R=docs/liftoff-board-nanopc-t6-2026-12-15-leads
F=tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck
scripts/liftoff-frame-variant.sh --modeset $F $R/nanopc-t6-rk3588-modeset.xcheck
scripts/liftoff-frame-variant.sh --modeset --comp $F $R/nanopc-t6-rk3588-modeset-comp.xcheck
# by hand (sed, one comment line added): $R/nanopc-t6-rk3588-modeset-crtc82.xcheck (output=81 -> 82),
# $R/scaled-range-crtc81.xcheck (output=1 -> 81), $R/verbose-plain-f14-f16/nanopc-t6-rk3588-f14-f16.xcheck (lines 1-304, 376-402 of $F)
S="bash $R/session.sh"   # with BOARD_SSH=<board> BIN=<bin dir> BUILD_COMMIT=<commit>
$S state $R/conditions-before.txt
$S guard-stop; $S modeset; $S modeset-comp; $S modeset-crtc82; $S scaled-range; $S scaled-range-81
$S getfb2; $S verbose; $S plain 1 4; $S guard-restore
$S state $R/conditions-after.txt
$S state $R/conditions-before-2.txt
$S guard-stop 2; $S verbose-scaled
BIN=<cd0ec411 driver + 77d73e52 liftoff-crosscheck> BUILD_COMMIT="cd0ec411a73d (driver_real; liftoff-crosscheck 77d73e521b29)" $S plain 1 3 run-plain-cd0ec411
$S plain 5 6; $S guard-restore 2
$S state $R/conditions-after-2.txt
# runner options in all runs: --device /dev/dri/card0 --iterations 100 (no --display-unit)
O=docs/liftoff-board-nanopc-t6-2026-12-15
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-15-plain-1 --new-label 2026-12-15-leads-modeset \
    $O/run-plain-1/result.txt $R/run-modeset/result.txt > $R/compare/compare-12-15-plain-1-modeset.md
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-15-comp --new-label 2026-12-15-leads-modeset-comp \
    $O/run-comp/result.txt $R/run-modeset-comp/result.txt > $R/compare/compare-12-15-comp-modeset-comp.md
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-15-plain-1 --new-label 2026-12-15-leads-modeset-crtc82 \
    $O/run-plain-1/result.txt $R/run-modeset-crtc82/result.txt > $R/compare/compare-12-15-plain-1-modeset-crtc82.md
# and plain-1 of the 2026-12-15 page against each run-plain-N and run-plain-cd0ec411-N of this page (compare-12-15-plain-1-leads-*.md)
python3 -I $R/timings.py > $R/timings.md
scripts/check-no-board-secrets.sh -- docs/liftoff-board-nanopc-t6-2026-12-15-leads.md $(find $R -type f)
scripts/liftoff-report-lint.sh docs/liftoff-board-nanopc-t6-2026-12-15-leads.md
```

## 8. Leads for the planner (not done here, 2026-12-15)

- **Build break at the tip.** `build-liftoff-aarch64.sh` fails at `77d73e521b29` with clang 18.1.3 (`-Wsometimes-uninitialized` under `-Werror`, `--composition-layout` branch of `driver_real.c` `main()`, from the L-d commit `8b18d552`). Marking `usage()` `noreturn` or initialising `w`, `h`, `m` would fix it; belongs to the L-d item (`tools/` was not changed here).
- **L-e needs a second sink.** A `TEST_ONLY` modeset on this board needs a connector routed to `video_port1` with a sink (HDMI-A-2 connected); with only HDMI-A-1 the opt-in answers `skipped:no-mode` for CRTC 82.
- **L-c Cluster 4x** cannot be observed with linear buffers; it needs AFBC frame-layer buffers (beyond the L-d composition buffer). A board copy of `scaled-range` would also need a `scaling=` map for planes 33-75 on the Rust side to make its classes meaningful.
- **Frames 14-16**: the next useful sample is a `--verbose` plain run of frames 14-16 at a moment when the plain runs are slow (§5.3), to read its `tests:` count against 22/32/44.
