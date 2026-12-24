# Kernel versions of the fence pieces

This table gives the first mainline Linux release that contains each piece
the fence design in [`../sync-fences.md`](../sync-fences.md) relies on. A
second table sets those releases against the kernels named in the recorded
probes. All of it comes from reading on the host. Nothing here ran on a board
or on vkms, so the doc makes no hardware claim and claims none of M1 to M3.

## How the rows were obtained

The rows were read from source on 2026-11-29. Each introducing commit was
looked up on its `torvalds/linux` commit page on GitHub, which gives the
subject. Its `branch_commits` page lists every tag that contains the commit,
and the lowest of those tags is taken. "First version" is that release: its
`-rc1` is the lowest tag, so the final release contains the commit too. No
local kernel history was used, because the kernel checkouts on this machine
are sparse. Author dates were not checked, so the table gives none.

The current location of the atomic fence property handling was read from the
`drivers/gpu/drm/drm_atomic_uapi.c` file of a local v6.18 source tree. There,
`prop_out_fence_ptr` is handled in the CRTC property setter. The v4.10
commits put that code in `drivers/gpu/drm/drm_atomic.c`. It later moved to
`drm_atomic_uapi.c`, but the commit that moved it was not looked up.

Each row carries one of two tags:

- *read from source*: the commit page and its lowest tag were looked at as
  described above.
- *inferred*: reasoned from version numbers or from neighbouring commits, and
  not looked up directly.

## Table

| Piece | First mainline version | Upstream commit (subject) | Source path | Tag |
|---|---|---|---|---|
| `IN_FENCE_FD` plane property | v4.10 | `9626014258a5957ff120b3987ee72decdbe0c798` drm/fence: add in-fences support | `drivers/gpu/drm/drm_atomic.c` (at v4.10) | read from source (lowest tag v4.10-rc1) |
| `OUT_FENCE_PTR` CRTC property | v4.10 | `beaf5af48034c9e2ebb8b2b1fb12dc4d8aeba99e` drm/fence: add out-fences support | `drivers/gpu/drm/drm_atomic.c` (at v4.10); `drivers/gpu/drm/drm_atomic_uapi.c` (at v6.18) | read from source (lowest tag v4.10-rc1) |
| Kernel doc (`DOC: explicit fencing properties`) for both properties | v4.10 | `9a83a71ac0d57ceffa32cbbb438ded055ab77887` drm/fences: add DOC: for explicit fencing | `drivers/gpu/drm/drm_atomic.c` | read from source (lowest tag v4.10-rc1) |
| `sync_file` under that name, still in staging | v4.6 | `d7fdb0ae9d115fa14ff3a5382c8a62de41c7786a` staging/android: rename sync_fence to sync_file | `drivers/staging/android/sync.c` | read from source (lowest tag v4.6-rc1) |
| `sync_file` moved out of staging to `drivers/dma-buf` | v4.7 | `62304fb1fc0801925568e191261b650e1546ce8c` dma-buf/sync_file: de-stage sync_file | `drivers/dma-buf/sync_file.c` | read from source (lowest tag v4.7-rc1) |
| `sync_file` UAPI header, with the merge ioctl `SYNC_IOC_MERGE` | v4.7 | `460bfc41fd52959311ed0328163f785e023857af` dma-buf/sync_file: de-stage sync_file headers | `include/uapi/linux/sync_file.h` | read from source (lowest tag v4.7-rc1) |
| `SYNC_IOC_FILE_INFO` (replaces `SYNC_IOC_FENCE_INFO`) | v4.7 | `2d75c88fefb228aedfb135228acb6620db8f0e40` staging/android: refactor SYNC IOCTLs | `drivers/staging/android/sync.c` | read from source (lowest tag v4.7-rc1) |
| `DMA_BUF_IOCTL_EXPORT_SYNC_FILE` | v6.0 | `20e10881a043af63f2962a9e6bca64661225b383` dma-buf: Add an API for exporting sync files (v14) | `drivers/dma-buf/dma-buf.c`, `include/uapi/linux/dma-buf.h` | read from source (lowest tag v6.0-rc1) |
| `DMA_BUF_IOCTL_IMPORT_SYNC_FILE` | v6.0 | `594740497e998d30477ab26093bfb81c28cd3ff1` dma-buf: Add an API for importing sync files (v10) | `drivers/dma-buf/dma-buf.c`, `include/uapi/linux/dma-buf.h` | read from source (lowest tag v6.0-rc1) |
| DRM syncobj (binary) | v4.13 | `e9083420bbacce27e43d418064d0d2dfb4b37aaa` drm: introduce sync objects (v4) | `drivers/gpu/drm/drm_syncobj.c` | read from source (lowest tag v4.13-rc1) |
| Timeline syncobj: `DRM_IOCTL_SYNCOBJ_TIMELINE_WAIT` | v5.2 | `01d6c357837918d8186b9f520e167d98e3d560cc` drm/syncobj: add support for timeline point wait v8 | `drivers/gpu/drm/drm_syncobj.c`, `include/uapi/drm/drm.h` | read from source (lowest tag v5.2-rc1) |
| Timeline syncobj: `DRM_IOCTL_SYNCOBJ_QUERY` | v5.2 | `27b575a9aa2ff0358c5f4410a14f6413d5c792e4` drm/syncobj: add timeline payload query ioctl v6 | `drivers/gpu/drm/drm_syncobj.c`, `include/uapi/drm/drm.h` | read from source (lowest tag v5.2-rc1) |
| Timeline syncobj: `DRM_IOCTL_SYNCOBJ_TRANSFER` | v5.2 | `ea569910cbab980abb42daa603ad4e8f5f9deaaa` drm/syncobj: add transition iotcls between binary and timeline v2 | `drivers/gpu/drm/drm_syncobj.c`, `include/uapi/drm/drm.h` | read from source (lowest tag v5.2-rc1) |
| Timeline syncobj: `DRM_IOCTL_SYNCOBJ_TIMELINE_SIGNAL` | v5.2 | `50d1ebef79ef6d09f4fb91f0b424e4f87db1d8a8` drm/syncobj: add timeline signal ioctl for syncobj v5 | `drivers/gpu/drm/drm_syncobj.c`, `include/uapi/drm/drm.h` | read from source (lowest tag v5.2-rc1) |
| Per-driver gate for the timeline ioctls (`DRIVER_SYNCOBJ_TIMELINE`) | v5.2 | `060cebb20cdbcd3185d593e7194fa7a738201817` drm: introduce a capability flag for syncobj timeline support | `include/drm/drm_drv.h`, `drivers/gpu/drm/drm_syncobj.c` | read from source (lowest tag v5.2-rc1) |
| `DRM_IOCTL_SYNCOBJ_EVENTFD` (the design does not need it; listed for completeness) | v6.6 | `c7a472297169156252a50d76965eb36b081186e2` drm/syncobj: add IOCTL to register an eventfd | `drivers/gpu/drm/drm_syncobj.c`, `include/uapi/drm/drm.h` | read from source (lowest tag v6.6-rc1) |

Notes on the table:

- **Earlier timeline attempt.** Commit
  `48197bc564c7a1888c86024a1ba4f956e0ec2300` (drm: add syncobj timeline
  support v9) was an earlier attempt at timeline syncobj. It was disabled by
  `783195ec1cada862d54dee8f312a60bcbba5c0e4` (drm/syncobj: disable the
  timeline UAPI for now v2), then reverted by
  `131280a162e7fc2a539bb939efd28dd0b964c62c` (drm: Revert syncobj timeline
  changes.). The disable and the revert both have v5.0-rc1 as their lowest
  tag (read from source). The release of `48197bc` itself was not looked up.
  So no release from v5.0 on offers that first timeline UAPI, and the v5.2
  rows are the ones that stayed (inferred).
- **Paths in the table.** The source paths name where each commit put the
  code. Code that has moved since is still found by the commit SHA. For the
  `SYNC_IOC_FILE_INFO` row, the path listed is the commit's staging file. The
  UAPI header path at v4.7 comes from the header move in the row above it.
- **`SYNC_IOC_MERGE`.** v4.7 is the first release in which the merge ioctl
  is in the public UAPI header `include/uapi/linux/sync_file.h`. An Android
  staging form of it existed before that. The commit that first added that
  form was not looked up, so this doc gives no release for it.
- **Vendor kernels.** A distribution or vendor kernel may backport any row.
  The versions here are mainline first releases only.

## Against the recorded probes

The recorded files carry a kernel string. They do not record which ioctls the
running kernel offers. [`property-presence.md`](property-presence.md) records
whether `IN_FENCE_FD` and `OUT_FENCE_PTR` exist on the planes and CRTCs. The
table below adds only the version comparison. That comparison is *inferred*:
it reads the version number against the table above and assumes the running
kernel holds everything in its mainline base release. A vendor tree may
differ.

| Recorded probe (file) | Kernel string (where read) | Date | Fence properties listed (from `property-presence.md`) | Version comparison |
|---|---|---|---|---|
| `crates/composition-drm/tests/data/bcm2711/props-2026-11-27.txt` | 6.12.47+rpt-rpi-v8 (file header, line 2) | observed 2026-11-27 (recorded probe) | both: 60/60 planes, 6/6 CRTCs | at or above every row's version; inferred |
| `crates/composition-drm/tests/data/bcm2712/props-2026-11-27.txt` | 6.18.50+rpt-rpi-2712 (file header, line 2) | observed 2026-11-27 (recorded probe) | both: 56/56, 4/4 | at or above every row's version; inferred |
| `crates/composition-drm/tests/data/rk3588/props-2026-11-27.txt` | 6.18.55-current-rockchip64 (file header, line 2) | observed 2026-11-27 (recorded probe) | both: 8/8, 2/2 | at or above every row's version; inferred |
| `docs/imx95-probe-2026-11-28.txt` | 6.6.157-7.8.0 (`uname -r` line) | observed 2026-11-28 (recorded probe) | both: 7/7, 2/2 | at or above every row's version, v6.6 included; inferred (vendor tree) |
| `docs/platform-capabilities.md` (i.MX8M Plus section) | 6.12.105-0-at (not in this file; read from `sweep-crtc34.txt` and `README.md` of the same directory) | observed 2026-11-28 (recorded probe) | both: 2/2, 2/2 | at or above every row's version; inferred (vendor tree) |
| [`docs/observed/imx8mn-probe-2026-12-24.md`](../observed/imx8mn-probe-2026-12-24.md) | 6.18.20-2.0.0-gb096ce610e95 (`uname -a` on the board, [board facts](../observed/imx8mn-board-facts-2026-12-24.md) §2) | observed 2026-12-24 (recorded probe) | both: 1/1 planes, 1/1 CRTCs (`fence-caps`; presence only) | at or above every row's version; inferred (vendor tree) |

The comparison supports the following, and no more:

- **Property presence.** Every kernel listed is newer than v4.10. Seeing
  both properties in the probes therefore fits the versions in the table, and
  nothing here contradicts the recorded presence (inferred).
- **dma-buf sync-file ioctls.** Every kernel listed is at or above v6.0, so
  the base release of each contains the export and import ioctls (inferred).
  No probe recorded that those ioctls work. Nothing in the probes exercises
  `sync_file` or syncobj at all.
- **Fence behaviour.** A property that exists does not show that the driver
  honours a fence; see `property-presence.md`. The timeline syncobj ioctls
  are also gated per driver by `DRIVER_SYNCOBJ_TIMELINE`. A kernel at or
  above v5.2 therefore does not by itself mean a given driver offers them
  (inferred from the gate commit). The display-only drivers in these probes
  are not shown here to set that flag.
- **Boards with no probe.** No recorded probe exists for the STM32MP257, the
  AM62P, vkms or any other SoC (see `property-presence.md`). This doc makes
  no version comparison for them.
