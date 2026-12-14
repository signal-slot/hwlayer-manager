# RK3588 VOP2: why the mainline driver exposes no cursor plane (read from source, 2026-12-14)

Read 2026-12-14 on the host. No board was used, no code was run, no device was
touched. The page gives `capabilities-afbc-cursor` a sourced reason for the
RK3588 "cursor plane" cell instead of a bare "not measured". Portability
evidence only; it makes no claim for any project milestone.

Tags: **read from source** (a statement of a file at the pinned ref, line
numbers counted on that copy), **inferred** (reasoning from more than one row,
or from source plus a board fact), **observed** (a dated board fact quoted from
an existing page; this page adds none), **not measured**.

## 1. Pins

- Running kernel stand-in: `gregkh/linux` tag `v6.18.55`, tag object
  `5c70e682251f50354711645fd494be38495f46ec`, peeled commit
  `725bd2f3c81d54edccb66fead01d4c0c222e2231` (read from source, the pin used by
  [`rk3588-vop2-afbc-source-2026-12-14.md`](rk3588-vop2-afbc-source-2026-12-14.md)).
  Files fetched on 2026-12-14 with a plain HTTPS download per file at that tag
  (`https://raw.githubusercontent.com/gregkh/linux/v6.18.55/drivers/gpu/drm/rockchip/`)
  into the dependency cache: `rockchip_drm_vop2.c` (2796 lines, `V2C`),
  `rockchip_vop2_reg.c` (2622 lines, `REG`), `rockchip_drm_vop2.h` (866 lines,
  `HDR`). Line numbers below are of those copies.
- Board kernel: `6.18.55-current-rockchip64` (Armbian), observed 2026-11-28
  (`docs/platform-capabilities.md`, RK3588 section). That the stable tag stands
  for the Armbian build in these three files is inferred from
  [`rk3588-armbian-vop2-patches.md`](rk3588-armbian-vop2-patches.md) (no Armbian
  patch touches them, read 2026-11-30 on `armbian/build` `main`
  `95e9c374c47b6ddfc1485ef6f71c3f29a0a756dd`, not necessarily the board's build).
- Vendor comparison: `rockchip-linux/kernel` branch `develop-6.12`, commit
  `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2` (the pin of
  [`rk3572-display-source.md`](rk3572-display-source.md)); files
  `rockchip_drm_vop2.c` (20194 lines, `VV2`) and `rockchip_vop2_reg.c`
  (7591 lines, `VREG`) fetched at that commit on 2026-12-14. This is the
  vendor BSP tree, not the RK3588 board's kernel. The RK3572 board runs
  vendor 6.12.58 (observed 2026-12-14, `rk3572-vop2-session-2026-12-14.md`); the
  pin is 6.12.69, so that the board's build equals the pin is inferred.

## 2. Board facts quoted

- NanoPC-T6 lists 8 planes, Cluster0-3 and Esmart0-3 (ids 33, 39, 45, 51 and
  57, 63, 69, 75), none of type CURSOR; Cluster0 and Cluster1 are Primary, the
  other six Overlay (observed 2026-11-28 and 2026-12-14,
  `docs/rk3588-vop2-session-2026-11-28.md` Q3 and
  `docs/rk3588-vop2-session-2026-12-14.md`).
- RK3572 lists `Cursor0` (77) and `Cursor1` (124) next to Esmart, Cluster and
  Msmart planes (observed 2026-12-14, `docs/rk3572-vop2-session-2026-12-14.md` §2).

## 3. How the mainline driver assigns plane types (v6.18.55)

| # | Statement | Tag |
| --- | --- | --- |
| 1 | The window table `rk3588_vop_win_data[]` has 8 entries: `Cluster0-win0`..`Cluster3-win0` with `.type = DRM_PLANE_TYPE_PRIMARY` (REG 1139, 1152, 1171, 1190) and `Esmart0-win0`..`Esmart3-win0` with `.type = DRM_PLANE_TYPE_OVERLAY` (REG 1208, 1225, 1242, 1259). The table starts at REG 1121 | read from source |
| 2 | The only values the `type` field takes anywhere in `REG` are `DRM_PLANE_TYPE_PRIMARY` and `DRM_PLANE_TYPE_OVERLAY` (the `.type =` hits are REG 608-681, 864-946, 1139-1259, covering the RK3568/RK3566, RK3576 and RK3588 tables). `DRM_PLANE_TYPE_CURSOR` does not occur in `REG`, `V2C` or `HDR`; neither does the word "cursor" in any case (grep count 0 on the three files) | read from source |
| 3 | `rk3588_vop` has `.nr_vps = 4`, `.win = rk3588_vop_win_data`, `.win_size = ARRAY_SIZE(rk3588_vop_win_data)` (REG 2565-2582), so the number of windows is the number of table entries: 8 | read from source |
| 4 | `vop2_win_init()` copies `win->type = win_data->type` for each table entry and sets `registered_num_wins = win_size` (V2C 2554-2581; the copy is V2C 2565). The type is a static table property, not read from a device-tree node | read from source |
| 5 | `vop2_create_crtcs()` (V2C 2335): first loop (V2C 2354-2380) marks each video port that has an output remote node; second loop (V2C 2381-2418) gives each such port one Primary plane: the first window not yet Primary, attachable to the port (`possible_vp_mask`, V2C 2396) and with `win->type == DRM_PLANE_TYPE_PRIMARY` (V2C 2402). No attached port finding a Primary window is an error (`no primary plane for vp %d`, V2C 2414-2417) | read from source |
| 6 | Third loop (V2C 2421-2449): every window not already Primary is forced to `win->type = DRM_PLANE_TYPE_OVERLAY` (V2C 2431) and registered by `vop2_plane_init()` with the possible-CRTC mask built from `possible_vp_mask` (V2C 2433-2446). So a table entry typed Primary but unused by any connected port (Cluster2 and Cluster3 on this board) is demoted to Overlay, and no code path can produce another type | read from source |
| 7 | `vop2_plane_init()` (V2C 2277) passes `win->type` to `drm_universal_plane_init()` (V2C 2286-2290); the CRTC is then created with `drm_crtc_init_with_planes(drm, &vp->crtc, plane, NULL, ...)` (V2C 2459-2460): the cursor argument is `NULL` | read from source |
| 8 | There is no way to configure a cursor in the driver: the only device-tree reads in `V2C` are the OF-graph lookups (V2C 2365, 2372, 2520) and the `rockchip,grf` and `rockchip,vop-grf` phandle lookups (V2C 2664, 2671); there is no `of_property_read_*` or `device_property_*` call, and `V2C` and `REG` contain no `module_param` or `MODULE_PARM_DESC` | read from source |
| 9 | Hence no RK3588 window can become a cursor plane by a device-tree property, a module option or a kernel command-line option **in this driver**: type is table-fixed to Primary or Overlay, and the loop at V2C 2421-2449 can only produce Overlay | inferred (from rows 1-8) |
| 10 | The board result agrees: 8 planes, none CURSOR (§2) | inferred (source rows 1-9 against the observed §2 facts) |

The mainline difference to the RK3576, which shares the file: its table
(REG 853-946) also carries only Primary and Overlay types, so a mainline VOP2 on
any SoC of this file has no cursor window in the table (read from source,
`.type` grep above). This is the whole mainline `rockchip_vop2_reg.c` at the tag.

## 4. How the RK3572 differs (vendor tree, not mainline)

| # | Statement | Tag |
| --- | --- | --- |
| 11 | The RK3572 table `rk3572_vop_win_data[]` (VREG 5183) has two cursor windows: `Cursor0` (VREG 5381; `.type = DRM_PLANE_TYPE_CURSOR` at 5394; `.possible_vp_mask = BIT(ROCKCHIP_VOP_VP0)`; `.max_input` and `.max_output` 256x256; `.max_upscale_factor` and `.max_downscale_factor` 1; `.supported_rotations = DRM_MODE_REFLECT_Y`; `.feature = WIN_FEATURE_HW_CURSOR`) and `Cursor1` (VREG 5404, 5417, VP1) | read from source (`rockchip-linux/kernel` `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2`) |
| 12 | The RK3572 cursor windows have a window type of their own (`rk3572_cursor_win_data` registers, `.layer_sel_id = {0xff, ...}`, `.base` 0x0 and 0x100): they are dedicated hardware cursor layers, not Esmart or Cluster windows reused | read from source (VREG 5381-5420) |
| 13 | The vendor `vop2_cursor_plane_init()` (VV2 18328-18352) sets `win->type = DRM_PLANE_TYPE_CURSOR` itself (VV2 18348) for the window named by `vp->cursor_win_id`, then registers it. `cursor_win_id` defaults to -1 (VV2 18704), is read from the video-port node property `cursor-win-id` (VV2 18766), and, if unset, is filled with the first free table window already typed `DRM_PLANE_TYPE_CURSOR` and attachable to the port (VV2 18840-18862). The result is passed as the cursor argument of `drm_crtc_init_with_planes()` (VV2 18866-18875) | read from source |
| 14 | The vendor `rk3588_vop_win_data[]` (VREG 6051) has Cluster0-3 (each with a `-win0` and `-win1` entry) and Esmart0-3 and no `CURSOR` type entry (VREG 6051-6500 searched for `CURSOR`: none), so on the vendor RK3588 a cursor would only appear if the device tree set `cursor-win-id` to an existing window (row 13). That rule is vendor-only | read from source |
| 15 | The RK3572's two cursor planes therefore come from the vendor window table, not from a device-tree setting, and agree with the observed plane list (§2). The mainline driver has neither the table entries nor the `cursor-win-id` code, which is the difference to the NanoPC-T6 | inferred (rows 2, 8, 11-14 against §2) |

## 5. Limits of this reading

- The RK3588 device-tree files and the Armbian board overlay were not read for
  this page; row 8 shows the mainline driver would ignore a cursor property
  anyway, so the device tree cannot add one (inferred).
- Out-of-tree patches that Armbian may apply from directories other than
  `patch/kernel/archive/rockchip64-6.18` were not covered (as in
  `rk3588-armbian-vop2-patches.md`); the board's own `modinfo` parameters were
  not read (not measured).
- Whether a userspace compositor can emulate a cursor on an Overlay plane of
  this SoC is outside this page; that is a board question (not measured).
- A kernel that is not `v6.18.55` was not read for the mainline rows, apart
  from the vendor comparison above.

## 6. Sentence for the capabilities page

For the RK3588 cursor-plane cell: **the NanoPC-T6 (RK3588, mainline-based
`6.18.55-current-rockchip64`) exposes no cursor plane because the mainline
`rockchip_vop2_reg.c` at tag `v6.18.55` types every RK3588 window Primary or
Overlay only (REG 1139-1259), `vop2_create_crtcs()` can only register Primary
and Overlay planes and passes a `NULL` cursor to `drm_crtc_init_with_planes()`
(V2C 2335-2460), and the driver has no device-tree or module option that makes
a window a cursor plane; the observed 8-plane list without CURSOR (2026-11-28,
2026-12-14) agrees (read from source, with the board agreement inferred), while
the RK3572's `Cursor0` and `Cursor1` come from dedicated cursor windows of the
vendor 6.12 table (`rockchip-linux/kernel` `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2`,
VREG 5381-5420); cursor behaviour on screen: not measured.**
