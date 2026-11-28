# IN_FENCE_FD and OUT_FENCE_PTR in Weston, wlroots and libliftoff

## 1. Purpose

This note is meant to record how three open-source compositor stacks drive
the atomic fence properties, so that `composition-drm` can follow practice
that already works for them (see [`../sync-fences.md`](../sync-fences.md)
§3.2). **In this revision none of the three sources could be read, so the
per-project sections are empty and say "not read"**; nothing below is a
finding about their code, and none of it is a hardware or M1 to M3 claim.

Attempt made: one file per project at a released tag, namely
`libweston/backend-drm/kms.c` of Weston 16.0.2, `backend/drm/atomic.c` of
wlroots 0.20.2, and libliftoff v0.5.0 (file to be found by grep). Tags were
taken from `git ls-remote` (inferred to be the latest release tags at that
time, 2026-11-29). The raw-file fetches for Weston, wlroots and libliftoff
returned an anti-bot "Access Denied" page instead of source from the git host
(gitlab.freedesktop.org) and the shallow `git clone` and `curl` into `$TMPDIR`
were refused by the sandbox, so no source text was obtained.

## 2. Projects

### Weston

- Tag and file: 16.0.2, `libweston/backend-drm/kms.c`.
- IN_FENCE_FD (plane, when the fd is closed): not read.
- OUT_FENCE_PTR (whether, how, what is done with the result): not read.
- Property absent: not read.

### wlroots

- Tag and file: 0.20.2, `backend/drm/atomic.c`.
- IN_FENCE_FD (plane, when the fd is closed): not read.
- OUT_FENCE_PTR (whether, how, what is done with the result): not read.
- Property absent: not read.

### libliftoff

- Tag and file: v0.5.0, file that sets IN_FENCE_FD not located (the grep could
  not be run).
- IN_FENCE_FD (plane, when the fd is closed): not read.
- OUT_FENCE_PTR (whether, how, what is done with the result): not read.
- Property absent: not read.

## 3. Comparison

| project | in-fence | out-fence | fallback when absent |
|---|---|---|---|
| Weston 16.0.2 | not read | not read | not read |
| wlroots 0.20.2 | not read | not read | not read |
| libliftoff v0.5.0 | not read | not read | not read |

## 4. What this means for composition-drm

No bullet below comes from the three sources, so none is tagged *read from
source*.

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
