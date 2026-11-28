# RK3588 VOP2: Cluster win1 and Esmart multi-area as DRM planes (RK Q8)

Written 2026-11-29 (host UTC) for plan #467, item `rk-multiarea-source`. It
answers Q8 of `docs/rk3588-backend-design.md` section 7. No board was used and
no code was run.

Tags: **read from source** names a file, function and ref (line numbers where
the reader could count them); **observed (date)** only cites a recorded fixture
with its recording date; **inferred** is a conclusion drawn here.

## What the existing docs already settle

The mainline half of Q8 is settled by `docs/rk3588-window-class-source.md`
(section Q8) and `docs/rk3588-mainline-source.md`. This doc does not repeat
their line tables, it only restates the result:

- Mainline `v6.18`: `rk3588_vop_win_data[]` has eight entries (Cluster0..3
  `-win0`, Esmart0..3 `-win0`), no `win1` and no multi-area entry;
  `vop2_win_init` sets `registered_num_wins` to the table size, so exactly 8
  planes exist. *read from source (v6.18,
  `rockchip_vop2_reg.c:1121-1269`, `rockchip_drm_vop2.c:2551-2578`), as cited
  in `docs/rk3588-window-class-source.md`.*
  Ref: https://github.com/torvalds/linux/tree/v6.18/drivers/gpu/drm/rockchip
- Vendor `develop-6.1`: the table has 12 windows (each Cluster has a
  `CLUSTER_MAIN` and a `CLUSTER_SUB` entry, Esmart has
  `WIN_FEATURE_MULTI_AREA`). Whether those become planes was marked "not
  re-verified" in `docs/rk3588-vendor-vop2-source.md` (sections 1 and 8).
  *read from source (vendor `rockchip_vop2_reg.c`), as cited there.*
- Recorded plane list (observed 2026-11-27, kernel `6.18.55-current-rockchip64`):
  `crates/composition-drm/tests/data/rk3588/probe-raw-2026-11-27.txt` lists the
  planes of the board. Per `docs/rk3588-window-class-source.md` the board shows
  8 planes, zpos 0..=7, names `Cluster0-win0`..`Esmart3-win0` (observed
  2026-11-28, `docs/observed/rk3588-topology.md`).

## What this doc adds: the vendor gate

Source: rockchip-linux/kernel, branch `develop-6.1`, commit
`77168c8d5ab82399f65a80e9f807b50ba37cf483`, file
`drivers/gpu/drm/rockchip/rockchip_drm_vop2.c`:
https://github.com/rockchip-linux/kernel/blob/77168c8d5ab82399f65a80e9f807b50ba37cf483/drivers/gpu/drm/rockchip/rockchip_drm_vop2.c

Fetch: one attempt only. A clone and `curl` of the raw file were refused by the
sandbox (no approval possible unattended); the one attempt that worked was the
web-fetch agent on the raw URL, as in `docs/rk3588-vendor-vop2-source.md`. It
returns clipped chunks with **no line numbers**, so the claims below name the
function and give quoted text, not line numbers. Parts of the 620,964-character
file were summarised, not read verbatim (about characters 179,698-279,698 and
499,698-539,698) and characters 279,698-499,698 were not read. The vendor
`rockchip_vop2_reg.c` was not re-fetched in this run.

- `struct vop2` has `bool support_multi_area;`, and `vop2_bind()` sets it from
  the DT property: `vop2->support_multi_area =
  of_property_read_bool(dev->of_node, "support-multi-area");`. It is read
  before `vop2_win_init()`. *read from source (vendor develop-6.1 @
  77168c8d, `vop2_bind`; line not counted).*
- `vop2_win_init()` creates a `struct vop2_win` for each hardware window, then
  `if (!vop2->support_multi_area) continue;`. Only with the flag does the loop
  over `win_data->area_size` create area windows (`area->parent = win`, type
  `DRM_PLANE_TYPE_OVERLAY`, `area_id = j + 1`, same `win_id`/`phys_id`,
  name = parent name plus area number), each with its own `plane_id` and
  counted in `num_wins`. `vop2->registered_num_wins = num_wins` follows. *read
  from source (same file, `vop2_win_init`; line not counted).*
- `vop2_plane_init()` has a second gate: `if (!vop2->support_multi_area) { if
  (win->feature & WIN_FEATURE_CLUSTER_SUB) return -EACCES; }`, commented "Some
  userspace software don't want cluster sub plane". *read from source (same
  file, `vop2_plane_init`).*
- `vop2_create_crtc()` skips windows with `win->parent` or
  `WIN_FEATURE_CLUSTER_SUB` when picking primary and cursor planes, so these
  windows can only become **overlay** planes; the overlay loop runs over
  `registered_num_wins`, and a failed `vop2_plane_init` only warns (`failed to
  init overlay plane`). *read from source (same file, `vop2_create_crtc`).*
- `vop2_bind()` sizes the allocation as an upper bound ignoring the flag
  (`num_wins += win_data->area_size + 1`). *read from source (same file).*

Inferred:

- Vendor plane count depends on the DT flag: without `support-multi-area` the
  Esmart multi-area windows are never created and Cluster `win1` entries are
  refused with `-EACCES`, giving 8 planes; with it the vendor tree can
  register up to 12 planes (4 Cluster win0, 4 Cluster win1, 4 Esmart; plus any
  Esmart `area` windows the vendor table lists via `area_size`, whose count was
  not read here). The exact total with the flag is therefore **not** confirmed
  by this read.
- The board runs a mainline-based Armbian kernel
  (`6.18.55-current-rockchip64`, observed 2026-11-28,
  `docs/observed/rk3588-topology.md`; see `docs/rk3588-kernel-compare.md`), not
  the vendor 6.1 tree, so the vendor gate does not apply to it.
- A profile for this board should treat Cluster `win1` and Esmart multi-area
  as **not planes**; a vendor-kernel board would need a DT check, which KMS
  does not expose (the plane names `...-win1`/area suffix are visible only via
  debugfs, see `docs/rk3588-window-class-source.md`).

## Still open

- Whether Armbian patches (the running tree is mainline plus Armbian patches)
  add the vendor multi-area code. Nothing read here suggests it; no Armbian
  patch set was read (other items cover that).
- Vendor line numbers, and the vendor `area_size` per window (needs
  `rockchip_vop2_reg.c`, not re-fetched).

## Q8 verdict

**Q8: answered** for the board and for mainline: Cluster win1 and Esmart
multi-area do **not** become DRM planes; each of the 8 windows is one plane.
*read from source (v6.18 mainline, existing docs) plus the recorded plane
list (observed 2026-11-27 and 2026-11-28).*

For the vendor 6.1 tree the answer is **conditional** (planes only with DT
`support-multi-area`; *read from source*, vendor `develop-6.1` @ 77168c8d, no
line numbers); that tree is not what the board runs, so it does not change
the verdict.
