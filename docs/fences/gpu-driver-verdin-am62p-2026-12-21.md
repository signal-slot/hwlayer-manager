# GPU driver survey and fence export — Verdin AM62P

**Portability evidence only.** This page records what the GPU driver on the
leased Toradex Verdin AM62P (TI AM62P, PowerVR BXS-4-64, Torizon OS on the
Toradex 6.6 vendor kernel) exposes as of 2026-12-21. It asks whether that driver
can export a GPU job fence as a sync_file that a KMS atomic `IN_FENCE_FD`
commit could wait on. Plan #478, item `gpu-am62p`. It is a survey, not an
acceptance record: it makes no milestone claim and never counts toward M1, M2
or M3. Nothing here was run against a connector, no GPU job was submitted,
no DRM node was opened by this survey, and the board never left its Torizon
boot chain.

Statement tags (house convention, as in
[`gpu-driver-ok3572-c-2026-12-19.md`](gpu-driver-ok3572-c-2026-12-19.md)):

- `observed 2026-12-21` — read directly off the board over the leased ssh
  session, read-only, this date (board `date -u` 09:38Z to 09:43Z). Commands
  were plain shell reads (cat/ls/readlink/grep/dmesg/strings/od/modinfo/uname/
  zcat of `/proc/config.gz`/sha256sum/docker ps). No target identifier is
  quoted here (project rule).
- `read from source (ti-img-rogue @ 72723eea)` — read from the pinned TI tree
  of §1.1; `file:line` refers to that tree. Short form: `read from source (ti-rogue)`.
- `inferred` — conclusion drawn from tagged statements; not itself observed or read.
- `not measured` — not looked at, or not reachable read-only.

## 0. Short result

**Which driver:** Imagination's out-of-tree **pvrsrvkm** ("Services") kernel
module, DDK **25.2@6850647**, built from TI's `ti-img-rogue-driver` for
`am62p_linux`, window system `lws-generic`, `release` build. It is a DRM
driver (name `pvr`), with a primary node `card1` and the render node
`renderD128`. Display is a separate driver, `tidss`, on `card0`.
`observed 2026-12-21` + `read from source (ti-rogue)`.

**Which GPU:** BVNC B=36 V=53 N=104 C=796 (the firmware file suffix below),
1 core (dmesg), DT compatible `ti,am62p-pvr` + `img,pvr-bxs64`.
`observed 2026-12-21`.

**Can it export a GPU job fence as a sync_file? Partial.**

- **In the kernel, yes.** Every GPU kick bridge call (TA/3D `RGXKickTA3D2`,
  compute `RGXKickCDM`, `RGXKickTimestampQuery`, transfer
  `RGXSubmitTransfer2`/`RGXTDMSubmitTransfer2`) takes an *update timeline* fd
  and returns `hUpdateFence`. This is a fresh `sync_file` wrapping a
  `pvr_fence` that the firmware signals when the job completes
  (`pvr_sync_create_fence`, `sync_file_create` at
  `services/server/env/linux/pvr_sync_file.c:379`). It is a plain
  `dma_fence` that any DRM consumer, `IN_FENCE_FD` included, can wait on
  (`inferred`). `read from source (ti-rogue)`, §3.3.
- **From raw ioctls, not practically.** To reach a kick you need a full
  Services connection: `SRVCORE_CONNECT` with matching build options, a
  device-memory context, and a render or compute context created from
  client-built framework and context-state blobs. The kick also needs a
  firmware command (`pui8DMCmd`/`pui8TACmd`/`pui83DCmd`) encoded the way the
  closed userspace (`libsrv_um`, the GL/Vulkan blobs) builds it. That is
  implementation-scale work with firmware-format risk, and it submits GPU
  work. §3.3–§3.4.
- **Without a GPU job, yes: a software timeline in the vendor module.**
  pvrsrvkm carries its own `sw_sync` equivalent on the render node:
  `DRM_IOCTL_PVR_SRVKM_INIT(PVR_SRVKM_SYNC_INIT)` →
  `DRM_IOCTL_PVR_SYNC_FORCE_SW_ONLY_CMD` →
  `DRM_IOCTL_PVR_SW_SYNC_CREATE_FENCE_CMD` (returns an unsignalled sync_file
  fd) → `DRM_IOCTL_PVR_SW_SYNC_INC_CMD` (advances by one and signals). It is
  holdable without a timer, releasable, needs no firmware and no GPU job, and
  is gated to `DRM_RENDER_ALLOW` on `renderD128` (mode 0666). Closing the
  timeline fd signals every outstanding fence, and it has no error path. Like
  `sw_sync`, this is a **software timeline, not a producer**. This kernel
  has `# CONFIG_SW_SYNC is not set` (`observed 2026-12-21`, same as the
  2026-12-13 in-fence page), so this is the only sync_file source this survey
  found on the board that needs no GPU job. §3.2, §4.

## 1. Scope and sources

### 1.1 Source pin

`read from source (ti-rogue)` means **TI `graphics/ti-img-rogue-driver`**,
`https://git.ti.com/git/graphics/ti-img-rogue-driver.git`, branch
`linuxws/scarthgap/k6.12/25.2.6850647`, commit
**`72723eea0cab47c20e5734c1c7b9a441ed2d74c2`** ("buildvars: yocto specific
overrides", 2025-11-17). It was fetched 2026-12-21 as a shallow clone into the
machine's dependency cache. `include/pvrversion.h:47-52` gives
`PVRVERSION_MAJ 25`, `MIN 2`, `BUILD 6850647`, the board's DDK string exactly
(§2.1).

Why this commit: meta-ti `scarthgap`
(`https://git.yoctoproject.org/meta-ti`, read at HEAD `1b07747a`, 2026-11-13)
builds pvrsrvkm from
`meta-ti-bsp/recipes-bsp/powervr-drivers/ti-img-rogue-driver_25.2.6850647.bb`.
That recipe has `BRANCH = "linuxws/scarthgap/k6.12/${PV}"`, `SRCREV =
72723eea…`, `TARGET_PRODUCT:am62pxx = "am62p_linux"`, `PVR_WS =
"lws-generic"`, `PVR_BUILD = "release"`. Toradex's `meta-toradex-ti`
(`scarthgap-7.x.y`, HEAD `8af975df`) carries no rogue recipe or bbappend
(grep, 2026-12-21). The board module's embedded build path
`binary_am62p_linux_lws-generic_release/…` matches those three recipe values
(`observed 2026-12-21`).

Caveats, recorded rather than resolved:

- **Two possible recipe SRCREVs.** The 25.2 recipe was added with `SRCREV
  a838ac00…` (meta-ti `52b9de1b`, 2025-11-12) and moved to `72723eea…`
  (meta-ti `accf1c8b`, 2026-03-10). Which meta-ti revision Torizon 7.6.1 used
  was not read (`not measured`). `git diff a838ac00 72723eea` touches only
  `build/linux/buildvars.mk`, `build/linux/config/core.mk` (one
  `KERNELDIR := $(realpath …)` line), `build/linux/kbuild/Makefile.template`
  and `build/linux/kbuild/kbuild.mk`. Nothing under `services/`, `include/`
  or `generated/` changes. Every source statement on this page holds for
  either commit.
- **Kernel version.** The branch is named for k6.12, while the board runs
  **6.6.138-7.6.1** (Toradex vendor kernel, `observed 2026-12-21`). The DDK
  source is one tree for several kernels with `LINUX_VERSION_CODE` checks
  (e.g. `pvr_drm.c:527-557`), and the recipe builds it against whatever
  `virtual/kernel` is. `inferred`: the board module is this tree built
  against the Toradex 6.6 kernel. Toradex or TI could still carry local
  patches in the build that was not read. The module's `srcversion`
  (`3FB8B92C8DBED4FF559C4FD`) and sha256 (§2.1) identify the board binary,
  not the source.
- **The userspace blobs** (`libsrv_um`, `libGLESv2_PVR_MESA`, `pvr_dri`,
  `libusc`, `libglslcompiler`) are closed. Their internals were not read
  beyond `strings` (§2.6).

### 1.2 What was surveyed

Board side (all read-only, 2026-12-21): driver identity and version, module
parameters, DRM nodes and their drivers, DT compatible, firmware files, kernel
config, userspace GL libraries and their fence strings, dmesg, runtime PM and
IRQ state, containers. Source side: the DRM ioctl table, the Services/sync
connection model, the native-sync (`pvr_sync_file`) SW timeline, export
fences, the kick bridges' fence parameters, build tunables, and the
stalled-CCB timeout path. Out of scope per the item: implementation, module
loading, opening any DRM node, GPU job submission, sysfs/debugfs writes,
connector forcing, udev/seat changes, reboot, boot-chain change.

## 2. Board observations (all `observed 2026-12-21`)

### 2.1 Which driver drives the GPU

| Question | Answer on this board |
|---|---|
| OS / kernel | Torizon OS 7.6.1+build.38 (scarthgap), variant Docker; kernel `6.6.138-7.6.1` (`#1-Torizon SMP PREEMPT`, built 2026-05-08) |
| Driver | `pvrsrvkm`, **loadable out-of-tree module** at `/lib/modules/6.6.138-7.6.1/updates/pvrsrvkm.ko`, `/proc/modules` flag `(O)`, `Live`, refcount 28 (27 in `/sys/module/pvrsrvkm/refcnt` at a different moment) |
| modinfo | `license: Dual MIT/GPL`, `author: Imagination Technologies Ltd.`, `srcversion: 3FB8B92C8DBED4FF559C4FD`, `import_ns: DMA_BUF`, `vermagic: 6.6.138-7.6.1 SMP preempt mod_unload modversions aarch64`, aliases `of:…ti,am62p-pvr`, `ti,j721s2-pvr`, `ti,j721s2-gpu`, `ti,am62-gpu`, `ti,j721e-pvr`, `platform:ti_pvr_gpu`; one documented `parm` (`PVRDebugLevel`) |
| DDK version | `strings pvrsrvkm.ko`: `Rogue_DDK_Linux+Linux_WS rogueddk 25.2@6850647`; dmesg: `[drm] Initialized pvr 25.2.6850647 20170530 … on minor 1` |
| Module sha256 | `b2ad2e5dd2478b288499aa05e700705d87ee8ad7cdb4b6aa4f12299d018816fa` |
| `/sys/module/pvrsrvkm/version` | absent (no `MODULE_VERSION`) |
| Parameters (selection) | `DriverMode=default`, `EnableFullSyncTracking=N`, `SyncCheckpointPoolInitLog2=0x7`, `SyncCheckpointPoolMaxLog2=0x8`, `EnableFWContextSwitch=0xf`, `PVRDebugLevel=7`, `RGXBVNC=(none)`, `IgnoreHWReportedBVNC=N`; 26 parameters, all read-only reads |
| DT | `card1/device/of_node/compatible` = `ti,am62p-pvr\0img,pvr-bxs64\0` (`od -c`) |
| Binding | `/sys/class/drm/card1/device/driver` and `/sys/class/drm/renderD128/device/driver` → `…/platform/drivers/pvrsrvkm`; the device's `drm/` dir lists `card1`, `renderD128` |

### 2.2 DRM nodes

| Node | Mode | Driver |
|---|---|---|
| `/dev/dri/card0` | `crw-rw---- root:video` 226:0 | `tidss` (display; `card0-LVDS-1` connector) |
| `/dev/dri/card1` | `crw-rw---- root:video` 226:1 | `pvrsrvkm` (GPU primary node) |
| `/dev/dri/renderD128` | `crw-rw-rw- root:render` 226:128 | `pvrsrvkm` (GPU render node) |

`/dev/dri/by-path` has one `…dss-card` link to `card0` and `…gpu-card` /
`…gpu-render` links to `card1` / `renderD128`. The lease user is in group
`video`. `renderD128` is world-read-write anyway, and every pvrsrvkm ioctl
is `DRM_RENDER_ALLOW` (§3.1). **None of these nodes was opened by this
survey.**

There is no `/dev/pvr_sync`, no `/dev/sw_sync`, no `/dev/sync*` and no
`/proc/pvr`. This matches the source: with `USE_PVRSYNC_DEVNODE` unset,
the sync API rides on the DRM node (§3.1).

### 2.3 Firmware

- `/lib/firmware/rgx.fw.36.53.104.796` (229376 bytes, ELF, sha256
  `32c8b3d7730a523bdf2e392c62a42bcb8c0bef725f6e89b05c06a7cc4ea9a406`) and
  `rgx.sh.36.53.104.796` (286084 bytes), with identical copies under
  `/usr/lib/firmware/`.
- dmesg: `RGX Firmware image 'rgx.fw.36.53.104.796' loaded` and `Shader binary
  image 'rgx.sh.36.53.104.796' loaded` at ~30.8 s after boot, ~21 s after the
  driver's DRM init (~9.8 s). `inferred`: firmware loads on the first
  Services connection, not at probe, which is consistent with the tree's
  default `PVRSRV_DEVICE_INIT_MODE ?= PVRSRV_LINUX_DEV_INIT_ON_CONNECT`
  (`build/linux/config/core.mk:2168`, `read from source (ti-rogue)`).
- The firmware's own DDK version string: `strings` found no version text in
  the image (only source file names such as `firmware/rogue/rgxfw_hwr.c`).
  `not measured`. The driver would have logged a DDK mismatch
  (`RGXDevInitCompatCheck … Incompatible driver DDK version`, a string in
  the module), and dmesg has no such line.

### 2.4 Kernel config (`/proc/config.gz`)

Set: `CONFIG_SYNC_FILE=y`, `CONFIG_DMA_SHARED_BUFFER=y`, `CONFIG_DRM=y`,
`CONFIG_DRM_SCHED=y`, `CONFIG_DRM_TIDSS=m`, `CONFIG_DMABUF_HEAPS=y`,
`CONFIG_DMABUF_HEAPS_CMA=y`, `CONFIG_DMABUF_HEAPS_CARVEOUT=y`,
`CONFIG_DEBUG_FS=y`, `CONFIG_DEBUG_FS_ALLOW_ALL=y`.
Not set: **`CONFIG_SW_SYNC`**, `CONFIG_DRM_VGEM`, `CONFIG_UDMABUF`,
`CONFIG_DMA_FENCE_TRACE`, `CONFIG_DMABUF_HEAPS_SYSTEM`.
There are **no PVR/POWERVR/ROGUE Kconfig symbols** in the config. The
driver is out of tree, so its sync options are DDK build tunables, not
Kconfig: `SUPPORT_NATIVE_FENCE_SYNC=1` (forced by
`build/linux/am62p_linux/Makefile:53` and by `lws-generic` in
`build/linux/config/window_system.mk:148-153`), `SUPPORT_FALLBACK_FENCE_SYNC`
unset (the two are mutually exclusive, `core.mk:2420-2424`), and
`SUPPORT_BUFFER_SYNC=1` (`build/linux/common/lws.mk:46-47`). All
`read from source (ti-rogue)`. The board module's strings agree on the
native side (§2.5).

### 2.5 Driver runtime and fence surface in the module

- `strings pvrsrvkm.ko` contains the DRM ioctl names `PVR_SRVKM_CMD`,
  `PVR_SYNC_RENAME_CMD`, `PVR_SYNC_FORCE_SW_ONLY_CMD`,
  **`PVR_SW_SYNC_CREATE_FENCE_CMD`**, **`PVR_SW_SYNC_INC_CMD`**,
  `PVR_EXP_FENCE_SYNC_FORCE_CMD` and `PVR_SYNC_CREATE_EXPORT_FENCE_CMD`, plus
  the `pvr_sync_file:` error strings (including
  `attempt to advance SW timeline beyond last defined point`) and the
  `pvr_fence_*` tracepoints. So the native-sync DRM ioctl block of
  `pvr_drm.c:441-455` is compiled in (`inferred` from the strings).
- The module's bridge names include `PVRSRV_BRIDGE_RGXTA3D_RGXKICKTA3D2`,
  `PVRSRV_BRIDGE_RGXCMP_RGXKICKCDM`, `PVRSRV_BRIDGE_RGXCMP_RGXKICKTIMESTAMPQUERY`,
  `PVRSRV_BRIDGE_RGXTQ_RGXSUBMITTRANSFER2`,
  `PVRSRV_BRIDGE_RGXTQ2_RGXTDMSUBMITTRANSFER2`, `PVRSRV_BRIDGE_DMABUF_*`
  and the `PVRSRV_BRIDGE_SRVCORE_*` set. **No `PVRSRV_BRIDGE_SYNCFALLBACK_*`
  and no `PVRSRV_BRIDGE_RGXKICKSYNC_*` names** are present. This matches
  native sync (no fallback bridge) and a `release` build (KickSync is only
  built for non-release builds: `core.mk:240-243`,
  `read from source (ti-rogue)`).
- GPU runtime PM `active`, `control=auto`; one GIC line named `pvrsrvkm`
  with ~3.2×10^7 interrupts on CPU0. The GPU is in use: containers
  `slint-fx-demo` (display/GPU demo) and `tailscale` are up (`docker ps`).
- debugfs is mounted, but `/sys/kernel/debug` is `drwx------ root`, so
  `/sys/kernel/debug/pvr*` and `/sys/kernel/debug/dri` could not be listed
  by the lease user. They were not read with sudo. `not measured`.

### 2.6 Userspace GL/Vulkan libraries

- Host rootfs `/usr/lib`: `libsrv_um.so.25.2.6850647`,
  `libGLESv2_PVR_MESA.so.25.2.6850647`,
  `libGLESv1_CM_PVR_MESA.so.25.2.6850647`, `libpvr_dri_support.so.25.2.6850647`,
  `libPVRScopeServices.so.25.2.6850647`, `libusc.so.25.2.6850647`,
  `libglslcompiler.so.25.2.6850647`, and `/usr/lib/dri/pvr_dri.so` (with
  `tidss_dri.so`, `kms_swrast_dri.so`, …). All userspace carries the same
  `25.2.6850647` as the kernel module.
- There is **no `libEGL*`, `libgbm*` or Vulkan ICD** on the host rootfs: no
  `/usr/share/vulkan`, no `/etc/vulkan`. `inferred`: the EGL/Vulkan front
  ends live in containers (Torizon is container-based), and containers were
  not inspected.
- `strings libsrv_um.so`: `PVRFDSyncOpen`, `PVRFDSyncCreateExportFence`,
  `PVRSRVFenceExportI`, `PVRSRVFenceDupI`, `PVRSRVFenceMergeI`,
  `PVRSRVFenceWaitI`, `PVR_SYNC_CREATE_EXPORT_FENCE_CMD ioctl failed`,
  `PVR_SYNC_IOC_FORCE_SW_ONLY ioctl failed`, `SW fence (fd=%d) inc failed`,
  `SYNC_IOC_MERGE ioctl failed`. `pvr_dri.so`: `PIPE_CAP_NATIVE_FENCE_FD`,
  `create_fence_fd`. **These are blob strings only.** Runtime behaviour was
  not exercised (`inferred`: the GL stack uses native fence fds; untested).
- The survey neither looked for nor used a python3 or ioctl tool on the
  board: the item forbids opening DRM nodes.

### 2.7 dmesg (GPU lines, complete)

```
PVR_K:  454: Read BVNC <bvnc> from HW device registers
PVR_K:  454: RGX Device registered BVNC <bvnc> with 1 core in the system
[drm] Initialized pvr 25.2.6850647 20170530 for <gpu> on minor 1
PVR_K:  919: RGX Firmware image 'rgx.fw.36.53.104.796' loaded
PVR_K:  919: Shader binary image 'rgx.sh.36.53.104.796' loaded
PVR_K:  919: SLCSize:   262144
```

(The platform device name is shortened to `<gpu>`, and the dotted BVNC to
`<bvnc>`: it is B=36 V=53 N=104 C=796, as in the firmware file names.)
There are no PVR warnings or errors in the ring buffer, which still reaches
back to boot.

## 3. Read from source (ti-img-rogue @ 72723eea)

Paths are relative to the repository root; `L/` is
`services/server/env/linux/`.

### 3.1 DRM uAPI and connection model

- `include/drm/pvr_drm.h:68-161` is the whole uAPI. `DRM_COMMAND_BASE`
  offsets: `SRVKM_CMD 0`, `SYNC_RENAME_CMD 1`, `SYNC_FORCE_SW_ONLY_CMD 2`,
  `SW_SYNC_CREATE_FENCE_CMD 3`, `SW_SYNC_INC_CMD 4`, `SRVKM_INIT 5`,
  `EXP_FENCE_SYNC_FORCE_CMD 6`, `SYNC_CREATE_EXPORT_FENCE_CMD 7`
  (`:115-130`). Structs, all fixed-width with no padding by design
  (`:55-66`):
  - `struct drm_pvr_srvkm_cmd { __u32 bridge_id; __u32 bridge_func_id; __u64
    in_data_ptr; __u64 out_data_ptr; __u32 in_data_size; __u32 out_data_size; }`
    (`:68-75`, 32 bytes);
  - `struct drm_pvr_srvkm_init_data { __u32 init_module; }` (`:100-102`), with
    `PVR_SRVKM_SERVICES_INIT 1`, `PVR_SRVKM_SYNC_INIT 2`,
    `PVR_SRVKM_SYNC_EXP_FENCE_INIT 3` (`:94-96`);
  - `struct pvr_sw_sync_create_fence_data { char name[32]; __s32 fence; __u32
    pad; __u64 sync_pt_idx; }` (`:81-86`, 48 bytes), also typedef'd as
    `pvr_exp_sync_create_fence_data_t` (`:88`);
  - `struct pvr_sw_timeline_advance_data { __u64 sync_pt_idx; }` (`:90-92`);
  - `struct pvr_sync_rename_ioctl_data { char szName[32]; }` (`:77-79`).
  - Directions: `SRVKM_CMD` IOWR, `SRVKM_INIT` IOW, `FORCE_SW_ONLY` IO (no
    payload), `SW_SYNC_CREATE_FENCE` IOWR, **`SW_SYNC_INC` IOR** (out only:
    the kernel writes back the new point), `EXP_FENCE_SYNC_FORCE` and
    `SYNC_CREATE_EXPORT_FENCE` IOWR (`:133-161`). `inferred` request codes
    (`'d'`, base 0x40): `SRVKM_CMD 0xC0206440`, `FORCE_SW_ONLY 0x00006442`,
    `SW_SYNC_CREATE_FENCE 0xC0306443`, `SW_SYNC_INC 0x80086444`,
    `SRVKM_INIT 0x40046445`.
- Ioctl table `L/pvr_drm.c:437-456`: every entry is `DRM_RENDER_ALLOW`. The
  six sync entries exist only under `SUPPORT_NATIVE_FENCE_SYNC &&
  !USE_PVRSYNC_DEVNODE` (`:441`), which is this build (§2.4, §2.5).
  `driver_features = DRIVER_RENDER | DRIVER_GEM | PVR_DRM_DRIVER_PRIME`
  (`:533`), with no `DRIVER_MODESET` and no `DRIVER_SYNCOBJ`, so there is no
  DRM syncobj route on the GPU node.
- **One DRM file = one kind of connection.** With
  `PVRSRV_DEVICE_INIT_MODE = ON_CONNECT` (tree default, `core.mk:2168`;
  `inferred` for the board from the firmware timing in §2.3), `open()` makes
  no connection (`L/pvr_drm.c:405-426`). The client must issue
  `DRM_IOCTL_PVR_SRVKM_INIT` with either `SERVICES_INIT` (Services bridge
  connection: `PVRSRVDeviceServicesOpen`, which also initialises the device
  and loads firmware on first use, `L/module_common.c:493-611`, `:563-578`)
  or `SYNC_INIT` (`PVRSRVDeviceSyncOpen`, `:622-761`). In ON_CONNECT mode a
  second, different init on the same file is `-EINVAL` (`:655-662`).
  `SYNC_INIT` only allocates connection data and calls `pvr_sync_open`
  (`:711-730`). It does **not** initialise the device or talk to firmware.
  `SYNC_EXP_FENCE_INIT` (3) is defined in the header but has no case in
  `drm_pvr_srvkm_init`, so it returns `-EINVAL` (`:810-857`).
- Bridge entry: `DRM_IOCTL_PVR_SRVKM_CMD` → `PVRSRV_BridgeDispatchKM`
  (`L/pvr_bridge_k.c:530-566`), which requires a Services-type file
  (`LinuxServicesConnectionFromFile`, `L/module_common.c:153-177`) and
  dispatches `(bridge_id, bridge_func_id)` with the in/out buffers. Bridge
  ids: `SRVCORE 1`, `SYNC 2`, `MM 6`, `DMABUF 11`
  (`services/include/pvr_bridge.h:134,141,171,225`), `RGXTQ 128`,
  `RGXCMP 129`, `RGXTA3D 130`, `RGXKICKSYNC 136`
  (`services/include/rgx_bridge.h:106,121,128,193`). `SYNCFALLBACK 24`
  (`pvr_bridge.h:358-369`) has an empty dispatch range unless
  `SUPPORT_FALLBACK_FENCE_SYNC`, so it is absent here. The item's
  "SYNCFALLBACK/SyncFb bridge" therefore does not exist in this build.
  The SyncFb timeline/fence calls live only behind that bridge, and their
  native-sync counterparts are the DRM ioctls of §3.2.

### 3.2 Software timeline (no GPU job): the holdable, signalable sync_file

Sequence on **one** fd of `renderD128` (or `card1`):

1. `DRM_IOCTL_PVR_SRVKM_INIT { init_module = PVR_SRVKM_SYNC_INIT }` → the
   file becomes a sync timeline. `pvr_sync_open_common` allocates
   `struct pvr_sync_file_data { atomic_t in_setup; atomic_t in_use; void
   *api_private; bool is_sw; bool is_export; }`
   (`L/pvr_sync_ioctl_common.c:75-81,137-162`), and `pvr_sync_api_init`
   allocates `struct pvr_sync_timeline` named after the calling task
   (`L/pvr_sync_file.c:104-120,179-198`).
2. *(optional)* `DRM_IOCTL_PVR_SYNC_RENAME_CMD`. This is a setup-phase
   ioctl, like step 3.
3. `DRM_IOCTL_PVR_SYNC_FORCE_SW_ONLY_CMD` → `pvr_sync_api_force_sw_only`
   creates a `pvr_counting_fence_timeline` (`current_value = 0`,
   `next_value = 1`) and sets `is_sw` (`L/pvr_sync_file.c:839-858`,
   `L/pvr_counting_timeline.c:127-167`). Setup ioctls are refused with
   `-EBUSY` once any non-setup sync ioctl has run on the file, and
   `goto return_` (`-ENOTTY`) if already SW or export
   (`L/pvr_sync_ioctl_common.c:245-309`).
4. `DRM_IOCTL_PVR_SW_SYNC_CREATE_FENCE_CMD` (`name` ignored by this path;
   `fence`, `sync_pt_idx` out) → `pvr_sync_api_sw_create_fence`
   (`L/pvr_sync_file.c:937-981`): `get_unused_fd_flags(O_CLOEXEC)`,
   `pvr_counting_fence_create` gives the fence value `next_value++` and
   returns it in `sync_pt_idx` (`L/pvr_counting_timeline.c:224-259`), then
   **`sync_file_create`** (`:962`) and `fd_install` (`:973`). The dma_fence
   ops are `pvr_sw_fence_ops`, whose `enable_signaling` just returns true
   (`L/pvr_sw_fence.c:114-117,143-150`). Allowed only on a SW timeline
   (dispatch type `software`, `L/pvr_sync_ioctl_common.c:398-400`).
5. `DRM_IOCTL_PVR_SW_SYNC_INC_CMD` (out: new `sync_pt_idx`) →
   `pvr_counting_fence_timeline_inc` (`L/pvr_counting_timeline.c:261-298`).
   It advances `current_value` by **exactly one** and `dma_fence_signal`s
   every active fence with `value <= current_value`. It **refuses to
   advance past the last created point**: `pvr_sync_api_sw_inc` returns
   `-EPERM` with a `pr_err` (`L/pvr_sync_file.c:983-1001`). Signalling
   "up to point N" therefore takes N − current calls, and "signal all" means
   INC until `-EPERM` or closing the fd.
6. **Release on close:** the last close of the timeline fd →
   `pvr_sync_close` → `pvr_sync_api_deinit` →
   `pvr_counting_fence_timeline_force_complete`, which signals every
   outstanding fence plainly (`L/pvr_sync_file.c:200-233`,
   `L/pvr_counting_timeline.c:169-194`).

Properties:

- **Holdable with no timer.** Nothing in `pvr_counting_timeline.c`,
  `pvr_sw_fence.c` or `pvr_sync_file.c` arms a timeout on a SW fence. A fence
  stays unsignalled until INC or close (`read from source (ti-rogue)`).
- **No error path.** None of `pvr_sync_file.c`, `pvr_counting_timeline.c`,
  `pvr_sw_fence.c`, `pvr_export_fence.c` or `pvr_fence.c` calls
  `dma_fence_set_error` (grep, count 0). A sync_file from this source always
  ends with status 1, never < 0. `inferred`: an F3a-style controlled-error
  case is not expressible, the same as `sw_sync` and `vgem`.
- **No firmware, no GPU, no Services connection.** `SYNC_INIT` does not
  initialise the device (§3.1), and the SW timeline never touches sync
  checkpoints. A SW fence used as a kick's *update* timeline is rejected
  (`L/pvr_sync_file.c:332-339`), which confirms it is CPU-only.
- **Per-file in-use latch** (`in_use`): after the first non-setup ioctl, no
  more setup ioctls run on that file (`L/pvr_sync_ioctl_common.c:83-99`).
  A source must open a fresh fd per timeline.

### 3.3 GPU job fence: how a kick returns an update fence

- The native-sync hooks are registered with the Services sync-checkpoint
  core: `pvr_sync_create_fence`, `pvr_sync_finalise_fence`,
  `pvr_sync_rollback_fence_data`, `pvr_sync_resolve_fence`,
  `pvr_sync_resolve_export_fence`, … (`L/pvr_sync_file.c:1014-1058`).
- **Update fence creation** (`L/pvr_sync_file.c:291-411`): the kick passes an
  *update timeline* fd. It must be a pvrsrvkm DRM file opened with
  `SYNC_INIT` and **not** SW (`pvr_sync_timeline_fget` and
  `pvr_sync_is_timeline` = `f_op == &pvr_drm_fops`,
  `L/pvr_sync_ioctl_drm.c:91-94`; SW rejected `:332-339`). On first use a
  `pvr_fence_context` is created on the timeline (`:341-359`).
  `pvr_fence_create` binds a new **sync checkpoint** (a firmware-visible
  UFO) to a `pvr_fence` (`:361-377`), and then `sync_file_create`
  (`:379`). The fd is reserved up front and only `fd_install`ed at
  *finalise*, after the kick has been queued (`:248-272`). On kick failure
  the kick *rolls back* (`:425-450`).
- **Signalling:** `pvr_fence_context_signal_fences` runs from the Services
  command-complete notifier and `dma_fence_signal`s every fence whose
  checkpoint the firmware has signalled (`L/pvr_fence.c:288-334`). If the
  checkpoint is *errored*, the fence is still signalled without
  `dma_fence_set_error` (`L/pvr_fence.c:89-100`, and the grep above).
- Kick bridges and their fence fields (`generated/rogue/…/common_*.h`, all
  `__packed`):
  - `PVRSRV_BRIDGE_IN_RGXKICKTA3D2` (`rgxta3d_bridge/common_rgxta3d_bridge.h:242-288`):
    `hCheckFence`, `hCheckFence3D`, `hUpdateTimeline`, `hUpdateTimeline3D`,
    `hRenderContext`, `hKMHWRTDataSet`, `hZSBuffer`, `pui8TACmd`/`pui83DCmd`/
    `pui83DPRCmd` with sizes, `bbKickTA`/`bbKick3D`/`bbKickPR`/`bbAbort`, …;
    out `{ eError; hUpdateFence; hUpdateFence3D; }` (`:291-295`). Func id
    `RGXTA3D_CMD_FIRST + 10` (`:80`). Server: `PVRSRVRGXKickTA3DKM`,
    `services/server/devices/rogue/rgxta3d.c:3444`; the update fences are
    made by `SyncCheckpointCreateFence` at `:4270` (TA) and `:4366` (3D).
  - `PVRSRV_BRIDGE_IN_RGXKICKCDM` (`rgxcmp_bridge/common_rgxcmp_bridge.h:218-238`):
    `hComputeContext`, `pui8DMCmd`, `ui32CmdSize`, `hCheckFenceFd`,
    **`hExportFenceToSignal`**, `hUpdateTimeline`, …; out `{ eError;
    hUpdateFence; ui32IntJobRef; }` (`:241-245`). Func id `+8` (`:73`).
  - `PVRSRV_BRIDGE_IN_RGXKICKTIMESTAMPQUERY` (`:197-205`): only
    `hComputeContext`, `pui8DMCmd`, `ui32CmdSize`, `hCheckFenceFd`,
    `hUpdateTimeline`, `ui32ExtJobRef`; out `{ eError; hUpdateFence; }`
    (`:208-211`). Func id `+7` (`:71-72`). Server
    `PVRSRVRGXKickTimestampQueryKM`, `services/server/devices/rgxcompute.c:1597`.
    `inferred`: the smallest kick with an update fence, but it still needs a
    compute context and a firmware command.
  - Transfer: `RGXTQ` / `RGXTQ2` submit structs carry `hCheckFenceFD`,
    `hExportFenceToSignal`, `hUpdateTimeline` and return `hUpdateFence`
    (`rgxtq_bridge/common_rgxtq_bridge.h:140-141`,
    `rgxtq2_bridge/common_rgxtq2_bridge.h:145-171`).
  - `RGXKickSync2` (a sync-only firmware command, check fence → update
    fence, no shader work: `rgxkicksync_bridge/common_rgxkicksync_bridge.h:103-120`)
    is **not built** in a `release` build (`core.mk:240-243`), and its
    bridge names are absent from the board module (§2.5).
- **Prerequisites a raw-ioctl caller must reproduce** (`read from source`
  for the structs, `inferred` for the blob-state judgement):
  1. A Services file (`SRVKM_INIT SERVICES_INIT`), then `SRVCORE_CONNECT`
     with `{ ui32ClientBuildOptions; ui32ClientDDKBuild;
     ui32ClientDDKVersion; ui32Flags; }`
     (`srvcore_bridge/common_srvcore_bridge.h:101-106`). The server compares
     the client's build options against `RGX_BUILD_OPTIONS_KM` and the DDK
     version/build, and refuses mismatches
     (`services/server/common/srvcore.c:723-790`). The caller must
     replicate the blob's option word.
  2. `MM_DEVMEMINTCTXCREATE` (`mm_bridge/common_mm_bridge.h:69,261-271`) →
     `hPrivData`.
  3. A render or compute context: `RGXCREATECOMPUTECONTEXT { hPrivData;
     pui8FrameworkCmd; pui8CompContextData; ui32PackedCCBSizeU88; … }`
     (`rgxcmp_bridge/common_rgxcmp_bridge.h:85-96`). The framework command
     and context-state blobs are firmware-format data that `libsrv_um` and
     the GL/Vulkan drivers build. TA/3D also needs free lists, HWRT data
     sets and ZS buffers.
  4. The kick's `pui8DMCmd`/`pui8TACmd`/`pui83DCmd` (firmware CCB command
     payloads) and any shader/USC programs in GPU memory.
  5. A **separate** `SYNC_INIT` file to serve as the update timeline.

  Steps 1–4 need state that only the closed userspace builds today. That
  is why the answer for a raw-ioctl harness source is "not practically".
- **Hold with a GPU job (panthor option-(a) analogue, design only):** a kick
  whose `hCheckFence` is an unsignalled SW fence (§3.2) and whose
  `hUpdateTimeline` is a native timeline would return an update fence held
  until the SW timeline is advanced. `pvr_sync_resolve_fence` turns a
  foreign or SW check fence into a "foreign" proxy checkpoint
  (`L/pvr_sync_file.c:466-560`). `inferred`, untested.

### 3.4 Limits and timeouts

- **SW timeline:** no timeout (§3.2). The only release paths are INC and
  close.
- **GPU-job hold:** a client CCB that stops progressing because a check fence
  never signals is caught by the device watchdog. The stalled-CCB check runs
  from the health-status update (`services/server/devices/rgxfwutils.c:6411-6419`)
  and, with `PVRSRV_STALLED_CCB_ACTION=1` (tree default tunable,
  `core.mk:2392`), issues `RGXFWIF_KCCB_CMD_FORCE_UPDATE` to unblock the
  context (`services/server/devices/rgxccb.c:3200-3230`). The watchdog
  period while powered is `DEVICES_WATCHDOG_POWER_ON_SLEEP_TIMEOUT (10000)`
  ms for this system layer (`services/system/rgx_ti_linux/sysinfo.h:50`).
  `inferred`: a GPU-job-backed hold would be force-released after roughly
  one to two watchdog periods (~10–20 s), and the display would see a
  *plain* signal, not an error (§3.3). The exact stall rule across periods
  was not traced.
- **Export fences** (`EXP_FENCE_SYNC_FORCE` + `SYNC_CREATE_EXPORT_FENCE`,
  `L/pvr_sync_file.c:863-935`): a sync_file is created **with no
  checkpoint** ("No sync checkpoint is assigned until attached to a kick",
  `L/pvr_export_fence.c:449-452`). It signals only from the command-complete
  notifier once a kick has bound and finalised it, via
  `hExportFenceToSignal` (`:207-251`). Destroying the export context does
  **not** signal outstanding fences (`L/pvr_sync_file.c:217-219`,
  `L/pvr_export_fence.c:318-335,415-421`). `inferred`: an export fence that
  is never bound to a kick never signals. As a harness source it would
  give a commit that can hang, so it is not usable on its own.
- **Fds:** every create reserves a CLOEXEC fd. The per-process fd limit is
  the only count limit read (`inferred`).

## 4. Feasibility answer

**Question: can pvrsrvkm on this board export a GPU job fence as a sync_file
that a display commit could wait on?**

- **Partial.** The kernel can (`read from source (ti-rogue)`, §3.3): every
  kick returns a standard `sync_file` of a firmware-signalled `pvr_fence`.
  The module on the board has those kick bridges and the native-sync ioctls
  (`observed 2026-12-21`, §2.5). But no raw-ioctl route gets there without
  rebuilding the closed userspace's connection, context and command state
  (§3.3 prerequisites). It also submits GPU work, which this item forbids
  and which carries firmware-format risk. A GPU-job-backed hold would be
  force-released by the stalled-CCB watchdog at roughly 10–20 s (`inferred`,
  §3.4).
- **Yes, for a software timeline in the vendor driver** (§3.2): the
  `PVR_SW_SYNC_*` DRM ioctls give a holdable, signalable `sync_file` on the
  world-accessible render node, with no firmware, no GPU job, no timer and
  no error path. It fills exactly the gap the 2026-12-13 in-fence page
  records (`# CONFIG_SW_SYNC is not set`, F1/F2/F3a/F4 BLOCKED
  `no fence source`). It is **not a producer**, and any PASS from it would
  count as a software-timeline PASS, the same as `sw_sync`.
- **Feasibility verdict for the repo's purposes:** a `--fence-source
  pvr-sw` (name illustrative) behind drm-harness's `FenceSource` trait is
  *feasible and small*. The mapping:
  - `create(point)` = `SW_SYNC_CREATE_FENCE`; points are dense and
    consecutive from 1.
  - `signal_to(point)` = repeated `SW_SYNC_INC`.
  - `signal_all` = INC until the last created point, or close.
  - `hold_limit_ms()` = `None`.
  - `fail()` = `Ok(None)`, so F3a stays BLOCKED.
  - Teardown = close the timeline fd, which force-completes.

  It would unblock F1, F2 and F4 on this board as software-timeline
  results, if tidss honours the fence, which is the open board question. A
  GPU-job producer source for this driver is *not feasible* without the
  blob's internals, and a blob-driven route (EGL native fence via a GL
  client in a container) would submit GPU jobs. Both are outside this
  item. No milestone claim rides on this page.

## 5. What a harness source would need (design sketch, all `inferred`)

Not implemented (non-goal). This is for the design-note item
(`vendor-gpu-fence-sources-design.md`).

- **Node discovery:** find a DRM render node whose driver is `pvrsrvkm`
  (`/sys/class/drm/renderD*/device/driver`). BLOCKED reason
  `pvr-not-present`. Open `O_RDWR|O_CLOEXEC`, failure
  `pvr-open-failed-<errno>`. Auto-selection should prefer `sw_sync` when
  present and only fall back to this one.
- **Per timeline:** a fresh fd. `SRVKM_INIT{2}` (`-ENOTTY`/`-EINVAL` →
  `pvr-no-native-sync`), then `FORCE_SW_ONLY`, then `SW_SYNC_CREATE_FENCE`
  per point, checking that the returned `sync_pt_idx` equals the expected
  point. `SW_SYNC_INC` loops for `signal_to`. Struct sizes and request codes
  should be checked at build time against `pvr_drm.h` (32/4/48/8 bytes,
  §3.1).
- **Raw ioctls** would sit with the other vendor plumbing (the crate that
  already owns vgem/panthor ioctls). The FenceSource trait needs nothing
  new: no hold limit, and the default `fail()`.
- **Teardown:** INC to the last point (or rely on close), then close.
  `-EPERM` from INC is the expected "nothing left" signal, not a failure.
- **Board checks before relying on it** (none done here; this item is a
  survey): that `SRVKM_INIT{2}` works for the lease user on `renderD128`
  while the GPU is busy with the demo container; that a held fence actually
  holds a tidss commit (in-fence F1/F2); that INC releases it; and that
  close force-completes. Also check whether opening the node or the
  `pr_err` on over-advance disturbs the running GL client.
- **Not designed here:** a GPU-job producer through the Services bridges
  (§3.3), the blob/EGL route, and export fences (§3.4: they can hang
  unsignalled).

## 6. Not read, not claimed

- Torizon's exact meta-ti revision and any Toradex/TI local patches to the
  built module (§1.1).
- The closed userspace (`libsrv_um`, GL/Vulkan, USC) beyond `strings`; the
  container images and their EGL/Vulkan stacks.
- debugfs (`/sys/kernel/debug` is root-only; not read with sudo).
- The firmware image's internal DDK version (`not measured`; there is no
  mismatch line in dmesg).
- Runtime behaviour of any fence mechanism: no DRM node opened, no ioctl
  invoked, no module loaded, no job submitted (read-only rule).
- Whether tidss honours an `IN_FENCE_FD` from this or any source: a board
  run question, still open since the 2026-12-13 in-fence page.
- The exact stalled-CCB rule (how many watchdog periods) behind the
  ~10–20 s GPU-hold estimate.

## 7. Board left as found

Every board command of this survey was a read-only shell read; nothing was
piped into a write and no sudo was used. Confirmed after the last read
(`observed 2026-12-21`): the boot id was the same at the start and at the
end (compared on the host, not quoted here, project rule), so no reboot
happened. No file was created on the board (the contract is this single
page; no raw directory). No module load command was run (88 entries in
`/proc/modules` at the end). No DRM node was opened, no sysfs/debugfs value
written, no connector forced, no container, udev, seat, ostree, U-Boot or
kernel change made. The containers `slint-fx-demo` and `tailscale` were left
running as found. The board never left its Torizon boot chain, so no
restoration was needed.

## End of session (2026-12-21)

`AM62P_SSH_DEST=<lease destination> sh scripts/am62p-torizon-check.sh`, run on
the host at the end of the session, rc=0, output verbatim except the
redacted boot id (observed 2026-12-21):

```
DATE 2026-12-21T09:43:25Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
UPTIME  09:43:25 up  3:59,  1 user,  load average: 1.23, 1.27, 1.22
BOOT_ID <omitted>
PROC_UPTIME 14357.81
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```

(The remoteproc device name is shortened to `r5f`.) Six seconds earlier the
same script had been run with `--boot-id-before` set to the boot id read at
the start of the session. In that mode an equal id gives the verdict
`NOT-UP same boot id, no reboot happened`, rc=1, by design. The mode proves a
reboot, and this survey wanted the opposite. Its answer confirms that no
reboot happened.

A second read-only pass over the same lease (09:48Z to 09:53Z, the same
kinds of shell reads as §2, no DRM node opened, no write) rechecked §2's
facts and then re-ran the plain check. The `PROC_UPTIME` kept rising from the
run above (no reboot), `/proc/modules` still had 88 entries, and the
containers were still up. That run is the last board contact of the session,
rc=0, output verbatim except the redacted boot id and the remoteproc device
name shortened as above (observed 2026-12-21):

```
DATE 2026-12-21T09:53:04Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
UPTIME  09:53:04 up  4:08,  1 user,  load average: 1.36, 1.25, 1.21
BOOT_ID <omitted>
PROC_UPTIME 14936.79
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```

This last plain run is the end-of-session verdict.
