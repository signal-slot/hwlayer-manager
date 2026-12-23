# WP5 trial: RK3588 (NanoPC-T6) scenes and TEST_ONLY frame files

Written 2026-12-19 for `docs/wp5-compositor-trial-plan.md` §4/§5.A.4. Host only: no board was touched, nothing was run on a compositor, no timing, no hardware milestone claimed.

Tags: **observed (date)**, **read from source**, **inferred**, **not measured**.

## 1. What the buffers are

**The buffer metadata in every scene is from the trial plan's scene definitions, not observed from real client buffers** (inferred). The NanoPC-T6 has no Weston and no Wayland client except the three Mesa gears demos (observed 2026-12-19, `3ec4792b:docs/wp5-trial-nanopc-t6-look-2026-12-19.md`). The plan (§5.A.4) says metadata must match real client buffers or the scene is dropped. So each scene is a **candidate**: on the board it must be checked against the Weston debug output or the state dump (`fb` size, format, modifier), and dropped or corrected if it differs. Mesa's real modifier for the gears demos is not measured (`weston-12.0.5-state-propose-source.md` §8, §9). Facts read from that note (read from source, Weston 12.0.5 `3d2cd99`): wl_shm goes to the renderer (no cursor plane), a translucent surface goes to the renderer (plane alpha min=max), Cluster planes list AFBC only, Esmart planes linear only.

All scenes use `output 81` (observed 2026-12-13 in `rk3588-nanopc-t6.xcheck`, unchanged). `compositor=` fields are empty (the table shows "not recorded"); fill them from two agreeing state dumps. Window positions (`dst=`) are placeholders, `z` is the stack order; the shell's own surfaces (background, panel, cursor) are not in the scenes.

## 2. Scenes

| File (`rk3588-<name>.scene`) | Views | Why it exists | Weston expectation (inferred, §9 of the source note) |
|---|---|---|---|
| `gears-single` | 300x300 XR24 linear | The installed client (`es2gears_wayland` etc.), windowed, opaque. Scanout case. | Esmart plane if Mesa gives linear; Cluster plane if an AFBC modifier |
| `gears-trio` | three 300x300 XR24 linear | Three installed demos at once: overlay count and zpos order | Esmart planes from 57 upward, or Cluster by modifier |
| `fullscreen-linear` | 1920x1080 XR24 linear | Primary-plane case: plane 33 lists AFBC only | Renderer (primary fails the modifier mask) |
| `fullscreen-afbc` | 1920x1080 XR24 `0x800000000000001` | Same view with a modifier plane 33 lists | Primary plane 33 |
| `translucent-panel` | desktop XR24 plus 400x300 AR24 premul, alpha 52428 | Renderer fallback for a translucent view | Panel on the renderer |
| `video-nv12` | desktop XR24 plus 640x360 NV12 scaled to 960x540 | Overlay with YUV and scaling (Esmart lists NV12) | Video on an Esmart plane |
| `shm-window` | 250x250 XR24 linear, wl_shm style | Renderer case Weston takes for shm; advise sees only format and modifier | Renderer |

Only the first two use a client that is installed. The others need a client that is not (a compositor-side or hand-written dmabuf client), so they may be dropped on the board; nothing is installed to fill the gap.

## 3. Advice on the recorded data (host, planner only)

Command: `for s in crates/composition-fake/tests/data/trial-scenes/rk3588-*.scene; do cargo run -q -p composition-fake --example trial_advise -- crates/composition-fake/tests/data/trial-scenes/rk3588-nanopc-t6.xcheck "$s" || exit 1; done` (exit 0, 2026-12-19). Pinned by `tests/trial_advise_rk3588.rs`.

| Scene | advise |
|---|---|
| gears-single, fullscreen-linear, shm-window | plane 57 (zpos 0) |
| gears-trio | planes 57, 63, 69 (zpos 0, 1, 2) |
| fullscreen-afbc | plane 33 (zpos 0) |
| translucent-panel | desktop plane 57, panel plane 63 |
| video-nv12 | desktop plane 57, video plane 63 |

Advise puts every view on a plane in every scene, so it differs from the expected Weston placement in `fullscreen-linear`, `translucent-panel` and `shm-window` (expected, not graded). Cluster planes list AFBC only in the data, so advise never places a linear buffer there (data limit of the probe, `rk3588-nanopc-t6.xcheck` header). The 5-plane refusal of 2026-11-28 cannot be expressed in the data; no scene has more than 3 planes' worth of views.

## 4. Frame files for the TEST_ONLY run

`rk3588-<name>.frames.xcheck`: one per scene, `xcheck 1`: the topology copied unchanged from `rk3588-nanopc-t6.xcheck`, one `buffer` per view (size, format, modifier from the scene), one `frame <name> output=81` with one `layer` per view (`src` = whole buffer, `dst`, `z`, alpha 65535 and `blend=opaque` unless the scene says otherwise, `transform=normal`). The topology was identical to `tools/liftoff-crosscheck/topologies/rk3588-nanopc-t6.xcheck` apart from comments.

Host check (driver built with `bash tools/liftoff-crosscheck/build-liftoff.sh`, run from `tools/liftoff-crosscheck/`):

```
cargo run -q -- run ../../crates/composition-fake/tests/data/trial-scenes/rk3588-gears-trio.frames.xcheck --driver <driver>
```

All seven parse and replay as `both-accept` (observed 2026-12-19, host model, no hardware); e.g. gears-trio: `core=accept(planes=57,63,69) liftoff=accept(placed=3/3 planes=63,69,75)`. Core's planes equal the advice in every scene.

Gaps (reported, no tool code changed):

- **A frame cannot name planes.** The frame format has layers only; the planner assigns planes. So a frame expresses the advice's *scene*, and `liftoff-crosscheck real` runs advise on it itself before the TEST_ONLY checks (README). Whether the kernel accepted exactly the planes `trial_advise` printed has to be read from the `real` result, and must be compared with the table by hand. libliftoff may pick other planes (planes 63,69,75 above), which is its own result, not the advice.
- Layers are all kept in the frame, including those Weston would render; advise promotes them all here, so none is composed.
- The 5-plane refusal and Cluster linear acceptance are not expressible in the capability data (see the xcheck header).
- No `real` run was made (no board access in this item).

## 5. Not measured

Real client buffer metadata, Mesa's modifier, Weston's assignment, the kernel's verdict, any timing.
