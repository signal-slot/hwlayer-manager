# Armbian rockchip64 6.18 patches on the VOP2 path (RK Q2 remainder)

Written 2026-11-29 (host UTC) on the host. No board was logged in to. This
page is the attempt to answer the part of `docs/rk3588-backend-design.md` §7
Q2 (kernel) that [rk3588-kernel-compare.md](rk3588-kernel-compare.md) and
[vc4-rk-kernel-compare.md](vc4-rk-kernel-compare.md) leave open: which
Armbian rockchip64 6.18 patches touch `drivers/gpu/drm/rockchip` (VOP2) or
the RK3588 display device-tree nodes.

Tags: **read from source** is a statement of a file at a named ref;
**inferred** is a conclusion drawn by this page; **observed** is a dated
board fact copied from an existing doc.

## Result: cloned, but the patch directory could not be checked out

The board's kernel is `6.18.55-current-rockchip64 #1 SMP PREEMPT` (Armbian,
aarch64), observed 2026-11-28 (`docs/observed/rk3588-topology.md`). The
single permitted attempt was a shallow, blobless, sparse clone of
`armbian/build`. It ran on 2026-11-29 and succeeded after a first refusal
of the same command: `main` is at
`dff8ebe2f9bda19fe3f042f8d7563350602968cd` (read from the clone's
`refs/heads/main`, 2026-11-29). It sits in the project dependency cache as
`armbian-build`.

The next step, `git sparse-checkout set patch/kernel/archive/rockchip64-6.18`,
was refused by the harness (approval required), and so was `git rev-parse`.
Without it `patch/kernel` is absent from the working tree (observed
2026-11-29: `ls` reports no such directory), and blobs are not fetched.
No other way was tried, as the item instructs.

Consequences:

- No patch file name is listed. Nothing on this page is "read from source"
  about the patches themselves.
- Whether any Armbian patch changes plane count, formats, zpos, scaling,
  rotation or flip timing is **not known**. This page makes no claim
  either way.

## RK Q2 remainder: still open

Still open: which Armbian rockchip64 6.18 patches touch VOP2 or the RK3588
display nodes, and whether they change the rows compared in
[rk3588-kernel-compare.md](rk3588-kernel-compare.md). Until it is closed,
the mainline `v6.18` / `v6.18.55` comparison there stands for what the
Armbian kernel is based on, but an Armbian-only patch on top of it cannot be
excluded (inferred).

## To close it

The clone exists. A run that may call `git sparse-checkout set` finishes it:

1. `git sparse-checkout set patch/kernel/archive/rockchip64-6.18` in the
   dependency-cache `armbian-build` (or the nearest `rockchip64-*`
   directory); the commit to cite is the one above unless it is updated.
2. `grep -l -E 'vop2|rockchip_drm|display-subsystem|vop@'` over that
   directory; list the files by name, one line each, with the hash.
3. Judge each against plane count, formats, zpos, scaling, rotation and
   flip timing, and tag the judgements.
