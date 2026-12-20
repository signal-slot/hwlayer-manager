# OK3572-C WP5-07 preflight (read-only), observed 2026-12-20

Read-only look over ssh at the Forlinx OK3572-C (RK3572, VOP2, Buildroot, no systemd) before the WP5-07
coexistence session. Nothing was started, stopped, installed or edited; no DRM commit, no harness. Raw
redacted output: [`preflight.txt`](preflight.txt) (three passes; pass 1's first "lease" grep also matched
"release", so pass 3 holds the strict grep). Board clock UTC 03:13 on 2026-12-20. Portability evidence
only; it counts toward no milestone (not M1, M2 or M3).

Compared with: `docs/observed/ok3572-c-2026-12-12.md` (12-12) and `docs/wp5-compositor-scout-ok3572-2026-12-19.md`,
`docs/board-regression-ok3572-c-2026-12-19.md` (12-19).

| Fact | Value | Tag | Compared with 2026-12-12 and 2026-12-19 |
|---|---|---|---|
| Weston version, path | `weston 14.0.2`, `/usr/bin/weston` (a 5920-byte launcher; code in `libexec_weston.so`), libweston `libweston-14.so.0.0.2` (ABI 14) | observed 2026-12-20 | SAME as 12-19 (14.0.2) |
| Image, kernel, uptime | Buildroot 2025.02.7, Linux 6.12.58 (build 2026-06-03), up 3 days 20 h (no reboot since 12-16) | observed 2026-12-20 | SAME |
| `weston --help` lease option | Options for drm: `--seat`, `--drm-device`, `--additional-devices`, `--use-pixman`, `--current-mode`, `--continue-without-input`. No `--drm-lease`, no lease or dlm option (0 grep hits) | observed 2026-12-20 | not checked on 12-12 / 12-19 (new) |
| Lease strings | Strict grep (`lease` not part of `release`, plus `dlm`, `drm-lease`) in `/usr/bin/weston`, `drm-backend.so`, `libweston-14.so`, `gl-renderer.so`, `color-lcms.so`: no hit (the one match in `drm-backend.so` is "p**lease**" in a libinput warning text) | observed 2026-12-20 | new |
| Wayland drm-lease protocol | `wp_drm_lease_device_v1`: 0 hits in weston, drm-backend, libweston, libwayland-client, libwayland-server. This is the Wayland protocol a compositor offers to its clients (upstream Weston has it from a later release); it is a different thing from AGL's drm-lease-manager client (`libdlmclient`). Neither is present | observed 2026-12-20 | new |
| libdlmclient / drm-lease-manager on board | `find / -xdev` for `*dlm*`, `*lease*`: only `os-release` files (the perl `Adlm.pl` unicode table of pass 1 is not a DLM file). No `libdlmclient`, no `drm-lease-manager` | observed 2026-12-20 | new |
| drm-backend link | Library names in `drm-backend.so`: libc, libdisplay-info, libdrm, libglapi, libinput, libmali-hook, libmali, libpixman-1, librga, libudev, libwayland-client/-server, libweston-14. No libdlmclient. (`readelf` and `ldd` are absent; names read from `strings`, so a dlopen name or NEEDED order is not shown) | observed 2026-12-20 (strings, not readelf) | new |
| How Weston opens the card | `Trying direct launcher...`, `using /dev/dri/card0`: it opens the node itself, no logind or seatd launcher | observed 2026-12-20 (`weston.log`) | consistent with 12-19 (seatd absent) |
| Backend capabilities in log | `DRM: does not support atomic modesetting`, `does not support GBM modifiers`, `supports Atomic async page flip`; GL `OpenGL ES 3.2` on Mali (Valhall) | observed 2026-12-20 (`weston.log`) | new (12-19 did not list them) |
| Outputs Weston drives | Both: `Output 'HDMI-A-1' enabled` (connector 230, crtc 94, 1920x1080, EDID make/model of the NanoKVM) and `Output 'DSI-1' enabled` (connector 257, crtc 141, 1024x600@56). `Entering mirror mode`, `HDMI-A-1 changed to mirror output`. State: plane 59 (Esmart0) on video_port0 with `crtc-pos=1844x1080+38+0`, plane 106 (Esmart1) on video_port1 `1024x600+0+0`, same 1024x600 fb on both | observed 2026-12-20 | SAME as 12-19 (HDMI-A-1 and DSI-1 both enabled, mirrored). 12-12 saw only DSI-1 connected (no KVM then) |
| `weston.ini` | `[core] backend=drm-backend.so, require-input=false, require-outputs=none, idle-time=0, repaint-window=-1`; `[shell] panel-position=none`; `[keyboard] vt-switching=false`. No `[output]` section, so no per-output restriction; mirror mode comes from the environment (inferred from 12-19 `WESTON_DRM_MIRROR=1`, not re-read today) | observed 2026-12-20 (ini), inferred (mirror source) | SAME as 12-19 |
| Connectors (sysfs) | `DSI-1` connected, enabled, 1 mode, EDID 0 B; `HDMI-A-1` connected, enabled, 20 modes, EDID 256 B (KVM input is the sink); `Writeback-1` connected, disabled, 2 modes, EDID 0 B | observed 2026-12-20 | SAME as 12-19; HDMI-A-1 was disconnected on 12-12 |
| CRTCs and planes (debugfs `state`) | CRTC 94 `video_port0` active, mode 1920x1080@60, `plane_mask=1`; CRTC 141 `video_port1` active, 1024x600@56, `plane_mask=4`. 8 planes: Esmart0 (59), Cursor0 (77), Esmart1 (106), Cursor1 (124), Cluster0 (149), Cluster1 (167), Msmart0 (184), Msmart1 (203); only 59 and 106 carry a fb | observed 2026-12-20 | SAME topology as 12-12 and 12-19 |
| DRM master and holders | `drm-holders.sh` (runs under busybox sh): `HOLDER` pid of `weston` on card0. debugfs `clients`: `weston` is master (`y`) on dev 0; the three nodes `card0`, `renderD128`, `display-subsystem` list `weston` as master. `/proc/*/fd` scan: only `weston` holds `/dev/dri/card0`. `fuser -v` is not supported by busybox (not used). `/dev/dri/card0` is `root:video 0660`, `renderD128` is world-writable | observed 2026-12-20 | SAME holder as 12-12 and 12-19 (weston is master) |
| Weston processes, start | `weston`, `weston-keyboard`, `weston-desktop-shell`, parent pid 1, started by `S49weston` (`/usr/bin/weston 2>&1 \| tee /var/log/weston.log &`; stop = `killall weston`; no seatd script) | observed 2026-12-20 | **differs in pid only**: weston was restarted today (log start 11:09 CST, pids 8117/8128/8129, uptime not reset); 12-19 had pids 2336/2346/2347. Cause not measured (a previous session's restore is the likely one, inferred) |
| Init | Buildroot SysV, no systemd, `S49weston` present, no `systemctl` | observed 2026-12-20 | SAME |

## Reading for the session

- Weston already owns both connectors, in mirror mode, so the HDMI-A-1 KVM shows Weston's picture until
  Weston is stopped or restricted to DSI-1. A hand-started Weston limited to DSI-1 needs its own config
  and `WESTON_DRM_MIRROR` unset (inferred; not tried here). `weston.ini` has no `[output]` section to edit.
- The image's Weston has no atomic modesetting, which matters for any lease on that card (not measured).
- `weston` has no `--drm-device` lease path. Restoring means `/etc/init.d/S49weston start` after a stop.

## Verdict

Weston 14.0.2 on this image cannot be a drm-lease-manager lease client: no lease option, no lease or
`libdlmclient` strings or link, no `wp_drm_lease_device_v1`, no drm-lease-manager on the board, and it opens
`/dev/dri/card0` itself as DRM master (the real-case WP5-07 step (3c) is blocked by the image, observed 2026-12-20).
