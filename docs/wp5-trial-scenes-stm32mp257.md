# WP5 trial: STM32MP257F-DK scenes and TEST_ONLY frame files

Written 2026-12-20 for `docs/wp5-compositor-trial-plan.md` §4/§5.A.4. Host only: no board was touched, nothing was run on a compositor, no timing, no hardware milestone claimed. Portability evidence; nothing here counts toward M1 to M3.

Tags: **observed (date)**, **read from source**, **inferred**, **not measured**.

Files (all in `crates/composition-fake/tests/data/trial-scenes/`): the topology `stm32mp257-dk.xcheck`, six scenes `stm32mp257-dk-<name>.scene` and their `stm32mp257-dk-<name>.frames.xcheck`. The test `crates/composition-fake/tests/trial_advise_stm32mp257.rs` pins §2 and §3. The runbook is a separate file (`3ec4792b:docs/wp5-trial-runbook-stm32mp257f-dk.md`); this page does not write it.

## 1. What the buffers are, and what Weston is

**The buffer metadata in every scene is from the trial plan and the cited source notes, not observed from real client buffers** (inferred). The plan (§5.A.4) says metadata must match real client buffers or the scene is dropped, so each scene is a **candidate**: on the board check size, format and modifier against the state dump and drop or correct the scene if it differs. `dst=` is a placeholder for the compositor's choice and `z` is the stack order; the shell's own surfaces (background, panel, cursor) are not in the scenes. `compositor=` fields are empty (the table shows "not recorded").

All scenes use `output 41` (observed 2026-12-13, the only CRTC, HDMI-A-1 1920x1080 @ 60.000 Hz).

The Weston on the board: the image is ST OpenSTLinux `5.0.17-openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10`, kernel 6.6.129 (observed 2026-11-27, `docs/platform-capabilities.md`). Its Weston is **13.0.1** by the recipe file name `weston_13.0.1.bbappend` only (read from source, `docs/stm32mp257-weston-plane-use-source.md` S1); the running version is **not measured** (the board session reads it). The renderer is GL by ST's default, with pixman if `check-gpu` finds no GPU (read from source, S6, S7; which one runs is inferred, S10, not measured). The Weston expectation column below follows §3b and §4 of that note (rows W1 to W16, P1 to P9).

## 2. Topology `stm32mp257-dk.xcheck`

| Item | Value | Tag |
|---|---|---|
| Output | CRTC 41, 1920x1080 @ 60.000 Hz, HDMI-A-1 (DSI host to ADV7535) | observed 2026-12-13 (probe), 2026-11-27 |
| Planes | 34 primary, 42 overlay, 49 overlay; all reach output 41; no cursor plane | observed 2026-12-13 |
| zpos | writable 0..2 on all three, primary included | observed 2026-12-13 |
| Formats | 20 / 24 / 16 lines on 34 / 42 / 49 (the 21 / 25 / 17 of `platform-capabilities.md` less C8, which the probe prints as `C8??` and the file does not carry); modifier linear only | observed 2026-11-27, 2026-12-13 |
| YUV | NV12 NV21 YU12 YV12 on plane 42 only; packed YUYV YVYU UYVY VYUY on 34 and 42; none on 49 | observed 2026-12-13 |
| Alpha, blend | plane alpha 0..65535 on all; no `pixel blend mode` property; file says `blend=premul` | alpha observed 2026-11-27; premul is the engine's derived default (inferred) |
| Scaling | 34 and 42: up to 1080x (`1080 << 16`), down 1.0; 49: none (1:1 only) | measured 2026-11-27 per the `Stm32Ltdc` notes in `profile.rs` (`TEST_ONLY` only, the commit bodies are empty); scaler present on layers 0 and 1: observed 2026-11-27 |
| Transforms | 34: normal, rot90, rot180, rot270, flip_h, flip_v; 42, 49: normal, flip_h, flip_v | observed 2026-11-27 (property table); read from source (`stm32mp257-ltdc-transform-source.md`) |
| `max_source`, `full_output` | none, 0 (no source states a rule; the DRM framebuffer limit 2048 is not a plane source limit) | read from source |
| Rot90 on plane 34 | a committed rot90/rot270 reaches a null dereference (no rotation-memory); `TEST_ONLY` only | read from source / inferred (`stm32mp257-plane34-rotation-defect.md`) |

**Difference from `DriverProfile::Stm32Ltdc`.** The profile (`crates/composition-drm/src/profile.rs`) sets `blend=coverage` only on every non-cursor plane (straight alpha), so the planner refuses a premultiplied layer. The `trial_advise` reader and `liftoff-crosscheck` have no STM32 profile (generic, imx95dpu, imx8mp only), so the file carries the profile's scaling values on the plane lines and **keeps `blend=premul`**, as the observed topology of 2026-12-13 does. The reason is in the file header: with coverage-only planes the advice has no plane for its premultiplied composition target (`NoComposePlane`, reason BLEND) and refuses every scene that has an AR24 premultiplied layer. The test pins this (rewriting `premul` to `coverage` gives `NoComposePlane`/BLEND for scene d and still gives plane 34 for scene b). Whether the engine profile's straight-alpha rule matches the kernel for AR24 is not measured here; the kernel `TEST_ONLY` of scenes c and d on the board answers it (the frame files say `blend=premul`).

## 3. Scenes and advice

Advice is `composition-fake`'s `trial_advise` (planner only, composition allowed), pinned in the test. Weston expectation is **inferred** from the source note; it has not been run.

| File (`stm32mp257-dk-<name>.scene`) | Views | Why it exists | Weston expectation (inferred) | Host advice (planner only) |
|---|---|---|---|---|
| `a-egl-fullscreen` | 1920x1080 XR24 | Fullscreen EGL client (`weston-simple-dmabuf-egl` is on the image, S9). | Plane 34 directly if the client's dma-buf is linear with a format plane 34 lists and the surface is opaque and fills the output (W6, W10); otherwise the renderer, also plane 34. The Mesa/Vivante modifier is not measured. | `full` on plane 34 (zpos 0); 1 of 1 on planes |
| `b-shm-window` | 250x250 XR24 | A wl_shm window, the common desktop case. | Renderer: an SHM view can only go to a cursor plane and there is none (W7, P3, P4). Planes 42 and 49 stay unbound; plane 34 holds the renderer's frame. | `shm` on plane 34 (zpos 0); 1 of 1 |
| `c-shm-terminal` | 250x250 XR24 + 700x450 AR24 | SHM window plus a terminal (size is font dependent, placeholder 700x450; terminal alpha premultiplied, inferred). | Both on the renderer, as b (W7). | `shm-window` plane 34, `terminal` plane 42 (zpos 1); 2 of 2 |
| `d-translucent-panel` | 1920x1080 XR24 + 400x300 AR24, alpha 52428, premul | Translucent panel over a desktop. | Renderer (SHM view, W7); even a dma-buf would need the blend property that the kernel lacks here (observed 2026-11-27) and a plane alpha range (U10, W8; the planes do have alpha 0..65535). | `desktop` plane 34, `panel` plane 42 (zpos 1); 2 of 2 |
| `e-two-windows` | two 960x540 XR24 | Two overlapping windows. | Renderer if SHM (W7). If both are dma-buf EGL clients: an overlay for a non-intersecting view only (P7), zpos from `zpos_max` 2 down (W9, P5). | `window-a` plane 34, `window-b` plane 42 (zpos 1); 2 of 2 |
| `f-video-nv12` | 1920x1080 XR24 + 640x360 NV12 shown at 960x540 | Video on the only YUV plane. `weston-simple-dmabuf-v4l` would hand over the dma-buf (S9); `docs/stm32mp257-ltdc-yuv-source.md` covers the YUV-to-RGB path. | The NV12 dma-buf on plane 42 only (P8; 15.0.0 would also need `COLOR_ENCODING`/`COLOR_RANGE`, 13.0.1 has no such check, W15); the desktop on the renderer. A 1.5x upscale is not checked in userspace (W13); the kernel decides. | `desktop` plane 34, `video` plane 42 (zpos 1); 2 of 2 |

Every advice row has `compose run: none` and `timing: not measured`; "kernel accepts advice (TEST_ONLY)?" is **not measured** until the board session. The expected Weston-versus-advice difference is the main thing the board can show: advice puts SHM views on planes, while Weston is expected (inferred) to keep them on the renderer. Plane 34 takes a non-fullscreen window in the kernel (the primary accepted a 384x540 window at 960,270, observed 2026-11-27).

Not covered: a rotate-90 scene (the DSI-1 `transform=rotate-90` of ST's `weston.ini` does not apply to HDMI-A-1, P9; a committed rot90 on plane 34 would crash, so it is not a trial scene) and a scene with a cursor (no cursor plane, software cursor, P3).

## 4. Frame files

`profile generic` with the constraints on the plane lines, as the board xchecks of 2026-12-15 did. Each file has the topology of §2 (no `edge=` token), one buffer per scene layer (size, format, modifier 0x0), and one frame named after the scene suffix with the layers' `dst`, `z`, `alpha` and `blend` (opaque for XR24 views, premul for the AR24 ones). All six parse with `liftoff-crosscheck` (checked 2026-12-20 by running `liftoff-crosscheck real <file> --device <missing path>`: the error is the missing device, not the file, after the reader has read the frames; a non-xcheck input fails on `xcheck line 0` instead). The frames were not run on a board.
