# WP5 compositor scout: OK3572-C (RK3572, VOP2), 2026-12-19

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Read-only look over ssh as root. Nothing was started, stopped, installed or edited; no DRM commit, no harness run. Raw output (redacted with `scripts/redact-board-log.sh`): `wp5-compositor-scout-ok3572-2026-12-19.txt`.

**Verdict: Weston 14.0.2 running (started by init script `/etc/init.d/S49weston`; no systemd manager on the image: no systemctl, only an empty-looking `/usr/lib/systemd/user`).**

## Findings

| Question | Observed 2026-12-19 |
|---|---|
| OS | Buildroot 2025.02.7 (`ID=buildroot`), Forlinx OK3572-Linux build 2026-06-03 |
| `weston --version` | `weston 14.0.2` (`/usr/bin/weston`, libweston-14) |
| Units | No systemd (`systemctl` absent, no `/etc/systemd/system`). SysV init scripts: `S49weston` (starts `/usr/bin/weston 2>&1 \| tee /var/log/weston.log`, stop = `killall weston`), `S99chromium-wayland.sh` (only creates dummy video nodes). No seatd script. |
| Compositor running | Yes: `weston` plus children `weston-keyboard` and `weston-desktop-shell`, all started at boot. drm-backend, `/etc/xdg/weston/weston.ini` (`panel-position=none`, `idle-time=0`) |
| weston-* clients | `weston-terminal`, `weston-calibrator`, `weston-touch-calibrator`, `weston-screenshooter`, `weston-debug`; also `wayland-info`, `glmark2-es2-wayland`, `glmark2-es2-drm`, `modetest`, `drmdevice` |
| Holder of /dev/dri | `/dev/dri/card0` is held open by `weston` (DRM master). renderD128 is world-accessible |
| debugfs | `/sys/kernel/debug/dri/0/state` readable as root (no sudo needed); also `summary`, `framebuffer`, `clients` |

## Plane list from `/sys/kernel/debug/dri/0/state`

Two CRTCs: video_port0 (HDMI-A-1, 1920x1080@60) and video_port1 (a 1024x600 output; its connector is not in the first 150 lines read, DSI-1 by name). Eight planes:

| Plane | CRTC | Assignment now |
|---|---|---|
| Esmart0-win0 | video_port0 | fb 1024x600 XR24, scaled to 1844x1080+38+0 (zpos 0) |
| Esmart1-win0 | video_port1 | same fb, 1024x600+0+0 (zpos 0) |
| Cluster0-win0, Cluster1-win0, Msmart0-win0, Msmart1-win0 | none | unused |
| Cursor0, Cursor1 | none | unused |

Weston currently uses one primary-style plane per output (the shell desktop only); every fb is "allocated by = weston".

## Notes for the planner

- This is the first board on the farm with a real Weston installed and startable. The trial's "stop Weston, put back as found" step maps to `/etc/init.d/S49weston stop|start` (stop is `killall weston`; start re-runs `tee` to `/var/log/weston.log`, no unit file). Weston prints no debug-scope output unless started with `--debug` or `WESTON_DEBUG`, which was not checked.
- Two outputs are active (HDMI and a 1024x600 panel); the trial must say which output a scene targets.
- Unit/process state at start and at end of the look is identical (below). Weston pid 2336 with children 2346 and 2347 both times.

## Unit states, start and end

Start and end both: `S49weston` present, weston running (pid 2336), seatd absent, no systemd. See the end-of-look recheck in the .txt.
