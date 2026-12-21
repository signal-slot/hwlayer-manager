# RK3572 on a mainline Linux kernel: could it drive the OK3572-C displays without the permission bypass?

Date: 2026-12-20. Host only, no board access, no kernel built or booted. Portability evidence only,
never M1, M2 or M3.

Why: the roadmap step after plan #474 is WP5-07 coexistence on the OK3572-C on a kernel without
Rockchip's `CONFIG_DRM_IGNORE_IOTCL_PERMIT`. Two routes exist: the vendor kernel with the option
off ([`ok3572-kernel-without-permit-bypass-source.md`](ok3572-kernel-without-permit-bypass-source.md),
[`rk3572-drm-ignore-ioctl-permit-source.md`](rk3572-drm-ignore-ioctl-permit-source.md)), or a
**mainline** kernel, which has no such option at all. This note answers the mainline route by reading
mainline source only.

Tags: **read from source** (a file at the pin below), **observed <date>** (an existing dated record,
named), **inferred**, **not measured**.

## 0. Source pin

- Tree: `torvalds/linux`, tag **v7.3** — the newest **final** release tag listable on 2026-12-20
  (`v7.4-rc7` and newer are release candidates, not releases). Commit
  **`c03c1a14507dfaf8b856c2608f9ac216021fc222`** (message "Linux 7.3"; annotated tag object
  `091b06388b117fefdcb63336ac09956a4914b961`). The top-level `Makefile` at that commit says
  7.3.0. Read from source, 2026-12-20.
- Method: bounded raw fetches (`raw.githubusercontent.com/torvalds/linux/<commit>/<path>`) into the
  dependency cache, plus one GitHub API directory listing. No clone. Files read (11, all at the pin):
  `Makefile`, `drivers/gpu/drm/Kconfig`, `drivers/gpu/drm/drm_ioctl.c`, `drivers/gpu/drm/drm_lease.c`,
  `drivers/gpu/drm/rockchip/{Kconfig,Makefile,rockchip_vop2_reg.c,rockchip_drm_drv.c,dw-mipi-dsi2-rockchip.c,dw_hdmi_qp-rockchip.c}`,
  `arch/arm64/boot/dts/rockchip/rk3576.dtsi`. Directory listing: `arch/arm64/boot/dts/rockchip/`
  (347 entries whose name contains `dts`).
- This is newer than the pin the earlier note used: [`rk3572-display-source.md`](rk3572-display-source.md)
  (2026-12-12) compared `rockchip_vop2_reg.c` at v6.18 and HEAD, found no `rk3572`, and left open
  "**unknown** whether any other mainline file (devicetree, clock driver) carries the SoC". This note
  closes that gap for the devicetree directory, the DSI/HDMI glue drivers and the DRM Kconfig at v7.3.
- The board runs a Forlinx vendor kernel 6.12.58 with `CONFIG_DRM_IGNORE_IOTCL_PERMIT=y`
  (observed 2026-12-20, `3ec4792b:docs/observed/ok3572-c-coexistence-2026-12-20.md` kernel table; the vendor-tree
  facts below about RK3572 hardware come from the vendor pin cited there and in
  `rk3572-display-source.md`, not from mainline).

## 1. VOP2: is there an RK3572 (or usable RK3576-family) entry?

**No RK3572 entry. An RK3576 entry exists but does not match the board's VOP2 hardware.**

- `drivers/gpu/drm/rockchip/rockchip_vop2_reg.c`, `vop2_dt_match[]` (lines 2581-2597): exactly four
  compatibles — `rockchip,rk3566-vop` (:2583), `rockchip,rk3568-vop` (:2586), `rockchip,rk3576-vop`
  (:2589), `rockchip,rk3588-vop` (:2592). `grep -c rk3572` over the file: 0. Read from source (v7.3).
- `rk3576_vop` (:2542-2559): `VOP_VERSION_RK3576`, `nr_vps = 3` (:2545), windows are Cluster and
  Esmart only (`rk3576_vop_win_data` :852); `grep -ci msmart` over the file: 0. Read from source (v7.3).
- The board's own VOP2, from the vendor tree (`rk3572.dtsi` node `vop: vop@27500000`,
  `compatible = "rockchip,rk3572-vop"`, base **0x27500000**, three interrupts `vop-sys`/`vop-vp0`/
  `vop-vp1`, **two** video ports; window set includes **Msmart** and Cursor): read from source in the
  vendor tree per [`rk3572-display-source.md`](rk3572-display-source.md) §Q1 (vendor pin
  `470f9dccbdc4`; the vendor tree was not re-read here).
- Consequence: the RK3572 VOP2 differs from the RK3576 one mainline knows — different register base,
  two video ports instead of three, and a window class (Msmart) the mainline VOP2 register file has no
  table for. Porting would mean a new `vop2_data` table plus driver changes for Msmart, not just a
  dts (inferred from the two sources above; the size of the port is **not measured**).

## 2. DSI and HDMI controller support

Mainline has the RK3576-family DSI and HDMI glue, **not** RK3572 compatibles.

- DSI: `drivers/gpu/drm/rockchip/dw-mipi-dsi2-rockchip.c`, match table (:492-500):
  `rockchip,rk3576-mipi-dsi2`, `rockchip,rk3588-mipi-dsi2`. Built by
  `CONFIG_ROCKCHIP_DW_MIPI_DSI2` (`rockchip/Makefile:16`; Kconfig help: "enable MIPI DSI on RK3576 or
  RK3588 based SoC", `rockchip/Kconfig:103-110`). `rk3576.dtsi` has `dsi: dsi@27d80000`,
  `compatible = "rockchip,rk3576-mipi-dsi2"` (:1430-1431). Read from source (v7.3).
- HDMI: `drivers/gpu/drm/rockchip/dw_hdmi_qp-rockchip.c`, match table (:539-548):
  `rockchip,rk3576-dw-hdmi-qp`, `rockchip,rk3588-dw-hdmi-qp`. Built by `CONFIG_ROCKCHIP_DW_HDMI_QP`
  (`rockchip/Makefile:14`; Kconfig :86-92). `rk3576.dtsi` has `hdmi: hdmi@27da0000`,
  `compatible = "rockchip,rk3576-dw-hdmi-qp"` (:1458-1459). Read from source (v7.3).
- The board's connectors are `DSI-1` and `HDMI-A-1` on `card0`, and the board likely wires HDMI on
  VP0 and MIPI DSI on VP1 (observed 2026-12-20, connector table in
  `3ec4792b:docs/observed/ok3572-c-coexistence-2026-12-20.md`; wiring **inferred** there from the Forlinx manual,
  per `rk3572-display-source.md`). Which controller IP the vendor kernel binds to those connectors:
  **not measured** (the board dts is not public and the vendor DSI/HDMI nodes were not read for this
  note). Whether the RK3572's DSI/HDMI blocks are register-compatible with the RK3576 `mipi-dsi2` /
  `dw-hdmi-qp` blocks: **not measured**; **inferred** unlikely to be a drop-in, because the RK3572's
  VOP2 register map already differs from RK3576's (§1, read from source both sides).

## 3. Device tree for the SoC or the board

**None.** Read from source (v7.3, GitHub API listing of `arch/arm64/boot/dts/rockchip/`, 347 entries
whose name contains `dts`, 2026-12-20):

- No listed name contains `rk3572`. There is no `rk3572.dtsi` and no OK3572-C board dts.
- `rk3576.dtsi` plus 18 further `rk3576-*` entries exist (board dts and dtsi/dtso fragments; e.g.
  `rk3576-nanopi-r76s.dts`). `rk3576.dtsi` also carries `display_subsystem` with
  `compatible = "rockchip,display-subsystem"` (:391-392), which `rockchip_drm_drv.c` matches
  (`rockchip_drm_dt_ids`, :498-499). Read from source.
- `rk3576.dtsi`'s display nodes depend on SoC blocks referenced as `&cru`, `&power`, `&vo0_grf`,
  `&mipidcphy`, `&hdptxphy` (read from source, the nodes quoted in §2). Whether mainline carries
  RK3572 equivalents of those clock/power/GRF/PHY blocks, or RK3576 ones that fit RK3572 silicon:
  **not measured** (outside the files this note read; the 2026-12-12 note left the same gap open).

## 4. What a lessee needs on a kernel without the bypass

Mainline has no `CONFIG_DRM_IGNORE_IOTCL_PERMIT` at all: `grep` for `IOTCL`/`IGNORE` over
`drivers/gpu/drm/Kconfig` (372 lines), `drm_ioctl.c` and `drm_lease.c` at v7.3 finds nothing, and
`drm_ioctl_permit()` (`drm_ioctl.c:611-633`) applies its checks unconditionally, with no `#ifdef`.
Read from source (v7.3). So on mainline the gate is always on, and the design that works with it is
the lease design (conclusion of `rk3572-drm-ignore-ioctl-permit-source.md` §4(c), whose upstream
semantics hold at v7.3 as far as read here):

1. **The lease manager must hold device master when it creates leases.** `DRM_IOCTL_MODE_CREATE_LEASE`
   (and `GET_LEASE`, `REVOKE_LEASE`) carry `DRM_MASTER` (`drm_ioctl.c:744,746,747`), checked at
   `drm_ioctl.c:813` via `drm_ioctl_permit()` (`DRM_MASTER` branch, :622-624: `-EACCES` unless
   `drm_is_current_master()`). The handler then takes `drm_file_get_master(lessor_priv)`
   (`drm_lease.c:499`) and refuses sub-leases (`drm_lease.c:500`). Read from source (v7.3). So
   drm-lease-manager must open its card before any other fd takes master, or be given master.
2. **Each lessee fd is master of its lease and needs no further privilege.** `drm_mode_create_lease_ioctl()`
   clones a file for the lessee and sets `lessee_priv->master = lessee`, `is_master = 1`,
   `authenticated = 1` (`drm_lease.c:555-562`). That lessee then passes the same `DRM_MASTER` gate for
   `SETCRTC` (:687), `PAGE_FLIP` (:706) and `ATOMIC` (:714) on leased objects, confined by the lease
   checks. Read from source (v7.3).
3. **No kernel option, no vendor hook.** Nothing Rockchip-specific in `rockchip_drm_drv.c` touches
   `drm_ioctl_permit`, master or leases (`grep`: 0 hits for `rk3572`; the file's own match table is
   only `rockchip,display-subsystem`). Read from source (v7.3).

Whether the real board run works this way on this SoC: **not measured** — and per §1-3 it cannot even
boot a display path on mainline today.

## 5. What is missing for the OK3572-C on mainline

| # | Missing / unknown | Tag |
|---|---|---|
| 1 | No `rk3572` entry in the VOP2 match table; the RK3576 table has 3 VPs and no Msmart, the chip has 2 VPs plus Msmart at a different register base | read from source (v7.3 `rockchip_vop2_reg.c`; vendor side per `rk3572-display-source.md`) |
| 2 | No `rk3572` compatible in the DSI2 or DW-HDMI-QP glue drivers | read from source (v7.3) |
| 3 | No `rk3572.dtsi`, no OK3572-C board dts anywhere in `arch/arm64/boot/dts/rockchip/` | read from source (v7.3 directory listing) |
| 4 | Whether mainline has RK3572 (or RK3576-fit) clock, pinctrl, GRF, power-domain and DSI/HDMI-PHY drivers that a hand-written dts could use | not measured (files outside this note's read set) |
| 5 | Whether the board's DSI-1 / HDMI-A-1 controller blocks are register-compatible with `rk3576-mipi-dsi2` / `rk3576-dw-hdmi-qp` | not measured (board dts not public, vendor nodes not read) |
| 6 | Effort to port (new `vop2_data` table, Msmart support, dts, SoC bring-up) | not measured; inferred to be a real port, not a config change |
| 7 | Any of this on a board | not measured; no board touched by this note |

**Conclusion (inferred from 1-3, read from source):** a mainline kernel at v7.3 cannot drive the
OK3572-C displays — the SoC is identified nowhere in the display stack or the devicetrees, and its
VOP2 differs from the RK3576 one mainline knows. This confirms and extends the 2026-12-12 finding in
`rk3572-display-source.md` (which covered only `rockchip_vop2_reg.c` at v6.18/HEAD) to the devicetree
directory and the DSI/HDMI glue at a newer pin. The mainline route is therefore **not a shortcut** to
the roadmap's no-bypass step: that step stays the vendor kernel with `CONFIG_DRM_IGNORE_IOTCL_PERMIT`
cleared (`ok3572-kernel-without-permit-bypass-source.md`), on which a lessee run needs no permission
bypass by design (§4).

## Reproduce the source reads

```
# pin resolution (tag -> commit)
curl -sS "https://api.github.com/repos/torvalds/linux/git/ref/tags/v7.3"   # tag object
curl -sS "https://api.github.com/repos/torvalds/linux/commits/v7.3"        # commit c03c1a14...
# raw files (SHA = c03c1a14507dfaf8b856c2608f9ac216021fc222)
curl -sS "https://raw.githubusercontent.com/torvalds/linux/$SHA/<path>"    # the 11 files in §0
# dts directory listing
curl -sS "https://api.github.com/repos/torvalds/linux/contents/arch/arm64/boot/dts/rockchip?ref=$SHA"
grep -rn 'rk3572' <files>            # 0 hits everywhere (§1-3)
grep -in 'IOTCL\|IGNORE' <drm files> # 0 hits (§4)
```

Rate limits on `raw.githubusercontent.com` (HTTP 429) were hit on 2026-12-20 and handled with retries;
nothing else was needed.