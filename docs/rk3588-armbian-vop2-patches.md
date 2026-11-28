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

## Result: the sources could not be obtained here

The board's kernel is `6.18.55-current-rockchip64 #1 SMP PREEMPT` (Armbian,
aarch64), observed 2026-11-28 (`docs/observed/rk3588-topology.md`). The
planned single attempt was a shallow, sparse clone of the `armbian/build`
repository (no ref pinned, because nothing was fetched) into the project
dependency cache, checking out only `patch/kernel/archive/rockchip64-6.18`.

On 2026-11-29 the harness refused that clone command as a permission
denial. It was not run and no network traffic took place. As the item
instructs, no other way of fetching was tried (no `curl`, no archive
download, no `gh`). The dependency cache has no earlier `armbian-build`
checkout to reuse (inferred: its listing on 2026-11-29 has no entry of
that name).

Consequences:

- No patch file name is listed and no `armbian/build` commit hash is
  cited: there is none to cite. Nothing on this page is "read from source".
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

On a node where the clone is permitted:

1. Shallow, sparse clone of `armbian/build`, then
   `git sparse-checkout set patch/kernel/archive/rockchip64-6.18` (or the
   nearest `rockchip64-*` directory), and record `git rev-parse HEAD`.
2. `grep -l -E 'vop2|rockchip_drm|display-subsystem|vop@'` over that
   directory; list the files by name, one line each, with the hash.
3. Judge each against plane count, formats, zpos, scaling, rotation and
   flip timing, and tag the judgements.
