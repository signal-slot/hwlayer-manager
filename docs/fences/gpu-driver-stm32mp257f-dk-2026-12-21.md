# GPU driver survey and fence export — STM32MP257F-DK

**Portability evidence only.** This page records what the GPU driver on the leased
STM32MP257F-DK board (ST OpenSTLinux, kernel 6.6.129) exposes as of 2026-12-21,
and whether it can export a GPU job fence as a sync_file that a KMS atomic
`IN_FENCE_FD` commit could wait on. It is a survey, not an acceptance record. It
makes no milestone claim and never counts toward M1, M2 or M3. Nothing here was
run against a connector, no GPU job was submitted, and no galcore ioctl was
issued. Plan #478, item `gpu-stm32`. It follows
[`gpu-driver-ok3572-c-2026-12-19.md`](gpu-driver-ok3572-c-2026-12-19.md).

Statement tags (house convention):

- `observed 2026-12-21`: read directly off the board over an ssh session,
  read-only, on this date (board `date -u` read 2026-12-21, so the board clock
  agreed with the host this time). Commands were plain shell reads
  (cat/ls/readlink/zcat/grep/strings/sha256sum/modinfo/dmesg/pidof/uptime), plus
  one `scp` *from* the board of the galcore module file, so that `strings` could
  run on the host. No target identifier is quoted here (project rule).
- `read from source (gcnano @ dc7084b)`: read from the pinned tree of §1.1.
  `file:line` refers to that tree, under `gcnano-driver-stm32mp/`. Prefixes used
  below: `K/` = `hal/kernel/`, `OS/` = `hal/os/linux/kernel/`,
  `SH/` = `hal/kernel/inc/shared/`.
- `inferred`: a conclusion drawn from tagged statements. It was not itself
  observed or read.
- `not measured`: not looked at, or not possible read-only.

## 0. Short result

**Which driver:** Vivante **galcore** from ST's `gcnano-driver-stm32mp` package,
version **6.4.21** (version `6.4.21`, patch `1`, build `1058597`; recipe release `6.4.21-r1`).
It is an **out-of-tree loadable module** (`/lib/modules/6.6.129/updates/galcore.ko`,
taint `O`), bound as platform driver `galcore` to the DT node `vivante,gc`.
It is **not a DRM driver**. The GPU is reached through the character device
`/dev/galcore` (major 199). The only DRM node, `card0`, belongs to
`stm32-display` (LTDC). `etnaviv.ko` is shipped but not loaded.
`observed 2026-12-21`.

**Which GPU:** chip model `0x8000`, revision `0x6205`, product `0x80003`, eco 0
(debugfs `gc/info`). This matches the identity in the resource registration
(GC8000UL family). `observed 2026-12-21`.

**Can it export a GPU job fence as a sync_file? Yes, partially.**
`gcvHAL_CREATE_NATIVE_FENCE` (HAL command 37 through ioctl 30000) wraps a galcore
*signal* in a `dma_fence` on a per-core `viv_gpu_sync` timeline, then installs a
real `sync_file` fd. That fd is a standard sync_file, so it can be passed as
`IN_FENCE_FD`. The signal behind it fires in one of two ways:

- **GPU-backed:** a `gcvHAL_SIGNAL` record attached to a `gcvHAL_EVENT_COMMIT`
  event queue. The kernel signals it from the GPU's event interrupt when the
  front end retires that point of the command stream.
- **CPU-backed:** directly from userspace with
  `gcvHAL_USER_SIGNAL / gcvUSER_SIGNAL_SIGNAL`.

The fence has no kernel timeout and cannot carry an error. A fence whose signal
never fires (for example, its owner is killed) stays unsignalled for good.
Only the newest fence made on a given signal is ever signalled.
`read from source (gcnano @ dc7084b)` + `inferred`; the details are in §3 and §4.
The board's module has the path compiled in: it imports `sync_file_create` and
contains `viv_fence_*` (`observed 2026-12-21`).

## 1. Scope and sources

### 1.1 Source pin

`read from source (gcnano @ dc7084b)` means the GitHub repository
`STMicroelectronics/gcnano-binaries` at commit
**`dc7084b153d26087c12c1b08256cedf17fa12b06`** ("GCNANO-DRIVER: update for
several Power Domains management", 2026-02-09), directory `gcnano-driver-stm32mp/`.
The tree was fetched 2026-12-21 as a blobless clone into the machine's dependency
cache (`$CONNECTED_DEPS_DIR`).

The match was worked out like this:

- **Recipe pin.** ST's layer `meta-st-stm32mp` at tag
  `openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10` (commit
  `49046b2a0ad4dc29117025c94838b9befff86f23`) is the release that matches the
  board's Starter Package v26.06.10. Its
  `recipes-bsp/drivers/gcnano-driver-stm32mp_6.4.21.bb` sets
  `SRCREV = 36c58f64e9e9512a4aead194f47bee9b26615ee5`, `GCNANO_VERSION = 6.4.21`,
  `GCNANO_RELEASE = r1`, and builds with `SOC_PLATFORM=st-mp2 DEBUG=0`.
  `read from source (meta-st-stm32mp v26.06.10)`.
- **The board's module is older than that SRCREV.** Commit `36c58f6` adds GPU
  devfreq (`devm_devfreq_add_device`, the warning "Failed to add devfreq
  device"). The board's `galcore.ko` contains none of those strings, and
  `/sys/class/devfreq/` is empty, although the DT node's `power-domain-names`
  starts with `perf` as that code expects (`observed 2026-12-21`).
- **It matches `dc7084b` exactly.** That commit's only driver change from
  `21a4734`/`7c181ca` (the 6.4.21 release commits) is the clock name in
  `devm_clk_get(dev, "bus")` (was `"axi"`) (`OS/platform/st/gc_hal_kernel_platform_mp2.c:594`).
  A missing clock is a fatal probe error there (`:595-599`). The board's DT
  `clock-names` is `bus core`, the driver probed, and `strings -n 3` of the
  module has a standalone `bus` and no standalone `axi` (`observed 2026-12-21`).
  `inferred`: the board's module was built from `dc7084b`, or from a tree whose
  driver files equal it.
- **Fence code is the same on every 6.4.21 commit.** `git diff --stat` shows
  that no commit from `7c181ca` to `36c58f6` touches `OS/gc_hal_kernel_sync.[ch]`,
  `OS/gc_hal_kernel_os.c`, `OS/gc_hal_kernel_driver.c`, `SH/*.h`,
  `K/gc_hal_kernel_event.c` or `Kbuild`. The `36c58f6` change to
  `K/gc_hal_kernel.c` only reorders teardown in `gckKERNEL_Destroy`.
  `read from source (gcnano @ dc7084b)` and the two neighbouring commits.
  So every fence statement below holds for all of them.

Caveats, recorded rather than resolved:

- The board kernel is **6.6.129** (`#1 SMP PREEMPT Thu Mar 5 15:03:43 UTC 2026`).
  The kernel tree itself was not fetched. The galcore source is out of tree and
  takes `CONFIG_SYNC_FILE`/`CONFIG_DMA_SHARED_BUFFER` from the kernel's config at
  build time (`Kbuild:103-105,138-147`). The board's config has both set (§2.4).
- The build options are inferred from `Kbuild` + `config` with the recipe's
  `EXTRA_OEMAKE`, not read from a build log. The struct sizes in §3.2 were
  computed with those flags from the pinned headers by a host C compiler on
  x86_64 (LP64). aarch64 is also LP64 with the same alignment for these field
  types (`inferred`). The sizes were not checked on the board.
- The module file's build host string (`gc/version` "built at ...") is a build
  machine name and is deliberately not quoted.

### 1.2 What was surveyed

Board side (all read-only, 2026-12-21): module identity, version and parameters;
device nodes and their drivers; GPU identity; DT node; kernel config; driver
debugfs/sysfs state; userspace GL/EGL/Vulkan libraries; dmesg. Source side: the
ioctl entry, the `gcsHAL_INTERFACE` layout, the user-signal and native-fence
commands, the sync timeline and `dma_fence` ops, the event (GPU) signal path,
process teardown, and timeouts. Out of scope for this item: implementation,
module loading, GPU jobs, galcore ioctls, sysfs/debugfs writes, connector use,
udev/seat changes. The serial console was leased for safety but **not used**:
ssh worked the whole session.

## 2. Board observations (all `observed 2026-12-21`)

### 2.1 Which driver drives the GPU

| Question | Answer on this board |
|---|---|
| Driver | Vivante **galcore**, `description: Vivante Graphics Driver`, `license: Dual MIT/GPL`, `vermagic: 6.6.129 SMP preempt mod_unload modversions aarch64`, `import_ns: DMA_BUF` |
| Module or built in | **Loadable module**, `/lib/modules/6.6.129/updates/galcore.ko` (592912 bytes, sha256 `34ea139665a56088168ae15266f1cd6b4776f7a6db20991a6b15ad93eac73e8f`). It shows in `/proc/modules` as `galcore 389120 5 - Live ... (O)`: out-of-tree, refcount 5, no dependencies |
| Version | `$VERSION$6.4.21:1058597$`, and a dotted version string of version `6.4.21`, patch `1`, build `1058597`; source paths in the module point to `gcnano-driver-stm32mp/6.4.21-r1/`; debugfs `gc/version` reads that same dotted string, and the platform path `.../platform/st/gc_hal_kernel_platform_mp2.c` |
| `srcversion`/`version` | Neither exists in `/sys/module/galcore/` |
| Binding | `/sys/bus/platform/drivers/galcore/` lists the single GPU platform device (`48280000.gpu`); the driver directory also has a writable `gpuClockScale` attribute (not touched) |
| OF aliases | `of:N*T*Cvivante,gc` and `of:N*T*Cvivante,gcC*` |
| Parameters (`/sys/module/galcore/parameters/`) | `major=199`, `type=0` (char driver), `mmu=1`, `recovery=1`, `powerManagement=1`, `softReset=1`, `stuckDump=0`, `debugLevel=0`, `isrPoll=0`, `smallBatch=1`, `allMapInOne=1`, `flatMapping=1`, `processPageTable=1`, `sharedPageTable=1`, `cmdQueueSizeByPage=1`, `contiguousSize=4194304`, `registerMemSize=131072`, `registerAPB=3145728`, `irqLine=-1` (IRQ taken from DT), `devCoreCounts=16,0`, `dev2DCoreCounts=4,0`, `hwDevCounts=1,1`, `enableNN=255`, `vGPUType=0`, `fastClear=-1`, `compression=-1`. The register base parameter is non-zero; it is a bus address of the SoC, so it is left out |
| etnaviv | `CONFIG_DRM_ETNAVIV=m` and `etnaviv.ko` is installed, but it is **not loaded** (absent from `/proc/modules`, no `etnaviv` platform driver directory). galcore owns the `vivante,gc` node |

### 2.2 Which GPU

- debugfs `gc/info`: `gpu 0`, `model 8000`, `revision 6205`, `product 80003`,
  `eco 0`. This agrees with the resource registration's identity and with the
  pre-existing dmesg dump line `GPU[0] core0 (ChipModel=0x8000 ChipRevision=0x6205)`
  (§2.7).
- DT node `soc@0/bus@42080000/gpu@48280000`: `compatible = "vivante,gc"`,
  `clock-names = bus core`, `power-domain-names = perf scmi_devpd d1_pd`,
  `status = okay`. Also present: `contiguous-area`, `resets`,
  `access-controllers`, `#cooling-cells`, `throttle,max_state`. There is no
  `interrupt-names`.
- One interrupt line `galcore:0` (GICv2 SPI 215), with about 158k interrupts
  since boot on CPU0. The GPU has been working under weston.
- Runtime PM: `power/runtime_status = suspended` at the time of the read. The GPU
  idles down when weston is idle.

### 2.3 Device nodes

| Node | Driver | Mode |
|---|---|---|
| `/dev/galcore` | galcore char device, 199:0 | `crw-rw-rw- root:video` (world read/write) |
| `/dev/dri/card0` | `stm32-display` (LTDC), connector `HDMI-A-1` | `crw-rw---- root:video` |
| render node | **none**: `/sys/class/drm` holds only `card0` and `card0-HDMI-A-1` | — |

There is no misc device for galcore (`/sys/class/misc` has none), and no
`/dev/galcore<n>`. `inferred`: there is no GPU DRM node, so the DRM syncobj
route does not exist for this GPU. That is also the build default:
`VIVANTE_ENABLE_DRM ?= 0` (`config:60`) makes `gcdENABLE_DRM=0`
(`Kbuild:276-280`), `read from source (gcnano @ dc7084b)`.

### 2.4 Kernel config (`/proc/config.gz`)

Set: `CONFIG_SYNC_FILE=y`, `CONFIG_DMA_SHARED_BUFFER=y`, `CONFIG_DRM=y`,
`CONFIG_DRM_STM=m`, `CONFIG_DRM_ETNAVIV=m`, `CONFIG_DEBUG_FS=y`,
`CONFIG_PM_DEVFREQ=y`, `CONFIG_DEVFREQ_GOV_USERSPACE=y`.
Not set: `CONFIG_SW_SYNC`, `CONFIG_DRM_VGEM`, `CONFIG_UDMABUF`,
`CONFIG_DMABUF_HEAPS`, `CONFIG_DMA_FENCE_TRACE`. This agrees with the
2026-12-12 in-fence page (no `sw_sync`, no `sync/` in debugfs, again absent
today).

Driver sync options: galcore has no Kconfig symbol. Its sync support is a
compile-time define, set when the kernel has `CONFIG_SYNC_FILE`:
`gcdLINUX_SYNC_FILE=1` and `gc_hal_kernel_sync.o` is linked
(`Kbuild:138-147`, `read from source (gcnano @ dc7084b)`). The board's module
confirms this: its strings include the imports `sync_file_create`,
`sync_file_get_fence`, `dma_fence_init`, `dma_fence_signal`,
`dma_fence_signal_locked`, `dma_fence_context_alloc`,
`dma_fence_wait_timeout`, `dma_fence_array_ops`, and the symbols
`viv_fence_ops`, `viv_fence_create`, `viv_sync_timeline_create`,
`gckOS_CreateNativeFence`, `gckOS_WaitNativeFence`, `gckOS_CreateUserSignal`,
`gckOS_SignalUserSignal`, and the driver name `viv_gpu_sync`.
`gcdANDROID_NATIVE_FENCE_SYNC` is 0 on non-Android builds
(`K/inc/gc_hal_options.h:914-919`); it affects only the userspace EGL
behaviour, not the kernel ioctl.

### 2.5 Driver debugfs and sysfs (read-only)

- debugfs is mounted at `/sys/kernel/debug`. `gc/` holds `clients`, `clk`,
  `database`, `database64x`, `dump_trigger`, `idle`, `info`, `load`, `meminfo`,
  `mmu`, `poweroff_timeout`, `reserved_mem_usage`, `version`, `vidmem`,
  `vidmem64x`.
- **Only `info`, `version`, `clients` and `meminfo` were read.** The source
  shows they only read state (`OS/gc_hal_kernel_device.c:127-168,170-220,
  222-326,721-753`). The others were **left unread on purpose**, because reading
  them changes state:
  - reading `dump_trigger` dumps the GPU state to dmesg (`:977` onward);
  - `load` and `clk` query hardware and can change the power state (`:830`
    onward, `:1421` onward);
  - `idle` restarts its counting period ("Idle time since last call", `:789-828`).
- `gc/clients`: one client, `weston`. `gc/meminfo`: pool `SYSTEM0` total 64 MiB,
  about 52 MiB used; `VIRTUAL` 0.
- `/sys/kernel/debug/dri/` has `0` (the LTDC card). `/sys/kernel/debug/sync/`
  does not exist.

### 2.6 Userspace libraries (gcnano userland)

- The libraries live in `/vendor/lib/` and are linked from `/usr/lib/`:
  `libGAL.so`, `libEGL.so.1.5.0`, `libGLESv1_CM.so.1.1.0`,
  `libGLESv2.so.2.0.0`, `libVSC.so`, `libGLSLC.so`, `libCLC.so`,
  `libOpenCL_VSI.so.3.0.0`, `libOpenVG.so.1.1.0`, `libSPIRV_viv.so`,
  `libgbm.so.1.0.0`, `libgbm_viv.so`, `libvulkan_VSI.so.1.3.3`. The Khronos
  loader is `/usr/lib/libvulkan.so.1.3.275`, with
  `/etc/vulkan/icd.d/VeriSilicon_icd.json`. All files are dated 2026-04-02.
- `libGAL.so` and `libEGL.so.1.5.0` both carry `$VERSION$6.4.21:1058597$`, the
  same build as the kernel module. sha256: `libGAL.so`
  `092b9aec6025ad1cadde4936e250c18a81b865e6af674382a53a7b793ffa9131`,
  `libEGL.so.1.5.0`
  `4af6240dc95617cb4a6174434828e5eaea86a950f4060b27b8318ee6c7c4628b`,
  `libGLESv2.so.2.0.0`
  `e4c0ebe4cc7afdc5b1b9f7b1bc501c3264c829a2996fed40fc325172fe0c3e4d`.
- `strings` on `libEGL.so.1.5.0` contains `EGL_ANDROID_native_fence_sync`,
  `EGL_KHR_fence_sync`, `EGL_KHR_reusable_sync`, `EGL_KHR_wait_sync` and
  `eglDupNativeFenceFDANDROID`. `libGAL.so` contains `gcoOS_CreateNativeFence`,
  `gcoOS_WaitNativeFence` and `gcoOS_ClientWaitNativeFence`. **These are
  strings only.** Runtime behaviour was not exercised (`inferred`: the EGL route
  to a native fence fd plausibly exists; untested).
- weston is running (`weston-graphical-session.service` active) and has
  `/vendor/lib/libGAL.so` mapped and one `/dev/galcore` fd open. The GL stack is
  live and is galcore's only client (§2.5).

### 2.7 dmesg (limited)

The ring buffer (about 1680 lines) no longer holds the boot messages; the board
had been up about 38.5 hours. The galcore probe banner could therefore not be
quoted. It does hold a **GPU STATE DUMP** (`GPU[0] core0 (ChipModel=0x8000
ChipRevision=0x6205)`, "FE not idle", call stack through
`gc_dump_trigger_show_debugfs`) at about 09:35 UTC on 2026-12-21. That is about
8 minutes **before this session's first command** (09:43:10 UTC). So someone
read `gc/dump_trigger` before this survey; this survey did not cause it, and
this survey never read that file. The count of such dumps was 1 at the end of
the session as well.

## 3. Read from source (gcnano @ dc7084b)

### 3.1 Ioctl entry and the HAL interface

- `/dev/galcore` is a plain char device: `register_chrdev(major, "galcore", ...)`,
  `class_create`/`device_create` (`OS/gc_hal_kernel_driver.c:932-972`). It has
  one `unlocked_ioctl`/`compat_ioctl` handler, `drv_ioctl`
  (`:588`, `:820-830`).
- The ioctl numbers are **raw integers, not `_IOWR` encodings**:
  `IOCTL_GCHAL_INTERFACE 30000`, `IOCTL_GCHAL_PROFILER_INTERFACE 30001`,
  `IOCTL_GCHAL_TERMINATE 30002` (`SH/gc_hal_driver_shared.h:89-92`).
- The argument is
  `struct DRIVER_ARGS { u64 InputBuffer; u64 InputBufferSize; u64 OutputBuffer; u64 OutputBufferSize; }`
  (32 bytes, `OS/gc_hal_kernel_os.h:133-138`). Both sizes **must equal
  `sizeof(gcsHAL_INTERFACE)` exactly**, or the call fails (`OS/gc_hal_kernel_driver.c:647-658`;
  `gcdIGNORE_DRIVER_VERSIONS_MISMATCH 0`, `K/inc/gc_hal_options.h:1401`). The
  whole struct is copied in, dispatched by `gckDEVICE_Dispatch` → `gckKERNEL_Dispatch`
  (`OS/gc_hal_kernel_driver.c:710`; `K/gc_hal_kernel.c:5739`, `:2949`), and copied back (`OS/gc_hal_kernel_driver.c:722`). The result
  comes back in `iface.status` (a `gceSTATUS`), not as an errno. An
  interrupted wait returns `-ERESTARTSYS` (`OS/gc_hal_kernel_driver.c:713-717`).
- `gcsHAL_INTERFACE` (`SH/gc_hal_driver_shared.h:1133-1271`) has 7 leading
  32-bit fields: `command`, `hardwareType`, `coreIndex`, `status`, `engine`,
  `ignoreTLS`, `commitMutex`. Then come `union u` at offset 32, `devCtxt`
  (u64) and `api`. `devIndex` and `pid` are compiled out
  (`gcdENABLE_MULTI_DEVICE_MANAGEMENT 0`, `K/inc/gc_hal_options.h:1560`;
  `gcdENABLE_DRM_FILE_DB 0`, `:1672`). With the build flags of §1.1 the computed
  layout is: **`sizeof(gcsHAL_INTERFACE) = 376`**, `u` at 32 (union 328 bytes),
  `devCtxt` at 360, `api` at 368 (host compile of the pinned headers, see the
  caveat in §1.1; `inferred` for aarch64).
- The union size depends on every member, including the profiler structs
  (`VIVANTE_PROFILER=1`, `Kbuild:215`). `inferred`: a raw client must copy the
  exact 376-byte layout and check it against the build. A different gcnano
  build can change the size, and the driver then refuses every call.
- HAL command codes (enum `gceHAL_COMMAND_CODES`, `SH/gc_hal_enum_shared.h:1952`
  onward; values computed from the same compile): `gcvHAL_CHIP_INFO 0`,
  `gcvHAL_VERSION 1`, `gcvHAL_QUERY_CHIP_IDENTITY 2`, `gcvHAL_EVENT_COMMIT 17`,
  `gcvHAL_USER_SIGNAL 20`, `gcvHAL_SIGNAL 21`, **`gcvHAL_CREATE_NATIVE_FENCE 37`**,
  **`gcvHAL_WAIT_NATIVE_FENCE 38`**. User-signal subcommands
  (`SH/gc_hal_enum_shared.h:1593-1600`): `CREATE 0`, `DESTROY 1`, `SIGNAL 2`,
  `WAIT 3`, `MAP 4`, `UNMAP 5`.

### 3.2 The fence-relevant payloads

| Union member | Layout (`SH/gc_hal_driver_shared.h`) | Size/offsets (computed) |
|---|---|---|
| `gcsHAL_USER_SIGNAL` (`:704-722`) | `command` (enum), `id` (in/out i32), `manualReset` (bool), `wait` (u32 ms), `state` (bool), `status` | 24 bytes; 0, 4, 8, 12, 16, 20 |
| `gcsHAL_CREATE_NATIVE_FENCE` (`:985-992`) | `signal` (in u64, the signal id), `fenceFD` (out i32) | 16 bytes; 0, 8 |
| `gcsHAL_WAIT_NATIVE_FENCE` (`:995-1001`) | `fenceFD` (in i32), `timeout` (in u32 ms) | 8 bytes; 0, 4 |
| `gcsHAL_SIGNAL` (`:725-749`) | `signal`, `auxSignal`, `process` (u64 each), `fromWhere` | event-queue record, used inside `gcsQUEUE` (`:1364`) for `gcvHAL_EVENT_COMMIT` |

### 3.3 Signals, and how a native fence is made from one

- A **signal** is a kernel `gcsSIGNAL` with `done`, a wait queue, a refcount and
  (when built with `CONFIG_SYNC_FILE`) a single `fence` pointer. Its integer id
  comes from a global id database (`OS/gc_hal_kernel_os.c:5492-5547`).
  `gcvUSER_SIGNAL_CREATE` → `gckOS_CreateUserSignal` (`:5991`) and records the
  signal in the caller's process DB as `gcvDB_SIGNAL`
  (`K/gc_hal_kernel.c:3238-3250`).
- **`gcvHAL_CREATE_NATIVE_FENCE`** (`K/gc_hal_kernel.c:3713-3720`) calls
  `gckOS_CreateNativeFence(os, Kernel->timeline, signal, &fd)`
  (`OS/gc_hal_kernel_os.c:6652-6697`):
  1. look up the signal id;
  2. `viv_fence_create` (`OS/gc_hal_kernel_sync.c:299-364`) takes a reference on
     the signal (`gckOS_MapSignal`), and `dma_fence_init`s a `viv_fence` on the
     kernel's timeline context with `seqno = ++timeline->seqno`;
  3. it stores the fence in `signal->fence` (or signals the fence at once if the
     signal is already `done`);
  4. `sync_file_create(fence)` (`:6675`) and `fd_install` (`:6686`); the fd is
     `O_CLOEXEC`.
  The timeline is one per GPU core, named `gccore-<n>`, from
  `dma_fence_context_alloc(1)` (`K/gc_hal_kernel.c:896-898`;
  `OS/gc_hal_kernel_os.c:6622-6636`; `OS/gc_hal_kernel_sync.c:221-236`).
- **Fence ops** (`OS/gc_hal_kernel_sync.c:243-297`): driver name `viv_gpu_sync`,
  timeline name `gccore-<n>`. `signaled`/`enable_signaling` read `signal->done`
  through `_QuerySignal`. `wait = dma_fence_default_wait`. `release` drops the
  signal reference. **No op and no other code calls `dma_fence_set_error`.**
  A grep over `OS/` finds none, so a galcore fence always signals with status
  1, never with an error.
- **Signalling.** `gckOS_Signal(os, id, TRUE)` (`OS/gc_hal_kernel_os.c:5634-5720`)
  sets `done = 1`, wakes the waiters, takes `signal->fence` out (setting it to
  NULL), and calls `dma_fence_signal` + `dma_fence_put` (`:5700-5707`). It is
  reached in two ways:
  - **GPU-backed (job fence):** a `gcsQUEUE` chain holding `gcvHAL_SIGNAL`
    records is passed with `gcvHAL_EVENT_COMMIT` (`K/gc_hal_kernel.c:3133-3180`).
    `gckEVENT_Commit` copies each record into the event list and
    `gckEVENT_Submit`s it (`K/gc_hal_kernel_event.c:1568-1645`). Submit places
    an event in the kernel command queue (`:1238`, `:1408-1424`). When the GPU
    raises that event's interrupt, `gckEVENT_Notify` handles the record with
    `gckOS_UserSignal` → `gckOS_Signal` (`:1970-2003`). So the fence signals
    when the GPU front end has executed everything committed before that event.
    That is a real GPU-completion fence, and this is the mechanism the vendor EGL
    uses (`inferred` from the userspace strings of §2.6).
  - **CPU-backed:** `gcvHAL_USER_SIGNAL` with `command = SIGNAL, state = 1` →
    `gckOS_SignalUserSignal` → `gckOS_Signal` (`K/gc_hal_kernel.c:3260-3265`;
    `OS/gc_hal_kernel_os.c:6100-6103`). No GPU work is involved.
  - `state = 0` (`gckOS_Signal(..., FALSE)`) only clears `done`. A fence that
    has already been signalled stays signalled (`:5690-5692`).
- **`gcvHAL_WAIT_NATIVE_FENCE`** (`K/gc_hal_kernel.c:3722-3730`;
  `OS/gc_hal_kernel_os.c:6778-6833`) imports any sync_file fd
  (`sync_file_get_fence`, `:6791`) and does a CPU-side
  `dma_fence_wait_timeout` with the given ms timeout. It is a CPU wait, not a
  GPU-side wait. Source oddity: the loop tests `dma_fence_is_signaled(fence)`
  (the container) rather than the element `f` (`:6811`). It also does not skip
  fences on galcore's own timeline in this variant. Neither matters for a
  display consumer.

### 3.4 Holding, releasing, and the limits

- **Hold:** create a user signal (manual reset), then `CREATE_NATIVE_FENCE` on
  it. The fd stays unsignalled until the signal fires. **There is no kernel
  timer** on the fence or on the signal, so no force-signal path exists like
  kbase's (the OK3572-C page, §3.4). The holder alone decides when to release.
  `read from source (gcnano @ dc7084b)`.
- **Release:** `USER_SIGNAL / SIGNAL, state = 1` (CPU), or the GPU event
  (above). `inferred`: `signal_to`/`signal_all` map onto one SIGNAL call per
  pending signal.
- **One live fence per signal.** `viv_fence_create` *replaces* `signal->fence`
  and puts the old fence **without signalling it**
  (`OS/gc_hal_kernel_sync.c:335-353`). `inferred`: a second
  `CREATE_NATIVE_FENCE` on the same signal orphans the first fd, which then
  never signals. A source must use one signal per fence (per timeline point).
- **No error path.** Nothing calls `dma_fence_set_error` (§3.3). A cancel or
  recovery only sets `signal->status = gcvSIGNAL_RECOVERY/CANCEL`
  (`OS/gc_hal_kernel_os.c:5748-5775`), which the fence does not see.
  `inferred`: `fail()` cannot be implemented, and F3a stays BLOCKED for this
  source.
- **Owner exit leaves fences pending for good.** When the last `/dev/galcore`
  fd of a process closes, `gckKERNEL_DestroyProcessDB` (`K/gc_hal_kernel.c:4074`)
  runs `gckOS_DestroyUserSignal` for each `gcvDB_SIGNAL`
  (`K/gc_hal_kernel_db.c:1297-1304`). That only drops a reference
  (`OS/gc_hal_kernel_os.c:5558-5590`). The fence's own reference keeps the
  signal alive with `done = 0`, and nothing signals it. `inferred`: a
  KMS commit waiting on such a fence, inside the commit work, would wait with no
  bound. The holder must signal every fence before it exits; a `kill -9` of the
  harness mid-hold would leave the CRTC's commit stuck. This is unlike vgem
  (10 s kernel timeout) and kbase (10 s force-signal).
- **Seqno ordering.** All native fences of a core share one context with a
  rising seqno, but the signals behind them can fire in any order. `inferred`:
  dma-fence users that keep "the latest fence per context" (sync_file merge,
  `dma_resv`) could treat an earlier unsignalled fence as covered by a later
  signalled one. A harness should never merge two galcore fences, and should
  signal them in creation order.
- **Already-signalled edge case.** If the signal is already `done` at create
  time, `viv_fence_create` calls `dma_fence_signal_locked` without holding the
  fence lock (`OS/gc_hal_kernel_sync.c:355-361`). `inferred`: this is harmless
  in practice but could trip lockdep. The harness never creates on a done
  signal anyway.
- **No ownership check.** `CREATE_NATIVE_FENCE` and `USER_SIGNAL/SIGNAL` look the
  id up in a global database without checking which process owns it
  (`OS/gc_hal_kernel_os.c:5650-5660`, `:6663-6665`), and `/dev/galcore` is mode
  0666 on this board (§2.3). `inferred`: any local user can signal (or make
  fences from) another process's signals, including weston's. This is a
  pre-existing property of the vendor driver, recorded but not tried.
- **GPU-backed variant limits.** An `EVENT_COMMIT` with only a signal record
  still sends an event through the GPU front end. `inferred`: that is a GPU
  submission (out of scope here), it wakes the runtime-suspended GPU (§2.2), and
  it shares the command queue and `commitMutex` with weston. GPU hang recovery
  (`recovery=1`, §2.1) and job cancel notify all pending events
  (`K/gc_hal_kernel.c:4256`, `K/arch/gc_hal_kernel_hardware.c:11708`), which
  signals their signals (`K/gc_hal_kernel_event.c:1980-2000`), so a GPU-backed fence cannot outlive a
  hang. It ends signalled, not errored.

### 3.5 Compared with the NXP galcore (Armadillo X2)

This tree is ST's packaging of VeriSilicon's 6.4.21 driver with an ST platform
layer (`OS/platform/st/`). The native-fence code
(`OS/gc_hal_kernel_sync.c`, the `gckOS_*NativeFence` and `gckOS_*Signal`
functions) carries no ST-specific marks. `inferred`: it is generic VeriSilicon
code, and an NXP galcore of a nearby 6.4.x version probably exposes the same
commands. The HAL command numbering and `gcsHAL_INTERFACE` size can differ by
version and build options, so they must be checked per board. This page does
not read the NXP tree and does not depend on the Armadillo X2 item.
`not measured`: the NXP version and layout.

## 4. Feasibility answer

**Question: can this driver export a GPU job fence as a sync_file that an
LTDC `IN_FENCE_FD` commit could wait on?**

- **Yes, for export:** `gcvHAL_CREATE_NATIVE_FENCE` returns a real kernel
  `sync_file` fd wrapping a `dma_fence` (`viv_gpu_sync`), and the module on the
  board has this path compiled in (`read from source (gcnano @ dc7084b)` +
  `observed 2026-12-21`). The LTDC driver takes `IN_FENCE_FD` on all three
  planes (`observed 2026-12-12`,
  [`in-fence-stm32mp257f-dk-2026-12-12.md`](in-fence-stm32mp257f-dk-2026-12-12.md)),
  and the stock atomic helper waits on it
  ([`stm32mp257-ltdc-source.md`](stm32mp257-ltdc-source.md) §1, `inferred`
  there). `inferred`: the two connect without any DRM change.
- **Partially, for "GPU job":** the fence is GPU-backed only if its signal is
  queued with `gcvHAL_EVENT_COMMIT` (a GPU submission). It can equally be
  released from the CPU with `USER_SIGNAL/SIGNAL`. The CPU-released form is a
  **vendor-driver fence held and released by the harness**, which is better than
  sw_sync (a real driver timeline, no debugfs) but still not a GPU producer.
- **Limits** (§3.4): no kernel timeout (an unbounded hold, and a stuck display if
  the holder dies), no error signalling (F3a BLOCKED), one fence per signal, the
  ioctl ABI is a raw 376-byte struct tied to the build, and the GPU is shared
  with weston.

**Verdict for the repo's purposes: partial — feasible as a vendor fence source
for F1, F2 and F4 (create/hold/signal, hold then release), not for F3a.** A
`--fence-source galcore` would be the first fence source on this board, whose
kernel has neither `sw_sync` nor `vgem`. It works through user signals alone,
without submitting GPU work. The GPU-backed variant is possible but needs an
event-queue submission (out of scope until a GPU job is allowed). No board check
of any of this was done. No milestone claim rides on this page.

## 5. What a harness source would need (design sketch — all `inferred`)

Not implemented; implementation is a non-goal of this item. The full judgement
belongs to the plan's design-note item.

- **Discovery:** `/dev/galcore` exists, and `/sys/module/galcore` exists. BLOCKED
  reasons: `galcore-not-present`, `galcore-open-failed-<errno>`.
- **ABI guard:** issue `gcvHAL_VERSION` (1) first with a 376-byte interface. A
  size mismatch fails at the ioctl (§3.1). Report BLOCKED
  `galcore-abi-mismatch` instead of guessing. Pin the layout to the 6.4.21
  build with build-time size asserts in `composition-fd`.
- **create(point):** `USER_SIGNAL/CREATE` (manualReset = 1) → id;
  `CREATE_NATIVE_FENCE{signal = id}` → fd. Keep `point → id`.
- **signal_to(point):** `USER_SIGNAL/SIGNAL{id, state = 1}` for every pending id
  up to `point`, in creation order; then `USER_SIGNAL/DESTROY`.
- **signal_all / teardown / Drop:** signal every pending id before closing
  `/dev/galcore`. This is mandatory: closing first leaves the fences unsignalled
  for good (§3.4).
- **hold_limit_ms:** `None` from the kernel's side. `inferred`: the harness
  should still impose its own cap (the `--hold-ms` default) and treat any crash
  path as dangerous for the display.
- **fail():** `Ok(None)`; F3a BLOCKED (no error path).
- **info_line:** for example `GALCORE-SOURCE version=6.4.21 iface=376 mode=user-signal`.
- **Board checks before relying on it** (none done here): that a create holds
  an LTDC commit, that SIGNAL releases it, that weston's presence does not
  interfere, and that the behaviour matches the source when the harness is
  killed mid-hold (to be run only with a recovery plan).

## 6. Not read, not claimed

- The OpenSTLinux kernel tree for 6.6.129 (not fetched). The kernel-side
  sync_file/atomic behaviour is taken from the repo's existing source pages.
- The board module's exact build tree: §1.1's match to `dc7084b` is by strings,
  DT and behaviour, not by a reproducible build.
- The gcnano userland's internals: all EGL/Vulkan fence statements are strings.
- Any runtime behaviour: no galcore ioctl, no signal, no fence, no GPU job, no
  commit (read-only rule).
- The NXP galcore (§3.5) and the M33 side of the SoC.
- Who triggered the pre-existing debugfs GPU state dump (§2.7).

## 7. Board left as found

Every board command of this survey was a read-only shell read. One `scp` copied
the module file *from* the board to the host. No file was created on the board,
no module was loaded or unloaded, no galcore ioctl was issued, no sysfs/debugfs
value was written, and no state-changing debugfs file (`dump_trigger`, `load`,
`clk`, `idle`) was read. No connector was used and no udev/seat/kernel/boot
setting changed. The serial console was not used.

End-of-session confirmation over ssh, **observed 2026-12-21** (board
`date -u` 2026-12-21T09:49:26Z, after the last survey read):

- `uname -r` = `6.6.129`, the same as at the session start;
- `uptime`: up 1 day 14:35, no reboot during the session (the boot id was the
  same at start and end; its value is omitted);
- `/proc/modules`: the same 121 module names as at the session start (identical
  sorted list; `galcore` still loaded);
- weston still running, the GPU runtime-suspended as before, `/dev/galcore` and
  `/dev/dri/card0` present as before;
- no new GPU state dump in dmesg (the count was 1, the pre-existing one of §2.7).
