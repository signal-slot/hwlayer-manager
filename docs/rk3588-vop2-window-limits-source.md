# RK3588 VOP2: which checks could refuse eight simultaneous windows (mainline v6.18 source)

Written 2026-11-29 for question Q4 of `docs/rk3588-backend-design.md` §7 (can
eight windows be shown at once). Source reading only: no board was touched
and nothing here is a measurement. The `TEST_ONLY` sweep is the measurement
(see [rk3588-vop2-window-assign-source.md](rk3588-vop2-window-assign-source.md)
for the earlier, wider read of the same code).

## Version read

- Tree: `torvalds/linux`, tag `v6.18` (read from source: the two files in the
  project dependency cache, `linux-rockchip/v6.18/`, downloaded from
  https://github.com/torvalds/linux/tree/v6.18/drivers/gpu/drm/rockchip).
- Files: `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` (cited `V2C:line`,
  2793 lines) and `rockchip_vop2_reg.c` (cited `V2R:line`, 2577 lines). Nothing
  else was read: no vendor, no Armbian tree, no DRM core.
- The kernel-compare doc [vc4-rk-kernel-compare.md](vc4-rk-kernel-compare.md)
  records no NanoPC-T6 version and defers to
  [rk3588-kernel-compare.md](rk3588-kernel-compare.md); the board session
  [rk3588-vop2-session-2026-11-28.md](rk3588-vop2-session-2026-11-28.md)
  records `6.18.55-current-rockchip64`. The two files at `v6.18.55` differ from
  `v6.18` only in RK3576 and 10-bit bus-format lines near `V2C:339-355` (read
  from source, a `diff` of the two cached copies). So the v6.18 line numbers
  below apply to that kernel unless Armbian patches touch these files (not
  read; see rk-armbian-vop2-read-b).

## (a) How many windows, and how they split between video ports

- RK3588 has **8 windows**: `rk3588_vop_win_data[]` lists Cluster0-3 and
  Esmart0-3, one `-win0` each (`V2R:1121-1263`). `win_size =
  ARRAY_SIZE(rk3588_vop_win_data)` is therefore 8 (`V2R:2529`). Read from
  source, v6.18.
- RK3588 has **4 video ports** in the tables: `.nr_vps = 4` (`V2R:2524`),
  `rk3588_vop_video_ports[]` from `V2R:1057`; VP0-VP2 `max_output` 4096x2304,
  VP3 2048x1536 (`V2R:1076-1120`). Read from source, v6.18.
- Every window has `possible_vp_mask = BIT(0)|BIT(1)|BIT(2)|BIT(3)`
  (`V2R:1126,1145,1164,1183,1201,1218,1236,1252`). So the tables give **no
  fixed split**: any window can go to any VP. Read from source, v6.18.
- Probe-time registration (`vop2_create_crtcs`, `V2C:2332-2494`):
  - Only VPs whose DT port has a remote endpoint get a CRTC
    (`V2C:2362-2374`, `crtc.port`); `nvps` counts them.
  - Primary planes: for each such VP, in order, the first window that is
    `DRM_PLANE_TYPE_PRIMARY` in the table, allowed on that VP and not yet
    registered becomes its primary, with `possible_crtcs = BIT(nvp)`
    (`V2C:2378-2415`). On RK3588 only Cluster0-3 are PRIMARY (`V2R:1139,1152,
    1171,1190`), so VP index 0..n-1 get Cluster0..n-1.
  - Every other window becomes an OVERLAY (`win->type = OVERLAY`,
    `V2C:2428`) with `possible_crtcs` = the bits of all CRTCs that exist
    (`V2C:2430-2442`, loop over `vps[]` with `nvp++` only for VPs with a
    port). Esmart0-3 are therefore bound to every CRTC; so is any Cluster that
    was not taken as a primary.
  - The zpos property of each plane is `win_id` with range `0..7`
    (`V2C:2301`, `win_id = i` at `V2C:2564`, `registered_num_wins = win_size`
    at `V2C:2576`).
- The software split of layers is equal: `vp->nlayers = win_size / nvps`
  (`V2C:2478-2484`, comment "distribute the layers equally"). Integer
  division: 1 VP gives 8, 2 VPs give 4 each, 3 or 4 VPs give 2 each. Read from
  source, v6.18.
- For the NanoPC-T6 the session doc lists two CRTCs (link above, a board
  record by another item). If those are the only VPs with a port, then
  `nvps = 2` and `nlayers = 4` per CRTC (inferred: the DT port wiring was not
  read here).

## (b) What atomic_check refuses when many planes are enabled on one CRTC

All refusals in the two check functions, v6.18:

| Where | Refusal | Bears on eight windows? |
|---|---|---|
| `vop2_crtc_atomic_check`, `V2C:1816-1837` | counts planes in the CRTC state and returns `-EINVAL` if `nplanes > vp->nlayers` (`V2C:1832-1833`) | **Yes, the only count limit.** With 4 layers per CRTC (two CRTCs) a fifth plane on one CRTC is refused; eight need `nlayers = 8`, i.e. one CRTC only (`nvps = 1`) |
| `vop2_crtc_atomic_check_gamma`, `V2C:1789-1813` | LUT size mismatch; second gamma LUT while another CRTC uses it | No (colour management only) |
| `vop2_plane_atomic_check`, `V2C:992-1062` | scaling outside 1/8..8 via `drm_atomic_helper_check_plane_state` (`V2C:1005-1006,1021`); format not convertible (`V2C:1027-1029`); source larger than `max_input` 4096x4320 (`V2C:1042-1049`); odd x start of a YUV source (`V2C:1055-1058`) | No: per plane, independent of how many planes are enabled |
| same, `V2C:1032-1040` | source or destination below 4x4 is not an error: `visible = false`, returns 0 | No |

- There is **no bandwidth check, no line-buffer check and no total-scaling
  check** in either file. `grep` for `bandwidth` in `rockchip_drm_vop2.c`
  finds nothing, and the only `-EINVAL` returns in the atomic path are the ones
  tabled above (`V2C:216,1018,1049,1058,1805,1810,1833`; the others are
  outside the atomic path). Read from source, v6.18.
- There is **no cluster/esmart pairing check**: nothing in either check
  function relates one window to another except the plane count. Read from
  source, v6.18.
- `vop2_crtc_mode_fixup` always returns true (`V2C:1436-1444`). Mode validity
  and the dclk limit (`VOP2_MAX_DCLK_RATE`, `V2C:104`, used at `V2C:1740`) are
  not plane checks.
- Out of the plane path, `vop2_plane_atomic_update` does not refuse either; it
  clips and logs (for example a destination beyond the mode, `V2C:1211-1232`).
  Hardware-side failures (underrun, bus error) are not atomic-check refusals
  and are **not read** here.
- Consequence (inferred): an eight-plane `TEST_ONLY` commit on one CRTC passes
  the driver's own checks only when `nvps = 1`; with two CRTCs the driver
  refuses at the fifth plane of one CRTC. Eight windows across two CRTCs
  (4 + 4) are not refused by this check. The core's checks (zpos, possible
  CRTCs, framebuffer size) were not read.

## (c) AFBC and scaling restrictions per window type

- Window types (read from source, v6.18): Cluster windows have
  `WIN_FEATURE_AFBDC | WIN_FEATURE_CLUSTER`, `format_modifiers_afbc`, scale
  limit 4 up and 4 down, rotation 90/270 plus reflect X/Y (`V2R:1123-1195`).
  Esmart windows have `format_modifiers`, scale limit 8 up and 8 down, rotation
  `REFLECT_Y` only (`V2R:1199-1264`).
- Per-window checks that depend on the window type:
  - `rockchip_vop2_mod_supported` (`V2C:383-424`): on RK3588 a 10-bit
    `XRGB2101010`/`XBGR2101010` buffer needs an AFBC modifier
    (`V2C:402-408`), so such a buffer can only sit on a Cluster window. The
    Cluster-must-be-AFBC refusal at `V2C:391-398` applies to RK3568 only.
    This restricts which window may show which buffer.
  - The AFBC width alignment is a silent round-down (`V2C:1245-1249`), not a
    refusal. The Esmart `actual_w & 0xf == 1` downscale workaround is also a
    silent adjustment (`V2C:1236-1243`).
- The generic scale window in `vop2_plane_atomic_check` is 1/8..8 for **all**
  windows (`V2C:1005-1006`); the per-window `max_upscale_factor` and
  `max_downscale_factor` of 4 for Cluster are **not used in the check I read**.
  Whether they are used elsewhere (for example in scaling-mode selection) was
  not read: **still open** for the Cluster 4x limit.
- None of these restrictions counts windows. They constrain the content and
  the window type per plane, not how many of the eight may be active at once
  (read from source for the checks; the conclusion is inferred). In
  particular, an eight-window test that uses only linear 8-bit buffers at 1:1
  scale meets none of them.

## (d) Layer mixer and VP setup: a cap on active layers

- The mixer is programmed in `rk3568_vop2_setup_layer_mixer`
  (`V2R:2098-2271`), the `setup_overlay` op of RK3588 (`V2R:2457-2461`, chain
  `rk3568_vop2_setup_overlay` `V2R:2316-2341`).
- Port mux fields are set from the per-VP `nlayers`: PORT0 gets `vp0->nlayers -
  1`, PORT1 `vp0+vp1 - 1`, PORT2 `vp0+vp1+vp2 - 1`, and a VP with `nlayers = 0`
  gets the value 8 (`V2R:2132-2147`). **PORT3 is fixed to 7 on RK3588**
  (`V2R:2151-2152`). The mux fields address a single shared pool of eight
  layer slots; a VP's layer id is `normalized_zpos + ofs`, where `ofs` is the
  sum of `nlayers` of the lower-numbered VPs (`V2R:2158-2166`). Read
  from source, v6.18.
- So the cap on active layers per VP is exactly `nlayers`, enforced by the
  CRTC check in (b), and the sum over VPs cannot exceed 8 by construction
  (`win_size / nvps` each). The mixer code has no further check of its own:
  it uses `layer_id` without a bounds test. If `normalized_zpos` ever reached
  `nlayers` the slot would spill into the next VP's range; the CRTC check at
  `V2C:1832` is what prevents it (inferred: this relies on the core's
  `normalized_zpos` being 0..n-1, whose code was not read here).
- With `nvps = 3` the division gives 2 each, totalling 6 of the 8 slots
  (integer division, `V2C:2483`) and with VP3 absent the value 8 is written
  for it; whether the hardware then uses all eight slots was **not read**.
- The shared `OVL_LAYER_SEL` / `OVL_PORT_SEL` registers are updated under
  `ovl_lock` and wait for the previous VP's configuration to latch
  (`V2R:2262-2270`). This affects flip timing, not a refusal, and is covered by
  [rk3588-vop2-layer-wait-source.md](rk3588-vop2-layer-wait-source.md).

## Summary for Q4

| Question | Result | Tag |
|---|---|---|
| (a) windows and split | 8 windows, 4 VPs in the tables, all windows allowed on all VPs; layers split equally, `8 / nvps` per CRTC | read from source, v6.18 |
| (b) refusals | one count limit: `nplanes > nlayers` per CRTC (`V2C:1832`); no bandwidth, line-buffer, pairing or total-scaling check | read from source, v6.18 |
| (c) AFBC/scaling | per-plane content limits only; they do not count windows | read from source (checks), inferred (conclusion) |
| (d) mixer | no cap beyond `nlayers`; PORT3 mux fixed to 7; slots are one shared pool of 8 | read from source, v6.18 |

What this predicts for the sweep (inferred): on a board that exposes two CRTCs
(the T6 session records two), eight windows on **one** CRTC should be refused
at the fifth plane by `-EINVAL`, while four plus four across the two CRTCs
should pass this driver's checks. The sweep result must be read against that;
this doc does not state it as observed.

## Not read / still open

- DT wiring that decides `nvps` on the T6 (not read; inferred above from the
  recorded CRTC count).
- Whether the Cluster 4x scale limits are used outside the plane check
  (still open).
- DRM core checks (zpos normalisation, `drm_atomic_helper_check_planes`): not
  read here; see [rk3588-vop2-window-assign-source.md](rk3588-vop2-window-assign-source.md).
- Armbian patches to these two files: not read.
- Any hardware limit that is not an atomic-check refusal (underrun, bus
  bandwidth): not read.
