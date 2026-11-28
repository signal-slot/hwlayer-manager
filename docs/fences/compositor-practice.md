# IN_FENCE_FD and OUT_FENCE_PTR in Weston, wlroots and libliftoff

## 1. Purpose

This note is meant to record how three open-source compositor stacks drive
the atomic fence properties, so that `composition-drm` can follow practice
that already works for them (see [`../sync-fences.md`](../sync-fences.md)
§3.2). **All three were read, each only around its fence code; unread details say
"not read"**; none of it is a hardware or M1 to M3 claim.

Attempt made: one file per project at a released tag, namely
`libweston/backend-drm/kms.c` of Weston 16.0.2, `backend/drm/atomic.c` of
wlroots 0.20.2, and libliftoff v0.5.0 (file to be found by grep). Tags were
taken from `git ls-remote` (inferred to be the latest release tags at that
time, 2026-11-29). The raw-file fetches for Weston, wlroots and libliftoff
returned an anti-bot "Access Denied" page from the git host
(gitlab.freedesktop.org). The shallow `git clone` of libliftoff into `$TMPDIR`
later succeeded, and the Weston `kms.c` download succeeded with
`--create-dirs`, and so did the wlroots `atomic.c` download.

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

- Tag and file: 0.20.2, `backend/drm/atomic.c` (raw file, read).
- IN_FENCE_FD: *read from source*: when the commit state has a
  `wait_timeline`, the connector commit exports a sync_file from the
  timeline point (`wlr_drm_syncobj_timeline_export_sync_file`, lines 365 to
  368) and returns false (commit refused) if the export fails. The fd is kept
  as `primary_in_fence_fd` (line 399) and, if `>= 0`, added with
  `set_plane_in_fence_fd(atom, crtc->primary, ...)` (lines 535 to 536), so
  only the CRTC's primary plane gets it. The fd is closed in
  `drm_atomic_connector_apply_commit` (lines 423 to 425) and in
  `drm_atomic_connector_rollback_commit` (lines 440 to 442).
- OUT_FENCE_PTR: *read from source*: no match in this file; no CRTC
  `OUT_FENCE_PTR` is requested here.
- Property absent: *read from source*: `set_plane_in_fence_fd` logs "Plane %u
  is missing the IN_FENCE_FD property" at error level and sets
  `atom->failed = true` (lines 484 to 489), so the atomic commit fails and
  there is no CPU-side fallback in this file.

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
| wlroots 0.20.2 | primary plane only, from the commit's wait timeline exported as sync_file; fd closed on apply or rollback (`atomic.c`) | none in this file | commit fails (`atom->failed`), logged as error |
| libliftoff v0.5.0 | caller-set layer property; change never forces re-allocation (`alloc.c`) | not touched by the library | not read |

## 4. What this means for composition-drm

All three files were read only around their fence code (grep hits).

- *read from source* (wlroots `atomic.c`): the in-fence fd is owned by the
  per-commit state and closed in both the apply and the rollback function,
  so `composition-drm` can close its copy once the commit outcome is known,
  on success and on failure.
- *read from source* (wlroots `atomic.c`, Weston `kms.c`): wlroots fails the
  commit when a plane lacks `IN_FENCE_FD`, which fits reporting a backend
  error rather than scanning out an unready buffer; Weston adds the property
  only when a plane state carries a fence, so an unfenced commit carries no
  fence property.
- *read from source* (Weston `kms.c`, wlroots `atomic.c`): neither file
  requests a CRTC `OUT_FENCE_PTR` (Weston uses only the writeback
  connector's out-fence), so it can stay optional in `composition-drm`.
- *read from source* (libliftoff `alloc.c`): a changed in-fence value does
  not invalidate the previous plane allocation, so the planner need not
  re-plan only because a fence changed.
- *inferred*: the §3.2 design in [`../sync-fences.md`](../sync-fences.md)
  (only where the plane or CRTC lists the property) is consistent with these
  three; who closes an out-fence fd, and Weston's and libliftoff's behaviour
  for a plane lacking the property, remain *not read*.
