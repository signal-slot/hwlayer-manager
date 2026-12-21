# WP5 trial: Raspberry Pi 5 (BCM2712) capability data and scenes

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-20 for `docs/wp5-compositor-trial-plan.md` §5 (secondary board). Host only: no board was touched, nothing was run on a compositor, no timing, no hardware milestone claimed. The trial itself is **blocked by image** (no compositor installed, observed 2026-12-19, [`wp5-trial-rpi5-2026-12-19.md`](wp5-trial-rpi5-2026-12-19.md); request: [`wp5-rpi5-compositor-request.md`](wp5-rpi5-compositor-request.md)). These files let the trial run the day an image has one.

Tags: **observed (date)**, **read from source**, **inferred**, **not measured**.

Files, all in `crates/composition-fake/tests/data/trial-scenes/`: `bcm2712-rpi5.xcheck` and `bcm2712-rpi5-<name>.scene` (six), and, per scene, `bcm2712-rpi5-<name>.frames.xcheck` (see "Frame files for TEST_ONLY").

## 1. Capability file

`bcm2712-rpi5.xcheck` is `tools/liftoff-crosscheck/topologies/bcm2712.xcheck` with its constraint lines unchanged (observed 2026-11-28, `platform-capabilities.md` BCM2712 section; constraints from `hvs-backend-design.md`), and a new header that cites every value. Sources of the values:

| Value | Source | Tag |
|---|---|---|
| Output 94, 1920x1080 @ 60 Hz; 4 primaries (48 67 83 95), 12 overlays (107 118 ... 228) | the recorded probe, [`bcm2712-plane-count-source.md`](bcm2712-plane-count-source.md) §3 | observed 2026-11-28 |
| Only plane 83 and the overlays reach output 94; other primaries serve other CRTCs | same, §2-§3 (S2, S5, S6) | observed 2026-11-28 / read from source (rpi-6.18.y `16ae2649`) |
| zpos: primary fixed 0, overlay 1..17; transforms rot0/180, reflect x/y | same S1, S6 | read from source |
| NV12 and RGB formats on every plane, linear | [`bcm2712-yuv-planes-source.md`](bcm2712-yuv-planes-source.md) Y1-Y4, Y10 | read from source |
| No SAND128/SAND256 in the file (the probe prints no modifiers) | same Y7-Y9 | read from source; gap in the data |
| 600 MHz per HDMI port: does not bind at 1080p60 | [`bcm2712-hdmi-limits-source.md`](bcm2712-hdmi-limits-source.md) H1-H2 | read from source |
| Edge rule accept | `liftoff-board-rpi5-2026-11-29.md` | observed 2026-11-29 |

Not expressible: LBM (64 handles) and UPM (32) budgets, the dlist cap ([`bcm2712-dlist-limits-source.md`](bcm2712-dlist-limits-source.md), size value still open), scaling limits (the file says `scaling=none`, so advise refuses any scaled layer), the 40 planes outside the 16-plane cut view, and the Cursor-type plane of CRTC 0 (S8). Output id 94 is the one recorded active CRTC; which of pv0/pv1 it is, is not recorded.

## 2. Scenes

All scenes use `output 94`. Buffer metadata is from the trial plan and source notes, **not observed from real client buffers** (no client installed); each is a candidate to check against the compositor's output and drop if it differs (plan §5.A.4). Modifier 0x0 everywhere: the GL stack's choice on this board is not measured. `compositor=` fields are empty.

| File (`bcm2712-rpi5-<name>.scene`) | Views | Why |
|---|---|---|
| `fullscreen-linear` | 1920x1080 XR24 | scanout on primary plane 83 |
| `gears-single` | 300x300 XR24 window | one windowed opaque client |
| `gears-trio` | three 300x300 XR24 | overlay count and zpos order |
| `translucent-panel` | desktop XR24 + 400x300 AR24 premul, alpha 52428 | translucent view; vc4 lists per-plane alpha and premul |
| `video-nv12` | desktop + 640x360 NV12 scaled to 960x540 | YUV plus scaling |
| `shm-window` | 250x250 XR24, wl_shm style | shm path; advise sees only format and modifier |

There is no AFBC scene (vc4 has no AFBC; the Broadcom modifiers are not in the data).

## 3. Advice on the recorded data (host)

Command from the contract: `for s in .../bcm2712-rpi5-*.scene; do cargo run -q -p composition-fake --example trial_advise -- .../bcm2712-rpi5.xcheck "$s" || exit 1; done` (exit 0, 2026-12-20; a §4 table per scene, the TEST_ONLY column "not measured").

| Scene | advise |
|---|---|
| fullscreen-linear, gears-single, shm-window | plane 83 (zpos 0) |
| gears-trio | planes 83, 107, 118 (zpos 0, 1, 2) |
| translucent-panel | desktop plane 83, panel plane 107 |
| video-nv12 | desktop plane 83; video composed (blocker static, SCALING); compose target plane 107 |

The `video-nv12` refusal is a data limit (`scaling=none`), not a recorded HVS fact. No Weston expectation is written: nothing on this board's compositor is read yet (the Weston notes cover 12.0.5/14.0.2 generally; which one the future image ships is not known).

## 4. Pairing with `tests/trial_scenes_all.rs`

The stem rule takes the scene stem's first `-` token (`bcm2712`) and picks the first `*.xcheck` in that directory whose stem starts with it. `bcm2712-rpi5.xcheck` is the only match, so all six scenes pair with it (not the i.MX95 default). Verified by `cargo test --workspace`.

## 5. Open questions

1. Which compositor and version the image will ship (decides the debug-scope parser and the source note to read).
2. Real client buffer sizes, formats and modifiers (SAND/linear) on this stack; add them to the xcheck if the compositor allocates them.
3. Scaling limits and LBM/UPM/dlist budgets: copy from the source notes into the data, or leave to TEST_ONLY.
4. A plane that advise assigns and the kernel refuses (for example a 3-plane or NV12 case) is a finding for the capability data.
5. Cursor plane: Weston-style compositors use it; advise cannot.
6. Frames files for TEST_ONLY: written (section below); none has been run on a board.

## Frame files for TEST_ONLY

Each scene has a matching `bcm2712-rpi5-<name>.frames.xcheck` beside it (`fullscreen-linear`, `gears-single`, `gears-trio`, `shm-window`, `translucent-panel`, `video-nv12`), in the format of the `rk3588-*.frames.xcheck` files, for `liftoff-crosscheck real`.

- Topology: the plane and format lines are copied unchanged from `bcm2712-rpi5.xcheck` (comments dropped; origin and profile lines kept): 16 planes, output 94 1920x1080@60. Tags are those of that file (observed 2026-11-28 / read from source). `scaling=none` and `max_source=none` stay "not known"; no SAND modifier is listed.
- Buffers and frame: sizes, formats, `dst`, `z`, alpha and blend come from the scene file (all modifiers `0x0`, linear). Every modifier `0x0` is a **placeholder**: the stack's real choice is not measured. `src` is the whole buffer (inferred; the scenes have no crop). Buffer metadata is not observed from real clients. `translucent-panel`'s panel is `alpha=52428 blend=premul`, as the scene; the others are `alpha=65535 blend=opaque`.
- Each scene layer is a frame layer and the planners assign the planes (advice per scene: section 3). `video-nv12` is the case where the kernel's verdict matters most: advise composes the video (data limit, `scaling=none`) while HVS6 may take it on a plane.
- Checked on the host: all six files were parsed by `liftoff_crosscheck::xcheck::read` (the tool has no parse-only command) in a throwaway integration test, each giving one frame; the test was not kept. The existing `tools/liftoff-crosscheck/tests/input_files.rs` does not scan this directory. No frame was run on a board.

Board session (once an image can run it; no compositor is needed for this step): for each file, `liftoff-crosscheck real <file> --device /dev/dri/cardN --out <result>` with the display not held by a compositor (nothing is committed; TEST_ONLY only). A plane that advise assigns and the kernel refuses (LBM/UPM/dlist budgets, scaling, NV12) is a finding for the capability data. The harness steps are in `wp5-trial-tools.md`.
