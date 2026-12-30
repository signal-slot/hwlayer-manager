# Luna SL1680 (Synaptics SL1680) recorded KMS data

Board: Toradex Luna SL1680, Common Torizon OS, display driver `synaptics`
1.0.0, kernel `6.12.11`, HDMI-A-1 connected at 1920x1080@60 on CRTC 45; DSI-1
disconnected (CRTC 46, no mode). Observed 2026-12-29. No DRM holder was found
(root processes were not readable) and no display unit was active.

| File | Source | Content |
| --- | --- | --- |
| `topology-2026-12-29.md` | [sl1680-luna-metrics-2026-12-29.md](../../../../../docs/observed/sl1680-luna-metrics-2026-12-29.md) and, in the directory of the same name, `props-before.txt` and `drm-info.txt` | The CRTCs and connectors, planes 32, 37 and 40 (type, possible CRTCs, linear formats, `alpha` and `zpos` ranges, current `zpos`), and the two `m2scene --profile generic` refusals of the RGB scene: `0x413`, and `0x403` with an opaque plane alpha on `top`. Added by commit `29343e9d`. |

The file is a summary written by hand from those sources, not a copy of a raw
dump. The source page gives the build commit of that session
(`f6f13bdd01a47f9b8a805e8bf26f56a9fba01aa5`) and the commands; `props` only
reads.

## Used by

`crates/composition-drm/tests/generic_sl1680.rs`. The test does not open the
file: its plane list and the two refusal codes are copied into the test source,
which names the file and the date. A change here does not change the test.

The test's results for YUV layers are host results on this data. Its file
header says which of the capabilities it uses are assumed from the backend's
source and were not observed.

## What the data does not show

* No accepted commit and no picture: in the recorded session the planner
  refused frame 0 before any commit, with `committed=0`. No scene with a YUV
  layer is in this data.
* The per-plane split of the reason bits: the log prints only their union.
* `pixel blend mode` and `rotation` are on no plane, so the data does not say
  how the hardware blends or whether it can rotate.
* Scaling, source size limits, `TEST_ONLY` results and bandwidth: not in this
  data.
* The DSI output: DSI-1 was disconnected and CRTC 46 had no mode.
* Current `alpha` values and the `mute` property of planes 32 and 40 are left
  out of the file; they are in `props-before.txt`.

A later session, not copied here, ran `m2scene --top-format NV12` on this
board:
[sl1680-luna-metrics-2026-12-30.md](../../../../../docs/observed/sl1680-luna-metrics-2026-12-30.md)
(observed 2026-12-30). Read that page for what the driver accepted and what was
on the screen.
