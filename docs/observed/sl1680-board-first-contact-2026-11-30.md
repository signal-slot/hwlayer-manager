# SL1680 (Luna): board first contact over ssh, observe-only, 2026-11-30

**Scope.** SL1680 (Synaptics) is **not listed in SoW §5.4**. This page counts toward **none of M1, M2 or M3**. It ticks no item of the
porting checklist. It answers open questions Q3-Q9 of `docs/sl1680-sow54-readiness.md` §3 and makes no backend decision.

Session A, observe-only: nothing was stopped, started, reconfigured, installed or written; no reboot; no DRM client was run. All reads
were `cat`/`ls`/`ps`/`systemctl`/`docker inspect`/`docker ps`. The login user is in the `sudo` group and `sudo -n` worked, so read-only
debugfs and `dmesg` were read through it (observed (2026-11-30, ssh)). Host names, addresses, user names and the Mapbox token env value are
left out of this page; no raw-log directory is committed (the raw output carried the host name and a token variable).

## Answers

| Q | Question | Answer |
|---|---|---|
| Q3 | Kernel and BSP version | Linux 6.12.11 `#1-Torizon SMP PREEMPT`, built Wed Jan 28 15:00:51 UTC 2026, aarch64 (observed (2026-11-30, ssh)). Common Torizon OS 7.7.0-devel-20260710+build.207 (scarthgap), variant Docker, `/etc/version` = 20260710130228 (observed (2026-11-30, ssh)). No `/etc/astra*` file (observed (2026-11-30, ssh)). The Synaptics vendor tree is not named on the board; its relation to the Astra commit cited in `docs/sl1680-display-source.md` is open. |
| Q4 | Bound DRM driver; CRTC, plane, connector counts | Two DRM devices. `card0` is the display device `soc:drm`, driver `synaptics` (platform driver link `bus/platform/drivers/synaptics`; debugfs `name` = `synaptics dev=soc:drm`; module `syna_drm`, used by 5 modules incl. `vpu`, `isp_be`) (observed (2026-11-30, ssh)). `card1`/`renderD128` is the GPU `f7980000.gpu`, driver `pvrsrvkm` (observed (2026-11-30, ssh)). `card0` has **2 CRTCs** (crtc-0 and crtc-1), **3 planes** named `PLANE_MAIN` (id 32), `PLANE_PIP` (id 37), `PLANE_GFX1` (id 40), and **2 connectors**, `HDMI-A-1` (connected, enabled) and `DSI-1` (disconnected), 2 encoders (observed (2026-11-30, ssh), from `/sys/kernel/debug/dri/0/state`). `dmesg` drm/syna/vpp lines: none left (ring buffer of 1760 lines holds only Wi-Fi errors; `journalctl -k` also empty for these words), so bring-up messages are not readable (not readable, 2026-11-30). The planes' possible_crtcs, types and format lists are not in debugfs state: open (needs modetest or a libdrm client). |
| Q5 | `modetest -p` | `modetest` is **not installed** on the host OS (`command -v modetest`: nothing; no `*drm*`/`*kms*` binary in `/usr/bin`) (observed (2026-11-30, ssh)). Not run, nothing installed. Open for session B, which would need a cross-built tool under `/tmp`. Host images present on the board: `torizon/weston-sl1680:4`, `torizon/debian-sl1680:4`, `torizon/wayland-base-sl1680:4`, `keyhole-gfx:dev` and others (observed (2026-11-30, ssh)); whether any holds libdrm-tests was not checked, since running a container was out of scope. |
| Q6 | zpos and alpha property ranges | **Open.** debugfs state shows `normalized-zpos=0` on all three planes and `rotation=1`, `color-encoding=ITU-R BT.601 YCbCr`, `color-range=YCbCr limited range`; no `alpha` or `pixel blend mode` line appears in the plane state (observed (2026-11-30, ssh)). Property ranges (min/max, immutable flag) need `modetest -p` or a libdrm query: not readable here. The state showing zpos 0 on all three planes suggests zpos is not (yet) distinct per plane (inferred, weak). |
| Q8 | Framebuffer memory | `CmaTotal` 512000 kB, `CmaFree` 451212 kB at the time of reading; `MemTotal` 3457216 kB (observed (2026-11-30, ssh)). Kernel command line carries `cma=524288000@1556086784` (observed (2026-11-30, ssh)). `/dev/dma_heap` has 8 char nodes, all root-only 0600: `CMA-CUST-reserved`, `NonSecure-NC`, `Secure`, `reserved`, `system`, `system-cust-uncached`, `system_cust` (observed (2026-11-30, ssh)). Other nodes: `/dev/synap` (misc 10:119), `/dev/syna-isp`, `/dev/fb0` (group video), `/dev/dri/card0`,`card1` (root:video 0660), `renderD128` (0666). No `ion`, `ump` or `vpp` node (observed (2026-11-30, ssh)). `/sys/kernel/debug/dma_buf/bufinfo` is readable with sudo and lists `system_cust` exporters attached to the NPU (`f7bc0000.npu`) (observed (2026-11-30, ssh)). The scanout framebuffer is XR24 (XRGB8888), 1920x1080, pitch 7680, 8294400 bytes, a GEM object that is not imported (so not a dma-buf), allocated by the Qt render thread (observed (2026-11-30, ssh)). |
| Q9 | Who owns the screen, how started, how stopped | See below. Short: **not Weston and not a systemd unit**. A Docker container `keyhole` (image `keyhole-qmg:dev`) runs a Qt eglfs/KMS application as root and is DRM master of `card0` (observed (2026-11-30, ssh)). |

## Q9 detail

- DRM master: debugfs `clients` lists one client, command `keyhole`, pid 141221, master `y`, authenticated `y` (observed (2026-11-30, ssh)). `fuser` shows the same pid on `/dev/dri/card0`; nothing on `card1`; `/dev/fb0` has no holder (observed (2026-11-30, ssh)).
- Platform: Qt eglfs with `QT_QPA_EGLFS_INTEGRATION=eglfs_kms`, `QT_QPA_EGLFS_KMS_ATOMIC=1` and a `kms.json` config; no Weston and no Wayland compositor is running (observed (2026-11-30, ssh)). The scanout plane is `PLANE_GFX1` on crtc-0 and `PLANE_MAIN`/`PLANE_PIP` are idle with no CRTC (observed (2026-11-30, ssh)). The atomic path is therefore already in use by Qt on this driver (observed (2026-11-30, ssh)).
- Start: the container was started by the owner's own script `~/keyhole/app/run-luna.sh` (a `docker run -d --name keyhole --restart=no ...` with `-v /dev:/dev`, device cgroup rules for `c 226:*`, `c 13:*`, `c 10:119`, `-v ~/keyhole:/k`). `docker inspect` shows restart policy `no`, not privileged, network `none`, started 2026-11-30 06:59 UTC, `Up` 36-37 minutes during this session (observed (2026-11-30, ssh)). That script is the owner's work file, not a project artefact.
- Systemd: no unit owns the screen. `systemctl list-unit-files` shows no weston/cog/kiosk/display unit. The only related unit is a transient `keyhole-soak.service` (runs a logger script that polls `docker ps` every minute and exits with a line "keyhole stopped" once the container is gone); nothing depends on it (observed (2026-11-30, ssh)). Other running services are generic (avahi, docker, NetworkManager, tailscale container, getty on tty1 and the serial line, fan control).
- Since `restart=no`, stopping the container will not bring it back by itself (observed (2026-11-30, ssh)).
- Further caveat: the application is a long demo with its own state and a 1 h-scale soak record; stopping it ends the soak run recorded in the owner's log. The Mapbox token comes from the environment of whoever runs `run-luna.sh`; it is not stored in any file here and was **not** read by this session. Restoring with `run-luna.sh` needs that variable set by the owner (it is `docker rm`'d and recreated, so the old container's env is lost). A restore through plain `docker start keyhole` avoids this, as long as the container is only **stopped**, not removed.

## For session B

Display client: container `keyhole` (Qt eglfs_kms, DRM master of `card0`).

Commands session B would use. **Not run in session A.**

```
# stop (on the board, as the login user; the user is in the docker group)
docker stop keyhole
# confirm the master is free
sudo -n cat /sys/kernel/debug/dri/0/clients     # no keyhole line
# restore: restart the SAME container, with its stored env and args (do NOT docker rm / run-luna.sh)
docker start keyhole
docker ps --format '{{.Names}} {{.Status}}'      # keyhole Up
sudo -n cat /sys/kernel/debug/dri/0/clients     # keyhole, master y
```

Caveats for B: (1) `docker stop` ends the soak logger's loop (`keyhole-soak.service` ends by itself; B should not restart it, it is the owner's); (2) the Qt app will set its own mode on restart, so B should leave the HDMI sink as found (1920x1080@60); (3) check on the KVM (3 screenshots, last one) or by `ps` that the app is back; (4) the lease text says the container `tailscale` must never be stopped; the commands above touch only `keyhole`; (5) neither `docker stop` nor `docker start` was exercised on this board in session A, so "restorable" is inferred from the container configuration (restart policy `no`, devices through bind mounts and cgroup rules, which `docker start` keeps), not observed.

STOP-RESTORE: documented (container `keyhole`: `docker stop keyhole` / `docker start keyhole`; inferred from `docker inspect`, not exercised in session A)

## Other facts for session B

- Login user is not root; `sudo -n` works (observed (2026-11-30, ssh)). That contradicts the lease text which says sudo needs a password; the lease text may be out of date. Session B should not rely on it beyond read-only debugfs.
- Architecture aarch64; `/tmp` is tmpfs, 1.7 GB free (observed (2026-11-30, ssh)). Static aarch64 binaries can run (inferred). The root is a read-only OSTree system; no `modetest`, no compiler checked.
- debugfs is readable only via sudo (`/sys/kernel/debug/dri/0/{state,clients,framebuffer}`); useful as the read-only verification channel for A1-A6.
- EDID: `/sys/class/drm/card0-HDMI-A-1/edid` is 256 bytes; modes listed: 1920x1080 (three entries), 1280x720 (two entries) (observed (2026-11-30, ssh)). The active mode is 1920x1080 at 60 Hz, 148500 kHz (observed (2026-11-30, ssh)).
- A DRM client that opens `card0` while `keyhole` is master cannot take master; it has to wait for the stop above. The render node `renderD128` (GPU) is world-writable and does not carry KMS.

## Board left untouched

- Process list before/after: `keyhole` pid 141221 present at both reads, container `keyhole` `Up 36 minutes` then `Up 37 minutes`, debugfs client list identical (observed (2026-11-30, ssh)).
- KVM screenshots (observed (2026-11-30, KVM)): **one** screenshot before and **one** after (not three each; the stale-frame rule of `docs/kvm-capture-compare.md` was therefore not applied here), 1920x1080. Both show the same application full screen. The content differs (first a hill-shade map without candidate, then a town map with a QR code and a candidate card): the application runs a self-driven tour, and the pid and container uptime show it was not restarted. The mouse pointer moved between the two frames without input from this session (the KVM tools for mouse and keys were not called).
- No file written on the board, no package, no service or container change, no reboot.

## Open after this session

- Plane formats, types, possible_crtcs and the zpos/alpha property ranges (Q5, Q6): need a libdrm query, session B.
- Kernel DRM bring-up messages: ring buffer rolled over; would need a boot log.
- Whether `docker stop`/`start` restores the screen cleanly: to be shown at the start of session B and reported there.
