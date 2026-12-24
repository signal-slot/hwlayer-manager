# galcore 6.4.11.p4 in the i.MX 8M Nano kernel against the `Nxp6_4_11` ABI, read from source

Date: 2026-12-24. **No board was used.** Portability evidence only (never M1-M3).
Nothing here is measured on the i.MX 8M Nano. This page answers one question
for the board run `fences-f1-f5` and for Q8 of `docs/fences/open-questions.md`:
does the harness's `--fence-source galcore` path with `Abi::Nxp6_4_11`
(`crates/composition-fd/src/galcore.rs`) apply unchanged to the galcore of the
NXP i.MX kernel the Nano runs?

## Tags and pins

| Tag | Meaning |
| --- | --- |
| `[src]` | read from source: `nxp-imx/linux-imx`, tag `lf-6.18.20-2.0.0`, commit `b096ce610e956cc2596006343df8a2a26ed6e019` (shallow clone, checked out, lines counted on the files) |
| `[host]` | read from source and compiled on the host: the gpu-viv headers compiled for x86_64 with the default options (`gcc -I kernel/inc -I kernel/inc/shared ...`), offsets and sizes printed by `offsetof`/`sizeof` |
| `inferred` | a conclusion drawn from what was read |
| `not measured` | needs the board |

Paths: `H/` = `drivers/mxc/gpu-viv/hal/`, `K/` = `H/kernel/`,
`OS/` = `H/os/linux/kernel/`, `S/` = `H/kernel/inc/shared/`. The board's galcore
(`6.4.11.p4.1190909`, built into this kernel, observed 2026-12-24 by the board
facts of the first Nano session) is taken to be this tree; that the board's
binary was built from exactly this commit is `not measured`.

Compared against: `docs/fences/vendor-gpu-fence-sources-design.md` §4 (the
Armadillo-X2 galcore, kernel 6.12.105, `at-6.12.105 @ c81457c3`, which this page
did **not** re-read: that tree is not in this machine's cache) and the harness
code in `crates/composition-fd/src/galcore.rs`.

## 1. Comparison table

| # | Part | Answer for lf-6.18.20 | Matches design §4 / harness | Tag | Citation |
| --- | --- | --- | --- | --- | --- |
| 1 | Device node and ioctl number | the node is `galcore`, created with `device_create` and no mode; the ioctl is the plain integer `30000` (`IOCTL_GCHAL_INTERFACE`), not an `_IOC` code | yes (`IOCTL_GCHAL_INTERFACE = 30000`, node `/dev/galcore`) | `[src]` | `S/gc_hal_driver_shared.h:89`; `OS/gc_hal_kernel_linux.h:109`; `OS/gc_hal_kernel_driver.c:952-954`; `case IOCTL_GCHAL_INTERFACE` `OS/gc_hal_kernel_driver.c:702` |
| 2 | Node permission | no `devnode` callback is set, so the node gets devtmpfs's default: root only (as on the X2). The harness must run as root. | yes (design §4.5 root) | `[src]` for the missing callback, `inferred` for the mode, `not measured` on the board | `OS/gc_hal_kernel_driver.c:938-954` |
| 3 | `DRIVER_ARGS` | the driver reads one `DRIVER_ARGS` with `copy_from_user` (four u64: input buffer, input size, output buffer, output size); the `gcsHAL_INTERFACE` is read from `InputBuffer` for `InputBufferSize` bytes and written back to `OutputBuffer` for `OutputBufferSize` bytes | yes | `[src]` | `OS/gc_hal_kernel_driver.c:704`, `:724-726`, `:767-769` |
| 4 | Size rule | a size **larger** than `sizeof(gcsHAL_INTERFACE)` is refused (`gcvSTATUS_INVALID_ARGUMENT`); any smaller size is accepted. `sizeof(gcsHAL_INTERFACE)` is 384 on the host compile. The harness sends 64 (header 40 plus the 24-byte `UserSignal`). | yes (NXP form 64 bytes, `NXP_FULL_INTERFACE_SIZE = 384`) | `[src]`, 384 `[host]` (board option-dependent build: `not measured`; 64 is below any plausible value, see §3 D3) | `OS/gc_hal_kernel_driver.c:715-721`; `galcore.rs:93`, `:384-391` |
| 5 | `gcsHAL_INTERFACE` header offsets | `command` 0, `hardwareType` 4, `devIndex` 8, `coreIndex` 12, `status` 16, `engine` 20, `ignoreTLS` 24, `commitMutex` 28, `devCtxt` (u64) 32, union `u` at **40** | yes, every offset of `Abi::Nxp6_4_11` (`dev_index_offset` 8, `core_index_offset` 12, `status_offset` 16, `engine_offset` 20, `ignore_tls_offset` 24, `commit_mutex_offset` 28, `dev_ctxt_offset` 32, union 40) | struct `[src]`, offsets `[host]` | `S/gc_hal_driver_shared.h:1139-1160` (members), `:1160` onward (union `u`); `galcore.rs:308-380` |
| 6 | `gcsHAL_VERSION` | `major`, `minor`, `patch` (i32) then `build` (u32); 16 bytes; `build` at member offset 12 | yes (`HalVersion`) | struct `[src]`, size/offset `[host]` | `S/gc_hal_driver_shared.h:118-126` |
| 7 | `gcsHAL_USER_SIGNAL` | `command` 0, `id` 4 (in/out), `manualReset` 8, `wait` 12, `state` 16, `status` 20; 24 bytes | yes (`HalUserSignal`, `LARGEST_MEMBER`) | struct `[src]`, offsets `[host]` | `S/gc_hal_driver_shared.h:713-731` |
| 8 | `gcsHAL_CREATE_NATIVE_FENCE` | `signal` (u64) at 0, `fenceFD` (i32) at 8; 16 bytes | yes (`HalCreateNativeFence`) | struct `[src]`, offsets `[host]` | `S/gc_hal_driver_shared.h:1001-1008` |
| 9 | Command codes | `gcvHAL_VERSION` = 1, `gcvHAL_USER_SIGNAL` = 20, `gcvHAL_CREATE_NATIVE_FENCE` = 37; `gcvHARDWARE_3D2D` = 1, `gcvHARDWARE_3D` = 2; `gcvUSER_SIGNAL_CREATE`/`DESTROY`/`SIGNAL`/`WAIT` = 0/1/2/3 | yes (`HAL_VERSION`, `HAL_USER_SIGNAL`, `HAL_CREATE_NATIVE_FENCE`, `HARDWARE_3D`, `USER_SIGNAL_*`) | enums `[src]`, values `[host]` | `S/gc_hal_enum_shared.h:1845` (`VERSION`), `:1884` (`USER_SIGNAL`), `:1928` (`CREATE_NATIVE_FENCE`), `:1474-1479` (hardware types), `:1486-1493` (user-signal codes); `galcore.rs:69-85` |
| 10 | VERSION reply | `gckDEVICE_Version` fills `major`/`minor`/`patch`/`build` from `gcvVERSION_*` = **6, 4, 11, 1190909**; `gcvVERSION_STRING` is `"6.4.11.p4.1190909"`. Equal to `Abi::Nxp6_4_11.expected_version()`. | yes, exactly | `[src]` | `K/inc/gc_hal_version.h:58-66`; `K/gc_hal_kernel.c:5482-5493` (device level), `:3484-3493` (kernel level); `galcore.rs:395-412` |
| 11 | VERSION needs no GPU core | `gcvHAL_VERSION` is answered in `gckDEVICE_Dispatch` before any `Device->kernels[]` lookup, so the reply does not depend on `hardwareType`, `coreIndex` or an existing 3D kernel. The harness sends `hardwareType = 3D`, `devIndex = 0`. | yes (`VERSION_HW_TYPE`, "device-level command") | `[src]` | `K/gc_hal_kernel.c:5593-5594`, `:5611-5613` |
| 12 | `devIndex` / `devCtxt` | the driver selects `gal_device->devices[iface.devIndex]` with **no range check** and records `devIndex` as `data->devIndex`; `devCtxt` is not read on Linux. The harness sends 0 and 0. | yes (`devIndex = 0`) | `[src]` | `OS/gc_hal_kernel_driver.c:744`, `:755` |
| 13 | Dispatch of USER_SIGNAL / NATIVE_FENCE to a core | for `hardwareType` 3D, 3D2D or VIP, the kernel object is `Device->kernels[coreIndex]`; a NULL kernel gives `gcvSTATUS_INVALID_ARGUMENT`. The harness probes 3D, then 3D2D, with `coreIndex = 0`. | yes (`HW_TYPE_PROBE_ORDER`) | `[src]`; that the Nano's one GC7000UL core fills `kernels[0]` is `inferred` (the DT gives `cores = <&gpu>`, one core) | `K/gc_hal_kernel.c:5620-5632`; `arch/arm64/boot/dts/freescale/imx8mn.dtsi:1377-1379` |
| 14 | USER_SIGNAL code is built in | the `USER_SIGNAL` case of `gckKERNEL_Dispatch` and `gckOS_*UserSignal` exist only if `USE_NEW_LINUX_SIGNAL` is 0. Default 0 in `gc_hal_options.h`; `Kbuild` passes `-DUSE_NEW_LINUX_SIGNAL=0` unless the build variable is 1. Neither `config` nor the NXP defconfig sets it to 1. | yes (X2 build also has it) | `[src]`; the board binary's value `not measured` (a command compiled out answers `gcvSTATUS_INVALID_ARGUMENT`, see §3 D2) | `K/gc_hal_kernel.c:3187`; `K/inc/gc_hal_options.h:92-93`; `drivers/mxc/gpu-viv/Kbuild:247-251` |
| 15 | USER_SIGNAL CREATE | `gckOS_CreateUserSignal` makes a signal with `ref = 1`, an integer id in the global `Os->signalDB`, `done = 0`, `fence = NULL`; the id is returned in `UserSignal.id`; then the id is added to the **calling process's** database as `gcvDB_SIGNAL` | yes | `[src]` | `K/gc_hal_kernel.c:3191-3200`; `OS/gc_hal_kernel_os.c:5342-5383`, `:5843-5853` |
| 16 | USER_SIGNAL SIGNAL (the lookup) | `gckOS_SignalUserSignal` calls `gckOS_Signal`, which finds the signal by id in the **driver-global** `Os->signalDB` (`_QueryIntegerId` = `idr_find`). **No owner check:** `signal->process` is written at create time and never read. Any process that can open `/dev/galcore` can set any live id. | yes (the §4.6 recovery premise) | `[src]` | `OS/gc_hal_kernel_os.c:5504-5506` (lookup), `:5359` (only use of `signal->process`), `:340-360` (`_QueryIntegerId`), `:5954-5957`; `K/gc_hal_kernel.c:3210-3215` |
| 17 | What SIGNAL does with `state = 1` | under `signal->lock`: `done = 1`, wake waiters, take `signal->fence` and clear it; outside the lock `dma_fence_signal(fence)` then `dma_fence_put(fence)`, synchronously in the ioctl; the temporary reference taken for the call is dropped afterwards | yes | `[src]` | `OS/gc_hal_kernel_os.c:5484-5570` (`:5533-5551` the fence part) |
| 18 | CREATE_NATIVE_FENCE | compiled in only with `gcdLINUX_SYNC_FILE`, which `Kbuild` sets when `CONFIG_SYNC_FILE` (or `CONFIG_SYNC`) is set. The NXP config has `CONFIG_SYNC_FILE=y` and DRM selects it. The kernel calls `gckOS_CreateNativeFence` (the `CONFIG_SYNC_FILE` variant at `:6665`), which looks up the signal id, calls `viv_fence_create`, `sync_file_create` and installs a `O_CLOEXEC` fd; the fd is returned in `fenceFD`. | yes | `[src]`; the board kernel's `CONFIG_SYNC_FILE` `not measured` | `drivers/mxc/gpu-viv/Kbuild:158-167`; `arch/arm64/configs/imx.config:8`; `drivers/gpu/drm/Kconfig:15`; `K/gc_hal_kernel.c:3686-3695`; `OS/gc_hal_kernel_os.c:6665-6716` |
| 19 | One fence per signal; create-after-signal | `viv_fence_create` takes a reference on the signal (`gckOS_MapSignal`, `ref++`); if the signal already holds a fence, that older fence is detached (`signal->fence = NULL`) and never signalled by this signal; if the signal is already `done`, the new fence is signalled and freed and `NULL` is returned (`fenceFD = -1`, `gcvSTATUS_OUT_OF_MEMORY`) | yes (the "order matters" and "one fence per signal" rules of design §4.2) | `[src]` | `OS/gc_hal_kernel_sync.c:299-366` (`:312` MapSignal, `:340-349` detach, `:358-366` already signalled); `OS/gc_hal_kernel_os.c:5768-5800` |
| 20 | ioctl return and `status` | the command result is `Interface->status`, set at `OnError:` of `gckKERNEL_Dispatch`; `drv_ioctl` still copies the interface out and returns 0. `gcvSTATUS_INTERRUPTED` gives `-ERESTARTSYS`; argument or copy errors give `-ENOTTY` (`ret` starts as `-ENOTTY`). The harness checks both (`status < 0`). | yes | `[src]` | `K/gc_hal_kernel.c:3870-3872`; `OS/gc_hal_kernel_driver.c:667`, `:757-763`, `:767-780` |
| 21 | What process close does to user signals | `drv_release` calls `gckKERNEL_AttachProcessEx(.., gcvFALSE, pidOpen)` for every kernel; that calls `gckKERNEL_DestroyProcessDB`, which decrements the per-PID database's `refs`. Only when it reaches zero (the process's last open fd; the pid is the tgid) are the records freed, and a `gcvDB_SIGNAL` record runs `gckOS_DestroyUserSignal` -> `gckOS_DestroySignal`, which **only drops one reference** and frees the signal and its id when the count reaches 0. A signal with an exported fence keeps the fence's reference, so it and its id stay in `Os->signalDB`, unsignalled. | yes (the orphan reasoning of §4.6) | `[src]` | `OS/gc_hal_kernel_driver.c:602-662`; `K/gc_hal_kernel.c:4032-4040` (detach path), `:4020`; `K/gc_hal_kernel_db.c:1162-1203` (refs), `:1283-1295` (`gcvDB_SIGNAL`, only `#if !USE_NEW_LINUX_SIGNAL`); `OS/gc_hal_kernel_os.c:5408-5455`, `:5875-5878` |
| 22 | Power effect of open/close | last client detach broadcasts `gcvBROADCAST_LAST_PROCESS`, which sets `gcvPOWER_OFF_BROADCAST`; open does not power the GPU on (first-process broadcast only logs) | yes (§4.7) | `[src]` | `K/gc_hal_kernel.c:4062-4070`; `OS/gc_hal_kernel_os.c:4425-4435` |
| 23 | No error propagation | no path sets a dma_fence error from a signal; a hang is not read here | yes (§4.5 "No error", F3a BLOCKED) | `[src]`: `grep -rn set_error drivers/mxc/gpu-viv` finds nothing, so no `dma_fence_set_error` exists in this tree; `gckOS_Signal` only signals. Behaviour on a GPU hang `not measured` | grep over `drivers/mxc/gpu-viv`; `OS/gc_hal_kernel_os.c:5533-5551` |
| 24 | Which kernel config builds galcore | `CONFIG_MXC_GPU_VIV=y` (built in) in `imx_v8_defconfig:1030` and `imx.config:231`; `CONFIG_DRM_ETNAVIV=n` in `imx.config:19`; `VIVANTE_ENABLE_VG` is forced to 0 in `Kbuild`, so `gcdENABLE_VG=0` | consistent with "galcore built into the NXP kernel" | `[src]` | `arch/arm64/configs/imx_v8_defconfig:1030`; `arch/arm64/configs/imx.config:19`, `:231`; `drivers/mxc/gpu-viv/Kbuild:144`, `:277-281` |
| 25 | Nano DT binding | galcore binds through `imx8_gpu_ss` (`fsl,imx8mn-gpu`, `fsl,imx8-gpu-ss`, `cores = <&gpu>`); the `gpu@38000000` node itself keeps `compatible = "vivante,gc"`, the compatible etnaviv matches (`docs/observed/imx8mn-gpu-source.md` §1). With `DRM_ETNAVIV=n` there is no etnaviv render node. The platform glue sets `LIMIT_4G_ADDRESS` for `fsl,imx8mn-gpu`. | n/a (platform, not ABI) | `[src]` | `arch/arm64/boot/dts/freescale/imx8mn.dtsi:1324-1325`, `:1376-1385`; `H/os/linux/kernel/platform/freescale/gc_hal_kernel_platform_imx.c:564`, `:1936-1938` |

Lines of the X2 page that were cited as `G/...` land on the same constructs in
this tree: `gc_hal_kernel.c` 3187-3200 / 3484-3493 / 3686-3695 / 5593,
`gc_hal_kernel_driver.c` 715-721 / 767, `gc_hal_kernel_os.c` 5338-5383 /
5404-5455 / 5480-5570 / 5950-5952 / 6661-6716, `gc_hal_kernel_sync.c` 338-366,
`gc_hal_kernel_db.c` 1283-1295 and `gc_hal_kernel_os.c:4427-4432` all point at
the same functions and statements here, within one or two lines. Inferred from
that: the X2 and the Nano share one gpu-viv source drop (6.4.11.p4.1190909).
That inference rests on the design page's citations, not on a re-read of the X2
tree.

## 2. Verdict

**The `Nxp6_4_11` path of the harness should apply unchanged to the Nano's
galcore** (`read from source`, `lf-6.18.20-2.0.0 b096ce610e95`; for the board
binary `inferred`, `not measured`).

Every field the NXP form touches (header offsets 0-40, union at 40, the three
union members, the command and sub-command codes, `VERSION` = 6.4.11.1190909,
the 64-byte buffer, `devIndex = 0`, `hardwareType` 3D then 3D2D) is identical in
this tree. The two properties the orphan recovery rests on hold as well: the
signal lookup by id has no owner check, and process close only drops a
reference, leaving the exported fence and its id alive. So `galcore-release` by
id from a second process (the Q7 plan) is possible in source, with the same
caveat as the X2: it was not run (`not measured`).

The "6.4.11.p4 should be Nxp6_4_11, like the X2" expectation of the plan is
confirmed in source. What remains for the board is to see that the binary
behaves like its source: the `GALCORE-SOURCE` line and the `VERSION` reply.

## 3. Differences that could make the probe say `galcore-abi-unknown`

`probe_abi` returns `AbiUnknown` when the NXP-form `VERSION` reply is anything
other than exactly 6, 4, 11, 1190909 (including a negative `status` or a
different version), or when the ioctl was refused and the ST-form reply is not
exactly 6, 4, 21, 1058597 (`galcore.rs:728-773`). Against this tree:

| ID | Possible difference | Effect | Present in the source read? | Tag |
| --- | --- | --- | --- | --- |
| D1 | The board's binary reports another build number or patch level (a different p-level of 6.4.11 in the same kernel, or a vendor module patched by the board's distribution) | `AbiUnknown` with `nxp: Version(..)` and no ST form tried | No: `gc_hal_version.h:58-66` gives 6.4.11.1190909; the board facts' `6.4.11.p4.1190909` is the same string. A mismatch would mean the board's binary is not this tree. | `[src]`; board `not measured` |
| D2 | `USE_NEW_LINUX_SIGNAL=1` or `gcdLINUX_SYNC_FILE=0` in the board's build | `VERSION` still matches (the probe passes), then step `Create` fails with a `Status` (command compiled out: `default:` -> `gcvSTATUS_INVALID_ARGUMENT`) or `NativeFence` fails. This is **not** `galcore-abi-unknown`; it shows as `galcore-create-failed` / no native fence. | No for this tree's defaults (§1 rows 14, 18); the board's build flags are `not measured` | `[src]`, `inferred` |
| D3 | `sizeof(gcsHAL_INTERFACE)` smaller than 64 on the board build | the size rule refuses a size above `sizeof`; a refused NXP form would send the ST form (376 bytes), which would be refused too (bigger than the struct), and `AbiUnknown` would carry two `Refused` replies | No: the header alone is 40 bytes and the union is at least `sizeof(gcsHAL_CHIP_INFO)`; 384 on the host compile. The 64-byte buffer is below every size this struct can have. | `[src]`, `[host]` |
| D4 | The ioctl is answered with `-ENOTTY` for a reason other than size (for example `data == NULL`, or `devIndex` pointing at no device) | the NXP form counts as `Refused` and the ST form (376 bytes) is sent; it is below 384, so it is not refused for size, and the reply cannot equal 6.4.21.1058597, so the result is `AbiUnknown` with both replies printed | No in the normal path: `data` is set by `drv_open`; `devIndex = 0` is a valid device because `devCount >= 1` for a bound GPU. If galcore were not bound (probe failed at boot) `/dev/galcore` would not exist (`Open` step, `NotFound`). | `[src]` |
| D5 | `VERSION` answered with a negative `status` | `AbiUnknown` with `nxp: Status(..)`, no ST form | No: `gckDEVICE_Version` always returns `gcvSTATUS_OK`, and `gckDEVICE_Dispatch` takes the device-level branch before the core lookup. | `[src]` |
| D6 | A different struct layout in a **different** source drop (header without `devIndex`, as in the ST gcnano 6.4.21) | the NXP form gets an ST reply at other offsets and `AbiUnknown` | No: this tree has the `devIndex` and `devCtxt` fields. | `[src]`, `[host]` |

None of D1-D6 is present in the source. D1 is the only one that can be decided
only by the board, and the probe is the right check for it: it prints the reply.

Other points the board session should know, none of them an ABI difference:

1. **Per-fd vs per-process close.** The database reference is per process (tgid).
   Two fds in one process share one `DestroyProcessDB` count, so the harness's
   signals are freed (their reference dropped) only when the process's last fd
   closes. This matches §4.6 and does not change the harness.
2. **`devIndex` is not range-checked** (`OS/gc_hal_kernel_driver.c:755`). The
   harness sends 0. Nothing in the harness may send another value.
3. **`dump_trigger`** exists here too (`OS/gc_hal_kernel_device.c:802`, `:1054`); its
   read handler was not read in this item, so keep the X2 rule: a preflight must
   not read it (`inferred`).
4. **Mainline etnaviv is not in this kernel.** `CONFIG_DRM_ETNAVIV=n` in
   `imx.config:19`. The F-rows must use `--fence-source galcore`, not an etnaviv
   producer (`docs/observed/imx8mn-gpu-source.md` sections 3-6 describe mainline
   etnaviv and do not apply to this kernel).
5. **SW_SYNC and vgem**: neither `imx_v8_defconfig` nor `imx.config` mentions
   `SW_SYNC` or `VGEM` (`grep`, `[src]`), matching the plan's statement that they
   are off; galcore is then the only fence source, as on the X2 (`inferred`).

## 4. Not read, not measured

- The Armadillo-X2 tree (`at-6.12.105`): the identity of the two gpu-viv drops
  rests on the line citations of design §4 (`inferred`).
- `gc_hal_kernel_platform_imx.c` beyond the compatible matching lines, the
  `gcsMODULE_PARAMETERS` defaults (`gpuTimeout`, `recovery`) and the power/clock
  code. The hold behaviour (no timer on a native fence) is the X2's reading
  (design §4.4) and was not re-derived here; the code read here
  (`gckOS_Signal`, `viv_fence_create`) has no timer on a fence.
- The board: the binary's `VERSION` reply, the device node's mode, the owner of
  `/dev/galcore`, the build flags of §3 D2, the DRM driver and plane of the
  LCDIF, whether the LCDIF waits on the fence, the number of signal ids. All
  belong to the F1-F5 and Q7 sessions.

## 5. Source of the numbers

The `[host]` values come from a 25-line C program compiled outside the
repository against the headers of the pinned tree; it printed
`sizeof(gcsHAL_INTERFACE) = 384`, `sizeof(gcsHAL_VERSION) = 16`,
`sizeof(gcsHAL_USER_SIGNAL) = 24`, `sizeof(gcsHAL_CREATE_NATIVE_FENCE) = 16`,
the offsets of row 5 (`devIndex` 8 ... `devCtxt` 32, `u` 40), `USER_SIGNAL`
members at 4/8/12/16/20, `fenceFD` at 8, `build` at 12, and the enum values
`gcvHAL_VERSION` 1, `gcvHAL_USER_SIGNAL` 20, `gcvHAL_CREATE_NATIVE_FENCE` 37,
`gcvHARDWARE_3D` 2, `gcvUSER_SIGNAL_SIGNAL` 2, `IOCTL_GCHAL_INTERFACE` 30000.
The host is x86_64; the arm64 build has the same layout here because every
member before `u` is 4 bytes except the 8-byte-aligned `devCtxt` at 32
(`inferred`; the harness's offset tests assert the same values).
