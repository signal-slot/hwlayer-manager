# v3d preflight on the reTerminal (CM4, BCM2711, V3D 4.2), observed 2026-12-20

Read-only ssh session, nothing loaded or unloaded, no display client, no
connector forced, no udev/seat change, no file written on the board, no process
left behind. This is portability evidence only; it claims nothing for M1 to M3.
It is the reTerminal counterpart of
[`v3d-preflight-rpi4-2026-12-19.md`](v3d-preflight-rpi4-2026-12-19.md) (same
SoC family) and precedes the first v3d producer run on this board,
[`v3d-producer-run-reterminal-2026-12-20.md`](v3d-producer-run-reterminal-2026-12-20.md).
Earlier fence pages on this board
([`in-fence-reterminal-2026-12-12.md`](in-fence-reterminal-2026-12-12.md),
[`implicit-sync-reterminal-2026-12-12.md`](implicit-sync-reterminal-2026-12-12.md))
found no sw_sync, so their hold scenarios were BLOCKED `no fence source`.

Board `date -u` at the start of the session: `Sun 20 Dec 19:29:11 UTC 2026`.

## Facts

| Item | Value | Tag |
|---|---|---|
| Board | Raspberry Pi Compute Module 4 Rev 1.0 in a Seeed reTerminal (kernel log `Hardware name`) | observed 2026-12-20 |
| `uname -r` | `6.12.47+rpt-rpi-v8` (same as on the 2026-12-12 pages) | observed 2026-12-20 |
| `uname -m` | `aarch64` | observed 2026-12-20 |
| `getconf LONG_BIT` | 64 | observed 2026-12-20 |
| `file /bin/true` | ELF 64-bit aarch64 PIE, interpreter `/lib/ld-linux-aarch64.so.1` (64-bit userland) | observed 2026-12-20 |
| Uptime at the start | 1 day 12 h 40 min; not rebooted for this work | observed 2026-12-20 |
| `/dev/dri` | `card0` (root:video), `card1` (root:video), `renderD128` (root:render), all with ACLs | observed 2026-12-20 |
| `card0` driver link | `bus/platform/drivers/vc4-drm` (vc4, display) | observed 2026-12-20 |
| `card1` driver link | `bus/platform/drivers/v3d` (v3d, 3D GPU) | observed 2026-12-20 |
| `renderD128` driver link | `bus/platform/drivers/v3d` (the v3d render node) | observed 2026-12-20 |
| Card order against the Pi 4 | **reversed**: on the Pi 4 `card0` is v3d and `card1` is vc4; here `card0` is vc4 and `card1` is v3d. The run therefore uses `DEVICE=/dev/dri/card0` | observed 2026-12-20 (Pi 4: observed 2026-12-19 on its page) |
| Login user groups | includes `video` and `render` (and `sudo`) | observed 2026-12-20 |
| Login user opens `renderD128` read-write | yes (python3 `os.open(O_RDWR)` succeeded) | observed 2026-12-20 |
| v3d / vc4 build | both modules: `CONFIG_DRM_V3D=m`, `CONFIG_DRM_VC4=m`; `/sys/module/v3d` and `/sys/module/vc4` exist, v3d `initstate` is `live` | observed 2026-12-20 |
| `DRM_IOCTL_VERSION` on `renderD128` | name `v3d`, version 1.0.0 | observed 2026-12-20 |
| `DRM_CAP_SYNCOBJ` | 1 | observed 2026-12-20 |
| `DRM_CAP_SYNCOBJ_TIMELINE` | 0 | observed 2026-12-20 |
| `/proc/config.gz` | absent | observed 2026-12-20 |
| `/boot/config-$(uname -r)` | present | observed 2026-12-20 |
| `CONFIG_SYNC_FILE` | `y` | observed 2026-12-20 |
| `CONFIG_SW_SYNC` | not set (no sw_sync, as on the 2026-12-12 pages) | observed 2026-12-20 |
| `CONFIG_DRM_VGEM` | not set | observed 2026-12-20 |
| `CONFIG_DMA_SHARED_BUFFER` | `y` | observed 2026-12-20 |
| `CONFIG_DMABUF_HEAPS`, `_SYSTEM`, `_CMA` | `y`; `DMABUF_MOVE_NOTIFY`, `DMABUF_DEBUG`, `DMABUF_SELFTESTS`, `DMABUF_SYSFS_STATS` not set | observed 2026-12-20 |
| `CONFIG_DEBUG_FS` | `y` (`CONFIG_DEBUG_FS_ALLOW_ALL=y`) | observed 2026-12-20 |
| `/sys/kernel/debug` | mode `drwxr-x--- root:sudo`; `dri/0` is vc4, `dri/1` is v3d (`name`: `v3d dev=fec00000.v3d`) | observed 2026-12-20 |
| Connectors (sysfs) | `card0-DSI-1` connected enabled (720x1280, the built-in panel), `card0-HDMI-A-1` connected enabled (1920x1080), `card0-HDMI-A-2` disconnected, `card0-Writeback-1` unknown | observed 2026-12-20 |
| vc4 DRM state (debugfs, read only) | `DSI-1` on CRTC `pixelvalve-1` (720x1280, `enable=1 active=1`), `HDMI-A-1` on `pixelvalve-2` (1920x1080, `enable=1 active=1`); planes 79 and 91 both show the same framebuffer (the fbcon one) | observed 2026-12-20 |
| Display units | boot target `multi-user.target`; `getty@tty1.service` active; the Slint demo launcher unit inactive (and disabled); `fuser` found no process holding `/dev/dri/*` | observed 2026-12-20 |
| gcc, python3 | both present; the capability query used python3 `fcntl.ioctl` | observed 2026-12-20 |

### dmesg v3d lines (before any run)

```
[    5.206956] v3d fec00000.v3d: [drm] Transparent Hugepage support is recommended for optimal performance on this platform!
[    5.228778] [drm] Initialized v3d 1.0.0 for fec00000.v3d on minor 1
```

No `Resetting GPU for hang.` line was in the log at the start (observed
2026-12-20): unlike the Pi 4 rerun, which started with seven pairs from earlier
sessions, this board's log held none. Three other `v3d` matches are `Modules
linked in:` lines of kernel `WARNING` traces that are not v3d warnings: two at
boot (5.25 s, `drm_mode_object_add` and `drm_object_attach_property` from
`drm_connector_set_panel_orientation`, during deferred probe, i.e. the DSI
panel bring-up — inferred from the call chain) and one at monotonic 20660 s in
`__vc4_hvs_stop_channel` (`vc4_hvs.c:1064`) whose `Comm` is `drm-harness`, from
an earlier session on this board, not from this work (observed 2026-12-20 in
the log; its cause is not measured).

## Reading for the v3d producer

- The v3d node is `renderD128` / `card1`; the display driver is vc4 on `card0`.
  Producer (render node) and consumer (vc4 card) are different DRM devices, so
  the fence crosses devices as a sync_file fd (inferred, as on the Pi 4).
- `DRM_CAP_SYNCOBJ=1`: binary syncobjs exist for submit out-sync and export to
  sync_file. `DRM_CAP_SYNCOBJ_TIMELINE=0`: the design must not rely on timeline
  syncobjs on this kernel (read from source: `v3d-producer-design.md`; values
  observed 2026-12-20).
- No sw_sync and no vgem, so a v3d job is the only producer fence source here.
- Kernel 6.12 has no v3d reset counter parameter (read from source:
  `v3d-producer-design.md` §2.3), so the kernel log is the only reset evidence.
- Two connectors are connected (HDMI-A-1 and DSI-1); the harness picks the
  first connected output, which on the 2026-12-12 run was HDMI-A-1 (observed
  2026-12-12 on that page).

## Method

`ssh` read-only commands (`date -u`, `uname`, `getconf`, `file`, `uptime`,
`id`, `ls`, `readlink`, `cat` of sysfs, `grep` of the boot config,
`systemctl get-default` / `is-active`, `sudo dmesg`, `sudo fuser -v`, `sudo
cat` of the vc4 debugfs `state`) plus one python3 script fed over stdin that
opened the render node and issued `DRM_IOCTL_VERSION` and `DRM_IOCTL_GET_CAP`
(`DRM_CAP_SYNCOBJ`, `DRM_CAP_SYNCOBJ_TIMELINE`). No file was written on the
board; `pgrep` afterwards showed no python process.
