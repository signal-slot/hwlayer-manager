# Weston 12.0.5: `kms.c` and `modes.c` read for plane and lease relevance

Date of reading: 2026-12-01. Scope: WP5-02 remainder, upstream only (no NXP fork).

## 0. Source and tags

- Source: <https://gitlab.freedesktop.org/wayland/weston> at tag `12.0.5`, commit
  `3d2cd9978c68c6338e902e9369266dbe8c4766c3` (same commit as in
  [`weston-release-read.md`](weston-release-read.md)). Files: `libweston/backend-drm/kms.c`
  (1881 lines) and `libweston/backend-drm/modes.c` (901 lines). A few lines of
  `drm.c`, `state-propose.c`, `state-helpers.c`, `libweston/launcher-logind.c` and
  `compositor/main.c` were opened only to answer the questions below; those files are
  **not** fully read.
- Tags: "read from source (2026-12-01)" means the line was read in the clone at that
  commit. "inferred" is reasoning on top of it. Anything about behaviour on hardware
  is **not measured**. No board was used.
- Line numbers are for this commit only.

## 1. Findings

| # | Topic | Finding | Where (12.0.5) | Tag |
| --- | --- | --- | --- | --- |
| K1 | Plane state to properties | `drm_output_apply_state_atomic` walks `state->plane_list` and adds `FB_ID`, `CRTC_ID` (0 when no fb), `SRC_X/Y/W/H`, `CRTC_X/Y/W/H` via `plane_add_prop`. | `kms.c:1151`, `kms.c:1270-1289` | read from source (2026-12-01) |
| K2 | Optional plane properties | `FB_DAMAGE_CLIPS` only if the plane has it; `IN_FENCE_FD` only if the state holds a fence; `rotation` only if the plane has it; `zpos` only if the state's zpos is valid and `zpos_min != zpos_max`; `alpha` only if `alpha_max != alpha_min`. No other plane property is written: no scaling filter, blend mode, colour encoding or pixel-blend property. | `kms.c:1291-1325` | read from source (2026-12-01) |
| K3 | Invented zpos | Comment: invented zpos values are immutable, so they are not written. They exist when the kernel gives no `zpos` property. | `kms.c:1311-1313`; `drm.c:75-137` (`drm_backend_create_faked_zpos`) | read from source (2026-12-01) |
| K4 | Property lookup | `plane_add_prop`, `crtc_add_prop`, `connector_add_prop` wrap `drmModeAtomicAddProperty` using ids cached by `drm_property_info_populate`. Plane `zpos` range is read once at plane creation. | `kms.c:921-1015`, `kms.c:402`; `drm.c:1013-1062` | read from source (2026-12-01) |
| K5 | TEST_ONLY mode | `drm_pending_state_apply_atomic` takes a mode; `DRM_STATE_TEST_ONLY` sets `DRM_MODE_ATOMIC_TEST_ONLY`. A test commit frees the request and does not take ownership of the state. | `kms.c:1349-1373`, `kms.c:1495-1498` | read from source (2026-12-01) |
| K6 | Tearing retry | If a test with the async-flip flag fails, it is repeated without it. `tearing_supported` is hard-coded 0 in `init_kms_caps`, so this path is dormant at this tag. | `kms.c:1483-1490`, `kms.c:1851-1865` | read from source (2026-12-01) |
| K7 | TEST_ONLY wrapper | `drm_pending_state_test` returns 0 without a kernel call when atomic is off ("claim it succeeded"). | `kms.c:1543-1553` | read from source (2026-12-01) |
| K8 | TEST_ONLY callers | Two callers: after each view placement in mixed mode (planes-only mode skips it) and once on the finished state before it is accepted. | `state-propose.c:128-129`, `state-propose.c:936` | read from source (2026-12-01) |
| K9 | Full-state reset | When `device->state_invalid` is set, the commit also disables inactive heads' `CRTC_ID`, active unused CRTCs and every plane, and allows a modeset. | `kms.c:1380-1462` | read from source (2026-12-01) |
| K10 | Apply flags | Async apply uses `PAGE_FLIP_EVENT \| ATOMIC_NONBLOCK`; sync apply uses 0 and asserts the output is DPMS off. | `kms.c:1366-1371`, `kms.c:1467-1468` | read from source (2026-12-01) |
| K11 | Capabilities | `init_kms_caps` sets universal planes (hard error without), atomic (needs `CRTC_IN_VBLANK_EVENT`; `WESTON_DISABLE_ATOMIC` turns it off), `ADDFB2_MODIFIERS`, aspect ratio, writeback connectors. Without atomic, or with `WESTON_FORCE_RENDERER`, `sprites_are_broken` is set and planes are not used. | `kms.c:1792-1881` | read from source (2026-12-01) |
| M1 | DRM master | No `drmSetMaster`/`drmDropMaster` call in `libweston/backend-drm/*.c`. A grep for `SetMaster\|DropMaster\|DRM_IOCTL_SET_MASTER` in `launcher-*.c` also found none; the logind launcher calls `TakeControl`/`ReleaseControl` (`launcher-logind.c:648`, `:691`). The device is opened through `weston_launcher_open` (`drm.c:3314`). So master is taken and given up by the session/launcher layer, not by `kms.c`. | `drm.c:3314`; `launcher-logind.c:648,691` | read from source (2026-12-01) |
| M2 | Session change | `session_notify` on activate: wake, damage all, set `state_invalid` (forces the full reset in K9), enable input. On deactivate: input off, compositor offscreen, cancel scheduled repaints. No DRM calls there. | `drm.c:3235-3265` | read from source (2026-12-01) |
| M3 | KMS device loss/gain | `drm_device_changed` flips `session_active` for the KMS device and emits the session signal. | `drm.c:3277-3292` | read from source (2026-12-01) |
| H1 | Head discovery | `drm_backend_add_connector` creates a head per connector via `drm_head_create`; `update_head_from_connector` (modes.c) fills monitor strings, EOTF mask, non-desktop flag, subpixel, size, panel orientation, connection status. Unknown connection counts as disconnected. | `drm.c:2505`, `drm.c:2910-2960`; `modes.c:593-628` | read from source (2026-12-01) |
| H2 | Non-desktop | `check_non_desktop` reads the connector's `non-desktop` property (default 0) and `update_head_from_connector` stores it with `weston_head_set_non_desktop`. The backend takes no further action on it. | `modes.c:149-155`, `modes.c:608-609`; `kms.c:168` | read from source (2026-12-01) |
| H3 | Who uses non-desktop | The shell-side config in `compositor/main.c` (not the backend) skips a non-desktop head unless a mode is configured, and does not auto-enable it. This is what keeps a headset or other non-desktop connector away from the desktop. | `compositor/main.c:1842-1850`, `:2374-2382` | read from source (2026-12-01) (only these lines) |
| H4 | Mode choice | `drm_output_choose_initial_mode` honours a modeline (`WxH@R` or custom), preferred, current and fallbacks; `drm_output_choose_mode` matches size/refresh/aspect. Nothing here depends on planes. | `modes.c:549-592`, `modes.c:639-767` | read from source (2026-12-01) |
| L1 | Lease in backend | No occurrence of `lease` (any case) in `libweston/backend-drm/*.c` or `*.h` at this tag. Weston 12.0.5 has no built-in `wp_drm_lease_device_v1` in its DRM backend. | grep result, whole directory | read from source (2026-12-01) |
| L2 | Lease consequence | The backend assumes it owns every connector, CRTC and plane of the card: K9 disables all planes and all unused CRTCs on reset, and `session_notify` sets reset on every activate. A connector leased away by another process is outside what this code models. What happens on a real board with a lessee is **not measured**; compare [`weston-lease-version-matrix.md`](weston-lease-version-matrix.md) for how the lease route is provided on the images. | `kms.c:1380-1462`; `drm.c:3235` | inferred; behaviour **not measured** |
| P1 | Plane list at output | `drm_output_propose_state` (planes-only, mixed, renderer-only) runs per output over `paint_node_z_order_list`. `drm_assign_planes` tries planes-only, then mixed, then renderer-only, and asserts a state exists. No reuse-previous-state step is present in this function at 12.0.5. | `state-propose.c:667`, `:757`, `:963-1012` | read from source (2026-12-01) |

## 2. Where an external planner or a lease route could hook in

All rows are **inferred**; benefit and cost on hardware are **not measured**.

| # | Point | Why it fits | Limit |
| --- | --- | --- | --- |
| X1 | `drm_assign_planes` (`state-propose.c:963`), before the planes-only try | One entry per output, `paint_node_z_order_list` and the plane list at hand; the existing three-mode ladder stays as fallback. | `advise` must be mapped to `drm_plane_state` per view (`state-helpers.c:216`, coordinates and rotation come from there). |
| X2 | `drm_output_propose_state` (`state-propose.c:667`) | Replaces the greedy walk at `:757`. | Largest patch; the modes interact with the zpos check at `:933`. |
| X3 | After the final `drm_pending_state_test` (`state-propose.c:936`) | Debug-only comparison of Weston's choice with `advise` output. | No behaviour change; useful for a read-only trial. |
| X4 | `drm_pending_state_test` (`kms.c:1543`) as the `check` callback of `ce_advise` | It is the single TEST_ONLY entry (K5, K7, K8), so a planner would reuse it unchanged. | Needs the pending state to be built per candidate; cost per call **not measured**. |
| X5 | Plane property writer (`kms.c:1270-1325`) | The only place where plane state becomes properties (K1, K2). Properties `advise` reasons about but this writer never sets (K2: scaling filter, blend, encoding) would need new writer code. | Out of scope for a hook; listed so the gap is visible. |
| X6 | Lease | No hook exists in the backend (L1). The compositor-side route is outside `kms.c`: the leased connector would have to be hidden from the head list via `non-desktop`-like handling (H2, H3) or by Weston not claiming it. How the AGL/NXP images do this is in [`weston-lease-version-matrix.md`](weston-lease-version-matrix.md), not here. | Interplay of K9/L2 with a lessee is **not measured**. |

## 3. Comparison with `weston-advise-hook-sketch.md`

Sketch: [`weston-advise-hook-sketch.md`](weston-advise-hook-sketch.md). That sketch
read no source itself; it relies on `weston-release-read.md` (tags 16.0.2 and 12.0.5).
This table checks its points against the files above (read from source, 2026-12-01).

| Sketch point | Exists at 12.0.5? | Note |
| --- | --- | --- |
| H1: inside `drm_output_propose_state`, per mode | Yes, `state-propose.c:667`, loop at `:757` | Modes are planes-only / mixed / renderer-only. |
| H2: new first step in `drm_assign_planes`, "before the reuse step" | The function exists (`:963`), the **reuse step does not**: at 12.0.5 the ladder starts with planes-only. The sketch's mention of a reuse bit describes 16.0.2, not this tag. | The hook would sit before the planes-only try. |
| H3: debug-only call after Weston chose | Yes; a natural place is after `drm_assign_planes` assigns views (`:1021` onward) or after the final test (`:936`). | |
| Data map: existing atomic `TEST_ONLY` as `check` | Yes, `drm_pending_state_test` (`kms.c:1543`). | With atomic off it returns 0 (K7), so a hook must require atomic. |
| Data map: per-output plane list built at output enable | Plane objects are created once at device setup (`drm.c:1013`, `:1216`); I did not read output enable here. | Not re-verified. |
| Data map: Weston has no layer bound | `paint_node_z_order_list` is unbounded in the code read. | Same as sketch. |
| §4: 12.0.5 cannot put a plane below the renderer buffer | Not re-read here (it lives in `state-propose.c`, not `kms.c`/`modes.c`). | Keep as recorded in `weston-release-read.md`. |
| §4: "no resource groups" | Consistent: K1/K2 write plain per-plane properties. | |
| Fallback rule | Consistent with the existing ladder; `assert(state)` at `:1012` means the old path never refuses a frame. | |

## 4. Not read

- Renderers (GL, Pixman, any `renderer-*`): not read.
- Shells (desktop, kiosk, ivi, AGL shells): not read.
- `libweston/backend-drm/drm.c` beyond the lines named above (output enable, hotplug
  path, `drm_head_create` body), `state-propose.c` beyond the lines named, `fb.c`,
  `drm-gbm.c`, `drm-virtual.c`: not read in full.
- `libweston/launcher-*.c` apart from the grep in M1: not read.
- NXP forks, including the board's 12.0.4 build: not read here; see
  [`weston-imx-nxp-read.md`](weston-imx-nxp-read.md).
- Anything about behaviour on hardware (timing, lessee interaction, plane limits): **not measured**.
