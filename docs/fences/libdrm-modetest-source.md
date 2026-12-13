# libdrm and modetest: IN_FENCE_FD / OUT_FENCE_PTR

Question: does `modetest` set `IN_FENCE_FD` and `OUT_FENCE_PTR`, and how?
How does that compare with `crates/composition-drm/src/fence.rs`?
Nothing here was run, and no hardware claim is made. Date: 2026-11-29.

Evidence tags: **read from source (libdrm-2.4.123)** is a statement about a
file at that tag (gitlab.freedesktop.org/mesa/drm, raw files, line numbers
at that tag). **inferred** is a conclusion reasoned from it, not seen.
**not read** marks something not fetched.

## 1. Sources

| File (tag `libdrm-2.4.123`) | Status |
| --- | --- |
| `tests/modetest/modetest.c` (2474 lines) | read |
| `xf86drmMode.h` (543 lines) | read |

The first fetch attempt returned an anti-bot page; a later one returned the
files. Both were deleted after reading.

## 2. What modetest does

All **read from source (libdrm-2.4.123)**:

- **No `IN_FENCE_FD`, no `CRTC` `OUT_FENCE_PTR`.** Neither name appears in
  `modetest.c`; the only "fence" hits are lines 132, 1752-1753, 1759 and
  2393, all about the writeback connector. modetest never sets an in-fence
  on a plane and never requests an out-fence on a CRTC.
- **The one out-fence it requests is `WRITEBACK_OUT_FENCE_PTR`, on a
  writeback connector** (lines 1752-1753), not `OUT_FENCE_PTR` on a CRTC.
  The value is `(uintptr_t)&dev->writeback_fence_fd`, a pointer to the
  struct member `int32_t writeback_fence_fd` (line 132): an `s32` in
  caller memory.
- **Property type.** `drmModeAtomicAddProperty` takes the value as
  `uint64_t` (`xf86drmMode.h:462-465`); `struct property_arg.value` is
  `uint64_t` (line 1007); `set_property` passes it straight through
  (line 1072). The pointer is therefore widened to `u64`.
- **`-1`.** `-1` is not used for a fence anywhere in the two files. A user
  could pass `IN_FENCE_FD` by hand with `-w`, which goes through the
  generic `set_property` (line 1011) with no special handling; that path
  was not traced further.
- **Order.** In the atomic path (lines 2345-2419): the `-w` properties are
  added first (line 2354-2355), then `set_mode` (CRTC and connector
  properties), then `writeback_config` (the two writeback connector
  properties, `WRITEBACK_FB_ID` before `WRITEBACK_OUT_FENCE_PTR`), then
  `atomic_set_planes`, then one `drmModeAtomicCommit` with
  `DRM_MODE_ATOMIC_ALLOW_MODESET` (line 2382). `set_mode` and
  `atomic_set_planes` bodies were not read.
- **The returned fd.** After the commit, `poll_writeback_fence` polls it
  with `POLLIN` for 1000 ms (read from source; lines 1759-1780, 2393): `POLLERR`/`POLLNVAL`
  gives `-EINVAL`, timeout `-ETIMEDOUT`. Then `dump_output_fb` runs.
  `close` does not appear next to `writeback_fence_fd`, so the fd is not
  closed in the lines read (the `grep` for `close(` was not exhaustive over
  the whole flow).

## 3. Our side (local file, read)

From `crates/composition-drm/src/fence.rs` at this commit:

- `IN_FENCE_FD` (plane) and `OUT_FENCE_PTR` (CRTC) are looked up by name as
  optional properties. `IN_FENCE_FD` is set from an `OwnedFd`, the value is
  the descriptor number as `u64`, added with `add_raw_property`.
- `-1` is never sent: a plane without a fence gets no `IN_FENCE_FD`.
- `OUT_FENCE_PTR` is requested on real commits only, for an output whose
  CRTC lists it (`crates/composition-drm/src/outfence.rs`; host tests
  `tests/fence_out_request.rs`). The descriptor is adopted by
  `composition_fd::OutFenceSlot`, so this crate stays `forbid(unsafe_code)`.
  It is never on `TEST_ONLY`; `DrmBackend::require_out_fence` makes a
  missing property a refusal.
- `TEST_ONLY` uses a `try_clone` duplicate; after a successful commit the
  backend closes its descriptor.

## 4. Comparison (inferred)

| Point | modetest (section 2) | composition-drm | Comparison |
| --- | --- | --- | --- |
| In-fence on planes | never | yes, `IN_FENCE_FD` | modetest is no reference for `IN_FENCE_FD`; the libdrm tool gives no example of it |
| CRTC `OUT_FENCE_PTR` | never | requested on real commits where the CRTC lists it (host) | modetest is no reference for it either; nothing to compare against |
| Out-fence pointer shape | `u64` holding the address of an `s32` (writeback connector) | same shape: the address of an `s32` cell (`OutFenceSlot`, host) | consistent: the kernel ABI shape our module doc states matches what modetest does for the writeback variant |
| Value type | `uint64_t` | `u64` | same |
| `-1` | not used | not used | same |
| Order | fence property added before the planes, after the mode | fence properties are added to an already built request; no ordering rule | no ordering requirement is visible in modetest either, since it sets one property per object once |
| Returned fd | polled with `POLLIN`, not closed in the lines read | none returned | the backend now requests an out-fence on every real commit where the CRTC lists `OUT_FENCE_PTR`, and `composition_fd::OutFenceSlot` owns the descriptor (host); polling for `POLLIN` is the pattern modetest shows |

The modetest pointer-to-member is a plain C `int32_t` the kernel writes
during the ioctl. That pattern needs no ownership, which is exactly where
the Rust side differs (section 3): getting an `OwnedFd` from the number is
an `unsafe` step, held in `composition_fd::OutFenceSlot` outside
composition-drm (host).

## 5. Not claimed

No hardware claim. No claim about other libdrm versions. `set_mode`,
`atomic_set_planes` and `dump_output_fb` were not read.
