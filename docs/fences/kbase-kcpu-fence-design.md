# Design: `--fence-source kbase-kcpu` (OK3572-C, Arm kbase KCPU `FENCE_SIGNAL`)

Plan #477, item `kbase-design`, 2026-12-21. **Host-only design note.** No board was touched,
no code was written, nothing here was run. It makes no milestone claim and never counts
toward M1, M2 or M3.

## 0. Plain statement of what this fence is

The fence this source hands out is **a kernel `dma_fence` created by the kbase KCPU queue
(`kbase_fence_ops`, driver name "mali"), wrapped in a `sync_file`. It is not a GPU job
fence.** No GPU work, no command stream and no firmware takes part in it. The GPU never
signals it: the kernel's KCPU queue code does, when the command before it in the queue
(a `FENCE_WAIT` on a fence the harness controls) has finished. Read from source (rk-6.12):
the CS queue ioctls export no fence and the KCPU `FENCE_SIGNAL` is the only `sync_file_create`
site in the Valhall tree (`docs/fences/gpu-driver-ok3572-c-2026-12-19.md` §3.2, §3.5).

What a PASS therefore shows: the display driver's in-fence / implicit-fence handling copes with a
foreign driver's `sync_file` that stays pending for a chosen time. What it does **not** show:
that any GPU render result reaches the display, or anything about Mali job completion. This is the
same weakness the source page's §4 verdict names ("strictly weaker than the panthor producer
route"), here in full.

## 1. Statement tags

- `read from source (rk-6.12 @ 470f9dcc)` — read in the tree pinned by the source page (§1.1 there:
  rockchip-linux/kernel, branch `develop-6.12`, commit `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2`).
  I re-fetched that tree on 2026-12-21 (sparse, `drivers/gpu/arm/valhall` and
  `include/uapi/gpu/arm/valhall`) to check the layouts below. `U/` = `include/uapi/gpu/arm/valhall/`,
  `V/` = `drivers/gpu/arm/valhall/`. The board runs 6.12.58 and Forlinx may patch the DDK (source page §1.1); the
  pin is the closest readable tree.
- `read from source (repo)` — read in this repository at the tip this note was written against.
- `observed 2026-12-19` — the survey page's read-only board observations, quoted, not repeated.
- `inferred` — conclusion from tagged statements.
- `not measured` — no value exists; a board run must supply it.

## 2. The ioctl sequence

All on one fd: `open("/dev/mali0", O_RDWR | O_CLOEXEC)`. The ioctl type byte is `0x80`
(`U/mali_kbase_ioctl.h:33`, `KBASE_IOCTL_TYPE`), so a number `n` with argument size `S` is
`_IOC(dir, 0x80, n, S)` of the generic Linux layout. `read from source (rk-6.12)`.

| Step | Ioctl | Nr | Dir | Argument | Source |
|---|---|---|---|---|---|
| 1 | `KBASE_IOCTL_VERSION_CHECK` | 52 | `_IOWR` | `struct kbase_ioctl_version_check` (4 bytes) | `U/csf/mali_kbase_csf_ioctl.h:152-155, 628` |
| 2 | `KBASE_IOCTL_SET_FLAGS` | 1 | `_IOW` | `struct kbase_ioctl_set_flags` (4 bytes) | `U/mali_kbase_ioctl.h:41-45` |
| 3 | `KBASE_IOCTL_KCPU_QUEUE_CREATE` | 45 | `_IOR` | `struct kbase_ioctl_kcpu_queue_new` (8) | `U/csf/mali_kbase_csf_ioctl.h:451-456` |
| 4 | `KBASE_IOCTL_KCPU_QUEUE_ENQUEUE` | 47 | `_IOW` | `struct kbase_ioctl_kcpu_queue_enqueue` (16) | `U/csf/mali_kbase_csf_ioctl.h:480-488` |
| 5 | `KBASE_IOCTL_KCPU_QUEUE_DELETE` | 46 | `_IOW` | `struct kbase_ioctl_kcpu_queue_delete` (8) | `U/csf/mali_kbase_csf_ioctl.h:464-470` |

Nr 0 (`KBASE_IOCTL_VERSION_CHECK_RESERVED`, `U/csf/mali_kbase_csf_ioctl.h:157-158`) is answered
`-EPERM` by the kernel (`kbase_api_handshake_dummy`, `V/mali_kbase_core_linux.c:392-399`, wired at
`:1656`); the real handshake is nr 52 (`:1650`). A wrapper must use 52. `read from source (rk-6.12)`.

### 2.1 Struct layouts (all `read from source (rk-6.12)`)

```c
struct kbase_ioctl_version_check { __u16 major; __u16 minor; };        // 4 B  (csf_ioctl.h:152)
struct kbase_ioctl_set_flags     { __u32 create_flags; };              // 4 B  (ioctl.h:41)
struct kbase_ioctl_kcpu_queue_new    { __u8 id; __u8 padding[7]; };    // 8 B, id out (csf_ioctl.h:451)
struct kbase_ioctl_kcpu_queue_delete { __u8 id; __u8 padding[7]; };    // 8 B (csf_ioctl.h:464)
struct kbase_ioctl_kcpu_queue_enqueue {                                // 16 B (csf_ioctl.h:480)
    __u64 addr;          // user pointer to an array of struct base_kcpu_command
    __u32 nr_commands;   // must be 1
    __u8  id;
    __u8  padding[3];    // must be zero
};
struct base_fence { struct { int fd; int stream_fd; } basep; };        // 8 B (mali_base_kernel.h:160-165)
struct base_kcpu_command_fence_info { __u64 fence; };                  // user pointer to a base_fence
                                                                       // (mali_base_csf_kernel.h:168)
struct base_kcpu_command {                                             // 8 + 16 = 24 B
    __u8  type;                    // FENCE_SIGNAL = 0, FENCE_WAIT = 1 (enum, mali_base_csf_kernel.h:122-136)
    __u8  padding[7];
    union { struct base_kcpu_command_fence_info fence; /* ... */ __u64 padding[2]; } info;
};                                                                     // (mali_base_csf_kernel.h:357-372)
```

- The version is `BASE_UK_VERSION_MAJOR 1`, `MINOR 38` (`U/csf/mali_kbase_csf_ioctl.h:142-143`). The
  kernel takes `min(minor)` when the major matches and returns its own pair when it does not
  (`V/mali_kbase_core_linux.c:357-373`). The wrapper sends 1.38 and treats a returned major other
  than 1 as `kbase-setup-failed-handshake`. A returned minor lower than 38 is accepted (the KCPU ioctls
  predate it; inferred, not read per minor).
- `create_flags = 0` is the plan. The kernel rejects bits outside `BASEP_CONTEXT_CREATE_KERNEL_FLAGS`
  (`V/mali_kbase_core_linux.c:765-772`); 0 passes that mask test. On a system-monitor-capable API version the
  kernel context is created in `SET_FLAGS` (`:779`), otherwise in the handshake (`:387`); either way a
  context exists after step 2. The source page says opening `/dev/mali0` itself makes a `kbase_context`
  (`gpu-driver-ok3572-c-2026-12-19.md` §3.1, `V/mali_kbase_core_linux.c:675`). Whether the KCPU ioctls work
  before step 2 was not read and is not relied on. `inferred`.
- `FENCE_SIGNAL`'s `base_fence` is **in/out**: the kernel copies it in (`V/csf/mali_kbase_csf_kcpu.c:1899`),
  fills `basep.fd` with the new fd (`:1867`) and copies it back (`:1906` in
  `kbase_kcpu_fence_signal_prepare`, `:1888-1928`). The caller reads the fd from the same struct after the
  ioctl returns. `stream_fd` is not used by this path (inferred: it is never read in the cited functions).
- `FENCE_WAIT`'s `base_fence` is **in only**: `fd` is resolved with `sync_file_get_fence`; a non-sync_file
  fd is `-ENOENT` (`V/csf/mali_kbase_csf_kcpu.c:1579-1599`).
- **One command per enqueue**: `nr_commands != 1` is `-EINVAL` (`V/csf/mali_kbase_csf_kcpu.c:2579`).
- The exported fd is created `O_CLOEXEC` (`get_unused_fd_flags(O_CLOEXEC)`, `:1859`) and installed
  last, after the `copy_to_user` succeeded (`:1906-1915`).
- A queue id is a `u8`; the context has up to `KBASEP_MAX_KCPU_QUEUES` queues, at most 256
  (`V/csf/mali_kbase_csf_kcpu.c:2812`, `BUILD_BUG_ON(KBASEP_MAX_KCPU_QUEUES > 256)`).
  The queue itself holds 256 commands (`:2570`, `V/csf/mali_kbase_csf_kcpu.h:33`).

## 3. What holds the fence

### 3.1 The command pair

For one point `p`: **one KCPU queue per point**, with two enqueues in order:

1. `FENCE_WAIT` on the **gate fence** `g(p)` — `base_fence { fd = gate_fd, stream_fd = -1 }`.
2. `FENCE_SIGNAL` — `base_fence { fd = -1, stream_fd = -1 }` in, the fd out.

The `FENCE_SIGNAL` fd is returned at enqueue time, even though the queue is blocked on the wait before
it, because the fence and the fd are created in the enqueue ioctl, not when the command runs
(`V/csf/mali_kbase_csf_kcpu.c:1888-1928`). The queue does not advance past an unresolved `FENCE_WAIT`
(`:2192-2199`), so the exported fence stays pending until the gate fence signals; the wait's
callback then reprocesses the queue (`:1384-1400`). All `read from source (rk-6.12)` (the same lines the
source page cites at §3.2-§3.3). After the gate fd is passed to `FENCE_WAIT` the kernel holds its own
reference (`sync_file_get_fence`, `:1590`), so the harness may close its gate fd; it keeps the gate's
timeline open instead (§3.2).

Why one queue per point and not one queue for all: the force-signal timer is per queue and re-arms from
`fence_signal_pending_cnt` (`:1740-1742`, `:1795`, `:1917-1918`). In one queue the second fence's
10 s would start at the first one's signal, not at its creation; with a queue per point every fence has
its own 10 s from its own enqueue and `hold_limit_ms()` is the same for every point. A
queue-per-point source also needs no ordering rule between points (a `PanthorSource`/`V3dSource`
needs one: jobs of one queue run in order). `inferred` from the cited timer code; the per-queue timer is
`read from source`.

### 3.2 The gate: a fence the harness controls

Primary: **a `sw_sync` timeline** — the harness already has the code
(`composition_fd::sw_sync::Timeline`: `open`, `create_fence`, `inc`;
`crates/composition-fd/src/sw_sync.rs:100-158`, `read from source (repo)`) and the board has
`CONFIG_SW_SYNC=y` (`observed 2026-12-19`, source page §2.4). debugfs is mounted on the board
(`observed 2026-12-19`, source page §2.5). Whether the `sw_sync` debugfs node opens (permissions, as
the harness's user) was **not measured**; if it does not, the source is blocked with
`kbase-no-gate` (§7).

- `create(p)`: `timeline.create_fence(p, "kbase-gate")` gives `g(p)`; KCPU queue create; enqueue
  `FENCE_WAIT(g(p))`; enqueue `FENCE_SIGNAL`; close `g(p)`'s fd; return the `FENCE_SIGNAL` fd.
- `signal_to(p)`: `timeline.inc(p - current)`: every `g(q)` with `q <= p` signals, each queue's wait
  resolves and its `FENCE_SIGNAL` command runs, signalling the exported fence. The kernel does that
  asynchronously (work queue), so the source must not claim "signalled" at return; F2's latency (§8) includes
  that hop. `inferred`; the hop's size is `not measured`.

Fallback (not in the first implementation): **a second KCPU queue and a CQS event**: queue A =
`CQS_WAIT_OPERATION` then `FENCE_SIGNAL`; queue B = `CQS_SET_OPERATION`, over an 8-byte `BASE_MEM_CSF_EVENT`
object from `KBASE_IOCTL_MEM_ALLOC` (nr 5, `union kbase_ioctl_mem_alloc`, `U/mali_kbase_ioctl.h:92-105`;
flag bit 19, `U/csf/mali_kbase_csf_mem_flags.h:44`) — the design of source page §5. It needs a
memory allocation and the CQS operation structs
(`base_cqs_wait_operation_info`/`base_cqs_set_operation_info` are 24 bytes each: `addr`, `val`,
`operation`, `data_type`, `padding[6]`; `U/csf/mali_base_csf_kernel.h:224-230, 261-267`), the kernel
mapping of the allocation (`kbase_phy_alloc_mapping_get`, used at `V/csf/mali_kbase_csf_kcpu.c:941, 1063`
and whose preconditions were not read to the end) and more unsafe surface. Its one advantage is that it
needs no `sw_sync`; the vgem alternative the plan mentions is not on this board's list (the survey did not
check for it). The enum values and layouts are `read from source (rk-6.12)`; that the allocation works from a
raw ioctl without the GPU userspace is `not measured`.

## 4. Hold limit

`fence_signal_timeout_ms` is 10000 and enabled on the board (`observed 2026-12-19`, source page §2.5;
`read from source (rk-6.12)` default and cap: `V/device/mali_kbase_device.c:372-378`,
`V/csf/mali_kbase_csf_kcpu_fence_debugfs.c:83-137`, cap `MAX_FENCE_SIGNAL_TIMEOUT_MS = 30000`).
The timer is started at the `FENCE_SIGNAL` enqueue, when it is the queue's first pending signal
(`V/csf/mali_kbase_csf_kcpu.c:1917-1918`). On expiry the work queue force-signals **all pending
`FENCE_SIGNAL` commands of that queue**, wherever they are in the queue, with `-ETIMEDOUT` set first
(`kcpu_force_signal_fence`, `:1673-1715`; `dma_fence_set_error_helper(fence, -ETIMEDOUT)` at `:1702` per the source page).

Mapping, following `vgem` (1000 ms margin) and `panthor`:

```rust
/// kbase's `fence_signal_timeout_ms` default (read from source, rk-6.12; 10000 on the board, observed 2026-12-19).
pub const KBASE_KCPU_SIGNAL_TIMEOUT_MS: u64 = 10_000;
pub const KBASE_KCPU_HOLD_MARGIN_MS: u64 = 1000;
pub const KBASE_KCPU_HOLD_LIMIT_MS: u64 = KBASE_KCPU_SIGNAL_TIMEOUT_MS - KBASE_KCPU_HOLD_MARGIN_MS; // 9000
```

- `hold_limit_ms()` returns `Some(KBASE_KCPU_HOLD_LIMIT_MS)`. A `--hold-ms` above 9000 is BLOCKED by
  `hold_over_limit` with a new `hold_end("kbase-kcpu")` arm: margin 1000 and the wording "the kernel
  force-signals a pending KCPU fence with an error (ETIMEDOUT) after" — an error, not a plain signal, so the
  arm's text must say so (as the panthor arm does).
- The limit is the **default**. The harness reads the live value from debugfs (`fence_signal_timeout_ms`,
  `fence_signal_timeout_enable`, read-only, as the survey did) at open and sets the limit to
  `min(value) - margin` (and `None`, no limit, is **not** allowed: with the timer disabled it is
  still a source that the harness caps at 9000 because the board's setting is a setting someone may change).
  The harness **never writes** the debugfs knobs (plan constraint; source page §3.4). Reading them needs
  the debugfs file to be readable as the run's user: `not measured`. If the read fails, the default
  stands and the info line says `signal_timeout_ms=default`.
- Timer start is at `create(p)`, before frame B is planned and committed; the margin covers that,
  as the vgem 1000 ms margin does. The margin is a choice (inferred), not a kernel value.
- A fence found already signalled with an error status when `signal_to` is about to release it was
  force-signalled: report it as `io::ErrorKind::TimedOut` naming the limit of the source (the pattern of
  `VgemSource::signal_up_to`, `read from source (repo)`, `fence_source.rs:410-446`), unless `cleanup`.
- `FENCE_WAIT` has no timeout; the 3000 ms debug timer (`V/csf/mali_kbase_csf_kcpu.c:42, 1445-1501`) only
  prints a warning, and the board has `CONFIG_MALI_VALHALL_FENCE_DEBUG=y` (`observed 2026-12-19`), so a
  run holds a wait for the hold's length and dmesg gets warning lines for it. Expected, not a failure.
  The runs should record the dmesg tail (not measured: its volume).

## 5. `FenceSource` mapping

Per the trait at `tools/drm-harness/src/fence_source.rs:260-287` (`read from source (repo)`):

| Trait method | `KbaseKcpuSource<D: KcpuDevice>` |
|---|---|
| `create(point)` | Points must be increasing (as `V3dSource::create`): `InvalidInput` otherwise. Gate fence, queue create, `FENCE_WAIT`, `FENCE_SIGNAL`; keep `(point, queue_id, dup of the fd)`; return the fd. An error after the queue exists: `inc` the gate to the point (the wait resolves), delete the queue, return the error, so nothing pends to the 10 s timer |
| `signal_to(point)` | `timeline.inc` up to `point`; for each pending `<= point`: forget it (its queue is deleted later, §6). Error `TimedOut` if one was already force-signalled (§4) |
| `signal_all()` | `inc` to `u32::MAX`-equivalent (the timeline value the source created fences at; a point is a `u32`, as `SwSync`); cleanup tolerates force-signalled fences |
| `hold_limit_ms()` | `Some(9000)` (§4) |
| `fail(point)` | **`Ok(None)`** in the first implementation (the trait default). Reason below |
| `info_line()` | `Some("KBASE-SOURCE api=1.<minor> ddk=<GET_DDK_VERSION string or unknown> signal_timeout_ms=<n> gate=sw_sync release_ms=<self-test>")` printed after `FENCE-SOURCE kbase-kcpu reason=opened`, in the style of `V3D-SOURCE` |

**`fail()` — why `Ok(None)`.** The only error an exported KCPU fd can carry is the `-ETIMEDOUT` of the
force-signal path (source page §3.4): an errored `FENCE_WAIT` sets the queue's `has_error` but the later
`FENCE_SIGNAL` still signals its fence unconditionally (`V/csf/mali_kbase_csf_kcpu.c:1769-1817`), and a queue
delete signals plainly (`:2050-2090, 2162-2216`). A fast, harness-chosen error cannot be expressed. So
F3a (`fence-error`) stays BLOCKED `no error source`, as for `sw_sync` and `vgem` (`fences.rs:483`,
`read from source (repo)`).

An optional second stage (**not** part of the first implementation, inferred): `fail(p)` waits for the
force-signal and returns `Some(110)` (`ETIMEDOUT`) at about `10 s - age`. It would make F3a
runnable with a different errno than the 125 the panthor and v3d sources give; whether `fence_judge`
accepts an errno other than 125 for F3a was not checked here, and a 10 s wait per run is a cost the item
`kbase-impl` may decline. Leave it out unless a board result needs it.

`signal_all` after a force-signal: the timer's work has already signalled and cleared
(`:1673-1715`), `inc` and queue delete are then no-ops on the fence; they must not return an error
(cleanup mode).

## 6. Teardown

Order (`Drop` and an explicit `finish`, both safe to run twice):

1. `timeline.inc` to the largest point ever created (every gate fence signals; each wait resolves; each
   `FENCE_SIGNAL` command runs and signals plainly).
2. `KCPU_QUEUE_DELETE` for every queue still allocated, pending or not. Delete drains: pending
   `FENCE_WAIT`s are cancelled and pending `FENCE_SIGNAL`s signalled **without error**
   (`V/csf/mali_kbase_csf_kcpu.c:2050-2090, 2162-2216`, source page §3.4). So even a failed step 1 never leaves
   a fence pending until the 10 s timer: delete signals it.
3. Close the sw_sync timeline fd, then the `/dev/mali0` fd. Closing the device file terminates the
   context's remaining queues too (`kbase_csf_kcpu_queue_context_term`, `:2749-2764`,
   `read from source (rk-6.12)`), so a harness that dies mid-run (SIGKILL) leaves nothing behind that outlives
   the process: the kernel tears the context down (inferred from the cited function; a SIGKILL run is
   `not measured`).
4. Queues of fences already signalled are deleted at the next `signal_to`/`create` to keep ids free
   (256 ids; the scenarios use at most `--repeats` + a few, F2 default 20). If ids run out the source
   returns `ENOSPC` from `create` rather than reusing one.

The harness must not modify `fence_signal_timeout_*`, `scheduler_state`, `reset` or any other debugfs entry, and must
not trigger a GPU reset (the survey's read-only rule; the source performs no GPU work, so none is expected —
`not measured`).

## 7. Where the code goes, and the fakes

### 7.1 `crates/composition-fd/src/kbase.rs` (new; unsafe lives here only)

Follows `crates/composition-fd/src/panthor.rs` and `v3d.rs` (`read from source (repo)`): the module doc
states the design page and the kernel facts with their tags; `#[repr(C)]` mirrors of §2.1 with `size_of`
tests against the sizes in the table above (4, 4, 8, 8, 16, 8, 24); request numbers built with the same
`_IOC` helper as `v3d.rs:224`; a private `unsafe trait KbaseArg` that ties each argument struct to its one
request, as `v3d.rs`'s `DrmArg` does (`:421-474`), over one `unsafe extern "C" fn ioctl` declaration
(`:391-393`); a `SetupStep`/`SetupError { step, error }` pair like the others. Proposed API:

```rust
pub struct Kbase { file: File, api_minor: u16 }
impl Kbase {
    pub fn open(path: &Path) -> Result<Kbase, SetupError>;   // open, VERSION_CHECK 1.38, SET_FLAGS 0
    pub fn ddk_version(&self) -> Option<String>;              // KBASE_IOCTL_GET_DDK_VERSION, id 13 (source page §3.1); optional
    pub fn create_queue(&self) -> io::Result<KcpuQueue>;      // id out
}
pub struct KcpuQueue { id: u8, .. }                           // Drop does not delete: delete is explicit and idempotent
impl KcpuQueue {
    pub fn fence_wait(&self, fd: BorrowedFd<'_>) -> io::Result<()>;
    pub fn fence_signal(&self) -> io::Result<OwnedFd>;        // the exported sync_file, adopted once
}
pub fn find_node(sys_class_misc: &Path, dev: &Path) -> io::Result<Option<PathBuf>>; // "mali0" in the misc class
```

`SetupStep`: `Open`, `Handshake`, `SetFlags`, `QueueCreate`, `Enqueue`. Every `unsafe` block carries a
`// SAFETY:` comment of the kind `sw_sync.rs` has. `tools/drm-harness` stays `#![forbid(unsafe_code)]`.
The returned fd is adopted with `OwnedFd::from_raw_fd` only after a success and a non-negative
`basep.fd` (same pattern as `sw_sync.rs:122-157`). `lib.rs` gets `pub mod kbase;` (the module list at
`lib.rs:104-119`); the crate's description line already lists the sources and gets one more.

### 7.2 `tools/drm-harness/src/fence_source.rs` (safe half)

- `Requested::KbaseKcpu` (`"kbase-kcpu"`; the usage-error string and the `--fence-source` help text in
  `main.rs:247-275` list it), `Choice::KbaseKcpu`, `source_line`: `FENCE-SOURCE kbase-kcpu reason=opened`.
  **Auto never picks it** (as `vgem`, `panthor`, `v3d`).
- `KbaseState { NotPresent, LookupError, OpenError, NoSyncSync / NoGate, NoSyncFile, SetupFailed(KbaseStep), Opened }`,
  `choose_kbase`. Reasons (source page §5 plus this note): `kbase-not-present`,
  `kbase-lookup-failed-<kind>`, `kbase-permission-denied`, `kbase-open-failed-<kind>`,
  `kbase-no-sync-file` (the `-EINVAL` enqueue reply of a kernel without `CONFIG_SYNC_FILE`,
  `V/csf/mali_kbase_csf_kcpu.c:2646-2653`; also the self-test's reason if the first enqueue returns `EINVAL`),
  `kbase-no-gate` (no `sw_sync` timeline), `kbase-setup-failed-<step>`,
  `kbase-self-test-failed-<hold|release|status>`.
- `trait KcpuDevice` (the fake's seam, like `V3dDevice`):

  ```rust
  pub trait KcpuDevice {
      type Queue;
      /// New queue, FENCE_WAIT on `gate`, FENCE_SIGNAL: the exported fence.
      fn hold(&mut self, gate: BorrowedFd<'_>) -> io::Result<(Self::Queue, OwnedFd)>;
      fn delete(&mut self, queue: Self::Queue);                   // drain, idempotent
      fn gate_fence(&mut self, point: u32) -> io::Result<OwnedFd>;
      fn gate_to(&mut self, point: u32) -> io::Result<()>;        // advance the gate
      fn wait_fence(&self, fence: BorrowedFd<'_>, wait: Duration) -> io::Result<(i32, Duration)>; // default: poll + sync_file::file_info
      fn signal_timeout_ms(&self) -> Option<u64>;                 // debugfs read, None if unreadable
  }
  ```

  Gate and queue sit behind one trait on purpose: the real device owns both the `Kbase` and the
  `Timeline`; a fake owns two socketpair stand-ins.
- `open_kbase(find, open)` mirrors `open_panthor`/`open_v3d`; `open_kbase_device` runs `Kbase::open`, the
  gate open and a **self-test at open** (as `v3d_self_test`): create one point, expect status 0 after a
  short wait (`hold`), `gate_to`, expect status 1 within a wait (`release`), delete the queue. A
  self-test failure is `kbase-self-test-failed-*` and no scenario passes on it. The wait values are
  harness choices; the first board run reports the real `release_ms` (`not measured`).
- `KbaseKcpuSource<D>` per §5, plus `with_*` constructors for tests and `pending_points()` under `cfg(test)`.

### 7.3 Host tests (no board)

Follow the vgem/panthor/v3d fakes (`fence_source.rs:1496-1520`, `fences.rs:1803-1810, 1969`,
`read from source (repo)`): a fake `KcpuDevice` whose fences are one end of a socketpair, told apart by inode,
with a simulated clock; no timing sleeps beyond a few ms. Cases:

1. `create` returns a pending fd; `signal_to(p)` ends points `<= p` only; the fakes' call log shows
   gate create, `FENCE_WAIT`, `FENCE_SIGNAL` in that order and one queue per point.
2. Out-of-order point → `InvalidInput`; an error after the queue exists (`hold` fails after the queue is
   created) deletes the queue and signals the gate, nothing pending.
3. A fence the fake force-signals at 10 s (error status `-ETIMEDOUT`): `signal_to` returns `TimedOut` naming the
   limit; `signal_all` (cleanup) returns `Ok`.
4. `hold_limit_ms() == Some(9000)`; with the fake reporting 4000 ms from debugfs, `Some(3000)`; with `None`,
   9000; `hold_over_limit("kbase-kcpu", 9500, ..)` words the reason as an error, not a signal.
5. `fail(p)` returns `Ok(None)` and changes nothing (the call log is unchanged).
6. Teardown: drop with pending points signals the gate, deletes every queue, closes the device; running it
   twice is a no-op; a delete that returns an error still deletes the others.
7. `choose_kbase` maps every state to its reason string; `Requested::parse("kbase-kcpu")`; `Auto` never gives
   `KbaseKcpu`; the `--fence-source` usage text lists it (`main.rs` parse tests, as
   `vgem_fence_source_parses_for_fences_and_implicit` at `main.rs:1328`).
8. Self-test: a fake that signals at once → `self-test-failed-hold`; one that never signals on release →
   `self-test-failed-release`.
9. In `composition-fd`: struct-size and request-number tests (the constants of §2.1/§2.2), the
   no-`/dev/mali0` error path (`find_node` over a temp directory tree, as `vgem::find_card_node` is tested,
   `vgem.rs:300`), and an ioctl-number table test computed from `_IOC`.

A test cannot show that the real kernel behaves as §3 says; that is the board run (§8).

## 8. Board run plan (item `kbase-board`; display-guard)

Not run. The board is the OK3572-C, resource-leased with its console, KVM and KVM power by the
`kbase-board` item. The run follows the existing board flow (`scripts/display-guard.sh run --drm-master
<state-file> -- <harness command>`; the state file must be an absolute path under `/tmp`, and `scp` drops the
execute bit — item `guard-template-wording` of plan #477 puts that in the script's usage; it is repeated
here only as a reminder, `read from source (repo)`). weston is the display unit that the guard stops and
restores; the 2026-12-12 runs used it (`docs/fences/in-fence-ok3572-c-2026-12-12.md`).

**Preflight (each recorded, none a pass):** `/dev/mali0` present and opens (the survey could not open it:
read-only rule, no python); `sw_sync` debugfs node opens; `info_line` printed, `release_ms` recorded; the
live `fence_signal_timeout_ms` read; dmesg tail before. All `not measured` until the run.

| Scenario | Expected to run? | What a verdict means for **this** (non-GPU) fence |
|---|---|---|
| F1 `fence-hold` | yes, `--hold-ms` ≤ 9000 | PASS: VOP2's atomic commit with `IN_FENCE_FD` = a foreign driver's pending `dma_fence` kept frame B off the screen until the gate was advanced, then it appeared. This is about the display driver's wait on a `sync_file`, not about the GPU. FAIL: the commit did not wait for a pending kernel fence (a display-driver result, as on vc4); not a kbase fault unless the self-test also failed |
| F2 `fence-signal` | yes, `--repeats` as default | the latency is gate advance → work queue → `FENCE_SIGNAL` command → fence signal → commit. It includes a **kernel work-queue hop** that a `sw_sync` fence does not have; compare it with the sw_sync F2 of 2026-12-12, never with panthor or v3d GPU numbers. The judge's thresholds apply as for any source |
| F3a `fence-error` | **BLOCKED** `no error source` (§5) | expected and not a failure; the only error path is the 10 s force-signal |
| F3b `fence-badfd` | yes, needs no source | unchanged; not about this source |
| F4 `fence-timeout` | yes, `--hold-ms` ≤ 9000, above the display's own timeout where one exists | PASS: a held foreign fence does not hang the commit path past its bound; the force-signal's `-ETIMEDOUT` (the error status the display driver sees if the hold is cut short by the source) is **not** the case F4 tests; a hold above the limit is BLOCKED, never a PASS |
| `implicit-hold` | yes, ≤ 9000 | the `sync_file` is imported as a write fence into frame B's dumb-buffer dma-bufs (as for v3d, `v3d-producer-design.md` §7): a PASS shows the Rockchip DRM driver's `prepare_fb` implicit wait honours a foreign `dma_fence`; same reading as F1, for the implicit path |
| any, `FENCE-SOURCE none reason=kbase-*` | BLOCKED `no fence source` | the run is a record of the reason, not a verdict |

Constraints for the run: holds ≤ 9000 ms, `--hold-ms` per the limit; one scenario at a time (queues are per
point); the dmesg warnings of §4 are expected and counted, not a FAIL; capture the KVM pictures as the KVM
allows (the survey says the board has one) and tag them `observed <date>`; end with the display unit
confirmed active over ssh and `/dev/mali0` closed. The report keeps the readings of the 2026-12-12 sw_sync
runs next to the kbase runs: a PASS here and a FAIL there (or the reverse) points at the source, a match
points at the display driver.

What is **not** claimed by any result: nothing about GPU job fences, Mali scheduling, the CSF firmware,
or the Mali blob's EGL/Vulkan fence strings (source page §6).

## 9. Risks and open questions (for the implementing items)

- `inferred` / `not measured`: `KBASE_IOCTL_KCPU_QUEUE_CREATE` works on a context that only did handshake and
  `SET_FLAGS 0` (no GPU userspace, no `MEM_ALLOC`, no `JIT`). The source page's feasibility verdict rests on
  this. If a board run shows `EPERM`/`EINVAL` at a step, the reason names the step (`kbase-setup-failed-*`)
  and the page records the errno; the CQS fallback does not escape this.
- The gate's `sw_sync` node may not be openable as the run's user, in which case the fallback of §3.2 is the
  only route and needs `kbase-impl` to grow (a decision for that item, not made here).
- Forlinx's kernel may differ from the pin (source page §1.1); the self-test at open is the guard against a
  silent difference, and `ddk=` in the info line records the release.
- Runtime power management: a queue hold keeps the GPU awake or not (source page §5 says presumably); the
  GPU power state during a hold is `not measured` and is not claimed.
- Per-queue timers force-signal only that queue's pending signals; whether a force-signal in one queue
  disturbs the others was not read and the one-queue-per-point choice assumes it does not (inferred from
  the per-queue state in `kcpu_force_signal_fence`, `:1673-1715`).
- Names to keep stable for the next items: source name `kbase-kcpu`; reasons `kbase-*` of §7.2; constants
  `KBASE_KCPU_HOLD_LIMIT_MS = 9000`; info line `KBASE-SOURCE ...`; module `composition_fd::kbase`.
