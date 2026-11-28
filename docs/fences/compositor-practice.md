# IN_FENCE_FD and OUT_FENCE_PTR in Weston, wlroots and libliftoff

## 1. Purpose

This note is meant to record how three open-source compositor stacks drive
the atomic fence properties, so that `composition-drm` can follow practice
that already works for them (see [`../sync-fences.md`](../sync-fences.md)
§3.2). **In this revision libliftoff and Weston were read; wlroots could not be
read and says "not read"**; none of it is a hardware or M1 to M3 claim.

Attempt made: one file per project at a released tag, namely
`libweston/backend-drm/kms.c` of Weston 16.0.2, `backend/drm/atomic.c` of
wlroots 0.20.2, and libliftoff v0.5.0 (file to be found by grep). Tags were
taken from `git ls-remote` (inferred to be the latest release tags at that
time, 2026-11-29). The raw-file fetches for Weston, wlroots and libliftoff
returned an anti-bot "Access Denied" page from the git host
(gitlab.freedesktop.org). The shallow `git clone` of libliftoff into `$TMPDIR`
later succeeded, and the Weston `kms.c` download succeeded with
`--create-dirs`; the wlroots download was not permitted by the sandbox, so
no source text was obtained for it.

## 2. Projects

### Weston

- Tag and file: 16.0.2, `libweston/backend-drm/kms.c` (raw file, read).
- IN_FENCE_FD: *read from source*: the property is in the plane property
  table (`[WDRM_PLANE_IN_FENCE_FD] = { .name = "IN_FENCE_FD" }`, line 141).
  When building the atomic request, for each plane state it adds the
  property only when the state carries a fence: `if (plane_state->in_fence_fd
  >= 0)` then `plane_add_prop(req, plane, WDRM_PLANE_IN_FENCE_FD, ...)`
  (lines 2000 to 2004). So it is per plane, any plane that has a fence fd,
  and omitted otherwise. Where the fd comes from and where it is closed is
  not in this file (no close of it found by grep): *not read*.
- OUT_FENCE_PTR: *read from source*: the grep finds no CRTC `OUT_FENCE_PTR`
  in this file. The only out-fence is `WRITEBACK_OUT_FENCE_PTR` on the
  writeback connector, pointing at `&wb_state->out_fence_fd` (lines 1889 to
  1891), used for the screenshot path, with the state then set to
  `DRM_OUTPUT_WB_SCREENSHOT_CHECK_FENCE`. What happens to that fd afterwards
  is *not read*.
- Property absent: the legacy `SetCrtc` path asserts
  `scanout_state->in_fence_fd == -1` with the comment "The legacy SetCrtc API
  doesn't support fences" (line 1076 to 1077), *read from source*. Behaviour
  when the atomic plane lacks `IN_FENCE_FD` is *not read*.

### wlroots

- Tag and file: 0.20.2, `backend/drm/atomic.c`.
- IN_FENCE_FD (plane, when the fd is closed): not read.
- OUT_FENCE_PTR (whether, how, what is done with the result): not read.
- Property absent: not read.

### libliftoff

- Tag and file: v0.5.0 (shallow clone, tag object b48e8e6), `alloc.c`. A grep
  of all `*.c` and `*.h` for `IN_FENCE_FD`, `OUT_FENCE_PTR` and `sync_file`
  found `IN_FENCE_FD` only in `alloc.c` (plus tests); `OUT_FENCE_PTR` and
  `sync_file` do not occur in the library sources.
- IN_FENCE_FD: *read from source*: libliftoff itself does not set it. It is
  an ordinary layer property that the caller sets with
  `liftoff_layer_set_property` (the tests do so with the name `"IN_FENCE_FD"`).
  The only special case is in `alloc.c`, function around line 689, which says
  "We should never need a re-alloc when IN_FENCE_FD or FB_DAMAGE_CLIPS
  changes", so a changed fence value does not invalidate the previous plane
  allocation. Which plane gets it is whatever plane the layer is allocated
  to; I did not read the code that writes it into the atomic request, nor any
  closing of the fd, so those are *not read*.
- OUT_FENCE_PTR: *read from source*: not touched by the library; it is a CRTC
  property, left to the caller.
- Property absent: not read (the generic property-matching code was not
  read).

## 3. Comparison

| project | in-fence | out-fence | fallback when absent |
|---|---|---|---|
| Weston 16.0.2 | per plane, only when the plane state has a fence fd (`kms.c`) | none on the CRTC in this file; writeback connector only | legacy SetCrtc asserts no fence; atomic case not read |
| wlroots 0.20.2 | not read | not read | not read |
| libliftoff v0.5.0 | caller-set layer property; change never forces re-allocation (`alloc.c`) | not touched by the library | not read |

## 4. What this means for composition-drm

libliftoff and Weston were read (partly); wlroots is still *not read*.

- *read from source* (Weston `kms.c`): the CRTC `OUT_FENCE_PTR` is not
  requested in the file read; only the in-fence is added, and only when a
  plane state has a fence. Requesting `OUT_FENCE_PTR` is therefore not
  something every compositor does.

- *read from source* (libliftoff `alloc.c`): a plane allocator can treat the
  in-fence value as not affecting plane assignment; a per-frame new fence fd
  need not trigger re-planning. The engine's planner could do the same.

- *inferred*: the design in `sync-fences.md` §3.2 (set `IN_FENCE_FD` only
  where the plane lists it, request `OUT_FENCE_PTR` only where the CRTC lists
  it) is unchanged by this note; it neither confirms nor contradicts it.
- *inferred*: the open question of who closes the in-fence fd after commit
  and who owns the out-fence fd is still to be answered from source; a rerun
  with a working clone should read that first in each project.
- *inferred*: the fallback when a property is absent (commit without the
  fence, with a CPU-side wait or with the layer refused) should be checked in
  the same rerun, because it decides the `composition-drm` error mapping.
- *inferred*: a rerun needs a shallow `git clone --depth 1 --branch <tag>` per
  project into `$TMPDIR` to be permitted on the node, since the raw HTTP
  route is blocked by the host's bot filter.
