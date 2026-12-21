# WP5 trial: i.MX8M Plus (Armadillo-X2) capability data and scenes (host inputs)

> Note, 2026-12-21: the raw logs, captures and pictures, and the superseded or internal pages, that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-20 for the WP5 compositor trial (`docs/wp5-compositor-trial-plan.md`) in its secondary-board form on the Atmark Techno Armadillo-X2, following `docs/wp5-trial-scenes-imx95.md`. Host only: no board was touched, nothing was run on a compositor, no timing, no hardware milestone claimed. Portability evidence only; this counts toward none of M1, M2 or M3.

Files: `crates/composition-fake/tests/data/trial-scenes/imx8mp-x2.xcheck` and the scenes `imx8mp-x2-a-shm.scene`, `imx8mp-x2-b-egl-fullscreen.scene`, `imx8mp-x2-c-dmabuf.scene`, `imx8mp-x2-d-shm-terminal.scene`, `imx8mp-x2-e-two-windows.scene`, `imx8mp-x2-f-fullscreen-window.scene`. `crates/composition-fake/tests/trial_scenes_all.rs` pairs them with the xcheck by the stem token `imx8mp`. Run:

```
for s in crates/composition-fake/tests/data/trial-scenes/imx8mp-x2-*.scene; do
  cargo run -q -p composition-fake --example trial_advise -- \
    crates/composition-fake/tests/data/trial-scenes/imx8mp-x2.xcheck "$s" || exit 1; done
```

Tags: **observed (date)**, **read from source**, **inferred**, **not measured**.

## 1. Compositor: a container image, version to confirm on the board

The only Weston on this board is in the container image `localhost/at-debian-image:latest` (= `v2.1.0`): `weston`, `libweston-14-0` **14.0.2+imx-3**, `seatd` 0.9.1-1, the `drm-backend`, `gl-renderer` and `g2d-renderer` modules, and the example clients — observed 2026-12-19 (`docs/wp5-compositor-scout-x2-2026-12-19.md`; the version is the dpkg version read from the image archive, `weston --version` was not run, and the NXP fork may differ from upstream: not measured). The trial plan (§2) and `docs/wp5-trial-scenes-source.md` assume Weston 12.0.5; 14.0.2+imx-3 is two majors away, so the client line numbers below (read from upstream 12.0.5) are **read from source at 12.0.5 only**, and whether the fork's clients differ is not checked. A state-propose source note for 14.0.2+imx-3 is a separate item (`docs/wp5-evidence-index.md` will list it). A trial run needs a new `podman run` of that image (scout: "For a later trial on this board"); no Weston unit exists, and starting a new container needs the farm owner's decision.

Clients installed in the image, observed 2026-12-19 from the image archive file list (`docs/wp5-compositor-scout-x2-2026-12-19/look.txt`): `weston-simple-shm`, `weston-simple-egl`, `weston-simple-dmabuf-egl`, `weston-simple-dmabuf-feedback`, `weston-simple-dmabuf-v4l`, `weston-terminal`, `weston-debug` and others. The board host itself has no weston, no seatd and no Wayland libraries (observed 2026-12-19): the scenes are driven from inside the container.

## 2. Capability data: `imx8mp-x2.xcheck`

The plane, format and output lines come from `docs/observed/imx8mp-x2-2026-11-28/probe-card1.txt` (`probe --raw /dev/dri/card1`, binary built at commit 798fd28; written up in `docs/imx8mp-x2-board.md`, folded into `docs/platform-capabilities.md` "NXP i.MX8M Plus (LCDIFv3)"). No other i.MX8M Plus plane record exists: the 2026-12-19 scout read no plane list (debugfs not mounted, observed 2026-12-19).

| Value | In the file | Tag | Source |
|---|---|---|---|
| board, kernel, OS | Armadillo-X2, i.MX8MP rev 1.1, kernel `6.12.105-0-at`, Armadillo Base OS `3.24-at.3` | observed 2026-11-28 | `docs/observed/imx8mp-x2-2026-11-28/README.md`; kernel and Alpine 3.24.1 re-seen 2026-12-19 |
| driver | `imx-drm` 1.0.0 on card1; CRTCs from vendor `imx-lcdifv3` | observed 2026-11-28 | probe raw header; "vendor kernel, not mainline `imx-lcdif`" is inferred there |
| output | `output 37 1920 1080 60000` (CRTC 37 = LCDIF3 → connector 41 HDMI-A-1, active 1920x1080 @ 60.000 Hz) | observed 2026-11-28 | probe `output 0: crtc 37 1920x1080 @ 60.000 Hz`; LCDIF-to-CRTC mapping inferred in `docs/imx8mp-x2-board.md` |
| CRTC 34 | second CRTC (LCDIF2 → connector 39 LVDS-1), inactive, connector disconnected, 0 modes → no output line | observed 2026-11-28 | probe raw (`video=LVDS-1:d` on the kernel command line; enabling LVDS would be a boot-chain change) |
| planes | 35 primary, 32 primary; **no overlay, no cursor** | observed 2026-11-28 | probe plane list; `kms_sweep` finds one candidate plane for CRTC 37 (`docs/imx8mp-x2-board.md` ## TEST_ONLY results) |
| outputs mask | 0x1 on plane 35, 0x0 on plane 32 (reaches CRTC 34 only) | observed 2026-11-28 | probe `outputs 0b1` / `0b0` |
| zpos | `zpos=fixed:0` on both planes (immutable range `0..=0`) | observed 2026-11-28 | probe and `props-card1.txt` |
| zpos_now | not given; zpos is fixed 0 and the advisory planner ignores `zpos_now` | observed 2026-11-28 | probe `zpos fixed 0` |
| alpha | `alpha=0` | observed 2026-11-28 | no `alpha` property (`props-card1.txt`) |
| blend | `blend=premul` | inferred | no `pixel blend mode` property (observed 2026-11-28); `[premultiplied]` is composition-drm's derived default when the property is absent, printed in the probe header, not a kernel value (`docs/imx8mp-x2-board.md`, Planes per CRTC) |
| transforms | `transforms=-` | observed 2026-11-28 | no `rotation` property (`props-card1.txt`) |
| formats | 7 per plane, all at modifier 0x0: XR24 AR24 RG16 XB24 AB24 AR15 XR15 | observed 2026-11-28 (formats); modifier inferred | probe `formats (7)`; no `IN_FORMATS` and `DRM_CAP_ADDFB2_MODIFIERS` = 0 (observed 2026-11-28), so 0x0 is the implicit linear layout |
| scaling | left out of the plane lines; none from `profile imx8mp` | observed 2026-11-28 | a scaled primary is refused by TEST_ONLY with `ERANGE`; `scale_probe`: 1:1 only (`docs/imx8mp-x2-board.md` ## TEST_ONLY results) |
| full-output-only | on both planes, set by `profile imx8mp` (was `full_output=1` on the plane lines until 2026-12-20) | observed 2026-11-28 (TEST_ONLY); full-size side inferred | only plane 35, only full-screen at (0,0), 1:1 (`docs/imx8mp-x2-board.md`); `DriverProfile::Imx8mpLcdifv3` sets `full_output_only` and scaling none, the full-size rule `inferred` there (`crates/composition-drm/src/profile/imx8mp.rs`) |
| max_source | not given (= none) | not measured | — |
| group lines | none | read from source | no shared scaler group on this driver; `profile imx8mp` adds none |
| profile line | `profile imx8mp` (since 2026-12-20; was `profile generic`) | read from source; observed 2026-11-28 | the `trial_advise` reader maps `imx8mp` to `DriverProfile::Imx8mpLcdifv3` (`crates/composition-drm/src/profile/imx8mp.rs`), which sets scaling none and `full_output_only` on every non-cursor plane. The rules: a plane exactly full-output at (0,0) or `EINVAL` (S1/S4) and no scaling or `ERANGE` (S2), `docs/imx8mp-x2-display-atomic-check-source.md`; linear buffers only, `docs/imx8mp-x2-gl-modifier-source.md` (the format lines list modifier 0x0 only, so the planner refuses any other); two primary planes and no overlay, `docs/weston-12.0.5-x2-state-propose-notes.md` (the plane lines as probed). One unit test per rule in `crates/composition-fake/tests/trial_advise_imx8mp_x2.rs` (`rule_*`). The four `*.frames.xcheck` files (`imx8mp-x2-a-shm`, `-b-egl-fullscreen`, `-c-dmabuf`, `-d-shm-terminal`) dropped the `full_output=1` workaround on 2026-12-20 and carry `profile imx8mp edge=accept`: `tools/liftoff-crosscheck` now reads that profile and sets the same full-output-only constraint; no frames file keeps the workaround |

Not present in the recorded data, so not in the file: any modifier beyond the implicit linear layout, any scaling figure, max source size, a cursor plane (`DRM_CAP_CURSOR_WIDTH/HEIGHT` say 64x64 but no cursor plane exists, observed 2026-11-28), and the second CRTC as an output (LVDS-1 is disconnected with 0 modes).

## 3. Scenes

Six scenes (this preparation item allows 4 to 6; the plan §4 says 3 to 5 per board, and on this board the advice is the same for whole families of scenes — the board session may drop the least informative ones). All use `output 37` (the recorded output id; it is also the CRTC id, which `scripts/trial-scene-annotate.py` wants). Each file lists only the client's surfaces; the shell surfaces of the image's Weston (background, panel, cursor) are not in the scene and must be added from the DRM state dump at run time. No scene has a `compositor=` field: nothing was recorded; `scripts/trial-scene-annotate.py` fills it from the two state dumps after the run, as intended for the i.MX95 scenes. Client metadata is read from upstream Weston 12.0.5 (`docs/wp5-trial-scenes-source.md` §2; `file:line` references there); whether the image's 14.0.2+imx clients match is not measured.

| Scene | Client and flags | Layer(s) in the file | Size | Format | Modifier | Tag |
|---|---|---|---|---|---|---|
| A `imx8mp-x2-a-shm` | `weston-simple-shm` | shm-window | 250x250 | XR24 | 0x0 (wl_shm has none) | read from source at 12.0.5 (`simple-shm.c:693`, `:426`) |
| B `imx8mp-x2-b-egl-fullscreen` | `weston-simple-egl -f -o` | egl-full | 1920x1080 | XR24 | 0x0 | size: inferred from output 37; format: inferred (`-o` → alpha size 0); modifier: inferred, the Vivante EGL choice is not measured |
| C `imx8mp-x2-c-dmabuf` | `weston-simple-dmabuf-egl -s 256` | dmabuf-win | 256x256 | XR24 | 0x0 | size and default format: read from source at 12.0.5 (`simple-dmabuf-egl.c:1525,1529`); modifier: inferred, the real one is chosen by GBM and EGL and may be none a plane lists (not measured) |
| D `imx8mp-x2-d-shm-terminal` | `weston-simple-shm` plus `weston-terminal` | shm-window, terminal | 250x250; terminal placeholder 700x450 | XR24; AR24 | 0x0 | shm-window as A; terminal format inferred (`window.c:719-722`), pixel size not measured (80x24 cells, font dependent) |
| E `imx8mp-x2-e-two-windows` | `weston-simple-shm` plus `weston-simple-egl` (window defaults) | shm-window, egl-window | 250x250; 250x250 | XR24; AR24 | 0x0 | egl window size read from source at 12.0.5 (`simple-egl.c:1313-1315`); AR24 inferred (no `-o`, alpha size 1 requested) |
| F `imx8mp-x2-f-fullscreen-window` | `weston-simple-egl -f -o` plus `weston-simple-shm` | egl-full, shm-window | 1920x1080; 250x250 | XR24; XR24 | 0x0 | B plus A |

`dst=` in every scene except B and the egl-full layer of F is a placeholder (window position is Weston's choice; there the dst is the full output). `z` is the stack position. Sizes, format and modifier of B, C (modifier), D (terminal), E (egl-window) and F (egl-full) must be replaced from the compositor or the state dump at run time, or the scene dropped (plan §5.A.4, §8). On this board a non-fullscreen buffer cannot be placed on any plane, so where the advice says `compose`, a Weston that places such a window on a plane would be the finding.

Left out: `weston-simple-dmabuf-v4l` (the video dmabuf client): it needs a V4L2 capture device and none is recorded on this board — not measured; scene C already drives the dmabuf buffer kind. `weston-simple-dmabuf-feedback`: it lives 3 s, so two state dumps a few seconds apart do not fit (same reasoning as the i.MX95 scenes). `weston-scaler`: there is no scaler on this driver (observed 2026-11-28), so it adds nothing over C/E.

## 4. Advice on the recorded data (host, planner only)

Output of the command at the top; kernel column `not measured` for every row, no `compositor=` typed in. The same with `profile generic` plus `full_output=1` on the plane lines (before 2026-12-20) and with `profile imx8mp` (after): the advice did not change in any of the six scenes, so neither the pins in `crates/composition-fake/tests/trial_advise_imx8mp_x2.rs` nor the frames files changed. Host run of 2026-12-20, planner only.

| Scene | advise before (`profile generic`, `full_output=1`) | advise after (`profile imx8mp`) |
|---|---|---|
| A | shm-window: compose (blocker: static, FULL_OUTPUT); compose run 0..0, target on plane 35 | same |
| B | egl-full: plane 35 (zpos 0) | same |
| C | dmabuf-win: compose (blocker: static, FULL_OUTPUT); compose run 0..0, target on plane 35 | same |
| D | shm-window: compose (static, FULL_OUTPUT); terminal: compose (static, BLEND \| FULL_OUTPUT); compose run 0..1, target on plane 35 | same |
| E | shm-window: compose (static, FULL_OUTPUT); egl-window: compose (static, BLEND \| FULL_OUTPUT); compose run 0..1, target on plane 35 | same |
| F | egl-full: compose (blocker: combination); shm-window: compose (static, FULL_OUTPUT); compose run 0..1, target on plane 35; candidates: 2 | same |

What this shows, on one primary plane per CRTC that takes only a full-screen 1:1 buffer: only a full-screen buffer is placed (B); everything else composes into one frame on plane 35, which matches the recorded planner behavior ("all but one layer fall back to composition into the primary frame", `docs/platform-capabilities.md`, i.MX8M Plus section). Two data notes:

- The `BLEND` reason on the AR24 layers of D and E comes from the derived `blend=premul` (§2): the layer blend defaults to opaque, an AR24 buffer is not known-opaque, and a premul-only blend list rejects it. The kernel has no blend property at all, so this is a capability-data effect, not a kernel rule; the board TEST_ONLY verdict on such a buffer is what grades it (a refusal the kernel does not confirm is a finding for the capability data).
- In F the full-screen layer alone would take plane 35, but the composition target of the window needs the same plane, so the planner composes the whole run (combination blocker, 2 candidates).

Differences from Weston are expected and are reported, not graded.

## 5. Open for the board

- `weston --version` inside the container, the Weston command line, and which `weston.ini` and shell the container starts: not measured.
- A fresh probe of card1 must equal `imx8mp-x2.xcheck` (plan §5.B.2); a mismatch stops the trial.
- debugfs is not mounted on the board host (observed 2026-12-19), so the DRM state dump needs it mounted and unmounted again (a board change for the trial session), and the dump must name the active CRTC 37.
- Starting Weston means a new `podman run` of `at-debian-image:latest` (scout): a farm-owner decision, with `/dev/dri`, `/dev/galcore` and the Vivante userspace, `weston --backend=drm`; what that Weston offers (formats, modifiers, protocols) is not measured.
- The real buffer format and modifier of B, C, E, F (Vivante EGL/GBM choices) must come from the run; with `DRM_CAP_ADDFB2_MODIFIERS` = 0 the kernel takes only the implicit linear layout, so any compressed or tiled buffer there is a compositor-side copy or a refusal, not a scanout.
- Whether the image's 14.0.2+imx clients still allocate the 12.0.5 formats and sizes: not measured.
