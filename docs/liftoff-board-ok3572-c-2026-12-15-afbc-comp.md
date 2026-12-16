# libliftoff cross-check with an AFBC composition buffer and `liftoff-modeset on`: Forlinx OK3572-C (RK3572 / VOP2), 2026-12-15

This page is the first RK3572 run of lead L-d (the AFBC composition buffer). It follows [`liftoff-board-ok3572-c-modeset-runbook.md`](liftoff-board-ok3572-c-modeset-runbook.md) and repeats the `modeset-comp` run of [`liftoff-board-ok3572-c-2026-12-15.md`](liftoff-board-ok3572-c-2026-12-15.md) ("the 2026-12-15 page", not edited here). The difference is that the composition buffer is AFBC: the frame file also carries `liftoff-composition-modifier`. The same board, kernel and frame file are used. Before any DRM work, Weston's state at boot was recorded (lead L-f) with the read-only commands of [`liftoff-ok3572-c-weston-boot-notes.md`](liftoff-ok3572-c-weston-boot-notes.md) ("the Weston notes", §4). The results are checked against the read-from-source prediction [`liftoff-board-expect-rk3572-afbc-comp-source.md`](liftoff-board-expect-rk3572-afbc-comp-source.md) ("the prediction").

**Headline (observed (ok3572-c, 2026-12-15)).**
- **Weston at boot.** Weston was started by `/etc/init.d/S49weston` under BusyBox init. Its parent is pid 1, it started about 8 s after boot, it held DRM master (`clients`: `weston ... master y`), and both CRTCs were active. This is the state of 2026-12-14 and the 2026-12-15 morning, now seen on a fourth boot. It rules out hypotheses H3, H4 and H5 for this boot (§1).
- **AFBC composition modifier.** The primary plane 59 lists only linear in `IN_FORMATS`. The Cluster planes 149 and 167 list 16 AFBC 32x8 variants. The run used `0x0800000000000002` (32x8, no SPARSE) and repeated it with the `afbc-modifier-pick` choice `0x0800000000000042` (32x8 + SPARSE).
- **ADDFB2.** Every AFBC run accepted the 1920x1080 AFBC buffer at ADDFB2 (no `skipped:addfb-*`, no `composition-fb:` line) on all 34 frames that make one.
- **No composition plane.** libliftoff never put the AFBC composition layer on a plane: `comp=-` on all 35 frames.
- **Frames with more layers than planes.** On frames 15, 16 and 34, and on frame 24, libliftoff answered `accept placed=0/n` with every layer composed. The kernel accepted those `TEST_ONLY` modesets with no plane enabled. No `EINVAL` appeared anywhere.
- **Classes.** Every AFBC run printed `advise-more-planes=4 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=29`, the prediction's count.
- **Prediction.** Every checked row of the prediction held (§5).
- **No five-plane limit.** The RK3588 five-plane `EINVAL` of L-d has no counterpart here: no request carried the AFBC buffer.

The result describes one device, one kernel and one boot. **It is portability evidence only, outside milestones M1-M3. No M1, M2 or M3 claim is made, and no hardware milestone is claimed.** The two programs sent only `TEST_ONLY` commits, and this session committed nothing to the display. Weston's own stop and restart, done by `scripts/display-guard.sh`, switched the CRTCs off and on again (§3). The board was not rebooted.

Tags used on this page:
- **observed (ok3572-c, 2026-12-15)**: from the board in this session. Board `date -u`, or host UTC for the runs.
- **observed (ok3572-c, 2026-12-15 morning)**: quoted from the 2026-12-15 page.
- **read from source**: the file is named.
- **inferred**
- **not measured**

The board's clock is UTC and its local time zone is UTC+8 (weston.log `Date: 2026-12-16 CST`), so board-local file times read 2026-12-16.

## 1. Weston at boot (lead L-f), observed (ok3572-c, 2026-12-15)

The block of the Weston notes §4 was run unchanged over ssh, read only, at 21:56:07Z. That was before the display guard and before any DRM client of this session ran ([`weston-boot-state.sh`](liftoff-board-ok3572-c-2026-12-15-afbc-comp/weston-boot-state.sh) and its output [`weston-boot-state.txt`](liftoff-board-ok3572-c-2026-12-15-afbc-comp/weston-boot-state.txt); the redactions are listed at the top of the output file). A few extra read-only reads are in [`weston-boot-extra.txt`](liftoff-board-ok3572-c-2026-12-15-afbc-comp/weston-boot-extra.txt). No reboot was made and nothing was started or stopped by these reads.

| Point | Reading (observed (ok3572-c, 2026-12-15) unless tagged) |
| --- | --- |
| Boot | `boot_id` `bcbfdc8b-…`; uptime 9310.59 s at 21:56:07Z, so the boot was at about 19:20:56Z (03:20:56 board local). The 2026-12-15 morning session was at uptime 1588-1749 s around 08:01Z, so this is a later boot: a fourth boot sample (**inferred** from the uptimes; that session recorded no `boot_id`) |
| Init system | `/sbin/init -> ../bin/busybox`, `/etc/inittab` present, pid 1 `init`, `no systemctl`. `/etc/init.d` holds `rcS`, `rcK` and the `S*` scripts (`S00mountall.sh` … `S99matrix-browser`); no `rc*.d` or `runlevels` link for weston (`no weston rc link`). That `rcS` runs every `S??*` script in order is the Buildroot default and is **inferred**: `rcS` was not printed |
| Init unit or script | `/etc/init.d/S49weston`, `-rwxr-xr-x`, dated Jun 3 2026 (the image build). It sources `/etc/profile`, creates `$XDG_RUNTIME_DIR`, and `start` runs `/usr/bin/weston 2>&1 \| tee /var/log/weston.log &`. `stop` is `killall weston`. Only one other init script names weston: `S99matrix-browser` ("Wait for weston ready"). `S99chromium-wayland.sh` exists as well; its content and whether it ran were not read (**not measured**) |
| Enable state | enabled in the SysV sense: an executable `S49` script (the "enabled" meaning is the Weston notes' convention, **inferred**) |
| Process | `weston` pid 689, **ppid 1**, root, `lstart` 03:21:03 board local, `etime` 02:35:02. Its pipe partner `tee /var/log/weston.log` is pid 690 with ppid 1. Children `weston-keyboard` (730) and `weston-desktop-shell` (731). `starttime` 785 ticks; `getconf` is missing on the image, so `CLK_TCK` was not printed. At the usual 100 Hz that is **7.85 s after boot** (**inferred**). It agrees with `lstart` (7 s after the 03:20:56 boot), with `etime` (9302 s at uptime 9310 s) and with weston.log's first line `[03:21:04.565]` |
| Boot log (`dmesg`) | no line names weston (`no weston line in dmesg`). DRM: `[drm] Initialized rockchip 4.0.0 … on minor 0` at 2.613 s; VOP2 `failed to init overlay plane Cluster0-win1` / `Cluster1-win1` and `unsupported AFBC format NV12` at 2.61 s; Mali probed at 3.40 s; **Mali firmware loaded at 10.07 s**, after weston started; `Freeing drm_logo memory` at 11.63 s. The syslog of this boot (`/var/log/messages.0`, 1683 lines, and `/var/log/messages`) has 0 lines with `weston` |
| `/var/log/weston.log` (this boot's weston, before the session restarted it) | weston 14.0.2, `using /dev/dri/card0`, **`DRM: does not support atomic modesetting`**, `Entering mirror mode`. Heads: `HDMI-A-1` connector 230 connected (EDID model `NanoKVM`, a capture device as sink), `DSI-1` connector 257 connected. Output HDMI-A-1 on CRTC 94 at 1920x1080@60 (preferred, current); DSI-1 on CRTC 141 at 1024x600@56.1; both enabled. No error line |
| DRM master | `/sys/kernel/debug/dri/0/clients`: one client, `weston 689 … master y a y`. `dri-open: 689 weston` is the only process holding `/dev/dri/*` (weston has `card0` open twice). This is the first **direct** reading of DRM master on this board; earlier pages had it as an inference (Weston notes fact 10) |
| CRTCs and connectors | `crtc[94]` and `crtc[141]` `enable=1 active=1`; `DSI-1` and `HDMI-A-1` connected and enabled; `Writeback-1` connected and disabled |
| `drm.debug` | `0` (read only) |

**State.** The board was in the 2026-12-14 / 2026-12-15 state (weston running and master, CRTCs active), not the 2026-12-13 state (weston not running, CRTCs active).

**Hypotheses of the Weston notes §3, for this boot only:**
- **H3** (manual or session-dependent start) is **excluded**. The parent is init, the start is about 8 s after boot, and the `tee` pipeline is the `S49weston` start line.
- **H5** (started by something else later) is **excluded** for the same reasons.
- **H4** (`S49weston` not enabled or not run) is **excluded**. The script is executable, and the process tree matches its start line (**inferred**: no init log line names it).
- **H1** (boot race) and **H2** (no output at start) are **not tested**: a boot where weston came up cannot show the failure. One detail for H1 is new. Weston started (about 7.9 s) before the Mali firmware load (10.07 s), and still came up with the GL renderer on this boot. Whether a different order on another boot makes weston fail is **not measured**.
- **H6** is **not tested**.

Three or four samples cannot separate a fixed cause from a race (the Weston notes §5). This boot adds one success sample.

**Also observed** (`dmesg-session.txt`, lines 1160-1171): at uptime 9348-9350 s, VP0 went off and on again on HDMI (`vop disable intf:800`, `Crtc atomic disable vp0`, `Update mode to 1920x1080p60 … vp0`, PLL and TMDS lines). This was after the boot-state read and before this session's display guard, with weston still pid 689. The board had been handed back to the farm for the host build in that window. The cause (an HDMI hotplug of the sink, or another client) is **not measured**.

The weston log of this boot is only in `weston-boot-state.txt`. The guard restart later rewrote `/var/log/weston.log` (Weston notes fact 2).

## 2. Setup (observed (ok3572-c, 2026-12-15) unless tagged)

| Item | 2026-12-15 AFBC session | 2026-12-15 morning (observed (ok3572-c, 2026-12-15 morning)) |
| --- | --- | --- |
| Board, kernel, driver | the same Forlinx OK3572-C, `Linux 6.12.58 aarch64`, `rockchip` 4.0.0 on `/dev/dri/card0`; blend enum `opaque=2 premul=0 coverage=1` (`driver.err`) | the same |
| Repository commit of the binaries | **`e8da06c7c326`**, the tip when the item started. It contains the modeset option, the composition-modifier option and the `comp-split` compare. `build-liftoff-aarch64.sh` built the tip's `driver_real.c` in cross mode without the `-Werror` stop of the 2026-12-15 page §8 | `70a950d76cb6` |
| libliftoff, libdrm, toolchain | pin `c4226a79b7a5`, `libdrm-2.4.123` (`25dec5b9`) compiled in, Ubuntu clang 18.1.3, GNU ld 2.44-3, Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5` (`binaries.sha256.txt`); Rust harness `aarch64-unknown-linux-musl`, release, static | the same pins |
| sha256 | `driver_real` `2bb3894497c7...`, `liftoff-crosscheck` `dd8d25f6a94e...`, read-only `probe` `24b7fe7c77d6...` | `6ebdcc13a368...`, `5013648b56d4...` |
| Frame file | `tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck`, 35 frames, unchanged since `637bab82`. Copies by `scripts/liftoff-frame-variant.sh` in `frames/`: `--comp --comp-modifier 0x0800000000000002 --modeset`, `--comp --comp-modifier 0x0800000000000042 --modeset`, `--comp --modeset` (linear control). `diff` against the committed file shows only the comment line and the directive lines after `origin` (line 27). The linear control copy equals the 2026-12-15 morning `modeset-comp` copy apart from comments | the same file |
| Runner | `scripts/liftoff-board-run.sh`, `BOARD_SSH=<board>` (root, no `BOARD_SUDO`), `--device /dev/dri/card0 --iterations 100`, no `--display-unit`; each run first with `--dry-run` (exit 0, `<run>/dry-run.txt`) | the same |
| `real` header | `scaling=59=up:0x80000/down:0x80000,…,77=none,124=none`; `device-outputs: 94,141`; `device-planes: 59,106,149,167,184,203,77,124`. The Rust header line `compose-target: XR24 linear opaque` is the Rust side's own target; it does not reflect the C driver's AFBC buffer | the same |
| Modeset target | 34 lines per run: `frame N: TEST_ONLY modeset of CRTC 94 to connector 230 mode 1920x1080 (1920x1080)` (frame 29 skipped before) | the same |
| CPU | `schedutil` on all three policies, not pinned; load 0.06 / 0.05 / 0.01 before, 0.23 / 0.09 / 0.02 after | the same governor |
| Uptime | 9461.04 s at 21:58:37Z, 9615.13 s at 22:01:11Z: one boot, the boot of §1 | 1588.66 s |

### 2.1 The AFBC modifier: what the board lists and why this one (observed (ok3572-c, 2026-12-15))

The planes' `IN_FORMATS` were read with the read-only `probe --raw` example of `crates/composition-drm` while weston held master. It was copied to its own `mktemp -d` directory on the board, which was removed afterwards ([`probe-raw.txt`](liftoff-board-ok3572-c-2026-12-15-afbc-comp/probe-raw.txt)). `python3 -I scripts/afbc-modifier-pick.py probe-raw.txt` gave [`afbc-modifier-pick.txt`](liftoff-board-ok3572-c-2026-12-15-afbc-comp/afbc-modifier-pick.txt).

| Plane | Type, CRTCs | XR24 modifiers in `IN_FORMATS` |
| --- | --- | --- |
| 59 (Esmart0) | primary, CRTC 94 | `0x0` only (30 formats, every one linear). `afbc-modifier-pick`: `NONE … no AFBC modifier listed (linear only)` |
| 149, 167 (Cluster0, Cluster1) | overlay, CRTCs 94 and 141 | `0x0`; the 16 Arm AFBC 32x8 variants `0x0800000000000002 + 0x10*k` (k = 0..15); `0x0b00000000000002`, `0x0b00000000000003`, `0x0b10000000000001`. No 16x16. `afbc-modifier-pick`: `PICK … modifier=0x800000000000042 (AFBC 32x8+SPARSE)` |
| 184, 77 (and 106, 203, 124 on CRTC 141) | overlay / cursor / primary | linear only |

This is the list the prediction (B2, B3) quotes from 2026-12-14, unchanged.

**Choice.** The primary lists no AFBC modifier, so the modifier comes from the Cluster list. The run used **`0x0800000000000002`** (AFBC 32x8, no SPARSE, no YTR, no SPLIT, no CBR) for three reasons:
1. It is the plainest AFBC modifier both Clusters list.
2. It is the no-SPARSE counterpart of the plan's NanoPC-T6 rerun.
3. The prediction gives it the same table as the SPARSE value (§4 there).

`driver_real` accepts it: Arm AFBC, block code 2, no TILED bit (the prediction D1, read from source). As a second, cheap check, the `afbc-modifier-pick` choice **`0x0800000000000042`** (32x8 + SPARSE) was run once in the same guard window. 16x16 values are listed on no plane, so none was run.

## 3. Session, display guard and verdict lines (observed (ok3572-c, 2026-12-15))

The session times are in `session-log.txt` (host UTC) and `display-*.txt` (board `date -u`):
- conditions before: 21:58:37Z
- weston stopped: 21:58:44Z
- `afbc-comp-1`: 21:58:56Z to 22:00:02Z
- `afbc-comp-2`: 22:00:02Z to 22:00:19Z
- `afbc-comp-sparse`: 22:00:20Z to 22:00:38Z
- `modeset-comp-linear`: 22:00:40Z to 22:01:03Z
- weston restored: 22:01:03Z
- conditions after: 22:01:11Z

`afbc-comp-1` took 66 s of wall time against 17-23 s for the others, although its frame times equal `afbc-comp-2`'s. The cause (copy, or the first `--iterations 100` pass) is **not measured**.

**As found** (`conditions-before.txt`): weston pid 689 with its two children, CRTCs 94 and 141 `enable=1 active=1`, the connectors as in §1, `/tmp` `.rkaiq_3A dbus fontconfig lighttpd resolv.conf`, 0 `liftoff-board.*` and 0 guard directories, `lsmod` 6 lines, dmesg 1171 lines, `/` 12G free.

**Display guard** (`display-stop.txt`, `display-restore.txt`, verbatim):

```
detect:
init.d/S49weston
detect exit 0
21:58:44Z
DISPLAY-GUARD stopped init.d/S49weston
stop exit 0
state file bytes: 17
weston: not running
```

```
22:01:03Z
DISPLAY-GUARD restored init.d/S49weston active
restore exit 0
pidof weston: 2803
guard directory removed
```

The guard stop switched both CRTCs off (`drm-state-while-stopped.txt`: `enable=0 active=0`, connectors `disabled`; 3 kernel lines: `Crtc atomic disable vp1`, `vop disable intf:800`, `Crtc atomic disable vp0`). They were still off after the four runs (`drm-state-after-runs.txt`), so the `TEST_ONLY` modesets changed no state. Weston's restart turned them on again (13 kernel lines).

**Runner verdicts.** These are the last lines of each `<run>/script-stdout.txt`. Every `script-exit.txt` is 0, and every `script-stderr.txt` and `crosscheck.err` is empty.

| Run | Frame copy | `classes:` line | Verdict lines |
| --- | --- | --- | --- |
| afbc-comp-1 | `0x0800000000000002` + modeset | `advise-more-planes=4 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=29` | `restore: ok` / `run: ok` |
| afbc-comp-2 | the same | `advise-more-planes=4 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=29` | `restore: ok` / `run: ok` |
| afbc-comp-sparse | `0x0800000000000042` + modeset | `advise-more-planes=4 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=29` | `restore: ok` / `run: ok` |
| modeset-comp-linear (control) | linear comp + modeset | `advise-more-planes=1 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=32` | `restore: ok` / `run: ok` |

`afbc-comp-1/script-stdout.txt`, verbatim:

```
SESSION start=2026-12-15 21:59Z (host UTC) kernel=6.12.58 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card0-DSI-1 1024x600;mode card0-HDMI-A-1 1920x1080;mode card0-Writeback-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver rockchip, result in result.txt
classes: advise-more-planes=4 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=29
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

**After** (`conditions-after.txt`): weston, `weston-keyboard` and `weston-desktop-shell` running again (pids 2803, 2813, 2814); CRTCs 94 and 141 `enable=1 active=1`; `/dev/dri`, `/tmp`, `lsmod` and free space as before. `diff` against the "before" file shows only the date, uptime, load, two cpufreq values, weston's pids, the framebuffer id of planes 59 and 106 (258 → 713, weston's new buffers) and the dmesg count (1171 → 1277). No process or directory of this session is left on the board, and nothing was installed. No module was loaded, and no DRM, udev, seat or boot configuration was changed.

## 4. AFBC comp + modeset results (observed (ok3572-c, 2026-12-15))

### 4.1 Per frame: `comp=`, `placed=`, ADDFB2, EINVAL

- **ADDFB2 acceptance.** `driver.err` of each AFBC run starts with `composition-modifier: 0x0800000000000002` (or `…42`), followed by the driver line, the blend line and the 34 modeset lines: 37 lines in all, with **no `composition-fb:` line**. `liftoff.out` has **no `skipped:addfb-*` and no `skipped:comp-layout`**. The only skip is frame 29, `skipped:unsupported-format`. `driver_real` prints `skipped:addfb-<ERRNO>` and a `composition-fb:` line when `drmModeAddFB2WithModifiers` fails (read from source, `tools/liftoff-crosscheck/c/real/driver_real.c` lines 729, 740, 788). So ADDFB2 accepted the 1920x1080 XR24 AFBC 32x8 buffer, with and without SPARSE, on all 34 frames that make one.
- **EINVAL.** None: no `reject:EINVAL` (or any `reject`) in any run, and no `skipped:addfb-EINVAL`.
- **`comp=`.** `comp=-` on **35 of 35** frames in all three AFBC runs. libliftoff never placed the AFBC composition layer. In the linear control, `comp=59` appears on 15, 16, 24 and 34, as in the morning run.
- **`placed=`.** The table below lists only the frames that differ from the modeset run without composition. The other 31 frames are identical to `modeset-1` of the morning page in verdict, placed count, every layer-to-plane assignment and composed set (field check over `liftoff.out` on 2026-12-15, timings left out: `checks/field-checks.txt`).

| # | Frame | AFBC runs (all three, identical) | linear control (`modeset-comp-linear`) | `advise` (all runs) | class, AFBC | class, linear |
| --- | --- | --- | --- | --- | --- | --- |
| 15 | `combo-6-layers` | `accept placed=0/6`, all `-`, `composed=0,1,2,3,4,5`, `comp=-` | `accept 4/6 0:-,1:-,2:149,3:167,4:184,5:77 composed=0,1 comp=59` | 4/6, target 59 | `advise-more-planes` | `same-split` |
| 16 | `combo-7-layers` | `accept placed=0/7`, all composed, `comp=-` | `accept 4/7 … comp=59` | 4/7, target 59 | `advise-more-planes` | `same-split` |
| 24 | `combo-rotate-90` | `accept placed=0/2`, `composed=0,1`, `comp=-` | `accept 0/2 composed=0,1 comp=59` | 1/2, target **149** | `advise-more-planes` | `advise-more-planes` |
| 25 | `combo-off-screen` | `accept 2/2 0:59,1:77 comp=-` | the same | 1/1 | `liftoff-more-planes` | `liftoff-more-planes` |
| 29 | `combo-unsupported-format-HWLX` | `skipped:unsupported-format` | the same | — | `not-compared(liftoff-skipped)` | the same |
| 34 | `combo-8-layers-beyond-planes` | `accept placed=0/8`, all composed, `comp=-` | `accept 4/8 … comp=59` | 4/8, target 59 | `advise-more-planes` | `same-split` |

What the `accept` on 15, 16, 24 and 34 means:
- libliftoff's allocation put no layer on a plane, and the driver's final `TEST_ONLY | ALLOW_MODESET` request was accepted. According to the prediction's §3 step 4 (read from source), that request is the modeset of CRTC 94 with all five registered planes disabled.
- So the kernel accepted a `TEST_ONLY` modeset of an enabled CRTC with no plane. That answers the prediction's open point U3 (observed (ok3572-c, 2026-12-15) for the verdict; what the request held is read from source, since the request itself was not logged).

The three AFBC runs (`0x…02` twice, `0x…42` once) are field for field identical in `liftoff.out`. The linear control equals the morning `modeset-comp` field for field.

### 4.2 Rust planners

On 2026-12-15, leaving out the timing fields, `*_stable` and the joined libliftoff and class fields, every `advise` and engine field of all 35 frames in all four runs equals the morning `modeset-1` (`checks/field-checks.txt`). `*_stable=1` holds on 68 of 68 Rust timing lines in each run.

### 4.3 `scripts/liftoff-real-compare.py`, with the composition-target plane (observed (ok3572-c, 2026-12-15))

The tool at `e8da06c7c326` reports a `comp libliftoff/advise` pair per frame, reading libliftoff's `comp=` from the `liftoff.out` beside each `result.txt`. Its outputs are in `compare/`. Every call exited 0.

| Old -> new | `same` | `changed` | `comp-split` | other kinds |
| --- | --- | --- | --- | --- |
| morning `modeset-comp` (linear) -> afbc-comp-1 | 31 | 4 (15, 16, 24, 34) | 0 | 0 |
| this session's `modeset-comp-linear` -> afbc-comp-1 | 31 | 4 (15, 16, 24, 34) | 0 | 0 |
| afbc-comp-1 -> afbc-comp-2; afbc-comp-1 -> afbc-comp-sparse; afbc-comp-1 -> itself | 31 | 0 | 4 (15, 16, 24, 34) | 0 |
| morning `modeset-comp` -> `modeset-comp-linear` | 34 | 0 | 1 (24) | 0 |
| morning `modeset-1` -> afbc-comp-1 | 0 | 35 | 0 | 0 |

How to read it:
- **`changed` against the linear runs.** On 15, 16 and 34 the placed count, the composed set and the class change, and the pair goes from `59/59` to `-/59`. On 24 only the pair changes (`59/149` → `-/149`): the tool's plane comparison is what catches it.
- **`comp-split` in the AFBC runs.** On 15, 16 and 34 libliftoff has no composition plane while `advise` puts its target on 59 (`-/59`). On 24 it is `-/149`. So on RK3572 the L-d signature is "libliftoff has no plane for the AFBC target at all". On RK3588 it was libliftoff on Cluster 33 against `advise` on Esmart 57. In the linear runs, frame 24 is `comp-split` `59/149`: libliftoff on primary 59, `advise` on Cluster 149.
- **The last row is a tool artifact, not a data change.** The morning `modeset-1` has no composition layer, so its `liftoff.out` has no `comp=` field. The tool shows that side as `n/a`, and `n/a` against `-` counts as `changed` on every frame. The field check of §4.1 gives the real figure: 31 equal, 4 changed (15, 16, 24, 34).

*Note, 2026-12-16 (re-run, not a change of the record above):* `scripts/liftoff-real-compare.py` has since gained the `comp-unknown` change value. Run again on the committed directories (`docs/liftoff-board-ok3572-c-2026-12-15/modeset-1` against `afbc-comp-1`), the same comparison prints `changed` 4 (15, 16, 24, 34), `comp-unknown` 31, `same` 0, `comp-split` 0: the `n/a`-against-`-` frames are no longer counted as `changed`, and the figures now match the field check. The files under `compare/` are what was printed on 2026-12-15 and are left as they were.

### 4.4 Kernel log (observed (ok3572-c, 2026-12-15), `dmesg-session.txt`)

| Run | Lines | Content |
| --- | --- | --- |
| afbc-comp-1, afbc-comp-2, afbc-comp-sparse | **16 each** | 13 `Invalid source: WxH. max input: 256x256 at Cursor0` (960x540 6, 480x270 4, 1920x1080 3) and 3 `… is invisible(src: pos[0, 0] rect[240 x 135] dst: pos[1936, 0] …` (Esmart0-win0 once, Cursor0 twice): exactly the plain modeset run's lines of the morning page |
| modeset-comp-linear | 42 | 27 cursor (12 / 8 / 7) and 15 `invisible` (Cursor0 6, Msmart0-win0 3, Cluster1-win0 3, Cluster0-win0 2, Esmart0-win0 1): the morning `modeset-comp` counts |

No line names AFBC, a Cluster order or a framebuffer of the composition buffer, and no `EINVAL` line was printed. The AFBC runs make exactly the kernel trials of the run without composition: every partial leaf that would add trials needs the composition layer on 59, and 59 is passed over before any test (**inferred**; it matches the prediction's L2).

### 4.5 Timings (observed (ok3572-c, 2026-12-15))

`schedutil`, not pinned; no compositor during the runs; one boot. libliftoff times are the C driver's single sample per frame (`apply_ns`, `test_ns`). No figure is compared with another board, and no speed advantage is claimed.

| Figure, 2026-12-15 | afbc-comp-1 / -2 / -sparse | modeset-comp-linear | morning `modeset-comp` |
| --- | --- | --- | --- |
| libliftoff `apply`, median over 34 frames | 0.293 / 0.288 / 0.284 ms | 0.550 ms | 0.550 ms |
| `apply`, frame 14 (5 layers) | 4.077 / 4.062 / 4.081 ms | 1.374 ms | 1.423 ms |
| `apply`, frames 15 / 16 / 34 | 51.3 / 115.1 / 4.40 ms (afbc-comp-1); within 1.4 % in the other two | 12.65 / 35.03 / 1.44 ms | 12.66 / 35.22 / 1.52 ms |
| `apply`, frame 24 | 0.135 / 0.138 / 0.134 ms | 0.223 ms | 0.176 ms |
| final `test`, median / maximum | 34.9 / 184.6 µs; 34.8 / 47.5 µs; 34.6 / 47.8 µs | 33.8 / 45.8 µs | 33.7 / 46.2 µs |
| Rust `advise` medians, range over frames | 26.5-127.3 µs | 26.6-127.5 µs | 26.6-128.2 µs |
| Rust `Engine::plan+validate` medians, range | 4.0-72.7 µs | 4.1-87.5 µs | 4.1-88.5 µs |

The full searches on 15 and 16 (no valid leaf, so nothing is cut; the prediction's L4) are 4 times and 3 times longer than with a linear composition buffer. They still end far inside the driver's 60 s timeout. Frame 14's `apply` rose from about 1.4 ms to 4.1 ms. With a linear buffer, frame 14 stayed level (the morning page §7 item 2), so the AFBC buffer's extra branches on 14 are cut later (**inferred**; not read). The 184.6 µs `test` maximum is a single sample on frame 1 of `afbc-comp-1`.

## 5. Which prediction rows held (2026-12-15)

Checked against [`liftoff-board-expect-rk3572-afbc-comp-source.md`](liftoff-board-expect-rk3572-afbc-comp-source.md). "Held" means the observed value equals the predicted one.

| Prediction row | Predicted (inferred) | Observed (ok3572-c, 2026-12-15) | Result |
| --- | --- | --- | --- |
| §1 / §3 step 2: the AFBC buffer has no plane | `comp=-` everywhere, no `comp=59` | `comp=-` on 35/35, three runs | held |
| B2, B3: `IN_FORMATS` | 59 linear only; Clusters 16 × 32x8, 3 × `0x0b…`, linear; no 16x16 | exactly that | held |
| §3 step 1, §4: 32x8 buffer passes ADDFB2 | accepted, no `comp-layout` | no `addfb-*`, no `comp-layout`, no `composition-fb:` line; `0x…02` and `0x…42` | held |
| §3 case A: 31 frames as `modeset-1` | the same planes, `comp=-` | 31 of 31 equal in every non-timing field | held |
| §3 case B: 15, 16, 34 | `accept placed=0/n`, all composed, `comp=-` | exactly that | held |
| §3 case C: 24 | `accept 0/2`, `composed=0,1`, `comp=-` | exactly that | held |
| §3 frame 29 | `skipped:unsupported-format` | the same | held |
| §3 step 4, U3: empty-plane final modeset | `accept` (stand-in source K7, inferred) | `accept` on 15, 16, 24, 34 | held; U3 now observed |
| §5 per-frame table, 35 rows | as listed | 35 of 35 equal | held |
| §5.1 / §9 item 5 class counts | `advise-more-planes=4 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=29` | the same line, three times | held |
| §5.1 compare, linear modeset-comp -> AFBC, with `compare-comp-plane` landed | `same` 31, `changed` 4 (15, 16, 24, 34) | `same` 31, `changed` 4 | held |
| §5.1 compare, `modeset-1` -> AFBC | `same` 31, `changed` 4 | tool: `same` 0, `changed` 35 (the `n/a` artifact of §4.3); field check: 31 / 4 (15, 16, 24, 34) | held by the field check; the tool row differs for a reason outside the prediction |
| §4 modifier table: the SPARSE value gives the same table | the same §5 table | identical `liftoff.out` | held |
| §4 16x16 refusal | `skipped:addfb-EINVAL` | not run: no plane lists 16x16 | untested |
| §5.2 no AFBC-related kernel line | none | none | held |
| §5.2 cursor and `invisible` lines | at least 13 + 3; count not predicted | exactly 13 + 3 per run | held (minimum); the exact count was not predicted |
| §6 five-plane limit not reached | no AFBC buffer in any request | no `EINVAL`, no AFBC line | held (**inferred** from the absence; the requests were not logged) |
| §9 items 1-6 (checklist) | as listed | all six as listed | held |

Not foreseen by the prediction:
1. The size of the `apply` rise on frame 14 (4.1 ms against 1.4 ms; timings were outside the prediction's scope).
2. The compare tool's `n/a`-against-`-` artifact against runs without a composition layer.
3. `advise`'s composition target on frame 24 is Cluster 149, not 59. That makes frame 24 a `comp-split` in the linear runs too (`59/149`).

## 6. Leads touched (2026-12-15)

The leads status page is not edited here; this is what the run gives to it.

| Lead | This run | Tag |
| --- | --- | --- |
| **L-d** (AFBC composition buffer), RK3572 | The 32x8 AFBC buffer passes ADDFB2. It has no plane here, because the only primary (59) lists linear only and libliftoff puts a composition layer on primaries only. On frames with more layers than planes, libliftoff composes everything (`placed=0/n`, `comp=-`). No five-plane `EINVAL` like RK3588's can occur. The `comp-split` signature is `-/59` (and `-/149` on frame 24) | observed (ok3572-c, 2026-12-15); the libliftoff rule is read from source in the prediction |
| **L-c** (cursor refusals) | the 13 `Invalid source … at Cursor0` lines recur unchanged in each AFBC run, 27 in the linear comp run | observed (ok3572-c, 2026-12-15) |
| **L-f** (Weston at boot) | fourth boot sample: started by `S49weston` (ppid 1, about 8 s after boot), DRM master read directly, CRTCs active. H3, H4 and H5 are excluded for this boot; H1, H2 and H6 are not tested | observed (ok3572-c, 2026-12-15); start offset inferred (`CLK_TCK` not printed) |
| L-a, L-b, L-e | the linear control repeats the morning answers field for field (L-a `comp=59` on 15, 16, 24, 34; L-b frames 25 and 26 `2/2 0:59,1:77`; L-e 34 frames answered under modeset) | observed (ok3572-c, 2026-12-15) |

## 7. Method (2026-12-15)

The ssh destination is written `<board>`. It was read from the lease's environment variable into `BOARD_SSH` and written nowhere. Board work directories were `mktemp -d` under `/tmp` and removed. Between the Weston read and the session, the board was handed back to the farm during the host build and leased again. The same `boot_id` and weston pid 689 were confirmed before the session (`weston-boot-extra.txt`).

```
# host
ssh <board> -- sh -s < weston-boot-state.sh > weston-boot-state.txt          # the Weston notes §4 block, read only, first
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh --build-dir <tmp>/build   # cross mode -> BIN/driver_real
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml    # -> BIN/liftoff-crosscheck
scripts/cross-aarch64.sh --locked -p composition-drm --example probe            # read-only IN_FORMATS listing
W=$(ssh <board> -- mktemp -d /tmp/lp.XXXXXX); copy probe; ssh <board> -- "$W/probe --raw /dev/dri/card0" > probe-raw.txt; ssh <board> -- "rm -rf $W"
python3 -I scripts/afbc-modifier-pick.py probe-raw.txt > afbc-modifier-pick.txt
F=tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck
scripts/liftoff-frame-variant.sh --comp --comp-modifier 0x0800000000000002 --modeset $F frames/ok3572-c-rk3572-afbc-comp-modeset.xcheck
scripts/liftoff-frame-variant.sh --comp --comp-modifier 0x0800000000000042 --modeset $F frames/ok3572-c-rk3572-afbc-comp-sparse-modeset.xcheck
scripts/liftoff-frame-variant.sh --comp --modeset $F frames/ok3572-c-rk3572-modeset-comp.xcheck
ssh <board> -- sh -s < conditions.sh > conditions-before.txt                   # read only
W=$(ssh <board> -- mktemp -d /tmp/lg.XXXXXX); copy scripts/display-guard.sh to $W
ssh <board> -- "sh $W/display-guard.sh detect"; ssh <board> -- "sh $W/display-guard.sh stop $W/state"   # restore armed on every exit path
# for each of afbc-comp-1, afbc-comp-2 (0x…02), afbc-comp-sparse (0x…42), modeset-comp-linear:
bash scripts/liftoff-board-run.sh --dry-run --bin-dir BIN --frames <copy> --device /dev/dri/card0 --out <run> --iterations 100
BOARD_SSH=<board> bash scripts/liftoff-board-run.sh --bin-dir BIN --frames <copy> --device /dev/dri/card0 --out <run> --iterations 100
ssh <board> -- "sh $W/display-guard.sh restore $W/state"; ssh <board> -- "rm -rf $W"
ssh <board> -- sh -s < conditions.sh > conditions-after.txt                    # read only
ssh <board> -- 'dmesg | sed -n 1160,1300p'                                      # dmesg-session.txt
python3 -I scripts/liftoff-real-compare.py --old-label … --new-label … OLD/result.txt NEW/result.txt > compare/<pair>.md
```

Raw files are in [`liftoff-board-ok3572-c-2026-12-15-afbc-comp/`](liftoff-board-ok3572-c-2026-12-15-afbc-comp/):
- `weston-boot-state.sh`, `weston-boot-state.txt`, `weston-boot-extra.txt`: §1.
- `probe-raw.txt`, `afbc-modifier-pick.txt`: §2.1.
- `frames/`: the three variant copies.
- `afbc-comp-1/`, `afbc-comp-2/`, `afbc-comp-sparse/`, `modeset-comp-linear/`. Each holds the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err`, `header.txt`, `summary.txt`), `script-stdout.txt`, `script-stderr.txt`, `script-exit.txt` and `dry-run.txt` (host output path made repository-relative).
- `conditions.sh` (the morning script, comment updated), `conditions-before.txt`, `conditions-after.txt`, `drm-state-while-stopped.txt`, `drm-state-after-runs.txt`, `display-stop.txt`, `display-restore.txt`, `dmesg-session.txt`, `session-log.txt`.
- `compare/`: the `liftoff-real-compare.py` outputs of §4.3.
- `checks/field-checks.txt`: the field, Rust and timing checks of §4, made by the scripts in `checks/scripts/`.
- `binaries.sha256.txt`.

The files not fetched by the runner were checked for board data. The redactions in `weston-boot-state.txt` are listed at its top: one network init script name, the syslog tail of ssh logins, and the full-fd `lsof` listing cut to its `/dev/dri` lines. The runner's scrub rewrote the board label in the `origin` line of each `result.txt` (`fixtures/rk3572-<board>-2026-12-13.probe.txt`, meaning `fixtures/rk3572-ok3572-c-2026-12-13.probe.txt`), as on the earlier pages. No script, tool, committed frame file or earlier page was changed.

## 8. Limits of this run (2026-12-15)

- One session on one boot of one board. The CRTCs were off during all runs (weston stopped); the "CRTCs active, no master" state did not occur.
- All answers are `TEST_ONLY`. The AFBC buffer is zero-filled and was never scanned out. A `TEST_ONLY` accept says the kernel's checks pass, not that a mode would light the sink.
- ADDFB2 acceptance is read from the absence of the driver's failure lines (§4.1); the driver prints nothing on success.
- The kernel requests themselves were not logged (no `drm.debug`, no `--verbose`). What the empty-plane request held is read from source.
- AFBC on a Cluster frame layer (the prediction's U5) is not covered: no frame file has 32x8 frame buffers.
- Weston at boot: one sample; `CLK_TCK` was not printed; `rcS`, `/etc/profile.d/weston.sh` and `weston.ini` were not read. Why weston reports `does not support atomic modesetting` on an atomic-capable driver is **not measured** (an environment or config setting is suspected, **inferred**).
- Portability evidence only, outside M1-M3; no hardware milestone is claimed.
