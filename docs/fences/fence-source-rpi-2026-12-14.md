# Fence sources on the stock RPi5 and RPi4 kernels, surveyed 2026-12-14

Question: without rebuilding the kernel or changing its config, which
userspace-controlled fence can `drm-harness` use on the Raspberry Pi 5 and
Raspberry Pi 4 Pi OS kernels, where `sw_sync` is missing and F1, F2, F3a and F4
are BLOCKED `no fence source`
([RPi5 2026-12-12](in-fence-rpi5-2026-12-12.md),
[RPi4 2026-12-12](in-fence-rpi4-2026-12-12.md))?

This page is a survey. Board facts come from read-only ssh looks dated
2026-12-14 (the plan date; the board clocks read one day later, 2026-12-15).
No module was loaded and no `drm-harness` run was made. No timing was
taken (all timings: not measured). Hosts, addresses, users and serials are
left out on purpose. It makes no M1, M2 or M3 claim.

Tags: **observed (date)** was seen on the board; **read from source** names the
kernel source read; **inferred** is a conclusion that was not seen to happen.

## Board facts

| Fact | RPi5 (BCM2712, 6.18 Pi OS kernel) | RPi4 (BCM2711, Pi OS kernel) |
| --- | --- | --- |
| `CONFIG_SW_SYNC` | `# CONFIG_SW_SYNC is not set`, observed 2026-12-14 (2026-12-12 page: no `sync/` under debugfs) | `# CONFIG_SW_SYNC is not set`, observed 2026-12-14 (same as 2026-12-12) |
| `CONFIG_DRM_VGEM` | not set (no `vgem` in the running config), observed 2026-12-14 | `# CONFIG_DRM_VGEM is not set`, observed 2026-12-14 |
| vgem module shipped / loaded | not shipped, not loaded, observed 2026-12-14 | not shipped, not loaded, observed 2026-12-14 (`modinfo` is missing from the ssh PATH on this board; the `/sbin/modinfo` and `find` lookups were used) |
| v3d | `card0` is the `v3d` render driver, `vc4` is the display card; observed 2026-12-12 (not re-checked 2026-12-14) | the same split (`card0` `v3d`, `vc4` display card), observed 2026-12-12 |
| `lsmod` before / after the survey not recorded in the handoff; nothing was loaded | identical (same digest before and after), observed 2026-12-14 |
| `CONFIG_SYNC_FILE` | `y`, observed 2026-12-12 | `y`, observed 2026-12-12 |

The vgem and `SW_SYNC` rows are from the running kernel's own config and module
tree. Nothing was changed on either board, so both are left as found.

## Source read

Kernel source: the Raspberry Pi kernel tree, branches `rpi-6.18.y` and
`rpi-6.12.y`, read from source as recorded in
[vgem-fence-source.md](vgem-fence-source.md) (fetched 2026-12-13):

- vgem fence ioctls: `DRM_VGEM_FENCE_ATTACH` and `DRM_VGEM_FENCE_SIGNAL`
  (`vgem_fence.c`, `vgem_drm.h`); a held fence auto-signals after 10 s.
- `DMA_BUF_IOCTL_EXPORT_SYNC_FILE` in `drivers/dma-buf/dma-buf.c`, compiled in
  because `CONFIG_DRM` selects `SYNC_FILE`; see also
  [dma-buf-export-sync-file-source.md](dma-buf-export-sync-file-source.md).
- v3d job fences: `v3d_submit.c`, `v3d_sched.c`, see
  [v3d-source.md](v3d-source.md) and section 6 of the vgem page.
- `CONFIG_SW_SYNC` is a `bool` that depends on `DEBUG_FS` and `SYNC_FILE`
  (`drivers/dma-buf/Kconfig`); it cannot be loaded as a module.

## Verdict per candidate

| Candidate | Source says | Board fact | Usable without a config change? |
| --- | --- | --- | --- |
| `sw_sync` | needs `CONFIG_SW_SYNC=y`, a rebuild | not set on both boards, observed 2026-12-14 | **No** on both boards. |
| vgem attach/signal + `DMA_BUF_IOCTL_EXPORT_SYNC_FILE` | a userspace-held fence on a dma-buf, released at will; the export ioctl is compiled in | `CONFIG_DRM_VGEM` not set and no vgem module shipped on either board, observed 2026-12-14 | **No** on both boards. The source mechanism is sound (read from source), but there is no `vgem.ko` to load. |
| v3d job fence | a job fence is the scheduler's finished fence; no ioctl signals it, CPU jobs return no fence, and the submit path takes waits only from syncobjs (inferred: no release-at-will hold) | v3d is present on both boards (observed 2026-12-12) | **No**: not a userspace-controlled hold, and needs a GPU command stack. |
| DRM syncobj to sync_file | export of an empty or unsubmitted syncobj point fails with `-EINVAL` (read from source) | not board-dependent | **No**: no unsignalled fence to start from. |

## Harness and guard

The harness's vgem source is `--fence-source vgem`, next to `sw_sync`, behind
the `FenceSource` trait. `scripts/vgem-module-guard.sh` loads vgem only when it
is absent and shipped, unloads it again, and proves the module list is as
found. On the RPi5 and the RPi4 it has nothing to load.

## Result

On the RPi5 and the RPi4 `BLOCKED 'no fence source'` stays for F1, F2, F3a, F4
and the implicit hold: the stock kernels have no `sw_sync` and no vgem module,
and the remaining candidates are not userspace-controlled holds. A fence source
there needs a kernel rebuild or config change (`CONFIG_SW_SYNC=y` or
`CONFIG_DRM_VGEM=m`), which this goal excludes. `--fence-source vgem` stays
useful only on a kernel that ships `vgem.ko`.
