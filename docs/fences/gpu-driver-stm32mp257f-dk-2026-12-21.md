# GPU driver survey and fence export — STM32MP257F-DK

**Portability evidence only.** This page records what the GPU driver on the
leased STM32MP257F-DK (ST OpenSTLinux, kernel 6.6.129) exposes as of
2026-12-21, and whether it can export a GPU job fence as a sync_file that a KMS
`IN_FENCE_FD` commit could wait on. It is a survey, not an acceptance record:
it makes no milestone claim and never counts toward M1, M2 or M3. Nothing was
run against a connector, no GPU job was submitted, no ioctl was issued to the
GPU, and no module was loaded. Model page:
[`gpu-driver-ok3572-c-2026-12-19.md`](gpu-driver-ok3572-c-2026-12-19.md).

Statement tags (house convention):

- `observed 2026-12-21` — read directly off the board over an ssh session this
  date with plain shell reads (cat/ls/readlink/grep/od/strings/zcat/modinfo/
  sha256sum/dmesg/ps). Two sessions that day: a first survey session, and a
  re-check session that repeated the key reads (§7). No target identifier is
  quoted here (project rule). Three debugfs reads of the first session had
  driver-side effects; they are recorded in §2.5 and §7. The re-check session
  did not read those three files.
- `read from source (gcnano @ dc7084b)` — read from the pinned driver tree of
  §1.1; `file:line` refers to that tree, relative to `gcnano-driver-stm32mp/`.
  Short form: `read from source (gcnano)`.
- `inferred` — conclusion drawn from tagged statements; not itself observed or read.
- `not measured` — asked for, not established.

## 0. Short result

**Which driver:** Vivante **galcore**, ST's gcnano kernel driver, version
**6.4.21, build 1058597**, built as an **out-of-tree module**
(`/lib/modules/6.6.129/updates/galcore.ko`, tainted `O`). It is not a DRM
driver: the GPU is the character device `/dev/galcore` (major 199). The only
DRM node, `card0`, belongs to the display driver `stm32-display` (LTDC).
`observed 2026-12-21`.

**Which GPU:** model 0x8000, revision 0x6205, product 0x80003, eco 0 (the
GC8000UL family the board record names); DT compatible exactly `vivante,gc`.
`observed 2026-12-21`.

**Can it export a GPU job fence as a sync_file? Partial.**

- **Yes, a sync_file:** `gcvHAL_CREATE_NATIVE_FENCE` turns any galcore *signal*
  into a real `dma_fence` (driver name `viv_gpu_sync`), wraps it with
  `sync_file_create` and installs the fd in the caller. That is the only
  `sync_file_create` in the driver. The module on the board contains these
  symbols, and the kernel has `CONFIG_SYNC_FILE=y`, so the path is compiled in.
  `read from source (gcnano)` + `observed 2026-12-21`.
- **A CPU-held fence, yes:** a *user signal* (`gcvHAL_USER_SIGNAL`, CREATE)
  turned into a fence stays unsignalled until the same process sends
  `USER_SIGNAL` SIGNAL with state 1. The driver puts no timeout on it.
  This is the same class as the OK3572-C kbase KCPU fence: a kernel
  `dma_fence`, **not a GPU job fence**. `read from source (gcnano)`.
- **A GPU-job-backed fence: only one that cannot be held.** If the signal is
  queued with `gcvHAL_EVENT_COMMIT` as a `gcvHAL_SIGNAL` record, the kernel
  writes an EVENT into the GPU ring, and the GPU's interrupt signals it once the
  front end has passed all earlier work. That is how the vendor EGL produces
  `EGL_ANDROID_native_fence_sync` fds. The fence is GPU-backed, but it fires as
  soon as the GPU catches up. Holding it needs a long GPU job (a user command
  buffer through `gcvHAL_COMMIT`), which is implementation-scale work. `read
  from source (gcnano)` + `inferred`.
- **No error path and no auto-release:** the driver never sets a fence error.
  If the owning process closes `/dev/galcore` without signalling, the fence is
  orphaned and never signals (§3.4). `read from source (gcnano)`.

## 1. Scope and sources

### 1.1 Source pin

`read from source (gcnano)` means **STMicroelectronics/gcnano-binaries**,
branch `gcnano-6.4.21-binaries`, commit
**`dc7084b153d26087c12c1b08256cedf17fa12b06`** (2026-02-09, "GCNANO-DRIVER:
update for several Power Domains management"), directory
`gcnano-driver-stm32mp/`. It was fetched 2026-12-21 as a blobless clone, with a
worktree at that commit, into the machine's dependency cache (not `/tmp`).

Why this commit and not the recipe's:

- ST's Yocto layer tag `openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10`
  (meta-st-stm32mp commit `49046b2a0ad4dc29117025c94838b9befff86f23`) pins
  `recipes-bsp/drivers/gcnano-driver-stm32mp_6.4.21.bb` at
  `SRCREV = "36c58f64e9e9512a4aead194f47bee9b26615ee5"` ("6.4.21-scarthgap:
  bring devfreq in driver to handle gpu opp", 2026-06-11), `PV 6.4.21-r1`,
  `DEBUG=0`, `SOC_PLATFORM=st-mp2`. `read from source (meta-st-stm32mp @ 49046b2a)`.
- The board's module does **not** match that SRCREV. `strings` on the module
  finds 0 occurrences of `devfreq` (36c58f6 adds `dev_warn(dev, "Failed to add
  devfreq device: ...")` and `devfreq_target`), and no GPU devfreq device is
  listed under `/sys/class/devfreq` (`observed 2026-12-21`). The module also has
  the older debugfs behaviour (reads of `dump_trigger` and `mmu` print to the
  kernel log, §2.5). 36c58f6 turned that into seq_file text (`read from source
  (gcnano)`, `git diff dc7084b 36c58f6`). The module does contain the
  `"%i Power domain%s provided"` string from the power-domain code that is in
  dc7084b. `inferred`: the board's driver was built from dc7084b or an earlier
  6.4.21 commit (7c181ca/21a4734, whose driver diffs against dc7084b are four
  one-line changes). dc7084b is the newest tree that matches.
- None of the commits from dc7084b to the branch tip (36c58f6, c981b56) touches
  `gc_hal_kernel_sync.*`, the fence code in `gc_hal_kernel_os.c`, the user-signal
  dispatch or `gc_hal_driver_shared.h`. They change `gc_hal_kernel.c` (power and
  devfreq), `gc_hal_kernel_device.c` (debugfs), the platform glue and the dmabuf
  allocator. So the fence findings hold for any of these pins. `read from
  source (gcnano)` (`git diff --stat`).

Caveats, recorded rather than resolved:

- **Kernel version vs pin:** galcore is out of tree. The pin is the driver, not
  the kernel. The board runs **6.6.129** (`uname -r`, built 2026-03-05, module
  vermagic `6.6.129 SMP preempt mod_unload modversions aarch64`,
  `observed 2026-12-21`). The ST 6.6 kernel tree itself was not read. DRM-core
  statements in §4 come from this repo's Linux v6.18 reading and are only
  `inferred` for 6.6.
- **Module identity:** sha256 of the board's `galcore.ko` is
  `34ea139665a56088168ae15266f1cd6b4776f7a6db20991a6b15ad93eac73e8f`
  (`observed 2026-12-21`). It was not rebuilt from the pin to compare, so the
  pin match rests on the string evidence above.
- **Struct layouts** in §3.2 come from a host-side compile of the pinned headers
  (x86-64 gcc 13, LP64) with the build defines `Kbuild` sets (`-DLINUX -DDRIVER
  -DVIVANTE_PROFILER=1 -DUSE_NEW_LINUX_SIGNAL=0 -DgcdLINUX_SYNC_FILE=1
  -DgcdENABLE_3D=1 -DgcdENABLE_DRM=0`). `inferred` to be the same on aarch64
  (same LP64 sizes and alignment). The ioctl entry rejects any other size
  (§3.2), so an implementation must check this on the board first.

### 1.2 What was surveyed

Board side (read-only, 2026-12-21): module identity and parameters, device
nodes and bindings, DT node, kernel config, galcore debugfs, dma-buf debugfs,
userspace GL/EGL/Vulkan libraries, dmesg tail, weston's open fds. Source side:
ioctl entry, `gcsHAL_INTERFACE`, the user-signal and native-fence commands, the
signal object, the event path that signals from the GPU, release and recovery
paths, and timeouts. Out of scope per the item: implementation, module loads,
GPU jobs, ioctls, sysfs/debugfs writes, connector use, udev/seat/boot changes.
The serial console was **not used**: ssh held for the whole session.

## 2. Board observations (all `observed 2026-12-21`)

### 2.1 Which driver drives the GPU

| Question | Answer on this board |
|---|---|
| OS | ST OpenSTLinux Weston, `VERSION_ID=5.0.17-openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10`; model string "STMicroelectronics STM32MP257F-DK Discovery Board" |
| Driver | `galcore`, **loadable module**, `/proc/modules`: `galcore 389120 5 - Live (O)`; file `/lib/modules/6.6.129/updates/galcore.ko`; `modinfo`: description "Vivante Graphics Driver", license "Dual MIT/GPL", aliases `of:N*T*Cvivante,gc` and `of:N*T*Cvivante,gcC*`, `import_ns` `DMA_BUF` |
| Version | `/sys/kernel/debug/gc/version`: version 6.4.21, build 1058597 (patch level 1), `built at f3cbe83c5702`, platform file path `.../gcnano-driver-stm32mp/6.4.21-r1/hal/os/linux/kernel/platform/st/gc_hal_kernel_platform_mp2.c`; module strings `$VERSION$6.4.21:1058597$` and `GCNANOULTRA31_VIP2`. `/sys/module/galcore` has no `version`/`srcversion` files |
| Binding | `/sys/bus/platform/drivers/galcore/` binds the one platform device of the DT node `soc@0/bus@42080000/gpu@48280000`; the driver also exposes a `gpuClockScale` attribute (reads `64`) |
| Device node | `/dev/galcore`, char 199:0, `crw-rw-rw- root:video` (world read/write); `/proc/devices` lists `199 galcore`; class `graphics_class/galcore` |
| Parameters (selection) | `major=199`, `type=0` (char driver, not misc), `mmu=1`, `powerManagement=1`, `recovery=1`, `stuckDump=0`, `debugLevel=0`, `isrPoll=0`, `contiguousSize=4194304`, `devCoreCounts=16,0`, `hwDevCounts=1,1`, `irqLine=-1` (IRQ from DT), `smallBatch=1`, `allMapInOne=1`, `processPageTable=1`, `cmdQueueSizeByPage=1`, `vGPUType=0`, `enableNN=255`, `softReset=1`, `sRAMRequested=1` (bus-address parameters not repeated here) |
| etnaviv | `CONFIG_DRM_ETNAVIV=m`, `etnaviv.ko` is present in the module tree but **not loaded** (`/sys/module/etnaviv` absent); galcore owns the `vivante,gc` node |

### 2.2 Which GPU

- `/sys/kernel/debug/gc/info`: `gpu 0, model 8000, revision 6205, product
  80003, eco 0`. The dump in §2.5 printed `ChipModel=0x8000 ChipRevision=0x6205`.
  This agrees with the board record's 2026-11-05 identity.
- DT node `gpu@48280000`: `compatible` is the single NUL-terminated string
  `vivante,gc` (checked byte-wise with `od -c`), `status = okay`,
  `clock-names = bus core`, `power-domain-names = perf scmi_devpd d1_pd`, plus
  `contiguous-area`, `resets`, `access-controllers`, `#cooling-cells` and
  `throttle,max_state`.
- `/sys/kernel/debug/gc/clk`: core and shader clock 800 MHz. `/proc/interrupts`:
  one GICv2 line `galcore:0` with a non-zero count. Runtime PM status of the GPU
  device: `suspended` (idle).
- The core's hardware type as galcore numbers it (`gcvHARDWARE_3D` or
  `_3D2D`, needed for `gcsHAL_INTERFACE.hardwareType`, §3.2): **not measured**
  (it would take a `gcvHAL_CHIP_INFO` ioctl, which this read-only item does not issue).

### 2.3 DRM and dma-buf

- `/sys/class/drm`: `card0`, `card0-HDMI-A-1`, `version`. `card0` resolves to
  driver `stm32-display`. `/dev/dri/card0` is 226:0, `root:video 0660`. There
  is **no render node and no GPU DRM device**.
- `/sys/kernel/debug/dma_buf/bufinfo`: 3 dma-bufs of 8294400 bytes
  (1920x1080x4), **exporter `galcore`**, each attached to the display controller.
  These are weston's scanout buffers, rendered by the GPU and imported by LTDC.
- weston (the only galcore client, `/sys/kernel/debug/gc/clients`) holds
  `/dev/galcore`, `/dev/dri/card0` twice, and one `anon_inode:sync_file` fd.
  Which driver made that sync_file (a galcore native fence or a KMS out-fence)
  was **not measured**.
- `/sys/kernel/debug/sync/` does not exist; `CONFIG_SW_SYNC` is not set (§2.4),
  as the 2026-12-12 in-fence page found.

### 2.4 Kernel config (`/proc/config.gz`)

Set: `CONFIG_SYNC_FILE=y`, `CONFIG_DMA_SHARED_BUFFER=y`, `CONFIG_DEBUG_FS=y`,
`CONFIG_DRM_STM=m`, `CONFIG_DRM_STM_DSI=m`, `CONFIG_DRM_STM_LVDS=m`,
`CONFIG_DRM_ETNAVIV=m`, `CONFIG_DRM_ETNAVIV_THERMAL=y`, `CONFIG_PM_DEVFREQ=y`,
`CONFIG_PM_OPP=y`, `CONFIG_DEVFREQ_THERMAL=y`.
Not set: `CONFIG_SW_SYNC`, `CONFIG_DRM_VGEM`, `CONFIG_UDMABUF`,
`CONFIG_DMABUF_HEAPS`, `CONFIG_DMABUF_MOVE_NOTIFY`, `CONFIG_DMABUF_DEBUG`,
`CONFIG_DMABUF_SYSFS_STATS`. There is no `CONFIG_SYNC` (the old Android
staging option).

galcore has no Kconfig symbols of its own (out of tree). Its sync option is
the build-time define `gcdLINUX_SYNC_FILE`. `Kbuild:138-149` sets it to 1 and
compiles `gc_hal_kernel_sync.o` whenever the target kernel has `CONFIG_SYNC`
or `CONFIG_SYNC_FILE` (`read from source (gcnano)`). This kernel has
`CONFIG_SYNC_FILE=y`, and the board module contains `sync_file_create`,
`sync_file_get_fence`, `viv_fence_create`, `viv_fence_ops`,
`viv_sync_timeline_create`, `gckOS_CreateNativeFence`, `gckOS_WaitNativeFence`
and `gckOS_CreateSyncTimeline` (`strings`). `inferred`: the native-fence path
is compiled in on this board.

### 2.5 Driver runtime state (galcore debugfs `/sys/kernel/debug/gc/`)

Files: `clients`, `clk`, `database`, `database64x`, `dump_trigger`, `idle`,
`info`, `load`, `meminfo`, `mmu`, `poweroff_timeout`, `reserved_mem_usage`,
`version`, `vidmem`, `vidmem64x`.
Values: one client (weston). `database` lists weston's `Signal` records (galcore
user signals are in use) and video-memory nodes. `meminfo`: reserved pool
64 MiB, 77 % used. `poweroff_timeout`: 300 ms. `vidmem` includes a `Fence`
type (4096 B) and `Command` (512 KiB). `idle`: the GPU is off almost all the
time.

**Read side effects (recorded honestly).** No debugfs or sysfs file was written.
But in this driver build, reading three debugfs files does more than return
text (`read from source (gcnano)`):

- `dump_trigger` read → `gc_dump_trigger_show`
  (`hal/os/linux/kernel/gc_hal_kernel_device.c:977-1046`): it turns power
  management off, powers the core on, calls `gckKERNEL_DumpState` (a full GPU,
  MMU, event and command-buffer dump to the **kernel log**), then restores the
  stored power state and turns power management back on.
- `mmu` read → `gc_mmuinfo_show` (`gc_hal_kernel_device.c:328-…`): prints the
  MMU page table to the kernel log.
- `load` read → `gc_load_show` (`gc_hal_kernel_device.c:830-…`): powers the core
  on in the same way, samples the load for about 100 ms, then restores.

The board shows the effect: dmesg gained the "GPU STATE DUMP", "MMU STATUS
DUMP", event dump (no pending events, "Submitted commit stamp = Executed commit
stamp") and an MTLB/STLB listing, with the backtrace `cat →
gc_dump_trigger_show_debugfs` (`observed 2026-12-21`). Afterwards there were no
recovery, reset or hang lines, weston stayed running, the GPU went back to
runtime-suspended, and the display units stayed active (§7). `inferred`: these
were transient power and log side effects of reads, not a state change. Later
galcore surveys (the Armadillo X2 item reads NXP's galcore) should not `cat`
`dump_trigger`, `mmu` or `load`.

### 2.6 Userspace GL/EGL/Vulkan libraries (gcnano userland)

- `/vendor/lib/`: `libGAL.so`, `libEGL.so.1.5.0`, `libGLESv1_CM.so.1.1.0`,
  `libGLESv2.so.2.0.0`, `libVSC.so`, `libGLSLC.so`, `libCLC.so`,
  `libOpenCL_VSI.so.3.0.0`, `libOpenVG.so.1.1.0`, `libSPIRV_viv.so`,
  `libgbm.so.1.0.0`, `libgbm_viv.so`, `libvulkan_VSI.so.1.3.3`. `/usr/lib`
  symlinks `libEGL.so.1`, `libGLESv2.so.2`, `libgbm.so.1` and friends there.
  `libGAL.so` and `libEGL.so.1.5.0` both carry `$VERSION$6.4.21:1058597$`,
  the same build as the kernel module.
- weston maps `libGAL.so`, `libEGL.so.1.5.0`, `libGLESv1_CM`, `libGLESv2`,
  `libgbm.so.1.0.0` and `libgbm_viv.so`. The GL stack is live.
- `strings`: `libEGL` has `EGL_ANDROID_native_fence_sync`,
  `EGL_KHR_fence_sync`, `EGL_KHR_wait_sync`, `eglDupNativeFenceFDANDROID`,
  `wait_native_fence`. `libGAL` has `gcoOS_CreateNativeFence`,
  `gcoOS_WaitNativeFence`, `gcoOS_ClientWaitNativeFence`, `gcoHAL_SendFence`,
  `gcoHAL_WaitFence`. `libvulkan_VSI` has `VK_KHR_external_fence_fd`,
  `VK_KHR_external_semaphore_fd`, `vkGetFenceFdKHR`, `vkImportFenceFdKHR`,
  `vkGetSemaphoreFdKHR`. **Blob strings only**: runtime behaviour was not
  exercised (`inferred`: the EGL route to a GPU-backed fence fd plausibly
  exists, untested).
- `python3` is installed on this image (unlike the OK3572-C), so a later
  on-board probe would not need a cross-built tool. Nothing was run with it.

### 2.7 dmesg (limited)

The ring buffer (about 1680 lines) starts about 38 h after boot. The galcore
probe banner has wrapped out. Apart from the dumps caused by the reads in §2.5,
it holds only unrelated network notices. Driver identity rests on §2.1.

## 3. Read from source (gcnano @ dc7084b)

Paths below are relative to `gcnano-driver-stm32mp/`. `O/` is
`hal/os/linux/kernel/`, `S/` is `hal/kernel/inc/shared/`, `K/` is
`hal/kernel/`.

### 3.1 ioctl entry

- `/dev/galcore` is a char device (`register_chrdev`, `O/gc_hal_kernel_driver.c:932`)
  with `unlocked_ioctl = compat_ioctl = drv_ioctl` (`:819-830`). Opening it
  attaches the process to each core kernel (`gckKERNEL_AttachProcess`,
  `:437-512`). The last close detaches, and the last detach of a process runs
  `gckKERNEL_DestroyProcessDB` (`K/gc_hal_kernel.c:4027-4080`).
- The ioctl number is the raw integer **`IOCTL_GCHAL_INTERFACE = 30000`**
  (`S/gc_hal_driver_shared.h:90`), not an `_IOWR` encoding. The argument is
  `DRIVER_ARGS { u64 InputBuffer; u64 InputBufferSize; u64 OutputBuffer; u64
  OutputBufferSize; }` (`O/gc_hal_kernel_os.h:133-138`).
- `drv_ioctl` (`O/gc_hal_kernel_driver.c:588-735`) rejects the call unless
  **both sizes equal `sizeof(gcsHAL_INTERFACE)` exactly** (`:646-656`). It then
  copies the interface in, dispatches through `gckDEVICE_Dispatch`, and copies
  the whole interface back. The galcore status is returned in
  **`gcsHAL_INTERFACE.status`**, not as errno. The only status mapped to errno
  is `gcvSTATUS_INTERRUPTED` → `-ERESTARTSYS` (`:713-717`).
  `Interface->status = status` is at `K/gc_hal_kernel.c:3942`.
- Kernel selection: `hardwareType` and `coreIndex` choose
  `Device->map[type].kernels[coreIndex]` (`K/gc_hal_kernel.c:5743-5784`).
  `gceHARDWARE_TYPE` is `INVALID=0, 3D2D=1, 3D=2, 2D=3, VIP=4, VG=5`
  (`S/gc_hal_enum_shared.h:1582-1590`).

### 3.2 Struct layouts and command codes

`gcsHAL_INTERFACE` (`S/gc_hal_driver_shared.h:1133-1271`): `command` (enum,
offset 0), `hardwareType`, `coreIndex`, `status` (offset 12), `engine`,
`ignoreTLS`, `commitMutex`, then `union u` at **offset 32**. **sizeof = 376**.
Offsets and size come from the host compile of §1.1 (`inferred` for aarch64).
The size is the same with `VIVANTE_PROFILER` 0 or 1 and with
`gcdENABLE_SW_PREEMPTION` 0 or 1.

Command codes (`S/gc_hal_enum_shared.h:1952-2141`, no `#if` inside the enum;
values from the same compile): `gcvHAL_VERSION=1`,
`gcvHAL_QUERY_CHIP_IDENTITY=2`, `gcvHAL_ATTACH=15`, **`gcvHAL_EVENT_COMMIT=17`**,
`gcvHAL_COMMIT=18`, **`gcvHAL_USER_SIGNAL=20`**, `gcvHAL_SIGNAL=21`,
**`gcvHAL_CREATE_NATIVE_FENCE=37`**, `gcvHAL_WAIT_NATIVE_FENCE=38`,
`gcvHAL_WAIT_FENCE=39`. User-signal subcommands
(`S/gc_hal_enum_shared.h:1593-1600`): `CREATE=0, DESTROY=1, SIGNAL=2, WAIT=3,
MAP=4, UNMAP=5`.

| Struct (source) | Layout (size) |
|---|---|
| `gcsHAL_USER_SIGNAL` (`S/gc_hal_driver_shared.h:704-722`) | `command` @0, `id` (i32, in/out) @4, `manualReset` @8, `wait` (u32 ms) @12, `state` @16, `status` @20 (24) |
| `gcsHAL_CREATE_NATIVE_FENCE` (`:985-992`) | `signal` (u64, the signal id) @0, `fenceFD` (i32, out) @8 (16) |
| `gcsHAL_WAIT_NATIVE_FENCE` (`:995-1001`) | `fenceFD` (i32) @0, `timeout` (u32 ms) @4 (8) |
| `gcsHAL_SIGNAL` (`:725-749`) | `signal` u64 @0, `auxSignal` u64 @8, `process` u64 @16, `fromWhere` @24 (32) |
| `gcsHAL_EVENT_COMMIT` (`:574-589`) | `queue` (u64 user pointer to a `gcsQUEUE` list) @0, `broCoreMask` @8, `shared` @12 (16) |
| `gcsQUEUE` (`:1364-1370`) | `next` u64 @0, `iface` (`gcsHAL_INTERFACE`) @8 (384) |

### 3.3 The sync_file export path

- **`gcvHAL_USER_SIGNAL` / CREATE** → `gckOS_CreateUserSignal` →
  `gckOS_CreateSignal` (`O/gc_hal_kernel_os.c:5492-5537`, `:5991-6003`). It
  allocates a `gcsSIGNAL` (`O/gc_hal_kernel_linux.h:298-329`: `done`, lock, wait
  queue, `manualReset`, `ref`, `process`, `id`, `status`, `fence`) with ref 1 in
  the driver-global integer-id table, and returns its id. The id is recorded in
  the process DB (`K/gc_hal_kernel.c:3238-3250`).
- **`gcvHAL_CREATE_NATIVE_FENCE`** (`K/gc_hal_kernel.c:3712-3719`, under `#if
  gcdLINUX_SYNC_FILE`) → `gckOS_CreateNativeFence(os, Kernel->timeline,
  signal, &fd)` (`CONFIG_SYNC_FILE` variant `O/gc_hal_kernel_os.c:6652-6700`):
  it looks up the signal id, calls `viv_fence_create`, then **`sync_file_create`
  (`:6675`)**, `get_unused_fd_flags(O_CLOEXEC)` and `fd_install` (`:6681-6686`).
  The fd is returned in `CreateNativeFence.fenceFD`. This is the **only
  `sync_file_create` in the driver tree** (grep over `hal/os/linux`).
- `viv_fence_create` (`O/gc_hal_kernel_sync.c:299-364`): it takes a reference
  on the signal (`gckOS_MapSignal`), then `dma_fence_init` with `viv_fence_ops`
  on the per-core timeline's context (`dma_fence_context_alloc(1)` per core,
  `:221-235`; created at kernel init, `K/gc_hal_kernel.c:897`) and seqno
  `++timeline->seqno`. Under the signal lock it **replaces** `signal->fence`.
  A previous pending fence on the same signal is dropped from the signal
  (`:335-348`) and will then never be signalled by it. If the signal is
  already `done`, the fence is signalled at once (`:352-361`).
- `viv_fence_ops` (`:290-297`): driver name `viv_gpu_sync`, timeline name
  `gccore-<n>`. `signaled` and `enable_signaling` poll `signal->done`
  (`:256-277`). `wait` is `dma_fence_default_wait`. `release` drops the signal
  reference (`:279-288`).
- **Signalling:** `gckOS_Signal(os, id, TRUE)` (`O/gc_hal_kernel_os.c:5634-5720`)
  sets `done = 1`, wakes waiters, takes `signal->fence`, and calls
  **`dma_fence_signal`** then `dma_fence_put`. `State = FALSE` only clears
  `done`; it does not touch a fence that has already been taken.

### 3.4 Hold and release

Two ways to reach `gckOS_Signal`, and so to release the exported fd:

1. **From the CPU (hold as long as wanted):** `gcvHAL_USER_SIGNAL` / SIGNAL
   with `state = 1` → `gckOS_SignalUserSignal` → `gckOS_Signal`
   (`K/gc_hal_kernel.c:3260-3265`, `O/gc_hal_kernel_os.c:6100-6104`). No GPU
   involvement. **This is not a GPU job fence.**
2. **From the GPU (GPU-backed, not holdable):** `gcvHAL_EVENT_COMMIT` with a
   `gcsQUEUE` list holding a `gcvHAL_SIGNAL` record → `gckEVENT_Commit`
   (`K/gc_hal_kernel_event.c:1568-1650`) appends the record with
   `gckEVENT_AddList` and `gckEVENT_Submit`s it. Submit reserves kernel
   command-queue space and writes a hardware EVENT
   (`gckWLFE_Event`/`gckMCFE_Event`, `:1238-1420`). When the front end reaches
   it, the interrupt → `gckEVENT_Notify` → for `gcvHAL_SIGNAL`, `gckOS_Signal`
   or `gckOS_UserSignal` (`:1970-2002`) → the fence signals. No user command
   buffer is needed for the event itself, but the fence then signals as soon
   as the GPU has drained its earlier work. `inferred`: microseconds to
   milliseconds on an idle GPU (it must power up first). It can only be held
   behind real GPU work submitted with `gcvHAL_COMMIT`.

Waiting: `gcvHAL_WAIT_NATIVE_FENCE` (`K/gc_hal_kernel.c:3721-3728`) →
`gckOS_WaitNativeFence` (`O/gc_hal_kernel_os.c:6778-6838`) waits on any
sync_file (including dma_fence arrays) with a caller timeout in ms. It is a
CPU wait in the ioctl, not a GPU-side wait.

### 3.5 Timeouts, errors and limits (the practical constraints)

- **No force-signal timer.** Nothing in the fence or signal code arms a timer.
  An unsignalled user-signal fence stays pending forever (`read from source
  (gcnano)`). Unlike kbase KCPU (10 s) or vgem (10 s), there is no hold
  ceiling from the driver.
- **No error.** There is no `dma_fence_set_error` anywhere in `hal/os/linux`
  (grep). Every galcore fence ends with a plain signal. GPU recovery
  (`recovery=1`, §2.1) marks all pending events and runs `gckEVENT_Notify`
  (`K/gc_hal_kernel.c:4161-4256`), so GPU-path fences signal **plainly** after
  a hang reset too. `gcdGPU_TIMEOUT` is 20000 ms for non-FPGA builds
  (`K/inc/gc_hal_options.h:492-505`). `inferred`: an F3a-style "signal an
  error quickly" case cannot be expressed through this driver.
- **Orphaning on close (hazard).** At process teardown the process DB destroys
  each user signal with `gckOS_DestroyUserSignal` (`K/gc_hal_kernel_db.c:1296-1309`),
  which only drops a reference (`O/gc_hal_kernel_os.c:5558-5610`). The fence
  still holds its own reference (`viv_fence_create`), so the signal object
  survives with `done = 0` and nobody can signal it any more. `inferred`: a
  process that dies while holding an unsignalled native fence leaves the fence
  **pending forever**. The repo's DRM-core reading
  ([`drm-core-atomic-helper.md`](drm-core-atomic-helper.md) §1, Linux v6.18)
  has the nonblocking commit worker wait on plane fences with
  `dma_fence_wait`, which has no timeout. `inferred` for 6.6: an orphaned
  fence passed as `IN_FENCE_FD` would wedge that CRTC's commit worker until
  reboot. The harness's existing sources avoid this because the kernel
  releases their fences by itself.
- **One pending fence per signal** (§3.3). A second `CREATE_NATIVE_FENCE` on
  the same signal orphans the first in the same way.
- **No ownership check** on the signal id in `CREATE_NATIVE_FENCE`: the lookup
  is in the driver-global table (`O/gc_hal_kernel_os.c:6665-6668`). `inferred`:
  a process can wrap another process's signal. Not needed here, but it is a
  reason to use only signals the source created itself.
- **Shared device.** weston is a live galcore client (§2.3). User signals need
  no GPU power. The GPU path powers the core up through the shared kernel
  command queue (`gckCOMMAND_EnterCommit`) and so interleaves with weston's
  work (`inferred`).

### 3.6 What is absent

- **No DRM syncobj and no implicit fence on exported buffers.** galcore is not
  a DRM driver (`VIVANTE_ENABLE_DRM ?= 0` in `config`, `gcdENABLE_DRM=0`). Its
  dma-buf code only locks the reservation object on import
  (`O/allocator/default/gc_hal_kernel_allocator_dmabuf.c:125-154`). The tree
  has no `dma_resv_add_fence`. `inferred`: LTDC's implicit sync sees no GPU
  fence on weston's galcore-exported buffers.
- **No per-job out-fence on `gcvHAL_COMMIT`.** A fence exists only when
  userspace queues a signal event and wraps it (§3.4 path 2).
- **etnaviv** is built for this kernel (§2.1). Using it would take unbinding
  galcore, a driver change outside every read-only rule. Its job fences are
  covered in [`etnaviv-source.md`](etnaviv-source.md).

### 3.7 Relation to the NXP galcore (Armadillo X2)

This is ST's gcnano 6.4.21 drop of the VeriSilicon driver. The Armadillo X2
runs NXP's own galcore build from a different tree and version, covered by
the separate `gpu-driver-armadillo-x2-*` item. `inferred`: the HAL interface
(`gcvHAL_USER_SIGNAL`, `gcvHAL_CREATE_NATIVE_FENCE`, `viv_fence_*`) is common
VeriSilicon code. Command-code values and `sizeof(gcsHAL_INTERFACE)` change
between releases, though, and the entry rejects a size mismatch. The two
drivers were **not compared** here.

## 4. Feasibility answer

**Question: can this driver export a GPU job fence as a sync_file that an
`IN_FENCE_FD` commit could wait on?** **Partial.**

- **sync_file export: yes** (`read from source (gcnano)` §3.3, compiled in per
  `observed 2026-12-21` §2.4). The fd is a standard sync_file around a kernel
  `dma_fence`, so `IN_FENCE_FD` can accept it (`inferred`). Whether LTDC really
  waits on it was **not measured**; F3b on 2026-12-12 only showed that non-sync_file
  fds are refused.
- **Holdable, CPU-released fence: yes.** User signal + `CREATE_NATIVE_FENCE`,
  released by `USER_SIGNAL` SIGNAL. It has no driver timeout, so the hold has
  no ceiling, but also no self-release. It is not a GPU job fence (KCPU-class).
- **GPU-job-backed fence: yes but not holdable** without real GPU work: an
  `EVENT_COMMIT` signal record fires when the front end catches up.
- **Error fence: no.** Nothing sets a fence error, and recovery signals plainly.

**Verdict for the repo's purposes:** *conditionally feasible as a portability
fence source* for F1 (hold), F2 (signal) and F4 (timeout), with F3a BLOCKED
like sw_sync, vgem and kbase-kcpu. On this board it is the **only** fence
source: no sw_sync, no vgem, no udmabuf or heaps. The one hard design
requirement is crash safety (§3.5 orphaning). The harness would need a
self-imposed hold limit and a guarantee that every fence it created is
signalled before its `/dev/galcore` fd closes. It is still not a GPU-job
fence, so it adds portability coverage, not producer evidence. No milestone
claim rides on this page.

## 5. What a harness source would need (design sketch — all `inferred`)

Not implemented (non-goal of this item). It would be a source named, say,
`--fence-source galcore`, which auto-selection never picks:

- **Discovery:** open `/dev/galcore` (O_RDWR). This attaches a process to the
  shared driver, which weston also uses. BLOCKED reasons `galcore-not-present`,
  `galcore-open-failed-<errno>`.
- **ABI guard:** issue `gcvHAL_VERSION` (1) first and require the 6.4.21 build
  plus `sizeof(gcsHAL_INTERFACE) == 376`. A size mismatch returns an error
  before dispatch (§3.1) → `galcore-abi-mismatch`. Find the 3D core's
  `hardwareType` with `gcvHAL_CHIP_INFO` (0).
- **create():** `USER_SIGNAL` CREATE (`manualReset = 1`) → id;
  `CREATE_NATIVE_FENCE{signal = id}` → fd; check `status == 0`. Use one signal
  per fence (§3.3 replace semantics).
- **signal_to()/signal_all():** `USER_SIGNAL` SIGNAL `{id, state = 1}`, then
  DESTROY.
- **Hold limit:** the driver imposes none. The source should still cap the
  hold (for example at the harness's existing 10 s class) so that a stuck run
  cannot wedge the CRTC.
- **Teardown and crash safety:** a `Drop` that signals every outstanding id
  before closing. A panic or SIGKILL between create and signal leaves the
  commit worker blocked (§3.5), so the board runbook must treat a killed
  harness as needing a reboot. This is the main risk to weigh in the design note.
- **fail():** unsupported → F3a BLOCKED.
- **Variant (GPU-backed, F2 only):** `EVENT_COMMIT` with one `gcsQUEUE` record
  `{iface.command = gcvHAL_SIGNAL, u.Signal = {signal = id, process = pid,
  fromWhere = gcvKERNEL_PIXEL}}` before `CREATE_NATIVE_FENCE`. This submits
  GPU-side work (a kernel EVENT) and so is a GPU job by the plan's rules; it
  was not tried.
- **Board checks before relying on it** (none done here): that the ioctl ABI
  matches, that LTDC waits on such an fd, the release latency, and behaviour
  alongside weston.

## 6. Not read, not claimed

- The ST 6.6.129 kernel tree (DRM core and `stm` LTDC on 6.6); §3.5's commit
  wait behaviour is inferred from the repo's v6.18 reading.
- The gcnano userland blobs' internals; all EGL and Vulkan statements are blob
  strings.
- A rebuild of the module from the pin for a byte comparison (§1.1).
- Any runtime fence behaviour: no ioctl, no signal, no fence, no job.
- Which object weston's open sync_file fd belongs to (§2.3).
- Whether reading `/proc/*/maps` across all processes works on this image: one
  ssh call that included that glob did not return within 600 s and was
  abandoned on the host. A fresh ssh session found no leftover or `D`-state
  process (`observed 2026-12-21`). Its other reads were repeated separately.

## 7. Board left as found

All board commands were shell reads; nothing was written, created, loaded,
mounted or restarted. Side effects, as recorded in §2.5: in the first session,
reads of galcore debugfs `dump_trigger`, `mmu` and `load` briefly powered the
GPU on and printed dumps to the kernel log, then the driver restored its power
state. The re-check session did not read those files. The serial console was
not used in either session (ssh held throughout).

Re-check session, start, **observed 2026-12-21**: `uname -r` 6.6.129; uptime
1 day 15:15; galcore loaded (`galcore 389120 5 - Live (O)`), `galcore.ko`
sha256 as in §1.1; `gc/version` and `gc/info` as in §2.1-§2.2; kernel config
lines as in §2.4; no `/sys/kernel/debug/sync`; `etnaviv` not loaded; weston the
only galcore client; GPU runtime PM `suspended`; the module strings and
userland `$VERSION$6.4.21:1058597$` lines as in §2.4 and §2.6.

End-of-session check over ssh, **observed 2026-12-21** (board `date -u +%F`
read `2026-12-21`):

| Check | Result |
|---|---|
| `uname -r` | `6.6.129` (unchanged) |
| `uptime` | up 1 day, 15:16, load average 0.02 (no reboot since the session start) |
| module set (`/proc/modules` names, sorted, sha256) | 121 modules, hash identical to the session start (`cef1d386…946e`) |
| galcore | still loaded, one instance |
| galcore clients | weston only, same process as at the session start |
| weston | running, session unit `active` |
| GPU runtime PM | `suspended` (idle), as at the session start |
| galcore recovery/reset/hang lines in dmesg | 0 |

`inferred`: the board was left as found, running ST's OpenSTLinux with weston
on the display.
