# WP5 trial: OK3572-C (RK3572, VOP2) capability data and scenes (host inputs)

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

The origin, output, plane and format lines are copied unchanged from `tools/liftoff-crosscheck/topologies/rk3572-ok3572-c.xcheck`, itself converted from the probe `docs/liftoff-board-ok3572-c-2026-12-13/probe.txt`. Only the header comments differ. Checked against `docs/platform-capabilities.md` (RK3572 section) and the scout plane list: 8 planes and ids agree.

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
| other AFBC and Rockchip modifiers | not in the file; 16 AFBC 32x8 variants and 3 Rockchip modifiers pass TEST_ONLY on the Clusters | observed 2026-12-14 (`rk3572-vop2-session-2026-12-14.md`), but not copied: the xcheck keeps the probe's list | not measured by the probe |
| transforms, scaling, max_source | Esmart/Msmart: flip_v, 8x/8x, 4096x4096 (Msmart1 2048x4096); Cluster: flip_h, flip_v, up 8x down 4x; Cursor: none, 256x256 | read from source (`docs/rk3572-display-source.md` Q1); not observed. Scaling TEST_ONLY 1/8..8 observed 2026-12-14, not applied | |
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

## 5. Open for the board

`weston --version` repeat, which flags start the client (`glmark2` run time, fullscreen flag), debug-scope availability, window placement, the real buffer metadata: not measured. The runbook is a separate item.

## Frame files for TEST_ONLY

Each scene has a matching `rk3572-ok3572c-<name>.frames.xcheck` beside it (`glmark-fullscreen`, `glmark-window`, `terminal-glmark`, `terminal`), in the format of the `rk3588-*.frames.xcheck` files, for `liftoff-crosscheck real`. The topology is copied from `rk3572-ok3572c.xcheck` (comments dropped); buffers, sizes, formats and modifiers come from the scene (all linear `0x0`, `XR24` or `AR24`, `blend=opaque`, `alpha=65535`); the frame targets output 94 (HDMI-A-1). Each layer is a frame layer and the planners assign the planes; `trial_advise` advises plane 59 for the first view and, in `terminal-glmark`, Cluster plane 149 for the second. The files were parsed with `liftoff_crosscheck::xcheck::read` (the tool has no parse-only command); no frame was run on a board.
