# v3d preflight on the Raspberry Pi 5 (observed 2026-12-19)

Read-only session on the Raspberry Pi 5 (BCM2712, V3D 7.1) that the planned
v3d job-fence source must match. Nothing was loaded or unloaded, no display
client was started, no connector was forced, no udev or seat setting was
touched, no scenario was run, and no process was left on the board. One tiny
C program (DRM_IOCTL_VERSION and DRM_IOCTL_GET_CAP only) was compiled with the
board's gcc in the temporary directory, run on two nodes, and deleted.

**Portability evidence only. This page claims nothing for M1 to M3.**

## Kernel (observed 2026-12-19)

| fact | value |
| --- | --- |
| `uname -r` | `6.18.50+rpt-rpi-2712` |
| `uname -m` | `aarch64` |
| config file | `/boot/config-6.18.50+rpt-rpi-2712` (no `/proc/config.gz`) |

Note: this is 6.18.50, not the 6.18 generic label used elsewhere; the v3d
source reading should be pinned at the Raspberry Pi `rpt` 6.18.y tree.

## DRM nodes (observed 2026-12-19)

| node | mode, owner:group | driver link | role |
| --- | --- | --- | --- |
| `/dev/dri/card0` | `crw-rw----` root:video | `v3d` | v3d primary node |
| `/dev/dri/card1` | `crw-rw----` root:video | `vc4-drm` | display (vc4, HDMI) |
| `/dev/dri/renderD128` | `crw-rw----` root:render | `v3d` | v3d render node |

The v3d platform device is the V3D block at the `1002000000.v3d` address
(from `/sys/class/drm/card0/device`). Node numbering is by probe order; match
by the driver link, not by number.

## Access (observed 2026-12-19)

- The login user is in the `render` and `video` groups (also `sudo`, `adm` and others),
  so it opens `renderD128` and `card1` read-write without root. Both opens
  succeeded in the query below.
- `/sys/kernel/debug` is `drwxr-x--- root:sudo`; the login user is in `sudo`, so it
  lists the directory without sudo (entries such as `dri` and `dma_buf`
  seen). Not read further; nothing was changed.

## v3d module (observed 2026-12-19)

- `CONFIG_DRM_V3D=m`: a loadable module, already live: `/sys/module/v3d`
  exists, `initstate` is `live`, parameters directory has `debug_mmu`.
- `modinfo` is not installed on the board. `vc4` is also a module
  (`CONFIG_DRM_VC4=m`) and live.

## Fence-related config (observed 2026-12-19)

```
CONFIG_SYNC_FILE=y
# CONFIG_SW_SYNC is not set
# CONFIG_DRM_VGEM is not set
CONFIG_DRM_V3D=m
CONFIG_DRM_VC4=m
CONFIG_DRM_SCHED=m
CONFIG_DMA_SHARED_BUFFER=y
CONFIG_UDMABUF=y
CONFIG_DMABUF_HEAPS=y
CONFIG_DMABUF_HEAPS_SYSTEM=y
CONFIG_DMABUF_HEAPS_CMA=y
# CONFIG_DMABUF_MOVE_NOTIFY is not set
# CONFIG_DMABUF_DEBUG is not set
# CONFIG_DMABUF_SELFTESTS is not set
# CONFIG_DMABUF_SYSFS_STATS is not set
```

Consequences: there is no sw_sync timeline and no vgem on this kernel, so a
real v3d job fence is the only producer fence available here.

## DRM query (observed 2026-12-19)

DRM_IOCTL_VERSION and DRM_IOCTL_GET_CAP. The existing `drm-harness
fence-caps` subcommand was not used: it needs a display device and cross
building, and the raw query is smaller.

```
/dev/dri/renderD128: version 1.0.0 name=v3d desc=Broadcom V3D graphics
  cap SYNCOBJ=1
  cap SYNCOBJ_TIMELINE=0
/dev/dri/card1:      version 0.0.0 name=vc4 desc=Broadcom VC4 graphics
  cap SYNCOBJ=0
  cap SYNCOBJ_TIMELINE=0
```

So v3d offers binary syncobjs (job in-fence and out-fence via `drm_syncobj`,
exportable as sync_file) but no timeline syncobjs. The vc4 display node
reports no syncobj; the display-side wait on IN_FENCE_FD is a plane property
and does not depend on this cap.

## Hand-off for the v3d source

- Use `renderD128` (driver link `v3d`), found by driver name.
- Submit with the binary-syncobj `DRM_IOCTL_V3D_SUBMIT_CL` out_sync; export with
  `DRM_IOCTL_SYNCOBJ_HANDLE_TO_FD` (sync_file flag). Do not rely on timeline.
- Bounded, no sw_sync fallback on this board.
