# WP5 trial §5.B: i.MX95 capability data and scenes (host inputs)

Written 2026-12-19 for `docs/wp5-compositor-trial-plan.md` §5.B on the Verdin iMX95. Host only: no board was touched (the board has been off the farm since 2026-12-10), nothing was run on a compositor, no timing, no hardware milestone claimed.

Files: `crates/composition-fake/tests/data/trial-scenes/imx95-verdin.xcheck` and the scenes `imx95-a-shm.scene`, `imx95-b-egl-fullscreen.scene`, `imx95-c-dmabuf.scene`, `imx95-d-shm-terminal.scene`. `tests/trial_scenes_all.rs` pairs them with the xcheck by the stem token `imx95`. Run:

```
for s in crates/composition-fake/tests/data/trial-scenes/imx95-*.scene; do
  cargo run -q -p composition-fake --example trial_advise -- \
    crates/composition-fake/tests/data/trial-scenes/imx95-verdin.xcheck "$s" || exit 1; done
```

Tags: **observed (date)**, **read from source**, **inferred**, **not measured**.

## 1. Compositor version: a conflict to settle on the board

The trial plan (§2) and `docs/wp5-trial-scenes-source.md` assume Weston 12.0.5. The only reading of the image is `weston --version` = `weston 12.0.4` (package `weston 12.0.4.imx-r0`), observed 2026-11-28 (`docs/weston-imx-lease.md` O1, O2, L8). The 12.0.4 backend-drm is byte-identical to 12.0.5 (read from source, same doc O8), so the plane-assignment code read for 12.0.5 applies, but the §5.B step 1 `weston --version` must be repeated and recorded. Until then the version is observed 12.0.4 (2026-11-28), the scenes' client sources are read from upstream 12.0.5 (`docs/wp5-trial-scenes-source.md`), and whether the NXP fork's clients differ is not checked.

## 2. Capability data: `imx95-verdin.xcheck`

The plane, format and output lines are copied unchanged from `tools/liftoff-crosscheck/topologies/imx95-observed.xcheck`, which is hand-written from `docs/imx95-probe-2026-11-28.txt` (`probe --raw /dev/dri/card0`, commit eab4162). The origin line cites that and says the board was not re-probed. No other i.MX95 plane or probe record exists under `docs/` (searched `imx95-*`, `m1-imx95-report.md`, `platform-capabilities.md`); `docs/weston-imx-lease.md` gives the compositor, not planes.

| Value | In the file | Tag | Source |
|---|---|---|---|
| driver, kernel, image | imx95-dpu 1.0.0, 6.6.157-7.8.0, Toradex Reference Multimedia Image 7.8.0 | observed 2026-11-28 | probe header and raw lines |
| output | `output 39 1280 800 59993` (CRTC 39, connector 41 LVDS-1, 1280x800 @ 59.993 Hz) | observed 2026-11-28 | probe `output 0`, `crtc 39` |
| CRTC 50 | second CRTC, inactive, no output line | observed 2026-11-28 | probe `crtc 50 inactive` |
| planes | 31 primary, 42 primary, 51 59 67 75 83 overlay | observed 2026-11-28 | probe plane list |
| outputs mask | 0x1 on all but plane 42 (0x0; reaches CRTC 50 only) | observed 2026-11-28 | probe `outputs 0b0` |
| zpos range | `0..5` on every plane | observed 2026-11-28 | probe `zpos 0..=5` |
| zpos_now | 31=5, 42=0, overlays=1 | observed 2026-11-28; Weston's state at capture, not a default | probe raw dump |
| alpha, blend | alpha=1; opaque, premul, coverage | observed 2026-11-28 | probe |
| transforms | `-` (no rotation property in the dump) | observed 2026-11-28 | probe raw dump |
| formats | 13 per plane, all modifier 0x0: AR24 XR24 AB24 XB24 RA24 RX24 BA24 BX24 RG16 YUYV UYVY NV12 NV21 | observed 2026-11-28 | probe `IN_FORMATS` |
| profile | `profile imx95dpu` (scaling, max source, groups come from `DriverProfile::Imx95Dpu`, not from lines of the file) | read from source (`docs/imx95-dpu-source-6.6.md`, `crates/composition-drm/src/profile.rs`); not measured on the board | xcheck header of the topology |
| edge rule, scaler limits on the live board | not in the file | not measured | — |

Not present in the recorded data, so not in the file: any AFBC or vendor modifier, any scaling figure, max source size, a cursor plane. The probe reports cursor caps 64x64 but no cursor plane.

## 3. Scenes

Scenes A to D of `docs/wp5-trial-scenes-source.md` §3 (3 to 5 per board, plan §4). All use `output 39`, the recorded output id. Each file lists only the client's surface; the image's shell surfaces (background, panel, cursor) are not in the scene and must be added from the DRM state dump at run time. No scene has a `compositor=` field: nothing was recorded (use `scripts/trial-scene-annotate*` after the run).

| Scene | Client and flags | Layer(s) in the file | Size | Format | Modifier | Tag |
|---|---|---|---|---|---|---|
| A `imx95-a-shm` | `weston-simple-shm` | shm-window | 250x250 | XR24 | 0x0 (wl_shm has none) | read from source (`simple-shm.c:693`, `:426`) |
| B `imx95-b-egl-fullscreen` | `weston-simple-egl -f -o` | egl-full | 1280x800 | XR24 | 0x0 | size: inferred from output 39; format: inferred (EGL config, `-o` gives alpha size 0); modifier: inferred, GPU/GBM choice not measured |
| C `imx95-c-dmabuf` | `weston-simple-dmabuf-egl -s 256` | dmabuf-win | 256x256 | XR24 | 0x0 | size and format default: read from source (`simple-dmabuf-egl.c:1525,1529`); modifier: inferred, the real one is chosen by GBM and EGL and may be one no plane lists (not measured) |
| D `imx95-d-shm-terminal` | `weston-simple-shm` plus `weston-terminal` | shm-window, terminal | 250x250; terminal 700x450 | XR24; AR24 | 0x0 | shm-window as A; terminal format inferred (`window.c:719-722`), pixel size is a placeholder: font dependent, 80x24 cells (formula read from source, pixels not measured) |

`dst=` in every scene is a placeholder (window position is Weston's choice, except B, which is the full output). `z` is the stack position. Sizes, format and modifier of B, C (modifier) and D (terminal) must be replaced from the compositor or the state dump at run time, or the scene dropped (plan §5.A.4, §8).

Left out: scene E (`weston-simple-dmabuf-feedback`): it lives 3 s, so the two state dumps a few seconds apart do not fit, and it needs a scanout tranche a stock Weston may not send (source note §2.3, §3). The `-g` (direct display) variant of C has the same metadata, so it has no own file; it is a run-time flag of scene C. Which clients are installed on the image is not measured; a scene without an installed client is out (plan §5.B.3).

## 4. Advice on the recorded data (host, planner only)

Output of the command above; kernel column `not measured` for every row.

| Scene | advise |
|---|---|
| A | shm-window: plane 31 (zpos 0) |
| B | egl-full: plane 31 (zpos 0) |
| C | dmabuf-win: plane 31 (zpos 0) |
| D | shm-window: plane 31 (zpos 0); terminal: plane 51 (zpos 1) |

With one layer a primary plane is chosen; this says nothing about Weston, which also has shell surfaces and a renderer. Differences are expected and are reported, not graded.

## 5a. Frames files

One frames file per scene sits next to the scene: `crates/composition-fake/tests/data/trial-scenes/imx95-{a-shm,b-egl-fullscreen,c-dmabuf,d-shm-terminal}.frames.xcheck`. They have the layout of the `rk3588-*` and `imx8mp-x2-*` frames files (`docs/libliftoff-crosscheck.md` section 5) and are the input of `liftoff-crosscheck real` for the TEST_ONLY column of section 4 (§5.B of the trial plan).

- Topology: the plane, output and format lines of `imx95-verdin.xcheck`, copied unchanged; so plane ids (31, 42, 51, 59, 67, 75, 83), the output 39 and its mode 1280x800 at 59993 are read from the xcheck (recorded 2026-11-28), not measured. The board is off; nothing was re-probed.
- Frame: `output=39`; one `buffer` and one `layer` per scene layer, with size, format (XR24, AR24) and modifier 0x0 read from the scene; `dst` is the scene's placeholder. Layer blend is `opaque` for XR24 and `premul` for AR24 (scene D terminal), and alpha 65535: read from the scene, not from a client.
- The frame lists every layer of the scene; the planner assigns the planes. The files do not hold the advice's plane choice (section 4 gives it); to check the advice itself, compare `trial_advise` with the planes `real` reports.
- Check done on the host only: each file parses and runs with `liftoff-crosscheck run <file> --driver <fake driver>` (fake kernel model, no device): all four frames `both-accept`, no findings. This is a model result, not a kernel TEST_ONLY.
- Before the board run, re-read the dst rectangles and any non-zero modifier from the state dump (scene C's real dmabuf modifier may not be 0x0), and compare a fresh probe with `imx95-verdin.xcheck` first (section 5).

## 5. Open for the board

- `weston --version` (12.0.4 or 12.0.5), installed clients, debugfs access: not measured.
- A fresh probe must equal `imx95-verdin.xcheck` (plan §5.B.2); a mismatch stops the trial.
- Whether Weston can run the scenes with the 13 formats at modifier 0x0 only: a GPU buffer with a vendor modifier would make the advice refuse it (format/modifier), which is a finding for the capability data only if the kernel accepts it.
