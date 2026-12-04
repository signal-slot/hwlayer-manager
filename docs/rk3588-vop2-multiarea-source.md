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
  2026-11-28, `docs/platform-capabilities.md` (RK3588 section)).

## What this doc adds: the vendor gate

Source: rockchip-linux/kernel, branch `develop-6.1`, commit
`77168c8d5ab82399f65a80e9f807b50ba37cf483`, file
`drivers/gpu/drm/rockchip/rockchip_drm_vop2.c`:
https://github.com/rockchip-linux/kernel/blob/77168c8d5ab82399f65a80e9f807b50ba37cf483/drivers/gpu/drm/rockchip/rockchip_drm_vop2.c

Fetch: the vendor `rockchip_drm_vop2.c` (20,043 lines) and
`rockchip_vop2_reg.c` (7,577 lines) were downloaded whole from the raw URL
of that commit into the dependency cache, so the line numbers below are exact
for that commit (an earlier web-fetch attempt of the same day had no line
numbers; its quotes match the text below).

- `struct vop2` has `bool support_multi_area;` (`rockchip_drm_vop2.c:1004`)
  and `vop2_bind()` sets it from the DT node:
  `of_property_read_bool(dev->of_node, "support-multi-area")` (`:19693`).
  *read from source (vendor develop-6.1 @ 77168c8d).*
- `vop2_win_init()` creates one `struct vop2_win` per table entry
  (`num_wins++`), then `if (!vop2->support_multi_area) continue;`
  (`:19000-19003`). Only with the flag does the loop over `win_data->area_size`
  add area windows (`area->type = DRM_PLANE_TYPE_OVERLAY` `:19012`,
  `area->area_id = j + 1` `:19031`). `registered_num_wins = num_wins` at
  `:19040`. *read from source (same file).*
- `vop2_plane_init()`: `if (!vop2->support_multi_area) { if (win->feature &
  WIN_FEATURE_CLUSTER_SUB) return -EACCES; }` (`:18027-18029`), under the
  comment "Some userspace software don't want cluster sub plane". *read from
  source (same file).*
- `vop2_create_crtc()` skips `win->parent` / `WIN_FEATURE_CLUSTER_SUB` windows
  when picking primary and cursor planes (`:18637`, `:18690`); they can only
  be overlay planes. A failed `vop2_plane_init` only warns, `failed to init
  overlay plane %s` (`:18838`). *read from source (same file).*
- `vop2_bind()` sizes the allocation as an upper bound ignoring the flag:
  `num_wins += win_data->area_size + 1` (`:19665`). *read from source.*
- Window table `rk3588_vop_win_data[]` (`rockchip_vop2_reg.c:6035`): 12
  entries. `Cluster0..3-win0` and `Cluster0..3-win1` (names at `:6037`, `:6069`,
  `:6097`, `:6128`, `:6156`, `:6188`, `:6216`, `:6247`), all `OVERLAY`; the
  `-win1` entries carry `WIN_FEATURE_AFBDC | WIN_FEATURE_CLUSTER_SUB`
  (`:6093`, `:6152`, `:6212`, `:6271`). `Esmart0/2/1/3-win0` (`:6275`,
  `:6307`, `:6340`, `:6372`) are `PRIMARY`, carry `WIN_FEATURE_MULTI_AREA` and
  `.area_size = ARRAY_SIZE(rk3568_area_data)` (`:6290`, `:6323`, `:6355`,
  `:6387`). `rk3568_area_data[]` has three entries, `rk3568_area1..3_data`
  (`:3866-3870`). *read from source (vendor `rockchip_vop2_reg.c`).*

Inferred:

- Vendor plane count depends on the DT flag. Without `support-multi-area`:
  4 Cluster win0 + 4 Esmart = 8 planes (the four `-win1` entries return
  `-EACCES`; no area windows exist). With it: 12 table windows plus
  4 Esmart x 3 areas = 24 registered windows, minus any that
  `vop2_plane_init` refuses for other reasons (AFBC disabled, Esmart line
  buffer mode; not read here). The exact plane count with the flag is therefore
  an upper bound of 24, not a confirmed figure.
- The board runs a mainline-based Armbian kernel
  (`6.18.55-current-rockchip64`, observed 2026-11-28,
  `docs/platform-capabilities.md` (RK3588 section); see `docs/rk3588-kernel-compare.md`), not
  the vendor 6.1 tree, so the vendor gate does not apply to it.
- A profile for this board should treat Cluster `win1` and Esmart multi-area
  as **not planes**; a vendor-kernel board would need a DT check, which KMS
  does not expose (plane names are visible only via debugfs, see
  `docs/rk3588-window-class-source.md`).

## Still open

- Whether Armbian patches (the running tree is mainline plus Armbian patches)
  add the vendor multi-area code. Nothing read here suggests it; no Armbian
  patch set was read (other items cover that).
- Which vendor windows `vop2_plane_init` refuses for reasons other than the
  flag (not read), so the vendor count with the flag is an upper bound.

## Q8 verdict

**Q8: answered** for the board and for mainline: Cluster win1 and Esmart
multi-area do **not** become DRM planes; each of the 8 windows is one plane.
*read from source (v6.18 mainline, existing docs) plus the recorded plane
list (observed 2026-11-27 and 2026-11-28).*

For the vendor 6.1 tree the answer is **conditional** (planes only with DT
`support-multi-area`; *read from source*, vendor `develop-6.1` @ 77168c8d); that tree is not what the board runs, so it does not change
the verdict.
