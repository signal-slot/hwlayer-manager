# RK3572 VOP2 plane and layer limits and the 5-plane request: read-from-source predictions for the OK3572-C (2026-12-14)

Read 2026-12-14 on a host. No board was used, no code was run, no device was
touched. The page answers lead L-d of
[`liftoff-board-comparison-2026-12-13.md`](liftoff-board-comparison-2026-12-13.md) §6
for the RK3572: what the VOP2 driver of the OK3572-C does with a request of five
planes, linear and with AFBC. It sits next to
[`rk3588-vop2-afbc-source-2026-12-14.md`](rk3588-vop2-afbc-source-2026-12-14.md) §5 (the
RK3588 side) and uses the board facts of
[`rk3572-vop2-session-2026-12-14.md`](rk3572-vop2-session-2026-12-14.md). It is portability
evidence only. The figures are non-milestone and say nothing about M1, M2 or M3.

Tags: **read from source** (a statement of a file at the pinned commit, line
numbers counted on that copy), **inferred** (reasoning from more than one row or
from a source statement plus a board fact), **observed** (a dated board fact quoted
from an existing page with its date; this page adds none), **not measured**.

## 1. Source pin

- Tree: Rockchip vendor kernel `rockchip-linux/kernel`, branch `develop-6.12`, commit
  `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2`
  (<https://github.com/rockchip-linux/kernel/tree/470f9dccbdc42e7b8a824d0a5c5640a10e9457d2>),
  the pin of `rk3572-display-source.md` and of the 2026-12-14 session page. The
  vendor tree is a stand-in for the Forlinx 6.12.58 kernel the board runs, which is
  not public (read from source, session page "Source pin"). No tag names this commit;
  the commit is the pin. Whether the Forlinx tree equals it in the files below is
  **not measured**.
- Files were fetched per file at that commit; line numbers below are counted on
  those copies: `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` (20194 lines, `VV2`),
  `rockchip_vop2_reg.c` (7591 lines, `VREG`), `rockchip_drm_vop2.h` (548 lines, `VH`).
- This is **not** the mainline `rockchip_drm_vop2.c` of the RK3588 page. The two
  drivers differ in the plane-count rule (§3); do not carry an RK3588 result over.
- Board facts used, all quoted: eight planes, 59 Esmart0-win0 (Primary, VP0), 106
  Esmart1-win0 (Primary, VP1), 149 Cluster0-win0 and 167 Cluster1-win0 (Overlay, both
  VPs), 184 Msmart0-win0 (Overlay, VP0), 203 Msmart1-win0 (Overlay, VP1), 77 Cursor0,
  124 Cursor1; the boot log says `failed to init overlay plane Cluster0-win1` and
  `Cluster1-win1`; `zpos` is mutable 0..9 on the planes of CRTC 94; TEST_ONLY accepts
  every listed AFBC pair on each plane alone (observed 2026-12-14, session page §1
  and §2). On the RK3588 a fifth plane on one CRTC is refused in the CRTC atomic check
  with linear buffers (observed 2026-12-14, `rk3588-vop2-session-2026-12-14.md` §2).

## 2. Window table and video-port reach

| Statement | Source | Tag |
|---|---|---|
| `rk3572_vop` is the `vop2_data` of the RK3572: `nr_vps = 2`, `nr_mixers = 5`, `nr_layers = 5`, `nr_gammas = 2`, `win_size = ARRAY_SIZE(rk3572_vop_win_data)` | `VREG:7460-7480` | read from source |
| `rk3572_vop_win_data` has ten entries: Esmart0-win0, Esmart1-win0, Cluster0-win0, Cluster0-win1, Cluster1-win0, Cluster1-win1, Cursor0, Cursor1, Msmart0-win0, Msmart1-win0 | `VREG:5183-5493` (names at `5185`, `5219`, `5253`, `5287`, `5318`, `5350`, `5381`, `5404`, `5427`, `5461`) | read from source |
| Esmart0 is Primary and reaches VP0 only (`layer_sel_id = {2, 0xff, 0xff, 0xff}`); Esmart1 is Primary, VP1 only (`{0xff, 2, ...}`) | `VREG:5191`, `5208-5212`, `5225`, `5242-5246` | read from source |
| Cluster0-win0/win1 and Cluster1-win0/win1 are Overlay, `possible_vp_mask = VP0 | VP1`, `layer_sel_id = {0, 0, ...}` (Cluster0) and `{1, 1, ...}` (Cluster1), features `WIN_FEATURE_AFBDC | WIN_FEATURE_CLUSTER_MAIN` (win0) or `WIN_FEATURE_CLUSTER_SUB` (win1) | `VREG:5253-5377` (masks `5278`, `5310`, `5341`, `5373`; features `5282`, `5314`, `5345`, `5377`) | read from source |
| Msmart0 is Overlay, VP0 only, `layer_sel_id = {3, 0xff, ...}`; Msmart1 is Overlay, VP1 only, `{0xff, 3, ...}` | `VREG:5427-5491` (`5433`, `5452`, `5467`, `5486`) | read from source |
| Cursor0 (VP0) and Cursor1 (VP1) are `DRM_PLANE_TYPE_CURSOR`, 256x256, no scaling, `layer_sel_id` all `0xff` (outside the four layer slots) | `VREG:5381-5423` | read from source |
| Cluster0 lists `format_modifiers_afbc_tiled_for_rk3572` and the format list `formats_for_rk3576_cluster` | `VREG:5256-5259`, table at `VREG:378` | read from source |
| So per video port the windows that can feed it are: VP0 = Esmart0, Cluster0, Cluster1, Msmart0 (**four** non-cursor planes, one slot each in `layer_sel_id` 0..3) plus Cursor0; VP1 = Esmart1, Cluster0, Cluster1, Msmart1 plus Cursor1 | the five rows above | inferred |
| `nr_layers = 5` equals those four layer slots plus the cursor mixer; `nr_mixers = 5` | `VREG:7462-7464`; cursor mixer use at `VV2:14192-14205` | inferred |

Registered planes: the Cluster `win1` entries are `WIN_FEATURE_CLUSTER_SUB`;
`vop2_plane_init` refuses them with `-EACCES` unless the VOP device node has the
boolean `support-multi-area` (`VV2:18184-18187`, property read at `VV2:19842`)
(read from source). The board log shows both `win1` planes failed to init, so the
board device tree does not set it (inferred; the device tree was not read, and the
`DRM_WARN("failed to init overlay plane %s")` is at `VV2:18995`). That leaves eight
planes: six non-cursor (Esmart0, Esmart1, Cluster0, Cluster1, Msmart0, Msmart1) and
two cursor (observed 2026-12-14 for the eight; the reason is inferred).

Which VP a window serves is not fixed for the Clusters: `vop2_win_get_possible_crtcs`
turns `possible_vp_mask` into the plane's `possible_crtcs` (`VV2:18306-18324`); with
`disable-win-move` unset it is left as is, with it set an overlay plane is pinned to
the lowest possible CRTC (`VV2:18978-18991`) (read from source). The board lists
149 and 167 as possible on both CRTCs (observed 2026-12-14), so `disable-win-move`
is unset (inferred).

## 3. The plane-count rule: there is no `nplanes > nlayers` test here

- The vendor `vop2_crtc_atomic_check` (`VV2:12938-13006`) does the splice
  decision, refresh-rate, post-CSC, ACM, Dolby Vision and HDMI VRR bookkeeping and
  returns 0. It contains no `drm_atomic_crtc_state_for_each_plane` loop, no
  `nplanes` and no comparison with `nr_layers` (read from source: grep of
  `VV2` for `nplanes` finds nothing; `nr_layers` appears in the file only as the
  per-VP layer count used for programming, `VV2:769`, `15160`, `15185`, `15528`,
  and as `vop2->data->nr_layers` for mixer registers, `VV2:13961`, `14314`).
  So the RK3588 refusal (`nplanes 5 > nlayers 4`, mainline `V2C:1835`, observed
  2026-12-14 as `-22` on the RK3588) has **no counterpart in this source**
  (read from source; the contrast is inferred).
- In `vop2_crtc_atomic_begin` (commit phase, `VV2:15387-15639`) every plane on the
  CRTC except `WIN_FEATURE_CLUSTER_SUB` windows and multi-area children becomes one
  entry of `vop2_zpos[]`, moves its window bit into `vp->win_mask`
  (`VV2:15477-15478`), and `vp->nr_layers = nr_layers` (`VV2:15528`); the array is
  allocated with `win_size` entries (`VV2:15409`). The count is therefore bounded by
  the number of windows, ten, and in practice by the windows that can reach the VP
  (§2), not by a refusal (read from source).
- Limit that does bite: a CRTC can only be given planes whose `possible_crtcs` include
  it (core check, not this driver). On VP0 the candidates are Esmart0, Cluster0,
  Cluster1, Msmart0 and Cursor0, so a request of **five planes on one CRTC can only
  be those five, with the cursor as the fifth**; five non-cursor planes cannot exist on
  one VP because only four non-cursor windows list it (§2) (inferred from `possible_vp_mask`
  and from the board's plane list). Planes 149 and 167 can go to either VP, but each
  appears in only one request.
- Cursor ordering is checked at commit time, not in the check: if a cursor window is
  not the top entry the code prints `DRM_ERROR("Cursor must at the top layer\n")` and
  returns from the zpos setup (`VV2:14049-14056`); the cursor is applied as the last
  mix (`VV2:14195-14205`) (read from source). A TEST_ONLY request cannot show it
  (inferred: the code is in the commit helpers). Whether a cursor given a low `zpos`
  by userspace is moved to the top by the plane code was not read: **not measured**.
- Per-plane checks all run before any CRTC check and none counts planes:
  `vop2_plane_atomic_check` (`VV2:7610-7830`) enforces scale 1/8..8 (`7627`,
  `7679`), source minimum 4x4 (`7717`) and the per-window `max_input` (`7727`),
  forbids AFBC with tiled (`7753`), forbids linear Cluster rotation
  `REFLECT_X` and `ROTATE_90/270` (`7788`) and runs the Cluster-sub check
  (`7803`, `vop2_cluster_two_win_mode_check` `VV2:6889-6944`) (read from source).

## 4. AFBC-specific limits

| Topic | What the source says | Lines | Tag |
|---|---|---|---|
| AFBC decision | `vpstate->afbc_en` = `rockchip_afbc(plane, fb->modifier)` or `rockchip_rfbc(...)`, true only for a modifier in the plane's list; AFBC plus tiled returns `-EINVAL` | `VV2:7753` | read from source |
| Which windows list AFBC | only the Cluster windows (`WIN_FEATURE_AFBDC`); Esmart and Msmart list `format_modifiers` (linear), so AFBC cannot be given to a fifth (Esmart or Msmart) plane | `VREG:5191-5215`, `5282`, `5427-5457` | read from source |
| Number of Clusters able to fetch AFBC | **one decoder shared**: "RK3572 Cluster0 and Cluster1 share one AFBC decoder. Cluster1 with afbc format should not be enabled before Cluster0" | `VV2:1081-1088`, `8757-8771` | read from source |
| The rule's form | `DRM_WARN("Cluster1 should not be enabled before Cluster0\n")`, in `vop2_plane_atomic_update`, when (version RK3572) and (`disable_afbc_mask` is 0) and the plane is Cluster1 with AFBC and Cluster0's `enable` bit is 0 and Cluster0 is **not in `vp->win_mask`** and `cluster_once_enabled` is false. A Cluster0 AFBC update sets `cluster_once_enabled`. No `return`, no error code | `VV2:8761-8770` | read from source |
| Where `win_mask` comes from at that moment | `vop2_crtc_atomic_begin` adds every plane of this commit on the VP to `vp->win_mask` (`VV2:15477-15478`) before the plane updates run (helper order: CRTC begin, then plane updates; not re-read, inferred). So a request that puts Cluster0 and Cluster1 on the same VP has Cluster0 in `win_mask` and **does not warn even if Cluster1 is updated first**; Cluster1 AFBC on a VP whose request does not contain Cluster0, with Cluster0 never AFBC-enabled since boot and not in the VP's mask from the initial map, warns | `VV2:15477-15478`; initial map `VV2:5172-5188` (`vop3_layer_map_initial`, reads `win_vp_id`) | inferred |
| Scope of the quirk | RK3572 only; the mainline RK3588 file has no such string (`rk3588-vop2-afbc-source-2026-12-14.md` §4.3). It is a warning in the kernel log; the hardware effect of "too early" is not described by the source | `VV2:8761` | read from source |
| `disable-afbc-win`, `disable_afbc_mask` | a DT boolean `disable-afbc-win` makes `vop2_plane_init` refuse every AFBC-capable window with `-EACCES` (`VV2:18175-18178`, `19843`); a per-window mask drops its modifier list (`VV2:18191-18196`) and also switches the quirk test off. The board lists AFBC on both Clusters (observed 2026-12-14), so neither is set for them | `VV2:18175-18196`, `19843` | read from source; board consequence inferred |
| Cluster two-window mode | `win1` must carry the same modifier as `win0`, no YUV with AFBC on RK3572 and later, 2048-pixel limits | `VV2:6889-6944` | read from source; not reachable on this board (no `win1` planes, §2) (inferred) |
| Bandwidth | `vop2_crtc_bandwidth` sums per-plane line bandwidth, halves it for AFBC (`afbc_fac = 2`, "an empirical value") and feeds the `.bandwidth` hook of the CRTC funcs (`VV2:10881`); it returns a number and refuses nothing (a `-ENOMEM` only for allocation) | `VV2:10605-10680`, `10881` | read from source |
| Line-buffer rule | `vop3_ignore_plane` returns false for RK3572 (it falls in the `RK3568/RK3572/RK3588` case with `default`), so no plane is dropped by an Esmart line-buffer mode here; `esmart_lb_mode` is `VOP3_ESMART_4K_4K_2K_2K_MODE` | `VV2:18021-18054`; `VREG:7465` | read from source |
| Per-VP output limit | VP0 max output 4096x4096, `dclk_max` 600 MHz; VP1 max output 2048x2048, `dclk_max` 300 MHz | `VREG:2277-2335` (`2289-2290`, `2314-2315`) | read from source |

## 5. Prediction table

Planes are the ones the board lists. "Linear" means linear buffers on all planes;
an AFBC buffer is valid content made by a host encoder (only Clusters 149 and 167
may carry one). The quirk is the commit-time `DRM_WARN` of §4; TEST_ONLY cannot show
it. The 5-plane request is Esmart + Cluster0 + Cluster1 + Msmart + Cursor of one VP.
All rows are inferred from the read-from-source rows above unless said.

| # | Request, per video port | TEST_ONLY | Real commit | Basis | Tag |
|---|---|---|---|---|---|
| T1 | VP0, 5 planes: 59, 149, 167, 184, 77, all linear | accepted | accepted; the cursor must be topmost in `zpos` or the commit logs `Cursor must at the top layer` (§3) | no plane-count test (§3); five windows reach VP0 (§2) | inferred |
| T2 | VP1, 5 planes: 106, 149, 167, 203, 124, all linear | accepted | accepted; VP1 output is at most 2048x2048, so the mode on this VP must fit (`VREG:2314-2315`) | same, `VREG:5461-5491` | inferred; the VP1 connector on the board was not examined here (not measured) |
| T3 | one CRTC, 5 **non-cursor** planes | refused by the core: no sixth non-cursor window lists the VP, so no valid request exists | not applicable | §2 `possible_vp_mask` | inferred |
| T4 | VP0, 5 planes, Cluster0 (149) with AFBC, others linear | accepted | accepted; no quirk warning (the Cluster0 AFBC update sets `cluster_once_enabled`) | `VV2:8761-8770` | inferred |
| T5 | VP0, 5 planes, Cluster1 (167) with AFBC, Cluster0 (149) linear in the same request | accepted | accepted; Cluster0 is in `vp->win_mask`, so **no warning** | `VV2:8765-8766`, `15478` | inferred |
| T6 | VP0, 5 planes, both Clusters with AFBC | accepted | accepted; no warning if Cluster0 is in the VP's mask (it is, in this request); both decoders share one block, so whether both pictures decode together is **not measured** | §4 shared decoder row | inferred; picture not measured |
| T7 | one VP, Cluster1 (167) with AFBC alone, Cluster0 absent from the request | accepted (the check has no such test, `VV2:7610-7830`) | accepted; the warning fires only if Cluster0 is neither enabled nor in `win_mask` nor ever AFBC-enabled since the module probed (a warm board that has run Cluster0 AFBC will not warn) | `VV2:8761-8770` | inferred |
| T8 | 5 planes with AFBC on an Esmart or Msmart plane | refused `-22` (the core plane check: format and modifier not in the plane's list) | not applicable | §4 "Which windows list AFBC" | inferred |
| T9 | 5 planes (T6) with a 4096-wide Cluster source | source over `max_input` refused `-22` (`VV2:7727`) | not applicable | per-window `max_input` | inferred |

What would change a row: a board device tree that sets `support-multi-area` would add
`win1` planes (more planes per VP, two-window rules of §4); a Forlinx kernel that differs
from the pinned commit may add an `nplanes` test. Neither was read: **not measured**.

## 6. Hand-off to the board session

- The RK3588 refusal is no guide for the RK3572. Send T1 first (linear 5-plane,
  `TEST_ONLY`), then T6. A refusal with `-22` on T1 would show the Forlinx kernel
  differs from the pin and would be a finding of its own.
- Only a real commit can show the quirk: read the kernel log before and after, with
  the `drm-dmesg-scan` tool, for `Cluster1 should not be enabled before Cluster0`.
  T7 needs a fresh boot of the VOP state (`cluster_once_enabled` is false only until
  the first Cluster0 AFBC commit); it must not be forced by a reboot, which the
  session rules forbid. Report T7 as "not reachable on a warm board" if Cluster0 AFBC
  has been committed first (inferred).
- Two-Cluster AFBC pictures need the host AFBC encoder; this page makes no claim about
  decode correctness.
