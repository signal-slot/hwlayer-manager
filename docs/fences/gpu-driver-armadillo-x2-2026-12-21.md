# GPU driver survey and fence export — Armadillo-X2

**Portability evidence only.** This page records what the GPU driver on the leased
Atmark Techno Armadillo-X2 (NXP i.MX 8M Plus, Armadillo Base OS 3.24-at.3, kernel
`6.12.105-0-at`) exposes as of 2026-12-21, and whether it can export a GPU job
fence as a sync_file that a KMS atomic `IN_FENCE_FD` commit could wait on. It is a
survey, not an acceptance record: it makes no milestone claim and never counts
toward M1, M2 or M3. Nothing here was run against a connector, no GPU job was
submitted, `/dev/galcore` and the DRM nodes were never opened. Plan #478, item
`gpu-x2`; model page [`gpu-driver-ok3572-c-2026-12-19.md`](gpu-driver-ok3572-c-2026-12-19.md).

Statement tags (house convention):

- `observed 2026-12-21` — read directly off the board over an ssh session, read-only,
  this date. Commands were plain shell reads (cat/ls/readlink/grep/dmesg/zcat/
  strings/find/stat/tr); no target identifier is quoted here (project rule).
- `read from source (linux-6.12-at 6.12.105-r0 @ c81457c3)` — read from the pinned
  tree of §1.1; `file:line` refers to that tree. Short form: `read from source (at-6.12.105)`.
- `inferred` — conclusion drawn from tagged statements; not itself observed or read.
- `not measured` — nothing on the board or in the source settles it.

## 0. Short result

**Which driver:** the NXP/Vivante out-of-tree **galcore** driver, version
`6.4.11.p4.1190909`, **built into the kernel** (`CONFIG_MXC_GPU_VIV=y`). It owns
the misc-style character device `/dev/galcore` (major 199) and also registers a
small DRM driver named `vivante` on `card0` / `renderD128` that only does GEM
buffer management. Display is `imx-drm` on `card1`. Upstream `etnaviv` is built in
too but binds nothing. `observed 2026-12-21` + `read from source (at-6.12.105)`.

**Which GPU:** the galcore device node `40000000.mix_gpu_ml` drives three cores
(`gpu3d`, `gpu2d`, `vipsi` DT nodes, all `okay`); the sysfs `info` file shows only
the 2D core, GC520 (model `520`, revision `5341`, product `5202`). The 3D core's
identity (GC7000UL per the resource description) is **not measured** on this board:
no sysfs file reports it and reading it needs a galcore ioctl. `observed 2026-12-21`.

**Can it export a GPU job fence as a sync_file? Partial.**

- **Yes, a real sync_file:** `gcvHAL_CREATE_NATIVE_FENCE` (command 37 through the
  single `IOCTL_GCHAL_INTERFACE` ioctl on `/dev/galcore`) wraps a galcore *signal*
  object in a `dma_fence` (`viv_fence`, driver name `viv_gpu_sync`), calls
  `sync_file_create` and installs an `O_CLOEXEC` fd. It is the only
  `sync_file_create` in the galcore tree. `CONFIG_SYNC_FILE=y` on the board, so the
  path is compiled in. `observed 2026-12-21` + `read from source (at-6.12.105)`.
- **CPU-held / CPU-released, no GPU job:** the signal can be a *user signal*
  (`gcvHAL_USER_SIGNAL` / `CREATE`) that the same process later sets with
  `gcvHAL_USER_SIGNAL` / `SIGNAL` — the fence then signals. No GPU work is needed
  for that route. `read from source (at-6.12.105)`.
- **GPU-job-backed: only through a commit.** The same signal fires from the GPU
  event interrupt when a `gcvHAL_SIGNAL` record is queued with
  `gcvHAL_EVENT_COMMIT` / `gcvHAL_COMMIT`, i.e. after the GPU front end reaches an
  EVENT command placed behind the committed work. There is no "fence of job N"
  ioctl; tying the fence to a GPU job means submitting to the GPU, which needs
  the vendor command-stream knowledge that libGAL holds. `read from source (at-6.12.105)`.
- **Limits:** the fence is always signalled without an error (no
  `dma_fence_set_error` anywhere in galcore), it has **no timeout**, and nothing
  signals it if the owning process exits first. Details in §3–§4.

## 1. Scope and sources

### 1.1 Source pin

`read from source (at-6.12.105)` means Atmark Techno's public kernel tree
`github.com/atmark-techno/linux-6.12-at`, tag **`6.12.105-r0`** (tag object
`f407f2092fa6b493cbd5842b57317abd485df15d`), commit
**`c81457c34d65b452e985ff129784ba7b6ccc7d66`** (committed 2026-08-24, top-level
`Makefile` 6.12.105), fetched 2026-12-21 as a blobless sparse clone and read in
`drivers/mxc/gpu-viv/` (short form `G/` below; `G/os/` is
`G/hal/os/linux/kernel/`, `G/k/` is `G/hal/kernel/`, `G/sh/` is
`G/hal/kernel/inc/shared/`).

Why this pin matches the board:

- The board kernel is `6.12.105-0-at`, built 2026-08-24 07:48 UTC
  (`observed 2026-12-21`, `uname -v` and the dmesg banner); the tag is
  Atmark's `-r0` package release of 6.12.105, committed the same day 04:28 UTC
  (`read from source (at-6.12.105)`). `inferred`: Alpine's `-r0` package suffix
  becomes the `-0-at` kernel release string.
- The board prints `Galcore version 6.4.11.p4.1190909` at boot
  (`observed 2026-12-21`); the pin defines `gcvVERSION_STRING "6.4.11.p4.1190909"`
  (`G/k/inc/gc_hal_version.h:66`). The board's sysfs `version` file reads the same
  string.
- The userspace stack reports `$VERSION$6.4.11:1190909:846e12e113$` (libGAL,
  libEGL, libGLESv2, libVSC) — same driver build number (§2.6).

Caveats, recorded rather than resolved:

- The pin is the source Atmark publishes for that kernel release; the binary on the
  board was not rebuilt from it, so a local build difference cannot be excluded.
  Kbuild options that change struct layouts (`gcdENABLE_SW_PREEMPTION`,
  `gcdENABLE_VG`, ...) come from `G/Kbuild` and `G/config`, read but not
  re-derived for this exact build (`inferred` where §3.2 gives sizes).
- Compared with NXP `nxp-imx/linux-imx` tag `lf-6.12.49-2.2.0` (commit
  `df24f9428e38740256a410b983003a478e72a7c0`, fetched 2026-12-21, the release the
  board's `/opt/firmware/etc/imxlib_version` names, §2.6), the whole
  `drivers/mxc/gpu-viv/` tree is byte-identical except
  `G/os/gc_hal_kernel_device.c`, where Atmark adds teardown fixes (a NULL check in
  the sysfs cleanup, `_DebugfsCleanup` moved earlier, a dangling `devices[]`
  pointer cleared). None touches the fence, signal or ioctl path
  (`read from source (at-6.12.105)` vs `lf-6.12.49-2.2.0`).

### 1.2 What was surveyed

Board side (all read-only, 2026-12-21): driver identity and parameters, device
nodes and bound drivers, DT nodes, GPU identity, kernel config, sysfs state,
userspace GPU libraries, dmesg. Source side: the ioctl entry and
`gcsHAL_INTERFACE`, the signal objects, the native-fence create/wait path, the
event path that ties a signal to a GPU commit, the `vivante` DRM driver, and
implicit-fence handling on dma-bufs. Out of scope per the item: implementation,
module loading, opening `/dev/galcore` or any DRM node, GPU job submission,
sysfs/debugfs writes, connector use, udev/seat changes; the board's console and
KVM were not used.

## 2. Board observations (all `observed 2026-12-21`)

### 2.1 Which driver drives the GPU

| Question | Answer on this board |
|---|---|
| Driver | Vivante **galcore**, **built into the kernel**: `/proc/modules` lists only `xt_connmark` and `fsl_jr_uio`; `/lib/modules/6.12.105-0-at/modules.builtin` lists `kernel/drivers/mxc/gpu-viv/galcore.ko`; `/sys/module/galcore` has `parameters/` and `uevent` but no `version`, `srcversion` or `holders` (built-in shape) |
| `modules.builtin.modinfo` | `galcore.description=Vivante Graphics Driver`, `license=Dual MIT/GPL`, `file=drivers/mxc/gpu-viv/galcore`, `import_ns=DMA_BUF`, 61 `parm=` entries; no `version=` line |
| Version | dmesg at 2.03 s: `Galcore version 6.4.11.p4.1190909`; then `[drm] Initialized vivante 1.0.0 for 40000000.mix_gpu_ml on minor 0`; the device's sysfs `version` reads `6.4.11.p4.1190909` |
| Device node | `/dev/galcore`, char 199:0, `crw------- root:root` (root only); `/proc/devices` lists `199 galcore`; the class device is `/sys/devices/virtual/gpu_class/galcore` |
| Platform binding | `/sys/bus/platform/drivers/galcore/` holds `40000000.mix_gpu_ml`; `/sys/bus/platform/drivers/mxc-gpu/` holds `38000000.gpu3d`, `38008000.gpu2d`, `38500000.vipsi` (each `power/runtime_status` = `suspended`) |
| etnaviv | `CONFIG_DRM_ETNAVIV=y`, but `/sys/bus/platform/drivers/etnaviv` and `etnaviv-gpu` bind nothing (the GPU DT nodes are `fsl,imx8-gpu`, not etnaviv's compatible) |
| Selected parameters | `gpuTimeout=30000`, `recovery=0`, `stuckDump=0`, `powerManagement=1`, `mmu=1`, `softReset=1`, `major=199`, `devCoreCounts=16,0`, `dev2DCoreCounts=4,0`, `hwDevCounts=1,1`, `contiguousSizes=268435456,0`, `debugLevel=0`, `isrPoll=0` (register and memory base parameters exist and are not quoted here) |

### 2.2 Which GPU

- `/sys/devices/platform/40000000.mix_gpu_ml/info` reads one block:
  `gpu : 16`, `model : 520`, `revision : 5341`, `product : 5202`, `eco : 0`.
  Core index 16 is `gcvCORE_2D` (`G/sh/gc_hal_enum_shared.h:1597`, counting from
  `gcvCORE_MAJOR` = 0 with `gcvCORE_3D_MAX = gcvCORE_3D15`), so this is the GC520
  2D core. `read from source (at-6.12.105)`: the `info` show routine overwrites its
  buffer for every core (`len = fs_printf(ptr, ...)` with the same `ptr`,
  `G/os/gc_hal_kernel_device.c:147-168`), so only the last core survives; the 3D
  and VIP cores are not shown by design of that code, not absent.
- DT: `mix_gpu_ml@40000000` compatible `fsl,imx8mp-gpu fsl,imx8-gpu-ss`, status
  `okay`, with `cores`, `memory-region`, `reg`, `reg-names`; `gpu3d@38000000` and
  `gpu2d@38008000` compatible `fsl,imx8-gpu`, `vipsi@38500000` compatible
  `fsl,imx8-gpu fsl,imx8-vipsi`, all `okay`.
- Interrupts: three GICv3 lines `galcore:0`, `galcore:3d-1`, `galcore:2d`, all
  with count 0 on every CPU — no GPU work has completed since boot (uptime 44 min
  at the start of the survey).
- `idle`: On 16,364,250 ns, Off 2,697,062,064,635 ns; `clients`: empty table;
  `meminfo`: system pool 268435456 B total, 38144 B used.
- **3D core identity: not measured.** No readable file reports it; the resource
  description's GC7000UL is the expected answer (`inferred`).

### 2.3 DRM nodes

| Node | Device | Driver |
|---|---|---|
| `card0` (226:0, `root:video 0660`) | `40000000.mix_gpu_ml` | `galcore` (DRM name `vivante` 1.0.0) |
| `renderD128` (226:128, `root:video 0666`) | `40000000.mix_gpu_ml` | `galcore` |
| `card1` (226:1, `root:video 0660`) with `card1-HDMI-A-1`, `card1-LVDS-1` | `display-subsystem` | `imx-drm` |

This matches the 2026-12-12 in-fence page (`card0` galcore, `card1` imx-drm).
`DRM_CAP_SYNCOBJ` on either node was **not probed** (opening a DRM node is outside
this item's rules). `read from source (at-6.12.105)`: the `vivante` DRM driver sets
`driver_features = DRIVER_GEM | DRIVER_RENDER` for kernels ≥ 5.4
(`G/os/gc_hal_kernel_drm.c:804`), so no `DRIVER_SYNCOBJ` (§3.6).

No process held `/dev/galcore` or any `/dev/dri` node during the survey (scan of
`/proc/*/fd` symlinks); no compositor runs on this image.

### 2.4 Kernel config (`/proc/config.gz`)

Set: `CONFIG_SYNC_FILE=y`, `CONFIG_DMA_SHARED_BUFFER=y`, `CONFIG_DMABUF_HEAPS=y`
(`_SYSTEM`, `_CMA`, `_DSP`), `CONFIG_DRM=y`, `CONFIG_MXC_GPU_VIV=y`,
`CONFIG_DRM_ETNAVIV=y`, `CONFIG_DRM_IMX=y`, `CONFIG_DRM_IMX_LCDIF=y`,
`CONFIG_DRM_IMX_LCDIFV3=y`, `CONFIG_STAGING=y`.
Not set: `CONFIG_DEBUG_FS` (so no `CONFIG_SW_SYNC` line at all, as the 2026-12-12
pages found), `CONFIG_DRM_VGEM`, `CONFIG_UDMABUF`, `CONFIG_DMA_FENCE_TRACE`,
`CONFIG_ANDROID_BINDER_IPC`. No `CONFIG_SYNC` (the pre-4.9 Android staging sync)
line exists.

galcore has exactly one Kconfig symbol, `MXC_GPU_VIV` (`G/Kconfig`); it has no
Kconfig option for native fences. The fence code is switched by the generic
kernel config in `G/Kbuild:159-168`: with `CONFIG_SYNC` absent and
`CONFIG_SYNC_FILE` set, Kbuild adds `-DgcdLINUX_SYNC_FILE=1` and builds
`gc_hal_kernel_sync.o`. `inferred`: on this board the native-fence path is
compiled in. Other relevant Kbuild facts: `USE_NEW_LINUX_SIGNAL` defaults to 0
(`G/Kbuild:248-252`, `G/k/inc/gc_hal_options.h:92-93`), which keeps the
`gcvHAL_USER_SIGNAL` dispatch (§3.3); `VIVANTE_ENABLE_DRM ?= 1` (`G/config:61`)
gives the `vivante` DRM node; `gc_hal_kernel_allocator_dmabuf.o` is built with
`CONFIG_DMA_SHARED_BUFFER` (`G/Kbuild:112-114`).

### 2.5 sysfs / debugfs

- debugfs is not built (`CONFIG_DEBUG_FS` unset); `/sys/kernel/debug` does not
  exist, so galcore's `/sys/kernel/debug/gc/` is absent.
- galcore instead exposes files on the platform device:
  `clients`, `database`, `database64x`, `dump_trigger`, `idle`, `info`, `meminfo`,
  `poweroff_timeout`, `version`, `vidmem`, `vidmem64x`. Only reads were done.
  `dump_trigger`, `poweroff_timeout` and `vidmem` are writable (mode `-rw-r--r--`)
  and were **not** written. Read values: `poweroff_timeout` "power off timeout:
  300 ms."; `database` "GPU Idle: 0 ns"; `dump_trigger` returned usage text.
- **Reading `dump_trigger` is not side-effect free (my mistake in this session).**
  Its *show* handler, not only its store handler, does the dump: for each core it
  disables power management, stores the power state, sets `gcvPOWER_ON_AUTO`, calls
  `gckKERNEL_DumpState`, then re-enables power management and restores the stored
  state (`G/os/gc_hal_kernel_device.c:801-871`, `read from source (at-6.12.105)`).
  One `head -c` of that file at about 2701–2714 s of uptime therefore powered the
  GPU cores on for a few seconds, wrote about 1050 lines of GPU state, command
  buffer and link-queue dump into the kernel log, and pushed the boot messages out
  of the dmesg ring. Afterwards: `idle` On time 4,607,307,386 ns (was 16,364,250
  ns before the read), Off time growing, all three `mxc-gpu` devices back to
  `suspended`, galcore interrupt counts still 0, no kernel message after 2713.8 s.
  No job was submitted and nothing persistent changed (§7). Later surveys must not
  read `dump_trigger` (on any galcore board) — treat it as a write.
- No sysfs file exposes signals, timelines or fences.

### 2.6 Userspace GPU libraries

- The Alpine host rootfs has **no** GPU userspace (no libGAL/libEGL under
  `/usr/lib`; `apk` lists no GPU package). The NXP stack ships on a read-only
  squashfs mounted at `/opt/firmware`, which containers bind in.
- `/opt/firmware/etc/imxlib_version`: `6.12.49-2.2.0+atmark2` (NXP Linux Factory
  6.12.49_2.2.0 libraries, Atmark build 2).
- `/opt/firmware/usr/lib/aarch64-linux-gnu/`: `libGAL.so`, `libEGL.so.1.5.0`,
  `libGLESv2.so.2.0.0`, `libGLESv1_CM.so.1.1.0`, `libVSC.so`, `libGLSLC.so`,
  `libCLC.so`, `libOpenCL.so.3.0.0`, `libOpenVX.so.1.3.0`, `libOpenVG.3d.so.1.1.0`,
  `libvulkan_VSI.so.1.3.3`, `libgbm.so.1.0.0`, `libgbm_viv.so`,
  `libg2d-viv.so.2.5.0`, `libSPIRV_viv.so`, `libVDK.so.1.2.0`; Vulkan ICD file
  `/opt/firmware/etc/vulkan/icd.d/imx_icd.json`.
- Version stamps (`strings`): libGAL, libEGL, libGLESv2 and libVSC carry
  `$VERSION$6.4.11:1190909:846e12e113$`; libg2d-viv carries the same with a
  `-dirty` suffix; libvulkan_VSI and libgbm_viv carry no stamp.
- libEGL strings include `EGL_ANDROID_native_fence_sync`, `EGL_KHR_fence_sync`,
  `EGL_KHR_reusable_sync`, `EGL_KHR_wait_sync` and trace text for
  `eglDupNativeFenceFDANDROID`. libvulkan_VSI strings include
  `VK_KHR_external_fence_fd`, `VK_KHR_external_semaphore_fd`, `vkGetFenceFdKHR`,
  `vkImportFenceFdKHR`, `vkGetSemaphoreFdKHR`, `vkImportSemaphoreFdKHR`.
  **Blob strings only** — runtime behaviour was not exercised (`inferred`: these
  are the userspace face of §3.3's native-fence ioctls; untested).
- Container images present (`podman images`, read-only listing): a Debian-based
  application image; the two containers are exited. No GL client ran during the
  survey.

### 2.7 dmesg

Read at the start of the session, the ring buffer held 424 lines from boot (not
wrapped). GPU-related lines: the `gpu_reserved` reserved-memory line (256 MiB,
nomap), `Galcore version 6.4.11.p4.1190909` and `[drm] Initialized vivante 1.0.0
for 40000000.mix_gpu_ml on minor 0`. No galcore warnings, no fence or sync
messages. Later in the session my read of the `dump_trigger` file filled the ring
with a GPU state dump and pushed these boot lines out (§2.5, §7).

## 3. Read from source (at-6.12.105)

### 3.1 Driver identity and the ioctl entry

- Boot banner `pr_info("Galcore version %s\n", gcvVERSION_STRING)`
  (`G/os/gc_hal_kernel_driver.c:888`); class `gpu_class` and device `galcore`
  created with `class_create`/`device_create` (`:938-954`).
- `/dev/galcore` fops: `open = drv_open`, `release = drv_release`,
  `unlocked_ioctl = compat_ioctl = drv_ioctl` (`G/os/gc_hal_kernel_driver.c:856-869`).
- `drv_open` (`:535-`) allocates per-fd private data recording the opener's PID and
  calls `gckKERNEL_AttachProcess(kernel, TRUE)` on every core, which creates the
  process database (`G/k/gc_hal_kernel.c:3956-4000`). Closing the last client
  broadcasts `gcvBROADCAST_LAST_PROCESS`, which sets power state
  `gcvPOWER_OFF_BROADCAST` (`G/os/gc_hal_kernel_os.c:4427-4432`), and the detach
  path destroys the process database (`G/k/gc_hal_kernel.c` in
  `gckKERNEL_AttachProcessEx`), which destroys that process's user signals
  (`G/k/gc_hal_kernel_db.c:1283-1295`).
- **One ioctl:** `IOCTL_GCHAL_INTERFACE` = **30000**, a raw number, not an
  `_IOWR` encoding (`G/sh/gc_hal_driver_shared.h:89`); also
  `IOCTL_GCHAL_PROFILER_INTERFACE` 30001 and `IOCTL_GCHAL_TERMINATE` 30002
  (`:90-91`). The argument is a `DRIVER_ARGS`
  (`G/os/gc_hal_kernel_os.h:124-129`):

  ```c
  typedef struct _DRIVER_ARGS {
      gctUINT64 InputBuffer;       /* user pointer to gcsHAL_INTERFACE */
      gctUINT64 InputBufferSize;
      gctUINT64 OutputBuffer;      /* user pointer, may equal InputBuffer */
      gctUINT64 OutputBufferSize;
  } DRIVER_ARGS;                   /* 32 bytes */
  ```

- `drv_ioctl` (`G/os/gc_hal_kernel_driver.c:665-854`): copies `DRIVER_ARGS`;
  rejects either size **larger** than `sizeof(gcsHAL_INTERFACE)` (`:715-721`) but
  accepts smaller ones; copies `InputBufferSize` bytes in, dispatches
  `gckDEVICE_Dispatch(devices[iface.devIndex], &iface)`, copies
  `OutputBufferSize` bytes out. The ioctl returns 0 even when the HAL command
  failed: the command's own result is in `iface.status`
  (`G/k/gc_hal_kernel.c:3870-3872`); only `gcvSTATUS_INTERRUPTED` becomes
  `-ERESTARTSYS`, and argument/copy failures return `-ENOTTY`
  (`ret` initialised to `-ENOTTY`, `:667`). **A caller must check `iface.status`.**
- `gckDEVICE_Dispatch` (`G/k/gc_hal_kernel.c:5578-5649`): picks the kernel object
  from `hardwareType` and `coreIndex` (`gcvHARDWARE_3D`/`3D2D`/`VIP` →
  `Device->kernels[coreIndex]`, other types through `Device->map[type]`), then
  `gckKERNEL_Dispatch` (`:2921-`).

### 3.2 `gcsHAL_INTERFACE` and the fence-relevant members

`gcsHAL_INTERFACE` (`G/sh/gc_hal_driver_shared.h:1139-1271`): a 40-byte header then
`union _u`. Offsets below come from compiling the pinned shared headers on an LP64
host with the headers' default options (`inferred` for the exact board build, see
§1.1 caveat; the fence members contain no option-dependent fields).

| Offset | Field | Type |
|---|---|---|
| 0 | `command` | `gceHAL_COMMAND_CODES` (u32) |
| 4 | `hardwareType` | `gceHARDWARE_TYPE` (`gcvHARDWARE_3D2D`=1, `3D`=2, `2D`=3) |
| 8 | `devIndex` | u32 |
| 12 | `coreIndex` | u32 |
| 16 | `status` | `gceSTATUS` (i32, out) |
| 20 | `engine` | `gceENGINE` (`gcvENGINE_RENDER`=0) |
| 24 | `ignoreTLS` | `gctBOOL` |
| 28 | `commitMutex` | `gctBOOL` |
| 32 | `devCtxt` | u64 |
| 40 | `u` | union (whole struct 384 bytes in that host compile) |

Command codes (`gceHAL_COMMAND_CODES`, `G/sh/gc_hal_enum_shared.h:1838-`):
`gcvHAL_CHIP_INFO`=0, `gcvHAL_VERSION`=1, `gcvHAL_EVENT_COMMIT`=17 (`:1875`),
`gcvHAL_COMMIT`=18, **`gcvHAL_USER_SIGNAL`=20** (`:1884`), `gcvHAL_SIGNAL`=21
(`:1887`), **`gcvHAL_CREATE_NATIVE_FENCE`=37** (`:1928`),
**`gcvHAL_WAIT_NATIVE_FENCE`=38** (`:1931`). User-signal subcommands
(`:1486-1493`): `CREATE`=0, `DESTROY`=1, `SIGNAL`=2, `WAIT`=3, `MAP`=4, `UNMAP`=5.

```c
/* G/sh/gc_hal_driver_shared.h:713-731, 24 bytes */
typedef struct _gcsHAL_USER_SIGNAL {
    gceUSER_SIGNAL_COMMAND_CODES command;   /* 0  */
    IN OUT gctINT32  id;                    /* 4  signal id (out on CREATE) */
    IN gctBOOL       manualReset;           /* 8  */
    IN gctUINT32     wait;                  /* 12 ms, for WAIT */
    IN gctBOOL       state;                 /* 16 for SIGNAL: 1 set, 0 reset */
    IN gceSIGNAL_STATUS status;             /* 20 out on WAIT */
} gcsHAL_USER_SIGNAL;

/* :1001-1008, 16 bytes */
typedef struct _gcsHAL_CREATE_NATIVE_FENCE {
    IN gctUINT64     signal;                /* 0  signal id */
    OUT gctINT32     fenceFD;               /* 8  */
} gcsHAL_CREATE_NATIVE_FENCE;

/* :1011-1017, 8 bytes */
typedef struct _gcsHAL_WAIT_NATIVE_FENCE {
    IN gctINT32      fenceFD;
    IN gctUINT32     timeout;               /* ms */
} gcsHAL_WAIT_NATIVE_FENCE;
```

`inferred`: because `drv_ioctl` accepts any size up to `sizeof(gcsHAL_INTERFACE)`,
a caller can pass `40 + sizeof(member)` bytes and does not need the full,
option-dependent union size.

### 3.3 Signals: the object a native fence wraps

- A *signal* is a kernel `gcsSIGNAL` (done flag, wait queue, spinlock,
  `manualReset`, `status`, refcount, and with `gcdLINUX_SYNC_FILE` + `SYNC_FILE`
  a `struct dma_fence *fence` slot) identified by an integer id from the
  per-`gckOS` id database (`gckOS_CreateSignal`,
  `G/os/gc_hal_kernel_os.c:5338-5383`; `signal->fence = NULL` at `:5369`).
- `gcvHAL_USER_SIGNAL` dispatch (`G/k/gc_hal_kernel.c:3187-3248`, compiled because
  `USE_NEW_LINUX_SIGNAL` is 0): `CREATE` → `gckOS_CreateUserSignal`
  (`G/os/gc_hal_kernel_os.c:5839`) and records it in the caller's process DB;
  `DESTROY`/`UNMAP` → remove from process DB and drop a reference; `SIGNAL` →
  `gckOS_SignalUserSignal` → `gckOS_Signal(os, id, state)` (`:5950-5952`); `WAIT`
  → `gckOS_WaitUserSignal` with a millisecond timeout (`:5901-`); `MAP` → take a
  reference from another process.
- `gckOS_Signal(…, State=TRUE)` (`G/os/gc_hal_kernel_os.c:5480-5570`): under the
  signal lock sets `done = 1`, wakes waiters, **takes `signal->fence` and clears
  the slot** (`:5522-5537`), then outside the lock `dma_fence_signal(fence)` and
  `dma_fence_put(fence)` (`:5543-5552`). With `State=FALSE` it only clears `done`.
- The only other caller that signals a user signal is the event path:
  `gckEVENT_Notify` handles a queued `gcvHAL_SIGNAL` record by calling
  `gckOS_Signal` (kernel signal) or `gckOS_UserSignal` (process signal)
  (`G/k/gc_hal_kernel_event.c:1970-2003`). `gckOS_UserSignal` may first set the
  signal's `status` to `gcvSIGNAL_RECOVERY`/`CANCEL` (`G/os/gc_hal_kernel_os.c:5594-5622`),
  but that status is never copied into the fence.
- There is no `case gcvHAL_SIGNAL` in `gckKERNEL_Dispatch`: `gcvHAL_SIGNAL` is only
  valid as an event-queue record (`G/k/gc_hal_kernel_event.c:971-976` asserts the
  allowed record commands).

### 3.4 The sync_file export: `gcvHAL_CREATE_NATIVE_FENCE`

- Each galcore kernel object (one per core) creates a timeline at init
  (`gckOS_CreateSyncTimeline`, `G/k/gc_hal_kernel.c:886-888`;
  `G/os/gc_hal_kernel_os.c:6631-6645`): name `gccore-<core>`, one
  `dma_fence_context_alloc(1)` context, 64-bit seqno
  (`G/os/gc_hal_kernel_sync.c:221-236`; struct at
  `G/os/gc_hal_kernel_sync.h:111-120`).
- Dispatch (`G/k/gc_hal_kernel.c:3686-3695`): `gckOS_CreateNativeFence(os,
  Kernel->timeline, u.CreateNativeFence.signal, &fd)` and returns `fenceFD`.
- `gckOS_CreateNativeFence` (`G/os/gc_hal_kernel_os.c:6661-6716`): looks the
  signal id up (`:6675-6677`), `viv_fence_create` (`:6680`), **`sync_file_create`
  (`:6686`)**, `get_unused_fd_flags(O_CLOEXEC)` and `fd_install` (`:6690-6697`).
  This is the **only `sync_file_create` in `G/`** (grep).
- `viv_fence_create` (`G/os/gc_hal_kernel_sync.c:299-369`): allocates a
  `struct viv_fence { struct dma_fence base; spinlock_t lock; timeline *parent;
  gctSIGNAL signal; }` (`G/os/gc_hal_kernel_sync.h:124-134`), takes a reference on
  the signal (`gckOS_MapSignal`, `:312-315`), `dma_fence_init` on the timeline's
  context with the next seqno (`:326-332`), then under the signal lock stores the
  fence in `signal->fence` (dropping any older fence stored there,
  `:338-356`). **If the signal is already `done`, the fence is signalled at once,
  freed, and `NULL` is returned** (`:358-366`) — `gckOS_CreateNativeFence` then
  fails with `gcvSTATUS_OUT_OF_MEMORY` and `fenceFD = -1` (`:6681-6682`,
  `:6702-6715`). So a fence can only be exported from a signal that is still
  unset.
- `viv_fence_ops` (`G/os/gc_hal_kernel_sync.c:243-297`): driver name
  `viv_gpu_sync`, timeline name `gccore-<n>`, `signaled`/`enable_signaling` read
  the signal's `done` flag, `wait = dma_fence_default_wait`, `release` drops the
  signal reference and frees.
- One signal holds **one** fence at a time: creating a second native fence on the
  same unset signal detaches the first (its `dma_fence_put`, `:355-356`), and that
  first fence is then never signalled by `gckOS_Signal`. `inferred`: a source must
  use one signal per exported fence.
- The exported fd is an ordinary sync_file over a plain `dma_fence`; nothing in it
  is galcore-specific to a consumer. `inferred`: `imx-drm` can take it as a
  plane `IN_FENCE_FD` like any other sync_file (the 2026-12-12 page observed
  `IN_FENCE_FD` on both planes); whether LCDIF honours it is **not measured**.

### 3.5 Waiting, timeouts and errors

- `gcvHAL_WAIT_NATIVE_FENCE` (`G/k/gc_hal_kernel.c:3697-3707`,
  `G/os/gc_hal_kernel_os.c:6795-6851`): CPU-side wait in the kernel on any
  sync_file fd, with a millisecond timeout; returns `gcvSTATUS_TIMEOUT` /
  `INTERRUPTED`. It is not a GPU-side wait. (Its loop tests the container fence's
  `dma_fence_is_signaled(fence)` rather than each array member, `:6827`; harmless
  for a single fence.)
- **No error ever reaches the fence.** `gckOS_Signal` calls `dma_fence_signal`
  only; there is no `dma_fence_set_error` anywhere in `G/` (grep). A recovery or
  cancel status set by `gckOS_UserSignal` stays on the signal. `inferred`: an
  F3a-style "fence signals with an error" case cannot be produced through galcore.
- **No timeout on an exported fence.** Nothing arms a timer on a native fence;
  `gpuTimeout` (30000 ms on this board, §2.1; default `gcdGPU_TIMEOUT` 30000,
  `G/k/inc/gc_hal_options.h:490-496`) feeds the GPU-hang monitor
  (`_MonitorTimerFunction`, `G/k/gc_hal_kernel.c:204-`), which only watches
  pending GPU interrupts. With `recovery=0` (§2.1) a hang is dumped, not
  recovered (`_SetRecovery`, `G/k/gc_hal_kernel.c:414-427`). `inferred`: a
  CPU-held fence stays unsignalled until the owner signals it.
- **No release on process exit.** On close of the last `/dev/galcore` fd of a
  process, its user signals are destroyed through the process DB (§3.1), which
  only drops a reference (`gckOS_DestroySignal`, `G/os/gc_hal_kernel_os.c:5404-5455`);
  the fence holds its own reference (`gckOS_MapSignal`) and nothing signals it.
  `inferred`: if a holder dies before signalling, the exported fence stays
  unsignalled for good, and a KMS commit waiting on it would wait as long as the
  kernel's commit path lets it. Unlike `sw_sync`, closing the producer does not
  release consumers. This is the main hazard for a harness source.

### 3.6 Tying the signal to a GPU job (the event path)

- `gcvHAL_EVENT_COMMIT` (`G/k/gc_hal_kernel.c:3084-3132`) and `gcvHAL_COMMIT`
  (`:3134-`, sub-commits at `:2702`) take a user pointer to a linked list of
  `gcsQUEUE { gctUINT64 next; gcsEVENT_INTERFACE iface; }`
  (`G/sh/gc_hal_driver_shared.h:1384-1390`; `gcsHAL_EVENT_COMMIT` at `:564-579`).
- `gckEVENT_Commit` (`G/k/gc_hal_kernel_event.c:1567-`) copies each record from
  user space, appends it with `gckEVENT_AddList`, and `gckEVENT_Submit`
  (`:1225-1472`) reserves command-buffer space, writes an EVENT command
  (`gckWLFE_Event` / `gckMCFE_Event` / `gckASYNC_FE_Event`) and executes it on the
  GPU front end (`gckCOMMAND_Execute*`). When the GPU raises that event's
  interrupt, `gckEVENT_Notify` signals the record's signal (§3.3), which signals
  the native fence.
- `inferred`: this is how libGAL implements `eglDupNativeFenceFDANDROID` and
  `vkGetFenceFdKHR` — create a signal, queue it behind the work, export it with
  `CREATE_NATIVE_FENCE`. Even an event-only commit puts a command into the GPU
  ring, i.e. it is a GPU job under this plan's rules; it was not done.

### 3.7 What is absent

- **No fence ioctls on the `vivante` DRM node.** Its ioctl table has ten
  `VIV_GEM_*` entries (`CREATE`, `LOCK`, `UNLOCK`, `CACHE`, `QUERY`, `TIMESTAMP`,
  `SET_TILING`, `GET_TILING`, `ATTACH_AUX`, `REF_NODE`,
  `G/os/gc_hal_kernel_drm.c:732-741`), and `driver_features = DRIVER_GEM |
  DRIVER_RENDER` (`:804`): no syncobj, no submit, no fence.
- **No implicit fences on dma-bufs.** The only `dma_resv` use in `G/` is a
  lock/unlock around a dma-buf import (`G/os/allocator/default/gc_hal_kernel_allocator_dmabuf.c:127,161`);
  galcore never adds a fence to a buffer's reservation object (no
  `dma_resv_add_fence`, grep). `inferred`: galcore cannot serve as the producer
  for the implicit-sync scenarios either; buffers it renders carry no write fence.
- No sync-file import on the GPU side: `WAIT_NATIVE_FENCE` is a CPU wait in the
  ioctl (§3.5); how libGAL implements `EGL_KHR_wait_sync` was not read.

## 4. Feasibility answer

**Question: can this driver export a GPU job fence as a sync_file a KMS atomic
`IN_FENCE_FD` commit could wait on?**

**Partial.**

- **Yes, a sync_file** (`read from source (at-6.12.105)`, §3.4): one
  `IOCTL_GCHAL_INTERFACE` call with `gcvHAL_CREATE_NATIVE_FENCE` turns an unset
  galcore signal into a standard sync_file fd. The kernel config that enables it
  is present (`CONFIG_SYNC_FILE=y`, `observed 2026-12-21`).
- **Yes, holdable and releasable from the CPU, no GPU job** (§3.3): create a user
  signal, export a fence on it, hold, then `USER_SIGNAL`/`SIGNAL` with `state=1`
  releases it. This is a software-timeline-like source (like `sw_sync`, not a
  producer), but it exists on this kernel, which has no `sw_sync`.
- **A GPU-job-backed fence needs a GPU commit** (§3.6): the same fence signals
  from the GPU event interrupt if the signal is queued with
  `gcvHAL_EVENT_COMMIT`. That is a real producer fence, but it needs command-buffer
  handling (reserve, EVENT command, FE execution) that only libGAL knows in full;
  raw-ioctl use is implementation-scale work with GPU-hang risk.
- **Limits** (§3.5): no error can be carried (F3a stays BLOCKED for this source);
  no driver timeout, so the harness owns the hold ceiling; **no release on process
  exit**, so a crashed holder leaves a fence that never signals (needs a reboot);
  `/dev/galcore` is root-only (`observed 2026-12-21`); one fence per signal.

**Verdict for the repo's purposes:** *feasible as a CPU-released fence source*
(`--fence-source galcore`), the only fence source this kernel offers at all; it
could take F1, F2 and F4 from BLOCKED to a real verdict on the X2, with the
same "not a producer" caveat as `sw_sync`. *Not feasible cheaply as a GPU-job
producer*: that route goes through GPU command submission. F3a stays BLOCKED.
None of this was run (`not measured`); no milestone claim rides on this page.

## 5. What a harness source would need (design sketch — all `inferred`)

For the design-note item; not implemented (implementation is a non-goal here).
Against `tools/drm-harness/src/fence_source.rs` (read only).

- **Discovery:** `/dev/galcore` present (BLOCKED `galcore-not-present`); open
  `O_RDWR` as root (BLOCKED `galcore-open-failed-<errno>`; mode is 0600 root).
  Opening attaches the process to every core and creates a process DB (§3.1);
  it does not power the GPU on by itself.
- **Version check:** `gcvHAL_VERSION` (1) and compare against `6.4.11` before
  trusting the struct layout (BLOCKED `galcore-version-<x>`).
- **Ioctl plumbing** (raw, `ioctl(fd, 30000, &DRIVER_ARGS)`): one
  `gcsHAL_INTERFACE` buffer, header `hardwareType = gcvHARDWARE_3D` (2),
  `devIndex = 0`, `coreIndex = 0`, `engine = 0`; pass `InputBufferSize =
  OutputBufferSize = 40 + sizeof(member)`; after every call check the ioctl
  return **and** `iface.status` (negative = failure).
- **Timeline over signals:** *create(point)* → `USER_SIGNAL{CREATE, manualReset=1}`
  → id; `CREATE_NATIVE_FENCE{signal=id}` → `fenceFD` (unsignalled; must be done
  before the signal is set, §3.4). Keep `point → id`. *signal_to(point)* →
  `USER_SIGNAL{SIGNAL, id, state=1}` for every id ≤ point, then
  `USER_SIGNAL{DESTROY, id}`. *signal_all* → the same for all ids.
- **Hold limit:** the driver imposes none; `hold_limit_ms()` is the harness's own
  choice. The danger is the reverse: a harness crash leaves fences unsignalled
  forever (§3.5), so teardown must signal everything on every exit path,
  including panic/signal handlers, before closing `/dev/galcore`.
- **Error case:** cannot signal with an error → report "cannot signal an error"
  (F3a BLOCKED), like `sw_sync`/vgem.
- **BLOCKED reasons:** `galcore-not-present`, `galcore-open-failed-<errno>`,
  `galcore-version-<x>`, `galcore-no-native-fence` (`CREATE_NATIVE_FENCE` returns
  a non-success status, e.g. a kernel without `CONFIG_SYNC_FILE`),
  `galcore-setup-failed-<step>`.
- **Board checks before relying on it** (none done): that the fd is unsignalled
  after create, that `SIGNAL` releases it promptly, that `imx-drm` waits on it,
  that nothing else signals user signals, and that teardown leaves the GPU power
  state as found.
- **Variant not designed here:** a GPU-job-backed fence through
  `gcvHAL_EVENT_COMMIT` with a `gcvHAL_SIGNAL` record (§3.6), or through EGL
  `eglDupNativeFenceFDANDROID` from the `/opt/firmware` blobs inside a container.
  Both submit GPU work.

## 6. Not read, not claimed

- The 3D core's chip identity (no readable file; would need a galcore ioctl).
- `DRM_CAP_SYNCOBJ` on either DRM node (not probed; the source answer is in §3.7).
- libGAL/libEGL/libvulkan internals; all EGL/Vulkan statements are blob strings.
- Whether the board's binary differs from the pin (no rebuild, no symbol compare).
- The exact `sizeof(gcsHAL_INTERFACE)` of the board build (host compile only).
- Any runtime behaviour: no ioctl was invoked, `/dev/galcore` was not opened, no
  signal or fence was created, no GPU job was submitted.
- Whether LCDIF (`imx-drm`) honours an in-fence from this source; F1–F4 on this
  board remain not measured.

## 7. Board left as found

Every board command of this survey was a shell read
(cat/ls/readlink/grep/dmesg/zcat/strings/find/stat/tr/head/mount/podman images/podman ps);
nothing was written, mounted, loaded or opened for write; `/dev/galcore` and
`/dev/dri/*` were not opened; no sysfs value was written; no connector was used;
no file was created on the board. The console and the KVM were not used. The
board is not the Verdin AM62P, so the Torizon restoration rule does not apply;
the board was never rebooted.

**One deviation, `observed 2026-12-21`:** reading the galcore `dump_trigger` sysfs
file ran its dump handler (§2.5): a few seconds of GPU power-on with the stored
power state restored afterwards, and a kernel-log dump that pushed the boot
messages out of the dmesg ring. That was a side effect of a read, not a write or a
GPU job, and it left nothing persistent; but the dmesg ring is not as found, and
the boot lines quoted in §2.7 are now only in this page (and, if logged, in the
board's own `/var/log`, not checked).

### 7.1 End-of-session confirmation (`observed 2026-12-21`)

Over ssh, at 09:46 UTC on 2026-12-21, after the last survey read:

| Check | Start of session | End of session |
|---|---|---|
| `uname -r` | `6.12.105-0-at` | `6.12.105-0-at` |
| `uptime` | up 44 min | up 52 min (no reboot; continuous) |
| `/proc/modules` | `xt_connmark`, `fsl_jr_uio` | `xt_connmark`, `fsl_jr_uio` (same set) |
| galcore `version` | `6.4.11.p4.1190909` | `6.4.11.p4.1190909` |
| galcore interrupts (`galcore:0`, `galcore:3d-1`, `galcore:2d`) | 0, 0, 0 | 0, 0, 0 |
| galcore `clients` | empty | empty |
| `mxc-gpu` runtime status (3 devices) | `suspended` ×3 | `suspended` ×3 |
| `/sys/kernel/debug` | absent | absent |
| dmesg | 424 lines from boot | ring wrapped by the `dump_trigger` dump (§2.5); last message at 2713.8 s, none since |
| `card1-HDMI-A-1` status | not read | `connected` (read only; not touched) |

Board up, same kernel, same module set, no GPU client, GPU idle and suspended:
as found, except the dmesg ring contents noted above.
