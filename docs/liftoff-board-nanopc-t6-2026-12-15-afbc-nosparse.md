# libliftoff cross-check on a real kernel: NanoPC-T6 (RK3588 / VOP2), AFBC composition buffer without the SPARSE bit, drm.debug capture, and scaled-range on CRTC 81 (leads L-d, L-c), 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page reruns the AFBC composition-buffer check of [`liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md`](liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md) ("the afbc-comp page"). This time the modifier is **`0x0800000000000001`** (Arm AFBC, 16x16 blocks, **no SPARSE bit**) instead of `0x0800000000000041`. The page also adds a `drm.debug` capture of the five-plane refusal, following [`liftoff-board-nanopc-t6-drm-debug-runbook.md`](liftoff-board-nanopc-t6-drm-debug-runbook.md) ("the runbook"), and a run of `calibration/scaled-range` on the board's active CRTC 81, made with `scripts/liftoff-frame-variant.sh --crtc 81`. The read-from-source reading of the refusal is [`liftoff-vop2-afbc-five-plane-source.md`](liftoff-vop2-afbc-five-plane-source.md) ("the source page").

**Answer (observed (nanopc-t6, 2026-12-15)):**
- **ADDFB2 accepts the non-SPARSE modifier.** `run-comp-afbc01/driver.err` names `composition-modifier: 0x0800000000000001` and has no error line. No frame gives `skipped:addfb-*` or `skipped:comp-layout`; the only `skipped:` line is frame 29's `unsupported-format`, as before.
- **The results are the same as with SPARSE, frame for frame.** libliftoff puts the composition layer on **Cluster 33** (`comp=33`) on frames 14, 15, 16, 24 and 34, with 3 layers on Esmart 63, 69 and 75. `advise` puts its composition target on **Esmart 57** on frames 14, 15, 16 and 34 (on 63 for frame 24). `scripts/liftoff-real-compare.py` now reports these five frames as **`comp-split`** with the pair `33/57` (frame 24: `33/63`). The old class `same-split` had hidden this. Against the same-session SPARSE control run the result is 30 `same`, 0 `changed`, 5 `comp-split` (§4).
- **The five-plane `EINVAL` still happens without SPARSE.** Each `TEST_ONLY` trial with Cluster 33 (AFBC) plus Esmart 57, 63, 69 and 75 failed with `Invalid argument`: 25 of 25 (24 for frame 14, 1 for frame 34). The verbose run's per-plane tally is identical, line for line, to the SPARSE tally of the afbc-comp page (§5).
- **drm.debug names where the kernel refuses.** For the refused request (frame 34: planes 33, 57, 63, 69 and 75, with normalized zpos 0-4), the kernel printed `[CRTC:81:video_port0] atomic driver check failed` and then `atomic driver check for <ptr> failed: -22`. It printed no `[PLANE:` failure line and no VOP2 driver line for it. So the refusal is in the CRTC's atomic check, not in a plane's check. This matches the source page's reading (`vop2_crtc_atomic_check`, `nplanes > vp->nlayers`, silent). That match is inferred: the log shows the CRTC check failing, not the line that failed (§6).
- **drm.debug was `0` before and was restored to `0`.** It was read back as `0` at 22:01:41Z, again by the `EXIT` trap at 22:01:45Z, and by the after-state at 22:03:16Z (§6.1).
- **Scaled-range on CRTC 81:** the result is the same as the `-leads` page's hand-made copy, 5 of 5 frames `same`. At **4x and 8x the scaled layer was taken by Esmart 75** (2 tests per frame, no refusal), and layer 0 went to Esmart 69. At 9x, the kernel refused all four Esmart planes (75, 69, 63, 57) with `ERANGE`. No Cluster plane was tried at any factor (§7).

The session ran on the same NanoPC-T6, kernel and boot as the afbc-comp page, on 2026-12-15 from 22:00:01Z to 22:03:16Z (board UTC). Every DRM program sent `TEST_ONLY` commits only, inside `scripts/display-guard.sh`. **Verdict lines (verbatim, one per runner run; §2.2):**

```
run-comp-afbc01: restore: ok run: ok runner exit 0
run-comp-afbc41: restore: ok run: ok runner exit 0
run-scaled-range-crtc81: restore: ok run: ok runner exit 0
drm-debug run-f14-f34: restore: ok run: ok runner exit 0
```

The result describes one device, one kernel and one boot. **It is portability evidence only and says nothing about M1, M2 or M3. No milestone claim is made, and no hardware milestone is claimed.** The composition buffer is zero-filled and never committed, so **nothing here is about scanout or AFBC content**. No speed claim is made for either planner.

Raw files are in `liftoff-board-nanopc-t6-2026-12-15-afbc-nosparse/`:
- `run-comp-afbc01/`, `run-comp-afbc41/`, `run-scaled-range-crtc81/` hold the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt`, `summary.txt`). Each also has `script-stdout.txt`, `script-stderr.txt` (empty), `script-exit.txt`, and `before.txt` (board UTC and load just before the run).
- `verbose-afbc01/` holds the trimmed copy (frames 14, 24 and 34), `liftoff.out`, `driver.err` (libliftoff's debug log, 1240 lines), `session.txt` and `tally.txt`. The tally comes from the afbc-comp page's `verbose-afbc/tally.py`, run unchanged.
- `verbose-scaled-range-crtc81/`: `liftoff.out`, `driver.err` (294 lines), `session.txt`.
- `drm-debug/` holds:
  - `debug-param.txt`: the saved value, the mask set and read back, the marker, and the restore and its read-back;
  - the trimmed frame file for frames 14 and 34, and the runner's `run-f14-f34/` plus `script-*.txt`;
  - `dmesg-ring.txt`: the kernel log as read after the run, 1903 lines;
  - `requests.awk` and its output `requests.txt`: one line per atomic request.
- `nanopc-t6-rk3588-comp-afbc01.xcheck` and `scaled-range-crtc81.xcheck`: the frame-variant copies (§1).
- `conditions-before.txt` and `conditions-after.txt`: the read-only board state. `display-stop.txt` and `display-restore.txt`: the output of `scripts/display-guard.sh`.
- `compare/`: the outputs of `scripts/liftoff-real-compare.py` (§4).
- `session.sh`: the exact host-side session.

Every board output went through the session's scrub (ssh target words to `<board>`) and `scripts/redact-board-log.sh`. `scripts/check-no-board-secrets.sh` reports the page and the directory clean (§8). The fixture path in `result.txt` reads `fixtures/rk3588-<board>-2026-12-13.probe.txt`, as on the earlier pages. The `Layer 0x…` values in the verbose logs are libliftoff heap pointers. The `0000…` values in `dmesg-ring.txt` are the kernel's hashed pointers.

## 1. Versions and setup (2026-12-15)

| Item | Value |
| --- | --- |
| Board | FriendlyElec NanoPC-T6 (RK3588, VOP2), the same unit and Armbian image as on the earlier NanoPC-T6 pages. Only this board was used. The second NanoPC-T6 and every console, power and KVM resource were not used |
| Kernel | `6.18.55-current-rockchip64` (`conditions-before.txt`, runner `header.txt`) |
| Boot | btime 2026-12-15 01:54:09Z, boot-id prefix `eb15071d9da4`. This is the same boot as the afbc-comp page (12:03Z) and the `-leads` page. Up 20 h 05 min at the start. The board was not rebooted. Observed (nanopc-t6, 2026-12-15) |
| DRM driver | `rockchip` 1.0.0 on `/dev/dri/card0`. Blend enum `opaque=2 premul=0 coverage=1` (every `driver.err`) |
| libliftoff, libdrm | libliftoff pin `c4226a7` (commit `c4226a79b7a5`); `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver |
| Repository commit | **`548ed16ce9d8`**, the `main` tip of this task's workspace. No file under `tools/liftoff-crosscheck/` or `scripts/` was changed |
| Driver build | `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64. Toolchain: Ubuntu clang 18.1.3, with GNU ld from the bootstrapped `binutils-aarch64-linux-gnu 2.44-3`. Debian arm64 sysroot: `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, `libgcc-14-dev 14.2.0-19`. All fetched by the script into a fresh dependency cache. **At this commit the unchanged script builds without a wrapper**, because `usage()` in `driver_real.c` is now `__attribute__((noreturn))`. The afbc-comp page needed a `-Wno-error` wrapper |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, `aarch64-unknown-linux-musl`, release, static, rustc 1.100.1 (`20ddd0171` 2026-11-25) |
| Frame files | **AFBC non-SPARSE comp**: `scripts/liftoff-frame-variant.sh --comp --comp-modifier 0x0800000000000001 tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck nanopc-t6-rk3588-comp-afbc01.xcheck`. It differs from the afbc-comp page's `…-comp-afbc41.xcheck` only in the variant comment and in the modifier line (`diff`, 2 lines). **SPARSE control**: the afbc-comp page's `nanopc-t6-rk3588-comp-afbc41.xcheck`, unchanged. **Verbose**: lines 1-306 of the afbc01 copy, one comment, then lines 379-386, 440-444 and 497-507 (frames 14, 24 and 34). These line numbers were checked again on the new copy, and they are the same as on the afbc-comp page's copy. Apart from the comment and the modifier, the file is identical to that page's verbose file. **drm.debug**: lines 1-306, one comment, then lines 379-386 and 497-507 (frames 14 and 34; `grep -c '^frame'` gives 2). **Scaled-range**: `scripts/liftoff-frame-variant.sh --crtc 81 tools/liftoff-crosscheck/calibration/scaled-range.xcheck scaled-range-crtc81.xcheck`. It differs from the `-leads` page's hand-made copy only in comment line 3 |
| Runner options | Login as root, so no `BOARD_SUDO`. `--device /dev/dri/card0`. `--iterations 100` for the full-file runs and the scaled-range run, `--iterations 1` for the drm.debug run (runbook §5). No `--display-unit`, because no display unit was active (§2.1) |
| Output | CRTC 81 (`video_port0`, HDMI-A-1), 1920x1080. HDMI-A-2 disconnected. Observed (nanopc-t6, 2026-12-15) |
| Conditions | Governor `ondemand` on all three policies, not changed. 1-minute load 0.07 at the start and 0.18 at the end. No compositor, display manager or GL client. `fuser` lists no process on `/dev/dri/*`. Observed (nanopc-t6, 2026-12-15) |

For `0x…01`, the protocol's layout (`PROTOCOL-real.md` "Composition modifier", read from source) gives the same 16x16-block sizes as for `0x…41` (`aligned 1920x1088`, `afbc_size = 8486400` bytes; inferred from the formula, which does not depend on the SPARSE bit). The driver made the framebuffer on every frame. Observed (nanopc-t6, 2026-12-15).

## 2. Session, display state and verdict lines (2026-12-15)

### 2.1 Board as found (observed (nanopc-t6, 2026-12-15), 22:00:01Z, read only)

From `conditions-before.txt`:
- `drm.debug 0`; `printk 7 4 1 7` (console log level 7).
- All sixteen display units known to the session are `inactive`; `getty@tty1` is `active`. No display process, and no `/dev/dri` user.
- `card0-HDMI-A-1` is `connected` at `1920x1080`; `card0-HDMI-A-2` is `disconnected`.
- Plane 33 (`Cluster0-win0`) is on `video_port0` with fb 90, "allocated by [fbcon]"; CRTC 81 shows `enable=1 active=1`.
- dmesg has 1328 lines; `/tmp` has 6 entries. There is no harness directory, no restore-timer pid file and no harness process.

**Display guard around the whole session**, as on the earlier pages: `scripts/display-guard.sh` ran from its own `mktemp -d /tmp/lg.XXXXXX` directory on the board, before the first DRM program and after the last. `display-stop.txt` (22:00:03Z) shows `detect exit 0`, `DISPLAY-GUARD none`, `stop exit 0` and `state file bytes: 0`. `display-restore.txt` (22:03:15Z), verbatim:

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

`run-comp-afbc01/script-stdout.txt` (runner exit 0):

```
SESSION start=2026-12-15 22:00Z (host UTC) kernel=6.18.55-current-rockchip64 device=/dev/dri/card0 iterations=100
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

`run-comp-afbc41` (the SPARSE control) printed the same `classes:` line. `run-scaled-range-crtc81` printed `liftoff-crosscheck real: 5 frames, 100 iterations, …` and `classes: advise-more-planes=1 liftoff-more-planes=4`. The drm.debug run printed `liftoff-crosscheck real: 2 frames, 1 iterations, …` and `classes: same-split=2`. The verdict lines are the last two lines of each `script-stdout.txt`, plus `script-exit.txt`:

```
run-comp-afbc01: restore: ok run: ok runner exit 0
run-comp-afbc41: restore: ok run: ok runner exit 0
run-scaled-range-crtc81: restore: ok run: ok runner exit 0
drm-debug run-f14-f34: restore: ok run: ok runner exit 0
```

Every `script-stderr.txt` and `crosscheck.err` is empty. The two verbose runs (`verbose-afbc01/session.txt` 22:00:40Z-22:00:46Z, `verbose-scaled-range-crtc81/session.txt` 22:01:04Z-22:01:06Z, host UTC) each printed `driver_real exit 0` and `work directory removed`. They ran `driver_real` directly over ssh, in their own `mktemp -d /tmp/lv.XXXXXX`, inside the outer display guard.

### 2.3 Board after the session (observed (nanopc-t6, 2026-12-15), 22:03:16Z, read only)

`diff conditions-before.txt conditions-after.txt` shows only the date, the uptime and load lines, and **dmesg 1328 → 1905 lines**. The new dmesg lines are the `drm.debug` output of §6: the ring was full and wrapped, so the line count no longer tracks new messages (inferred). **Same boot** (btime and boot-id prefix identical). The following are unchanged:
- `drm.debug 0` and `printk 7 4 1 7`;
- the units and `getty@tty1`;
- no display process and no `/dev/dri` user;
- the connectors and the mode;
- plane 33 on the fbcon fb 90, and CRTC 81 `enable=1 active=1`;
- the governors and limits;
- 6 `/tmp` entries, no harness directory, no restore-timer pid file and no harness process.

**The board was left as found.** No reboot, no module load, no install. The governor, DRM, udev, seat and boot configuration were not changed. The only parameter written was `drm.debug`, and it was restored (§6.1).

## 3. Per-frame results of the non-SPARSE run (observed (nanopc-t6, 2026-12-15))

`run-comp-afbc01/liftoff.out`, verbatim, for the frames with a composition layer:

```
frame 14 combo-5-layers liftoff verdict=accept placed=3/5 planes=0:-,1:-,2:63,3:69,4:75 composed=0,1 apply_ns=1608767 test_ns=12541 comp=33
frame 15 combo-6-layers liftoff verdict=accept placed=3/6 planes=0:-,1:-,2:-,3:63,4:69,5:75 composed=0,1,2 apply_ns=4943546 test_ns=12541 comp=33
frame 16 combo-7-layers liftoff verdict=accept placed=3/7 planes=0:-,1:-,2:-,3:-,4:63,5:69,6:75 composed=0,1,2,3 apply_ns=12280702 test_ns=12541 comp=33
frame 24 combo-rotate-90 liftoff verdict=accept placed=0/2 planes=0:-,1:- composed=0,1 apply_ns=48998 test_ns=7583 comp=33
frame 34 combo-8-layers-beyond-planes liftoff verdict=accept placed=3/8 planes=0:-,1:-,2:-,3:-,4:-,5:63,6:69,7:75 composed=0,1,2,3,4 apply_ns=193950 test_ns=12541 comp=33
```

| frame | name | AFBC non-SPARSE (`0x…01`), this page | AFBC SPARSE (`0x…41`), control in this session | AFBC SPARSE, afbc-comp page (12:03Z) | `advise` (this run) | composition plane libliftoff / advise |
|---|---|---|---|---|---|---|
| 14 | `combo-5-layers` | 3/5 on 63, 69, 75, `comp=33` | same | same | 3/5 on 63, 69, 75 | **Cluster 33 / Esmart 57** |
| 15 | `combo-6-layers` | 3/6 on 63, 69, 75, `comp=33` | same | same | 3/6 on 63, 69, 75 | **Cluster 33 / Esmart 57** |
| 16 | `combo-7-layers` | 3/7 on 63, 69, 75, `comp=33` | same | same | 3/7 on 63, 69, 75 | **Cluster 33 / Esmart 57** |
| 24 | `combo-rotate-90` | 0/2, `comp=33` | same | same | 1/2 on 57 | **Cluster 33 / Esmart 63** |
| 34 | `combo-8-layers-beyond-planes` | 3/8 on 63, 69, 75, `comp=33` | same | same | 3/8 on 63, 69, 75 | **Cluster 33 / Esmart 57** |

All other frames have `comp=-`. Frame 29 stays `skipped:unsupported-format`. `run-comp-afbc01/liftoff.out` has 30 lines with `comp=-` and 5 with `comp=33`, the same as the control and the afbc-comp page. The `apply_ns` values above are single samples (n=1, observed 2026-12-15), and no speed claim is made.

## 4. Comparisons with the composition-plane column (observed (nanopc-t6, 2026-12-15))

`scripts/liftoff-real-compare.py` at this commit, run unchanged. It reads libliftoff's composition plane from `liftoff.out` next to each `result.txt`, and advise's from `advise_target=`. Outputs are in `compare/`:

| Comparison (old → new) | same | changed | comp-split | File |
| --- | --- | --- | --- | --- |
| afbc-comp page SPARSE (12:03Z) → this non-SPARSE | 30 | 0 | 5 (14, 15, 16, 24, 34) | `compare-afbc41-12-15-comp-afbc01.md` |
| this session's SPARSE control → this non-SPARSE | 30 | 0 | 5 (14, 15, 16, 24, 34) | `compare-afbc41-comp-afbc01.md` |
| afbc-comp page SPARSE → this session's SPARSE control | 30 | 0 | 5 (14, 15, 16, 24, 34) | `compare-afbc41-12-15-afbc41.md` |
| afbc-comp page linear comp → this non-SPARSE | 30 | 5 (14, 15, 16, 24, 34) | 0 | `compare-comp-linear-12-15-comp-afbc01.md` |
| `-leads` page scaled-range CRTC 81 → this scaled-range CRTC 81 | 5 | 0 | 0 | `compare-leads-scaled-range-crtc81.md` |

- **Cluster 33 against Esmart 57, explicitly.** In `compare-afbc41-comp-afbc01.md`, frames 14, 15, 16 and 34 show `comp libliftoff/advise` = `33/57` on both sides, class `same-split`, change **`comp-split`**. Frame 24 shows `33/63`, class `advise-more-planes`, change `comp-split`. The pair is the same in the SPARSE and non-SPARSE runs. So libliftoff and `advise` agree on which layers go on planes, but disagree on where the composition goes. libliftoff uses AFBC Cluster 33. `advise` uses an Esmart plane, because its target is linear XR24 (`compose-target XR24 linear opaque` in the `result.txt` header).
- Against the linear comp run, the same five frames are `changed`, because the pair goes from `-/57` (or `-/63`) to `33/57` (or `33/63`). Frames 14-16 and 34 also go from 0/n placed to 3/n placed, and from class `advise-more-planes` to `same-split`. This is the same shift the afbc-comp page saw.
- **The SPARSE bit changes nothing that the harness records**: 0 `changed` frames, and no placement, verdict or class differs.

## 5. The non-SPARSE `--verbose` run of frames 14, 24 and 34 (observed (nanopc-t6, 2026-12-15))

`verbose-afbc01/liftoff.out` gives the same placements as the runner run (frames 0, 1, 2 = 14, 24, 34; `comp=33` each). The searches end as on the afbc-comp page: `score: 3 … tests: 137` (frame 14), `score: 0 … tests: 1` (frame 24) and `score: 3 … tests: 11` (frame 34). There are 50 `Early-exit` lines.

`verbose-afbc01/tally.txt` (the afbc-comp page's `tally.py`, unchanged) is **identical to that page's SPARSE `tally.txt`** apart from the first line (the input path). The checked trials:

| Trial (frames 14 / 34) | result | count f14 | count f34 |
|---|---|---|---|
| 57 with 33, 63, 69, 75 already allocated | `test-only commit failed (Invalid argument)` | 24 | 1 |
| 57 with 63, 69, 75 (no 33) | `success` | 24 | 1 |
| 63 with 33, 69, 75 | `success` | 24 | 1 |
| 33 alone (first step) | `success` | 1 | 1 |

`grep -c 'test-only commit failed'` gives 25. All 25 are on plane 57 (`Invalid argument`), and no other plane has one. Frame 24: every Esmart plane refuses the `rot90` layer with `incompatible properties`, as with SPARSE. **So without SPARSE, Cluster 33 still accepts the AFBC composition buffer in `TEST_ONLY`, and the fifth plane is still refused** (observed (nanopc-t6, 2026-12-15)). This matches the source page's reading that AFBC and the SPARSE bit play no part in the layer-count test (read from source there; the agreement is inferred).

## 6. drm.debug capture (runbook §2-§7, observed (nanopc-t6, 2026-12-15))

### 6.1 Value before, set, restore (verbatim, `drm-debug/debug-param.txt`, 2026-12-15)

```
DRM-DEBUG-OLD 0 at 2026-12-15 22:01:16Z (host UTC)
printk 7	4	1	7
kernel 6.18.55-current-rockchip64 dmesg-lines 1328
board-side restore timer started (900 s)
DRM-DEBUG-SET 0x16 read=22 at 2026-12-15 22:01:21Z (host UTC)
mark L-d-drm-debug-20261215T220121Z dmesg-lines-after-mark 1441
dmesg-full-lines 1903
dmesg-after-mark-lines 0
DRM-DEBUG-RESTORED want=0 read=0 at 2026-12-15 22:01:41Z (host UTC)
timer pid file removed
final read 0 at 2026-12-15 22:01:42Z (host UTC)
after: getty tty1 active dri-users []
DRM-DEBUG-RESTORED want=0 read=0 at 2026-12-15 22:01:45Z (host UTC)
```

- **drm.debug before: `0`. Set: `0x16` (`DRIVER | KMS | ATOMIC`), read back as `22`. After: `0`**, read back three times: by the explicit restore at 22:01:41Z, by the `EXIT` trap at 22:01:45Z (the restore is idempotent, so it ran a second time), and in `conditions-after.txt` at 22:03:16Z. There was no `DRM-DEBUG-RESTORE-FAILED` line. The mask was raised for about 20 s (22:01:21Z to 22:01:41Z host UTC).
- The console log level was 7, so the debug lines (level 7) went to the log buffer only (runbook §3). The `0x56` second pass was not needed, because `0x16` showed the failing check.
- **Board-side timer: the runbook's `kill` left an orphan.** `kill $(cat /tmp/drm-debug-restore.pid)` killed the `sh -c` parent, but not its `sleep 900` child (seen 46 s after the start as `sleep 900` with parent pid 1). With the parent gone, the restore `echo` could no longer run, so it could not write the parameter. The orphan `sleep` was killed by hand at about 22:02Z, and `pgrep -x sleep` then counted 0. The runbook's §6 `kill` should kill the process group or the `sleep` itself (a lead, §9).
- **The `/dev/kmsg` marker was lost to ring wrap**, so `dmesg-after-mark.txt` was empty (0 lines) and is not kept. The runbook warned about this (§4). The ring as read holds 1903 lines (`dmesg-ring.txt`, kernel time 72446.815 to 72452.646). That covers about 5.8 s, and all of it is `drm.debug` output (inferred from the content). What survived is the end of libliftoff's frame 34 search (`driver_real`), the `liftoff-crosscheck` (`advise`) requests for frames 14 and 34, and the kernel's fbdev restore after each. **Frame 14's refused trials are not in the capture.**

### 6.2 The refused request (2026-12-15, verbatim, `dmesg-ring.txt` lines 1262-1295, timestamps and the device prefix cut, pointers as printed)

The request is libliftoff's frame 34 trial that adds Esmart 57 to Cluster 33 (FB 100, inferred to be the AFBC composition buffer: it is the FB on 33 in every request of that search) and to Esmart 63, 69 and 75:

```
[drm:drm_atomic_set_fb_for_plane] Set [FB:100] for [PLANE:33:Cluster0-win0] state 00000000aeb52807
[drm:drm_atomic_set_fb_for_plane] Set [FB:96] for [PLANE:57:Esmart0-win0] state 000000007958fa7b
[drm:drm_atomic_set_crtc_for_plane] Link [PLANE:57:Esmart0-win0] state 000000007958fa7b to [CRTC:81:video_port0]
[drm:drm_atomic_set_fb_for_plane] Set [FB:97] for [PLANE:63:Esmart1-win0] state 00000000f7a13473
[drm:drm_atomic_set_fb_for_plane] Set [FB:98] for [PLANE:69:Esmart2-win0] state 000000000ac9e96f
[drm:drm_atomic_set_fb_for_plane] Set [FB:93] for [PLANE:75:Esmart3-win0] state 00000000e6b7eb6f
[drm:drm_atomic_check_only] checking 0000000026fd0444
[drm:drm_atomic_normalize_zpos] [PLANE:33:Cluster0-win0] normalized zpos value 0
[drm:drm_atomic_normalize_zpos] [PLANE:57:Esmart0-win0] normalized zpos value 1
[drm:drm_atomic_normalize_zpos] [PLANE:63:Esmart1-win0] normalized zpos value 2
[drm:drm_atomic_normalize_zpos] [PLANE:69:Esmart2-win0] normalized zpos value 3
[drm:drm_atomic_normalize_zpos] [PLANE:75:Esmart3-win0] normalized zpos value 4
[drm:drm_atomic_helper_check_planes] [CRTC:81:video_port0] atomic driver check failed
[drm:drm_atomic_check_only] atomic driver check for 0000000026fd0444 failed: -22
```

(Lines selected from the request. The `Added … state`, `NOFB` lines for 45 and 51, and `processing zpos` lines are in the file. Plane 33 has no `Link` line because it is already on CRTC 81, from the fbcon state.)

`drm-debug/requests.txt` (`requests.awk`) lists every request in the ring. The ones that matter, in order:

| line | planes with an FB (others off) | outcome | whose (inferred from order and FB ids; observed 2026-12-15) |
|---|---|---|---|
| 1120 | 33=98, 63, 69, 75 | accepted | end of libliftoff frame 14 (its final allocation) |
| 1159-1231 | 33=100 alone, then + 75, + 69, + 63 | accepted (4 requests) | libliftoff frame 34 |
| **1262** | **33=100, 57, 63, 69, 75** | **EINVAL** (`[CRTC:81:video_port0] atomic driver check failed`) | libliftoff frame 34 |
| 1404 | 57, 63, 69, 75 (33 off) | accepted | libliftoff frame 34 |
| 1461 | 33=100, 63, 69, 75 | accepted | libliftoff frame 34, final allocation |
| 1492 | 33=90 (fbcon), all others off, `drm_client_dev_restore` | COMMIT | kernel fbdev restore after `driver_real` closed |
| 1581, 1622 | 57=107 (advise's linear target), 63, 69, 75 | accepted | `liftoff-crosscheck` advise, frames 14 and 34 |
| 1663 onward | 33=90 (fbcon) | COMMIT (30 requests: one restore, 29 updates) | kernel fbdev restore, then fbcon cursor updates about every 0.2 s |

- **The failing check is the CRTC's, for five active planes.** No `[PLANE:` failure line appears in the ring. A case-insensitive grep for `vop2`, `afbc`, `modifier` and `format` finds only the `vop2_plane_atomic_update` lines of the fbdev commits below and the HDMI `hdmi_compute_format_bpc` lines of the fbdev restores, nothing in or near the refused request. The four-plane requests with AFBC 33 and the four-Esmart request without 33 were accepted. Observed (nanopc-t6, 2026-12-15). This is the shape the source page predicts for `vop2_crtc_atomic_check` returning `-EINVAL` silently when `nplanes > vp->nlayers` (budget 4 on this board, inferred there). It is also the same pair of lines that the 2026-12-14 linear sweep saw ([`rk3588-vop2-session-2026-12-14.md`](rk3588-vop2-session-2026-12-14.md) §2.2, observed 2026-12-14). The log shows that the CRTC driver check failed, not which line in it. So the cause is named from source and matches the log (inferred).
- **The `COMMIT` lines are not the harness.** They set plane 33 to the fbcon framebuffer (FB 90, XR24 1920x1080). The first one follows a request that relinks HDMI-A-1 to CRTC 81 and is closed by `drm_client_dev_restore] fbdev: ret=0`. The later ones come at intervals of about 0.2 s (kernel time 72446.918, 72447.122, 72447.326 …). This is the kernel's fbdev client restoring its plane after the last DRM master closed, then updating it (inferred from the log). The harness sends `TEST_ONLY` only (read from source, `driver_real.c` and `real.rs`). These commits happen at `drm.debug 0` as well, but are not printed then (inferred). The board state afterwards is the same as before (§2.3).

## 7. L-c: `calibration/scaled-range` on CRTC 81 (observed (nanopc-t6, 2026-12-15))

The copy was made by the committed tool (`--crtc 81`), not by hand. `run-scaled-range-crtc81/liftoff.out` and `verbose-scaled-range-crtc81/liftoff.out` agree on every placement:

| frame | layer 1 (32x32 AR24 scaled to) | libliftoff: layer 1 / layer 0 | tests (verbose) | kernel refusals for layer 1 (verbose) | advise | class |
|---|---|---|---|---|---|---|
| x2 | 64x64 | Esmart 75 / Esmart 69 | 2 | none | layer 0 on 57, layer 1 `Static(SCALING)`, target 63 | `liftoff-more-planes` |
| **x4** | 128x128 | **Esmart 75 / Esmart 69** | 2 | none | same | `liftoff-more-planes` |
| x5 | 160x160 | Esmart 75 / Esmart 69 | 2 | none | same | `liftoff-more-planes` |
| **x8** | 256x256 | **Esmart 75 / Esmart 69** | 2 | none | same | `liftoff-more-planes` |
| x9 | 288x288 | none / none (`placed=0/2`, both composed) | 4 | `ERANGE` on 75, 69, 63, 57 (lines 277-290) | same | `advise-more-planes` |

Per plane at 4x and 8x (observed (nanopc-t6, 2026-12-15)):
- **Esmart 75 (Esmart3): accepted the 4x and the 8x upscale** in `TEST_ONLY`, on the first try (`Layer … -> plane 75: success`).
- **Esmart 69, 63, 57: not tried at 4x or 8x.** libliftoff's search exits early after 75 and 69 succeed (score 2). At 9x, all four Esmart planes refuse the scaled layer with `ERANGE`, which matches an 8x upscale limit for a 32x32 source.
- **Cluster 33, 45, 51 (the 4x class): not tried at any factor.** No `success`, `failed` or `incompatible` line names them for layer 1. The buffers are linear AR24, and libliftoff skips the Cluster planes silently for linear framebuffers (inferred, as on the `-leads` page §3). **The Cluster 4x limit is still not observed.**
- The `advise` side and the classes are as on the `-leads` page. The Rust side applies the file's `scaling=` map for planes 10-13, which does not cover device planes 33-75, so `advise` blocks layer 1 statically. The classes therefore show a missing map, not a hardware disagreement (inferred, `-leads` page §3).

## 8. Method (2026-12-15)

The ssh destination is written `<board>`; it was taken from the lease environment and not written to any file.

```
# host, repository root at 548ed16ce9d8, session of 2026-12-15
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh                         # -> liftoff-real-driver (unchanged, no wrapper)
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml    # -> liftoff-crosscheck
# BIN: driver_real (= liftoff-real-driver), liftoff-crosscheck (built 2026-12-15)
R=docs/liftoff-board-nanopc-t6-2026-12-15-afbc-nosparse
F=tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck
scripts/liftoff-frame-variant.sh --comp --comp-modifier 0x0800000000000001 $F $R/nanopc-t6-rk3588-comp-afbc01.xcheck
scripts/liftoff-frame-variant.sh --crtc 81 tools/liftoff-crosscheck/calibration/scaled-range.xcheck $R/scaled-range-crtc81.xcheck
# trimmed files (2026-12-15): see §1 (verbose-afbc01/…-f14-f24-f34.xcheck, drm-debug/…-f14-f34.xcheck)
S="bash $R/session.sh"     # with BOARD_SSH=<board> BIN=<bin dir>
$S state $R/conditions-before.txt
$S guard-stop
$S comp-afbc01; $S comp-afbc41; $S verbose; $S scaled-range-81; $S verbose-sr81
$S drm-debug               # runbook §2-§6: save, 900 s board timer, 0x16, marker, runner f14+f34, capture, restore
# (by hand, 2026-12-15) ssh <board> -- kill <pid of the orphan sleep 900>   (§6.1)
$S guard-restore
$S state $R/conditions-after.txt
A=docs/liftoff-board-nanopc-t6-2026-12-15-afbc-comp
L=docs/liftoff-board-nanopc-t6-2026-12-15-leads
P="python3 -I scripts/liftoff-real-compare.py"
$P --old-label 2026-12-15-afbc41 --new-label 2026-12-15-nosparse-afbc01 $A/run-comp-afbc41/result.txt $R/run-comp-afbc01/result.txt > $R/compare/compare-afbc41-12-15-comp-afbc01.md
$P --old-label nosparse-afbc41 --new-label nosparse-afbc01 $R/run-comp-afbc41/result.txt $R/run-comp-afbc01/result.txt > $R/compare/compare-afbc41-comp-afbc01.md
$P --old-label 2026-12-15-afbc41 --new-label nosparse-afbc41 $A/run-comp-afbc41/result.txt $R/run-comp-afbc41/result.txt > $R/compare/compare-afbc41-12-15-afbc41.md
$P --old-label 2026-12-15-comp-linear --new-label nosparse-afbc01 $A/run-comp-linear/result.txt $R/run-comp-afbc01/result.txt > $R/compare/compare-comp-linear-12-15-comp-afbc01.md
$P --old-label leads-scaled-range-crtc81 --new-label nosparse-scaled-range-crtc81 $L/run-scaled-range-crtc81/result.txt $R/run-scaled-range-crtc81/result.txt > $R/compare/compare-leads-scaled-range-crtc81.md
python3 -I $A/verbose-afbc/tally.py $R/verbose-afbc01/driver.err > $R/verbose-afbc01/tally.txt
awk -f $R/drm-debug/requests.awk $R/drm-debug/dmesg-ring.txt > $R/drm-debug/requests.txt
scripts/check-no-board-secrets.sh origin/main
scripts/liftoff-report-lint.sh docs/liftoff-board-nanopc-t6-2026-12-15-afbc-nosparse.md
bash scripts/check-md-links.sh
```

## 9. Limits and leads for the planner (2026-12-15)

- One boot of one board, one mode (1920x1080). Each runner run is one sample per frame. The verbose run covers frames 14, 24 and 34 only; for frames 15 and 16, the reason (57 refused) is inferred to be the same.
- `TEST_ONLY` only. The AFBC buffer is zero-filled, nothing of the harness was committed, and no picture was looked at: no scanout and no AFBC-content claim.
- **The drm.debug capture holds frame 34's refusal only.** Frame 14's trials (24 refusals) were overwritten when the ring wrapped. A capture with a streaming reader (`dmesg -w` or `cat /proc/kmsg` started before the run, into a board temp file) would keep all of them. That is a runbook change, left to the planner.
- **Runbook §6 `kill`:** it kills the timer's `sh -c` but leaves `sleep 900` running as an orphan, which cannot write anything but stays as a process until it ends. Killing the process group (`setsid` at start, then `kill -- -PGID`), or `pkill -P <pid>` before the `kill`, would leave nothing. Also, runbook §6's `awk` cut depends on the marker surviving. It did not survive here.
- **L-d:** the SPARSE bit is ruled out as a factor of the five-plane refusal (observed (nanopc-t6, 2026-12-15)). The kernel log places the refusal in the CRTC check (observed), and the source page names the layer budget (read from source). Whether libliftoff with Cluster 33 plus three Esmart planes is "better" than `advise` with Esmart 57 plus three is a policy question, not a kernel one.
- **L-c:** the Cluster 4x class needs AFBC frame-layer buffers to be tried at all, and the Rust side needs a `scaling=` map for planes 33-75 in the calibration copy. Both are unchanged from the `-leads` page.
