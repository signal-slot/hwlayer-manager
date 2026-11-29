# WP0 "Later" test scenarios: video + UI, priority hold, producer crash

Written 2026-11-29. This page covers the three SoW WP0 test scenarios that
[m1-imx95-test-plan.md](m1-imx95-test-plan.md) §10 marks **Later**. It gives the
method, a results table and the open points. **No scenario has a result yet.**
Every result cell says "not measured". A later item fills the table in from
dated observed pages.

SoW references (see [SoW.md](../SoW.md)): §7 (buffer, synchronization and
failure semantics, including stale producers), §10 (test plan) and §11 (risks).

These scenarios are outside the M1 conditions. The BCM2712 run is portability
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

"Not measured" means no run exists yet. The table does not claim a result.

| Target | video-ui | priority-hold | producer-crash |
|---|---|---|---|
| BCM2712 (Raspberry Pi 5, vc4), hardware | not measured | not measured | not measured |
| i.MX95 (Verdin), hardware | not measured | not measured | not measured |
| vkms, host only, not hardware | not measured | not measured | not measured |
| Fake backend, host tests only | not measured | not measured | not measured |

The BCM2712 and i.MX95 rows will carry the date and the kernel version of the
run. The vkms and fake-backend rows show host behaviour only and say nothing
about a board.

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
  i.MX95 run is a WP0 scenario beyond the M1 conditions and does not change M1.
- **Producer fallback policy.** Which fallback the engine should apply to a
  dead producer is a design choice. The run records what the engine does, not
  what it should do.
