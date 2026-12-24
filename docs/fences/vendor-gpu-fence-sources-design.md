# Design: vendor GPU fence sources behind `FenceSource` (AM62P pvrsrvkm, Armadillo-X2 galcore, STM32MP257F-DK galcore)

Plan #478, item `vendor-fence-design`, 2026-12-21. **Host-only design note.** No board was touched,
no code was written, and nothing here was run. It makes no milestone claim and never counts toward
M1, M2 or M3. For each vendor GPU driver of the three idle boards, it judges whether a
`--fence-source <vendor>` could sit behind drm-harness's `FenceSource` trait. The board facts come
from the three survey pages of this plan:

- [`gpu-driver-verdin-am62p-2026-12-21.md`](gpu-driver-verdin-am62p-2026-12-21.md) (pvrsrvkm);
- [`gpu-driver-armadillo-x2-2026-12-21.md`](gpu-driver-armadillo-x2-2026-12-21.md) (NXP galcore);
- [`gpu-driver-stm32mp257f-dk-2026-12-21.md`](gpu-driver-stm32mp257f-dk-2026-12-21.md) (ST gcnano galcore).

The precedent is [`kbase-kcpu-fence-design.md`](kbase-kcpu-fence-design.md) (OK3572-C).

## 0. Short result

| Driver (board) | What the fence is | F1 hold | F2 signal | F3a error | F4 timeout | Crash safety | Verdict | Name |
|---|---|---|---|---|---|---|---|---|
| TI img-rogue `pvrsrvkm` (Verdin AM62P) | a CPU-advanced **software timeline** inside the vendor module (`PVR_SW_SYNC_*`), not a GPU job | yes, no limit | yes, synchronous | BLOCKED (no error path) | yes, no limit | designed (read from source): the kernel signals everything when the timeline fd closes. **Refuted on the AM62P when the holder also holds the commit on `card0`** (observed 2026-12-24, see §3.7) | **feasible with limits** | `pvr-sw` |
| NXP galcore 6.4.11.p4 (Armadillo-X2) | a **user signal** wrapped as a native fence (`gcvHAL_CREATE_NATIVE_FENCE`), released from the CPU, not a GPU job | yes, no limit | yes, synchronous | BLOCKED (no error path) | yes, no limit | **none**: a fence left behind by a dead holder never signals | **feasible with limits** | `galcore` |
| ST gcnano galcore 6.4.21 (STM32MP257F-DK) | the same mechanism, but a different build with a different ABI | yes, no limit | yes, synchronous | BLOCKED (no error path) | yes, no limit | **none** (as on the X2) | **feasible with limits** | `galcore` (same source, second ABI) |
| GPU-job-backed variants of all three | a fence the GPU signals | — | — | — | — | — | **not feasible** for this harness without the closed userspace (§6) | — |

All four rows are `inferred` from the tagged facts in §3–§6. None of the three fences is a GPU job
fence. Each one is, like `sw_sync` and `kbase-kcpu`, a kernel `dma_fence` that a CPU-side ioctl
signals. A PASS with any of them is a statement about the display driver's in-fence handling, not
about GPU completion (§7).

## 1. Statement tags and pins

- `observed 2026-12-21`: a board fact taken from the survey pages above, with the date they carry.
  No board was accessed for this note.
- `read from source (ti-rogue @ 72723eea)`: TI `graphics/ti-img-rogue-driver`, branch
  `linuxws/scarthgap/k6.12/25.2.6850647`, commit `72723eea0cab47c20e5734c1c7b9a441ed2d74c2`. This is
  the pin of the AM62P survey's §1.1. I re-fetched it on 2026-12-21 (shallow clone, into this task's
  temporary directory) and re-read the lines cited in §3. `L/` = `services/server/env/linux/`.
- `read from source (at-6.12.105 @ c81457c3)`: Atmark `linux-6.12-at`, tag `6.12.105-r0`, commit
  `c81457c34d65b452e985ff129784ba7b6ccc7d66`. This is the pin of the X2 survey's §1.1. I re-fetched it
  on 2026-12-21 (sparse, `drivers/mxc/gpu-viv`) and re-read the lines cited in §4. `G/` =
  `drivers/mxc/gpu-viv/`, `G/os/` = `G/hal/os/linux/kernel/`, `G/k/` = `G/hal/kernel/`, `G/sh/` =
  `G/hal/kernel/inc/shared/`.
- `read from source (gcnano @ dc7084b)`: `STMicroelectronics/gcnano-binaries`, commit
  `dc7084b153d26087c12c1b08256cedf17fa12b06`, directory `gcnano-driver-stm32mp/`. This is the pin of
  the STM32 survey's §1.1. I re-fetched it on 2026-12-21 (blobless, sparse) and re-read the lines cited
  in §5. `O/` = `hal/os/linux/kernel/`, `K/` = `hal/kernel/`, `S/` = `hal/kernel/inc/shared/`.
- `read from source (repo)`: read in this repository at `4e292ebf` (the tip this note was written
  against), mainly `tools/drm-harness/src/fence_source.rs`, `fences.rs`, `implicit_sync.rs`,
  `main.rs` and `crates/composition-fd/src/`.
- `inferred`: a conclusion from tagged statements.
- `not measured`: no value exists yet. A board run must supply it.

The surveys' caveats still apply and are not repeated in full here. Each pinned tree is the closest
readable source for the board binary; none of the board modules was rebuilt from its pin to compare.
The struct offsets in §4–§5 come from host compiles of the pinned headers.

## 2. What F1–F4 need from a source (the harness contract)

All `read from source (repo)`:

- **The trait** (`tools/drm-harness/src/fence_source.rs:281-309`): `create(point) -> OwnedFd`,
  `signal_to(point)`, `signal_all()`, `hold_limit_ms() -> Option<u64>` (default `None`),
  `fail(point) -> Ok(None)` by default (no error source), and `info_line()` (default `None`).
- **Points are dense and start at 1.** `FenceGuard::fence` hands the source `next + 1` and nothing
  else (`fences.rs:299-307`). This matters for `pvr-sw`, whose kernel picks the point itself (§3.3).
- **Hold limit.** `hold_limit_ms()` feeds `blocked_by_hold_limit` for the holding scenarios
  `fence-hold`, `fence-timeout`, `implicit-hold` and `implicit-override` (`fences.rs:487-507`). A
  source with no limit (`None`, as `sw_sync`) never BLOCKs a hold. The `hold_end` wording table
  (`fence_source.rs:337-359`) needs no new arm for a source without a limit.
- **F3a.** `fence-error` runs only if `fail()` can end a fence with an error. Otherwise it is BLOCKED
  `no fence source that can signal an error` (`fences.rs:22-31`, `blocked_by_source` at `:509-518`).
- **F4.** `fence-timeout` holds a fence past the engine's latch timeout, then signals it and expects
  the frame to latch (`fences.rs:1230-1290`). It needs a hold longer than the latch timeout, which a
  source without a limit gives.
- **Signalling on every path.** The harness signals every fence it created before it closes the
  session: after each scenario, at the end, and in `FenceGuard`'s drop, also on SIGTERM/SIGINT
  (`fences.rs:43-51`). It cannot do this after a SIGKILL or an abort. A source whose kernel does not
  release fences when the process dies is therefore a risk to the board session (§4.6).
- **No `unsafe` in the harness.** `tools/drm-harness` is `#![forbid(unsafe_code)]` (`main.rs:9`).
  Raw ioctls live in `crates/composition-fd`, whose modules each declare
  `unsafe extern "C" { fn ioctl(...) }` (for example `kbase.rs:241-243`, `v3d.rs:391-393`). No
  external FFI crate is used. The harness side sits behind a device trait with fakes, as `KcpuDevice`
  does (`fence_source.rs:1590-1630`).
- **The three boards' in-fence runs.** On the AM62P (2026-12-13), the X2 (2026-12-12) and the
  STM32MP257F-DK (2026-12-12), F1, F2, F3a and F4 are all BLOCKED `no fence source`, because none of
  the three kernels has a usable `sw_sync` or `vgem` (in-fence pages, `observed 2026-12-12` /
  `observed 2026-12-13`). Any one of the three sources below would give F1, F2 and F4 a fence. F3a
  stays BLOCKED on all three (§3.5, §4.5, §5.5).

## 3. TI img-rogue `pvrsrvkm` (Verdin AM62P): `--fence-source pvr-sw`

### 3.1 Board facts it rests on (`observed 2026-12-21`, AM62P survey §2)

- `pvrsrvkm` DDK 25.2@6850647 is an out-of-tree module on Torizon OS 7.6.1 with kernel 6.6.138-7.6.1.
- It drives `card1` and `renderD128`. `renderD128` is `crw-rw-rw- root:render`. Display is `tidss`
  on `card0`.
- The module strings contain `PVR_SYNC_FORCE_SW_ONLY_CMD`, `PVR_SW_SYNC_CREATE_FENCE_CMD`,
  `PVR_SW_SYNC_INC_CMD` and `attempt to advance SW timeline beyond last defined point`.
- `# CONFIG_SW_SYNC is not set`.
- The GPU is in use by a GL demo container.

### 3.2 Ioctl sequence

Everything goes through **one dedicated fd per timeline** on the render node whose
`device/driver` is `pvrsrvkm`. The DRM type is `'d'` and `DRM_COMMAND_BASE` is 0x40.

| Step | Ioctl | Nr | Request | Argument | Source (`ti-rogue @ 72723eea`) |
|---|---|---|---|---|---|
| 0 | `open(renderD128, O_RDWR\|O_CLOEXEC)` | — | — | — | node mode `observed 2026-12-21` |
| 1 | `DRM_IOCTL_PVR_SRVKM_INIT`, `init_module = PVR_SRVKM_SYNC_INIT (2)` | 0x45 | `_IOW`, 4 B = `0x40046445` | `struct drm_pvr_srvkm_init_data` | `include/drm/pvr_drm.h:94-102, 151-153`; handler `L/module_common.c:810-857` |
| 2 | `DRM_IOCTL_PVR_SYNC_FORCE_SW_ONLY_CMD` | 0x42 | `_IO` = `0x00006442` | none | `pvr_drm.h:140-141`; `L/pvr_sync_file.c:839-858` |
| 3 (per point) | `DRM_IOCTL_PVR_SW_SYNC_CREATE_FENCE_CMD` | 0x43 | `_IOWR`, 48 B = `0xC0306443` | `struct pvr_sw_sync_create_fence_data` (`fence`, `sync_pt_idx` out) | `pvr_drm.h:81-86, 143-145`; `L/pvr_sync_file.c:937-981` |
| 4 (release) | `DRM_IOCTL_PVR_SW_SYNC_INC_CMD` | 0x44 | `_IOR`, 8 B = `0x80086444` | `struct pvr_sw_timeline_advance_data` (new value out) | `pvr_drm.h:90-92, 147-149`; `L/pvr_sync_file.c:983-1001` |
| 5 (teardown) | `close(timeline fd)` | — | — | — | `L/pvr_sync_file.c:200-233` |

The request numbers are `inferred` from the `_IO*` macros and the struct sizes. The table rows are
`read from source (ti-rogue)`: the ioctl table entries at `L/pvr_drm.c:437-456`, all
`DRM_RENDER_ALLOW`, under `SUPPORT_NATIVE_FENCE_SYNC && !USE_PVRSYNC_DEVNODE`.

### 3.3 Struct layouts (`read from source (ti-rogue)`, `include/drm/pvr_drm.h`)

```c
struct drm_pvr_srvkm_init_data { __u32 init_module; };            /* :100-102, 4 B */
struct pvr_sw_sync_create_fence_data {                             /* :81-86, 48 B */
    char  name[32];      /* ignored by the SW path */
    __s32 fence;         /* out: the sync_file fd (O_CLOEXEC) */
    __u32 pad;
    __u64 sync_pt_idx;   /* out: the point the kernel gave this fence */
};
struct pvr_sw_timeline_advance_data { __u64 sync_pt_idx; };       /* :90-92, 8 B, out: new current value */
```

The header promises fixed-width fields with no compiler padding (`pvr_drm.h:55-66`), so the
layouts are the same for 32-bit and 64-bit callers (`read from source`).

Point semantics, `read from source (ti-rogue)`:

- **Create** gives the fence `next_value++` and returns it in `sync_pt_idx`
  (`L/pvr_counting_timeline.c:224-259`). The timeline starts at `current_value = 0` and
  `next_value = 1` (`:127-167`), so a fresh timeline's points are 1, 2, 3 and so on. The caller
  cannot choose the point.
- **INC** advances `current_value` by exactly one and signals every active fence with
  `value <= current_value` (`:261-298`). If `current_value == next_value - 1` it refuses: it returns
  false, which becomes `-EPERM` plus a `pr_err` line (`L/pvr_sync_file.c:983-1001`).

Mapping onto the harness (`inferred`): `FenceGuard`'s points are dense from 1 (§2). With one timeline
per source, created in order, the kernel's `sync_pt_idx` therefore equals the harness's `point`.
`create(point)` must check that equality and refuse a mismatch with `InvalidData`. `signal_to(point)`
calls INC `point − current` times and never more, so it never reaches the `-EPERM` / `pr_err` path.
It keeps `current` from the value INC writes back.

### 3.4 Hold and release

- **Hold.** The fence stays pending until INC reaches its value or the timeline closes. Nothing in
  `pvr_counting_timeline.c`, `pvr_sw_fence.c` or `pvr_sync_file.c` arms a timer (AM62P survey §3.2,
  `read from source (ti-rogue)`). `hold_limit_ms()` = `None`.
- **Release.** INC signals synchronously, under the timeline's spinlock and inside the ioctl
  (`L/pvr_counting_timeline.c:261-298`). There is no work-queue hop, unlike `kbase-kcpu`, so F2's
  latency should compare directly with the `sw_sync` F2 runs on other boards (`inferred`).
- **Close.** The last close of the timeline file runs `pvr_sync_api_deinit`, which calls
  `pvr_counting_fence_timeline_force_complete`: every outstanding fence gets a plain
  `dma_fence_signal` (`L/pvr_sync_file.c:200-233`, `L/pvr_counting_timeline.c:169-194`; the
  comment at `:208-213` names "wedge the system" as the reason). **A harness that dies, even by
  SIGKILL, therefore releases its fences when the kernel closes its files** (`inferred`). This
  matches `sw_sync` and is better than galcore (§4.6). **Qualified by a later measurement:** that reasoning holds only if the timeline fd is actually closed. On the AM62P, when the killed harness also held the pending commit on `card0`, the exit path closed `card0` first and blocked there, so the timeline fd was never released and the fence was never signalled (observed 2026-12-24, portability evidence only: [kill-recovery-verdin-am62p-2026-12-24.md](kill-recovery-verdin-am62p-2026-12-24.md)).
- **One kind of connection per fd.** With the tree's default `ON_CONNECT` init mode, a file that
  already has a Services connection answers `SRVKM_INIT{SYNC}` with `-EINVAL`
  (`L/module_common.c:648-662`). Setup ioctls are refused with `-EBUSY` once a non-setup sync ioctl
  has run on that file (`L/pvr_sync_ioctl_common.c:83-99, 245-309`). The source must open a fresh
  fd and run steps 1–2 before any create (`read from source`).
- **Root / blob.** Neither is needed. The node is world read-write (`observed 2026-12-21`), every
  entry is `DRM_RENDER_ALLOW`, and `SYNC_INIT` neither initialises the device nor loads firmware
  (AM62P survey §3.1, `L/module_common.c:711-730`, `read from source`). The closed `libsrv_um` is not
  used.

### 3.5 Limits

- **No error.** No file of the native sync path calls `dma_fence_set_error` (AM62P survey §3.2,
  grep, `read from source`). `fail()` = `Ok(None)`, so F3a stays BLOCKED `no fence source that can
  signal an error`.
- **No limit.** F1 and F4 can hold as long as `--hold-ms` asks.
- **Not a producer.** The fence is a software counting fence (`pvr_sw_fence_ops`). Its `sync_file`
  is a standard one (`sync_file_create` at `L/pvr_sync_file.c:962`). Whether `tidss` honours it as an
  `IN_FENCE_FD` is `not measured`. That is the open board question since the 2026-12-13 in-fence page.
- **Fds.** Each create reserves one CLOEXEC fd (`get_unused_fd_flags`, `L/pvr_sync_file.c:942`),
  and the process fd limit is the only cap (`inferred`).

### 3.6 Raw ioctls from Rust, and risks to a board session

- **Unsafe.** It needs four `ioctl` calls and the `OwnedFd::from_raw_fd` adoption of the returned
  `fence`. That unsafe code belongs in a new `crates/composition-fd/src/pvr.rs`, following
  `kbase.rs`: `#[repr(C)]` mirrors, `size_of` tests (4/48/8), request-number tests and a private
  `unsafe trait` tying each struct to its request. `tools/drm-harness` keeps
  `#![forbid(unsafe_code)]` and no FFI crate is needed (`inferred`).
- **GPU hang or watchdog.** None is expected: no GPU job, no firmware command and no Services
  connection are involved (`read from source`). The stalled-CCB watchdog (~10–20 s, AM62P survey
  §3.4) applies only to GPU jobs and is not involved (`inferred`).
- **Shared device.** The demo container's GL client uses the same node through its own files. A
  sync-only file touches no device state (`inferred` from `L/module_common.c:711-730`). Whether
  opening the node disturbs the running client is `not measured`.
- **dmesg.** The design never over-advances, so the `pr_err` of `:996` should not appear (`inferred`).
- **AM62P project rule.** A board run with this source stays on the running Torizon and never changes
  the boot chain. It still ends with `scripts/am62p-torizon-check.sh` and a dated `TORIZON UP` line.

### 3.7 Verdict

**Feasible with limits** (`inferred`). It is the smallest of the three: four ioctls, non-root,
with no hold limit and no error path. The earlier reading that it is crash-safe was `inferred` from source and is **refuted for a holder that also holds the display commit**: on the AM62P, `kill -9` left the display stuck, closing the timeline fd did not recover it, and the Torizon hung_task panic rebooted the board after 120 to 240 s (observed 172.8 s in one run, observed 2026-12-24, portability evidence only, not M1 to M3: [kill-recovery-verdin-am62p-2026-12-24.md](kill-recovery-verdin-am62p-2026-12-24.md) ). The fence-only case (no `card0` open) was not measured. It is a software timeline, not a producer, and a
PASS counts like a `sw_sync` PASS. Source name: **`pvr-sw`**. Auto selection never picks it, the
same rule as `vgem`, `panthor`, `v3d` and `kbase-kcpu` (`fence_source.rs:42-53`).

## 4. NXP galcore 6.4.11.p4 (Armadillo-X2): `--fence-source galcore`, ABI `nxp-6.4.11`

### 4.1 Board facts it rests on (`observed 2026-12-21`, X2 survey §2)

- galcore `6.4.11.p4.1190909` is built into kernel `6.12.105-0-at`.
- `/dev/galcore` is char 199:0, `crw------- root:root`, so it is **root only**.
- `CONFIG_SYNC_FILE=y`, and there is no `sw_sync` (no debugfs at all).
- No process held `/dev/galcore` during the survey, so the GPU had no clients.
- Module parameters: `gpuTimeout=30000`, `recovery=0`.
- Display is `imx-drm` on `card1`.

### 4.2 Ioctl sequence

Everything goes through one `/dev/galcore` fd opened `O_RDWR|O_CLOEXEC`, with one ioctl:
`ioctl(fd, 30000, &DRIVER_ARGS)`. The number is a raw integer, not an `_IOC` encoding
(`G/sh/gc_hal_driver_shared.h:89`). The buffer is one `gcsHAL_INTERFACE`, used for input and output.

| Step | `command` (+ subcommand) | Union member | In → out | Source (`at-6.12.105 @ c81457c3`) |
|---|---|---|---|---|
| 1 (open, once) | `gcvHAL_VERSION` = 1 | `gcsHAL_VERSION` | → `major, minor, patch, build`, expected `6, 4, 11, 1190909` | dispatch `G/k/gc_hal_kernel.c:3484-3493` (device level `:5593`); values `G/k/inc/gc_hal_version.h:58-64` |
| 2 (per point) | `gcvHAL_USER_SIGNAL` = 20, `CREATE` = 0, `manualReset = 1` | `gcsHAL_USER_SIGNAL` | → `id` | `G/k/gc_hal_kernel.c:3187-3200`; `G/os/gc_hal_kernel_os.c:5839` |
| 3 (per point) | `gcvHAL_CREATE_NATIVE_FENCE` = 37 | `gcsHAL_CREATE_NATIVE_FENCE` | `signal = id` → `fenceFD` | `G/k/gc_hal_kernel.c:3686-3695`; `G/os/gc_hal_kernel_os.c:6661-6716` |
| 4 (release) | `gcvHAL_USER_SIGNAL`, `SIGNAL` = 2, `state = 1` | `gcsHAL_USER_SIGNAL` | `id` | `G/k/gc_hal_kernel.c:3210-3215`; `gckOS_Signal` `G/os/gc_hal_kernel_os.c:5480-5570` |
| 5 (after release) | `gcvHAL_USER_SIGNAL`, `DESTROY` = 1 | `gcsHAL_USER_SIGNAL` | `id` | `G/k/gc_hal_kernel.c:3187-3248` |
| 6 (teardown) | `close(fd)` | — | — | process DB teardown `G/k/gc_hal_kernel_db.c:1283-1295` |

Command codes and user-signal subcommands are `G/sh/gc_hal_enum_shared.h:1838-1931` and
`:1486-1493` (X2 survey §3.2, `read from source`).

The ioctl's return value is not the command's result:

- the ioctl returns 0 even when the command failed, and the command's result is
  `gcsHAL_INTERFACE.status` (`G/k/gc_hal_kernel.c:3870-3872`);
- `gcvSTATUS_INTERRUPTED` maps to `-ERESTARTSYS`;
- argument and copy errors return `-ENOTTY` (`G/os/gc_hal_kernel_driver.c:665-854`; `ret` starts as
  `-ENOTTY` at `:667`).

Every call must check both the ioctl return and `status` (0 = `gcvSTATUS_OK`, negative = failure)
(`read from source`).

**Order matters.** `CREATE_NATIVE_FENCE` must run while the signal is still unset. On this build,
`viv_fence_create` on a signal that is already `done` signals and frees the new fence and returns
`NULL`. `gckOS_CreateNativeFence` then fails with `fenceFD = -1` (`G/os/gc_hal_kernel_sync.c:358-366`,
`G/os/gc_hal_kernel_os.c:6681-6682`, `read from source`). **One fence per signal:** a second fence on
the same signal detaches the first, which then never signals (`gc_hal_kernel_sync.c:338-356`). So the
source uses one fresh signal per point (`inferred`).

### 4.3 Struct layouts (`read from source (at-6.12.105)`; offsets from the X2 survey's host compile, `inferred` for the board build)

```c
typedef struct _DRIVER_ARGS {          /* G/os/gc_hal_kernel_os.h:124-129, 32 B */
    gctUINT64 InputBuffer;             /* user pointer to the gcsHAL_INTERFACE */
    gctUINT64 InputBufferSize;
    gctUINT64 OutputBuffer;            /* the same buffer */
    gctUINT64 OutputBufferSize;
} DRIVER_ARGS;

/* gcsHAL_INTERFACE header, G/sh/gc_hal_driver_shared.h:1139-1271 (union at offset 40) */
/*  0 command   4 hardwareType   8 devIndex   12 coreIndex   16 status (i32, out)
 * 20 engine   24 ignoreTLS     28 commitMutex   32 devCtxt (u64)   40 union u */

typedef struct _gcsHAL_VERSION {        /* :118-126, 16 B */
    gctINT32 major, minor, patch; gctUINT32 build;
} gcsHAL_VERSION;
typedef struct _gcsHAL_USER_SIGNAL {    /* :713-731, 24 B */
    gceUSER_SIGNAL_COMMAND_CODES command;  /* 0 */
    gctINT32 id;                           /* 4  in/out */
    gctBOOL  manualReset;                  /* 8 */
    gctUINT32 wait;                        /* 12 ms, WAIT only */
    gctBOOL  state;                        /* 16 SIGNAL: 1 set */
    gceSIGNAL_STATUS status;               /* 20 */
} gcsHAL_USER_SIGNAL;
typedef struct _gcsHAL_CREATE_NATIVE_FENCE {  /* :1001-1008, 16 B */
    gctUINT64 signal;                      /* 0 the signal id */
    gctINT32  fenceFD;                     /* 8 out */
} gcsHAL_CREATE_NATIVE_FENCE;
```

**Size rule of this build.** `drv_ioctl` refuses a size *larger* than `sizeof(gcsHAL_INTERFACE)` and
accepts any smaller one (`G/os/gc_hal_kernel_driver.c:715-721`; `copy_to_user` of
`OutputBufferSize` bytes at `:767`). The source can therefore pass a fixed 64-byte buffer (header 40
plus the largest member used, 24) and does not depend on the option-dependent full size (384 in the
survey's host compile) (`inferred`). Header values: `hardwareType = gcvHARDWARE_3D` (2,
`G/sh/gc_hal_enum_shared.h:1478`), `devIndex = 0`, `coreIndex = 0`, `engine = 0`. That the 3D kernel
answers `USER_SIGNAL` with these values is `inferred`. The open-time self-test (§8) checks it.

### 4.4 Hold and release

- **Hold.** A user signal with a fence stays unset until someone sets it. No timer is armed on a
  native fence. `gpuTimeout` only watches pending GPU interrupts, and with `recovery=0` a hang is
  dumped, not recovered (X2 survey §3.5, `read from source`). `hold_limit_ms()` = `None`.
- **Release.** `USER_SIGNAL/SIGNAL` with `state = 1` reaches `gckOS_Signal`. Under the signal lock it
  sets `done`, wakes waiters and takes `signal->fence`. Outside the lock it calls `dma_fence_signal`
  and `dma_fence_put`, synchronously in the ioctl (`G/os/gc_hal_kernel_os.c:5480-5570`,
  `read from source`). There is no work-queue hop (`inferred`).
- **Destroy after release.** `DESTROY` removes the id from the process DB and drops a reference. The
  signal object lives on while the fence holds its own reference (`gckOS_MapSignal` in
  `viv_fence_create`) (`read from source`).

### 4.5 Limits

- **No error.** There is no `dma_fence_set_error` anywhere in `G/` (X2 survey §3.5, grep). A recovery
  or cancel status stays on the signal (`read from source`). `fail()` = `Ok(None)`, so F3a stays
  BLOCKED.
- **Root.** `/dev/galcore` is 0600 root (`observed 2026-12-21`), so the harness must run as root on
  the X2 or report `galcore-permission-denied`.
- **ABI is version-bound.** The header layout and the union offset differ from the ST build (§5.3),
  so the source must check the `VERSION` reply against a known table before trusting offsets
  (`inferred`).
- **IDs.** Signal ids come from a per-`gckOS` integer-id database (`gckOS_CreateSignal`,
  `G/os/gc_hal_kernel_os.c:5338-5383`). No count limit was read (`not measured`).
- **Not a producer.** The `sync_file` wraps a `viv_fence` (`viv_gpu_sync`) whose CPU-side signal the
  harness sets. Whether LCDIF under `imx-drm` waits on it is `not measured`.

### 4.6 The orphan hazard, and recovery

When a process closes its last `/dev/galcore` fd, the process DB destroys each of its user signals.
That only drops a reference: `gckOS_DestroySignal` frees the object and its id only when the count
reaches zero (`G/os/gc_hal_kernel_os.c:5404-5455`, ref drop at `:5429-5434`; process DB
`G/k/gc_hal_kernel_db.c:1283-1295`, `read from source`). The exported fence holds a reference, and
nothing signals it. So **a harness killed between create and release leaves a fence that never
signals.**

The STM32 survey (§3.5) inferred from the repo's v6.18 DRM-core reading
([`drm-core-atomic-helper.md`](drm-core-atomic-helper.md) §1) that a nonblocking commit worker waits
on plane in-fences with an untimed `dma_fence_wait`. On that reading, the CRTC's commit path stays
stuck until reboot (`inferred` for 6.12; `not measured`). `FenceGuard` covers SIGTERM/SIGINT, errors
and drops (§2), but not SIGKILL, an abort or an OOM kill.

**A recovery without reboot is possible in source, but untested.**

- `USER_SIGNAL/SIGNAL` looks the id up in the driver's global signal DB with no owner check
  (`G/k/gc_hal_kernel.c:3210-3215` → `gckOS_SignalUserSignal`, `G/os/gc_hal_kernel_os.c:5950-5952`
  → `gckOS_Signal`'s `_QueryIntegerId` on `Os->signalDB`, `read from source`).
- The id stays in that DB as long as the fence holds its reference (`:5429-5434`).
- So a second process that opens `/dev/galcore` could set an orphaned signal by its id and release
  the fence (`inferred`; `not measured`).

The source should therefore print every `(point, signal id)` it creates. A small recovery entry point
would then release ids from the last run's log (§8, step 5). The board runbook must still treat a
killed harness on a galcore board as "release by id, else reboot".

### 4.7 Raw ioctls from Rust, and risks to a board session

- **Unsafe.** `DRIVER_ARGS` carries user pointers as `u64`. The pointer-to-integer cast itself is
  safe Rust. The `ioctl` call and the `OwnedFd::from_raw_fd` adoption of `fenceFD` are `unsafe` and
  belong in a new `crates/composition-fd/src/galcore.rs`. The request is a plain `30000` passed as the
  `ioctl` request argument. The header and members become `#[repr(C)]` mirrors, with offset tests
  against the tables here. No FFI crate is needed, and the harness stays `#![forbid(unsafe_code)]`
  (`inferred`).
- **GPU hang or watchdog.** None is expected: user signals and native fences need no GPU work and no
  command queue (`read from source`, §4.2 handlers). Opening the device attaches the process to every
  core but does not power the GPU on (X2 survey §3.1/§5, `inferred`). Closing the last client
  broadcasts `gcvBROADCAST_LAST_PROCESS`, which powers off (`G/os/gc_hal_kernel_os.c:4427-4432`).
  The X2 had no other client, so that leaves the GPU state as found (`inferred`).
- **Never read galcore's `dump_trigger`** (X2 survey §2.5): its read handler powers the GPU and dumps
  state. A preflight must not include it.
- **The orphan hazard** (§4.6) is the main risk.

### 4.8 Verdict

**Feasible with limits** (`inferred`): it needs root, there is no error path, and it is not crash-safe
(the recovery by id is untested). It is the only fence source this kernel offers at all. Source name:
**`galcore`**, ABI entry `nxp-6.4.11` (§8). Auto selection never picks it.

## 5. ST gcnano galcore 6.4.21 (STM32MP257F-DK): `--fence-source galcore`, ABI `st-6.4.21`

### 5.1 Board facts it rests on (`observed 2026-12-21`, STM32 survey §2)

- galcore 6.4.21 build 1058597 is an out-of-tree module on ST OpenSTLinux with kernel 6.6.129.
- `/dev/galcore` is `crw-rw-rw- root:video` (world read-write). There is no GPU DRM node.
- weston is a live galcore client and uses galcore user signals (`database` lists `Signal` records).
- `CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`, and no `vgem`.
- The module contains `gckOS_CreateNativeFence` and `viv_fence_create`.
- `recovery=1`.
- The galcore `hardwareType` of the core is `not measured`.

### 5.2 Ioctl sequence

The sequence is the same as §4.2: one fd on `/dev/galcore`, one ioctl `30000`
(`S/gc_hal_driver_shared.h:90`), and the same command codes. The STM32 survey re-derived these
values from this tree (`S/gc_hal_enum_shared.h:1952-2141`, subcommands `:1593-1600`). Handler lines
in this tree, all `read from source (gcnano @ dc7084b)`:

| Step | Command | Source |
|---|---|---|
| 1 | `gcvHAL_VERSION` (1), expected `6, 4, 21, 1058597` | `K/gc_hal_kernel.c:3536` (device level `:5754`); `K/inc/gc_hal_version.h:58-64` |
| 2 | `USER_SIGNAL` (20) `CREATE`, `manualReset = 1` → `id` | `K/gc_hal_kernel.c:3238-3250`; `O/gc_hal_kernel_os.c:5991-6003` |
| 3 | `CREATE_NATIVE_FENCE` (37), `signal = id` → `fenceFD` | `K/gc_hal_kernel.c:3712-3719`; `O/gc_hal_kernel_os.c:6652-6700` (`sync_file_create` at `:6675`) |
| 4 | `USER_SIGNAL` `SIGNAL`, `state = 1` | `K/gc_hal_kernel.c:3260-3265`; `O/gc_hal_kernel_os.c:6100-6104` → `gckOS_Signal` `:5634-5720` |
| 5 | `USER_SIGNAL` `DESTROY` | `K/gc_hal_kernel.c:3238-3265` |
| 6 | `close(fd)` | process DB teardown `K/gc_hal_kernel_db.c:1296-1309` |

The result is in `iface.status`. Only `gcvSTATUS_INTERRUPTED` becomes an errno
(`O/gc_hal_kernel_driver.c:713-717`; `Interface->status` at `K/gc_hal_kernel.c:3942`).

**Already-set signal.** This build's `viv_fence_create` signals a fence made on an already-`done`
signal at once instead of failing (`O/gc_hal_kernel_sync.c:352-361`, STM32 survey §3.3). That
differs from the X2's NULL return (§4.2) (`read from source`, both trees). The order rule (fence
before signal) avoids both cases. The self-test also checks that a new fence is pending.

### 5.3 Struct layouts: the ABI difference

`gcsHAL_INTERFACE` (`S/gc_hal_driver_shared.h:1133-1271`) has **no `devIndex` and no `devCtxt`**.
The header is `command@0, hardwareType@4, coreIndex@8, status@12, engine@16, ignoreTLS@20,
commitMutex@24`, and the union is at **offset 32**. `sizeof` = **376** in the STM32 survey's host
compile with the Kbuild defines (`read from source` for the fields, `inferred` for the offsets on
aarch64).

The members are the same size as on the X2:

- `gcsHAL_VERSION` (`:119-127`, 16 B);
- `gcsHAL_USER_SIGNAL` (`:704-722`, 24 B, same offsets);
- `gcsHAL_CREATE_NATIVE_FENCE` (`:985-992`, 16 B, `fenceFD` at 8).

`DRIVER_ARGS` is the same 4 × u64 (`O/gc_hal_kernel_os.h:133-138`).

**Size rule of this build:** `drv_ioctl` refuses the call unless **both sizes equal
`sizeof(gcsHAL_INTERFACE)` exactly** (`O/gc_hal_kernel_driver.c:647-656`, under
`!gcdIGNORE_DRIVER_VERSIONS_MISMATCH`, which defaults to 0 at `K/inc/gc_hal_options.h:1400-1402`;
`read from source`). The source must pass a 376-byte buffer. A wrong guess is refused before dispatch,
so nothing runs (`inferred`).

**Telling the two ABIs apart, and why it is safe** (`inferred`):

1. Send `VERSION` in the NXP form first: 64 bytes, union at 40.
2. The ST build refuses it on size before dispatch (`:647-656`), so nothing runs there.
3. Only then send the ST form: 376 bytes, union at 32.
4. Each reply must match its table entry exactly (major, minor, patch, build). Any other reply is
   `galcore-abi-unknown` and nothing else is sent.

The NXP build never receives the ST form, because its first probe succeeds there. The probe
order matters because an ST-form buffer of 376 bytes would be *accepted* by the NXP build
(376 ≤ 384) and read with the wrong header offsets.

**`hardwareType`.** Not measured on this board. Dispatch picks `Device->map[type].kernels[coreIndex]`
(`K/gc_hal_kernel.c:5743-5784`). The source tries `gcvHARDWARE_3D` (2) and then `gcvHARDWARE_3D2D` (1)
with a `USER_SIGNAL CREATE`/`DESTROY` pair at open, and records the one that worked in the info line
(`inferred`; `gceHARDWARE_TYPE` at `S/gc_hal_enum_shared.h:1582-1590`).

### 5.4 Hold and release

These are the same as §4.4, with the lines in this tree:

- **No timer** on a native fence (STM32 survey §3.5). `gcdGPU_TIMEOUT` (20000 ms, non-FPGA,
  `K/inc/gc_hal_options.h:492-505`) is for GPU work only. `hold_limit_ms()` = `None`.
- **Release** is synchronous: `gckOS_Signal` calls `dma_fence_signal` (`O/gc_hal_kernel_os.c:5634-5720`).

### 5.5 Limits

- **No error.** There is no `dma_fence_set_error` in `hal/os/linux`. GPU recovery (`recovery=1`)
  signals GPU-path fences plainly (`K/gc_hal_kernel.c:4161-4256`). `fail()` = `Ok(None)`, so F3a
  stays BLOCKED.
- **Orphaning.** This is the hazard of §4.6, with the lines `K/gc_hal_kernel_db.c:1296-1309` and
  `O/gc_hal_kernel_os.c:5558-5610`. The same recovery by id applies: `CREATE_NATIVE_FENCE`'s lookup
  is in the driver-global table (`O/gc_hal_kernel_os.c:6665-6668`), and `SIGNAL` uses the same
  `gckOS_Signal` (`inferred`, `not measured`).
- **Shared device.** weston is a galcore client and uses user signals. The source's signals are its
  own ids in the global table. The source must never touch an id it did not create (`inferred`). User
  signals need no GPU power (STM32 survey §3.5).
- **No root needed.** The node is 0666 (`observed 2026-12-21`).
- **Never read** galcore debugfs `dump_trigger`, `mmu` or `load` (STM32 survey §2.5).

### 5.6 Raw ioctls from Rust, and risks

The module and the unsafe surface are the same as §4.7, in the same `composition_fd::galcore`, with
a second ABI table entry. The risks to the session are the orphan hazard (a stuck `stm32-display`
CRTC needs the recovery or a reboot) and sharing the device with weston. Note that a display-guard
run stops weston, so during a run the harness may be the only client (`inferred`). No GPU hang is
expected: no GPU work is involved (`read from source`).

### 5.7 Verdict

**Feasible with limits** (`inferred`): the ABI requires an exact size, there is no error path, it is
not crash-safe, and the device is shared with weston. It is the only fence source on this kernel.
Source name: the same **`galcore`**, ABI entry `st-6.4.21`. Auto selection never picks it.

## 6. GPU-job-backed variants: not proposed

| Driver | Route to a GPU job fence | Why not (for this harness) |
|---|---|---|
| pvrsrvkm | A kick bridge (`RGXKickTA3D2`, `RGXKickCDM`, `RGXKickTimestampQuery`, transfer) returns `hUpdateFence` (AM62P survey §3.3, `read from source`) | It needs `SRVCORE_CONNECT` with the blob's build-option word, a device-memory context, a compute or render context built from firmware-format blobs, and a firmware CCB command. A held check fence is force-released by the stalled-CCB watchdog at roughly 10–20 s with a *plain* signal (survey §3.4, `inferred`). `RGXKickSync2` is not built in `release`. **Not feasible** without the closed `libsrv_um`. |
| galcore (both) | `gcvHAL_EVENT_COMMIT` with a `gcvHAL_SIGNAL` record before `CREATE_NATIVE_FENCE` (X2 survey §3.6, STM32 survey §3.4) | It writes an EVENT into the GPU ring: a GPU job under the read-only rules of the surveys, and a real one for a board run. It fires as soon as the front end catches up, so it **cannot be held** without user command buffers through `gcvHAL_COMMIT`, which only libGAL knows how to build. It is not GPU *render* completion either. A later "producer evidence" item could consider it for F2 only. **Not proposed here.** |
| all | EGL `eglDupNativeFenceFDANDROID` / `vkGetFenceFdKHR` from the vendor blobs | That is a C client linked against closed blobs, which means a new FFI surface in a container. Out of scope for drm-harness. |

## 7. Comparison with `kbase-kcpu`

| | `kbase-kcpu` (OK3572-C) | `pvr-sw` (AM62P) | `galcore` (X2, STM32) |
|---|---|---|---|
| What the fence is | KCPU `FENCE_SIGNAL` `dma_fence` ("mali"), not a GPU job | pvr software counting fence, not a GPU job | `viv_fence` over a user signal (`viv_gpu_sync`), not a GPU job |
| Gate | a `sw_sync` fence the harness controls (`kbase-kcpu-fence-design.md` §3.2) | none: the vendor timeline *is* the gate | none: the user signal *is* the gate |
| Release path | gate inc → work queue → `FENCE_SIGNAL` → signal (one kernel hop) | INC → synchronous signal | `USER_SIGNAL/SIGNAL` → synchronous signal |
| Hold limit | 9000 ms (10 s force-signal less 1000 ms margin; `fence_source.rs:1430-1475`) | none | none |
| Ends by itself | yes, with `-ETIMEDOUT` | no | no |
| F3a | BLOCKED | BLOCKED | BLOCKED |
| On process death | context teardown signals plainly | timeline close signals plainly | **orphaned** (§4.6) |
| Root | as the node allows | no (0666) | X2 yes (0600), STM32 no (0666) |
| Unsafe surface | `composition_fd::kbase` | new `composition_fd::pvr` (4 ioctls) | new `composition_fd::galcore` (1 ioctl, 2 ABIs) |
| Self-test at open | yes (`kbase-self-test-failed-*`) | yes (proposed) | yes (proposed) |

All rows are `read from source (repo)` for kbase and `inferred` from §3–§5 for the others. For F1/F2
the new sources are closer to `sw_sync` than `kbase-kcpu` is: no gate, no kernel hop and no forced
end. They are weaker than kbase-kcpu only in the galcore crash case.

## 8. Implementation proposal (for the next plan)

Ordering rule from the plan: this comes after #477's `kbase-impl`, because it touches the same harness
files. On the tip this note was written against, `kbase-impl` has already landed
(`c57a45d6 drm-harness: --fence-source kbase-kcpu, a KCPU fence behind a gate`, an ancestor of
`4e292ebf`, `read from source (repo)`). The next plan can start once #477 has no more open changes to
`fence_source.rs`, `fences.rs` or `main.rs`.

1. **`pvr-sw`, host side (first: smallest; not crash-safe when the holder also holds the commit, observed 2026-12-24 on the AM62P, see §3.7 and [kill-recovery-verdin-am62p-2026-12-24.md](kill-recovery-verdin-am62p-2026-12-24.md)).**
   - Add `crates/composition-fd/src/pvr.rs` with:
     - the §3.3 mirrors and the §3.2 request numbers, with tests for sizes 4/48/8 and the four
       request codes;
     - `find_render_node(sys_class_drm)`, which matches `device/driver` = `pvrsrvkm`;
     - `SwTimeline::open(path)`, which opens the node and runs `SRVKM_INIT{2}` and then
       `FORCE_SW_ONLY`;
     - `create() -> (u64 point, OwnedFd)` and `inc() -> u64`;
     - `SetupStep { Open, SyncInit, ForceSwOnly, Create, Inc }`.
   - Add a `PvrSwDevice` trait and `PvrSwSource<D>` in `fence_source.rs`:
     - `create` checks that the returned index equals `point`;
     - `signal_to` runs INC while `current < point`;
     - `signal_all` runs INC to the last created point, and teardown closes the fd (force-complete);
     - `hold_limit_ms` = `None`, `fail` = default.
   - Add `Requested::PvrSw` (`"pvr-sw"`), `Choice::PvrSw` and `choose_pvr_sw`. The reasons are:
     - `pvr-sw-not-present`, `pvr-sw-lookup-failed-<kind>`, `pvr-sw-permission-denied`,
       `pvr-sw-open-failed-<kind>`;
     - `pvr-sw-no-native-sync` (`ENOTTY`/`EINVAL` at `SRVKM_INIT` or `FORCE_SW_ONLY`);
     - `pvr-sw-setup-failed-<step>` and `pvr-sw-self-test-failed-<hold|release|status>`.
   - Add the info line `PVR-SW-SOURCE first_point=<n> release_ms=<self-test>`.
   - Self-test at open on a **separate** timeline fd: create, check it is pending, INC, check status 1,
     close.
   - Extend the `main.rs` usage text and parse tests, and add `fences.rs` fakes and tests in the style
     of §7.3 of the kbase note.
2. **`galcore`, host side.**
   - Add `crates/composition-fd/src/galcore.rs` with:
     - `enum Abi { Nxp6_4_11, St6_4_21 }`, each giving header size, union offset, `status` offset,
       buffer size (64 / 376) and the expected `VERSION` quadruple;
     - the probe order of §5.3;
     - `Galcore::open(path)` → VERSION → ABI, then the `hardwareType` probe;
     - `user_signal_create() -> i32`, `native_fence(id) -> OwnedFd`, `user_signal_set(id)` and
       `user_signal_destroy(id)`;
     - offset and size tests per ABI against the tables in §4.3/§5.3.
   - Add a `GalcoreDevice` trait and `GalcoreSource<D>`:
     - one signal per point;
     - `signal_to` sets and then destroys every pending id `<= point` in order;
     - teardown sets every pending id before closing;
     - `hold_limit_ms` = `None`, `fail` = default.
   - Reasons: `galcore-not-present`, `galcore-permission-denied`, `galcore-open-failed-<kind>`,
     `galcore-abi-unknown`, `galcore-no-native-fence` (a non-OK status from `CREATE_NATIVE_FENCE`),
     `galcore-setup-failed-<step>`, `galcore-self-test-failed-<hold|release|status>`.
   - Info line: `GALCORE-SOURCE abi=<nxp-6.4.11|st-6.4.21> version=<maj.min.patch> build=<n>
     hw_type=<n> release_ms=<self-test>`.
   - Print one `galcore_fence point=<p> signal_id=<id>` record per create, for §4.6 recovery.
3. **Host-test the crash path as far as a host can.** A fake whose fences are not released on drop
   shows that `FenceGuard` releases them on every non-kill path. It cannot show kernel behaviour.
4. **Board preflights, read-write but no display** (separate items, one board each). Each:
   - opens the node;
   - prints `FENCE-SOURCE <name> reason=…` and the info line;
   - runs the self-test;
   - records the `release_ms` with its date.

   The AM62P item stays on Torizon and ends with `scripts/am62p-torizon-check.sh` and a dated
   `TORIZON UP`. The X2 item runs as root. The STM32 item runs with weston up for this step.
5. **Orphan recovery for galcore (before any display run).** Add a small, root-or-user entry point,
   for example `drm-harness galcore-release --signal-id <id>...`, that opens `/dev/galcore` and sets
   the given ids. Test it in the preflight: create, `kill -9` the holder, release by id from a second
   process, and check that the `sync_file` status reaches 1. If that fails, the galcore runbook says
   "reboot after a killed run" and the board items must plan for it.
6. **F1–F4 board runs** with display-guard, one board per item: `pvr-sw` on the AM62P with `tidss`,
   `galcore` on the X2 with `imx-drm`, and `galcore` on the STM32MP257F-DK with `stm32-display`.
   Expected results: F3a BLOCKED, F3b unchanged, and F1/F2/F4 recorded as software-timeline results
   next to the 2026-12-12/13 BLOCKED pages. GPU-job variants (§6) stay out.

## 9. Open questions and risks (for the implementing items)

- Whether `tidss`, LCDIF (`imx-drm`) and LTDC (`stm32-display`) honour an `IN_FENCE_FD` from these
  sources is `not measured`. A FAIL there is a display-driver result unless the self-test also
  failed.
- `pvr-sw`: whether `SRVKM_INIT{2}` works for the lease user while the demo container holds the GPU,
  and whether the board module's build differs from the pin, are `not measured` (AM62P survey §5).
- `galcore`: these are all `inferred` from host compiles and `not measured` on either board:
  - the board-build `sizeof(gcsHAL_INTERFACE)` and the header offsets;
  - the `hardwareType` that answers on the STM32;
  - that the NXP-form probe is refused by the ST build without side effects.
- `galcore` recovery by id (§4.6) is the decisive open point for crash safety. It is `not measured` in this design; see the kill-recovery pages [X2](kill-recovery-armadillo-x2-2026-12-24.md) and [STM32](kill-recovery-stm32mp257f-dk-2026-12-24.md) for what was run later.
- None of the three touches GPU power or firmware in source. The GPU power state during a hold is
  `not measured` and not claimed.

## 10. Lines to add elsewhere (text only; this note does not edit those files)

For `docs/fences/README.md`:

```
- [vendor-gpu-fence-sources-design.md](vendor-gpu-fence-sources-design.md) — host-only design (plan #478): `--fence-source pvr-sw` (AM62P pvrsrvkm software timeline) and `--fence-source galcore` (Armadillo-X2 NXP 6.4.11 and STM32MP257F-DK ST 6.4.21 user-signal native fences) behind `FenceSource`; all feasible with limits, none a GPU job fence, F3a BLOCKED for all; galcore is not crash-safe (orphaned fences, recovery by signal id untested); GPU-job variants not proposed. No board run.
```

For `docs/fences/status.md`:

```
| Verdin AM62P, Armadillo-X2, STM32MP257F-DK | vendor GPU fence source design | design only: `pvr-sw` feasible with limits (no hold limit, no error path; crash safety designed from source but refuted on the AM62P for a holder that also holds the commit, observed 2026-12-24, [page](kill-recovery-verdin-am62p-2026-12-24.md)); `galcore` feasible with limits on both galcore boards (two ABIs, X2 needs root, no error path, orphaned fence on a killed holder); F1/F2/F4 would run as software-timeline results, F3a stays BLOCKED; not implemented, F1–F4 still not measured | vendor-gpu-fence-sources-design.md (2026-12-21; surveys observed 2026-12-21) |
```
