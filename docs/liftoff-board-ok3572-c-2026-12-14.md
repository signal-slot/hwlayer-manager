# libliftoff cross-check rerun with the fixed harness: Forlinx OK3572-C (RK3572 / VOP2), 2026-12-14

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page reruns the 2026-12-13 cross-check of [`liftoff-board-ok3572-c-2026-12-13.md`](liftoff-board-ok3572-c-2026-12-13.md) (cited below as "the 2026-12-13 page"; it is not edited here) on the same Forlinx OK3572-C, kernel and frame file, with the harness fixed for the three gaps that page found: the opt-in composition layer in the C real driver (L-a), the per-topology edge rule in the fake model (L-b) and per-plane scaling limits in `real` (L-c).
Two runner runs were made through `scripts/liftoff-board-run.sh`, `TEST_ONLY` only, `--iterations 100`: (1) `plain`, the frame file `tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck` unchanged; (2) `comp`, a copy that adds `liftoff-composition-layer on`. The host fake replay of the same file was rerun with and without the edge rule.

**Both runner runs printed `restore: ok` and `run: ok`** (§3). **But libliftoff's side of both runs is `skipped:crtc-inactive` on 34 of 35 frames** (frame 29 is `skipped:unsupported-format`, as before), so no libliftoff answer from the board can be compared with the 2026-12-13 page. The board was not in the 2026-12-13 state: weston was running and held the DRM device; stopping it (as earlier sessions on this board did) switched both CRTCs off, and the C driver skips a frame whose CRTC is inactive (§2, §5). The Rust planners still ran: their `TEST_ONLY` checks carry a modeset, and every one of their answers is the same as on 2026-12-13 (§4).
Only `TEST_ONLY` commits were sent by the two programs, and nothing was committed to the display by this session. Weston's own stop and restart switched the CRTCs off and on again (§3).

The result describes one device, one kernel and one boot. **It is portability evidence outside milestones M1-M3. It is never claimed for M1, M2 or M3, and no hardware milestone is claimed.**

Tags used on this page: **observed (ok3572-c, 2026-12-14)** (from the board, board `date -u`), **observed (ok3572-c, 2026-12-13)** (quoted from the 2026-12-13 page), **host 2026-12-14** (fake replay, no hardware claim), **read from source** (file named), **inferred**, **not measured**.

Raw files are in `liftoff-board-ok3572-c-2026-12-14/`:
- `plain/` and `comp/`: per runner run, the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt`, `summary.txt`), its stdout and stderr (`script-stdout.txt`, `script-stderr.txt` (empty)) and its exit status (`script-exit.txt`). `comp/ok3572-c-rk3572-comp.xcheck` is the frame file of run (2): the unchanged file plus one line `liftoff-composition-layer on` after `origin`.
- `conditions.sh`: the read-only state check (sysfs, `/proc`, `ps`, `dmesg | wc -l`, `ls`, `df`); `conditions-before.txt` and `conditions-after.txt`: its output before and after the session.
- `display-stop.txt`, `display-restore.txt`: `scripts/display-guard.sh` detect/stop and restore around both runs.
- `drm-state-while-stopped.txt`: connector, debugfs CRTC state and the last kernel lines, read after both runs with weston still stopped (copied from the session terminal).
- `dmesg-session.txt`: the dmesg line counts at each step and the 16 kernel lines the session added (copied from the session terminal).
- `fake/`: the host fake replays of 2026-12-14: `fake-replay-strict.txt` (the unchanged file, edge rule off) and `fake-replay-accept.txt` (the copy `ok3572-c-rk3572-edge-accept.xcheck`, whose only change is `profile generic edge=accept`, the rule `topologies/rk3572-ok3572-c.xcheck` sets for this board); the fake driver's host path replaced by a placeholder.
- `compare-plain.md`, `compare-comp.md`: `scripts/liftoff-real-compare.py` of the 2026-12-13 `result.txt` against each run.
- `binaries.sha256.txt`: sha256 of the two board binaries and the driver's build versions.

Every board output went through the runner's own scrub (runner runs) and `scripts/redact-board-log.sh`, which changed nothing. As on 2026-12-13, the runner's scrub rewrote the board label in the fixture path of the `origin` line of each `result.txt` (`fixtures/rk3572-<board>-2026-12-13.probe.txt`); the file meant is `fixtures/rk3572-ok3572-c-2026-12-13.probe.txt`. `scripts/check-no-board-secrets.sh -- docs/liftoff-board-ok3572-c-2026-12-14.md docs/liftoff-board-ok3572-c-2026-12-14` reports `clean (files)`.

## 1. Versions and setup (observed (ok3572-c, 2026-12-14) unless tagged)

| Item | Value |
| --- | --- |
| Board | Forlinx OK3572-C (FET3572-C SoM, Rockchip RK3572), factory Buildroot image, the same unit as on 2026-12-13 |
| Kernel | `Linux 6.12.58 aarch64` (`conditions-before.txt`, `result.txt`), as on 2026-12-13 |
| DRM driver | `rockchip` 4.0.0 on `/dev/dri/card0` (`driver.err`), the only card; blend enum from the device `opaque=2 premul=0 coverage=1`, as on 2026-12-13 |
| libliftoff | pin `c4226a7` (commit `c4226a79b7a5`); libdrm `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver; as on 2026-12-13 |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64: Ubuntu clang 18.1.3, the bootstrapped GNU ld (`binutils-aarch64-linux-gnu 2.44-3`), Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1`, fetched by the script into the dependency cache (`binaries.sha256.txt`); the same toolchain as on 2026-12-13 |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, rustc 1.100.1 (`20ddd0171` 2026-11-25), `aarch64-unknown-linux-musl`, release, static |
| Repository commit | `244c36078083` (both binaries built from it). It holds the L-a (`dd9a75f4`), L-b (`3dcb3ceb`) and L-c (`6901bda9`) changes; the 2026-12-13 binaries were built from `a3f124fea0ec` |
| Frame files | run (1): `frames/board/ok3572-c-rk3572.xcheck`, 35 frames, unchanged since 2026-12-13 (`origin observed 2026-12-13 ...`); run (2): its copy `comp/ok3572-c-rk3572-comp.xcheck` |
| Runner options | `BOARD_SSH=<board>` (root login, so no `BOARD_SUDO`), `--device /dev/dri/card0`, `--iterations 100`, no `--display-unit` (the image has no systemd; weston was stopped and restarted around both runs with `scripts/display-guard.sh`, §3) |
| `real` header | `options: profile=Generic scaling=59=up:0x80000/down:0x80000,106=up:0x80000/down:0x80000,149=up:0x80000/down:0x40000,167=up:0x80000/down:0x40000,184=up:0x80000/down:0x80000,203=up:0x80000/down:0x80000,77=none,124=none` (both runs). On 2026-12-13 it was `scaling=up:0x80000/down:0x80000` for every plane. `device-outputs: 94,141`, `device-planes: 59,106,149,167,184,203,77,124`, as on 2026-12-13 |
| CPU and governor | 8 CPUs in three cpufreq policies (cpu0-3, cpu4-5, cpu6-7), governor `schedutil` on all, not pinned and not changed; load average 0.00 / 0.00 / 0.00 before, 0.10 / 0.03 / 0.01 after |
| Uptime | 10758 s (about 2 h 59 min) at the start, so the board was booted again after the 2026-12-13 session (**inferred** from the uptime; the 2026-12-13 page gives about 21 h 49 min at 11:14Z that day) |

Session times (board `date -u`, observed (ok3572-c, 2026-12-14)): first ssh 18:13:58Z; conditions before 18:15:18Z; weston stopped 18:15:36Z; run (1) `2026-12-14 18:15Z` and run (2) `2026-12-14 18:16Z` (host UTC, `header.txt`); weston restored 18:16:39Z; conditions after 18:16:51Z.

## 2. Why libliftoff's side was skipped (2026-12-14)

| Step | Evidence | Tag |
| --- | --- | --- |
| Weston was running at the start (`weston`, `weston-keyboard`, `weston-desktop-shell`), `DSI-1` and `HDMI-A-1` `enabled` in sysfs. On 2026-12-13 no weston was running and both CRTCs were active | `conditions-before.txt`; the 2026-12-13 page §3 | observed (ok3572-c, 2026-12-14); observed (ok3572-c, 2026-12-13) |
| While weston holds DRM master, another process's atomic requests (`TEST_ONLY` included) are refused, so the runs had to stop it, as the 2026-12-12 and 2026-12-14 sessions on this board did with `S49weston` / `display-guard.sh` | DRM core: `DRM_IOCTL_MODE_ATOMIC` is a master-only ioctl; not re-read for the Forlinx 6.12.58 tree, whose source is not public | inferred |
| Stopping weston switched both CRTCs off: `vop2_crtc_atomic_disable ... vp1` and `vp0` in dmesg; debugfs `crtc[94]: enable=0 active=0`; all three connectors `enabled=disabled` in sysfs | `dmesg-session.txt`, `drm-state-while-stopped.txt` | observed (ok3572-c, 2026-12-14) |
| `driver_real` reads the frame's CRTC and prints `skipped:crtc-inactive` when it has no active mode; it never sets a mode | `tools/liftoff-crosscheck/c/real/driver_real.c` (the `crtc-inactive` branch of the per-frame function) | read from source |
| `liftoff-crosscheck real` builds every check with a modeset (connector `CRTC_ID`, CRTC `MODE_ID`, `ACTIVE=1`) and `TEST_ONLY \| ALLOW_MODESET`, because it never commits; so its checks were answered with the CRTC off | `crates/composition-drm/src/lib.rs` (`request`: `modeset = !output.modeset_done`; `check`) | read from source |
| Lighting the CRTC for the runs would need a real modeset commit, which this item forbids (no display commit) | the item's rules | n/a |

So in this board state the composition-layer path (L-a) and libliftoff's cursor trials could not be exercised. Getting them needs the board with an active CRTC and no DRM master (the 2026-12-13 state) or a driver that tests with a modeset as `real` does (§6, lead L-e).

## 3. Session, display state and verdict lines (2026-12-14)

**As found** (18:15:18Z, `conditions-before.txt`, read only): weston, `weston-keyboard` and `weston-desktop-shell` running; `/dev/dri`: `by-path card0 renderD128`; `card0-DSI-1` connected, enabled, 1024x600; `card0-HDMI-A-1` connected, enabled, 1920x1080; `card0-Writeback-1` connected, disabled; dmesg 1159 lines; `/tmp` entries `.rkaiq_3A dbus fontconfig lighttpd resolv.conf`, no `liftoff-board.*` directory; `lsmod` 6 lines; `/` 12G free.

**Display guard** (`display-stop.txt`, `display-restore.txt`): `scripts/display-guard.sh` was copied to its own `mktemp -d` directory under the board's `/tmp`. `detect` printed `init.d/S49weston`; `stop` printed `DISPLAY-GUARD stopped init.d/S49weston`, `stop exit 0` (18:15:36Z), and `pidof weston` was empty. After both runs `restore` printed `DISPLAY-GUARD restored init.d/S49weston active`, `restore exit 0` (18:16:39Z); weston ran again; the guard directory was removed and checked gone.

**Run (1), plain** (`plain/script-stdout.txt`, verbatim; exit status 0):

```
SESSION start=2026-12-14 18:15Z (host UTC) kernel=6.12.58 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card0-DSI-1 1024x600;mode card0-HDMI-A-1 1920x1080;mode card0-Writeback-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver rockchip, result in result.txt
classes: not-compared(liftoff-skipped)=35
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

**Run (2), composition layer on** (`comp/script-stdout.txt`, verbatim; exit status 0):

```
SESSION start=2026-12-14 18:16Z (host UTC) kernel=6.12.58 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card0-DSI-1 1024x600;mode card0-HDMI-A-1 1920x1080;mode card0-Writeback-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver rockchip, result in result.txt
classes: not-compared(liftoff-skipped)=35
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

The verdict lines, as printed by `scripts/liftoff-board-run.sh` in both runs:

```
restore: ok
run: ok
```

`script-stderr.txt` and `crosscheck.err` are empty in both runs. The `mode` lines are sysfs mode lists, which stay filled while a connector is off. No hand-repeat was made.

**Kernel log** (`dmesg-session.txt`): 1159 lines before; 1162 after weston stopped (3 lines: `Crtc atomic disable vp1`, `vop disable intf:800`, `Crtc atomic disable vp0`); 1162 after run (1) and after run (2), so the two runs added no kernel line (on 2026-12-13 libliftoff's trial commits added 16 `*ERROR*` lines; with libliftoff skipped there were none); 1175 after weston's restart (13 lines: VP0 1920x1080p60 on HDMI and VP1 1024x600p56 on MIPI DSI enabled again).

**After** (18:16:51Z, `conditions-after.txt`, read only): weston, `weston-keyboard` and `weston-desktop-shell` running (new process ids, because they were restarted); `card0-DSI-1` and `card0-HDMI-A-1` connected and enabled, `card0-Writeback-1` connected and disabled, the same first modes; debugfs `crtc[94]` and `crtc[141]` `enable=1 active=1`; `/tmp` holds the same 5 entries, no `liftoff-board.*` directory, the guard directory gone; `lsmod` 6 lines; `/` 12G free; no `driver_real` or `liftoff-crosscheck` process.

The board is as found: the same processes running (restarted), the same connectors enabled and the same files in `/tmp`. Nothing was installed. The board was not rebooted, no module was loaded, and no DRM, udev, seat or boot configuration was changed. No process of this session is left on the board.

## 4. Summary and frame-by-frame comparison with 2026-12-13

| Class (`advise` against libliftoff) | 2026-12-13 (observed (ok3572-c, 2026-12-13)) | 2026-12-14 plain (observed (ok3572-c, 2026-12-14)) | 2026-12-14 comp (observed (ok3572-c, 2026-12-14)) |
| --- | --- | --- | --- |
| `same-split` | 30 | 0 | 0 |
| `liftoff-more-planes` | 4 (frames 15, 16, 25, 34) | 0 | 0 |
| `not-compared(liftoff-skipped)` | 1 (frame 29) | 35 (34 `crtc-inactive`, frame 29 `unsupported-format`) | 35 (the same) |

`scripts/liftoff-real-compare.py` (`compare-plain.md`, `compare-comp.md`): `same` 1 (frame 29), `changed` 34, `only-old` 0, `only-new` 0, for both runs. Every `changed` is libliftoff's `accept` becoming `skipped:crtc-inactive` and the class becoming `not-compared(liftoff-skipped)`.

**Rust planners.** Leaving out the timing fields (`*_median_ns`, `*_p99_ns`, `*_stable`), every `advise` and engine field of all 35 frames is the same in both 2026-12-14 runs as on 2026-12-13: verdicts, placed counts, assignments, composed sets, blockers, `advise_target`, candidates, checks and refusals (observed (ok3572-c, 2026-12-14), compared with `diff` against the 2026-12-13 `result.txt`). `*_stable=1` on all 68 Rust timing lines of each run. The Rust answers were made with the CRTC off, inside a `TEST_ONLY` modeset (§2); that the kernel answers the same with the CRTC on and off is observed for these 35 frames only.

**Fake replay** (host 2026-12-14). With the edge rule off, the replay of the unchanged file gives the 2026-12-13 replay line for line (only the driver path differs): per model setting both-accept 28, both-reject 5, core-only 2 (frames 25, 26). With `edge=accept` (the copy in `fake/`): both-accept 30, both-reject 5, core-only 0, findings 0; frames 25 and 26 become `both-accept` with libliftoff `placed=2/2 planes=59,77` in both model settings (3 tests each), every other line keeps its class.

Per frame (columns 3-4 quoted from the 2026-12-13 page, observed (ok3572-c, 2026-12-13); columns 5-7 observed (ok3572-c, 2026-12-14); columns 8-9 host 2026-12-14, structural / full model when they differ):

| # | Frame | libliftoff 2026-12-13 | Class 2026-12-13 | libliftoff 2026-12-14 plain / comp | Class 2026-12-14 plain / comp | `advise` and engine 2026-12-14 vs 2026-12-13 | Fake replay 2026-12-14, edge rule off | Fake replay 2026-12-14, `edge=accept` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | `two-planes` | accept 2/2 `0:59 1:184` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 1 | `rotate` | accept 2/2 `0:59 1:184` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 2 | `move-0` | accept 2/2 `0:59 1:184` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 3 | `move-900` | accept 2/2 `0:59 1:184` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 4 | `move-1800` | accept 2/2 `0:59 1:184` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 5 | `move-2700` | accept 2/2 `0:59 1:184` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 6 | `a-over-b` | accept 2/2 `0:184 1:59` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 7 | `b-over-a` | accept 2/2 `0:59 1:184` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 8 | `alpha-plane` | accept 2/2 `0:184 1:59` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 9 | `alpha-pixel` | accept 2/2 `0:184 1:59` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 10 | `combo-1-layer-full` | accept 1/1 `0:59` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 11 | `combo-2-layers` | accept 2/2 `0:59 1:77` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 12 | `combo-3-layers` | accept 3/3 `0:59 1:184 2:77` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 13 | `combo-4-layers` | accept 4/4 `0:59 1:167 2:184 3:77` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 14 | `combo-5-layers` | accept 5/5 `0:59 1:149 2:167 3:184 4:77` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 15 | `combo-6-layers` | accept 5/6 `0:- 1:59 2:149 3:167 4:184 5:77` composed 0 | `liftoff-more-planes` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-reject | both-reject |
| 16 | `combo-7-layers` | accept 5/7 `0:- 1:- 2:59 3:149 4:167 5:184 6:77` composed 0,1 | `liftoff-more-planes` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-reject | both-reject |
| 17 | `combo-1-layer-partial` | accept 1/1 `0:59` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 18 | `combo-plane-alpha-50` | accept 2/2 `0:59 1:77` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 19 | `combo-argb-opaque` | accept 2/2 `0:59 1:77` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 20 | `combo-blend-premultiplied` | accept 2/2 `0:59 1:77` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 21 | `combo-blend-coverage` | accept 2/2 `0:59 1:77` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 22 | `combo-upscale-2x` | accept 2/2 `0:59 1:184` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 23 | `combo-downscale-2x` | accept 2/2 `0:59 1:184` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 24 | `combo-rotate-90` | accept 1/2 `0:59 1:-` composed 1 | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-reject | both-reject |
| 25 | `combo-off-screen` | accept 2/2 `0:59 1:77` | `liftoff-more-planes` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | core-only | both-accept |
| 26 | `combo-partly-off-screen` | accept 2/2 `0:59 1:77` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | core-only | both-accept |
| 27 | `combo-nv12` | accept 2/2 `0:59 1:184` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 28 | `combo-nv12-upscale-2x` | accept 2/2 `0:59 1:184` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 29 | `combo-unsupported-format-HWLX` | skipped:unsupported-format | `not-compared(liftoff-skipped)` | skipped:unsupported-format / skipped:unsupported-format | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-reject | both-reject |
| 30 | `zpos-distinct-3` | accept 3/3 `0:59 1:184 2:77` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 31 | `zpos-inverted-3` | accept 3/3 `0:184 1:167 2:59` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 32 | `zpos-sparse-3` | accept 3/3 `0:59 1:184 2:77` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 33 | `zpos-bg-on-top-2` | accept 2/2 `0:184 1:59` | `same-split` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-accept | both-accept |
| 34 | `combo-8-layers-beyond-planes` | accept 5/8 `0:- 1:- 2:- 3:59 4:149 5:167 6:184 7:77` composed 0,1,2 | `liftoff-more-planes` | skipped:crtc-inactive / skipped:crtc-inactive | `not-compared(liftoff-skipped)` / `not-compared(liftoff-skipped)` | same as 2026-12-13 | both-reject | both-reject |

## 5. What the fixes were expected to change, and what this run shows (2026-12-14)

| Gap (2026-12-13 page §5.4) | Expected change | What this run shows | Tag |
| --- | --- | --- | --- |
| **L-c** `real` gave every plane the first plane's scaling, so cursor 77 was offered 8x scaling | the header lists limits per plane, and cursor 77 no longer gets scaling | the `real` header now reads `...,77=none,124=none` and `down:0x40000` (4x) on Cluster 149 and 167 (§1). No Rust answer changed on any frame: no frame put a scaled layer on 77 on 2026-12-13 either (the 2026-12-13 page §5.4). The 13 cursor refusals of 2026-12-13 were libliftoff trial commits, which L-c does not touch (libliftoff asks the kernel); libliftoff did not run today, so whether they recur is **not measured** | observed (ok3572-c, 2026-12-14); comparison with observed (ok3572-c, 2026-12-13) |
| **L-a** frames 15, 16, 34 (`combo-6/7/8`) not comparable without a composition layer | with `liftoff-composition-layer on`, libliftoff keeps a plane for the composed result, so its split can be compared with `advise`'s (target on 59) | **not measured**: libliftoff was skipped on these frames in run (2) too. What run (2) does show: `driver_real` accepted the directive on the board, printed every frame line with the trailing ` comp=-` (35 of 35, `comp/liftoff.out`), and `liftoff-crosscheck real` read those lines and wrote the same result format as run (1) | observed (ok3572-c, 2026-12-14) |
| **L-b** frames 25, 26: the fake model refused off-screen destinations that the kernel accepted | with the board's edge rule (`edge=accept`), the replay places the layer as the kernel did | the replay now gives libliftoff `placed=2/2 planes=59,77` on frames 25 and 26 (both model settings), the same placement (`0:59 1:77`) the kernel accepted on 2026-12-13. Today's kernel answer for these frames is **not measured** (libliftoff skipped); the Rust answers (25: `advise` 1/1 `0:59`, 26: 2/2 `0:59 1:149`) are as on 2026-12-13 | host 2026-12-14 against observed (ok3572-c, 2026-12-13) |

The fake replay with the edge rule off is unchanged from 2026-12-13, so the edge rule changes nothing for files that do not set it (host 2026-12-14).

## 6. Leads for the planner (not done here)

- **L-e** `driver_real` skips a frame whose CRTC is off, while `real` tests with a `TEST_ONLY` modeset (§2). A `driver_real` option that adds the connector `CRTC_ID`, the CRTC `MODE_ID` (the connector's preferred mode) and `ACTIVE=1` to libliftoff's request and passes `DRM_MODE_ATOMIC_ALLOW_MODESET` to `liftoff_output_apply` would make the two sides comparable on a board whose compositor had to be stopped. Still `TEST_ONLY`; nothing committed. This would be a change in `tools/liftoff-crosscheck/c/real` with host tests.
- **L-f** Until then, the L-a and L-c board evidence on this board needs a session that finds it with active CRTCs and no DRM master (the 2026-12-13 state). Weston's state at boot differs between boots (not running on 2026-12-13, running today); why was not checked.
- L-d (Cluster AFBC decoder sharing) stays open as on the 2026-12-13 page.

## 7. Timings (observed (ok3572-c, 2026-12-14))

Only the Rust planners have times today; libliftoff has none (skipped). Conditions differ from 2026-12-13: the CRTC was off and each check carried a modeset, so these figures are not a like-for-like repeat (**inferred**). Governor `schedutil`, not pinned; no compositor during the runs; single boot; release builds as in §1. Run (1) medians over 100 iterations:
- `advise`: 26.7-27.3 µs for 1 layer; 27.0-55.2 µs for 2 layers; 38.0-38.7 µs for 3 layers; 62.7 / 82.2 µs for 4 / 5 layers; 75.8 / 107.0 / 127.9 µs for the 6 / 7 / 8-layer splits (observed (ok3572-c, 2026-12-14)).
- `Engine::plan+validate`: 27.9 µs for 1 layer; up to 53.2 µs for 2 layers; 39.5-40.1 µs for 3 layers; 44.9 / 53.7 µs for 4 / 5 layers; static refusals 4.1-8.3 µs (observed (ok3572-c, 2026-12-14)).
- p99 at most 144.8 µs (frame 34). Run (2) is within 0.6 µs of run (1) on every median range above (observed (ok3572-c, 2026-12-14)).
- libliftoff `apply` and `test` times: **not measured** (skipped).

No figure is compared with another board here, and no speed advantage is claimed.

## 8. Draft WP5-04 / WP5-06 row text update (drafts only, not applied)

For the item that applies the 2026-12-13 page's §7 drafts to `docs/open-issues.md`; this page does not change that file. Suggested sentence to append to the OK3572-C part of the WP5-04 draft:

```markdown
A rerun with the fixed harness on 2026-12-14 ([`liftoff-board-ok3572-c-2026-12-14.md`](liftoff-board-ok3572-c-2026-12-14.md)) gave the same `advise` and engine answers on all 35 frames, but no libliftoff answer: weston had to be stopped, which switched the CRTCs off, and the C driver skips inactive CRTCs, so the composition-layer and cursor-scaling effects stay not measured on this board; with the board's edge rule the fake replay now places the off-screen frames 25 and 26 as the kernel did on 2026-12-13. Portability evidence outside M1-M3
```

No WP5-06 change: the 2026-12-14 Rust times were taken with the CRTC off (§7), and there is no libliftoff time.

## 9. Method (2026-12-14)

The ssh destination is written `<board>`; it was read from the lease's environment variable and written nowhere. Work directories are `mktemp -d` under `/tmp` on the board.

```
# host
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh            # cross mode; -> liftoff-real-driver (copied as BIN/driver_real)
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml   # -> BIN/liftoff-crosscheck
sed '27a liftoff-composition-layer on' frames/board/ok3572-c-rk3572.xcheck > comp/ok3572-c-rk3572-comp.xcheck
ssh <board> -- sh -s < conditions.sh > conditions-before.txt     # read only
# display guard: copy scripts/display-guard.sh to W=$(mktemp -d /tmp/lg.XXXXXX)
ssh <board> -- "sh $W/display-guard.sh detect; sh $W/display-guard.sh stop $W/state"
BOARD_SSH=<board> bash scripts/liftoff-board-run.sh --bin-dir BIN \
    --frames tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck \
    --device /dev/dri/card0 --out plain --iterations 100
BOARD_SSH=<board> bash scripts/liftoff-board-run.sh --bin-dir BIN \
    --frames comp/ok3572-c-rk3572-comp.xcheck \
    --device /dev/dri/card0 --out comp --iterations 100
ssh <board> -- "sh $W/display-guard.sh restore $W/state; rm -rf $W"
ssh <board> -- sh -s < conditions.sh > conditions-after.txt      # read only
bash tools/liftoff-crosscheck/build-liftoff.sh                     # fake driver
cargo run --release -- run frames/board/ok3572-c-rk3572.xcheck --driver <fake driver>                    # edge rule off
cargo run --release -- run fake/ok3572-c-rk3572-edge-accept.xcheck --driver <fake driver>                # edge=accept
python3 -I scripts/liftoff-real-compare.py --old-label 2026-12-13 --new-label '2026-12-14 plain' \
    docs/liftoff-board-ok3572-c-2026-12-13/result.txt plain/result.txt > compare-plain.md   # and the same for comp
# every file through scripts/redact-board-log.sh (no change)
```

No script or tool was changed. The per-frame tables of `scripts/liftoff-real-table.py` are not repeated here: libliftoff has no row content today, and the Rust rows equal the 2026-12-13 page §9 apart from the times.

## 10. Limits of this run (2026-12-14)

- One session on one boot of one board, with the CRTCs off during both runs. Every libliftoff answer is missing; the run is no evidence for or against L-a or the libliftoff side of L-c on hardware.
- The Rust answers are `TEST_ONLY` modeset checks on an inactive CRTC; that they equal the 2026-12-13 answers (CRTC on) is observed for these 35 frames only.
- The fake replay is host data with no hardware claim; its match with the kernel on frames 25 and 26 is against the 2026-12-13 kernel answer.
- No picture was checked, and nothing was committed by the two programs.
