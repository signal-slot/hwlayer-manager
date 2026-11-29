# RK3588 VOP2: what could refuse eight simultaneous windows (mainline v6.18)

Written 2026-11-30 (host UTC) for question Q4 of `docs/rk3588-backend-design.md`
§7 (can eight windows be shown at once). It is a source read only. No board was
touched, and nothing here is a measurement.

## Version and scope

- Version read: mainline Linux tag `v6.18`. `docs/vc4-rk-kernel-compare.md`
  covers the vc4 boards only and gives no NanoPC-T6 kernel version, so the
  task's fallback, `v6.18`, applies. The board's kernel (`6.18.55`, an Armbian
  `rockchip64` build) is compared with `v6.18` for these two files in
  [rk3588-kernel-compare.md](rk3588-kernel-compare.md). That page reports a
  layer-config wait change and line shifts, not changes to the checks cited
  here (inferred from that page; not re-read for this one).
- Files read: `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` (2793 lines) and
  `drivers/gpu/drm/rockchip/rockchip_vop2_reg.c` (2577 lines) at `v6.18`, from
  the copy in the project's dependency cache that the earlier VOP2 source reads
  used. Its line counts match theirs. A fresh download to cross-check the copy
  was not possible on this node, so treat the copy's identity with `v6.18` as
  inferred from those matching counts.
- Out of scope: vendor (BSP) and Armbian trees
  ([rk3588-armbian-vop2-patches.md](rk3588-armbian-vop2-patches.md) covers
  Armbian), the DRM core, and device-tree files.

Abbreviations: `V2C` = `rockchip_drm_vop2.c`, `V2R` = `rockchip_vop2_reg.c`,
both at `v6.18`. Each **read from source** row cites lines in that copy, all
re-checked on 2026-11-30. **inferred** marks a conclusion this page draws.

## (a) How many windows, and how they are split between video ports

| # | Finding | Tag |
|---|---|---|
| A1 | RK3588 has 8 windows: `Cluster0-win0` to `Cluster3-win0` and `Esmart0-win0` to `Esmart3-win0`. `win_size = ARRAY_SIZE(rk3588_vop_win_data)` | read from source (V2R:1121-1267 table rows, names at 1123, 1142, 1161, 1180, 1199, 1216, 1233, 1250; `win_size` V2R:2529) |
| A2 | RK3588 has 4 video ports: `nr_vps = 4` | read from source (V2R:2524) |
| A3 | Every one of the 8 windows has `possible_vp_mask = BIT(0) \| BIT(1) \| BIT(2) \| BIT(3)`. The table does not tie any window to a port | read from source (V2R:1126, 1145, 1164, 1183, 1201, 1218, 1236, 1252) |
| A4 | A port becomes a CRTC only if its device-tree port has a remote endpoint. `nvps` counts those ports | read from source (V2C:2362-2366 skip; `nvps++` V2C:2374) |
| A5 | Each CRTC gets as its primary the first unused window whose table type is PRIMARY (the four Clusters, V2R:1139, 1152, 1171, 1190), with `possible_crtcs = BIT(nvp)`. A CRTC with no such window fails probe with `-ENOENT`. Esmarts are OVERLAY in the table (V2R:1208, 1225, 1242, 1259), so at most four CRTCs can get a primary | read from source (V2C:2378-2415, `BIT(nvp)` at 2400, the error at 2412-2414) |
| A6 | Every remaining window (unused Clusters and all Esmarts) is registered as an OVERLAY whose `possible_crtcs` has one bit per registered CRTC (all of them, given A3) | read from source (V2C:2417-2447, the mask built at 2430-2441) |
| A7 | RK3588 has no mirror windows: `vop2_is_mirror_win` returns true only for `soc_id == 3566` | read from source (V2C:2314-2330) |
| A8 | The per-port layer budget is set once at probe: `vp->nlayers = win_size / nvps` for each used port. On RK3588 that is 8 with one used port, 4 with two, 2 with three (8/3, integer division) and 2 with four. The comment says the count is "very hard to change ... during runtime" | read from source (V2C:2474-2484) |
| A9 | So the split is not fixed per window. Any window can reach any CRTC, but each CRTC may hold at most `nlayers` planes at once. With two used ports, as on the recorded NanoPC-T6 topology, the 8 windows are 4 + 4 | A8 read from source; the two-port case inferred (the port count comes from the board's device tree, not read here) |

## (b) What atomic_check refuses when many planes share one CRTC

| # | Check | Refuses | Tag |
|---|---|---|---|
| B1 | `vop2_crtc_atomic_check`: counts every plane in the new CRTC state (`drm_atomic_crtc_state_for_each_plane`, so the primary counts too) | `nplanes > vp->nlayers` returns `-EINVAL`. This is the only per-CRTC count check in the driver | read from source (V2C:1816-1836, loop 1829-1830, check 1832-1833) |
| B2 | `vop2_crtc_atomic_check_gamma`, called first | Gamma LUT state only. It does not depend on how many windows are enabled | read from source (call at V2C:1825; the `nr_vps` loop of the gamma helper at V2C:926-933) |
| B3 | `vop2_plane_atomic_check`: `drm_atomic_helper_check_plane_state` with `min_scale = 1/8`, `max_scale = 8`, the same for every window class | Per plane, against its own src/dst only | read from source (V2C:1004-1005, 1020-1024) |
| B4 | Same function: format conversion | Unsupported fourcc returns the negative `vop2_convert_format` result | read from source (V2C:1029-1031) |
| B5 | Same function: source or destination under 4x4 | Not a refusal. The plane is made invisible and 0 is returned | read from source (V2C:1033-1040) |
| B6 | Same function: source above `max_input` (4096 x 4320 on RK3588) | `-EINVAL`, per plane | read from source (V2C:1042-1050; `max_input` V2R:2525) |
| B7 | Same function: odd source x with a YUV format | `-EINVAL`, per plane | read from source (V2C:1056-1059) |
| B8 | Cluster/Esmart pairing | None. No check in either function relates one window to another (no Cluster win0/win1 pairing, and no Cluster-versus-Esmart mix rule) | read from source (V2C:994-1062 and 1816-1836 read whole) |
| B9 | Bandwidth, line buffer, total scaling | None. Neither atomic_check reads any bandwidth, clock, line-buffer or summed-scaling value. `max_output` (V2R:2526) is not read in `V2C` (no match) | read from source (same ranges; text search of `V2C` for `bandwidth` and `max_output`: no match) |
| B10 | Consequence | On one CRTC the first count refusal is plane `nlayers + 1`: plane 9 with one used port (so never, with 8 windows), plane 5 with two. Eight windows on one CRTC need a device tree with only one connected port | inferred from B1 and A8 |

## (c) Do AFBC or scaling rules per window type limit how many can be active?

| # | Finding | Tag |
|---|---|---|
| C1 | AFBC: the modifier/format pair is checked when the framebuffer is created (`rockchip_vop2_mod_supported`), per plane. On RK3588 the rules are: `DRM_FORMAT_MOD_INVALID` is refused, 10-bit XRGB/XBGR need an AFBC modifier, and any non-linear modifier must be in that plane's list and map to an AFBC format. The RK3568-only rule "Cluster needs AFBC" does not apply to RK3588. Nothing counts AFBC windows | read from source (V2C:383-422; the RK3568 condition at 392-400, the RK3588 10-bit rule at 402-409) |
| C2 | AFBC at update time: the width is silently aligned down to a multiple of 4, and an unaligned stride with mirror or rotate only logs a debug line. Neither returns an error | read from source (V2C:1245-1249, 1293-1296) |
| C3 | Scaling: the per-class table values (`max_upscale_factor` / `max_downscale_factor` 4 for Cluster, 8 for Esmart) are not used by the check. B3's 1/8..8 applies to every window. There is no rule about how many windows may scale at once | read from source (table V2R:1136-1137, 1156-1157, 1175-1176, 1194-1195, 1212-1213, 1229-1230, 1246-1247, 1263-1264; B3) |
| C4 | Esmart scale-down workaround: when `actual_w % 16 == 1`, a non-AFBC window drops one source pixel. This is an adjustment, not a refusal | read from source (V2C:1233-1243) |
| C5 | Rotation: Clusters offer 90/270 plus reflects, Esmarts offer reflect-Y only. That is a per-plane property range, not a count. The Cluster line-buffer mode (2 when rotated 90/270, else 0) is written at update time and is never a reason to refuse | read from source (V2R:1131, 1150, 1169, 1188, 1207, 1224, 1241, 1258; `vop2_get_cluster_lb_mode` V2C:520-528, written at 1397-1399) |
| C6 | Answer: no. Within these two files no AFBC or scaling rule limits how many of the eight windows are active at once. Each rule refuses or adjusts one plane on its own | inferred from C1-C5 and B8-B9 |

## (d) Does the VP/layer mixer setup cap the number of active layers?

| # | Finding | Tag |
|---|---|---|
| D1 | RK3588 uses `rk3568_vop2_setup_overlay`, which calls `rk3568_vop2_setup_layer_mixer` | read from source (`rk3588_vop_ops` V2R:2457-2461; call at V2R:2338) |
| D2 | The port mux is written from `nlayers`: `PORT0_MUX = vp0.nlayers - 1`, `PORT1_MUX = vp0 + vp1 - 1`, `PORT2_MUX = vp0 + vp1 + vp2 - 1` (8 = unused when a port has 0 layers), and on RK3588 `PORT3_MUX` is fixed at 7. The mixer slots are therefore partitioned by the probe-time `nlayers` of A8 | read from source (V2R:2132-2152) |
| D3 | Layer slot of a plane = `normalized_zpos + ofs`, where `ofs` is the sum of `nlayers` of the lower-numbered ports. No bounds check is done there. B1 keeps `normalized_zpos` below `nlayers` for the CRTC, so a plane cannot spill into the next port's slots | read from source (V2R:2158-2166); the no-spill claim inferred from B1 |
| D4 | Moving a window between ports or reordering it rewrites `OVL_PORT_SEL`/`OVL_LAYER_SEL` and may wait for the previous layer config to latch. This is programming, not a refusal | read from source (V2R:2170-2269, the wait at 2266-2267) |
| D5 | Answer: the mixer adds no cap of its own. Its partition is the same `nlayers` that B1 enforces, so the effective cap is `win_size / nvps` per CRTC and 8 in total | inferred from D2-D3 and A8 |

## Summary for Q4 (inferred)

- From these two files, the only thing that can refuse eight simultaneous
  windows is the per-CRTC layer count (B1) against `nlayers = 8 / nvps` (A8).
  Eight on one CRTC can pass only when one port is connected in the device
  tree. With two connected ports the most is 4 per CRTC, and 8 in total only
  when both CRTCs are active.
- No pairing, AFBC-count, bandwidth, line-buffer or summed-scaling check
  exists in these files. A TEST_ONLY pass therefore says nothing about
  scan-out underflow; only a real commit and a picture can.
- The merged TEST_ONLY sweeps are in
  [rk3588-vop2-session-sweep-2026-11-28.md](rk3588-vop2-session-sweep-2026-11-28.md).
  This page does not restate their results.

## Still open

- The number of ports with a device-tree endpoint on the NanoPC-T6 (so `nvps`)
  is not read here. [rk3588-dt-source.md](rk3588-dt-source.md) and the
  session docs decide it.
- Whether the DRM core refuses anything before `vop2_crtc_atomic_check` when
  many planes are enabled (for example a CRTC state with no primary) is outside
  these two files: not read.
- Whether a single atomic commit may move a window from one CRTC to another
  and use it there is not decided by either file (D4 only shows that the
  programming handles a move): still open.
