# galcore: how the ST and NXP builds check the interface size before dispatch

Date: 2026-12-26. Source reading only. No board was accessed. It supports the reading of the two
`not measured` rows of Q8 in [open-questions.md](open-questions.md) (the board-build
`sizeof(gcsHAL_INTERFACE)` with the `hardwareType` that answers on the STM32, and whether the ST build
refuses the NXP-form `VERSION` call without side effects). The design is
[vendor-gpu-fence-sources-design.md](vendor-gpu-fence-sources-design.md) §4.3, §5.3 and §9. I changed
neither of those two pages.

## 1. Tags and the two trees

- `read from source (gcnano @ dc7084b)`: `https://github.com/STMicroelectronics/gcnano-binaries`,
  commit `dc7084b153d26087c12c1b08256cedf17fa12b06` ("GCNANO-DRIVER: update for several Power Domains
  management"), directory `gcnano-driver-stm32mp/`. This is the pin of the design's tag list (the STM32 survey's §1.1).
  I fetched it on 2026-12-26 (blobless, sparse) and read the lines cited here. Abbreviations as in the
  design: `O/` = `gcnano-driver-stm32mp/hal/os/linux/kernel/`, `K/` = `gcnano-driver-stm32mp/hal/kernel/`,
  `S/` = `gcnano-driver-stm32mp/hal/kernel/inc/shared/`, `Kb` = `gcnano-driver-stm32mp/Kbuild`.
- `read from source (at-6.12.105 @ c81457c3)`: `https://github.com/atmark-techno/linux-6.12-at`, tag
  `6.12.105-r0`, commit `c81457c34d65b452e985ff129784ba7b6ccc7d66` (`git rev-parse HEAD` of the
  fetched tree gave this value). I fetched it on 2026-12-26 (shallow, blobless, sparse
  `drivers/mxc/gpu-viv`). Abbreviations as in the design: `G/` = `drivers/mxc/gpu-viv/`,
  `G/os/` = `G/hal/os/linux/kernel/`, `G/k/` = `G/hal/kernel/`, `G/sh/` = `G/hal/kernel/inc/shared/`.
- `inferred`: a conclusion from tagged statements. `not measured`: a board run must supply it.
- Both trees went into this task's dependency directory and are not part of this change.
- Line numbers of the ST tree match the design's §5.3 citation (`O/gc_hal_kernel_driver.c:647-656`)
  and those of the NXP tree match the design's §4.3 citation (`G/os/gc_hal_kernel_driver.c:715-721`),
  so the design's pins still hold.

## 2. ST build (gcnano @ dc7084b): the path of one `IOCTL_GCHAL_INTERFACE` call

`drv_ioctl` is `O/gc_hal_kernel_driver.c:588`. In order, `read from source (gcnano @ dc7084b)`:

| Line | What runs |
|---|---|
| `:592` | `gcsHAL_INTERFACE iface = {0};` on the stack: zero-initialised. |
| `:604` | `gcmkHEADER_ARG(...)`: a trace only (see §2.3). |
| `:606-612` | `dev_index = iminor(...)` (and `viv_get_dev_index` if `type == 1`); `dev_index >= gcdDEVICE_COUNT` returns `-ENODEV`. |
| `:614-632` | `private_data == NULL` or `data->device == NULL`: `gcmkONERROR(gcvSTATUS_INVALID_ARGUMENT)`. |
| `:634-645` | `switch (ioctlCode)`; `copy_from_user` of the `DRIVER_ARGS` (4 × u64); a failed copy goes to `gcmkONERROR`. |
| `:647-656` | **The size check**, `#if !gcdIGNORE_DRIVER_VERSIONS_MISMATCH`: `drvArgs.InputBufferSize != sizeof(gcsHAL_INTERFACE) \|\| drvArgs.OutputBufferSize != sizeof(gcsHAL_INTERFACE)` gives `gcmkONERROR(gcvSTATUS_INVALID_ARGUMENT)`. |
| `:658` | `copy_size = sizeof(gcsHAL_INTERFACE)`. |
| `:663-673` | `copy_from_user` of the interface (`copy_size` bytes). |
| `:675-688` | `DEVICE_MUTEX` bookkeeping, then `data->devIndex = dev_index` (a store in the per-fd data). |
| `:690-719` | `CHIP_INFO` goes to `gckDEVICE_ChipInfo` for every device; everything else goes to `gckDEVICE_Dispatch(device, &iface)` (`:710-712`). Only `gcvSTATUS_INTERRUPTED` becomes an errno, `-ERESTARTSYS` (`:714-717`). |
| `:721-732` | `copy_to_user` of `copy_size` bytes. |
| `:810-814` | `ret = 0` (success), then `OnError:` with `gcmkFOOTER()` and `return ret`. |

`gcdIGNORE_DRIVER_VERSIONS_MISMATCH` is 0 unless defined: `K/inc/gc_hal_options.h:1400-1402`. With it
defined, the check is replaced by `copy_size = min(InputBufferSize, sizeof)` (`:659-661`). Nothing in
`Kb` defines it (a search over the whole `gcnano-driver-stm32mp/` directory found it only in
`gc_hal_options.h` and `gc_hal_kernel_driver.c`). Whether the board's module was built with it is
`not measured`.

### 2.1 Errno and return path on a size mismatch

- Both sizes must equal `sizeof(gcsHAL_INTERFACE)` (`:649-650`). The input and the output size are
  compared separately, so `in = 376, out = 64` is refused too.
- `gcmkONERROR` (`K/inc/gc_hal_base.h:3727-3738`) sets the local `status`, then `goto OnError`.
- The function's return value is the local `ret`, which starts as `-ENOTTY` (`:590`) and is changed
  only by `-ERESTARTSYS` (`:715-717`) and by `ret = 0` at the end (`:810`). `status` is **not**
  returned.
- So a size mismatch returns **`-ENOTTY` (errno 25)** to the caller, not `-EINVAL`. This is a
  `read from source` fact, and the design (§5.3: "refuses the call") did not name the errno.
- Nothing is written back to the caller on this path: the `copy_to_user` at `:722` is after the
  check.

### 2.2 The same shape for every non-success path (matters for the scan)

- A call that gets past the check returns `ret = 0` even if the command failed. The command's own
  result is in `iface.status` (design §5.2; `K/gc_hal_kernel.c:3942`).
- `gckDEVICE_Dispatch` has three early `return status;` statements for a bad `coreIndex` or
  `hardwareType` or a missing kernel (`K/gc_hal_kernel.c:5775-5778`, `:5785-5788`, `:5790-5793`).
  They return **without writing `Interface->status`**. The caller then gets `ret = 0` and a
  `status` field with the value it sent. A probe that sends `status = 0` cannot tell that case from
  `gcvSTATUS_OK` (`gcvSTATUS_OK = 0`, `S/gc_hal_enum_shared.h:1833`; `gcvSTATUS_INVALID_ARGUMENT = -1`,
  `:1855`). The same holds on the NXP build (`G/k/gc_hal_kernel.c:5614-5617`, `:5624-5627`,
  `:5629-5632`). `inferred` (follows from the cited lines). Advice for the probe is in §6.

### 2.3 What runs before the check: the side-effect question

Everything that executes before `:649` on the ST build, in order (`read from source (gcnano @ dc7084b)`):

1. `gcmkHEADER_ARG` (`:604`). It expands to `gcmkBINARY_TRACE` and `gcmkTRACE_ZONE` at
   `gcdHEADER_LEVEL` (`K/inc/gc_hal_base.h:2953-2959`). `gcdHEADER_LEVEL` is `gcvLEVEL_VERBOSE`
   (`:2768`). `gckOS_DebugTraceZone` returns early unless the level is within `_debugLevel` (default
   `gcvLEVEL_ERROR`, `O/gc_hal_kernel_debug.c:63`) and the zone is within `_debugZones` (default
   `gcdZONE_NONE`, `:68`; test at `:421`). So it prints nothing at the defaults. In a build without
   `DEBUG=1` it does not even exist: `gcdDEBUG` is `gcdDEBUG_NONE` unless `DBG`, `DEBUG` or `_DEBUG` is
   defined (`S/gc_hal_types_shared.h:172-180`), and `Kb:195-199` defines them only for `DEBUG=1`;
   the trace macros then expand to nothing (`K/inc/gc_hal_base.h:2569-2577`). `gcmkBINARY_TRACE` is
   empty because `gcdBINARY_TRACE` is 0 (`K/inc/gc_hal_options.h:1015-1017`;
   `K/inc/gc_hal_base.h:2705-2710`).
2. `iminor`, the `dev_index` test (a possible `-ENODEV`), the two `private_data` tests.
3. One `copy_from_user` of 32 bytes.
4. The size comparison.

**Not in this list**: no lock, no refcount, no process-database entry, no power-up, no clock enable,
no `gckKERNEL_*` call. The `{0}` initialiser at `:592` is a stack memset. The per-process attach
(`gckKERNEL_AttachProcess`, `O/gc_hal_kernel_driver.c:477`) happens at `drv_open` (`:458-489`), which
is before any ioctl. The first store to driver state is `data->devIndex` at `:688`, after the check.
The first lock, process-database and power code is inside `gckKERNEL_Dispatch` (e.g.
`gckKERNEL_AddProcessDB` at `K/gc_hal_kernel.c:3247`), reached only from `:712`.

**The one thing that can write to the log on the refusal path.** `gcmkONERROR` on an error calls
`gcmkPRINT_VERSION()` and `gcmkTRACE(gcvLEVEL_ERROR, "gcmkONERROR: status=%d(%s) @ %s(%d)", ...)`
(`K/inc/gc_hal_base.h:3730-3735`).

- `gcmkPRINT_VERSION` is empty because `gcdPRINT_VERSION` is 0 (`K/inc/gc_hal_options.h:70-71`;
  `K/inc/gc_hal_base.h:3116-3118`).
- `gcmkTRACE` exists only when `gcdDEBUG` has the trace bit, i.e. in a `DEBUG=1` build
  (`K/inc/gc_hal_base.h:2523-2527`, `2528-2530`). In that build `gckOS_DebugTrace` passes level
  `gcvLEVEL_ERROR` (= 0, `K/inc/gc_hal_base.h:2510`) which is within the default `_debugLevel`
  (`O/gc_hal_kernel_debug.c:387`), so `_Print` takes a mutex (`:267-269`) and calls
  `pr_err("%s", buffer)` (`O/gc_hal_kernel_debug.h:117-118`, `O/gc_hal_kernel_debug.c:287`). That is one
  `KERN_ERR` line in dmesg per refused call, with the text `gcmkONERROR: status=-1(...)  @ drv_ioctl(655)`.
- The `gcmkTRACE_ZONE` message at `:651-653` ("input or/and output structures are invalid") is
  gated by the zone mask and prints nothing at the default `gcdZONE_NONE`.
- A non-`DEBUG` module (the default, `-DDBG=0`, `Kb:195-199`) prints nothing.

Whether the board's module is a `DEBUG=1` build is `not measured`. The design's phrase
"nothing runs" (§5.3) is correct for locks, refcounts, database, power and clocks. For the log it is
correct only for a non-debug build. A dmesg diff around the NXP-form call is what separates the two.

## 3. NXP build (at-6.12.105 @ c81457c3): the path of one call

`drv_ioctl` is `G/os/gc_hal_kernel_driver.c:665`. `read from source (at-6.12.105 @ c81457c3)`:

| Line | What runs |
|---|---|
| `:669` | `gcsHAL_INTERFACE iface;` on the stack: **not initialised**. |
| `:679` | `gcmkHEADER_ARG(...)`: a trace only, same macros as the ST tree. |
| `:681-699` | `private_data` and `data->device` tests (`gcmkONERROR(gcvSTATUS_INVALID_ARGUMENT)`). No `-ENODEV` test. |
| `:701-712` | `copy_from_user` of the `DRIVER_ARGS`. |
| `:714-722` | **The size check**: `InputBufferSize > sizeof(gcsHAL_INTERFACE) \|\| OutputBufferSize > sizeof(gcsHAL_INTERFACE)` gives `gcmkONERROR(gcvSTATUS_INVALID_ARGUMENT)`. |
| `:724-734` | `copy_from_user(&iface, InputBuffer, InputBufferSize)`: **only `InputBufferSize` bytes**. |
| `:736-744` | `DEVICE_MUTEX` bookkeeping, then `data->devIndex = iface.devIndex`. |
| `:746-764` | `CHIP_INFO`, or `device = gal_device->devices[iface.devIndex]` then `gckDEVICE_Dispatch`; `INTERRUPTED` becomes `-ERESTARTSYS` (`:760-762`). |
| `:766-777` | `copy_to_user(OutputBuffer, &iface, OutputBufferSize)`: **`OutputBufferSize` bytes**. |
| `:848-853` | `ret = 0`, `OnError:`, `return ret`. |

- `ret` starts as `-ENOTTY` (`:667`) and only `-ERESTARTSYS` (`:761`) and `0` (`:849`) replace it, as
  on the ST build. A size **above** the full size therefore returns **`-ENOTTY`** (errno 25), before
  any copy.
- A size **at or below** the full size is accepted, for the input and the output independently.
  The kernel struct beyond `InputBufferSize` is **stack garbage** (`:669` has no initialiser), and the
  `copy_to_user` at `:767` copies `OutputBufferSize` bytes of the same struct back, which can include
  kernel stack bytes the command did not write (an information leak, not a failure).
- The refusal path has the same `gcmkONERROR` expansion (`G/k/inc/gc_hal_base.h:3626-3637`), the same
  `gcdPRINT_VERSION` default 0 (`G/k/inc/gc_hal_options.h:71`), the same `gcdDEBUG` rule
  (`G/sh/gc_hal_types_shared.h:172-178`), the same `_debugLevel` default (`G/os/gc_hal_kernel_debug.c:63`)
  and `gckOS_DebugTrace` (`:389-394`). `Kbuild` defines `DBG=1` only for `DEBUG=1` (`G/Kbuild:219-222`).
  So the log line appears only in a `DEBUG=1` build, as on the ST tree.
- `gcdIGNORE_DRIVER_VERSIONS_MISMATCH` is not used on the NXP build: grep finds the option declared
  (`G/k/inc/gc_hal_options.h:1398`) but `drv_ioctl` has no `#if` on it.

### 3.1 What a size below the full sizeof does on the NXP build

The header layout is `command@0, hardwareType@4, devIndex@8, coreIndex@12, status@16, engine@20,
ignoreTLS@24, commitMutex@28, devCtxt@32` and the union at `@40` (`G/sh/gc_hal_driver_shared.h:1139-1165`
for the fields; the offsets are `inferred`, they follow from the 4-byte members and the `gctUINT64`
alignment, and agree with the design's §4.3). The driver reads the header fields from the copied
bytes, so a short input gives these effects (`inferred` from `:724-757` and `K/gc_hal_kernel.c:5578-5640`):

- `InputBufferSize >= 12`: `command`, `hardwareType` and `devIndex` are the caller's. `coreIndex`
  (`@12`) is read only on the non-device-level path, and a short input leaves it as stack garbage there.
- `InputBufferSize < 12`: `devIndex` is garbage, and `gal_device->devices[iface.devIndex]` (`:755`,
  `gcdDEVICE_COUNT` = 2, `G/sh/gc_hal_enum_shared.h:1615-1616`) can index outside the array. This can
  crash the kernel. **A scan on the NXP board should not send an input size below 12, and in practice
  not below the 56 bytes that cover the `VERSION` member** (see below). This is the one finding that
  changes how the probe may be run.
- `VERSION` is answered at the device level (`G/k/gc_hal_kernel.c:5593-5595`) and writes the four
  words at `union@40`. They come back only if `OutputBufferSize >= 56` (40 + 16, `gcsHAL_VERSION` is
  16 bytes, design §4.3). With a smaller output size the call succeeds (`ret = 0`) and the version
  words are simply not copied.
- A size above the full size: refused, `-ENOTTY`, see above. The full size is `384` in the design's
  host compile (design §4.3), `inferred`, not measured on the board build.

## 4. Which `hardwareType` values `USER_SIGNAL CREATE` accepts on the ST build

All `read from source (gcnano @ dc7084b)`; enum `S/gc_hal_enum_shared.h:1582-1590`:
`INVALID`=0, `3D2D`=1, `3D`=2, `2D`=3, `VIP`=4, `VG`=5, `NUM_TYPES`=6.

- `VERSION` does not depend on `hardwareType`. It is handled at the device level
  (`K/gc_hal_kernel.c:5754-5756`, `gckDEVICE_Version` `:5545-5556`) and `gcmIS_SUCCESS` returns before
  the type checks (`:5771-5773`). Any value, even 0 or 99, gets the version answer.
  (The harness's `hw_type=2` in the earlier probe run is therefore the value the harness sent, not
  proof that the board "answered" with it. `inferred`.)
- `USER_SIGNAL` is not handled at the device level, so it reaches the type checks (`:5775-5793`):
  - `coreIndex >= gcvCORE_COUNT` (`S/gc_hal_enum_shared.h:1713`) or `hardwareType >= 6`:
    `INVALID_ARGUMENT` (`:5775-5778`).
  - `3D2D` (1), `3D` (2), `VIP` (4): `kernel = Device->kernels[coreIndex]` (`:5781-5782`). This is
    NULL, and so `INVALID_ARGUMENT` (`:5790-5793`), for a core that does not exist.
  - `2D` (3), `VG` (5): `kernel = Device->map[type].kernels[coreIndex]` (`:5783-5784`). For the first
    core, `gckDEVICE`'s core setup maps **every** type and each of 4 core slots to that kernel
    (`K/gc_hal_kernel.c:5473-5481`). So with `coreIndex = 0` these two reach the same kernel.
  - `INVALID` (0): not in either branch, `INVALID_ARGUMENT` (`:5785-5788`).
- So `CREATE` is accepted for `hardwareType` **1 to 5 with `coreIndex 0`**, and rejected silently
  (§2.2: `ret = 0`, `iface.status` and `id` left as sent) for 0 and for 6 and above. The handler
  itself (`K/gc_hal_kernel.c:3238-3250`, `USE_NEW_LINUX_SIGNAL` is 0 at `K/inc/gc_hal_options.h:92-94`;
  `Kb:224-227` sets `-DUSE_NEW_LINUX_SIGNAL=0` unless the variable is 1) does not look at the type.
  `gckOS_CreateUserSignal` (`O/gc_hal_kernel_os.c:5991-6002`) does not either. The NXP tree has the same
  mapping (`G/k/gc_hal_kernel.c:5410-5416`, `5614-5632`) and `3D = 2` (`G/sh/gc_hal_enum_shared.h:1476-1478`).
- Which value "answers" on the board is therefore: any of 1 to 5 for `CREATE`, any value for
  `VERSION`. That the board's core is a 3D one (type 2 on the X2 and the STM32) is a measurement
  question for `CHIP_INFO` (`O/gc_hal_kernel_driver.c:690-697`), not a requirement of the fence path.

## 5. Gaps the page leaves open

- Whether either board's module was built with `DEBUG=1` (decides whether a refused call logs a
  line), and with `gcdIGNORE_DRIVER_VERSIONS_MISMATCH` (decides whether the ST build is exact-size at
  all): `not measured`.
- The board-build `sizeof`: 376 on the ST tree and 384 on the NXP tree are the design's host-compile
  values (`inferred` for aarch64 with the Kbuild defines). The relation `384 = 376 + 8` fits the two
  headers: the NXP header is 40 bytes with `devIndex` and `devCtxt`, the ST header 32 (design §5.3).
- Where the `type` variable that `drv_ioctl` tests (`O/gc_hal_kernel_driver.c:608`) gets its value
  on the board was not traced; it only selects the device-node mode and not the size rule.

## 6. Predictions for the probe's size scan (`inferred`)

The probe is being written in another item, so I describe it by what it sends: an ioctl with equal
or independent `InputBufferSize` and `OutputBufferSize` of a zero-padded buffer, `command = VERSION`
or `USER_SIGNAL CREATE`, `devIndex = coreIndex = 0`, `hardwareType = 2`. `inferred` from §2 to §4.

**STM32MP257F-DK (ST, 6.4.21 build 1058597)**

- `in = out = 376`: ioctl returns 0, `status` 0, version 6, 4, 21, 1058597. This is the only size that does.
- Every other pair, including `in = 376, out != 376`, `in != 376, out = 376`, `in = out = 384`, `in = out = 64`,
  and 0: the ioctl fails with **`ENOTTY`**. The caller's buffer is not written. No state in the driver
  changes. In a non-debug module there is no dmesg line. In a `DEBUG=1` module there is one
  `gcmkONERROR: status=-1(...)` `KERN_ERR` line per refused call.
- So the scan prints one accepting size, 376, and the NXP-form call (64/64, union at 40) is refused
  with `ENOTTY`. This is the expected answer to "refuses the NXP form without side effects".
- `VERSION` with any `hardwareType` (0 to 99): answered when the size is right.
- `USER_SIGNAL CREATE` at size 376: `hardwareType` 1 to 5 returns an `id`. 0 and 6 and above return
  `ret = 0` with `status` and `id` unchanged from the input. A probe should send a `status` sentinel
  (for example 1) and an `id` sentinel, otherwise the silent rejection looks like success.
  Each created signal must be destroyed.

**Armadillo-X2 (NXP, 6.4.11 build 1190909)**

- The scan accepts every size from the safe floor up to the full size, for input and output
  independently: at 384 (design's host-compile value) and below it returns 0, and at 385 and above it
  fails with **`ENOTTY`**. The reported accepted maximum should be 384 if the host compile is right.
  A different value would only show a different option set, not a different rule.
- `VERSION` answers 6, 4, 11, 1190909 in the output only when `OutputBufferSize >= 56`. Below that
  the call returns 0 and the output holds no version words (stack garbage for any header bytes
  beyond what was sent, see §3).
- **Do not scan input sizes below 12** (the §3.1 hazard); for the NXP board start the scan at 56 or at
  the 64 bytes the design's source already sends.
- With the ST form (376 bytes) sent to the NXP build: accepted, as the design says (§5.3
  "the NXP build would accept a 376-byte buffer and misread it"). The misreading is the 8-byte shift of
  the union: `command`, `hardwareType` and the first words land on different fields. That is why the
  probe order stays NXP-form first.
- `hardwareType`: the same rule as the ST build for `USER_SIGNAL CREATE` (1 to 5 accepted with core 0;
  0 and 6 and above rejected silently).

## 7. Summary for the board item

1. On the ST build the NXP-form call is refused by `drv_ioctl` at `O/gc_hal_kernel_driver.c:649-656`
   with `-ENOTTY`, before any copy of the interface, any lock, refcount, database entry, power-up or
   clock enable (§2.3). The only possible side effect is one `pr_err` line, and only in a `DEBUG=1` build.
2. Read dmesg before and after the NXP-form call to turn that into a measurement.
3. The NXP build takes any size up to the full size, so a short size scan there must keep
   `InputBufferSize >= 12`, and for a useful answer `>= 56`.
4. Rejected `hardwareType` values are silent (§2.2); the probe must preset `status` and `id` sentinels.
