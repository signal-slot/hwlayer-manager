# RK3572 display path and Forlinx OK3572-C kernel config, read from source

Date: 2026-12-12. Scope: a desk study for the first session on the farm's
Forlinx OK3572-C (SoC RK3572, Mali GPU). Nothing here was observed on a board,
no board was touched, and no M1-M3 milestone is claimed. The first read-only
session compares its findings with this note.

Tags: **read from source** (file and commit named), **inferred**,
**unknown**. Every row and bullet carries one. Style follows
[rk3588-vendor-vop2-source.md](rk3588-vendor-vop2-source.md),
[rk3588-vop2-limits-source.md](rk3588-vop2-limits-source.md) and
[fences/in-fence-board-sources.md](fences/in-fence-board-sources.md).

## Pins

Files were fetched into the task's `$TMPDIR` on 2026-12-12 (shallow,
blob-filtered `git clone` of the branches below; nothing is committed here).
"VREG" = `drivers/gpu/drm/rockchip/rockchip_vop2_reg.c`, "VV2" =
`rockchip_drm_vop2.c`, both of the `develop-6.12` pin unless stated.

| Tree | Ref | Commit | Used for |
| --- | --- | --- | --- |
| rockchip-linux/kernel | branch `develop-6.12` (Makefile 6.12.69, commit date 2026-06-29) | `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2` | Q1 (VREG, VV2, `rk3572.dtsi`), Q3 (`arch/arm64/configs/*`, Kconfig, `drivers/dma-buf`), Q4 (`rockchip_drm_drv.c`, `rockchip_drm_fb.c`, `drivers/gpu/drm/*.c`) |
| rockchip-linux/kernel | branch `develop-6.1` (Makefile 6.1.172, commit date 2026-07-29) | `77168c8d5ab82399f65a80e9f807b50ba37cf483` (the same pin as `rk3588-vendor-vop2-source.md`) | Q1 only: confirms `rk3572_vop` and `rockchip,rk3572-vop` exist there too |
| rockchip-linux/kernel | branch `develop-6.6` | `1ba51b059f25533c5529b7f68186190b47d6a7b3` | Q1 only: `git grep -i rk3572` finds nothing |
| torvalds/linux | tag `v6.18` | `7d0a66e4bb9081d75c82ec4957c50034cb0ea449` (peeled; tag object `f7b88edb52c8dd01b7e576390d658ae6eef0e134`, both re-resolved with `git ls-remote` on 2026-12-12) | Q1 comparison (`rockchip_vop2_reg.c` fetched by raw URL) |
| torvalds/linux | `HEAD` of the default branch on 2026-12-12 | `c7e6e95444f8ce006354c276220cbcf1948d086a` | Q1: `rockchip_vop2_reg.c` raw fetch, no `rk3572` hit |
| Forlinx documentation | `docs.forlinx.net/rockchip/ok3572-c/`, "Linux 6.12.58 User's Manual V1.0" and "User's Compilation Manual V1.0" (revision dated 2026-06-16) | none (web pages, read 2026-12-12; the user-manual fetch covered only the first 100000 of 157810 characters) | Q2 |

Neither the Forlinx source tarball nor a Forlinx kernel repository was read:
see Q2. Line numbers below are counted on the `develop-6.12` copies.

## Q1. Which display controller, which DRM driver, which planes?

### The controller and the driver

- **Read from source** (`arch/arm64/boot/dts/rockchip/rk3572.dtsi`, `470f9dcc`,
  node `vop: vop@27500000`, line 2947): `compatible = "rockchip,rk3572-vop"`,
  three interrupts named `vop-sys`, `vop-vp0`, `vop-vp1`, clocks `dclk_vp0`
  and `dclk_vp1`, ports `vp0` and `vp1`. Two video ports, no third.
- **Read from source** (VREG line 7557): `{ .compatible = "rockchip,rk3572-vop",
  .data = &rk3572_vop }` in the VOP2 match table, so the node is bound by the
  **VOP2** driver `rockchip_drm_vop2.c` + `rockchip_vop2_reg.c`
  (`drivers/gpu/drm/rockchip/Makefile` lines 15-16: those objects are built
  under `CONFIG_ROCKCHIP_VOP2`; `Kconfig` line 60: `ROCKCHIP_VOP2` depends on
  `CPU_RK3572` among others). The same pair of facts holds on `develop-6.1`
  (`rk3572_vop` at VREG line 7444, match line 7541).
- **Read from source** (VREG 7460-7480): `rk3572_vop`: `.version =
  VOP_VERSION_RK3572`, `.nr_vps = 2`, `.nr_mixers = 5`, `.nr_layers = 5`,
  `.nr_gammas = 2`, `.esmart_lb_mode = VOP3_ESMART_4K_4K_2K_2K_MODE`, a `.wb`
  entry (writeback), `win_size = ARRAY_SIZE(rk3572_vop_win_data)`.
- **Read from source**: it is a VOP3-class variant of the vendor VOP2 driver,
  not RK3588's. It reuses the RK3576 tables (`formats_for_rk3576_cluster`,
  `rk3576_esmart_lb_mode_map`, `RK3576`-style layer-mix registers, VREG 78 and
  7460s) (read from source) and adds RK3572-only logic in VV2 behind `VOP_VERSION_RK3572`
  (version macro in `rockchip_drm_vop.h` line 56:
  `VOP2_VERSION(0x50, 0x20, 0x9372)`). **Inferred**: "RK3576-family VOP, trimmed
  to two ports, plus an Msmart window class".
- **Read from source** (`rk3572.dtsi` line 2542; `rockchip_vop_reg.c` line 2600;
  `rockchip_drm_vop.h` line 35): a second, separate display block
  `vopl: vop@27100000`, `compatible = "rockchip,rk3572-vop-lit"`, with
  clocks named `ACLK_EBC`/`DCLK_EBC`, bound by the **older VOP1 driver**
  (`rockchip_drm_vop.c`, `VOP_VERSION_RK3572_LITE`), output `vopl_out_rgb`
  only. **Inferred**: it is an RGB/e-book-class lite controller; it is not
  the HDMI or DSI path and is `status = "disabled"` in the SoC dtsi (the
  board dts may differ, **unknown**).
- **Outputs on vop VP0 and VP1** (**read from source**, `rk3572.dtsi`
  lines 2990-3075): each port lists the same four endpoints, RGB, DSI, eDP,
  HDMI. The Forlinx manual says "HDMI and MIPI display ... simultaneous
  display on two screens" and its U-Boot menu offers "vp0 display hdmi" and
  "vp1 display mipi" (**read from source**, the Forlinx manual, section 2.5 and
  the U-Boot menu text). So the board's likely wiring is HDMI on VP0 and
  DSI on VP1 (**inferred**; the board dts is not public, see Q2).
- **Not RK3588**: **read from source** the RK3588 uses `rk3588_vop` with four
  VPs and eight windows (see
  [rk3588-vendor-vop2-source.md](rk3588-vendor-vop2-source.md) §1); the
  RK3572 here has two VPs and ten window entries. The first session must not
  carry RK3588 plane counts over.

### Windows (planes)

**Read from source** (VREG `rk3572_vop_win_data[]`, lines 5183-5493):

| Window | Class | Primary / type | VPs it can reach | Max input / max output | Up / down scale | Rotation set | Formats | Modifiers |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Esmart0-win0 | Esmart | `PRIMARY` | VP0 | 4096x4096 / 4096x4096 | 8 / 8 | `REFLECT_Y` | `formats_for_vop3_esmart` | linear |
| Esmart1-win0 | Esmart | `PRIMARY` | VP1 | 4096x4096 / 2048x4096 | 8 / 8 | `REFLECT_Y` | same | linear |
| Cluster0-win0 | Cluster | `OVERLAY` | VP0, VP1 | 4096x4096 / 4096x4096 | 8 / 4 | `REFLECT_X`, `REFLECT_Y` | `formats_for_rk3576_cluster` | AFBC 32x8 (split and non-split) + RFBC + Rockchip tiled + linear |
| Cluster0-win1 | Cluster (sub) | `OVERLAY` | VP0, VP1 | 2048x4096 / 4096x4096 | 8 / 4 | same | same | same |
| Cluster1-win0 | Cluster | `OVERLAY` | VP0, VP1 | 4096x4096 / 4096x4096 | 8 / 4 | same | same | same |
| Cluster1-win1 | Cluster (sub) | `OVERLAY` | VP0, VP1 | 2048x4096 / 4096x4096 | 8 / 4 | same | same | same |
| Msmart0-win0 | Msmart | `OVERLAY` | VP0 | 4096x4096 / 4096x4096 | 8 / 8 | `REFLECT_Y` | `formats_for_msmart` | linear |
| Msmart1-win0 | Msmart | `OVERLAY` | VP1 | 2048x4096 / 2048x4096 | 8 / 8 | `REFLECT_Y` | same | linear |
| Cursor0 | Cursor | `CURSOR` | VP0 | 256x256 | 1 / 1 | `REFLECT_Y` | `formats_for_cursor` | linear |
| Cursor1 | Cursor | `CURSOR` | VP1 | 256x256 | 1 / 1 | `REFLECT_Y` | same | linear |

- Counts, **read from source**: 10 window entries, 2 video ports. Reach per
  port from `possible_vp_mask`: VP0 = Esmart0, Cluster0 (2), Cluster1 (2),
  Msmart0, Cursor0 = 7; VP1 = Esmart1, Cluster0 (2), Cluster1 (2), Msmart1,
  Cursor1 = 7. **Inferred**: a CRTC sees at most seven planes; the planes
  actually registered also depend on which VPs the board dts enables
  (`vop2_win_get_possible_crtcs`, VV2 18306; **unknown** for the OK3572-C).
- The "Cluster main/sub" pair is two entries of one hardware cluster (flags
  `WIN_FEATURE_CLUSTER_MAIN` / `CLUSTER_SUB`); **read from source**, VV2
  lines 1081 and 8758-8764: Cluster0 and Cluster1 **share one AFBC decoder**,
  and Cluster1 with an AFBC buffer is refused before Cluster0 has been
  enabled once. This is a testable quirk for a later session (**inferred**:
  an atomic TEST_ONLY with AFBC on Cluster1 only may fail on a fresh VOP).
- Formats, **read from source** (VREG lines 78-260):
  - Cluster: `XRGB/ARGB/XBGR/ABGR2101010`, `XRGB/ARGB/XBGR/ABGR8888`,
    `RGB888`, `BGR888`, `RGB565`, `BGR565`, `NV12 NV21 NV16 NV61 NV24 NV42
    NV15 NV20 NV30`, plus the non-linear-only `YUV420_8BIT`, `YUV420_10BIT`,
    `YUYV`, `Y210`, `VUY888`, `VUY101010` (27 entries).
  - Esmart (`formats_for_vop3_esmart`): the 2101010, 8888, RGB888/BGR888,
    565 and four 1555 variants (`ARGB1555 ABGR1555 XRGB1555 XBGR1555`),
    the nine NV formats, `YVYU VYUY YUYV UYVY`, `VUY888` (30 entries).
  - Msmart: the same RGB set as Esmart and the nine NV formats, no packed
    YUV, no `VUY888` (25 entries).
  - Cursor: 2101010, 8888, 565 and 1555 variants (14 entries).
  - Compare RK3588 in the vendor tree: no 2101010 and no 1555 in its
    Esmart list (**read from source**, `formats_for_esmart` at VREG line 108,
    the pre-RK3576 list; the RK3588 Cluster uses `formats_for_cluster`).
- Modifiers, **read from source**: `format_modifiers_afbc_tiled_for_rk3572`
  (VREG 378-455) lists the AFBC **32x8** family in split and non-split
  variants (SPARSE, YTR, CBR combinations), Rockchip **RFBC 64x4**, Rockchip
  tiled **4x4 mode 0 and mode 1**, `LINEAR` and the terminator. It does not
  list the 16x16 AFBC blocks that RK3588's `format_modifiers_afbc` has.
  **Inferred**: the `IN_FORMATS` blob of a Cluster plane differs from the
  RK3588 recording, and the rule "Arm AFBC and no linear means Cluster" of
  `rk3588-q-evidence-index.md` Q3 does **not** carry over: linear is listed
  on the Cluster planes too. Window class from modifiers alone needs new
  evidence.
- **zpos**: **read from source** (VV2 line 18237) every plane gets
  `drm_plane_create_zpos_property(..., win->win_id, 0, registered_num_wins - 1)`,
  a **mutable** zpos with range `0 .. registered_num_wins - 1` (not immutable,
  and not a per-CRTC range). Blend mode is also created (line 18236), rotation
  at line 18233.
- **Scaling**: **read from source**, the `max_upscale_factor` /
  `max_downscale_factor` columns above, plus BIC up-scale and bilinear
  down-scale filters on Msmart (VREG 5427-5493). Unlike RK3588 the Esmart
  windows are listed as **primary**, one per VP, fixed (Esmart0 to VP0,
  Esmart1 to VP1).
- **Msmart minimum width**: **read from source** (VV2 lines 7395-7401):
  actual width must be at least 17 for NV12/NV21/NV16/NV61/NV24/NV42, at least
  16 for the rest. Not seen on RK3588.

### Video ports, CRTCs, writeback

- **Read from source** (VREG 2277-2330): VP0 `dclk_max` 600 MHz, max output
  4096x4096, 10-bit output, hardware cursor, vivid HDR, ACM, sharp, CGC;
  VP1 `dclk_max` 300 MHz, (read from source) max output **2048x2048**, cursor only. So the
  second CRTC is a small one (**inferred**: 1080p-class DSI only; a 4K HDMI
  mode needs VP0).
- CRTC count: **inferred** two (one per enabled VP; `nr_vps = 2`), at most.
- **Writeback exists**: **read from source** (VREG 1182-1221 `rk3572_vop_wb_data`;
  VV2 `vop2_wb_connector_init`, line 4584, calls
  `drm_writeback_connector_init`, called at line 20114). Formats
  (`formats_wb`, VREG): `BGR888 ARGB8888 RGB565 NV12`; `max_output` 1920x1080;
  source property enum `CRTC`, `Msmart0`, `Msmart1`
  (`rk3572_wb_plane_source`). **Read from source**, VV2 4484-4493: YUV to RGB
  conversion is refused for writeback and a writeback window can be refused
  on the wrong VP. **Inferred**: the connector shows as `Writeback-1`,
  type 18, with the usual `WRITEBACK_FB_ID`, `WRITEBACK_PIXEL_FORMATS`,
  `WRITEBACK_OUT_FENCE_PTR` properties (set by the DRM core's writeback
  helper, not read here) and a non-standard source-select property.
- **Mainline**: **read from source** `v6.18` and the 2026-12-12 `HEAD`
  (`c7e6e954`) `rockchip_vop2_reg.c`: zero hits for `rk3572` in both. Mainline
  `v6.18` has `rk3576_vop` (`nr_vps = 3`, line 2501-2504 of the raw file) but
  not the Msmart class and no RK3572 table. **Unknown** whether any other
  mainline file (devicetree, clock driver) carries the SoC; it was not searched
  beyond this driver file. Consequence: a **mainline kernel cannot drive
  this SoC's display today** (**inferred** from the driver table), so the board's
  display path is the vendor one.
- **RK3588 comparison**, **read from source** (docs cited above): RK3588 has
  four VPs and eight windows (four Cluster, four Esmart); the RK3572 has two
  VPs and ten window entries including Msmart and Cursor. The VOP2 driver is
  the same family and has the same property set at atomic level (zpos, blend,
  rotation). Do not reuse RK3588 expectations on counts, modifiers or per-VP
  limits.

## Q2. Which kernel does Forlinx ship for the OK3572-C?

- **Read from source** (Forlinx "OK3572-C Linux 6.12.58 User's Manual V1.0"
  and "User's Compilation Manual V1.0", `docs.forlinx.net/rockchip/ok3572-c/`):
  kernel **6.12.58**; the manual's shell sample shows
  `Linux ok3572-buildroot 6.12.58 #53 SMP Tue Apr 28 14:24:11 CST 2026
  aarch64`; the build log names `OK3572-linux-source/kernel-6.12`; the board
  device tree is `arch/arm64/boot/dts/rockchip/OK3572-C-Linux.dts`; the kernel
  defconfig file is `arch/arm64/configs/OK3572-C-Linux_defconfig`; the
  top-level `./build.sh config` offers `forlinx_defconfig` and
  `forlinx_ok3572_linux_defconfig`; kernel config is edited with
  `./build.sh kconfig`. The shipped images include a Buildroot rootfs
  (hostname `ok3572-buildroot`); the product pages also name Debian and Ubuntu
  images (**read from source**, search snippets; not opened).
- **Sources are not public.** **Read from source** (the compilation manual):
  the BSP is a packaged tarball (`OK3572-linux-source.tar.bz2`) obtained
  through a cloud link from Forlinx sales. No Forlinx git repository for the
  OK3572 was found. So `OK3572-C-Linux_defconfig` itself has **not been read**:
  its content is **unknown**.
- The Rockchip tree has Forlinx traces only for the RK3588 boards
  (`rk3588-ok3588-c.dts`, `rk3588-fet3588-c.dtsi` in `develop-6.12`, **read
  from source**); `git grep -il ok3572` finds nothing in `develop-6.12`.
- **Fallback, inferred**: the Forlinx 6.12.58 kernel is built from the
  Rockchip SDK's 6.12 vendor kernel (the dts name `*-Linux.dts` and the
  `build.sh` flow follow the Rockchip SDK). The closest public tree is
  `rockchip-linux/kernel` `develop-6.12` (pin above, 6.12.69 at the tip, so the
  Forlinx 6.12.58 is older than the pin). The Rockchip Linux board build is
  `rockchip_linux_defconfig` plus the fragment `rk3572.config` (the fragment
  sets only `MALI_VALHALL*`; **read from source**, `arch/arm64/configs/
  rk3572.config`); there is no `rk3572_defconfig`. `rk3572_robot.config` is a
  different, stripped profile (see Q3).

## Q3. SW_SYNC, DEBUG_FS, SYNC_FILE in that config

All of this is the **fallback** tree, not Forlinx's own file; every verdict
is **inferred** for the OK3572-C and settled only by the board's
`/proc/config.gz`.

- `CONFIG_SYNC_FILE`: **read from source** `drivers/gpu/drm/Kconfig` line 18,
  `menuconfig DRM` has `select SYNC_FILE`, and `CONFIG_DRM_ROCKCHIP=y`
  (`rockchip_linux_defconfig` line 369). **Inferred** `SYNC_FILE=y`.
- `CONFIG_SW_SYNC`: **read from source** `arch/arm64/configs/
  rockchip_linux_defconfig` line 543 `CONFIG_SW_SYNC=y`. In this tree `SW_SYNC`
  is a **tristate** that depends only on `SYNC_FILE`
  (`drivers/dma-buf/Kconfig` line 53-56), unlike mainline `v6.18` where
  `docs/fences/in-fence-board-sources.md` Q1 records a `bool` that depends on
  `DEBUG_FS`. **Inferred**: `SW_SYNC=y` in a build from this defconfig.
  Contrast: `arch/arm64/configs/rk3572_robot.config` line 226 has
  `# CONFIG_SW_SYNC is not set` (**read from source**), so the robot profile
  turns it off; a Forlinx image built from the robot profile would not have it.
  **Unknown** which one Forlinx used.
- `CONFIG_DEBUG_FS`: **read from source**: no `CONFIG_DEBUG_FS` line in
  `rockchip_linux_defconfig`. But line 706 sets `CONFIG_BLK_DEV_IO_TRACE=y`,
  and `kernel/trace/Kconfig` line 648 has `select DEBUG_FS` under it.
  **Inferred**: `DEBUG_FS=y` by selection. Not run through Kconfig (no
  `flex`/`bison` here), so this is a reading, not an evaluation.
- The debugfs `sync/sw_sync` node: **read from source** `drivers/dma-buf/
  Makefile`: `sync_debug.o` is built only under `CONFIG_SW_SYNC_DEBUG`, and
  `sync_debug.c` lines 174-186 create `<debugfs>/sync/sw_sync` (and `info`) in
  a `late_initcall`. `SW_SYNC_DEBUG` (`dma-buf/Kconfig` line 65-68) depends on
  `DEBUG_FS && SW_SYNC && NO_GKI` and defaults to `SW_SYNC`; `NO_GKI`
  (`drivers/soc/rockchip/Kconfig` line 12) defaults to `y` unless
  `GKI_HACKS_TO_FIX`. **Inferred**: the node exists if the image is built from
  `rockchip_linux_defconfig` and debugfs is mounted. Important difference to
  mainline: a config with `SW_SYNC=y` but without `SW_SYNC_DEBUG` has **no
  node**; the board session must look for the node, not trust the config line.
- `CONFIG_IKCONFIG` / `IKCONFIG_PROC`: **read from source**
  `rockchip_linux_defconfig` lines 9-10 `=y`. **Inferred**: `/proc/config.gz`
  exists. `rk3572_robot.config` line 74 has `# CONFIG_IKCONFIG is not set`,
  another sign of that profile's difference.
- debugfs mount: **inferred** from `docs/fences/in-fence-board-sources.md` Q2
  (stock systemd mounts it; a Buildroot image with BusyBox init may not,
  **unknown**). The Forlinx image is Buildroot.

**What this means for F1-F4**
([fences/imx95-board-check-design.md](fences/imx95-board-check-design.md) §4):
if `SW_SYNC` is `y` or `m` and `sync/sw_sync` can be opened, the fence-source
rule finds a source and F1 to F4 can run (**inferred** prediction for the
generic Rockchip Linux config); if the node is missing (robot profile, no
`SW_SYNC_DEBUG`, or debugfs not mounted without a change the run may not
make), F1, F2, F3a and F4 are BLOCKED `no fence source` and only F3b runs, as
on the NanoPC-T6 and Pi 4. This is the opposite prediction to those two boards.

## Q4. IN_FENCE_FD and OUT_FENCE_PTR

- **Read from source**: the driver advertises atomic: `rockchip_drm_drv.c`
  line 3128, `.driver_features = DRIVER_MODESET | DRIVER_GEM | DRIVER_ATOMIC |
  DRIVER_RENDER`.
- **Read from source** (DRM core, same pin): `drivers/gpu/drm/drm_mode_config.c`
  lines 293 and 299 create `prop_in_fence_fd` and `prop_out_fence_ptr`;
  `drm_plane.c` line 456 attaches `IN_FENCE_FD` (default -1) to every plane
  under the atomic feature check; `drm_crtc.c` line 303 attaches
  `OUT_FENCE_PTR` (default 0) to every CRTC. The Rockchip planes are created
  with `drm_universal_plane_init` (VV2 line 18199), so **inferred**: every
  plane exposes `IN_FENCE_FD` and every CRTC `OUT_FENCE_PTR`. The cursor
  planes included.
- Waiting on an in-fence: **read from source** `drm_atomic_helper.c`
  `commit_tail` (line 1823) calls `drm_atomic_helper_wait_for_fences`
  (line 1847) before the driver's `atomic_commit_tail`; Rockchip's own tail,
  `rockchip_drm_atomic_helper_commit_tail_rpm` (`rockchip_drm_fb.c` line 271),
  is only the driver hook and is reached after that wait, and
  `.atomic_commit = drm_atomic_helper_commit` (line 378). **Inferred** that a
  non-signalled in-fence delays the commit as in the core. Whether the wait
  holds on a non-blocking commit with `DRM_MODE_ATOMIC_NONBLOCK` was not
  traced.
- The writeback connector has its own out-fence property
  (`WRITEBACK_OUT_FENCE_PTR`, from the core writeback helper); not read here,
  **inferred**.

## What a board session should check

Read-only, no module load, no mount, no reboot:

1. `uname -r` is `6.12.58...` (Q2); OS is Buildroot or other (hostname
   `ok3572-buildroot` in the manual); `cat /proc/version`.
2. `/proc/config.gz` exists (`IKCONFIG_PROC`), then the keys
   `CONFIG_SW_SYNC`, `CONFIG_SW_SYNC_DEBUG`, `CONFIG_DEBUG_FS`,
   `CONFIG_SYNC_FILE`, `CONFIG_NO_GKI`, `CONFIG_ROCKCHIP_VOP2`,
   `CONFIG_DRM_ROCKCHIP`, `CONFIG_BLK_DEV_IO_TRACE`. Prediction: `y` for all
   but possibly `NO_GKI` unset-or-`y`; the robot profile would show
   `# CONFIG_SW_SYNC is not set`.
3. `mount | grep debugfs`, and `ls /sys/kernel/debug/sync/` for `sw_sync` and
   `info`. Do not mount debugfs if it is not already mounted: record that.
4. `ls /dev/dri`, `cat /sys/class/drm/*/status`, driver name from
   `drm-harness` (expect `rockchip`): the connectors (HDMI, DSI; eDP or RGB
   only if wired), the writeback connector.
5. The `drm-harness fence-caps` output: `IN_FENCE_FD` on all planes,
   `OUT_FENCE_PTR` on all CRTCs (Q4), `sw_sync` source line.
6. The probe example: the CRTC count (expect 2), the plane count (up to 10,
   fewer if a VP is not enabled), each plane's `type`, `zpos` range
   (`0..N-1`, mutable), `IN_FORMATS` modifier lists (32x8 AFBC, RFBC, tiled and
   linear on the four Cluster planes), rotation sets (Cluster: reflect X/Y;
   the rest: reflect Y), the writeback connector's formats and source
   property.
7. Which DT variant is booted (`/proc/device-tree/model`, compatible
   strings; the board dts `OK3572-C-Linux.dts` is not public) and whether
   `vopl` is enabled.

## Not covered

- Forlinx's own defconfig and dts (not public, Q2).
- RK3572 clocks, power domains, the HDMI/DSI drivers and whether a mainline
  `rk3572` devicetree exists.
- The Mali GPU driver and its fence behaviour (only `MALI_VALHALL*` seen in
  `rk3572.config`).
- A real Kconfig evaluation of `rockchip_linux_defconfig` plus `rk3572.config`.
