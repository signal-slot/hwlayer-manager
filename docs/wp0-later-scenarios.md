# WP0 "Later" test scenarios: video + UI, priority hold, producer crash

Written 2026-11-29, updated 2026-12-04 with the BCM2712 rerun. This page covers
the three SoW WP0 test scenarios that [m1-imx95-test-plan.md](m1-imx95-test-plan.md)
§10 marks **Later**. It gives the method, a results table and the open points.
The BCM2712 results are filled in from dated observed pages (a first run of
2026-11-29 and a rerun of 2026-12-04 with the fixed harness and rewritten
expectations), the i.MX95 ones from the session of 2026-12-03.

SoW references (see [SoW.md](../SoW.md)): §7 (buffer, synchronization and
failure semantics, including stale producers), §10 (test plan) and §11 (risks).

These scenarios are outside the M1 conditions. The BCM2712 runs are portability
evidence that counts toward no milestone. The i.MX95 run does not change M1 and
does not touch [m1-imx95-report.md](m1-imx95-report.md).

## Method

The three scenarios are `tools/drm-harness` scenarios named `video-ui`,
`priority-hold` and `producer-crash`. The code is in
`tools/drm-harness/src/wp0_later.rs`. Each scenario prints the usual harness
records and `EXPECT` lines, so `scripts/camera-check.py` can judge a picture of
the panel. Engine-side host tests use the fake backend:
`crates/composition-fake/tests/wp0_later.rs` and
`crates/composition-fake/tests/wp0_later_topologies.rs`.

### video-ui

- Layer 0: a full-screen NV12 buffer, filled with Y=81, U=90, V=240 (a red
  field), on a YUV-capable overlay plane.
- Layer 1: an opaque white ARGB rectangle at (W/4, H/4, W/2, H/2) on a plane
  above it.
- The frame is **committed for real** and held, so the panel shows the picture.
  `combos` only does TEST_ONLY for a YUV format; this scenario does not.
- Expected picture: white rectangle in the middle, red field around it.
- If no plane takes NV12, the engine must fall back or refuse; it must not
  show a wrong picture. The host tests check this on modelled YUV planes.
- There is no video decode. The NV12 buffer is a filled test pattern.

### priority-hold

- A priority layer, a green band at (0, 0, W, H/8), is placed on its plane
  (SoW §6.7 priority layers).
- Application layers change while the band stays on the same plane. The
  picture keeps the green band at every step.
- Then a frame that cannot keep the priority layer (for example, it asks for
  more planes than exist) is **refused, not degraded**. The previous frame, with
  the band, stays on the panel.
- This is a software policy of the engine. Nothing in the SoC enforces it
  (see open points).

### producer-crash

- The producer is an external process (`--producers external`). The harness
  puts its buffer on a plane.
- The producer is killed with SIGKILL while its buffer is on the plane.
- The harness records what the engine does with the stale buffer: it keeps
  the last frame, or applies the fallback. The buffer must not be released
  while the plane may still scan it out (no unsafe release). This is the
  stale-producer case of SoW §7.
- Then the producer is started again and the run checks that the layer
  recovers on the same plane.

### Command lines

The runner `scripts/wp0-later-run.sh` is board-agnostic. It runs the three
scenarios and writes the logs and expectation files. Its README gives the
options. The two other tools are used like this:

```
python3 scripts/scenario-expect.py --scenario video-ui --width W --height H > video-ui.json
python3 scripts/camera-check.py PICTURE video-ui.json
```

The same two commands run for `priority-hold` and `producer-crash`.
`camera-check.py` exits 0 on `VERDICT: PASS`, 1 on `VERDICT: FAIL`, 2 on an
input error. On the i.MX95 the runs follow `scripts/imx95-session.sh` and the
display-owner stop and start steps of [board-scenarios.md](board-scenarios.md).
The host check on vkms runs through `scripts/vkms-vm-test.sh`.

### Difference from `revoke` and A3

- `revoke` ([board-scenarios.md](board-scenarios.md) A4) tests **lease loss**:
  the lessor takes the device away and the engine reports `DeviceLost`. The
  producer is not involved. `producer-crash` kills a producer while the
  device and the lease stay valid.
- A3 is **the harness being stopped and restarted**: the harness process is
  killed and the kernel returns the lease or master. In `producer-crash` the
  harness lives; only the producer dies. The two do not overlap.

## Results

Verdicts are the harness verdicts of the run. "Camera-check" is
`scripts/camera-check.py` on a KVM picture with two sets of expectations (see
the observed page): the repository's `scenario-expect.py` expectations, and
expectations written from the harness's own held-step colours.

### BCM2712 (Raspberry Pi 5, vc4), hardware

Two runs on the same board, both on kernel `6.18.50+rpt-rpi-2712`, master
source, no compositor. They are portability evidence and count toward no
milestone.

**Earlier run, observed 2026-11-29.** Page:
[docs/platform-capabilities.md (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5).

| Scenario | Date, kernel | Harness verdict | camera-check, repo expectations | camera-check, harness expectations |
|---|---|---|---|---|
| video-ui | 2026-11-29, `6.18.50+rpt-rpi-2712` | PASS: 121 NV12 frames on overlay plane 107 under the ARGB UI on plane 118, committed for real | FAIL (expectations do not match what the harness draws) | PASS |
| priority-hold | 2026-11-29, `6.18.50+rpt-rpi-2712` | PASS: priority layer kept on plane 118 over 120 frames and 119 application changes; the one frame that could not keep it was refused whole | FAIL (same reason) | PASS |
| producer-crash | 2026-11-29, `6.18.50+rpt-rpi-2712` | FAIL: stale buffer released 0 times after the fallback, expected once. The stale picture, fallback and recovery were all shown | FAIL (same reason) | PASS (recovered picture only) |

The "FAIL" cells for the repository expectations are a mismatch of the
expectation files with the harness scenes, not a capture problem; the
expectations have since been rewritten (rerun below). What the page's
producer-crash attribution became is in the note below the rerun.

**Rerun, observed 2026-12-04, fixed harness and rewritten expectations.**
This harness build keeps the events that follow `Presented` in the same drain
batch of `Session::wait_presented` (the note below) and holds the NV12 buffer
rules (the video is 960x536, not 960x540); the repository's
`scenario-expect.py` expectations now describe the scenes the harness draws.
Page:
[docs/platform-capabilities.md (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5)
(the file name carries the plan's date 2026-12-03; the board session ran
2026-12-04 UTC).

| Scenario | Date, kernel | Harness verdict | camera-check, repo expectations | camera-check, harness expectations |
|---|---|---|---|---|
| video-ui | 2026-12-04, `6.18.50+rpt-rpi-2712` | PASS: 121 NV12 frames on overlay plane 107 under the ARGB UI on plane 118, shown | PASS (red video 41.8, blue 21.6, white bar 34.6, dark grey bar 20.8, yellow square 29.2; tolerance 80) | not run separately; the repo expectations are the harness scene |
| priority-hold | 2026-12-04, `6.18.50+rpt-rpi-2712` | PASS: priority layer kept on plane 118 over 120 frames and 119 application changes; the one frame that could not keep it was refused whole | FAIL (background: grey expected, blue shown; the expectation takes the grey background of the last of the 120 frames while the held step re-presents the blue one — an expectation fault, the scene is right) | PASS (same picture: blue 21.6, yellow box 29.2, red tell-tale 32.2) |
| producer-crash | 2026-12-04, `6.18.50+rpt-rpi-2712` | FAIL, unchanged: stale buffer released 0 times after the fallback, expected once. The stale picture, the fallback and the recovery were shown; no unsafe release | PASS (recovered picture: blue 21.6, yellow rectangle 29.2) | not run separately |

**Note: the producer-crash FAIL and the `wait_presented` fix.** The earlier
run attributed this FAIL to `Session::wait_presented`
(`tools/drm-harness/src/session.rs`) dropping the events that follow
`Presented` in the same drain batch, which loses the stale buffer's
`Released` event. That event loss is now fixed. The rerun shows the fix was
real — the log now keeps a `Released` the old harness dropped
(`released_not_passed_on=1`, 0 in the earlier run) — but the scenario still
FAILs: the raw log holds no `Released` event for the stale buffer at all, so
the dropped events were not the whole cause. The remaining possibility, read
from the scenario source and not verified on the board, is that the harness's
wait loop for the stale buffer ends before it drains a `Released` that
follows the fallback latch, and whether the engine emits one at all is open.
No unsafe release was seen in either run. The i.MX95 producer-crash result of
2026-12-03 was taken before the fix, on the old harness, and has not been
re-measured.

### i.MX95 (Verdin), hardware

Observed 2026-12-03, kernel `6.6.157-7.8.0`, driver `imx95-dpu`, LVDS-1
1280x800, master source, no compositor (display owner stopped for the runs and
started again). Page: [docs/platform-capabilities.md (i.MX95 section)](platform-capabilities.md).
This is a WP0 scenario run beyond the M1 conditions. It counts toward no
milestone and gives no M1 verdict.

| Scenario | Date, kernel | Harness verdict | camera-check, repo expectations | camera-check, harness expectations |
|---|---|---|---|---|
| video-ui | 2026-12-03, `6.6.157-7.8.0` | PASS: 121 NV12 frames on overlay plane 51 under the ARGB UI on plane 59, committed for real and shown | FAIL (layout mismatch) | FAIL (white bar 98.9 over the tolerance; the other regions pass) |
| priority-hold | 2026-12-03, `6.6.157-7.8.0` | PASS: priority layer kept on plane 59 over 120 frames and 119 application changes; 2 of 2 frames that could not keep it refused whole | FAIL (layout mismatch) | FAIL (dim exposure: yellow box 104.4 and red tell-tale 79.5 over the tolerance; hue and place as expected) |
| producer-crash | 2026-12-03, `6.6.157-7.8.0` | FAIL: stale buffer released 0 times after the fallback, expected once. The stale picture, fallback and recovery were all shown; same result in the retry | FAIL (layout mismatch) | FAIL (dim exposure: blue 46.0 and yellow recovered buffer 109.0 over the tolerance) |

The two camera-check columns fail for different reasons. The repository
expectations describe a scene the harness does not draw, as on the BCM2712.
The harness expectations fail on colour distance: the camera's automatic
exposure darkened the bright areas, no tolerance was raised afterwards, and
`calibrate_camera` was not run. The camera also does not see the lower part of
the panel. The pictures show each scene's expected hues at the expected places,
but colour accuracy cannot be judged from them. The producer-crash FAIL is the
same as on the BCM2712 at the time. This run used the harness before the
`wait_presented` fix and has not been re-measured since (see the note under the
BCM2712 rerun). No unsafe release was seen. The board was left with
`weston.service` active. On the i.MX95 model the NV12 limit is the 4
YUV-capable units, not the plane format lists (every plane lists NV12; the
board's planes on the output are the primary 31 and overlays 51, 59, 67, 75, 83).

### Host models, "model, not measured"

These fake-backend tests check the engine's planning and fallback on modelled
planes. They are models, not measurements, and say nothing about a board.

| Test file | What it models |
|---|---|
| `crates/composition-fake/tests/wp0_later.rs` | the three scenarios on a modelled YUV plane: NV12 placement and fallback, priority layer kept or frame refused, a producer whose buffer goes stale mid-rotation with no unsafe release |
| `crates/composition-fake/tests/wp0_later_yuv_formats.rs` | YUV formats other than NV12 and their fallback |
| `crates/composition-fake/tests/wp0_later_priority_stress.rs` | seeded application churn around a priority layer |
| `crates/composition-fake/tests/wp0_later_restart.rs` | producer restart and repeated crash/recovery cycles |
| `crates/composition-fake/tests/wp0_later_topologies.rs` | the scenarios planned on the recorded BCM2712 topology (BCM2712 model) |
| `crates/composition-fake/tests/wp0_later_bcm2712.rs` | BCM2712 model |
| `crates/composition-fake/tests/wp0_later_imx95.rs` | i.MX95 model, function `imx95()`, with the probe as the single source for plane values |

| Model | video-ui | priority-hold | producer-crash |
|---|---|---|---|
| Fake backend, host tests | model, not measured | model, not measured | model, not measured |
| vkms, host only | not measured on this page | not measured on this page | not measured on this page |

### What the priority-hold result means

The core has **no priority flag**. A priority layer is a layer the application
keeps in every frame. The refusal is `NoPlane` (`planner.rs`, SoW §6.7). The
planner assigns bottom-up, so "held on its plane" holds only while the layer
count is stable: when the application's layer count changes, the priority band
can move between planes. On both BCM2712 runs the layer count was stable and the
band stayed on plane 118.

### Colour caveat

The harness fills NV12 with BT.601 values, while the planes use their BT.709
limited-range default (see the nv12-buffer-rules item of this plan). Hues are
slightly off. On the BCM2712 the measured red was 4.5 away from the intended
colour, which the page records as no visible tint.

## What stays open

- **No video decode path.** `video-ui` shows a filled NV12 buffer. Nothing
  decodes video, and no decoder hands buffers to the engine.
- **No SoC-enforced protection on Linux.** `priority-hold` tests the engine's
  policy. Linux with a DRM master gives no hardware isolation of a plane or of
  its buffers. Enforced ownership on the SoC is not tested.
- **No safety claim.** A held priority layer or a recovered producer is not
  a safety result. SoW §7 says such a result is evidence of a particular
  configuration, not a general safety guarantee, and SoW §11 lists the risk.
- **Scope of the evidence.** The BCM2712 run counts toward no milestone. The
  i.MX95 run (2026-12-03) is a WP0 scenario beyond the M1 conditions and does
  not change M1.
- **Producer fallback policy.** Which fallback the engine should apply to a
  dead producer is a design choice. The run records what the engine does, not
  what it should do.
