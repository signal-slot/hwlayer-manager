# vc4 HVS board questions Q2, Q3, Q7 and Q11: summary (2026-11-29)

Dated 2026-11-29 (host UTC). This file collects the answers to four open board questions of
[`../design/hvs-backend.md`](../design/hvs-backend.md) §11 from the observation docs that exist. It
measured nothing itself and no board was used for it. It is portability evidence for SoW §5.4 step 3
(document the SoC's topology before a backend is built) and for X-07, and counts toward no milestone
(not M1, M2 or M3).

Tags: **observed 2026-11-28** is a board measurement named in the linked observation doc (dates are host
UTC). **read from source** is a kernel or repository source reading in the linked doc. **inferred** is a
conclusion drawn in the linked doc or here.

| Question | Status | Evidence |
|---|---|---|
| Q2 bandwidth and underrun | answered for one output at 1920x1080@60 (CM4 and Pi 5); two outputs, 4K, 120 Hz, YUV and modifiers not measured | [CM4 load 11-30](bcm2711-cm4-load-2026-11-30.md), [CM4 load 11-28](bcm2711-cm4-load-2026-11-28.md), [Pi 5 load](bcm2712-load-2026-11-28.md) |
| Q3 modifier set per generation | partly answered (CM4 answered; Pi 5 half not done) | [CM4 IN_FORMATS](bcm2711-cm4-in-formats-2026-11-28.md) |
| Q7 two active outputs | partly answered (CM4 answered; Pi 5 not answerable with the current setup) | [CM4 two outputs](bcm2711-cm4-two-outputs-2026-11-28.md), [Pi 5](bcm2712-two-outputs-2026-11-28.md) |
| Q11 CM4 display check | answered for HDMI-A-1; DSI-1 not looked at | [CM4 glass](bcm2711-cm4-glass-2026-11-28.md) |

## Q2. Bandwidth and underrun

Status: **answered for one output** (CM4 and Pi 5). Not yet measured: two outputs loaded at once, 4K modes, YUV
and modifiers, concurrent CPU or GPU memory load, the cause of the late flips (HVS or commit path), why 15 to
17 layers on DSI-1 are clean again, and whether late steps look wrong on glass.

CM4 (BCM2711, HVS5), from [`bcm2711-cm4-load-2026-11-30.md`](bcm2711-cm4-load-2026-11-30.md) and
[`bcm2711-cm4-load-2026-11-28.md`](bcm2711-cm4-load-2026-11-28.md) (the 2026-11-30 onset supersedes the
2026-11-28 one by one layer):

- `hvs_underrun` is not a usable signal on HVS5: it stayed 0 through every step, including steps where every
  flip was late. observed 2026-11-30
- `TEST_ONLY` is not sufficient on HVS5. With full-screen layers each downscaled 2x, XRGB8888, one output:
  clean up to 4 layers at 1920x1080@60 (HDMI-A-1), 5 layers 2 or 3 late flips of 120, 6 to 10 layers every
  flip late, from 11 layers `TEST_ONLY` refuses with `ENOSPC`; clean up to 6 layers at 720x1280@60
  (DSI-1), 7 to 14 layers late, 15 to 17 clean again. No flip missing, no real commit refused after
  `TEST_ONLY` passed. observed 2026-11-30
- Safe measured bound for XRGB8888 on one output: at most 4 such layers at 1920x1080@60 and 6 at 720x1280@60.
  inferred from the eight runs of 2026-11-28 and 2026-11-30
- Dlist: at most 290 words on one channel accepted, `fw-clk-core` 500 MHz in every sample. observed 2026-11-30

Pi 5 (BCM2712), from [`bcm2712-load-2026-11-28.md`](bcm2712-load-2026-11-28.md): **no threshold reached at
1920x1080@60, one output, XRGB8888; `TEST_ONLY` sufficient for every state tried; the first limit a backend
meets is LBM/UPM `-ENOSPC`, never the load tracker.** `hvs_underrun` stayed 0, no flip late or missing in any
accepted step; all 46 rejections were `-ENOSPC`. observed 2026-11-28. Not measured: two outputs (HDMI-A-2 has
no sink), 4K or 120 Hz, YUV and modifiers, concurrent CPU or GPU memory load.

What it means: the two generations differ. The CM4 has no UPM and accepts more layers than the load
allows, so `TEST_ONLY` cannot be the only check there; the Pi 5 refuses on pool space first. inferred

The earlier note, kept for context:

- Both boards read `hvs_underrun` 0 under light loads (up to three planes on one output on the CM4,
  [glass](bcm2711-cm4-glass-2026-11-28.md) §5; two outputs with two planes each,
  [two outputs](bcm2711-cm4-two-outputs-2026-11-28.md)). observed 2026-11-28
- The source reading of the load and core-clock logic is [`../vc4-hvs-load-source.md`](../vc4-hvs-load-source.md);
  it predicted no CM4 limit and is a prediction, not a measurement. read from source

## Q3. Modifier set per generation

Status: **partly answered.** The CM4 (BCM2711, HVS5) half is answered. The Pi 5 half (`TEST_ONLY` of a
T-tiled and a SAND64 buffer, a real SAND NV12 commit on both) is not part of any merged observation.

CM4 half, from [`bcm2711-cm4-in-formats-2026-11-28.md`](bcm2711-cm4-in-formats-2026-11-28.md):

- The raw `IN_FORMATS` blob was dumped on all 60 planes (primary, reachable overlay, TXP-only overlay,
  cursor). Every blob is identical: 35 formats, 5 modifier entries, **49 format/modifier pairs**.
  observed 2026-11-28
- The modifiers, in blob order: `BROADCOM_VC4_T_TILED` (8 RGB pairs), `BROADCOM_SAND128` (NV12 NV21 P030),
  `BROADCOM_SAND64` (NV12 NV21), `BROADCOM_SAND256` (NV12 NV21), `LINEAR` (34 pairs). No AFBC, UIF or
  SAND32 on any plane. observed 2026-11-28
- **49 is above the engine's cut of 32** (`MAX_FORMATS`): the judge `scripts/in-formats-expect.py` printed
  `over-max yes (max 32)` on a plane of each class. observed 2026-11-28
- **Linear is not listed first**; it is the fifth entry, after the Broadcom ones (`linear-first no`).
  observed 2026-11-28
- **No AFBC modifier lies beyond the cut** (`afbc-beyond-max 0`); the SoC has no ARM vendor modifier.
  observed 2026-11-28
- Engine view: the capped list shows 32 linear formats and no Broadcom pair, so the cut retains linear and
  drops the 15 non-linear pairs plus two linear ones. inferred (from the verdict and the engine's
  `formats (32)` line)
- Numbering against `drm_fourcc.h` of the running kernel's headers: LINEAR 0, T_TILED 1, SAND64 3, SAND128
  4, SAND256 5 all match; code 3 is SAND64, not SAND128 (this corrects the earlier reading in
  [`bcm2712-topology.md`](bcm2712-topology.md)). read from source, observed 2026-11-28
- The blob matches the gen-5 source rows of [`../vc4-formats-source.md`](../vc4-formats-source.md) on the
  modifiers and on the 49 pairs. The blob lacks four formats (RX24 RA24 BX24 BA24) that the 6.18 table
  would add; the cause is not examined. read from source (rows), inferred (open)
- Not answered: whether `TEST_ONLY` accepts T-tiled or SAND buffers beyond what
  [`bcm2711-cm4.md`](bcm2711-cm4.md) recorded, and any real SAND commit. open

Pi 5 half: not done. The blob-versus-source disagreement of design §5 (blob lists T-tiled and SAND64 where
the gen-6 source rejects them) concerns the BCM2712 and is untouched. open

## Q7. Two active outputs

Status: **partly answered.** CM4: answered. Pi 5: **not answerable with the current setup**; only one sink
(HDMI-A-1) is connected.

CM4 half, from [`bcm2711-cm4-two-outputs-2026-11-28.md`](bcm2711-cm4-two-outputs-2026-11-28.md):

- **Both outputs were driven by the engine at once** through drm-lease-manager, one lease per connector with
  explicit plane lists: HDMI-A-1 at 1920x1080@60 on planes 91 + 204 (5399 of 5399 commits latched), DSI-1 at
  720x1280@60 on planes 79 + 127. The KVM capture of HDMI passes camera-check; the DSI panel was not
  verified on glass. observed 2026-11-28
- **Overlays each CRTC gets:** the kernel offers every reachable overlay to both CRTCs (mask `0b11` for
  overlays 127 to 248; 259 to 292 also reached HDMI through the lease); only primaries and cursors are tied
  to one CRTC (79 and 677 to DSI-1, 91 and 688 to HDMI-A-1). Which overlays a CRTC gets is decided by
  userspace: the lease's plane list or the planner's first pick. observed 2026-11-28
- **Overlay sharing:** one overlay serves one CRTC at a time and can move between CRTCs. Overlay 237 in both
  leases: while one lessee held it, the other lease failed with `Device or resource busy`; after the holder
  exited the other got it and the overlay moved to the other CRTC. The 16 overlays (plus the 4 that
  `MAX_PLANES` hides) are one pool for both outputs. observed 2026-11-28 (behaviour), inferred (pool
  reading)
- **Dlist budget:** at most 107 of 4064 words allocated with both outputs active, of which 22 are the two
  permanent filter kernels. A frame dlist costs 17 words per CRTC for two unscaled RGB planes (8 + 8 plus
  the end word); the rest are stale blocks awaiting free. Both CRTCs allocate from one pool. observed
  2026-11-28 (counts); the 4064 pool and the per-plane word counts agree with
  [`../vc4-hvs-dlist-source.md`](../vc4-hvs-dlist-source.md), read from source
- `hvs_underrun` was 0 in all ten snapshots. observed 2026-11-28
- Route limit: with one engine process as DRM master the planner takes overlay 127 for either output and
  the other CRTC stays on fbcon, so that route never has the engine on both outputs. observed 2026-11-28
  (picks), inferred (conclusion)
- Not done: a picture of the HDMI `twoplane` run (fbcon's 640x480@75 is not captured by the KVM) and any
  DSI picture. open

Pi 5 half, from [`bcm2712-two-outputs-2026-11-28.md`](bcm2712-two-outputs-2026-11-28.md):

- **Not answerable with the current setup:** HDMI-A-1 has a sink (the NanoKVM), HDMI-A-2 is disconnected with
  no EDID. Nothing was started and nothing changed. observed 2026-11-28
- Overlay sharing, channel pinning (HDMI1 against `moplet`), planes per output and the dlist budget with two
  outputs were not measured. open
- One-output baseline: only CRTC 94 (HDMI-A-1, 1920x1080@60) active; `hvs_dlists` shows channel 0 only
  (channels 1 and 2 disabled); `hvs_dlist_allocs` three nodes (two filter kernels and one frame node of 10
  words), no stale nodes; `hvs_underrun` 0. observed 2026-11-28
- Needs a second sink on HDMI-A-2. Forcing the connector on would change DRM configuration on a farm node
  and was not tried. inferred (a forced output could give dlist and channel data, no picture)

## Q11. CM4 display check

Status: **answered for HDMI-A-1** (z-order and alpha seen on real glass through the NanoKVM). The DSI-1 panel
was not looked at and was off during the runs.

From [`bcm2711-cm4-glass-2026-11-28.md`](bcm2711-cm4-glass-2026-11-28.md), all on HDMI-A-1 at 1920x1080@60:

- **Z-order overlay over primary:** the opaque overlay hides the green block it overlaps. camera-check PASS.
  observed 2026-11-28
- **Z-order overlay against overlay:** planes 127 and 138 overlapping; with 127 at zpos 2 and 138 at zpos 3
  the overlap shows 138, with the zpos swapped it shows 127 (camera-check PASS 11 of 11 each). The HVS
  dlist lists the planes in increasing zpos and the last entry is on top; the kernel re-ordered the dlist
  when only the zpos values changed. The capture of one run fails against the other run's expectation on the
  overlap only (distance 332.9), so the check tells the orders apart. observed 2026-11-28
- **Alpha:** premultiplied with plane alpha 0xffff and coverage with plane alpha 0x8000 show the predicted
  colours (PASS). `none` shows opaque magenta (222, 0, 232): pixel alpha ignored. It fails the default
  tolerance 40 by 0.2 and passes at 50; the capture does not expand HDMI limited range, which explains the
  miss. observed 2026-11-28 (colours), inferred (limited-range cause)
- **Frame pacing:** twoplane latched 3600 of 3600 frames in each run, 0 late, 0 dropped; `hvs_underrun` 0
  before, during and after every run. observed 2026-11-28
- `--swap-z` was skipped again because the primary's zpos is fixed at 0. observed 2026-11-28
- **Against [`bcm2711-cm4.md`](bcm2711-cm4.md)** (DSI-1, `TEST_ONLY` and harness accounting only, glass not
  verified): nothing contradicts it. What that file inferred from the dlist and the source (overlay over
  primary) is now seen, overlay-against-overlay order was not tried there, and the alpha cases that only
  passed `TEST_ONLY` there show the expected colours. observed 2026-11-28
- Not covered: the DSI-1 panel; `--blend none` with a plane alpha below 0xffff; other formats, scaling and
  rotation (Q1, Q9). open
