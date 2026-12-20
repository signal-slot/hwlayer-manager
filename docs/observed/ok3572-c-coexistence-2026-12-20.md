# RK3572 (Forlinx OK3572-C): WP5-07 coexistence session, 2026-12-20

Date: 2026-12-20. Rows tagged **observed 2026-12-20** were measured on the Forlinx OK3572-C (Rockchip RK3572,
VOP2, factory Buildroot 2025.02.7 image, kernel 6.12.58) over ssh on that date, with board clock UTC 04:41
to 05:22 (board-local time in Weston's logs is UTC+8). HDMI-A-1 pictures come from the NanoKVM on the
board's HDMI output, through its MCP `cube_screenshot` tool. This page answers WP5-07 in `docs/open-issues.md`
for this board: can a compositor own one connector of `card0` while AGL drm-lease-manager leases the
other connector to this repository's harness (`tools/drm-harness`)? It follows the method and structure of
[`bcm2711-cm4-coexistence-2026-12-08.md`](bcm2711-cm4-coexistence-2026-12-08.md). This is **portability
evidence only**. It says nothing about the i.MX95 and counts toward no milestone (not M1, M2 or M3).

Tags: **observed 2026-12-20** (seen in this session), **read from source** (file named), **inferred** (a
conclusion, not seen), **not measured**. Raw logs, redacted: [`ok3572-c-coexistence-2026-12-20/session/`](ok3572-c-coexistence-2026-12-20/session/).
Preflight (read-only, the same day): [`ok3572-c-coexistence-2026-12-20/preflight.md`](ok3572-c-coexistence-2026-12-20/preflight.md).

## Verdict

**The coexistence WP5-07 asks for runs on this board, but only through a vendor-kernel permission bypass.
The designed route (Weston as a lease client) is blocked by the image** (observed 2026-12-20).

- The kernel has `CONFIG_DRM_IGNORE_IOTCL_PERMIT=y` (sic, from `/proc/config.gz`, observed 2026-12-20).
  The effect seen on this board is that a DRM client that is **not** master can still create a lease and
  can modeset. On an upstream kernel `DRM_IOCTL_MODE_CREATE_LEASE` is master-only (inferred, from upstream
  `drm_ioctl.c`, not re-read in this session; consistent with the `EACCES` the CM4 page observed).
- **Weston first, then drm-lease-manager (non-master):** the HDMI-A-1 lease was granted while unmodified
  factory Weston 14.0.2 was DRM master and drove DSI-1. The harness on that lease drew `two-planes`
  (VERDICT PASS), and the KVM picture of HDMI-A-1 judged **PASS** (observed 2026-12-20). On the CM4 the
  same order failed with `drmModeCreateLease ... Permission denied`.
- **drm-lease-manager first, then Weston:** Weston started as a non-master client and enabled DSI-1 with
  no error. The harness on the HDMI-A-1 lease kept running and passed (observed 2026-12-20).
- **Case (a), no lease manager, harness as DRM master:** whichever process opens `card0` second does not
  become master. The harness, when second, stops on its own check: `not DRM master (Resource busy (os
  error 16))`. Weston, when second, runs as a non-master and still modesets DSI-1 (observed 2026-12-20).
- **Case (b), drm-lease-manager leasing both connectors to two harness instances:** both leases were
  granted at once. Results on HDMI-A-1: `two-planes` PASS, `zorder-alpha` PASS, and `modeset` PASS (61 of
  61 commits latched before the switch, **6001 of 6001** after). On DSI-1, `rotate` ran at the same time
  and passed: **40000 frames, 0 dropped, 0 missed vblanks**. A KVM picture of the zorder-alpha `b-over-a`
  step, a scene drawn only inside case (b), judged **PASS** with `scenario-expect.py` (observed
  2026-12-20).
- **Case (c), Weston as a lease client:** **blocked by the image**. Weston 14.0.2 here has no
  drm-lease-manager client (`libdlmclient`), no lease option and no `wp_drm_lease_device_v1` (observed
  2026-12-20 in the preflight). It was not tried: no package was installed and nothing was patched.

So on this board, unlike the CM4, a stock Weston and a drm-lease-manager lease share `card0` in both
start orders. Nothing arbitrates between them, though. Weston is not a lessee: it opens `card0` itself,
and with the bypass a non-master Weston could also modeset HDMI-A-1 if its configuration let it (inferred,
not tried). Read this as "works on this vendor kernel by accident of its permission model", not as the
WP5-07 design (Weston holding a lease). The KVM capture path lagged 4.4 to 9 minutes and irregularly
(section "KVM pictures"). Only pictures whose scene can be dated to one case count as evidence here.

## Probe before the trial (read-only)

| Item | Value | Tag |
|---|---|---|
| Image, kernel, uptime | Buildroot 2025.02.7, Linux 6.12.58 (build 2026-06-03), up 3 days 21 h 56 min at 04:41:57; no reboot during the session (up 3 days 22 h 26 min at 05:11:24) | observed 2026-12-20 |
| Kernel DRM permission option | `CONFIG_DRM_IGNORE_IOTCL_PERMIT=y`, `CONFIG_DRM=y`, `CONFIG_DRM_ROCKCHIP=y` (`/proc/config.gz`) | observed 2026-12-20 |
| Connectors (sysfs) | `DSI-1` connected, enabled, 1 mode; `HDMI-A-1` connected, enabled, 20 modes (the NanoKVM input); `Writeback-1` connected, disabled, 2 modes | observed 2026-12-20 ([`state-before.txt`](ok3572-c-coexistence-2026-12-20/session/state-before.txt)) |
| DSI-1 sink | Connected per sysfs. According to the KVM resource's registration, no panel is fitted on DSI-1. No picture of DSI-1 exists in this session | not measured (picture); registration, not observed |
| CRTCs and planes before | CRTC 94 `video_port0` active (HDMI-A-1), CRTC 141 `video_port1` active (DSI-1). Plane 59 (Esmart0) on vp0 at `crtc-pos=1844x1080+38+0` and plane 106 (Esmart1) on vp1 at `1024x600`, both carrying the same Weston fb 6554 (mirror mode); other planes off | observed 2026-12-20 |
| DRM master and holders before | `drm-holders.sh`: `HOLDER ... comm=weston` on `card0`; debugfs `clients`: only `weston` (pid 8117), master `y` | observed 2026-12-20 |
| Weston before | `/usr/bin/weston` (8117), `tee /var/log/weston.log`, `weston-keyboard`, `weston-desktop-shell`, parent pid 1, started by `/etc/init.d/S49weston`. `/etc/profile.d/weston.sh` sets `WESTON_DRM_MIRROR=1`, `WESTON_DRM_KEEP_RATIO=1` and **`WESTON_DISABLE_ATOMIC=1`**. The last explains the preflight's `DRM: does not support atomic modesetting` (inferred) | observed 2026-12-20; read from source (`/etc/profile.d/weston.sh`, `/etc/init.d/S49weston`) |
| Weston lease capability | None. See the preflight: no lease option, no lease or `libdlmclient` strings, no `wp_drm_lease_device_v1`, no drm-lease-manager on the board | observed 2026-12-20 ([`preflight.md`](ok3572-c-coexistence-2026-12-20/preflight.md)) |
| Plane topology (`probe`, this tree) | output 0 = CRTC 94 (1920x1080@60), primary 59, overlays 149, 167, 184, cursor 77; output 1 = CRTC 141 (1024x600@56.059), primary 106, overlays 149, 167, 203, cursor 124. Overlays 149 (Cluster0) and 167 (Cluster1) reach both CRTCs (`0b11`); 184 (Msmart0) reaches only vp0 and 203 (Msmart1) only vp1. `dropped_reachable=-` | observed 2026-12-20 ([`display-stop-and-probe.txt`](ok3572-c-coexistence-2026-12-20/session/display-stop-and-probe.txt)) |
| `/tmp` before | `.rkaiq_3A`, `dbus`, `fontconfig`, `lighttpd`, `resolv.conf` (plus the work directory just created) | observed 2026-12-20 |

## Build and set-up

| Item | Value | Tag |
|---|---|---|
| Repository commit | `cf079cbe` (main snapshot of this item; tree clean) | observed 2026-12-20 |
| Harness and probe | `scripts/cross-aarch64.sh` (no arguments): `toolchain: rustup, target: aarch64-unknown-linux-musl, rustc 1.100.1`. `drm-harness` sha256 `7bd7fd3cd85d5e75f386ec145652881414867c46c9e71fbb8a35bc1d5bd4ff45`, `probe` sha256 `477252723c650fb26237a9998996c376ebee622fa68e2fd2d85b8fb26f1655a1`, both "ELF 64-bit LSB executable, ARM aarch64 ... statically linked". The board copies had the same sha256 | observed 2026-12-20 (host build; board `sha256sum`) |
| drm-lease-manager | `bash scripts/build-dlm-aarch64.sh "$CONNECTED_DEPS_DIR/dlm-aarch64"`, meson 1.6.1 from a venv in the dependency cache (the image has no meson, as [`docs/dlm-aarch64.md`](../dlm-aarch64.md) records). Route: `clang --target=aarch64-linux-gnu, Debian arm64 sysroot (glibc, -static), GNU ld (aarch64)`. Pins: drm-lease-manager `68c48758c46d93c8e83abb2fb1ec168fa13d1a53`, libdrm `25dec5b91fe4d2638787d033a0b22b6c1dc145e0`, tomlc99 `62ce93ceb713dc49909d0fef1411f9d37bef83f2`. `drm-lease-manager` sha256 `b7718601…161022e` and `dlm-client-test` `27871a19…4b9023`, **identical** to the 2026-12-20 build record in `docs/dlm-aarch64.md` | observed 2026-12-20 (host build) |
| On the board | Everything in one `mktemp -d` directory under `/tmp` (written `<workdir>` below): the binaries, `display-guard.sh`, `drm-holders.sh`, two Weston configs, two TOML files, the start scripts, logs, `DLM_RUNTIME_PATH=<workdir>/dlm`, and Weston's `XDG_RUNTIME_DIR=<workdir>/xdg`. No package installed. No board file outside the work directory was edited (`/etc/xdg/weston/weston.ini` was not touched). No udev, seat, DRM or boot change | observed 2026-12-20 |
| Weston stop | `sh <workdir>/display-guard.sh stop <workdir>/display.state` → `DISPLAY-GUARD stopped init.d/S49weston`, exit 0, at 04:42:12; then no `weston` and an empty `clients` table | observed 2026-12-20 |
| Hand-started Weston (DSI-1 only) | [`weston.sh`](ok3572-c-coexistence-2026-12-20/session/board/weston.sh): `. /etc/profile`, `unset WESTON_DRM_MIRROR WESTON_DRM_KEEP_RATIO`, `XDG_RUNTIME_DIR=<workdir>/xdg`, `/usr/bin/weston --config=<workdir>/weston-dsi.ini --drm-device=card0`. [`weston-dsi.ini`](ok3572-c-coexistence-2026-12-20/session/board/weston-dsi.ini) is the factory `[core]`/`[shell]`/`[keyboard]` plus `[output] name=HDMI-A-1 mode=off`. Weston's log then has only `Output 'DSI-1' enabled with head(s) DSI-1`, with no HDMI-A-1 output | observed 2026-12-20 |
| Lease manager | `env DLM_RUNTIME_PATH=<workdir>/dlm ./drm-lease-manager --config <toml> -v -u 1 /dev/dri/card0`, as root. `-u` takes an argument (`docs/dlm-aarch64.md`, caveats), so it is written `-u 1` with the device last. With `-v` its log stayed **empty** in every run (the CM4 build printed `Enable universal plean mode.`). Grants are not logged; they are seen from the clients | observed 2026-12-20 |
| Harness | `env DLM_RUNTIME_PATH=<workdir>/dlm ./drm-harness --source dlm --lease <name> ...` as root, or `./drm-harness --connector HDMI-A-1 ...` (source master) | observed 2026-12-20 |

Lease configuration ([`dlm.toml`](ok3572-c-coexistence-2026-12-20/session/board/dlm.toml)). Case (a)'s lease
rows used [`dlm-hdmi.toml`](ok3572-c-coexistence-2026-12-20/session/board/dlm-hdmi.toml), which holds the
`hdmi` lease only. The overlay sets are disjoint. The shared Cluster planes are split one per output, and
each output also gets its own Msmart plane (plane IDs from the probe above):

```toml
[[lease]]
name = "hdmi"
connectors = ["HDMI-A-1"]

[[lease]]
name = "dsi"
connectors = ["DSI-1"]

[HDMI-A-1]
planes = [59, 184, 149]

[DSI-1]
planes = [106, 203, 167]
```

Both leases worked with this file. Each harness saw only its lease's output and planes: the `hdmi` lease
listed output 94 with planes 59, 149, 184, and the `dsi` lease output 141 with planes 106 and 167 used
(observed 2026-12-20).

## Case (a), order 1: Weston on DSI-1 first, then the harness on HDMI-A-1

| Item | Value | Tag |
|---|---|---|
| Weston on DSI-1 (04:42:39) | Started; `Output 'DSI-1' enabled`, `DRM: does not support atomic modesetting`. debugfs `clients`: `weston` master `y`. Plane 106 on vp1 with a new Weston fb; CRTC 94 (HDMI) `enable=0` (the factory Weston's exit at 04:42:12 turned vp0 off: `Crtc atomic disable vp0` in dmesg) | observed 2026-12-20 ([`case-a-order1.txt`](ok3572-c-coexistence-2026-12-20/session/case-a-order1.txt)) |
| Harness as master, `--connector HDMI-A-1 --seconds 10 two-planes` (04:42:45) | Exit 1 at once: `session ... master=no` then `not DRM master (Resource busy (os error 16))`. `SET_MASTER` returns `EBUSY` while Weston is master, and the harness refuses to go on without master. Weston was unaffected: still running, no new log line about it | observed 2026-12-20 |
| Lease manager added while Weston is master (04:42:51, `dlm-hdmi.toml`) | Starts. Sockets `hdmi`, `hdmi.lock`. `clients`: `weston` master `y`, `drm-lease-manag` master **`n`** | observed 2026-12-20 ([`case-a-order1-dlm.txt`](ok3572-c-coexistence-2026-12-20/session/case-a-order1-dlm.txt)) |
| Harness `--source dlm --lease hdmi --seconds 5 two-planes` | **Lease granted** although the lease manager is not master. Output 94 / HDMI-A-1, planes 59, 149, 184 only; planes 59 + 149 committed (`commit_us=17964`). `VERDICT two-planes PASS`, exit 0 | observed 2026-12-20 |
| Cause | `CONFIG_DRM_IGNORE_IOTCL_PERMIT=y` skips the `DRM_MASTER` ioctl check, so `drmModeCreateLease` from a non-master succeeds | inferred (the config line and the observed grant; the vendor source was not read) |
| Long run with pictures (04:43:49 to 04:49:33) | Lease manager again, harness `--lease hdmi --seconds 600 two-planes`, stopped by SIGTERM after 342 s (`VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`). At 04:49:19 debugfs showed Weston master with plane 106 on vp1 and the harness's planes 59 (`1920x1080+0+0`) and 149 (`960x540+480+270`) on vp0 | observed 2026-12-20 ([`case-a-order1-lease-state.txt`](ok3572-c-coexistence-2026-12-20/session/case-a-order1-lease-state.txt), [`case-a-order1-lease-stop.txt`](ok3572-c-coexistence-2026-12-20/session/case-a-order1-lease-stop.txt)) |
| HDMI-A-1 picture | Shot `04-a1L-t308s` (host 04:49:02): `two-planes` EXPECT **PASS** (blue 22.3, red 32.3, tolerance 40). It came after a black shot at 04:47:18 (the vp0-off gap 04:42:13 to 04:42:53), so it shows a frame drawn after 04:42:53. Until 04:49:33 only lease clients drew on vp0, while Weston was master (inferred from the order of shots and the board log) | observed 2026-12-20 |

```text
--- harness as DRM master, Weston already master
session scenario=two-planes source=master device=/dev/dri/card0 driver=rockchip master=no profile=generic producers=local
error scenario=two-planes message="not DRM master (Resource busy (os error 16)); stop the compositor that owns the device, or use another source"
VERDICT two-planes FAIL not DRM master (Resource busy (os error 16)); stop the compositor that owns the device, or use another source
--- harness on a drm-lease-manager lease, Weston still master
lease route=drm-lease-manager socket=<workdir>/dlm/hdmi
output index=0 id=94 connector=HDMI-A-1 width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500 selected=yes
plan step=two-planes layers=2 assigned=2 planes=59,149
commit step=two-planes submission=1 validate_us=195 commit_us=17964 latency_us=17977
VERDICT two-planes PASS 2 buffers on planes 59,149 (bottom,top)
```

## Case (a), order 2: the harness on HDMI-A-1 first, then Weston on DSI-1

| Item | Value | Tag |
|---|---|---|
| Harness as master, `--connector HDMI-A-1 --seconds 40 two-planes` (04:49:43) | `master=yes`, planes 59 + 149 committed (`commit_us=602`); after 40 s `VERDICT two-planes PASS`, exit 0 | observed 2026-12-20 ([`case-a-order2.txt`](ok3572-c-coexistence-2026-12-20/session/case-a-order2.txt)) |
| Weston on DSI-1, started 4 s later (04:49:47) | **Does not fail.** `clients`: `drm-harness` master `y`, `weston` master **`n`**. Weston's log shows `Trying direct launcher...`, `using /dev/dri/card0`, `Output 'DSI-1' enabled with head(s) DSI-1`, and no master, permission or error line. dmesg: `Update mode to 1024x600p56 ... for vp1` at Weston's start. debugfs: plane 106 on vp1 with a Weston fb, and the harness's planes 59 and 149 still on vp0 | observed 2026-12-20 |
| After the harness exited (04:50:24) | Weston kept running and **stayed non-master** (`clients`: `weston` master `n`); CRTC 94 stayed on with the harness's last frame | observed 2026-12-20 |
| Cause | Non-master modesets are allowed by the same `CONFIG_DRM_IGNORE_IOTCL_PERMIT=y` | inferred |

So in case (a) the second DRM master fails only in the sense that it does not become master. The
harness then stops on its own master check (`EBUSY`). Weston carries on as a non-master and drives
DSI-1 (observed 2026-12-20). On the CM4, the compositor started second exited with `Permission denied`.

## Case (b): drm-lease-manager leases HDMI-A-1 and DSI-1 to two harness instances

Before case (b), the HDMI output was cycled so that the case could be told apart in the pictures
([`fence.txt`](ok3572-c-coexistence-2026-12-20/session/fence.txt)). A Weston limited to HDMI-A-1
([`weston-hdmi.ini`](ok3572-c-coexistence-2026-12-20/session/board/weston-hdmi.ini), `[output] name=DSI-1
mode=off`) ran from 04:51:08 to 04:51:39, and its exit turned vp0 off until 04:52:40. The KVM never
showed that interval (next section), so the scene `zorder-alpha`, never drawn before in this session,
was used to date the pictures of case (b).

| Item | Value | Tag |
|---|---|---|
| drm-lease-manager (04:52:38, `dlm.toml`) | Alone on `card0`, master `y`; sockets `dsi`, `hdmi` (and `.lock`) | observed 2026-12-20 ([`case-b-start.txt`](ok3572-c-coexistence-2026-12-20/session/case-b-start.txt)) |
| b1: `--lease hdmi --seconds 480 two-planes` and `--lease dsi --seconds 470 two-planes`, together | Both leases granted. HDMI: output 94, planes 59 + 149, `commit_us=18221`. DSI: output 141, planes 106 + 167 (167 at `512x300+256+150`), `commit_us=261417` (the first DSI commit enables vp1 and the DSI link). `clients`: lease manager and two `drm-harness`, all master `y` (a lessee is master of its lease). Stopped by SIGTERM after about 298 s, both `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released` | observed 2026-12-20 ([`case-b1-stop-b2-start.txt`](ok3572-c-coexistence-2026-12-20/session/case-b1-stop-b2-start.txt)) |
| b2, DSI-1: `--lease dsi --frames 40000 rotate` (04:57:41 to about 05:09:51) | `VERDICT rotate PASS 40000 frames, 3 buffers per plane, 79998 releases in order, 0 dropped, 0 missed vblanks`; `latch_timeouts=0`, `order_violations=0`, planes 106, 167, `refresh_mhz=56059`, latency median 16721 µs (p99 16981), interval median 18243 µs (p99 18277), commit median 110 µs | observed 2026-12-20 ([`harness-b2-dsi.log`](ok3572-c-coexistence-2026-12-20/session/board/harness-b2-dsi.log)) |
| b2, HDMI-A-1 at the same time: `--lease hdmi --seconds 120 zorder-alpha` (04:57:44 to 05:05:44) | Steps `a-over-b` 04:57:44, `b-over-a` 04:59:44, `plane-alpha-50` 05:01:44, `pixel-alpha-premultiplied` 05:03:44, each held 120 s on planes 59 and 149. `VERDICT zorder-alpha PASS steps a-over-b,b-over-a,plane-alpha-50,pixel-alpha-premultiplied` | observed 2026-12-20 ([`harness-b2-hdmi.log`](ok3572-c-coexistence-2026-12-20/session/board/harness-b2-hdmi.log), [`case-b2-midstate.txt`](ok3572-c-coexistence-2026-12-20/session/case-b2-midstate.txt)) |
| b3, HDMI-A-1 while DSI-1 `rotate` continues: `--lease hdmi --seconds 120 modeset` (05:06:20 to about 05:08:22) | `mode_candidate ... 1920x1080@50 test_only=ok`; switch `commit_us=92670`, restore `commit_us=107254`. **`before_commits=61 before_latched=61 ... after_commits=6001 after_latched=6001 restored=1920x1080@60`**, `VERDICT modeset PASS`. The DSI `rotate` above covered this whole window and still had 0 dropped and 0 missed vblanks | observed 2026-12-20 ([`harness-b3-hdmi-modeset.log.excerpt.txt`](ok3572-c-coexistence-2026-12-20/session/board/harness-b3-hdmi-modeset.log.excerpt.txt), [`case-b3-b2-results.txt`](ok3572-c-coexistence-2026-12-20/session/case-b3-b2-results.txt)) |
| b4, drm-lease-manager first, then Weston (CM4 order 2): `--lease hdmi --seconds 40 two-planes` (05:10:06), then the DSI-1-only Weston (05:10:09) | Weston started, `Output 'DSI-1' enabled`, master `n`; lease manager and harness master `y`. debugfs: plane 106 on vp1 with a Weston fb, planes 59 and 149 on vp0. The harness ended `VERDICT two-planes PASS` with Weston running. On the CM4 the compositor exited with `Permission denied` here | observed 2026-12-20 ([`case-b4-dlm-first-weston.txt`](ok3572-c-coexistence-2026-12-20/session/case-b4-dlm-first-weston.txt)) |
| Kernel log | 68 lines from 04:42:13 to 05:11:16 ([`dmesg-session.txt`](ok3572-c-coexistence-2026-12-20/session/dmesg-session.txt)): vp0/vp1 enable and disable, `1920x1080p50`/`p60` mode updates, HDMI PHY lock. `grep -ciE 'warn|bug|error|fail'` gives **0** | observed 2026-12-20 |

```text
--- HDMI-A-1 lease, modeset (DSI-1 lease rotating at the same time)
modeset_result from=1920x1080@60 to=1920x1080@50 refused=- before_commits=61 before_latched=61 switch_us=92670 after_commits=6001 after_latched=6001 restored=1920x1080@60
VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 61 commits latched before, 6001 after the switch; 1920x1080@60 restored
--- HDMI-A-1 lease, zorder-alpha
VERDICT zorder-alpha PASS steps a-over-b,b-over-a,plane-alpha-50,pixel-alpha-premultiplied
--- DSI-1 lease, rotate
VERDICT rotate PASS 40000 frames, 3 buffers per plane, 79998 releases in order, 0 dropped, 0 missed vblanks
--- b1, both leases, two-planes
VERDICT two-planes PASS 2 buffers on planes 59,149 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released
VERDICT two-planes PASS 2 buffers on planes 106,167 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released
```

## Case (c): Weston as a lease client

**Blocked by the image** (observed 2026-12-20). Weston 14.0.2 on this image cannot take a lease. It has
no `--drm-lease` or similar option in `weston --help`, no lease, `dlm` or `drm-lease` strings in
`weston`, `drm-backend.so` or `libweston-14.so`, no `libdlmclient` linked, and no `wp_drm_lease_device_v1`.
It opens `/dev/dri/card0` itself through the direct launcher (preflight table rows 3 to 6 and 8 of
[`preflight.md`](ok3572-c-coexistence-2026-12-20/preflight.md); this session's Weston logs show
`Trying direct launcher...` and `using /dev/dri/card0` again). A lease-client Weston (AGL's
meta-agl-drm-lease patches, or a drm-lease-backed backend) is not on the image. Building or installing one
is outside this item: no package installs and no patching. Not tried.

What this board offers instead is the stand-in of cases (a) and (b4): an unmodified Weston that owns DSI-1
by opening `card0`, beside a harness on a drm-lease-manager lease of HDMI-A-1. That works here only
because of the permission bypass (Verdict).

## KVM pictures

Taken with the leased KVM's `cube_screenshot` (JPEG quality 51, 1920x1080) and judged on the host with
`python3 scripts/scenario-expect.py --judge PICTURE EXPECT.json`. The EXPECT came from `scenario-expect.py
--scenario two-planes` or `--scenario zorder-alpha --step <step>`, each with `--width 1920 --height 1080
--rotation 0 --panel full`. Every shot was judged against all five EXPECT files. The EXPECT files and the
per-shot output are in [`session/pictures/`](ok3572-c-coexistence-2026-12-20/session/pictures/). The
restored desktop was compared with the pre-session shot through `camera-check.py --compare` and
[`desktop-same-as-before.expect.json`](ok3572-c-coexistence-2026-12-20/session/pictures/expect/desktop-same-as-before.expect.json),
whose colours were measured from the pre-session shot `00` of the same KVM.

**Capture lag.** The KVM delivered frames 4.4 to 9 minutes late, and not at a steady rate. It showed
Weston's desktop until 04:44:42 although Weston stopped at 04:42:12. It never showed the 04:51:08 to
04:52:40 fence, nor the `a-over-b` step (04:57:44 to 04:59:44). The lag grew from about 4.5 min (shot 03)
to about 9 min (shot 12). This matches the multi-minute lag on
[`../board-regression-ok3572-c-2026-12-19.md`](../board-regression-ok3572-c-2026-12-19.md) (lag observed
2026-12-20 here and 2026-12-19 there; the cause inside the KVM was not measured). So a `two-planes` PASS taken during case (b) cannot
be attributed to case (b), because case (a) drew the same scene. The evidence pictures are those whose
scene was drawn in only one case:

| Shot (host UTC) | Scene on screen | Judge verdicts (two-planes / a-over-b / b-over-a / plane-alpha-50 / pixel-alpha) | Reading | Tag |
|---|---|---|---|---|
| `00` 04:42 (before the stop) | Weston mirror desktop with keep-ratio bars | FAIL / FAIL / FAIL / FAIL / FAIL | pre-session reference | observed 2026-12-20 |
| `03` 04:47:18 | black | all FAIL | the vp0-off gap 04:42:13 to 04:42:53, about 4.5 min late | observed 2026-12-20 |
| [`04-a1L-t308s.jpg`](ok3572-c-coexistence-2026-12-20/session/pictures/04-a1L-t308s.jpg) 04:49:02 | two-planes | **PASS** / FAIL / FAIL / FAIL / FAIL | after the black gap, so drawn by a lease client while Weston was master (case (a), order 1) | observed 2026-12-20 |
| `05`, `06`, `07`, `08` (04:56:25 to 05:03:19) | two-planes | PASS / FAIL / FAIL / FAIL / FAIL | **not attributable**: at 04:59:55 and 05:03:19 the board already showed zorder-alpha, so these are late frames of b1 or of case (a) | observed 2026-12-20 |
| [`09-b2-shot-0506.jpg`](ok3572-c-coexistence-2026-12-20/session/pictures/09-b2-shot-0506.jpg) about 05:06:21 | zorder-alpha `b-over-a` (green over red, black around) | FAIL / FAIL / **PASS** / FAIL / FAIL | **case (b) picture.** The scene was drawn only from 04:59:44 to 05:01:44, by the HDMI lease client while the DSI lease client was rotating | observed 2026-12-20 |
| [`10-b2-shot-0508.jpg`](ok3572-c-coexistence-2026-12-20/session/pictures/10-b2-shot-0508.jpg) 05:08:41 | zorder-alpha `plane-alpha-50` (dark red, grey frame, over green) | all FAIL | case (b), drawn only 05:01:44 to 05:03:44. Its EXPECT fails on one region (next paragraph) | observed 2026-12-20 |
| `11` 05:14:26 | two-planes | PASS / FAIL / … | late frame of b3 or b4 | observed 2026-12-20 |
| `12` 05:20:05 | black | all FAIL; desktop compare FAIL (centre distance 186.2) | the 05:10:56 to 05:11:08 gap between cleanup and restore, about 9 min late | observed 2026-12-20 |
| [`13-after-restore-0521-desktop.jpg`](ok3572-c-coexistence-2026-12-20/session/pictures/13-after-restore-0521-desktop.jpg) 05:21:52 | Weston mirror desktop with keep-ratio bars | all FAIL; **desktop compare with `00`: PASS** | restored factory Weston (it follows shot 12) | observed 2026-12-20 |

Verdict lines of the case (b) picture, verbatim (observed 2026-12-20):

```text
$ python3 scripts/scenario-expect.py --judge 09-b2-shot-0506.jpg za-b-over-a.expect.json
PASS  red a only       measured (196.0, 10.0, 31.0) expected (224.0, 16.0, 16.0) distance   32.3 tol  40.0
PASS  green b only     measured ( 40.0,209.0, 32.0) expected ( 16.0,192.0, 16.0) distance   33.5 tol  40.0
PASS  overlap is green measured ( 40.0,209.0, 32.0) expected ( 16.0,192.0, 16.0) distance   33.5 tol  40.0
PASS  black outside both measured ( 16.0, 16.0, 16.0) expected (  0.0,  0.0,  0.0) distance   27.7 tol  40.0
VERDICT: PASS
$ python3 scripts/scenario-expect.py --judge 09-b2-shot-0506.jpg za-a-over-b.expect.json
FAIL  overlap is red   measured ( 40.0,209.0, 32.0) expected (224.0, 16.0, 16.0) distance  267.1 tol  40.0
VERDICT: FAIL
$ python3 scripts/scenario-expect.py --judge 09-b2-shot-0506.jpg two-planes.expect.json
FAIL  blue bottom plane measured ( 76.0, 28.7, 34.3) expected (  0.0, 32.0,128.0) distance  120.7 tol  40.0
FAIL  red top plane    measured ( 80.4,189.5, 56.5) expected (224.0, 16.0, 16.0) distance  228.9 tol  40.0
VERDICT: FAIL
```

The case (a) order 1 lease picture (`04`): `two-planes` blue 22.3, red 32.3, `VERDICT: PASS`. The restored
desktop (`13` against `00`): centre (127.5, 122.9, 120.0), distance 0.5; both keep-ratio bars (16, 16, 16),
distance 0.0; all three `compare same` at distance 0.0; `VERDICT: PASS` (observed 2026-12-20).

**`plane-alpha-50` picture (`10`).** The region `a at 50% over black` measured (108, 12, 23) against the
expected (112, 8, 8), distance 16.0, PASS. `green b only` passed. The overlap `a at 50% over green`
measured (108, 12, 23), the same as over black, against the expected red/green mix (120, 104, 16),
distance 93.0, FAIL. In that step the green plane did not show through the 50 % plane-alpha red, which
was Cluster0 (149) over Esmart0 (59) on VOP2 (observed 2026-12-20, one picture through the lagging KVM).
The cause was not measured, and it does not bear on coexistence. It is reported to the planner, not
followed up here.

The DSI-1 output has no capture path and, per the KVM resource's registration, no panel. Its evidence is
the harness verdicts and debugfs only. DSI-1 picture: not measured.

## Verdict lines

```text
second sink present: yes (HDMI-A-1 connected, 20 modes, NanoKVM EDID; DSI-1 connected, 1 mode, picture not measured)
kernel: CONFIG_DRM_IGNORE_IOTCL_PERMIT=y (non-master lease creation and modeset allowed)
case (a) order 1, Weston(DSI-1) then harness master(HDMI-A-1): harness FAIL "not DRM master (Resource busy (os error 16))"; Weston unaffected
case (a) order 1 + drm-lease-manager while Weston is master: lease granted; two-planes PASS on HDMI-A-1; KVM two-planes PASS (shot 04)
case (a) order 2, harness master(HDMI-A-1) then Weston(DSI-1): harness two-planes PASS; Weston runs as non-master, DSI-1 enabled, no error
case (b) drm-lease-manager, HDMI-A-1 + DSI-1 leases at once: HDMI two-planes PASS, zorder-alpha PASS, modeset PASS (61/61 before, 6001/6001 after); DSI two-planes PASS, rotate PASS (40000 frames, 0 dropped, 0 missed vblanks)
case (b) KVM picture: zorder-alpha b-over-a VERDICT PASS (shot 09; scene drawn only inside case (b)); other EXPECTs FAIL on it
case (b4) drm-lease-manager first, then Weston(DSI-1): Weston runs as non-master; HDMI lease two-planes PASS
case (c) Weston as lease client: blocked by image (no dlm client, no lease option, no wp_drm_lease_device_v1)
KVM capture: lag 4.4-9 min, irregular; only scene-dated pictures used
board restored: yes (S49weston via display-guard restore; weston master, both outputs enabled; desktop compare PASS)
```

## State after

| Item | State | Compared with before | Tag |
|---|---|---|---|
| Processes I started | Hand-started Westons, drm-lease-manager and every harness stopped by 05:10:58; `clients` table empty before the restore | none before, none after: SAME | observed 2026-12-20 |
| Weston restore | `sh <workdir>/display-guard.sh restore <workdir>/display.state` at 05:11:08: `DISPLAY-GUARD restored init.d/S49weston active`, `guard-exit=0` ([`display-restore.txt`](ok3572-c-coexistence-2026-12-20/session/display-restore.txt)) | — | observed 2026-12-20 |
| Weston processes (ssh, 05:11:24 and 05:22:00) | `/usr/bin/weston` (13168, parent 1), `tee /var/log/weston.log` (13169), `weston-keyboard` (13178), `weston-desktop-shell` (13179) | SAME set; **pids differ** (were 8117/8118/8128/8129), as expected after a restart | observed 2026-12-20 ([`state-after.txt`](ok3572-c-coexistence-2026-12-20/session/state-after.txt), [`state-final-check.txt`](ok3572-c-coexistence-2026-12-20/session/state-final-check.txt)) |
| `weston.log` | Rewritten by S49weston at 13:11:08 board-local: `weston 14.0.2`, `Command line: /usr/bin/weston`, `Entering mirror mode.`, `Output HDMI-A-1 changed to mirror output`, **`Output 'HDMI-A-1' enabled with head(s) HDMI-A-1`**, **`Output 'DSI-1' enabled with head(s) DSI-1`** | SAME outputs and mode; the file is new (S49weston rewrites it on every start) | observed 2026-12-20 |
| DRM master and holders | `HOLDER ... comm=weston`; `clients`: only `weston` (13168), master `y`, on `card0`, `renderD128` and `display-subsystem` | SAME (Weston master), new pid | observed 2026-12-20 |
| Connectors | `DSI-1` connected enabled; `HDMI-A-1` connected enabled, 20 modes; `Writeback-1` connected disabled | SAME | observed 2026-12-20 |
| CRTCs and planes | CRTC 94 and 141 `enable=1 active=1`; plane 59 on vp0 at `1844x1080+38+0`, plane 106 on vp1 at `1024x600`, same fb on both (6573); planes 77, 124, 149, 167, 184, 203 off | SAME layout; fb id differs (6554 before) | observed 2026-12-20 |
| HDMI-A-1 picture | Shot `13` (05:21:52): the factory mirror desktop, compare with the pre-session shot PASS | SAME | observed 2026-12-20 |
| `/tmp` | `.rkaiq_3A`, `dbus`, `fontconfig`, `lighttpd`, `resolv.conf`; the work directory was removed at 05:11:14 | SAME | observed 2026-12-20 |
| Kernel log | 68 new lines, none matching warn/bug/error/fail | +68 lines | observed 2026-12-20 |
| Configuration | No install; no edit of `/etc/xdg/weston/weston.ini`, `/etc/profile.d/weston.sh`, init scripts, udev, seat, DRM or boot files; no module load; no reboot (uptime continuous) | SAME | observed 2026-12-20 |
| Recovery tools | Serial console: connected, not written to. KVM power: not used (its MCP server also failed to connect at session start) | — | observed 2026-12-20 |

## Session files

[`ok3572-c-coexistence-2026-12-20/session/`](ok3572-c-coexistence-2026-12-20/session/) holds the host-side
transcripts (`state-before.txt`, `display-stop-and-probe.txt`, `case-*.txt`, `fence.txt`,
`display-restore.txt`, `state-after.txt`, `state-final-check.txt`, `dmesg-session.txt`) and, under
`board/`, the board's own logs and inputs (harness, Weston and lease-manager logs, the two INI and two TOML
files, `weston.sh`, `weston2.sh`, `case-b.sh`, `state.sh`, `display.state`). Every file was passed through
`scripts/redact-board-log.sh`, which changed none, and then through `scripts/redact-session-logs.sh`.
Omitted for size: the full b3 modeset log (540879 bytes, sha256
`204df030c4f9264c8fc01c66b210e31a2488f8ad151e4e0ed92ae5ad2106a3df`). Its first 40 and last 12 lines are in
`board/harness-b3-hdmi-modeset.log.excerpt.txt`, and the per-commit lines are dropped from
`case-b3-start.txt`. Under `pictures/` are four committed JPEGs, stripped with `scripts/strip-photo-meta.py`
(one APP segment each; pixels unchanged, verdicts reproduce), one `*.judge.txt` per shot (all 14), the
desktop compare outputs, the EXPECT files, and `all-shots.sha256.txt`, which hashes the 14 shots as
captured, before stripping. The other ten JPEGs are not committed. The
dlm logs are empty files, as the lease manager printed nothing with `-v`.

## What remains (not done here)

- A real lease-client compositor (AGL Weston with meta-agl-drm-lease, or a Weston offering
  `wp_drm_lease_device_v1` with a lease client). It is not on this image. Not tried.
- Whether the coexistence seen here also holds on a kernel without `CONFIG_DRM_IGNORE_IOTCL_PERMIT`: not
  measured. The CM4 page says no for an upstream-permission kernel.
- A DSI-1 picture: no capture path; not measured.
- The cause of the KVM lag and of the `plane-alpha-50` overlap result: not measured.
