# VOP2 at v6.18.55: why AFBC Cluster 33 plus four Esmart planes is refused with EINVAL (read from source, 2026-12-15)

Read 2026-12-15 on a host. No board was used, no code was run on a device, and no
device was touched. This page answers the "why" of lead L-d's open refusal: on the
NanoPC-T6 (RK3588), with an AFBC composition buffer (modifier `0x0800000000000041`)
on primary Cluster 33, every `TEST_ONLY` trial that adds Esmart 57 as a fifth active
plane next to Esmart 63, 69 and 75 was refused with `EINVAL` (25 of 25), and dmesg
printed nothing (observed 2026-12-15,
[`liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md`](liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md) §5).
It is portability evidence only. It makes no M1, M2 or M3 claim.

Tags: **read from source** (a statement of a file at the pinned tag, with line
numbers counted on that copy), **inferred** (reasoning from more than one source row,
or from a source row plus a quoted board fact), **observed** (a dated board fact
quoted from an existing page with its date; this page adds none), **not measured**.

## 1. Answer in short

- The refusal is the per-CRTC layer budget in `vop2_crtc_atomic_check`
  (`rockchip_drm_vop2.c`): it counts every plane attached to the CRTC and returns
  `-EINVAL` when `nplanes > vp->nlayers`, with no message of its own (read from
  source, `V2C:1819-1839`, test at `V2C:1835-1836`).
- `vp->nlayers = win_size / nvps` is fixed at probe: 8 windows on RK3588 divided by
  the number of video ports that have an output in the device tree (read from source,
  `V2C:2478-2487`, `REG:2565-2574`). The board exposes two CRTCs, so the budget is
  `8 / 2 = 4` (inferred; the board's device tree was not read for this page).
- Cluster 33 plus Esmart 63, 69, 75 is four planes and passes; adding Esmart 57 makes
  five and fails. AFBC, the SPARSE bit, the window class and the buffer size play no
  part in that test (read from source: the test reads only the plane mask and
  `nlayers`; the conclusion for this board is inferred).
- It is the same refusal that the 2026-12-14 sweep saw with **linear** buffers: a
  fifth plane on CRTC 81 refused with `[CRTC:81:video_port0] atomic driver check failed`
  and `-22`, for every window size and format tried (observed 2026-12-14,
  [`rk3588-vop2-session-2026-12-14.md`](rk3588-vop2-session-2026-12-14.md) §2.2). So the
  AFBC composition buffer did not create a new limit; it only made Cluster 33 usable,
  which moved the composition target into the four-plane budget (inferred).
- No other `-EINVAL` path in the files read fits the observation (§4) (read from
  source for each path; the elimination is inferred).

## 2. Source pin

- Tree: Linux stable, mirror `gregkh/linux`, tag `v6.18.55`, tag object
  `5c70e682251f50354711645fd494be38495f46ec`, peeled commit
  `725bd2f3c81d54edccb66fead01d4c0c222e2231` (read from source: `git ls-remote` of the
  tag, 2026-12-15). This is the same pin as
  [`rk3588-vop2-afbc-source-2026-12-14.md`](rk3588-vop2-afbc-source-2026-12-14.md).
- Files were fetched one by one at that commit into the dependency cache; line numbers
  are counted on those copies:

  | Short | File | Lines | sha256 (first 16) |
  |---|---|---|---|
  | `V2C` | `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` | 2796 | `75ad7a38cfb51ebe` |
  | `REG` | `drivers/gpu/drm/rockchip/rockchip_vop2_reg.c` | 2622 | `31fcc3a4faf842dc` |
  | `VH` | `drivers/gpu/drm/rockchip/rockchip_drm_vop2.h` | 866 | `7f9afbb90c999824` |
  | `RFB` | `drivers/gpu/drm/rockchip/rockchip_drm_fb.c` | | |
  | `DAH` | `drivers/gpu/drm/drm_atomic_helper.c` | 4078 | |
  | `DAT` | `drivers/gpu/drm/drm_atomic.c` | 1922 | |
  | `DAU` | `drivers/gpu/drm/drm_atomic_uapi.c` | | |
  | `GFB` | `drivers/gpu/drm/drm_gem_framebuffer_helper.c` | | |
  | `HAH` | `include/drm/drm_atomic_helper.h` | | |
  | `HPL` | `include/drm/drm_plane.h` | | |
  | `HPR` | `include/drm/drm_print.h` | | |

- Board kernel: `6.18.55-current-rockchip64` (Armbian `current`), observed 2026-12-15
  (the SESSION line of the afbc-comp page). Armbian's `current` branch of the
  `rockchip64` family is kernel 6.18 (read from source: `armbian/build` commit
  `7a4aa9bbdcd68756ed3fac29377b610171e8e88c`, committed 2026-12-15,
  `config/sources/families/include/rockchip64_common.inc`, `current)` case,
  `KERNEL_MAJOR_MINOR="6.18"`).
- Armbian patches at that commit, `patch/kernel/archive/rockchip64-6.18` (223
  entries): no patch names `rockchip_drm_vop2` or `rockchip_vop2_reg` (read from
  source: `grep -rl` over the directory finds nothing). The patches with a
  `drivers/gpu/drm/rockchip` hunk are `rk3308-vop-output.patch`,
  `rk3308-internal-rgb-lcdc.patch`, `general-drm-rockchip-Set-dma-mask-to-64-bit.patch`,
  `general-hdmi-clock-fixes.patch` and
  `rk3588-Revert-drm-rockchip-dw_hdmi_qp-remove-attach-encoder-call.patch`; the one
  `afbc` match is in `general-hdmi-clock-fixes.patch` (read from source: file names
  from `grep -rl`; the hunks were not read line by line). So the stable-tag VOP2
  files stand for the board's kernel (inferred). Not covered: patches applied from
  outside that directory, and the exact `armbian/build` commit the board image was
  built from (not measured). This agrees with the 2026-12-14 re-check at an earlier
  `armbian/build` commit (`rk3588-vop2-afbc-source-2026-12-14.md` §7).

## 3. The check that fires: per-CRTC layer budget

### 3.1 The test

Short quote, `V2C:1819-1839` (read from source):

```c
static int vop2_crtc_atomic_check(struct drm_crtc *crtc,
				  struct drm_atomic_state *state)
{
	...
	ret = vop2_crtc_atomic_check_gamma(vp, crtc, state, crtc_state);
	if (ret)
		return ret;

	drm_atomic_crtc_state_for_each_plane(plane, crtc_state)
		nplanes++;

	if (nplanes > vp->nlayers)
		return -EINVAL;

	return 0;
}
```

| Statement | Source | Tag |
|---|---|---|
| `vop2_crtc_atomic_check` is the CRTC `.atomic_check` hook of VOP2 | `V2C:1878` | read from source |
| It first runs `vop2_crtc_atomic_check_gamma`, then counts the planes of the new CRTC state and returns `-EINVAL` when `nplanes > vp->nlayers`. The refusal prints nothing in the driver | `V2C:1829-1836` | read from source |
| `drm_atomic_crtc_state_for_each_plane` walks `crtc_state->plane_mask` | `HAH:213-214`, `HPL:965-967` | read from source |
| A plane enters a CRTC's `plane_mask` when its `CRTC_ID` is set to that CRTC and leaves it when `CRTC_ID` is cleared or moved | `DAU:189-215` (`drm_atomic_set_crtc_for_plane`, lines 203 and 213) | read from source |
| So the count is every plane with `CRTC_ID` = 81 in the resulting state, whether or not the plane is in the request; format, modifier, size and window class are not read | the three rows above | inferred |
| libliftoff's trials leave planes outside the allocation with `CRTC_ID` 0, so a trial with 33, 57, 63, 69, 75 counts five | libliftoff behaviour, not read for this page; consistent with four-plane trials passing (observed 2026-12-15, afbc-comp §5) | inferred |

### 3.2 The budget

| Statement | Source | Tag |
|---|---|---|
| `vop2_create_crtcs` counts `nvps`: one per video port whose remote output node exists in the device tree (`of_graph_get_remote_node`); a port without one prints `No remote for vp%d` at `drm_dbg` level and is skipped | `V2C:2335`, `V2C:2348-2378` (`nvps++` at `V2C:2377`) | read from source |
| After the CRTCs are made, every used port gets `vp->nlayers = vop2_data->win_size / nvps` ("distribute the layers equally over the used VPs") | `V2C:2477-2487` (assignment at `V2C:2486`) | read from source |
| `rk3588_vop` has `nr_vps = 4` and `win_size = ARRAY_SIZE(rk3588_vop_win_data)`; that table has eight windows (Cluster0-3, Esmart0-3) | `REG:2565-2574`, table from `REG:1121` (eight `.name` entries counted) | read from source |
| `nlayers` is written only at probe; nothing on the AFBC path reads it | `V2C:1835` and `V2C:2486` are its only uses in `V2C` (grep) | read from source |
| The board exposes CRTC 81 (`video_port0`) and CRTC 82 | observed 2026-12-14 (`rk3588-vop2-session-2026-12-14.md`), CRTC 81 again 2026-12-15 (afbc-comp `conditions-before.txt`) | observed (quoted) |
| Hence `nvps = 2` and `nlayers = 8 / 2 = 4` on CRTC 81 | rows above; the board's device tree was not read | inferred |

### 3.3 The trials against the budget

| Trial (afbc-comp §5, observed 2026-12-15) | Planes on CRTC 81 | `nplanes > 4`? | Source predicts | Observed |
|---|---|---|---|---|
| 57 with 33, 63, 69, 75 | 5 | yes | `-EINVAL` | `EINVAL`, 25 of 25 |
| 57 with 63, 69, 75 (no 33) | 4 | no | pass this test | accepted |
| 63 with 33, 69, 75 | 4 | no | pass | accepted |
| 69 with 33, 75; 75 with 33 | 3; 2 | no | pass | accepted |
| frame 13: 57, 63, 69, 75 | 4 | no | pass | accepted (4/4) |

The prediction column is inferred from §3.1 and §3.2. Every row matches; the count
alone separates refused from accepted trials (inferred).

### 3.4 Why dmesg was empty

| Statement | Source | Tag |
|---|---|---|
| `drm_atomic_helper_check_planes` runs every plane `.atomic_check` first, then every CRTC `.atomic_check`; on a CRTC failure it prints `[CRTC:%d:%s] atomic driver check failed` with `drm_dbg_atomic` and returns the error | `DAH:1017-1065` (CRTC message `DAH:1059-1063`) | read from source |
| `drm_atomic_helper_check` calls `drm_atomic_helper_check_modeset`, then `drm_atomic_normalize_zpos` (VOP2 sets `normalize_zpos`), then `drm_atomic_helper_check_planes` | `DAH:1106-1123`; `RFB:84` | read from source |
| Rockchip's `mode_config` `.atomic_check` is `drm_atomic_helper_check` | `RFB:64` | read from source |
| `drm_atomic_check_only` prints `checking %p` and, on a failure of the driver's `atomic_check`, `atomic driver check for %p failed: %d`, both with `drm_dbg_atomic` | `DAT:1467`, `DAT:1503-1507` | read from source |
| `drm_dbg_atomic` is gated by `DRM_UT_ATOMIC`, the fifth category (bit `0x10`); `drm_dbg_kms` by `DRM_UT_KMS` (`0x04`); `drm_dbg` by `DRM_UT_DRIVER` (`0x02`) | `HPR:104-141` (enum order), `HPR:652-669` | read from source |
| With `drm.debug` = 0 the whole refusal path prints nothing, which matches the empty dmesg | rows above; `drm.debug` was not enabled on the afbc-comp run (observed 2026-12-15, afbc-comp §5) | inferred |

## 4. Other `-EINVAL` paths, and why they do not fit

Every path below is read from source; each "does not fit" verdict is inferred from the
trial pattern of §3.3 (the same Esmart 57 plane passes when 33 is absent, and 33 with
AFBC passes next to three Esmart planes).

| Path | Condition for `-EINVAL` | Message, level | Fits the observation? |
|---|---|---|---|
| `vop2_crtc_atomic_check_gamma` (`V2C:1792-1817`) | wrong gamma LUT size, or a second CRTC using the LUT | `drm_dbg` / `drm_info` | no: libliftoff sets no gamma LUT, and the result would not depend on the plane count (inferred) |
| `vop2_plane_atomic_check` (`V2C:995-1065`) | no CRTC state (`WARN_ON`, `V2C:1020-1021`); `drm_atomic_helper_check_plane_state` scale 1/8..8 (`V2C:1007-1008`, `V2C:1023-1026`); format with no VOP2 code (`V2C:1032-1034`); source over `max_input` 4096x4320 (`V2C:1045-1052`, `REG:2570`); YUV with odd `src.x1` (`V2C:1059-1061`) | `WARN`, `drm_err` (would print in dmesg) or helper `drm_dbg_kms` | no: the check reads only its own plane state and the CRTC mode, so its result for 57 cannot change with 33 present; the `drm_err` paths would have printed (inferred) |
| `vop2_plane_atomic_check` AFBC tests | none: no reference to modifier, `rockchip_afbc` or SPARSE in the function | none | n/a |
| `drm_atomic_plane_check` format/modifier (`DAT:634-640`) | the plane does not list the fb's format and modifier | `drm_dbg_atomic` `[PLANE:..] invalid pixel format ..., modifier ...` | no: AFBC is only on Cluster 33, which lists it; Esmart 57 gets a linear layer and passes when 33 is absent (inferred) |
| `rockchip_vop2_mod_supported` (`V2C:386-425`) | RK3568 Cluster with linear; RK3588 XR30/XB30 without AFBC; a modifier not in the plane's list; a format with no AFBC code | `drm_dbg_kms` | no: XR24 maps (`V2C:228`), `0x0800000000000041` is in the Cluster list (`REG:206-207`), and the result is per plane (inferred) |
| Bandwidth, line-buffer, AFBC-decoder-count or Cluster/Esmart pairing rule | none exists in `V2C` or `REG` at this tag | n/a | n/a (read from source: the only `-EINVAL` returns in `V2C` are at lines 216, 1021, 1052, 1061, 1808, 1813, 1836, 2640; line 216 is the `DRM_ERROR` default of `vop2_convert_format`, reached from the plane check, and 2640 is probe) |

So exactly one reachable test depends on the presence of a fifth plane: `V2C:1835`
(inferred from the table).

## 5. The SPARSE bit

| Statement | Source | Tag |
|---|---|---|
| `0x0800000000000041` is ARM AFBC, 16x16 block (`0x01`) plus SPARSE (`0x40`); `0x0800000000000001` is 16x16 without SPARSE | DRM modifier encoding, as used in `format_modifiers_afbc` | read from source (`REG:203-238` entries) |
| Both are in the RK3588 Cluster list: plain 16x16 is the first entry, 16x16 + SPARSE the second | `REG:204`, `REG:206-207` | read from source |
| `rockchip_afbc` and `rockchip_vop2_mod_supported` accept any listed modifier, bit pattern not inspected | `V2C:372-384`, `V2C:417-424` | read from source |
| No file of the Rockchip DRM driver at this tag tests `AFBC_FORMAT_MOD_SPARSE`; the commit path reads only the block-size, YTR and SPLIT bits | `grep -rn SPARSE drivers/gpu/drm/rockchip/` finds only the `REG` table; `V2C:1282`, `V2C:1287`, `V2C:1334` | read from source |
| The ADDFB2 AFBC size rule does not read SPARSE either (only block size and TILED) | `GFB:522-576` (`TILED` at `GFB:554`; no SPARSE match in the file) | read from source |
| The plane-count test does not read any modifier | §3.1 | read from source |

## 6. Predictions

All rows are **inferred** from §3 to §5; none has been run. Each stays **not measured**
until a board page records it.

| # | Run | Prediction |
|---|---|---|
| R1 | NanoPC-T6, AFBC comp rerun with `--comp-modifier 0x0800000000000001` (no SPARSE), same frames | ADDFB2 accepted as before (no `skipped:addfb-*`). Frames 14, 15, 16, 34: `placed=3/n` on 63, 69, 75, `comp=33`, the same as with SPARSE. Every trial with 33 plus four Esmart planes refused with `EINVAL`; every trial with four planes or fewer accepted. Frame 24: `placed=0/2`, `comp=33`. The SPARSE bit changes nothing in `TEST_ONLY` |
| R2 | The same run with `drm.debug` including `0x10` (atomic), for example `0x16` as on 2026-12-14 | For each refused trial: `[drm:drm_atomic_helper_check_planes] [CRTC:81:video_port0] atomic driver check failed`, followed by `[drm:drm_atomic_check_only] atomic driver check for <ptr> failed: -22`. No `[PLANE:..] atomic driver check failed` line and no `invalid pixel format` line. Each trial also prints `checking <ptr>`. No `drm_err` line from VOP2. With `0x04` (KMS) only, the refusal prints nothing |
| R3 | `drm.debug` `0x02` (driver) only | no line for the refusal; at most `No remote for vp%d` lines, and only at probe (not during the run) |
| R4 | Any five planes on CRTC 81, any formats or modifiers | refused by the same test; any four accepted unless a plane check fails on its own |
| R5 | A device tree with one used video port | `nlayers = 8`, so five planes would pass this test. Not available on this board without a DT change; not to be tried under this plan |

A result that differs would mean the board's kernel differs from this tag in these
files, or the CRTC holds a plane that libliftoff did not set (for example a leftover
plane of another client): record the exact lines (inferred).

## 7. RK3572 (OK3572-C)

- Mainline `v6.18.55` has no RK3572 VOP2 data: `REG` matches only `rk3566`, `rk3568`,
  `rk3576` and `rk3588` compatibles (`REG:2586-2597`), and `VH` defines no RK3572
  version (`VH:19-23`) (read from source). So the mainline test of §3 does not apply
  to that board (inferred).
- The board runs a vendor kernel 6.12.58 (observed 2026-12-15,
  [`liftoff-board-ok3572-c-2026-12-15.md`](liftoff-board-ok3572-c-2026-12-15.md)). Its
  source was **not read for this page**. The earlier reading of the Rockchip vendor tree
  `develop-6.12` at commit `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2` found no
  `nplanes > nlayers` test in the vendor `vop2_crtc_atomic_check`, and only four
  non-cursor windows that can reach one video port
  ([`rk3572-vop2-5plane-source-2026-12-14.md`](rk3572-vop2-5plane-source-2026-12-14.md) §2
  and §3; read from source there). Whether the board's Forlinx kernel equals that tree is
  not measured.
- Consequence for the RK3572 L-d run: a refusal of a fifth plane there, if any, cannot be
  this mainline test; the vendor tree limits a video port through `possible_vp_mask`
  instead (inferred from the 2026-12-14 page).

## 8. Not measured and not covered

- None of the predictions of §6 has been run (not measured).
- The board's device tree and its count of used video ports: not read; `nvps = 2` is
  inferred from the two observed CRTCs.
- libliftoff's handling of unallocated planes (`CRTC_ID` 0) was not re-read for this page
  (inferred, §3.1).
- `drm_atomic_normalize_zpos` (`drm_blend.c`) and `drm_atomic_helper_check_modeset` were
  not read line by line; neither depends on the fifth plane in a way that matches the
  pattern of §3.3 (inferred).
- Scanout of an AFBC buffer, hardware bandwidth and underflow: outside `TEST_ONLY` and
  outside this page.
