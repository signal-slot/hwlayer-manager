# sync_file and fence support in the Rust crates composition-drm uses

Scope: the safe APIs offered by the exact locked versions of the crates
`composition-drm` depends on, for four jobs: polling a `sync_file` fd, the
`SYNC_IOC_MERGE` / `SYNC_IOC_FILE_INFO` ioctls, wrapping the `OUT_FENCE_PTR`
result into an `OwnedFd`, and atomic property values for fds. Host-side source
read only; nothing here was run on a device or on vkms. This note changes no
Cargo file and no code.

Tags: **read from source (`<crate> <version>`)** is a fact read from the
vendored source (`cargo vendor --locked`; paths are relative to the crate root).
**inferred** is a judgement drawn from those facts.

## Versions

- read from source (Cargo.lock): `drm` 0.15.0, `drm-ffi` 0.9.1, `drm-sys` 0.8.1,
  `rustix` 1.1.6. `crates/composition-drm/Cargo.toml` asks for `drm = "0.15"`
  and `rustix = { version = "1", features = ["event"] }`.
- read from source (rustix 1.1.6, `Cargo.toml:95-97`): default features are
  `std`; `event` is an empty feature that composition-drm enables for `poll`.
- read from source (composition-drm, `src/lib.rs:27`): `#![forbid(unsafe_code)]`.
  The question per row is whether the composition-drm source can call the API
  without writing `unsafe` itself. `unsafe` inside a dependency does not count
  against it.

## 1. Polling a sync_file fd

| API | Where | Usable without new unsafe |
|---|---|---|
| `rustix::event::poll(&mut [PollFd], Option<&Timespec>) -> io::Result<usize>` | read from source (rustix 1.1.6) `src/event/poll.rs:45` | yes (already used at `crates/composition-drm/src/lib.rs:983`) |
| `PollFd::new<Fd: AsFd>(&Fd, PollFlags)`, `PollFd::from_borrowed_fd(BorrowedFd, PollFlags)`, `PollFd::revents()` | read from source (rustix 1.1.6) `src/backend/linux_raw/event/poll_fd.rs:54`, `:76`, `:86` | yes |
| `PollFlags::{IN, PRI, OUT, ERR, HUP, NVAL}` | read from source (rustix 1.1.6) `src/backend/linux_raw/event/poll_fd.rs:10-30` | yes |

- read from source (rustix 1.1.6): no sync_file-specific type or helper exists.
  Searching `rustix/src` for `sync_file`, `SYNC_IOC` and `fence` finds only
  `atomic::fence` in `src/weak.rs` and `IORING_OP_SYNC_FILE_RANGE` in
  `src/io_uring/mod.rs:579`, neither related.
- inferred: a sync_file is an ordinary pollable fd, so the generic `poll` is the
  whole safe API. Which `revents` bits mean "signalled" or "error" is kernel
  behaviour that these crates do not state; see
  `docs/fences/sync-file-uapi-source.md` when that note lands.
- inferred: `PollFd` borrows its fd, so an `OwnedFd` held in `FenceTable`
  (`crates/composition-drm/src/fence.rs:163`) can be polled without a clone.

## 2. SYNC_IOC_MERGE and SYNC_IOC_FILE_INFO

- read from source (drm-sys 0.8.1, drm-ffi 0.9.1, drm 0.15.0): none of the three
  crates mentions `sync_file`, `SYNC_IOC` or a merge/info struct for sync files.
  The only fence-like code is the DRM syncobj binding (section 5).
- read from source (rustix 1.1.6): there is no sync_file ioctl wrapper. The only
  route is the generic ioctl layer:
  - `rustix::ioctl::ioctl<F: AsFd, I: Ioctl>(fd, ioctl) -> Result<I::Output>` is
    `pub unsafe fn`, `src/ioctl/mod.rs:91`.
  - `Ioctl` is `pub unsafe trait`, `src/ioctl/mod.rs:147`.
  - The ready-made patterns have `unsafe` constructors: `NoArg::new`
    (`src/ioctl/patterns.rs:32`), `Getter::new` (`:84`), `Setter::new` (`:141`),
    `Updater::new` (`:187`), `IntegerSetter::new_usize` / `new_pointer`
    (`:232`, `:244`).
  - `rustix::ioctl::opcode::{from_components, none, read, write, read_write}`
    are safe `const fn` (`src/ioctl/mod.rs:210`, `:231`, `:241`, `:251`, `:261`)
    and only compute a request number.
  - The `ioctl` module is not behind a Cargo feature (`src/lib.rs:231`).
- inferred: `SYNC_IOC_MERGE` and `SYNC_IOC_FILE_INFO` cannot be issued from
  composition-drm with `#![forbid(unsafe_code)]` using these crates. Every path
  needs an `unsafe` call or an `unsafe impl`. Options, none taken here: a small
  separate workspace crate that holds the `unsafe`, or a vetted third-party crate
  (needs a Cargo change, outside this note).
- inferred: `forbid(unsafe_code)` is per crate, so an `unsafe` helper in another
  workspace crate would not break it. Whether the project wants that is a design
  decision for the fence plan, not settled by this read.

## 3. Wrapping the OUT_FENCE_PTR result into OwnedFd

The kernel writes an `s32` fd at the user address given as the property value.

- read from source (drm 0.15.0): `Device::atomic_commit(&self, AtomicCommitFlags,
  AtomicModeReq) -> io::Result<()>`, `src/control/mod.rs:768-781`. It takes the
  request by value and returns only success or error; there is no out parameter.
- read from source (drm-ffi 0.9.1): `mode::atomic_commit(fd, flags, objs,
  prop_counts, props, values)`, `src/mode.rs:758-781`. It fills a
  `drm_mode_atomic` with `flags` and the four pointers, leaves `reserved` and
  `user_data` at their defaults, and calls the ioctl inside `unsafe`.
- read from source (drm-sys 0.8.1): `drm_mode_atomic` has `reserved` and
  `user_data` fields (`src/bindings.rs:1301-1310`). The wrapper exposes neither.
- read from source (drm 0.15.0): `AtomicModeReq::add_raw_property(obj, prop,
  RawValue)` and `add_property(handle, prop, Value)` take a `u64`
  (`src/control/atomic.rs:21`, `:61`). An `OUT_FENCE_PTR` value is therefore just
  a `u64` the caller computes.
- inferred: to request an out-fence the caller must put the address of an `i32`
  into that `u64`. Casting a pointer to an integer is allowed in safe code, but
  reading the value the kernel wrote through that address afterwards is not
  something safe Rust can express soundly: the compiler cannot know the memory is
  written by the kernel. So this part is not "without new unsafe" in any sound
  way. This matches `crates/composition-drm/src/fence.rs:44-55`.
- read from source (std, used inside drm 0.15.0): fd to `OwnedFd` is
  `OwnedFd::from_raw_fd`, which is `unsafe`. drm 0.15.0 calls it inside its own
  safe wrappers for other fds: `buffer_to_prime_fd` (`src/control/mod.rs:790-793`),
  `syncobj_to_fd` (`:841-848`), lease creation (`:976-977`).
- read from source (drm 0.15.0): no wrapper returns an `OwnedFd` for
  `OUT_FENCE_PTR`. Safe `OwnedFd`-returning wrappers exist only for prime export,
  syncobj export and leases.
- read from source (rustix 1.1.6): `rustix::io::dup<Fd: AsFd>(fd) -> io::Result<OwnedFd>`
  (`src/io/dup.rs:44`) is safe, but it duplicates a fd that is already owned; it
  does not adopt a raw number. No safe raw-number adopter exists in rustix.
- inferred: for the `outfence-fd-narrow` item this read leaves two candidates:
  (a) an `unsafe` helper outside composition-drm (section 2), (b) the syncobj
  route of section 5, which yields a safe `OwnedFd` but is a different kernel
  mechanism and is not the CRTC's flip-completion fence. Neither is verified here.

## 4. Atomic property values for fds

- read from source (drm 0.15.0): `property::RawValue = u64`,
  `src/control/property.rs:18`.
- read from source (drm 0.15.0): `property::Value` has no fd variant. Its
  variants are `Unknown(u64)`, `Boolean`, `UnsignedRange(u64)`,
  `SignedRange(i64)`, `Enum`, `Bitmask`, `Blob`, `Object`, `CRTC`, `Connector`,
  `Encoder`, `Framebuffer`, `Plane`, `Property`
  (`src/control/property.rs:155-184`). `From<Value> for RawValue` maps
  `SignedRange(x)` to `x as u64` (`:193`).
- read from source (drm 0.15.0): `ValueType` has no fd type
  (`src/control/property.rs:98-127`); `convert_value` is at `:131`.
- inferred: `IN_FENCE_FD` is a plain integer carried as a `u64`. A fence fd can
  be passed with `add_property(plane, prop, Value::SignedRange(fd as i64))`,
  `Value::UnsignedRange(fd as u64)` or `add_raw_property(..., fd as u64)`, all
  safe, with `fd` from `AsRawFd::as_raw_fd()` (safe). Whether the kernel property
  is a signed or unsigned range comes from the property info, not from these
  crates.
- inferred: no ownership transfers; the kernel takes its own reference during
  the ioctl, so the caller keeps (and later closes) its `OwnedFd`.
  composition-drm already works this way (`crates/composition-drm/src/fence.rs:64`,
  `:142`).
- read from source (drm 0.15.0): `AtomicModeReq` keeps props sorted and
  overwrites a duplicate (`src/control/atomic.rs:43-56`), so setting
  `IN_FENCE_FD` twice on one plane keeps the last value.
- read from source (drm 0.15.0): `AtomicCommitFlags` offers `PAGE_FLIP_EVENT`,
  `PAGE_FLIP_ASYNC`, `TEST_ONLY`, `NONBLOCK`, `ALLOW_MODESET`
  (`src/control/mod.rs:1520-1533`). No flag names a fence.
- read from source (drm 0.15.0): `Device::receive_events` returns `Events` of
  `Vblank`, `PageFlip` or `Unknown` (`src/control/mod.rs:994`, `:1105-1112`).
  Nothing there is fence-specific.

## 5. DRM syncobj (adjacent, not sync_file)

- read from source (drm 0.15.0): `create_syncobj`, `destroy_syncobj`,
  `syncobj_to_fd(handle, export_sync_file: bool) -> io::Result<OwnedFd>`,
  `fd_to_syncobj(fd: BorrowedFd, import_sync_file: bool)`, `syncobj_wait`,
  `syncobj_reset`, `syncobj_signal` and timeline variants:
  `src/control/mod.rs:829-935`. Types are in `src/control/syncobj.rs`.
- read from source (drm-ffi 0.9.1): `syncobj::handle_to_fd` sets
  `DRM_SYNCOBJ_HANDLE_TO_FD_FLAGS_EXPORT_SYNC_FILE` when asked, with
  `point: 0` and the comment "TODO: Add support for TIMELINE sync files"
  (`src/syncobj.rs:42-66`).
- inferred: with `export_sync_file = true`, `syncobj_to_fd` returns a pollable
  sync_file as a safe `OwnedFd`; composition-drm could call it with no new
  unsafe. It needs a DRM fd that owns a syncobj, so it fits a producer or test
  fixture (for example a signalled fence for vkms tests), not scanout
  completion. See `docs/fences/syncobj-vs-syncfile.md`.

## Summary

| Need | Safe API in the locked crates | Usable without new unsafe in composition-drm |
|---|---|---|
| Poll a sync_file | `rustix::event::poll`, `PollFd` | yes |
| `SYNC_IOC_MERGE` | none | no (needs `unsafe`) |
| `SYNC_IOC_FILE_INFO` | none | no (needs `unsafe`) |
| Request `OUT_FENCE_PTR` | `add_raw_property` with a `u64` | request: yes; reading the result soundly: no (inferred) |
| `OUT_FENCE_PTR` fd to `OwnedFd` | none in the locked crates | yes, through `composition_fd::OutFenceSlot` (the `unsafe` lives in that crate; host) |
| `IN_FENCE_FD` value | `add_property` / `add_raw_property`, `AsRawFd` | yes |
| Export a syncobj as a sync_file `OwnedFd` | `Device::syncobj_to_fd` | yes (producer side only) |

All statements are host source reads. Nothing is claimed for hardware, vkms
behaviour or milestones M1 to M3.
