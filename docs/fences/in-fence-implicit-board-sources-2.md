# vc4 (BCM2711, BCM2712) and mainline VOP2: implicit fences in prepare_fb on the Raspberry Pi 5, reTerminal and NanoPC-T6 kernels, read from source

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Date: 2026-12-12. Scope: what the in-fence, implicit-sync and out-fence runs of
plan #424 on three boards can expect of their kernels, so each run has a stated
expectation before it starts. **Nothing here was run.** No board was used and
no kernel was booted. Each statement below is read from source, inferred, or
not measured; the board runs are the arbiter and no board result is claimed
here. This page is portability context only: no M1, M2 or M3 claim.

It builds on, and does not repeat:
[in-fence-board-sources.md](in-fence-board-sources.md) (the core wait sits in
`commit_tail` ahead of a driver's tail, which reverses
[vc4-source.md](vc4-source.md)),
[implicit-sync-prepare-fb-source.md](implicit-sync-prepare-fb-source.md)
(`IMPORT_SYNC_FILE`, the usage rule in `drm_gem_plane_helper_prepare_fb` and
Rockchip VOP2 at v6.12),
[rk3588-vop2-source.md](rk3588-vop2-source.md),
[drm-gem-atomic-helper.md](drm-gem-atomic-helper.md) and
[implicit-sync.md](implicit-sync.md). What those pages say about the helper's
usage rule and about `IMPORT_SYNC_FILE` is taken as given; this page only adds
the vc4 half and re-reads the lines at the kernel trees of these boards.

Tags: **read from source (tree, file:line)**, **inferred** (follows from the
reads, is not in the text read), **not measured** (no merged record has it).
Directory prefixes are `drivers/gpu/drm/` (shown as `drm/`) and
`drivers/dma-buf/` unless a path says otherwise.

## Boards and kernels

Kernel strings are from the merged board pages, observed on 2026-12-12:

| Board | SoC, display driver | Kernel | Page |
| --- | --- | --- | --- |
| Raspberry Pi 5 | BCM2712, `vc4` (compatible `brcm,bcm2712-vc6`, gen 6) | `6.18.50+rpt-rpi-2712` | [out-fence-rpi5-2026-12-12.md](out-fence-rpi5-2026-12-12.md) |
| reTerminal (CM4) | BCM2711, `vc4` (compatible `brcm,bcm2711-vc5`, gen 5) | `6.12.47+rpt-rpi-v8` | `board-regression-reterminal-2026-12-12.md` |
| NanoPC-T6 | RK3588, mainline `rockchip` DRM, VOP2 | `6.18.55-current-rockchip64` (Armbian) | [out-fence-nanopc-t6-2026-12-12.md](out-fence-nanopc-t6-2026-12-12.md) |

The compatible strings and gen values are read from source in the trees below
(rpi-6.12.y `vc4_drv.c:500, 502`; rpi-6.18.y `vc4_drv.c:528, 530`). That the
two Raspberry Pi boards bind the KMS `vc4` driver rather than the firmware KMS
variant is **inferred** from the page names and is settled by the `fence-caps`
output of each run (driver name). `vc4_firmware_kms.c` sets
`.prepare_fb = drm_gem_plane_helper_prepare_fb` too (read from source
(rpi-6.18.y, `drm/vc4/vc4_firmware_kms.c:824`; the same line in rpi-6.12.y)),
so the plane-level answer would be the same there; its commit path was not
read.

## Pins

Shallow clones made on 2026-12-12 into the project's dependency cache; line
numbers are of those checkouts.

| Tree | Ref | Commit | Makefile version |
| --- | --- | --- | --- |
| raspberrypi/linux | branch `rpi-6.12.y` | `02212865b4a1d97d139e83643b9c740ff1784458` (tip on 2026-12-12; commit date 2026-12-08) | 6.12.121 |
| raspberrypi/linux | branch `rpi-6.18.y` | `7b0090ac2e6ef164e94320a1a8e1617f542510f7` (tip on 2026-12-12; commit date 2026-12-11) | 6.18.67 |
| torvalds/linux | tag `v6.18` | `7d0a66e4bb9081d75c82ec4957c50034cb0ea449` (peeled; tag object `f7b88edb52c8dd01b7e576390d658ae6eef0e134`) | 6.18 |

The board kernels are older point releases than the branch tips (6.12.47 on the
reTerminal against 6.12.121, 6.18.50 on the Pi 5 against 6.18.67), and the
NanoPC-T6 runs an Armbian 6.18.55 build against plain `v6.18`. Armbian carries
its own patches to the Rockchip stack; they were **not read**. That the read
lines also hold on the running kernels is therefore **inferred**; history
between the board's point release and the tip was not read. The `fence-caps`
output and the page's own run settle which of these matter.

Files read, only the passages cited: `drm/drm_atomic_helper.c`,
`drm/drm_gem_atomic_helper.c`, `drm/drm_atomic_uapi.c`,
`drm/drm_gem_dma_helper.c`, `drm/vc4/vc4_plane.c`, `drm/vc4/vc4_kms.c`,
`drm/vc4/vc4_drv.c`, `drm/vc4/vc4_bo.c`, `drm/vc4/vc4_crtc.c`,
`drm/rockchip/rockchip_drm_vop2.c`, `drm/rockchip/rockchip_drm_fb.c`,
`drm/rockchip/rockchip_drm_gem.c`, `drm/rockchip/rockchip_drm_drv.c`,
`dma-buf/dma-buf.c`. Other files were searched with `grep`, not read.

## 1. Correction to an earlier note: BCM2711 and BCM2712 do take the core default

[in-fence-board-sources.md](in-fence-board-sources.md) quotes vc4-source.md's
"BCM2711 (gen 5) has no `prepare_fb`, so no implicit fence is collected
either". The first half is right and the conclusion does not follow, because
`prepare_fb` being absent means the core fills in the GEM default. Read below.
Those pages were not edited.

| Statement | Tag |
| --- | --- |
| `vc4_plane_helper_funcs` (gen 4, the Pi 3 and earlier VC4) sets `.prepare_fb = vc4_prepare_fb` and `.cleanup_fb`; `vc4_prepare_fb` calls `drm_gem_plane_helper_prepare_fb` and then takes a BO use count. | read from source (rpi-6.12.y, vc4_plane.c:2609-2625, 2639-2644; rpi-6.18.y, vc4_plane.c:2715-2731, 2745-2750) |
| `vc5_plane_helper_funcs` sets `atomic_check`, `atomic_update`, `atomic_async_check` and `atomic_async_update` only: no `prepare_fb`, no `cleanup_fb`. | read from source (rpi-6.12.y, vc4_plane.c:2647-2652; rpi-6.18.y, vc4_plane.c:2753-2758) |
| A plane of a device with `vc4->gen >= VC4_GEN_5` gets the `vc5_` table, older ones the `vc4_` table. BCM2711 is `VC4_GEN_5` and BCM2712 `VC4_GEN_6_C`, so both take the `vc5_` table. | read from source (rpi-6.12.y, vc4_plane.c:2772-2775; rpi-6.18.y, vc4_plane.c:2886-2889; vc4_drv.c as in "Boards") |
| `vc5_drm_driver` (the driver struct for these two) declares `DRIVER_MODESET \| DRIVER_ATOMIC \| DRIVER_GEM`. | read from source (rpi-6.12.y, vc4_drv.c:244-246; rpi-6.18.y, vc4_drv.c:246-248) |
| `drm_atomic_helper_prepare_planes`: no `prepare_fb` and `DRIVER_GEM` set: it calls `drm_gem_plane_helper_prepare_fb(plane, new_plane_state)` itself. | read from source (rpi-6.12.y, drm_atomic_helper.c:2619-2632; rpi-6.18.y, drm_atomic_helper.c:2827-2840; v6.18, drm_atomic_helper.c:2759-2772) |
| So on BCM2711 and BCM2712 the dma-buf's implicit fences reach `plane_state->fence` through the core default, not through a vc4 function. | inferred from the four rows above |
| `drm_gem_plane_helper_prepare_fb` is the same at the three pins: `usage = fence ? DMA_RESV_USAGE_KERNEL : DMA_RESV_USAGE_WRITE;`, a `dma_resv_get_singleton` per plane, a `dma_fence_chain_init` when both an explicit and an implicit fence exist, and `state->fence = fence`. | read from source (rpi-6.12.y, drm_gem_atomic_helper.c:159, 170, 182, 191; rpi-6.18.y, :160, 171, 183, 192; v6.18, :160, 171, 183, 192) |
| The explicit fence comes from the `IN_FENCE_FD` handler, which refuses a second set and stores `sync_file_get_fence(val)` in `state->fence`. | read from source (rpi-6.12.y, drm_atomic_uapi.c:487-494; rpi-6.18.y, :493-500; v6.18, :489-496) |

The vc4 gen-4 `vc4_prepare_fb` is irrelevant to these boards (neither board is
gen 4); it is listed so the older reading is not repeated.

## 2. The GEM object and its dma-buf share one reservation object

The harness exports a dumb buffer with PRIME and imports a fence into the
dma-buf (implicit_sync.rs, run through `DMA_BUF_IOCTL_IMPORT_SYNC_FILE`). For
the helper to see that fence, the dma-buf's `resv` must be the GEM object's.

| Statement | Tag |
| --- | --- |
| gen 5 and gen 6 dumb create is `vc5_dumb_create`, which ends in `drm_gem_dma_dumb_create_internal`. `vc5_drm_driver` has no `gem_create_object`; `vc4_create_object` (the gen-4 hook) returns `-ENODEV` for `gen > VC4_GEN_4`. | read from source (rpi-6.18.y, vc4_drv.c:80-91, 255-256; vc4_bo.c:396-402; rpi-6.12.y, vc4_drv.c:79-90, 252) |
| With no driver hook the GEM DMA helper sets `drm_gem_dma_default_funcs`, which has no `.export`, so PRIME export takes the core `drm_gem_prime_export` branch. (`vc4_prime_export` is in the gen-4 `vc4_gem_object_funcs` only.) | read from source (rpi-6.18.y, drm_gem_dma_helper.c:48-55, 77-90; vc4_bo.c:768) |
| `drm_gem_object_init` sets `obj->resv = &obj->_resv` when none was given; `drm_gem_prime_export` builds the dma-buf with `.resv = obj->resv` (read at v6.12 in implicit-sync-prepare-fb-source.md §4). | read from source (rpi-6.18.y, drm_gem.c:191-193; v6.12 drm_prime.c:906-914 from the earlier page) |
| Rockchip: `rockchip_gem_object_funcs` has no `.export` and the driver's `dumb_create` is `rockchip_gem_dumb_create`; same reasoning as v6.12. | read from source (v6.18, rockchip_drm_drv.c:231; rockchip_drm_gem.c:273-296) |
| `IMPORT_SYNC_FILE` stores the fence with usage `WRITE` when `DMA_BUF_SYNC_WRITE` is set, else `READ`, at the same lines on all three trees. | read from source (rpi-6.12.y, dma-buf.c:431; rpi-6.18.y, dma-buf.c:490; v6.18, dma-buf.c:490) |
| Hence for all three boards an imported `WRITE` fence is on the same `resv` the helper reads, provided the framebuffer is made from that GEM object. | inferred; a re-imported handle was not checked (see implicit-sync-prepare-fb-source.md §4) |

vc4 also has its own `dma_resv` use outside the atomic path: the legacy async
page-flip handler reads `dma_resv_get_singleton(..., DMA_RESV_USAGE_READ, ...)`
for its own callback (rpi-6.12.y, vc4_crtc.c:992; rpi-6.18.y, vc4_crtc.c:1017).
That is a different usage class (`READ`, which includes `WRITE` fences) and only
the async flip (`DMA_ASYNC`) path. Whether the harness ever asks for an async
flip was not checked beyond finding no `async` in `implicit_sync.rs` and
`fences.rs`, so the runs are **inferred** to stay on the ordinary path.

## 3. Which commit tail waits

| Statement | Tag |
| --- | --- |
| A blocking `drm_atomic_helper_commit` calls `prepare_planes`, then `drm_atomic_helper_wait_for_fences(dev, state, true)` (interruptible) before the point of no return. | read from source (rpi-6.12.y, drm_atomic_helper.c:2055-2060; rpi-6.18.y, :2263-2268; v6.18, :2189-2194) |
| `commit_tail` calls `drm_atomic_helper_wait_for_fences(..., false)` and `wait_for_dependencies`, then the driver's `atomic_commit_tail` if there is one. A nonblocking commit waits here, in the commit worker. | read from source (rpi-6.12.y, drm_atomic_helper.c:1821, 1845; rpi-6.18.y, :2029, 2053; v6.18, :1955, 1979, 1992-1995) |
| `drm_atomic_helper_wait_for_fences` does `dma_fence_wait` on each plane's `new_plane_state->fence`. | read from source (rpi-6.12.y, :1630-1661; rpi-6.18.y, :1838-1869; v6.18, :1757-1788) |
| vc4: `vc4_mode_config_helpers` installs `vc4_atomic_commit_tail` (and a `commit_setup`); both `vc4_mode_funcs` and `vc5_mode_funcs` use `drm_atomic_helper_commit`; the vc5 table is picked when `gen > VC4_GEN_4`. The tail file has no `fence` word (a `grep fence` of `vc4_kms.c` in rpi-6.18.y finds none; rpi-6.12.y not grepped). | read from source (rpi-6.12.y, vc4_kms.c:388, 1129, 1134, 1140; rpi-6.18.y, vc4_kms.c:422, 1159-1160, 1163-1171, 1212) |
| So on the two Raspberry Pi boards the wait is the core's, ahead of `vc4_atomic_commit_tail`; the vc4 tail only programs the HVS after that wait returns (it calls `commit_planes`, `commit_hw_done`, `wait_for_flip_done`). | inferred; the tail body was read only at the lines that name those calls (rpi-6.18.y, vc4_kms.c:519-528) |
| Rockchip: `.atomic_commit = drm_atomic_helper_commit`, `.atomic_commit_tail = drm_atomic_helper_commit_tail_rpm`; the words `fence` and `dma_resv` do not occur in `rockchip_drm_vop2.c`, `rockchip_drm_fb.c` or `rockchip_drm_gem.c` at v6.18. | read from source (v6.18, rockchip_drm_fb.c:27-29, 63-66; `grep -c` of the three files gives 0) |
| `vop2_plane_helper_funcs` has `atomic_check`, `atomic_update` and `atomic_disable` only; no `prepare_fb`, so VOP2 takes the same core default as the vc4 gen 5 and 6 planes, with `DRIVER_GEM` set. | read from source (v6.18, rockchip_drm_vop2.c:1404-1408, 2293; rockchip_drm_drv.c:230; drm_atomic_helper.c:2759-2772) |

That makes the three boards the same case at the plane level: no driver
`prepare_fb`, the core default builds `plane_state->fence`, and the core's wait
in the ioctl (blocking) or in `commit_tail` (nonblocking) gates the flip.
(inferred from the rows above). A second nonblocking commit queued behind a
held one gets `-EBUSY`, and a blocking commit with an unsignalled fence blocks
in the ioctl; both were recorded in in-fence-board-sources.md and are not
repeated.

## 4. The override

`drm_gem_plane_helper_prepare_fb` sets `usage = KERNEL` when `state->fence` is
already an `IN_FENCE_FD` fence, so the implicit `WRITE` fence is not collected
and the explicit fence replaces it (same lines as §1; the reasoning is in
implicit-sync-prepare-fb-source.md §2 and is not repeated). Because the helper
is the one all three boards run, the override is the same on all three:
(inferred). No vc4 or Rockchip code was found that reads `IN_FENCE_FD` or
`dma_resv` on the atomic path other than through this helper (read from source
as in §3 for Rockchip; for vc4 only the async page flip in §2 and the helper
call in the gen-4 `vc4_prepare_fb`).

## 5. Expected verdicts

All cells are **inferred** from §1 to §4, **not measured**; the board run is the
arbiter. The scenarios are `fence-hold` and `fence-signal` of `fences`
([in-fence-board-sources.md](in-fence-board-sources.md), F1 and F2) and
`implicit-hold` and `implicit-override` of `drm-harness implicit`
(`tools/drm-harness/src/implicit_sync.rs`, judged by `fence_judge.rs`).

| Scenario | Pi 5, 6.18.50 (vc4 gen 6) | reTerminal, 6.12.47 (vc4 gen 5) | NanoPC-T6, 6.18.55 (VOP2) | If `sw_sync` is absent |
| --- | --- | --- | --- | --- |
| `fence-hold` (F1, `IN_FENCE_FD` unsignalled) | PASS expected: core wait, §3 | PASS expected | PASS expected | BLOCKED `no fence source` |
| `fence-signal` (F2, B presented after the signal) | PASS expected | PASS expected | PASS expected | BLOCKED `no fence source` |
| `implicit-hold` (WRITE import, no `IN_FENCE_FD`, flip held) | PASS expected: `prepare_fb` default collects `WRITE`, §1 and §2 | PASS expected | PASS expected | BLOCKED `no fence source` |
| `implicit-override` (signalled `IN_FENCE_FD` plus unsignalled WRITE fence, B latches without waiting) | PASS expected: `KERNEL` usage skips `WRITE`, §4 | PASS expected | PASS expected | BLOCKED `no fence source` |
| `implicit` with `DMA_BUF_IOCTL_IMPORT_SYNC_FILE` missing (`ENOTTY`) | not expected: the ioctl is in all three trees at the lines of §2 | same | same | harness reports BLOCKED `no DMA_BUF_IOCTL_IMPORT_SYNC_FILE` |

The "sw_sync absent" column is the harness rule, read from source in
`tools/drm-harness/src/implicit_sync.rs` (the `blocked_by_source` test expects
`Blocked("no fence source")` without a source) and in the design of the
in-fence check. Whether `CONFIG_SW_SYNC` is built on these three kernels is
**not read** on this page: the Armbian and Raspberry Pi defconfig reading in
in-fence-board-sources.md covers the NanoPC-T6 and the Pi 4 only, and the Pi 5
and reTerminal kernels' config was not looked at. Each run records `sw_sync`
and debugfs itself.

What the source cannot decide, and so what a surprising result would mean:

- PASS on `implicit-hold` does not say the previous buffers stay unreleased
  while the flip is held; the harness checks that separately (`a_released` in
  `judge_implicit_hold`), and neither driver's release path was read. Not read.
- A FAIL of `implicit-hold` on vc4 (B latches while the fence is unsignalled)
  would contradict §1 to §3 and point to something this page did not read:
  the firmware KMS driver, a downstream patch outside the read passages, or an
  import done with `DMA_BUF_SYNC_READ`. A FAIL on the Rockchip board would
  point at an Armbian patch.
- A FAIL of `implicit-override` (B waits for the implicit fence) would mean the
  explicit-over-implicit rule is not in the running kernel's helper; the three
  pins agree, so the running build would differ from them.

## Not verified

- Nothing was run; no sync_file import, commit wait or override was seen on any
  board. Every verdict above is a source reading.
- The board kernels are older point releases than the pinned trees (and the
  Armbian patches were not read), so equality at the cited lines is inferred.
- The firmware KMS path, `vc4_atomic_commit_tail`'s body beyond the lines
  cited, VOP2 `atomic_update`, and release of the previous framebuffer.
- Whether `CONFIG_SW_SYNC` and debugfs exist on the Pi 5 and reTerminal
  kernels.
- The out-fence's kernel signal time (`t_fence_kernel_ns`) is not in the scope
  of this read: not measured.
