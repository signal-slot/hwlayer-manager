# Requesting `OUT_FENCE_PTR` without unsafe code in composition-drm

> **Resolved (host).** Design (d), the small separate crate with one
> reasoned unsafe exception, was chosen and merged. It is implemented in
> `crates/composition-drm/src/outfence.rs`, on top of
> `composition_fd::OutFenceSlot` (crate `composition-fd`); `composition-drm`
> itself stays `#![forbid(unsafe_code)]`. The owner-approval question below
> (a second crate with unsafe) is closed by that merge. The analysis below is
> the original and is kept unchanged; its "open" and "if (d) is approved"
> wording is historical. Claim level: host (host tests); nothing here is
> claimed on hardware.
>
> **Release fence handoff (host), 2026-12-12.** The kept descriptor now also
> reaches the producer as a per-buffer release fence; see
> [§7](#7-release-fence-handoff-implemented-host) at the end. Sections 1 to 6
> are not changed by it.

Status: design note, host and source read only, written 2026-11-29. No code
change, no run on a device or on vkms. It feeds a later code item. It edits no
other document.

Evidence tags: **read from source** (crate version or tree, file:line) and
**inferred** (reasoned, not read, not run). Sources read:

- `drm` 0.15.0 and `drm-ffi` 0.9.1, `rustix` 1.1.6: the versions in
  `Cargo.lock` (lines 92-93, 107-108, 179-180), read from the vendored copies
  in the project's dependency cache. Paths below are relative to each crate.
- The kernel tree named `linux-v6.18` in the same cache, file
  `drivers/gpu/drm/drm_atomic_uapi.c` only. The tree does not record its
  commit, so line numbers are for that copy. The kernel's `fs/` and
  `drivers/dma-buf/` are not in that cache and were not read.
- `crates/composition-drm/src/fence.rs:68` (the module section this note
  answers) and `CONTRIBUTING.md:72-76` (the unsafe convention; the repository
  has no `CLAUDE.md` file).

Upstream trackers and release notes were **not** searched (no network read was
made), so "planned upstream" is **not checked** below, not "none".

## 1. The problem

**Read from source** (kernel, `drm_atomic_uapi.c`): with `OUT_FENCE_PTR` set,
the kernel first writes `-1` to the user `s32` (`:416`), and during the commit
allocates the lowest free descriptor (`get_unused_fd_flags(O_CLOEXEC)`, `:1182`),
writes its number to the pointer (`:1187`) and installs the `sync_file` into
that slot with `fd_install` (`:1334`) only when `complete_signaling` is called
with `install_fds` true. The ioctl passes `!ret` (`:1546`), so:

- a **successful** commit installs the descriptor, **including a successful
  `TEST_ONLY` check** (`:1537-1538` then `:1546`; no test-only exception);
- a **failed** commit does not: `fput`, `put_unused_fd`, and the user value is
  reset to `-1` (`:1358-1366`).

So the process ends up owning a descriptor it did not open, whose number is in
an `s32`, after every successful commit or check that carried the request. The
backend's own acquire-fence code (`fence.rs`) never needs this: it passes
descriptors it owns.

**Read from source** (`fence.rs:68-90`, when this note was written; superseded:
the backend now requests it on every real commit where the CRTC lists the
property, never on `TEST_ONLY`, and `composition_fd::OutFenceSlot` is the safe
owner; `require_out_fence` only makes a missing property a refusal; host): the
backend found the property but did not request it, because turning the number into an `OwnedFd` needs
`OwnedFd::from_raw_fd`, which is `unsafe`, and `composition-drm` is
`#![forbid(unsafe_code)]` (`crates/composition-drm/src/lib.rs:27`).
**Read from source** (`CONTRIBUTING.md:72-76`): only `composition-ffi` may use
unsafe; the workspace level is `unsafe_code = "deny"` (`Cargo.toml:14`).

**Inferred:** a leaked descriptor per commit at a 60 Hz present rate reaches a
typical soft limit of 1024 open files in about 17 seconds. Not run.

Criteria used below:

- **K1** no `unsafe` in composition-drm;
- **K2** no new dependency in composition-core;
- **K3** no descriptor leak per commit;
- **K4** closed on every error path (including a failed commit that nulls the
  pointer, and a `TEST_ONLY` check that succeeds).

K2 holds for every option: the work is in the DRM backend or a new crate, and
composition-core is not touched (**inferred**).

## 2. The crux: taking a number is possible, closing the original is not

**Read from source** (`rustix` 1.1.6): the owned-descriptor constructors that
take a number are all unsafe or take a number of *another* process:

- `io::close(raw_fd)` is `pub unsafe fn` (`src/io/close.rs:54`).
- `io::dup2(fd, &mut OwnedFd)` and `dup3` need an `OwnedFd` *already at* the
  target slot (`src/io/dup.rs:89`, `:123`); `dup` and `fcntl_dupfd*` return a
  new number (`dup.rs:44`, `fcntl.rs:105`, `:141`).
- `process::pidfd_getfd(pidfd, targetfd, flags) -> io::Result<OwnedFd>` is
  **safe** and takes a plain number as `ForeignRawFd` (`src/process/pidfd_getfd.rs:50-56`,
  alias at `:14`); the libc backend wraps the syscall in its own `unsafe`
  (`src/backend/libc/process/syscalls.rs:646-665`). Its doc warns about I/O
  safety in the *target* process (`pidfd_getfd.rs:32-44`).
- `close_range` does not appear under `src/io` (**read from source**, grep).

**Read from source** (`drm` 0.15.0): the crate itself uses
`OwnedFd::from_raw_fd` inside unsafe blocks for its own ioctls
(`src/control/mod.rs:792`, `:847`, `:977`). `atomic_commit` takes only a
property list and flags (`:768-781`); `drm`/`drm-ffi` mention no out-fence
(grep for `out_fence` over both crates: no match).

**Inferred:** no safe API in these crates can *close* a descriptor known only
by number. Any approach that only duplicates (a, b) therefore leaves the
kernel-installed original open: K3 fails.

## 3. Options

### (a) `pidfd_open(self)` + `pidfd_getfd`

- **Works as a duplicate.** `pidfd_open(own pid)` is safe and returns an
  `OwnedFd` (`src/process/pidfd.rs:29`). `pidfd_getfd(&pidfd, N, flags)` then
  returns an `OwnedFd` duplicate of slot N. (read from source, as above.)
- **The original stays open.** The duplicate is a second descriptor to the
  same file; slot N is still occupied. There is no safe way to close N
  (section 2). **K3 and K4 fail**: one leak per successful commit or check,
  plus a leak on a path where the number was written but the call later
  errors in user code.
- Could the original be closed by *reusing* the slot? `dup2`/`dup3` need an
  `OwnedFd` at N; the only way to get one is `from_raw_fd`. **Inferred:** no.
- Other costs, **inferred**: `pidfd_getfd` needs kernel 5.6 or later and the
  ptrace-attach permission check, which for the own thread group is expected
  to pass but can be blocked by a seccomp filter; `pidfd_open` on the own pid
  names the thread-group leader, and threads share one descriptor table.
  None of it has been run.
- K1 holds, K2 holds, **K3 fails, K4 fails.**

### (b) Open `/proc/self/fd/N`

- **Inferred** (the kernel `fs/` was not read): opening that magic link
  re-opens the file through the inode's `open` operation. A `sync_file` is
  created on the anonymous-inode filesystem, and my understanding is that the
  anonymous inode's operations refuse a re-open with `ENXIO`. This is from
  memory of kernel behaviour and is **not verified** here; whether it works
  does not change the verdict below.
- Even if it opened, it is again a new descriptor and slot N stays open: the
  same K3/K4 failure as (a), and it also needs `/proc` mounted, which an
  embedded system may not have (**inferred**).
- K1 holds, **K3 fails, K4 fails**; likely not even functional.

### (c) A safe API upstream

- **Read from source** (`drm` 0.15.0, `rustix` 1.1.6): none exists. `drm` has
  no out-fence wrapper (no match, section 2); `rustix` has no safe
  "adopt this raw descriptor" function, only the unsafe `close` and the
  `from_raw_fd` trait method re-exported from std (`src/fd/`; the polyfill
  trait method is `unsafe`, `src/maybe_polyfill/no_std/os/fd/raw.rs:99`).
- **Inferred:** a safe "adopt a raw fd" function is unsound by the I/O-safety
  rules (any caller could pass a slot owned by someone else), so a safe
  version is unlikely to be accepted upstream. An upstream wrapper in `drm`
  that owns the whole `OUT_FENCE_PTR` exchange would be sound, because it
  knows the kernel installed the slot. Whether such a request or plan exists:
  **not checked.**
- Not an option for this item (read only; no issue opened). **Fails K3/K4 as
  of the pinned versions** (nothing to call). Raising `drm` to a version that
  adds it is a possible later route; it would be a dependency bump in
  composition-drm only.

### (d) A minimal separate crate with one reasoned unsafe exception

A crate, here called `composition-fd` (name is a proposal), lives in the
workspace, depends on nothing (std only), and holds the one unsafe block.
`composition-drm` depends on it and stays `#![forbid(unsafe_code)]`
(**inferred:** `forbid` applies to the crate's own source, not to its
dependencies; this is the same position as depending on `drm` and `rustix`,
which contain unsafe, as read in section 2).

Exact code (about ten lines; **inferred**, not compiled):

```rust
#![deny(unsafe_op_in_unsafe_fn)]
use std::os::fd::{FromRawFd, OwnedFd, RawFd};

/// Take ownership of a descriptor the kernel installed in this process
/// for an `OUT_FENCE_PTR` request that returned success.
///
/// # Safety
/// `raw` must be the value the kernel wrote through the pointer for a commit
/// that returned `Ok`, not yet closed and not owned by anything else.
pub unsafe fn adopt_out_fence(raw: RawFd) -> Option<OwnedFd> {
    if raw < 0 { return None; }       // kernel left or reset it to -1
    Some(unsafe { OwnedFd::from_raw_fd(raw) })
}
```

Better, so the safety contract is kept in one place: a *safe* function that
also owns the `AtomicI32` cell, whose value can only come from the kernel:

```rust
pub struct OutFenceSlot(core::sync::atomic::AtomicI32); // -1 when armed
impl OutFenceSlot {
    pub fn new() -> Self { Self(AtomicI32::new(-1)) }
    pub fn as_ptr_value(&self) -> u64 { self.0.as_ptr() as u64 }
    /// Call only after the commit ioctl returned Ok.
    pub fn take_after_ok_commit(&self) -> Option<OwnedFd> { /* swap(-1), then unsafe from_raw_fd */ }
    pub fn discard_after_failed_commit(&self) { self.0.store(-1, Ordering::Relaxed) }
}
```

With this shape the unsafe call is private and the one invariant left to the
caller (call `take_after_ok_commit` only after an `Ok` ioctl) is a
state-machine rule that the backend's `commit` and `check` enforce in one
place. **Inferred:** `as_ptr` on `AtomicI32` is a safe method and gives
`*mut i32`; turning it into a `u64` property value needs no unsafe (an
`as usize as u64` cast). Alignment and lifetime of the cell outlive the
ioctl because the cell is held on the stack across the call.

Evaluation:

- K1 holds for composition-drm (its source stays unsafe-free); the repository
  now has a second crate with unsafe. **That needs the owner's approval**
  because `CONTRIBUTING.md:72-76` allows one crate, `composition-ffi`
  (read from source), and `SECURITY.md` states the same boundary.
- K2 holds. **K3 holds**: every successful ioctl returns an `OwnedFd` that is
  dropped (closed) or exported. **K4 holds** by the kernel's own behaviour
  (read from source, `:1358-1366`): on failure no descriptor exists and the
  cell is reset to `-1`; on a successful `TEST_ONLY` the descriptor does
  exist (`:1546`), so `check` must take and drop it, or must not request the
  property at all. The code item below chooses the second.
- Residual hazards, **inferred**: another thread that closes slot N between
  the ioctl and the take (not possible if only this crate manages the
  descriptors); `fork` without `exec` copies the slot (it is `O_CLOEXEC`,
  read from source `:1182`, so `exec` closes it).

### (e) Leave it out and document c3's out-fence half as not met

- Cost: none in code. K1 and K2 hold trivially, **K3/K4 are vacuous** (no
  request, no descriptor). The status quo already documents this
  (`fence.rs:68-90`).
- It does not meet the goal: SoW §4.1 and §7 ask for fences where
  supported, and c3's text says the backend requests `OUT_FENCE_PTR` where
  the driver lists it (from the plan brief). Its check only greps, so it
  passes while the statement stays false; (e) means the acceptance wording
  changes, not the code.
- **Inferred:** the page-flip event stays the latch, so no behaviour is lost
  for M1 (`docs/sync-fences.md` §3.2 says the out-fence is a second
  completion source and a release source for an external producer).

## 4. Summary table

| Option | K1 | K2 | K3 | K4 | Cost |
|---|---|---|---|---|---|
| (a) pidfd_getfd | yes | yes | **no** | **no** | needs kernel 5.6+, seccomp may block; original still open |
| (b) /proc/self/fd | yes | yes | **no** | **no** | likely refused; needs /proc |
| (c) upstream safe API | n/a | yes | n/a | n/a | none exists at the pinned versions; not checked upstream |
| (d) tiny unsafe crate | yes | yes | yes | yes | owner must allow a second crate with unsafe |
| (e) document as not met | yes | yes | vacuous | vacuous | goal not met |

## 5. Recommendation

**(d)**, in the safe-wrapper shape (`OutFenceSlot`), because it is the only
option that satisfies K3 and K4: nothing in safe Rust can close a
descriptor known only by number (section 2), so options (a) and (b) leave one
descriptor open per commit. `composition-drm` keeps `#![forbid(unsafe_code)]`
and meets it; the exception is one `unsafe` call in a new crate, and needs
the owner's approval. Until the owner decides, (e) is the standing state; do
not implement (a) or (b), which would make c3 look met while leaking.

**Open question for the owner:** may the workspace have a second crate with
`unsafe` (a `composition-fd` of about 40 lines including tests, std only,
`unsafe_code = "allow"` for that crate alone), so that `composition-drm`
stays unsafe-free? If no, which of (c) a `drm` upgrade that wraps the
out-fence, or (e) documenting c3's out-fence half as not met, should stand?

## 6. Contract for the follow-up code item (if (d) is approved)

Files:

- new `crates/composition-fd/` (`Cargo.toml`, `src/lib.rs`), added to the
  workspace `members`; the only crate that sets `#![allow(unsafe_code)]`
  besides `composition-ffi`;
- `crates/composition-drm/Cargo.toml` (one path dependency) and a new module
  `crates/composition-drm/src/out_fence.rs`; small hooks in `commit` of
  `crates/composition-drm/src/lib.rs` to add the property and hand the
  descriptor to the engine's completion path;
- `CONTRIBUTING.md:72-76` and `SECURITY.md` updated to name the second
  exception (owner-approved wording);
- `fence.rs:68-90` section rewritten.

Behaviour: the request is added to the real commit only, never to
`TEST_ONLY` (so no descriptor appears on success of a check), only for a CRTC
that lists `OUT_FENCE_PTR` (`DrmBackend::output_out_fence_supported`), one
slot per CRTC per commit. After `Ok`, the descriptor is taken and owned by the
backend (dropped at the latch, or exported); after `Err`, the cell is
discarded. Fence errors map to the existing `BackendError` variants as in
`fence.rs`; no new variant.

Tests on the recorded topologies (`crates/composition-drm/tests/data`, host,
no kernel):

1. every recorded CRTC that lists `OUT_FENCE_PTR` gets exactly one property
   entry in a commit request, with a non-null value; a CRTC without it gets
   none (mirrors `tests/fence_presence_recorded.rs`);
2. a `TEST_ONLY` request never carries `OUT_FENCE_PTR`, on every topology;
3. a frame without fences produces the same request as before (no property
   added);
4. unit tests of `OutFenceSlot` in the new crate: armed value is `-1`; `take`
   after a simulated kernel write returns an `OwnedFd` that is closed on drop
   (checked by `/proc`-free fd-number reuse of a pipe); after
   `discard_after_failed_commit` `take` returns `None`;
5. the ignored vkms test (`tests/vkms_fence.rs`, owned by another item) gets
   one more case: commit with `OUT_FENCE_PTR` returns a pollable
   `sync_file` that signals after the flip, and the process fd count is
   unchanged after 100 commits. **Not run in this item.**

Gates: `forbid(unsafe_code)` grep of `CONTRIBUTING.md` lists exactly
`composition-ffi` and `composition-fd`; `scripts/check-core-no-deps.sh`
passes unchanged (composition-core untouched).

## 7. Release fence handoff (implemented, host)

Added 2026-12-12. Evidence tags: **read from source** (this repository at
the commit that adds it), **host test** (run on the host, no kernel),
**not measured** (no device, no timing). Nothing in this section was run on
hardware.

**Read from source.** The engine releases a buffer at the latch of the
submission that replaced it, once no output shows it or is about to show
it (`crates/composition-core/src/presentation.rs`, `Presentation::latched`
and `release_unused`). The out-fence of that replacing commit signals at the
same latch (§3.2 of [`../sync-fences.md`](../sync-fences.md), from the kernel
documentation; **not measured** here). So the release fence of every buffer
commit N takes off screen is commit N's out-fence: one per CRTC per commit,
shared, not one per buffer (§3.4).

**What is implemented** (`crates/composition-drm/src/releasefence.rs`,
**read from source**):

- `DrmBackend::commit`, after a successful ioctl that carried an
  `OUT_FENCE_PTR` request, duplicates the out-fence it keeps
  (`OwnedFd::try_clone`, safe) once and records, per output, the buffers of
  the plan's assignments (the same buffers the engine records for the
  submission). Each buffer the output showed or was about to show that the
  new frame does not show, and that no other output shows or is about to
  show, gets a shared reference (`Arc<OwnedFd>`) to that duplicate.
- A buffer still used by another output at that commit gets its fence at
  the page-flip event that finally takes it off every output (the backend's
  page-flip handler calls `ReleaseFences::latched`); that fence has
  signalled by then.
- `DrmBackend::take_release_fence(buffer) -> io::Result<Option<OwnedFd>>`
  hands the fence out: the descriptor itself if nothing else shares it,
  otherwise a duplicate. It can be called from the replacing commit on,
  before the engine reports `DisplayEvent::Released`, or at that event. A
  release hands out its fence **at most once**; showing the buffer again
  closes a fence nobody took.
- `None` means no fence, never "free now": the CRTC lacks `OUT_FENCE_PTR`,
  the kernel returned no descriptor, the duplicate failed, the buffer is
  not released yet, or it was released by a dropped submission, a vanished
  output or a lost device. The buffer is then free at its `Released` event,
  as before.
- No descriptor leaks: a failed commit changes nothing (the kernel installed
  none, §1); device loss (`mark_lost`), `remove_buffer` and dropping the
  backend close every fence still held. At most one duplicate per pending
  commit plus one per untaken release is open.
- The page-flip event stays the latch: nothing here changes when the engine
  reports a buffer released. composition-core is unchanged (no fd types);
  composition-drm stays `#![forbid(unsafe_code)]` (`Arc`, `try_clone` and
  `try_clone_to_owned` are safe). The C API is unchanged:
  `ce_buffer_release_fd` (§3.4) is not added.

**Producer (read from source).** `tools/drm-harness`, with
`--producers external`, takes the release fence when the engine reports a
producer's buffer `Released` and sends it with the `Released` message as
`SCM_RIGHTS`. The producer keeps it and polls it readable (at most 1 s)
before it next draws into that buffer; it records `release_fence` and
`release_fence_wait` lines. Taken at `Released`, the fence has signalled
already (the latch passed), so in the harness it is a check, not a gain in
time; a producer that wants the time gain takes the fence right after the
replacing commit.

**Measurement mode (read from source, not measured).**
`drm-harness out-fence-timing [--device <PATH>] [--frames <N>]` prints, per
commit, the `CLOCK_MONOTONIC` time at which the page-flip event and the
out-fence became readable, the event's own timestamp, and whether the
replaced buffer got its release fence (README, "out-fence-timing"). Not run
in this item; the board check uses it.

**Host tests** (**host test**, recorded topologies of BCM2711, BCM2712,
RK3588 and i.MX8MP under `crates/composition-drm/tests/data`):
`crates/composition-drm/tests/release_fence.rs`, 12 tests: the mapping to
the replacing commit's fence (identified by writing through the taken
descriptor), one shared descriptor per commit, the multi-output case
resolved at the freeing latch, one handoff per release, a recommit closing
an untaken fence, no leak on failure, device loss, buffer removal or drop,
and no fence on a CRTC without `OUT_FENCE_PTR`. The kernel is simulated as
in `tests/outfence_lifetime.rs`. The ignored vkms case
`a_replaced_buffer_gets_a_release_fence_that_signals_with_the_flip`
(`tests/vkms_outfence.rs`) runs in `scripts/vkms-vm-test.sh`; it passed
in the VM on 2026-12-12 (exit 0, QEMU/TCG, Ubuntu 6.8.0-147 kernel):
[`vkms-vm-test-2026-12-12-outfence.md`](vkms-vm-test-2026-12-12-outfence.md).
A vkms run says nothing about any SoC.

**Record format and the kernel timestamp (host-tested; not measured on a
board).** The `out_fence_timing` record keeps its fields and their order
(`frame` to `t_release_readable_ns`). Two fields are appended at the end:
`t_fence_kernel_ns`, the kernel's own signal time of the out-fence
(`SYNC_IOC_FILE_INFO` `timestamp_ns`, `CLOCK_MONOTONIC` nanoseconds, read
with `composition_fd::sync_file::signal_time_ns` once the fence is
readable), and `kernel_fence_minus_flip_ns`, `t_fence_kernel_ns` minus
`t_flip_kernel_ns` (signed; the event timestamp is also kernel time, so
this difference is not affected by wakeup latency, unlike
`fence_minus_flip_ns`). Both print `none` when a value is missing. If the
ioctl fails (for example `ENOTTY`) the run goes on and prints one
`out_fence_kernel_ts unavailable errno=<n>` line, once. The summary line
gets `kernel_fence_minus_flip_ns_min`, `_median` and `_max` after its
existing fields when at least one frame has the difference. Whether the
event timestamp and the fence timestamp are taken from the same clock
reading on a given driver is **not measured**; this is **host test** only
(`tools/drm-harness/src/outfence_timing.rs` unit tests) until a board run
cites it.

**Not measured:** whether the out-fence signals before, with or after the
page-flip event becomes readable on any board, and by how much; whether a
producer gains time by waiting on the fence instead of the event.
