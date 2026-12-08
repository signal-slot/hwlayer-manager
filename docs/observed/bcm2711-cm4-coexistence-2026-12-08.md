# BCM2711 (reTerminal CM4): WP5-07 coexistence trial, rerun of 2026-12-08

Date: 2026-12-08. Rows tagged **observed 2026-12-08** were measured on the Seeed reTerminal (Raspberry Pi
Compute Module 4, BCM2711, vc4) over ssh on that date (board clock UTC 14:38 to 14:44). This record answers
WP5-07 in `docs/open-issues.md` and W5-10 in `docs/wp5-gap-analysis.md` for this board: can a compositor own
one connector of vc4 while AGL drm-lease-manager leases the other connector to this repository's harness
(`tools/drm-harness`). It repeats the trial of 2026-11-28, whose staging record was folded into
`docs/platform-capabilities.md` (BCM2711 section, row "Coexistence with a compositor") and then deleted
(readable at commit `46abe0c7`). It is portability evidence on a Raspberry Pi CM4 only. It says nothing about
the i.MX95, Weston or M1, and counts toward no milestone.

## Verdict

**Blocked by hardware/image for the case WP5-07 asks for** (observed 2026-12-08). The hardware has two live
sinks (DSI-1 panel and HDMI-A-1), so it is the image that blocks it. Its only compositor, the Slint launcher in
`/opt/slint-demo`, opens `/dev/dri/card0` itself and is not a drm-lease-manager client. On one card only one
process can be DRM master, and both the compositor and drm-lease-manager need to be:

- Compositor first: drm-lease-manager starts, but `drmModeCreateLease` fails with `Permission denied` and the
  harness's lease request is refused (observed 2026-12-08).
- drm-lease-manager first: the compositor starts, then exits with `Error presenting framebuffer on screen:
  Permission denied (os error 13)` (observed 2026-12-08).

What does run is the lease side alone (observed 2026-12-08). With drm-lease-manager as master it granted an
HDMI-A-1 lease and a DSI-1 lease, and two harness instances ran at the same time: `modeset` PASS on HDMI-A-1
(2000 of 2000 commits latched after the switch) and `two-planes` PASS on DSI-1. **The second harness on DSI-1
stands in for a compositor. It is not a compositor.** So WP5-07 is not done on this board. The result matches
2026-11-28.

To run the WP5-07 case, the compositor would have to be a lease client itself, as AGL's Weston with
meta-agl-drm-lease is (inferred, from `docs/weston-imx-lease.md` and `docs/agl-drm-lease-patches-source.md`). The
image has no such compositor, and installing one is outside this item (no package installs on the board).

## Probe before the trial (read-only)

| Item | Value | Tag |
|---|---|---|
| Image, kernel | Debian GNU/Linux 13 (trixie) arm64 (Raspberry Pi OS), kernel `6.12.47+rpt-rpi-v8`; `card0` = vc4 | observed 2026-12-08 |
| Connectors (sysfs `status`, `enabled`, mode count, EDID bytes) | `DSI-1` connected, enabled, 1 mode, no EDID; `HDMI-A-1` connected, enabled, 20 modes, EDID 256 bytes (the NanoKVM's input is the sink); `HDMI-A-2` disconnected, disabled; `Writeback-1` unknown, disabled | observed 2026-12-08 |
| CRTCs before | CRTC 90 (`pixelvalve-1`) → DSI-1, `720x1280` 60 Hz, `plane_mask=4` (plane 79 on `[fbcon]`); CRTC 102 (`pixelvalve-2`) → HDMI-A-1, **`1920x1080` 60 Hz** (on 2026-11-28 fbcon held 640x480@75 here), `plane_mask=8` (plane 91 on `[fbcon]`); other CRTCs off; `hvs_underrun` 0 | observed 2026-12-08 |
| DRM master and display clients before | Nobody: `fuser -v /dev/dri/*` empty; no compositor, launcher, drm-lease-manager or harness process. `slint-launcher.service` inactive and disabled, `lightdm.service` inactive, default target `multi-user.target`. tty1 has a getty login shell and no display client | observed 2026-12-08 |
| Compositors on the image | `/opt/slint-demo/launcher` (unit description "Slint demo launcher, a Wayland compositor written with Slint"; it reads `SLINT_DRM_OUTPUT` and opens `/dev/dri/` itself). `weston`, `drm-lease-manager`, `modetest`: not on `PATH`; `kmstest` is | observed 2026-12-08 |
| drm-lease-manager on the board | Not installed; cross-built on the host and copied to `/tmp` (below) | observed 2026-12-08 |
| Plane topology (`probe` example from this tree, run once with sudo) | output 0 = CRTC 102 (1920x1080), primary 91, cursor 688; output 1 = CRTC 90 (720x1280), primary 79, cursor 677; overlays 127 … 248 reach both (`0b11`); `dropped_reachable=259,270,281,292` (the `MAX_PLANES` cap) | observed 2026-12-08 |

## Build and set-up

| Item | Value | Tag |
|---|---|---|
| Harness and probe | `scripts/cross-aarch64.sh` (no arguments) at main `865c6331`: `drm-harness` and `probe`, static aarch64 musl ELF | observed 2026-12-08 (host build) |
| drm-lease-manager | `bash scripts/build-dlm-aarch64.sh <deps dir>`, zig route (`zig cc -target aarch64-linux-musl`), pins as in `docs/dlm-aarch64.md`: drm-lease-manager `68c48758c46d93c8e83abb2fb1ec168fa13d1a53`, libdrm `25dec5b91fe4d2638787d033a0b22b6c1dc145e0`, tomlc99 `62ce93ceb713dc49909d0fef1411f9d37bef83f2`. Exit 0; `drm-lease-manager` and `dlm-client-test` statically linked aarch64. Host tools fetched without root into the dependency cache: zig 0.13.0, meson 1.6.1, ninja 1.12.1, `file` 5.45 | observed 2026-12-08 (host build) |
| On the board | Everything in `/tmp/cx`: the three binaries, two TOML files, `run.sh`, logs, `DLM_RUNTIME_PATH=/tmp/cx/dlm`, the launcher's `XDG_RUNTIME_DIR=/tmp/cx/xdg`. No package installed; no unit, `config.txt`, udev, seat, DRM or boot change | observed 2026-12-08 |
| Compositor command (by hand as the normal user, not via the unit) | `XDG_RUNTIME_DIR=/tmp/cx/xdg SLINT_BACKEND=linuxkms-skia-opengl SLINT_KMS_ROTATION=90 SLINT_DRM_OUTPUT=DSI-1 /opt/slint-demo/launcher` | observed 2026-12-08 |
| Lease manager command | `sudo env DLM_RUNTIME_PATH=/tmp/cx/dlm /tmp/cx/drm-lease-manager --config <toml> -v -u /dev/dri/card0` | observed 2026-12-08 |
| Harness command | `sudo env DLM_RUNTIME_PATH=/tmp/cx/dlm ./drm-harness --source dlm --lease <name> --seconds <n> <scenario>` | observed 2026-12-08 |

drm-lease-manager runs as root, so its sockets are root-only. A first pass ran the harness as the normal user,
and every lease request failed at `connect: Permission denied (os error 13)` before reaching the lease
manager (observed 2026-12-08, 14:42Z). That pass tells nothing about coexistence. The pass recorded below
(14:43:07Z to 14:44:03Z) ran the harness with sudo.

Lease configuration for order 2 (`dlm.toml`). Order 1 used only the `hdmi` lease and its plane list. The
overlay sets are disjoint because the kernel does not lease one object to two lessees (inferred). The plane
IDs come from the probe above.

```toml
[[lease]]
name = "hdmi"
connectors = ["HDMI-A-1"]

[[lease]]
name = "dsi"
connectors = ["DSI-1"]

[HDMI-A-1]
planes = [91, 237, 248]

[DSI-1]
planes = [79, 127, 138]
```

## Order 1: compositor on DSI-1 first, then drm-lease-manager for HDMI-A-1

| Item | Value | Tag |
|---|---|---|
| Compositor on DSI-1 | Started: `Using Skia OpenGL renderer`, `Rendering at 720x1280 with 90 rotation_degrees rotation`, `Clients can use GPU buffers`. `fuser`: the launcher alone holds `card0`. debugfs: plane 79 on `pixelvalve-1` `allocated by = launcher`; plane 91 on HDMI still `[fbcon]` | observed 2026-12-08 |
| drm-lease-manager | Starts; socket `/tmp/cx/dlm/hdmi` and `hdmi.lock` created; `fuser` shows launcher and drm-lease-manager on `card0` | observed 2026-12-08 |
| Harness `--lease hdmi --seconds 10 two-planes` | Exit 1, log below | observed 2026-12-08 |
| Cause | The compositor became DRM master by opening `card0` first; a non-master descriptor may not create a lease | inferred (the EACCES and the drm-lease-manager source at the pin above) |

```text
--- drm-lease-manager
ERROR: drmModeCreateLease failed on lease hdmi: Permission denied
ERROR: Can't fulfill lease request: lease=hdmi
--- harness
error scenario=two-planes message="open /tmp/cx/dlm/hdmi: lease refused: the lease manager closed the connection"
VERDICT two-planes FAIL open /tmp/cx/dlm/hdmi: lease refused: the lease manager closed the connection
```

After order 1 the launcher and drm-lease-manager were stopped. Planes 79 and 91 were back on `[fbcon]`
(observed 2026-12-08, 14:43:18Z).

## Order 2: drm-lease-manager first, then the clients

| Item | Value | Tag |
|---|---|---|
| drm-lease-manager | Alone on `card0`; sockets `dsi`, `hdmi` (and `.lock`). With `-v` its log has only `Enable universal plean mode.` (sic); grants are not logged | observed 2026-12-08 |
| Harness on HDMI-A-1: `--lease hdmi --seconds 40 modeset` | Lease granted; the engine sees output 102 / HDMI-A-1 and only planes 91, 237, 248. Switch 1920x1080@60 → 1920x1080@50 in `commit_us=49280`, 61 of 61 commits latched before, **2000 of 2000 after**, 1920x1080@60 restored (`commit_us=50582`). Exit 0 | observed 2026-12-08 |
| Compositor started 4 s later, pinned to DSI-1 | Exits by itself (`launcher alive: no` after 6 s): `Error: Error presenting framebuffer on screen: Permission denied (os error 13)`. The HDMI harness kept running | observed 2026-12-08 |
| Stand-in for the compositor, **not a compositor**: second harness, `--lease dsi --seconds 20 two-planes` | Lease granted; the engine sees output 90 / DSI-1 and only planes 79, 127, 138; planes 79 + 127 committed (`commit_us=33929`); held 20 s. Exit 0 | observed 2026-12-08 |
| Both lease clients at once (14:43:39Z) | `fuser`: drm-lease-manager and two `drm-harness` on `card0`. debugfs: planes 79 and 127 on `pixelvalve-1`, planes 91 and 237 on `pixelvalve-2`, all `allocated by = drm-harness` | observed 2026-12-08 |
| HDMI picture | **No capture.** This turn had no KVM capture (the capture tool did not connect), so no picture of HDMI-A-1 or DSI-1 exists. Evidence is the harness verdicts and the debugfs state | observed 2026-12-08 (state only) |
| Underruns, kernel log | `hvs_underrun` 0 before, during and after; no new `dmesg` lines during the run | observed 2026-12-08 |

```text
--- harness, HDMI-A-1 lease
lease route=drm-lease-manager socket=/tmp/cx/dlm/hdmi
output index=0 id=102 connector=HDMI-A-1 width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500 selected=yes
plan step=modeset-before layers=2 assigned=2 planes=91,237
modeset step=switch mode=1920x1080@50 mode_name=1920x1080 commit_us=49280 result=ok crtc_mode=1920x1080@50
modeset_result from=1920x1080@60 to=1920x1080@50 refused=- before_commits=61 before_latched=61 switch_us=49280 after_commits=2000 after_latched=2000 restored=1920x1080@60
VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 61 commits latched before, 2000 after the switch; 1920x1080@60 restored
--- compositor started while drm-lease-manager is master
Using Skia OpenGL renderer
Rendering at 720x1280 with 90 rotation_degrees rotation
Error: Error presenting framebuffer on screen: Permission denied (os error 13)
--- harness, DSI-1 lease (stand-in, not a compositor)
lease route=drm-lease-manager socket=/tmp/cx/dlm/dsi
output index=0 id=90 connector=DSI-1 width=720 height=1280 refresh_mhz=60000 mode=720x1280 vrefresh=60 clock_khz=62712 selected=yes
plan step=two-planes layers=2 assigned=2 planes=79,127
commit step=two-planes submission=1 validate_us=120 commit_us=33929 latency_us=33941
VERDICT two-planes PASS 2 buffers on planes 79,127 (bottom,top)
```

## Verdict lines

```text
second sink present: yes (HDMI-A-1 connected, EDID 256 bytes, besides DSI-1)
compositor on one connector + lease of the other to the harness: blocked by image (the only compositor is not a drm-lease-manager client; one DRM master per card)
lease granted: yes when drm-lease-manager is master (HDMI-A-1 and DSI-1); no (drmModeCreateLease EACCES) while the compositor is master
harness on leased output: modeset PASS on HDMI-A-1 (2000/2000 latched), two-planes PASS on DSI-1 (a harness stand-in, not a compositor)
KVM capture: not taken
board restored: yes
```

## State after

| Item | State | Tag |
|---|---|---|
| Processes | Launcher, drm-lease-manager and both harnesses stopped; no such process left; `fuser -v /dev/dri/*` empty | observed 2026-12-08 |
| Display | CRTC 90 `720x1280` 60 Hz `plane_mask=4`, CRTC 102 `1920x1080` 60 Hz `plane_mask=8`; planes 79 and 91 back on `[fbcon]`, overlays off, as before; `hvs_underrun` 0 | observed 2026-12-08 |
| Compositor / display client | None running before, none running after. The launcher ran only by hand inside the trial; `slint-launcher.service` inactive and disabled and `lightdm.service` inactive, as found | observed 2026-12-08 |
| `/tmp` | `/tmp/cx` removed; only the systemd-private directories remain, as before | observed 2026-12-08 |
| Configuration | No install, `config.txt`, overlay, boot chain, udev, seat or DRM change; no module load; no reboot | observed 2026-12-08 |

## What remains (not done here)

- A real compositor as a lease client: either a compositor with drm-lease-manager support (AGL's Weston with
  meta-agl-drm-lease), or the launcher's own Wayland DRM lease (`wp_drm_lease_device_v1`, its strings name
  smithay's `drm_lease` module per the 2026-11-28 probe) with a Wayland lease client. Neither is on this image
  or in this repository; not tried.
- Pictures of either output: not captured in this run.
