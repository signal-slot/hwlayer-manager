# libliftoff cross-check with `liftoff-modeset on`: Forlinx OK3572-C (RK3572 / VOP2), 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page is the board session of [`liftoff-board-ok3572-c-modeset-runbook.md`](liftoff-board-ok3572-c-modeset-runbook.md) (lead L-e). It reruns the libliftoff leg of [`liftoff-board-ok3572-c-2026-12-14.md`](liftoff-board-ok3572-c-2026-12-14.md) ("OK3572-C-b", not edited here) on the same Forlinx OK3572-C, kernel and frame file, now with the frame-file directive `liftoff-modeset on`: on a frame whose CRTC is off, `driver_real` adds the connector `CRTC_ID`, a `MODE_ID` blob and `ACTIVE=1` to libliftoff's request and passes `DRM_MODE_ATOMIC_ALLOW_MODESET`, still `TEST_ONLY` (`tools/liftoff-crosscheck/c/real/PROTOCOL-real.md` "Modeset opt-in"). Results are triaged against the read-from-source prediction [`liftoff-board-expect-rk3572-modeset-source.md`](liftoff-board-expect-rk3572-modeset-source.md) ("the prediction", not edited here).

**Headline (observed (ok3572-c, 2026-12-15)).** Six runner runs in one boot, all `TEST_ONLY`, `--iterations 100`, all inside one weston stop/restore window; every run printed `restore: ok` and `run: ok`. With `liftoff-modeset on`, libliftoff now answers **34 of 35 frames (34 `accept`, 0 `reject`)** instead of `skipped:crtc-inactive`; frame 29 stays `skipped:unsupported-format`. The three modeset runs give **30 `same-split`, 4 `liftoff-more-planes` (frames 15, 16, 25, 34), 1 `not-compared`**, identical to each other and frame for frame identical to the 2026-12-13 libliftoff answers (CRTC active then). The modeset+comp run gives **32 `same-split`, 1 `liftoff-more-planes` (frame 25), 1 `advise-more-planes` (frame 24), 1 `not-compared`**: libliftoff placed its composition layer on primary 59 (`comp=59`) on frames 15, 16, 24 and 34, the first libliftoff composition-layer placement on this board (L-a). **Every per-frame row and every count of the prediction held** (§6); the few things it did not foresee are in §7. Without the directive (plain, comp) the answers are those of OK3572-C-b: 34 `skipped:crtc-inactive`.

The result describes one device, one kernel and one boot. **It is portability evidence only, outside milestones M1-M3. No M1, M2 or M3 claim is made, and no hardware milestone is claimed.** Only `TEST_ONLY` commits were sent by the two programs; nothing was committed to the display by this session. Weston's own stop and restart switched the CRTCs off and on again (§3).

Tags used on this page: **observed (ok3572-c, 2026-12-15)** (from the board; board `date -u` or runner host UTC), **observed (ok3572-c, 2026-12-14)** and **observed (ok3572-c, 2026-12-13)** (quoted from the earlier pages), **read from source** (file named), **inferred**, **not measured**.

## 0. Gate (2026-12-15)

Runbook step 0: `grep -rn 'liftoff-modeset' tools/liftoff-crosscheck/c/real tools/liftoff-crosscheck/src tools/liftoff-crosscheck/README.md` on the tip (`8b18d5522a2d`) hits `c/real/driver_real.c`, `c/real/PROTOCOL-real.md`, `src/xcheck.rs` (and `src/xcheck/tests.rs`, `c/real/selftest.sh`) and `README.md`. **Gate passed**; the option is commit `7f634122` (lead L-e). `scripts/liftoff-frame-variant.sh --modeset` is on the tip too.

## 1. Versions and setup (observed (ok3572-c, 2026-12-15) unless tagged)

| Item | 2026-12-15 | OK3572-C-b (observed (ok3572-c, 2026-12-14)) |
| --- | --- | --- |
| Board | Forlinx OK3572-C (FET3572-C SoM, Rockchip RK3572), factory Buildroot image, the same unit | the same |
| Kernel | `Linux 6.12.58 aarch64` (`conditions-before.txt`, every `result.txt`) | the same |
| DRM driver | `rockchip` 4.0.0 on `/dev/dri/card0`, the only card; blend enum `opaque=2 premul=0 coverage=1` (`driver.err`) | the same |
| libliftoff | pin `c4226a7` (commit `c4226a79b7a5`); libdrm `libdrm-2.4.123` (commit `25dec5b9`), compiled into the static driver | the same |
| Driver build | `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, cross mode, static aarch64: Ubuntu clang 18.1.3, bootstrapped GNU ld (`binutils-aarch64-linux-gnu 2.44-3`), Debian arm64 sysroot `libc6-dev 2.41-12+deb13u5`, `linux-libc-dev 6.12.117-1` (`binaries.sha256.txt`) | the same toolchain |
| Harness build | `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml`, rustc 1.100.1 (`20ddd0171` 2026-11-25), `aarch64-unknown-linux-musl`, release, static | the same |
| Repository commit of both binaries | **`70a950d76cb6`**, the parent of the tip `8b18d5522a2d`. It contains the modeset option (`7f634122`); `tools/liftoff-crosscheck/` at `70a950d7` is identical to `7f634122` (`git diff --stat` empty). Why not the tip: the tip's `driver_real.c` does not build in cross mode, see §8 | `244c36078083` |
| sha256 | `driver_real` `6ebdcc13a368...`, `liftoff-crosscheck` `5013648b56d4...` (full values in `binaries.sha256.txt`); both binaries contain the string `liftoff-modeset` | `e39b4cce8554...`, `135ba144e69f...` |
| Frame files | plain: `tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck`, 35 frames, unchanged (`origin observed 2026-12-13 ...`); copies by `scripts/liftoff-frame-variant.sh`: `modeset/ok3572-c-rk3572-modeset.xcheck` (`--modeset`), `modeset-comp/ok3572-c-rk3572-modeset-comp.xcheck` (`--comp --modeset`), `comp/ok3572-c-rk3572-comp.xcheck` (`--comp`). `diff` against the committed file: only the added comment line and directive line(s) after `origin` (line 27). The new comp copy equals the 2026-12-14 comp copy apart from comment lines | plain and comp |
| Runner options | `BOARD_SSH=<board>` (root login, no `BOARD_SUDO`), `--device /dev/dri/card0`, `--iterations 100`, no `--display-unit` (no systemd; weston stopped and restored with `scripts/display-guard.sh`, §3). Each run was first made with `--dry-run` (`<run>/dry-run.txt`, exit 0) | the same |
| `real` header | `options: profile=Generic scaling=59=up:0x80000/down:0x80000,106=up:0x80000/down:0x80000,149=up:0x80000/down:0x40000,167=up:0x80000/down:0x40000,184=up:0x80000/down:0x80000,203=up:0x80000/down:0x80000,77=none,124=none`; `device-outputs: 94,141`; `device-planes: 59,106,149,167,184,203,77,124` (all six runs) | the same |
| Modeset target | `driver.err` of each modeset run, 34 lines `frame N: TEST_ONLY modeset of CRTC 94 to connector 230 mode 1920x1080 (1920x1080)` (frame 29 is skipped before the CRTC check). Connector 230 is HDMI-A-1 (the 2026-12-13 page) | n/a |
| CPU and governor | 8 CPUs in three cpufreq policies (cpu0-3, cpu4-5, cpu6-7), `schedutil` on all, not pinned and not changed; load average 0.03 / 0.04 / 0.01 before, 0.25 / 0.11 / 0.03 after | the same governor |
| Uptime | 1588.66 s at the start, 1663.37 s after; **one boot for all six runs** (no reboot; a later read-only check read 1749.72 s). OK3572-C-b was at 10758 s, so the board was booted again since (**inferred** from the uptime) | 10758 s |

Session times (observed (ok3572-c, 2026-12-15); board `date -u` for conditions and guard, host UTC for the runs, `session-log.txt`): conditions before 08:01:46Z; weston stopped 08:01:47Z; runs plain 08:01:53Z, modeset-1 08:02:02Z, modeset-2 08:02:13Z, modeset-3 08:02:24Z, modeset-comp 08:02:34Z, comp 08:02:43Z, last run ended 08:02:51Z; weston restored 08:02:52Z; conditions after 08:03:00Z.

## 2. Board state (2026-12-15)

| Point | Evidence | Tag |
| --- | --- | --- |
| Weston (`weston`, `weston-keyboard`, `weston-desktop-shell`) running at the start, as on 2026-12-14 (state S-B of the prediction); CRTCs 94 and 141 `enable=1 active=1`; `DSI-1` 1024x600 and `HDMI-A-1` 1920x1080 connected and enabled, `Writeback-1` connected and disabled | `conditions-before.txt` (debugfs state was readable) | observed (ok3572-c, 2026-12-15) |
| Stopping weston switched both CRTCs off: debugfs `crtc[94]` and `crtc[141]` `enable=0 active=0`, all connectors `disabled`; dmesg `Crtc atomic disable vp1`, `vop disable intf:800`, `Crtc atomic disable vp0` (plus one `mali ... GPU frequency cannot change while GPU is off` line, not seen on 2026-12-14) | `drm-state-while-stopped.txt`, `dmesg-session.txt` | observed (ok3572-c, 2026-12-15) |
| After the six runs, weston still stopped: CRTCs 94 and 141 still `enable=0 active=0`, connectors `disabled`: the `TEST_ONLY` modesets changed no state | `drm-state-after-runs.txt` | observed (ok3572-c, 2026-12-15) |
| Plane `normalized-zpos` in debugfs at the start (weston running): 59:0, 149:2, 167:4, 77:6, 184:8, 106:0, 124:7, 203:9. This is the kernel's normalized value, not the `zpos` property libliftoff reads; the property was **not measured** | `conditions-before.txt` | observed (ok3572-c, 2026-12-15) |

So the plain and comp runs met the same off CRTC as OK3572-C-b, and the modeset runs are the runs the option exists for.

## 3. Session, display guard and verdict lines (2026-12-15)

**As found** (08:01:46Z, `conditions-before.txt`, read only): weston running (one `weston`, `weston-keyboard`, `weston-desktop-shell`); `/dev/dri`: `by-path card0 renderD128`; connectors as in §2; dmesg 1159 lines; `/tmp` entries `.rkaiq_3A dbus fontconfig lighttpd resolv.conf`; no `liftoff-board.*` or guard directory; `lsmod` 6 lines; `/` 12G free.

**Display guard** (`display-stop.txt`, `display-restore.txt`): `scripts/display-guard.sh` copied to its own `mktemp -d /tmp/lg.XXXXXX` on the board. Verbatim:

```
detect:
init.d/S49weston
detect exit 0
08:01:47Z
DISPLAY-GUARD stopped init.d/S49weston
stop exit 0
state file bytes: 17
weston: not running
```

After the last run (the restore was armed on every exit path of the host session script):

```
08:02:52Z
DISPLAY-GUARD restored init.d/S49weston active
restore exit 0
pidof weston: 1999
guard directory removed
```

**Runner verdicts**, last two lines of each `<run>/script-stdout.txt` (exit status 0 in every `script-exit.txt`; `script-stderr.txt` and `crosscheck.err` empty in all six):

| Run | Frame file | `classes:` line | Verdict lines |
| --- | --- | --- | --- |
| plain | committed file | `not-compared(liftoff-skipped)=35` | `restore: ok` / `run: ok` |
| modeset-1 | modeset copy | `liftoff-more-planes=4 not-compared(liftoff-skipped)=1 same-split=30` | `restore: ok` / `run: ok` |
| modeset-2 | modeset copy | `liftoff-more-planes=4 not-compared(liftoff-skipped)=1 same-split=30` | `restore: ok` / `run: ok` |
| modeset-3 | modeset copy | `liftoff-more-planes=4 not-compared(liftoff-skipped)=1 same-split=30` | `restore: ok` / `run: ok` |
| modeset-comp | modeset+comp copy | `advise-more-planes=1 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=32` | `restore: ok` / `run: ok` |
| comp (optional) | comp copy | `not-compared(liftoff-skipped)=35` | `restore: ok` / `run: ok` |

Run modeset-1, verbatim (`modeset-1/script-stdout.txt`):

```
SESSION start=2026-12-15 08:02Z (host UTC) kernel=6.12.58 device=/dev/dri/card0 iterations=100
DISPLAY-ACTIVE-UNITS: 
mode card0-DSI-1 1024x600;mode card0-HDMI-A-1 1920x1080;mode card0-Writeback-1 1920x1080;
STEP driver_real exit=0
liftoff-crosscheck real: 35 frames, 100 iterations, driver rockchip, result in result.txt
classes: liftoff-more-planes=4 not-compared(liftoff-skipped)=1 same-split=30
STEP liftoff-crosscheck exit=0
CLEANUP: board work directory removed
restore: ok
run: ok
```

**Kernel log** (`dmesg-session.txt`): 1159 lines before; 1163 after the guard stop (4 lines, §2); plain 0 lines; modeset-1, -2, -3: **16 lines each**; modeset-comp 42 lines; comp 0 lines; weston restart 13 lines (VP0 1920x1080p60 on HDMI and VP1 1024x600p56 on MIPI DSI enabled again, the same 13-line pattern as 2026-12-14); 1266 after.

**After** (08:03:00Z, `conditions-after.txt`, read only): weston, `weston-keyboard`, `weston-desktop-shell` running (new process ids, restarted); CRTCs 94 and 141 `enable=1 active=1`; connectors connected and enabled as before; `/dev/dri` the same; `/tmp` the same 5 entries; 0 `liftoff-board.*` and 0 guard directories; `lsmod` the same 6 lines (full list compared with `diff`: equal); `/` 12G free. `diff conditions-before.txt conditions-after.txt` shows only date, uptime, load, one cpufreq value, weston's process ids, the framebuffer ids of planes 59 and 106 (weston's new buffers) and the dmesg count.

The board is as found. Nothing was installed. The board was not rebooted, no module was loaded, and no DRM, udev, seat or boot configuration was changed. No process of this session is left on the board.

## 4. Classes, verdicts and compare counts (observed (ok3572-c, 2026-12-15))

| Class (`advise` against libliftoff) | 2026-12-13 | OK3572-C-b plain / comp | 12-15 plain | 12-15 modeset-1 / -2 / -3 | 12-15 modeset-comp | 12-15 comp |
| --- | --- | --- | --- | --- | --- | --- |
| `same-split` | 30 | 0 / 0 | 0 | 30 / 30 / 30 | 32 | 0 |
| `liftoff-more-planes` | 4 (15, 16, 25, 34) | 0 / 0 | 0 | 4 / 4 / 4 (15, 16, 25, 34) | 1 (25) | 0 |
| `advise-more-planes` | 0 | 0 / 0 | 0 | 0 / 0 / 0 | 1 (24) | 0 |
| `not-compared(liftoff-skipped)` | 1 (29) | 35 / 35 | 35 | 1 / 1 / 1 (29) | 1 (29) | 35 |

**Frames libliftoff now answers instead of `skipped:crtc-inactive`:** 34 of 34 in each modeset run and in modeset-comp, all `accept` (0 `reject`); in plain and comp 0 (34 `skipped:crtc-inactive`, as in OK3572-C-b). Frame 29 is `skipped:unsupported-format` in all six runs, as on 2026-12-13 and 2026-12-14.

**Verdicts against the kernel's `real` leg:** every libliftoff `accept` is an allocation whose final `TEST_ONLY|ALLOW_MODESET` request the kernel accepted; the Rust `advise` and engine answers (the `real` leg) are the same as on 2026-12-13 in all six runs (below). Per class: in the modeset runs 30 frames have the same split on both sides; on 15, 16 and 34 libliftoff uses 5 planes against `advise`'s 4 (no composition layer, L-a), and on 25 libliftoff spends cursor 77 on the off-screen layer that `advise` leaves out. In modeset-comp, 15, 16 and 34 become `same-split` (`placed=4/n`, `comp=59`, the same plane for every layer as `advise` with its target on 59); 24 becomes `advise-more-planes` (libliftoff `placed=0/2 comp=59`, `advise` 1/2); 25 stays `liftoff-more-planes`.

**`scripts/liftoff-real-compare.py`** (files in `compare/`; the tool accepted every file, exit 0, and reports the newly answered frames as `newly-compared`, so runbook step 6.2's by-hand fallback was not needed):

| Old -> new | `same` | `changed` | `newly-compared` | `no-longer-compared` | `only-old` / `only-new` |
| --- | --- | --- | --- | --- | --- |
| OK3572-C-b plain -> 12-15 plain | 35 | 0 | 0 | 0 | 0 / 0 |
| OK3572-C-b plain -> 12-15 modeset-1, -2, -3 (each) | 1 | 0 | 34 | 0 | 0 / 0 |
| OK3572-C-b plain -> 12-15 modeset-comp | 1 | 0 | 34 | 0 | 0 / 0 |
| OK3572-C-b comp -> 12-15 modeset-comp | 1 | 0 | 34 | 0 | 0 / 0 |
| OK3572-C-b plain -> 12-15 comp; OK3572-C-b comp -> 12-15 comp | 35 | 0 | 0 | 0 | 0 / 0 |
| 2026-12-13 -> 12-15 modeset-1, -2, -3 (each) | 35 | 0 | 0 | 0 | 0 / 0 |
| 2026-12-13 -> 12-15 modeset-comp | 31 | 4 (15, 16, 24, 34) | 0 | 0 | 0 / 0 |
| 12-15 modeset-1 -> modeset-2; modeset-1 -> modeset-3 | 35 | 0 | 0 | 0 | 0 / 0 |
| 12-15 modeset-1 -> modeset-comp | 31 | 4 (15, 16, 24, 34) | 0 | 0 | 0 / 0 |

The compare tool does not compare layer-to-plane assignments. Checked separately (Python over `liftoff.out`, timing fields left out): every field of every `liftoff.out` frame line, assignments included, is the same in modeset-1, -2 and -3, and the same as the 2026-12-13 `liftoff.out`.

**Rust planners.** Leaving out the timing fields (`*_median_ns`, `*_p99_ns`, `*_stable`) and the joined libliftoff and class fields, every `advise` and engine field of all 35 frames in all six runs equals 2026-12-13 (verdicts, placed counts, assignments, composed sets, blockers, `advise_target`, candidates, checks, refusals). `*_stable=1` on 68 of 68 Rust timing lines in each run.

## 5. The gap rows of OK3572-C-b §5, frame 29 and the leads (2026-12-15)

| Row | 2026-12-15 | OK3572-C-b | Tag |
| --- | --- | --- | --- |
| **L-c**: do the 13 cursor refusals of 2026-12-13 recur now that libliftoff runs? | **Yes.** Each modeset run added exactly 16 kernel lines: 13 `Invalid source: WxH. max input: 256x256 at Cursor0` (960x540 6, 480x270 4, 1920x1080 3) and 3 `... is invisible(src: pos[0, 0] rect[240 x 135] dst: pos[1936, 0] rect[240 x 135]` (once `Esmart0-win0`, twice `Cursor0`), the counts of 2026-12-13. libliftoff then used 184 as before. The `real` header keeps `77=none`; no Rust answer put a scaled layer on 77 | not measured | observed (ok3572-c, 2026-12-15) |
| **L-a**: frames 15, 16, 34 with the composition layer | modeset-comp: 15 `accept 4/6 0:-,1:-,2:149,3:167,4:184,5:77 composed=0,1 comp=59`; 16 `accept 4/7 ... 3:149,4:167,5:184,6:77 composed=0,1,2 comp=59`; 34 `accept 4/8 ... 4:149,5:167,6:184,7:77 composed=0,1,2,3 comp=59`: all three `same-split` with `advise`. Frame 24 `accept 0/2 composed=0,1 comp=59` (`advise-more-planes`). All other frames `comp=-` with the modeset answers. The composition buffer (linear XR24, 1920x1080) was accepted on 59 by libliftoff and the kernel | not measured (`comp=-` on 35 skipped frames) | observed (ok3572-c, 2026-12-15) |
| **L-b**: frames 25, 26, kernel answer against the replay's `placed=2/2 planes=59,77` with `edge=accept` | kernel accepted `placed=2/2 planes=0:59,1:77` on 25 and 26 in every modeset run and in modeset-comp: the same placement as OK3572-C-b's host replay with `edge=accept` | Rust answers only; replay host 2026-12-14 | observed (ok3572-c, 2026-12-15) against host 2026-12-14 |
| **Frame 29** `combo-unsupported-format-HWLX` | `skipped:unsupported-format` in all six runs; unchanged | the same | observed (ok3572-c, 2026-12-15) |
| **L-d** (Cluster AFBC decoder sharing) | not touched: the composition buffer was linear; stays open | open | n/a |
| **L-e** | answered on this board: with the directive libliftoff is comparable with the compositor stopped and the CRTCs off | open | observed (ok3572-c, 2026-12-15) |
| **L-f** (find the board with active CRTCs and no DRM master) | not needed for this board any more (**inferred** from L-e) | open | inferred |

## 6. Which prediction rows held (2026-12-15)

Against [`liftoff-board-expect-rk3572-modeset-source.md`](liftoff-board-expect-rk3572-modeset-source.md). "Held" means the observed value equals the predicted one; per-frame rows were checked by a script that parsed the prediction's §5 table and the `liftoff.out` and `result.txt` files (verdict, placed, plane per layer, composed set, `comp=`, class).

| Prediction row | Predicted | Observed (ok3572-c, 2026-12-15) | Result |
| --- | --- | --- | --- |
| §0 plain in S-B | 34 `crtc-inactive`, 29 `unsupported-format` | the same (plain and comp) | held |
| §2 HDMI-A-1, 1920x1080 preferred mode | no change; mode 1920x1080 | the driver used connector 230 (HDMI-A-1) with mode 1920x1080 on 34 frames; no frame changed. Whether that mode carries the EDID preferred flag or is the first-mode fallback is not printed (**not measured**) | held |
| §2 same-request modeset acceptance | kernel accepts `TEST_ONLY` modeset of CRTC 94 while off | 34 / 34 `accept` per modeset run | held |
| §2 DSI-1, CRTC 141 left off | stays off, no kernel line from it | CRTC 141 `enable=0 active=0` after the runs; the run lines are all `vop2_plane_atomic_check` lines for CRTC 94's planes | held |
| §2 cursor plane 77 trials | 13 cursor refusals and 3 `invisible` lines recur | exactly 13 (6/4/3) and 3 (59 once, 77 twice) per modeset run | held |
| §2 plane order and plane ids | same verdicts and counts; ids could differ | ids too are the 2026-12-13 ids on every frame | held (the caveat did not apply) |
| §2 composition layer on primary 59 possible | yes | `comp=59` on 15, 16, 24, 34 | held |
| §2.1 R1 connector choice | right connector HDMI-A-1 (230) | connector 230 on every modeset frame; no reject, no bridge or writeback line | held (no defect) |
| §2.1 R2 composition buffer size | the preferred mode's size, not 0x0 | modeset-comp answered 34 frames (no `skipped:` but 29) | held (no defect) |
| §2.1 R3 final test commit | carries `ALLOW_MODESET` | no `reject:EINVAL`; 34 accepts | held (no defect) |
| §3 item 1 (frames with n up to 5) | same planes, `comp=-` | the same on the 29 such frames other than 24 (item 3), 25 (item 4) and 29 (skipped) | held |
| §3 item 2 (frames 15, 16, 34) | `placed=4/n`, `comp=59`, top layers on 77, 184, 167, 149; `same-split` | exactly that | held |
| §3 item 3 (frame 24) | `placed=0/2`, `composed=0,1`, `comp=59`, `advise-more-planes` | exactly that | held |
| §3 item 4 (frame 25) | `2/2 0:59 1:77`, `liftoff-more-planes` | exactly that | held |
| §4 counts, modeset S-B | 30 / 4 / 0 / 1 | 30 / 4 / 0 / 1, three times | held |
| §4 counts, modeset+comp S-B | 32 / 1 / 1 / 1 | 32 / 1 / 1 / 1 | held |
| §4 kernel lines, modeset run | 13 cursor + 3 invisible | 13 + 3 per run | held |
| §4 kernel lines, comp run | not predicted | 27 cursor (960x540 12, 480x270 8, 1920x1080 7) + 15 invisible (§7) | untested (no prediction) |
| §4 timing with composition layer | a rise on frames 14 to 16 and 34; no figure | rise on 15, 16, 34; none on 14 (§7, §9) | partly held |
| §5 per-frame table, modeset column | 35 rows | 35 of 35 equal (verdict, placed, planes, composed, class) | held |
| §5 per-frame table, modeset+comp column | 35 rows | 35 of 35 equal (also `comp=`) | held |
| §6 DSI-1 after the run | CRTC 141 as before (off in S-B) | off while weston was stopped; on again after the restore | held |
| §0 S-A (CRTCs active, no master): modeset equals plain | inferred | this state did not occur in this session | untested |

## 7. Unforeseen by the prediction (2026-12-15)

Nothing that changes a verdict, a placement or a class. Things the prediction did not foresee or did not cover, for a host follow-up that reads the source:

1. **modeset-comp kernel lines on planes other than 77** (the prediction §4 expected the extra composited branch to try "different layers on 77"). The modeset-comp run added 15 `invisible` lines for frame 25's off-screen layer, on five planes, not three: 6 × `Cursor0`, 3 × `Msmart0-win0`, 3 × `Cluster1-win0`, 2 × `Cluster0-win0`, 1 × `Esmart0-win0`, each of the form (`dmesg-session.txt`, lines 1212-1253 of that boot):

   ```
   [drm:vop2_plane_atomic_check] *ERROR* Msmart0-win0 is invisible(src: pos[0, 0] rect[240 x 135] dst: pos[1936, 0] rect[240 x 135]
   [drm:vop2_plane_atomic_check] *ERROR* Cluster1-win0 is invisible(src: pos[0, 0] rect[240 x 135] dst: pos[1936, 0] rect[240 x 135]
   [drm:vop2_plane_atomic_check] *ERROR* Cluster0-win0 is invisible(src: pos[0, 0] rect[240 x 135] dst: pos[1936, 0] rect[240 x 135]
   ```

   and 27 cursor refusals instead of 13 (`Invalid source: 960x540` 12, `480x270` 8, `1920x1080` 7, `max input: 256x256 at Cursor0`). The final answer of frame 25 is still `2/2 0:59 1:77 comp=-`. Reading for the follow-up: libliftoff `alloc.c` (the composited branch tried first, so the off-screen layer is trialled on more planes) and which frames the 27 cursor lines belong to (the log has no frame number).
2. **Frame 14 apply time did not rise with the composition layer**: modeset-comp 1.423 ms against 1.474-1.574 ms in the three modeset runs, while 15, 16 and 34 rose (12.664, 35.221 and 1.517 ms against about 1.48, 1.48 and 0.84-0.90 ms). The prediction §4 expected a rise on 14 to 16 and 34. Frame 14 (5 layers on 5 planes) places every layer, so the comp branch is refused early (**inferred**; not read).
3. **Outside the prediction's scope (Rust side), not explained:** the `Engine::plan+validate` median of frame 14 is 87.7-88.5 µs in the four modeset runs and 53.6 / 53.8 µs in the plain and comp runs of the same boot (2026-12-13: 86.5 µs; OK3572-C-b plain: 53.7 µs). The Rust reader drops the `liftoff-modeset` line, so the Rust requests should be the same; the only input that differs is the joined `liftoff.out` (accept against skipped). Not a verdict change.
4. **Outside the prediction's scope:** libliftoff's per-frame times in the modeset runs are higher than on 2026-12-13 with an active CRTC (median apply 0.28 ms against 0.21 ms, median test 35.0 µs against 21.7 µs, §9). The request carries the modeset properties; whether the kernel's modeset check is the cost is **not measured**.

## 8. Build note: the tip's driver does not build in cross mode (2026-12-15)

`bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh` on the tip `8b18d5522a2d` stops with 6 errors under clang 18.1.3 `-Werror`: `variable 'w' / 'h' / 'm' is used uninitialized whenever '||' condition is true [-Werror,-Wsometimes-uninitialized]` at `driver_real.c:1237` (the `--composition-layout` branch added by commit `8b18d552`, lead L-d; `usage()` at line 1216 is not marked as not returning, so clang assumes the code after it runs). That file belongs to another plan item and is not edited here. The binaries were built instead at `70a950d76cb6`, the tip's parent, whose `tools/liftoff-crosscheck/` tree equals the modeset commit `7f634122`; the L-d directive is not used by any frame file of this session, so the runs are the same as with a tip build would be (**inferred**). The Rust harness was built from the same commit.

## 9. Timings (observed (ok3572-c, 2026-12-15))

Governor `schedutil`, not pinned; no compositor during the runs; one boot; release builds as in §1. libliftoff times are the C driver's single measurement per frame (`apply_ns`, `test_ns` in `liftoff.out`); no median. The CRTC was off and every request carried a modeset, so these are not a like-for-like repeat of 2026-12-13 (**inferred**). No figure is compared with another board, and no speed advantage is claimed.

| Figure, 2026-12-15 | modeset-1 / -2 / -3 (range over the three) | modeset-comp | 2026-12-13 (observed (ok3572-c, 2026-12-13)) |
| --- | --- | --- | --- |
| libliftoff `apply`, 1 layer | 0.098-0.110 ms | 0.293-0.346 ms | 0.074-0.077 ms |
| libliftoff `apply`, 2 layers | 0.129-0.600 ms | 0.176-1.016 ms | 0.123-0.289 ms |
| libliftoff `apply`, 3 layers | 0.356-0.480 ms | 0.764-1.160 ms | 0.240-0.339 ms |
| libliftoff `apply`, 4 / 5 layers | 0.795-0.913 / 1.474-1.574 ms | 1.666 / 1.423 ms | 0.541 / 1.049 ms |
| libliftoff `apply`, 6 / 7 / 8-layer frames | 1.473-1.479 / 1.479-1.487 / 0.841-0.903 ms | 12.664 / 35.221 / 1.517 ms | 1.016 / 1.031 / 0.593 ms |
| libliftoff `apply`, median over 34 frames | 0.284 / 0.280 / 0.277 ms | 0.550 ms | 0.210 ms |
| libliftoff final `test`, median over 34 frames | 35.0 / 35.5 / 35.0 µs | 33.7 µs | 21.7 µs |
| libliftoff final `test`, maximum | 47.1 / 48.1 / 110.2 µs | 46.2 µs | 33.8 µs |

Rust planners, medians over 100 iterations, observed (ok3572-c, 2026-12-15):
- `advise`: 26.5-128.0 µs over all frames in every run (plain 26.7-127.8 µs); OK3572-C-b plain 26.7-127.9 µs.
- `Engine::plan+validate`: 4.1-53.6 µs in plain and 4.0-53.8 µs in comp; 4.1-88.5 µs in the four modeset runs, the maximum on frame 14 (§7 item 3).
- p99 maximum per run: 152.2 (plain), 144.3 / 146.1 / 143.1 (modeset-1/-2/-3), 151.8 (modeset-comp), 146.9 µs (comp), always `advise` on frame 34; OK3572-C-b 144.8 µs.

## 10. Method (2026-12-15)

The ssh destination is written `<board>`; it was read from the lease's environment variable into `BOARD_SSH` and written nowhere. Work directories are `mktemp -d` under `/tmp` on the board. All six runs were made by one host script in one guard window, with the guard restore armed on every exit path.

```
# host
grep -rn 'liftoff-modeset' tools/liftoff-crosscheck/c/real tools/liftoff-crosscheck/src tools/liftoff-crosscheck/README.md   # gate
git worktree add --detach <tmp>/wt 70a950d76cb6        # the tip's driver_real.c fails -Werror (§8)
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh            # in the worktree; cross mode -> BIN/driver_real
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml   # in the worktree -> BIN/liftoff-crosscheck
F=tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck
scripts/liftoff-frame-variant.sh --modeset        $F modeset/ok3572-c-rk3572-modeset.xcheck
scripts/liftoff-frame-variant.sh --comp --modeset $F modeset-comp/ok3572-c-rk3572-modeset-comp.xcheck
scripts/liftoff-frame-variant.sh --comp           $F comp/ok3572-c-rk3572-comp.xcheck
diff $F <copy>                                                     # only the added lines
ssh <board> -- sh -s < conditions.sh > conditions-before.txt      # read only
W=$(ssh <board> -- mktemp -d /tmp/lg.XXXXXX); copy scripts/display-guard.sh to $W
ssh <board> -- "sh $W/display-guard.sh detect"; ssh <board> -- "sh $W/display-guard.sh stop $W/state"
# for each of: plain ($F), modeset-1, modeset-2, modeset-3 (modeset copy), modeset-comp, comp
bash scripts/liftoff-board-run.sh --dry-run --bin-dir BIN --frames <file> --device /dev/dri/card0 --out <run> --iterations 100
BOARD_SSH=<board> bash scripts/liftoff-board-run.sh --bin-dir BIN --frames <file> \
    --device /dev/dri/card0 --out <run> --iterations 100
ssh <board> -- "sh $W/display-guard.sh restore $W/state"; ssh <board> -- "rm -rf $W"
ssh <board> -- sh -s < conditions.sh > conditions-after.txt       # read only
ssh <board> -- 'dmesg | tail -n +1164'                             # dmesg-session.txt
python3 -I scripts/liftoff-real-compare.py --old-label '2026-12-14 plain' --new-label '2026-12-15 modeset-1' \
    docs/liftoff-board-ok3572-c-2026-12-14/plain/result.txt modeset-1/result.txt > compare/modeset-1-vs-2026-12-14-plain.md
# and the other pairs of §4 into compare/
# every file not fetched by the runner through scripts/redact-board-log.sh (no change)
```

Raw files are in `liftoff-board-ok3572-c-2026-12-15/`:
- `plain/`, `modeset-1/`, `modeset-2/`, `modeset-3/`, `modeset-comp/`, `comp/`: per runner run, the runner's fetched files (`result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err` (empty), `header.txt`, `summary.txt`), its stdout and stderr (`script-stdout.txt`, `script-stderr.txt` (empty)), its exit status (`script-exit.txt`) and its `--dry-run` output (`dry-run.txt`, host paths replaced by `<bin>` and `<tmp>`).
- `modeset/`, `modeset-comp/`, `comp/`: the variant frame copies (`*.xcheck`).
- `conditions.sh` (the 2026-12-14 script plus `pidof`, the `lsmod` list, guard directories and debugfs CRTC and plane lines; read only), `conditions-before.txt`, `conditions-after.txt`.
- `display-stop.txt`, `display-restore.txt`: guard output; `drm-state-while-stopped.txt`, `drm-state-after-runs.txt`: read-only state with weston stopped, before the first and after the last run.
- `dmesg-session.txt`: dmesg counts per step and every kernel line the session added; `session-log.txt`: host times per run.
- `compare/`: the `liftoff-real-compare.py` outputs of §4.
- `binaries.sha256.txt`: sha256 of the two board binaries and the driver's build versions.

Every file not fetched by the runner went through `scripts/redact-board-log.sh` (no change). As on 2026-12-13 and 2026-12-14, the runner's scrub rewrote the board label in the fixture path of the `origin` line of each `result.txt` (`fixtures/rk3572-<board>-2026-12-13.probe.txt`); the file meant is `fixtures/rk3572-ok3572-c-2026-12-13.probe.txt`. `bash scripts/check-no-board-secrets.sh -- docs/liftoff-board-ok3572-c-2026-12-15.md docs/liftoff-board-ok3572-c-2026-12-15` reports `clean (files)`. No script, tool, committed frame file or earlier page was changed.

## 11. Limits of this run (2026-12-15)

- One session on one boot of one board, with the CRTCs off during all six runs (state S-B). State S-A (CRTCs active, no DRM master) did not occur, so "modeset equals plain on an active CRTC" stays untested.
- All answers are `TEST_ONLY`; no picture was checked and nothing was committed by the two programs. A `TEST_ONLY` modeset accept says the kernel's checks pass, not that the mode would light the sink.
- libliftoff times are one sample per frame per run; the comp-branch times on frames 15 and 16 are single samples.
- The binaries were built from the tip's parent (§8), not the tip; the session does not exercise the L-d directive.
- The preferred-mode flag of the HDMI sink and the planes' `zpos` property values were not read (debugfs `normalized-zpos` only).
- Portability evidence only, outside M1-M3; no hardware milestone is claimed.
