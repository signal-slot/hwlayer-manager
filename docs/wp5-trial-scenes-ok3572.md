# WP5 trial: OK3572-C (RK3572, VOP2) capability data and scenes (host inputs)

> Note, 2026-12-21: the raw logs, captures and pictures, and the superseded or internal pages, that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-20 for a later WP5 compositor trial (`docs/wp5-compositor-trial-plan.md`) on the OK3572-C. Host only: no board was touched, nothing was run on Weston, no timing, no hardware milestone claimed. Portability evidence only; nothing here counts toward M1, M2 or M3.

Files under `crates/composition-fake/tests/data/trial-scenes/`: `rk3572-ok3572c.xcheck` and the scenes `rk3572-ok3572c-terminal.scene`, `-glmark-window.scene`, `-glmark-fullscreen.scene`, `-terminal-glmark.scene`. Names start with `rk3572`, so the `rk3588-*` glob does not match them; `tests/trial_scenes_all.rs` pairs them with the xcheck by that stem token. Run:

```
for s in crates/composition-fake/tests/data/trial-scenes/rk3572-ok3572c-*.scene; do
  cargo run -q -p composition-fake --example trial_advise -- \
    crates/composition-fake/tests/data/trial-scenes/rk3572-ok3572c.xcheck "$s" || exit 1; done
```

Tags: **observed (date)**, **read from source**, **inferred**, **not measured**.

## 1. Compositor

Weston 14.0.2, started at boot by `/etc/init.d/S49weston`, drm-backend, `weston.ini` with `panel-position=none` (observed 2026-12-19, `wp5-compositor-scout-ok3572-2026-12-19.md`). The source of Weston 14.0.2 `state-propose.c` was not read here: not measured.

## 2. Capability data: `rk3572-ok3572c.xcheck`

The origin, output, plane and format lines are copied unchanged from `tools/liftoff-crosscheck/topologies/rk3572-ok3572-c.xcheck`, itself converted from the probe `docs/liftoff-board-ok3572-c-2026-12-13/probe.txt`. The header comments differ; the two Cluster plane lines carry the 2026-12-20 C1/C3 corrections (§6), and the topology file now carries the same corrected Cluster values (updated 2026-12-20 to match this file). Checked against `docs/platform-capabilities.md` (RK3572 section) and the scout plane list: 8 planes and ids agree.

| Value | In the file | Tag | Source |
|---|---|---|---|
| driver, kernel | rockchip, Forlinx vendor kernel 6.12.58 | observed 2026-12-13 | probe header; `platform-capabilities.md` |
| CRTC, outputs | `output 94 1920 1080 60000` (HDMI-A-1); `output 141 1024 600 56059` (DSI-1) | observed 2026-12-13 | probe `output 0`, `output 1` |
| planes | 59 and 106 primary, 149 167 184 203 overlay, 77 and 124 cursor | observed 2026-12-13 | probe plane list |
| outputs mask | 59=0x1, 106=0x2, 149 and 167=0x3, 184=0x1, 203=0x2, 77=0x1, 124=0x2 | observed 2026-12-13 | probe `outputs` |
| zpos range | `0..9` on every plane | observed 2026-12-13 | probe |
| zpos_now | 59=0, 106=1, 149=1, 167=4, 184=6, 203=7, cursors=9 | observed 2026-12-13, raw probe, state without Weston | topology comments; not a compositor's state |
| alpha, blend | alpha=1; opaque, premul, coverage | observed 2026-12-13 | probe |
| linear formats | 30 on 59 and 106, 26 on 149 and 167, 25 on 184 and 203, 14 on cursors | observed 2026-12-13 | probe `formats` |
| AFBC modifier | 0x800000000000022, six pairs (XR30 AR30 XB30 AB30 XR24 AR24) on 149 and 167 | observed 2026-12-13 (probe cut at 32 pairs per plane) | probe |
| other AFBC and Rockchip modifiers | not in the file; 16 AFBC 32x8 variants and 3 Rockchip modifiers pass TEST_ONLY on the Clusters, and the full 537-pair IN_FORMATS blob is not copied either | observed 2026-12-14 (`rk3572-vop2-session-2026-12-14.md`, `rk3572-vop2-session-2026-12-14/props-before.txt`), but not copied: finding C2 is open (§5, §6): the engine's per-plane format list holds at most 32 pairs (`MAX_FORMATS`) and 149/167 already use all 32, so a fuller blob needs an engine change | not measured by the probe |
| transforms, scaling, max_source | Esmart/Msmart: flip_v, 8x/8x, 4096x4096 (Msmart1 2048x4096); Cluster: flip_v, up 8x down 8x (corrected 2026-12-20: flip_h dropped, C3; down 4x -> 8x, C1; §6); Cursor: none, 256x256 | read from source (`docs/rk3572-display-source.md` Q1); the two corrections read from source (`docs/rk3572-vop2-atomic-check-source.md` §5) with scaling TEST_ONLY observed 2026-12-14 (`rk3572-vop2-session-2026-12-14.md` §3); flip_h on AFBC is accepted per R2 but not claimed (§6) | |
| edge rule | `edge=accept` | observed 2026-12-13 (`liftoff-board-ok3572-c-2026-12-13.md`, frames 25, 26) | |
| full_output, group lines | `full_output=0`, no group | not measured | |
| Cluster sub-windows | not planes (8 planes only) | observed 2026-12-13 | probe |
| Weston's plane use | primary-style plane per output only (Esmart0-win0 on VP0, Esmart1-win0 on VP1) | observed 2026-12-19 (scout) | not in the file |

## 3. Scenes

Which clients the image has: `weston-terminal`, `weston-calibrator`, `weston-touch-calibrator`, `weston-screenshooter`, `weston-debug`, `wayland-info`, `glmark2-es2-wayland`, `glmark2-es2-drm` (observed 2026-12-19, scout). The `weston-simple-*` clients are not in that list, so scenes use only the installed ones. All scenes use `output 94` (HDMI-A-1, the first output). The second output (DSI-1) is not scened.

| Scene | Client | Layer | Size | Format | Modifier | Tag |
|---|---|---|---|---|---|---|
| `terminal` | `weston-terminal` | terminal | 700x450 | AR24 | 0x0 | pixel size a placeholder, font dependent: not measured; format inferred (toytoolkit allocates ARGB shm, as the i.MX95 scene D); wl_shm has no modifier |
| `glmark-window` | `glmark2-es2-wayland` (default window) | glmark | 800x600 | XR24 | 0x0 | size: inferred (glmark2's default 800x600, not read from this image); format and modifier: inferred, the EGL config and GBM/Mali choice are not measured; `weston.ini` has `gbm-format` commented out (observed 2026-12-19) |
| `glmark-fullscreen` | `glmark2-es2-wayland --fullscreen` | glmark | 1920x1080 | XR24 | 0x0 | size: inferred from output 94 (observed 2026-12-13); format, modifier: inferred, not measured |
| `terminal-glmark` | `glmark2-es2-wayland` plus `weston-terminal` | glmark, terminal | 800x600; 700x450 | XR24; AR24 | 0x0 | as the two rows above |

`dst=` is a placeholder in every scene except the fullscreen one: window position is Weston's choice and must be re-read from the DRM state dump. Shell surfaces (background, cursor) are not listed. `glmark2` may use a modifier no plane lists (not measured); each metadata item must be replaced from the compositor or dropped (plan §5.A.4).

## 4. Advice on the recorded data (host, planner only)

Kernel column `not measured` for every row; no `compositor=` field.

| Scene | advise |
|---|---|
| `terminal` | terminal: plane 59 (zpos 0) |
| `glmark-window` | glmark: plane 59 (zpos 0) |
| `glmark-fullscreen` | glmark: plane 59 (zpos 0) |
| `terminal-glmark` | glmark: plane 59 (zpos 0); terminal: plane 149 (zpos 1) |

Weston showed one plane per output in the scout, so differences are expected and are reported, not graded.

Before and after the 2026-12-20 correction (§6), the advice is identical for every scene — the `trial_advise` output was captured before the xcheck edit and diffed after. Per scene, before = after: `terminal`: terminal plane 59 (zpos 0); `glmark-window`: glmark plane 59 (zpos 0); `glmark-fullscreen`: glmark plane 59 (zpos 0); `terminal-glmark`: glmark plane 59 (zpos 0), terminal plane 149 (zpos 1). The table prints no scaling or transforms, and every scene layer is 1:1 and linear, so the corrected Cluster values cannot move a placement. The 2026-12-20 board trial (`docs/wp5-trial-ok3572-2026-12-20.md`, not edited here) ran against the pre-fix fixture and reported no engine-capability finding; with the advice unchanged, nothing there is invalidated.

## 5. Open for the board

`weston --version` repeat, which flags start the client (`glmark2` run time, fullscreen flag), debug-scope availability, window placement, the real buffer metadata: not measured. The runbook is a separate item.

Finding C2 (`docs/rk3572-vop2-atomic-check-source.md` §5) stays open: the xcheck lists one AFBC pair set (six pairs) on the Clusters, while the full IN_FORMATS blob observed 2026-12-14 (`rk3572-vop2-session-2026-12-14/props-before.txt`) holds 20 modifiers and 537 format-modifier pairs per Cluster (16 AFBC 32x8 variants, RFBC 64x4, two tiled 4x4 modes, plus linear). Fixing C2 needs an engine change, not just a probe: `PlaneCaps.formats` is a fixed list of `composition-core` `MAX_FORMATS` = 32 pairs and planes 149/167 already list 32, so `parse_caps` refuses a fuller blob. Even with a bigger cap, listing the tiled modes beside the unconditional flip_v would re-create a C3-class overclaim (`docs/rk3572-vop2-atomic-check-source.md` §4 R3: a tiled buffer refuses any reflection), and RFBC reflection is not covered by the source note. Closing C2 fully needs a probe of rotation and reflection on tiled and RFBC buffers plus an engine decision on `MAX_FORMATS` and buffer-conditional transforms (§6).

## Frame files for TEST_ONLY

Each scene has a matching `rk3572-ok3572c-<name>.frames.xcheck` beside it (`glmark-fullscreen`, `glmark-window`, `terminal-glmark`, `terminal`), in the format of the `rk3588-*.frames.xcheck` files, for `liftoff-crosscheck real`. The topology is copied from `rk3572-ok3572c.xcheck` (comments dropped); buffers, sizes, formats and modifiers come from the scene (all linear `0x0`, `XR24` or `AR24`, `blend=opaque`, `alpha=65535`); the frame targets output 94 (HDMI-A-1). Each layer is a frame layer and the planners assign the planes; `trial_advise` advises plane 59 for the first view and, in `terminal-glmark`, Cluster plane 149 for the second. The files were parsed with `liftoff_crosscheck::xcheck::read` (the tool has no parse-only command); no frame was run on a board.

2026-12-20: the two Cluster plane lines of each file were refreshed to the corrected `rk3572-ok3572c.xcheck` values (`transforms=normal,flip_v`, `scaling=up:0x80000/down:0x80000`; findings C1 and C3, §6), and a header comment records the refresh. Buffers, layers, frame targets and the advice are unchanged. The four files were re-parsed with `liftoff_crosscheck::xcheck::read` after the edit; none was run on a board.

## 6. Fix record 2026-12-20: findings C1, C2, C3

`docs/rk3572-vop2-atomic-check-source.md` §5 lists three findings where `rk3572-ok3572c.xcheck` disagreed with the VOP2 driver source; they were left open while the 2026-12-20 trial ran. Fixed 2026-12-20, host only, no device work, trial record not edited:

- C1, fixed: the Clusters (149, 167) carried `scaling=up:0x80000/down:0x40000`. The atomic check has no 4x test: every window with a scaler goes through `drm_atomic_helper_check_plane_state` with min 1/8 and max 8 (§4 S1/S2 of the source note); the per-window `max_downscale_factor` only feeds the immutable `SCALE_RATE` property. Corrected to `down:0x80000`. Support: TEST_ONLY accepted 1/8..8 down on planes 149 and 167, and real 4x and 6x downscales passed on Cluster1, above its SCALE_RATE 4 (observed 2026-12-14, `docs/rk3572-vop2-session-2026-12-14.md` §3; the scaling row of `docs/platform-capabilities.md`, RK3572 2026-12-14, agrees).
- C3, fixed: the Clusters carried `transforms=normal,flip_h,flip_v`. Source R2 refuses REFLECT_X (flip_h) on a linear Cluster buffer (-EINVAL, "Unsupported linear rotation"); REFLECT_Y on linear is accepted; with AFBC both reflections are accepted; R3: a tiled buffer refuses any reflection. The model has no buffer-conditional transform rule, so claiming flip_h would over-claim for the linear buffers the scenes use. Corrected to `transforms=normal,flip_v` on both Clusters. This under-claims: flip_h on an AFBC Cluster buffer would be accepted (R2), but no scene or frame uses AFBC and the mask cannot say "only with AFBC".
- C2, open (listed under §5): the full 2026-12-14 IN_FORMATS blob (20 modifiers, 537 pairs per Cluster) is not listed. The fix needs an engine change — `PlaneCaps.formats` holds `MAX_FORMATS` = 32 pairs per plane and 149/167 already list 32 — plus a probe of rotation and reflection on tiled and RFBC buffers and an engine decision on buffer-conditional transforms; it is not a source value the xcheck could simply copy.

Files touched: `crates/composition-fake/tests/data/trial-scenes/rk3572-ok3572c.xcheck` (header bullets and both Cluster plane lines), the four `rk3572-ok3572c-*.frames.xcheck` (both Cluster plane lines each, plus a header comment; buffers, layers and advice unchanged), `crates/composition-fake/tests/trial_advise_rk3572.rs` (the 149/167 scaling pin 0x40000 -> 0x80000, and a new transforms pin: every plane normal|flip_v) and this document. The advice is unchanged for every scene (§4). `tools/liftoff-crosscheck/topologies/rk3572-ok3572-c.xcheck` still carried the pre-fix Cluster values when this record was written; a follow-up item updated it on 2026-12-20 (host only) to the same corrected Cluster values (C1 and C3, with its sweep pins in `tools/liftoff-crosscheck/tests/sweep_topologies.rs` regenerated), so the topology file and this file now match.
