# RK3572 VOP2 driving DSI-1 and HDMI-A-1 at once: source note for WP5-07 (2026-12-20)

Read on a host on 2026-12-20. No board was touched, no code was run. The page
prepares the WP5-07 coexistence session on the Forlinx OK3572-C (DSI-1 under
the factory Weston, HDMI-A-1 under a second DRM client). It is portability
evidence only and claims nothing about M1, M2 or M3. Neighbouring notes:
[`rk3572-display-source.md`](rk3572-display-source.md),
[`rk3572-vop2-atomic-check-source.md`](rk3572-vop2-atomic-check-source.md),
[`rk3572-vop2-5plane-source-2026-12-14.md`](rk3572-vop2-5plane-source-2026-12-14.md).

Tags: **read from source (2026-12-20, file:function, pin)**, **inferred**,
**not measured**. Board facts are quoted from dated pages, never re-observed here.

## 1. Source pin read

- Tree: `rockchip-linux/kernel`, branch `develop-6.12`, commit
  `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2` (Makefile 6.12.69). This is the
  pin named in `rk3572-display-source.md` and the 5-plane note, so no mainline
  v6.18 fallback was needed (mainline has no `rk3572` at all, per
  `rk3572-display-source.md`).
- The OK3572-C runs a Forlinx `6.12.58` kernel (observed 2026-12-12,
  `observed/ok3572-c-2026-12-12.md`). Its tree is not public, so the pin is a
  stand-in; whether the board's files equal the pin is **not measured**. The
  board device tree is not public either; where a statement depends on it, it
  is marked.
- Files (paths under the pin): `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c`
  ("VV2", 20194 lines), `rockchip_vop2_reg.c` ("VREG"), `rockchip_drm_drv.c`,
  `arch/arm64/boot/dts/rockchip/rk3572.dtsi` ("DTSI"),
  `drivers/clk/rockchip/clk-rk3572.c` ("CLK"). Line numbers are counted on that copy.

## 2. Which video ports can drive DSI and HDMI

| Statement | Source | Tag |
|---|---|---|
| Two video ports only: `rk3572_vop` has `nr_vps = 2`; VP0 `dclk_max` 600 MHz, `max_output` 4096x4096; VP1 `dclk_max` 300 MHz, `max_output` 2048x2048 | `VREG:7460-7480`, `2277-2335` (VP1 at `2314-2315`) | read from source (2026-12-20, `rockchip_vop2_reg.c:rk3572_vop`, pin) |
| Each of the two ports lists the same four endpoints: RGB, DSI, eDP, HDMI; the DSI node has `dsi_in_vp0` and `dsi_in_vp1`, the HDMI node `hdmi_in_vp0` and `hdmi_in_vp1` | `DTSI:2990-3075`, `3178-3190`, `3286-3295` | read from source (2026-12-20, `rk3572.dtsi:vop_out`, pin) |
| An encoder's `possible_crtcs` is the OR of the CRTC masks of the ports its endpoints connect to; the DT does not say which VP is used, so both CRTCs are possible for both encoders. Which VP an output uses at a given time is the userspace (or the bootloader) choice | `rockchip_drm_drv.c:rockchip_drm_of_find_possible_crtcs`, `841-862`; callers `dw-mipi-dsi2-rockchip.c:1759`, `dw_hdmi_qp-rockchip.c:4965` | read from source (2026-12-20, pin) |
| `rockchip_drm_fix_encoder_possible_clones` marks encoders that share a CRTC as possible clones; it is only a mask, not a lock | `rockchip_drm_drv.c:2757-2765` | read from source (2026-12-20, pin) |
| The Forlinx manual offers "vp0 display hdmi" and "vp1 display mipi" in its U-Boot menu, so the boot wiring is likely HDMI on VP0 and DSI on VP1 | `rk3572-display-source.md` Q1 | read from source (manual, 2026-12-12); the board mapping is inferred there and **not measured** here |
| So HDMI on either VP and DSI on the other is allowed by the DT; both on one VP is only possible as a clone and is not what two clients want | VV2 and DTSI above | inferred |
| Limit that can bite: a 1080p-class DSI panel fits either VP; an HDMI mode with pixel clock above 300 MHz (above 1080p60, i.e. 4K) cannot be on VP1 (`MODE_CLOCK_HIGH`, `VV2:10474`) | `VV2:vop2_crtc_mode_valid`, `10465-10480` | read from source (2026-12-20, pin); the 1920x1080 sink mode of the KVM is quoted in earlier pages, not re-observed here |

## 3. How planes are assigned to VPs

- The window table gives each window a `possible_vp_mask`. Esmart0 is VP0 only,
  Esmart1 is VP1 only, Msmart0 VP0 only, Msmart1 VP1 only, Cluster0 and
  Cluster1 either VP, cursors one VP each (`VREG:5183-5493`; same rows as
  `rk3572-vop2-5plane-source-2026-12-14.md` §2). **Read from source (2026-12-20,
  `rockchip_vop2_reg.c:rk3572_vop_win_data`, pin).**
- `vop2_win_get_possible_crtcs` turns `possible_vp_mask` into the DRM plane's
  `possible_crtcs` (`VV2:18306-18324`), computed once in `vop2_create_crtc`
  when the planes are registered, so `possible_crtcs` is **fixed at probe**.
  **Read from source (2026-12-20, `rockchip_drm_vop2.c:vop2_win_get_possible_crtcs`, pin).**
- A DT `rockchip,plane-mask` per VP would pin windows, but on a VOP3-class
  part it is optional: with no plane mask the planes "can be switched between
  different CRTCs according to `drm_plane.possible_crtcs`" (`VV2:19365-19372`).
  The pinned `rk3572.dtsi` contains no plane-mask property. **Read from source
  (2026-12-20, `vop2_plane_mask_check`, `rk3572.dtsi`, pin)**; the board dts is
  **not measured**.
- `disable-win-move` (DT boolean, `VV2:19844`) pins an Overlay window to the lowest
  possible CRTC (`VV2:18978-18991`). The board listed planes 149 and 167 as
  possible on both CRTCs (observed 2026-12-14, per the 5-plane note), so it is
  unset there (inferred).
- The assignment can **move on a commit**: in `vop2_crtc_atomic_begin`
  each plane on the CRTC gets `win->vp_mask = BIT(vp->id)` (`VV2:15479`), and
  `vop3_setup_layer_sel_for_vp` programs the per-VP layer select, logging
  `must wait %s disabled and change vp_mask` if a window that is still enabled
  changes VP (`VV2:14560-14600`). **Read from source (2026-12-20, pin).**
  So a Cluster plane can go from one CRTC to the other, but the source
  expects it to be disabled first (two commits), and the move changes
  the `layer_sel` of both VPs (inferred from the per-VP `layer_sel` write).
- Consequence for two lessees: Cluster0, Cluster1 can be listed in a lease
  for either CRTC, but one window is one resource; give each Cluster to at most
  one lessee. Esmart0/Msmart0/Cursor0 only serve VP0, Esmart1/Msmart1/Cursor1
  only VP1 (inferred from the table). Which CRTC id is VP0 on the board is
  **not measured** here; CRTC 94 carries Esmart0 and 141 Esmart1 in the 2026-12-14 plane
  list (observed 2026-12-14, quoted), so 94 is likely VP0 (inferred).

## 4. Can a modeset on one VP disturb the other

| Shared resource | What the source shows | Tag |
|---|---|---|
| Register file and `cfg_done` | RK3572 is VOP3-class (`is_vop3` is true for everything but RK3568/RK3588, `VV2:1386-1392`). `vop2_cfg_done` for RK3572 sets the per-VP `cfg_done` bit (`VOP_MODULE_SET(vop2, vp, cfg_done, 1)`, `VV2:2241-2275`; VP0 bit 0 / `reg_done_bit` 4, VP1 `reg_done_bit` 5, `VREG:2301`, `2336`). The RK3568 workaround that read-modifies-writes the shared `CFG_DONE` register is in a separate function that is not used for RK3572. | read from source (2026-12-20, `vop2_cfg_done`, pin) |
| Overlay "port mux" | The shared `ovl_port_mux_cfg` writer `vop2_setup_port_mux` is called only on the non-VOP3 path (`VV2:15537-15540`). The RK3572 path calls `vop3_setup_layer_sel_for_vp`, a per-VP `layer_sel` register (`VV2:14560-14600`, ovl regs per VP at `VREG:1474-1484`). So a commit on one VP does not rewrite the other VP's mux. | read from source (2026-12-20, pin); the claim that no hidden global register is touched is inferred |
| Window move | A window that changes VP (Cluster only) touches both VPs; see §3. A lessee that keeps to its own Esmart/Msmart/Cursor planes does not move any window. | inferred |
| Bus clock `aclk` | "all vp/crtc share one vop aclk"; `vop2_set_aclk_rate` acts only for the first active CRTC (`VV2:1762-1783`), with DT rates 500/594/702 MHz (`DTSI:2976-2978`). The mode is chosen per pixel clock and bandwidth (`VV2:1744-1760`). Enabling a second VP can change the aclk rate while the first scans out; whether this glitches the first picture is not stated. | read from source (2026-12-20, pin); effect **not measured** |
| Power domain | The VOP sits in one domain (`RK3572_PD_VOP_PRE`, `DTSI:2979`); the first enable powers it, the last disable powers it down. A VP's disable never powers it off while the other is active (`vop2->active_vp_mask`, `VV2:2310`). | read from source (2026-12-20, pin) for the mask; the power-off path is inferred |
| `dclk` source for DSI | `dclk_vp0`/`dclk_vp1` are muxes over the `dclk_vpN_src` composites, whose parent is one of GPLL, CPLL, VPLL, BPLL (`CLK:1468-1479`, `CLK_SET_RATE_NO_REPARENT`). The parent is whatever the clock tree or the board dts sets. | read from source (2026-12-20, `clk-rk3572.c`, pin) |
| `dclk` source for HDMI | The `display-subsystem` node names the HDMI PHY (`hdptxphy`) as clock `hdmi0_phy_pll` (`DTSI:1046-1049`), so `vop2_extend_clk_init` builds one extend-PLL entry. In `vop2_crtc_atomic_enable` the HDMI VP takes the PHY PLL as `dclk` parent unless the mode is above 4K60 or RK3572 YUV420 4K60 (`vop2_is_dclk_switch_to_cru_pll`, `VV2:6261-6286`), then the CRU `dclk_vpN_src`. The DSI branch of `vop2_clk_set_parent_extend` does nothing (only HDMI0, HDMI1 and DP have branches, `VV2:6459-6575`), so DSI's `dclk` never sits on the HDMI PHY PLL. | read from source (2026-12-20, pin) |
| PLL sharing HDMI vs DSI | The DSI link clock comes from its own D-PHY (`mipitx_dphy`, `DTSI:3260-3270`). The only shared PLL object the driver arbitrates is the HDMI PHY PLL, and it errors out with `-EBUSY` (`hdmi0: phy pll is used by vpX`) only when **another VP** already holds it and no second PHY PLL exists (`VV2:6481-6492`). With one HDMI output and a DSI VP this should not trigger. | read from source (2026-12-20, pin); inferred for the case of this board |
| CRU PLL shared by the two `dclk_vpN_src` | If both `dclk_vp0_src` and `dclk_vp1_src` use the same CRU PLL (for example VPLL), the second `clk_set_rate` may be refused or may shift the first output's `dclk`, since the composite divider is only 8 bits wide and the clock core does not retune a PLL that has other users. The driver does not coordinate this. Which parent the board uses is **not measured**. | inferred (clock core behaviour is not read here) |
| Disable path | `vop2_crtc_atomic_disable` clears the VP's own interface bits, calls `vop2_cfg_done` and waits for the frame-start of that VP, then releases the HDMI PHY PLL claim (`VV2:6686-6830`). It does not touch the other VP. | read from source (2026-12-20, pin) |

## 5. Can a lessee's commit on its own CRTC be refused for state on the other CRTC

- `vop2_crtc_atomic_check` (`VV2:12938-13006`) reads only the CRTC's own state,
  its VP and `vop2` flags; it returns 0 and has no other-CRTC test. The 5-plane
  note found no plane-count rule either. **Read from source (2026-12-20,
  `vop2_crtc_atomic_check`, pin).**
- The commit-time failures that look at global state are the HDMI PHY PLL claim
  (`-EBUSY`, only when another VP holds the PLL, §4) and the per-window VP-move
  error (§3). Neither applies to a lessee that keeps its own planes and its own
  output. **Read from source (2026-12-20, pin); inferred for the lessee case.**
- DRM core rules: a lessee's atomic state only contains leased objects, and the
  core (not this driver) rejects objects outside the lease. The check
  `drm_atomic_helper_check_modeset` may add the other connectors on a shared
  CRTC to the state; with one connector per CRTC this does not reach the other
  lessee. **Inferred** (core code is not part of this read; the CM4 evidence in
  `observed/bcm2711-cm4-coexistence-2026-12-08.md` is a different driver).
- `dclk` rate failures: `rockchip_drm_dclk_set_rate` is called in
  `vop2_crtc_atomic_enable` after the check (`VV2:12693`), so a rate the clock
  tree cannot give shows up as a failed or off-rate enable at commit, not as a
  refusal in `TEST_ONLY`. **Read from source (2026-12-20, pin)**; the
  function body is in the vendor tree outside this read: **not measured**.
- A `TEST_ONLY` commit by a lessee therefore cannot show the PLL or `dclk`
  conflicts (inferred).

## 6. Inferred risks for the session

Case (a): Weston on DSI-1 plus a harness on HDMI-A-1, both start orders.

- The two clients are not two lessees. Both want master of card0; the kernel
  decides, not VOP2. This note does not read the DRM master code (that is item
  `drm-master-contention-source`). From VOP2's side, if the second client did
  get master, it would drive HDMI-A-1 on the CRTC that is free and the commit
  would not be refused by the CRTC check (§5). **Inferred.**
- If the harness takes the CRTC Weston uses (a legacy `drmModeSetCrtc` that
  picks CRTC 0), it would reprogram the other VP's `layer_sel` and `dclk` and the
  panel picture could change. The harness should pick the CRTC from the
  connector's encoder `possible_crtcs`, and the source gives both VPs as
  possible for both outputs (§2). **Inferred.**
- Weston has already claimed the Esmart/Cluster planes it needs; a harness
  that grabs a Cluster plane Weston holds would hit the window-move error
  (§3). **Inferred.**
- The first `aclk` change when the second VP comes up (§4) may disturb the
  already running DSI picture for one or a few frames. **Inferred; not measured.**

Case (b): drm-lease-manager leasing HDMI-A-1 and DSI-1 to two harness instances.

- Lease objects must give each lessee one connector, its CRTC and the planes
  that VP can use, with no plane shared. Prefer Esmart0 (+Cursor0) to the
  VP0 lessee and Esmart1 (+Cursor1) to the VP1 lessee; give a Cluster to
  only one. **Inferred from the table in §3.**
- The VP choice should be decided before leasing: HDMI on VP0 and DSI on VP1
  matches the vendor U-Boot menu, and keeps HDMI mode limits wide (VP1 caps at
  300 MHz). If the lease config puts HDMI on VP1, 1080p60 (148.5 MHz) is still
  inside the cap. **Inferred.**
- A lessee's `TEST_ONLY` can pass while its enable fails on `dclk` (§5). The
  session should read the kernel log after each start and treat a log line
  naming the PHY PLL or a `dclk` set-rate result as the evidence of a
  conflict. **Inferred.**
- The lessee that leaves (a harness exits) triggers `vop2_crtc_atomic_disable`
  for its VP, which does not touch the other VP (§4). The core may still disable the CRTC
  when the lease is revoked; this is the same path. **Inferred.**
- Whether DSI-1 with Weston stopped holds its picture when only the HDMI
  lessee modesets is **not measured**.

## 7. What was not read

Not read: the DRM core lease and master code, the Forlinx board dts and kernel
tree, the clock core's rate propagation, the HDMI and DSI encoder `atomic_enable`
bodies beyond what is cited, and `rockchip_drm_dclk_set_rate`. Nothing on
a board was run. No milestone is claimed.
