# libdrm and modetest: IN_FENCE_FD / OUT_FENCE_PTR

Question: does `modetest` set `IN_FENCE_FD` and `OUT_FENCE_PTR`, and how?
How does that compare with `crates/composition-drm/src/fence.rs`?
Nothing here was run, and no hardware claim is made. Date: 2026-11-29.

Evidence tags: **read from source (libdrm \<tag\>)** is a statement about a
file at that tag. **inferred** is a conclusion reasoned from it, not seen.
**not read** marks a file that could not be fetched.

## 1. Sources

Target tag: `libdrm-2.4.123`. Files named by the plan:

| File | Status |
| --- | --- |
| `tests/modetest/modetest.c` | **not read**: gitlab.freedesktop.org answered the raw URL with an anti-bot page (HTTP 200, not the file) |
| `xf86drmMode.h` | **not read**: same answer |

The fetch was tried once through the web-fetch helper; a direct `curl` was
not permitted on this node. No mirror was used, because the item allows only
gitlab.freedesktop.org/mesa/drm. So **no fact below is read from source
(libdrm-2.4.123)**. Section 2 lists the questions the read has to answer.

## 2. modetest side: all not read

| Point | Answer |
| --- | --- |
| Does modetest set `IN_FENCE_FD` or `OUT_FENCE_PTR` at all? | **not read** |
| Property type and the `-1` meaning of `IN_FENCE_FD` | **not read** |
| `OUT_FENCE_PTR` as a pointer to an `s32` | **not read** |
| Order of fence properties against CRTC and plane properties | **not read** |
| What it does with a returned fence fd | **not read** |
| `drmModeAtomicAddProperty` value type in `xf86drmMode.h` | **not read** |

To finish: fetch both files at the tag from a machine the host does not
block (a `git clone --branch libdrm-2.4.123` of mesa/drm, then a grep for
`fence`, `AtomicAddProperty` and `AtomicCommit` over both), fill the table
with `read from source (libdrm-2.4.123)` plus line numbers, and redo
section 4.

## 3. Our side: read from the local file

These are facts about `crates/composition-drm/src/fence.rs` at the commit
this note was written on (local file, read).

- Names: `IN_FENCE_FD` on planes, `OUT_FENCE_PTR` on CRTCs, looked up by
  name as optional properties when the backend is created.
- `IN_FENCE_FD` is set from an `OwnedFd` per buffer. The property value is
  the descriptor number as `u64` (`FenceProperty::value`), added with
  `add_raw_property`.
- `-1` is not used by this crate: a plane with no fence gets no
  `IN_FENCE_FD` property at all (`in_fences` returns an empty `InFences`
  when no buffer has a fence).
- `OUT_FENCE_PTR` is discovered and reported
  (`output_out_fence_supported`) but never requested. The module doc gives
  the reason: the returned descriptor could only be owned through
  `OwnedFd::from_raw_fd`, which is `unsafe`, and the crate forbids unsafe
  code.
- For `TEST_ONLY` the descriptor is duplicated with `try_clone`; after a
  successful commit the backend closes its own descriptor.

## 4. Comparison

The libdrm column is **not read**, so nothing is compared. The table only
fixes the points to compare once section 2 is filled (**inferred** wording
to follow):

| Point | Ours (section 3) | modetest | Comparison |
| --- | --- | --- | --- |
| Type of `IN_FENCE_FD` value | descriptor number as `u64` | not read | not compared |
| Meaning of `-1` | never sent; property absent instead | not read | not compared |
| `OUT_FENCE_PTR` pointer | never requested | not read | not compared |
| Order against CRTC / plane properties | fence properties are added by `apply` to an already built request; the file states no ordering rule | not read | not compared |
| Returned fd | none, because no out-fence is requested | not read | not compared |

## 5. Not claimed

No hardware claim. No claim about any libdrm version. The `-1` convention,
the property order and the fd handling in modetest are open until section 2
is filled.
