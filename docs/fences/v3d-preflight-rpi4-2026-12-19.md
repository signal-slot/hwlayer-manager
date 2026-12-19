# v3d preflight on the Raspberry Pi 4 (observed 2026-12-19)

Read-only ssh session, nothing loaded or unloaded, no display client, no
connector forced, no udev/seat change, no process left behind. This is
portability evidence only; it claims nothing for M1 to M3. It supports the v3d
job-fence source design (`v3d-source.md`, `fence-source-rpi-2026-12-14.md`) and
the earlier finding in `in-fence-rpi4-2026-12-14.md` that this board has no
sw_sync, so a v3d job fence would be the first in-fence it can hold.

## Facts

| Item | Value | Tag |
|---|---|---|
| `uname -r` | `6.12.62+rpt-rpi-v8` | observed 2026-12-19 |
| `uname -m` | `aarch64` | observed 2026-12-19 |
| `getconf LONG_BIT` | 64 | observed 2026-12-19 |
| `file /bin/true` | ELF 64-bit aarch64 PIE, interpreter `/lib/ld-linux-aarch64.so.1` (64-bit userland) | observed 2026-12-19 |
| `/dev/dri` | `card0` (root:video), `card1` (root:video), `renderD128` (root:render), all with ACLs | observed 2026-12-19 |
| `card0` driver link | `bus/platform/drivers/v3d` (v3d, 3D GPU) | observed 2026-12-19 |
| `card1` driver link | `bus/platform/drivers/vc4-drm` (vc4, display) | observed 2026-12-19 |
| `renderD128` driver link | `bus/platform/drivers/v3d` (the v3d render node) | observed 2026-12-19 |
| Login user opens `renderD128` read-write | yes (user is in group `render`; python `os.open(O_RDWR)` succeeded) | observed 2026-12-19 |
| v3d / vc4 build | both modules: `CONFIG_DRM_V3D=m`, `CONFIG_DRM_VC4=m`; `/sys/module/v3d` and `/sys/module/vc4` exist, v3d `initstate` is `live` | observed 2026-12-19 |
| `DRM_IOCTL_VERSION` on `renderD128` | name `v3d`, version 1.0.0 | observed 2026-12-19 |
| `DRM_CAP_SYNCOBJ` | 1 | observed 2026-12-19 |
| `DRM_CAP_SYNCOBJ_TIMELINE` | 0 | observed 2026-12-19 |
| `/proc/config.gz` | absent | observed 2026-12-19 |
| `/boot/config-$(uname -r)` | present | observed 2026-12-19 |
| `CONFIG_SYNC_FILE` | `y` | observed 2026-12-19 |
| `CONFIG_SW_SYNC` | not set (no sw_sync, consistent with the 2026-12-14 page) | observed 2026-12-19 |
| `CONFIG_DRM_VGEM` | not set | observed 2026-12-19 |
| `CONFIG_DMABUF_HEAPS`, `_SYSTEM`, `_CMA` | `y`; no other `CONFIG_DMABUF_*` line matched the grep | observed 2026-12-19 |
| `CONFIG_DEBUG_FS` | `y` (`CONFIG_DEBUG_FS_ALLOW_ALL=y`) | observed 2026-12-19 |
| `/sys/kernel/debug` | mode `drwxr-x--- root:sudo`; the login user is in `sudo`, so it is listable without root (not with a user outside that group) | observed 2026-12-19 |
| gcc, python3 | both present; the capability query used python3 `fcntl.ioctl` | observed 2026-12-19 |

## Reading for the v3d producer

- The v3d node is `renderD128`/`card0`; the display driver is vc4 on `card1`.
  Producer (render node) and consumer (vc4 card) are different DRM devices, so
  the fence must cross devices as a sync_file fd.
- `DRM_CAP_SYNCOBJ=1` means binary syncobjs exist for submit out-sync and
  export to sync_file. `DRM_CAP_SYNCOBJ_TIMELINE=0` means the design must not
  rely on timeline syncobjs on this kernel.
- No sw_sync and no vgem, so a v3d job is the only producer fence source here.
- v3d is a module that is already live; nothing was loaded for this check.

## Method

`ssh` read-only commands (`uname`, `getconf`, `file`, `ls`, `readlink`, `grep`
of the boot config) plus one python3 script fed over stdin that opened the
render node and issued `DRM_IOCTL_VERSION` and `DRM_IOCTL_GET_CAP` twice. No
file was written on the board; `pgrep` afterwards showed no python process.
