# BCM2711 (Raspberry Pi 4, HVS5): overlay sweep, modifier sweep and scale ladder

Growing overlay counts on output 0 (`kms_sweep combos`), the TEST_ONLY answer for every
`IN_FORMATS` pair (`kms_sweep modifiers`, the TEST_ONLY half of
[`design/hvs-backend.md`](../design/hvs-backend.md) §11 Q3), and the scale ladder up and down
(`scale_probe`, §11 Q1). Topology and setup: [`bcm2711-rpi4-topology.md`](bcm2711-rpi4-topology.md).

Tags: **observed 2026-11-28** = measured on the board on 2026-11-28 (host UTC); **read from
source** = from the named file; **inferred** = concluded here. These runs are portability
evidence for SoW §5.4 and §10. They never count toward M1, M2 or M3. Every request on this
page was `TEST_ONLY`; nothing was committed. TEST_ONLY says what the kernel accepts, not what
the HVS can scan out without underrun. **Picture not measured: no camera or KVM.**

## Setup, observed 2026-11-28

| Item | Value |
|---|---|
| Board, kernel | Raspberry Pi 4 (BCM2711, HVS5), `6.12.62+rpt-rpi-v8`, KMS on `/dev/dri/card1` |
| Commit | `d2738c9`, built with `scripts/cross-aarch64.sh` (see the topology page) |
| How run | from a directory under the board's `/tmp`, as an unprivileged `video`-group user; each tool took DRM master itself. The directory was removed afterwards |
| Output | connector 33 (HDMI-A-1), CRTC 100, 1080x1080@60 |
| Candidates | `CANDIDATES 89,125,136,147,158,169,180,191,202,213,224,235,246,257,268,279,290 primary 89`: primary 89 and the 16 shared overlays. Cursor 686 is skipped by both tools (read from source, the `kms_sweep.rs` and `scale_probe.rs` headers) |
| Host UTC times | `kms_sweep combos`, `scale_probe` and `kms_sweep modifiers` 10:11:37Z to 10:11:39Z; scaled combos 10:11:48Z to 10:11:49Z |
| Display before and after | no display manager or compositor active; `props` dumps before and after byte-identical (see the topology page) |
| Raw logs (scrubbed) | [`kms_sweep-combos.log`](bcm2711-rpi4-2026-11-28/kms_sweep-combos.log), [`kms_sweep-combos-down05.log`](bcm2711-rpi4-2026-11-28/kms_sweep-combos-down05.log), [`kms_sweep-combos-up2.log`](bcm2711-rpi4-2026-11-28/kms_sweep-combos-up2.log), [`kms_sweep-mod-89.log`](bcm2711-rpi4-2026-11-28/kms_sweep-mod-89.log), [`kms_sweep-mod-125.log`](bcm2711-rpi4-2026-11-28/kms_sweep-mod-125.log), [`scale_probe-32.log`](bcm2711-rpi4-2026-11-28/scale_probe-32.log), [`scale_probe-4096.log`](bcm2711-rpi4-2026-11-28/scale_probe-4096.log), judge output in [`judges.log`](bcm2711-rpi4-2026-11-28/judges.log) |

## Overlay count on output 0: `kms_sweep combos`, observed 2026-11-28

Commands:

1. `kms_sweep combos /dev/dri/card1`: k = 1 to 17 (all candidates), the first set and up to
   32 more sets per k. Every plane is full-screen 1080x1080 at 1:1; XR24 on the primary, AR24
   on the overlays (read from source, `kms_sweep.rs` header).
2. `kms_sweep combos /dev/dri/card1 --sets 0 --scale-h 0.5 --scale-v 0.5`: only `set=0` per k,
   every plane downscaled 2x on both axes (source 1080x1080, destination 540x540).
3. `kms_sweep combos /dev/dri/card1 --sets 0 --scale-h 2 --scale-v 2`: only `set=0` per k,
   every plane upscaled 2x on both axes (source 540x540, destination 1080x1080).

Last lines of run 1:

```
COMBO k=17 set=0 planes=89,125,136,147,158,169,180,191,202,213,224,235,246,257,268,279,290 scale=1.0000x1.0000 src=1080.0000x1080.0000 dst=1080x1080 result=ok
COMBO_MAX accepted_k=17
VERDICT kms_sweep: DONE combos
```

Judge, `python3 -I scripts/kms-sweep-expect.py kms_sweep-combos.log --expect-min 17` (exit 0;
the full output is in `judges.log`):

```
SWEEP windows=1 pass=1 fail=0
SWEEP windows=2 pass=16 fail=0
SWEEP windows=3 pass=33 fail=0
...                                   (windows 4 to 15: pass=33 fail=0 each)
SWEEP windows=16 pass=16 fail=0
SWEEP windows=17 pass=1 fail=0
SWEEP max_simultaneous=17
EXPECT ok
```

Runs 2 and 3, same judge with `--expect-min 17` (exit 0 each): `pass=1 fail=0` for every k
from 1 to 17, then `SWEEP max_simultaneous=17` and `EXPECT ok`.

- **All 463 requests of run 1 were accepted** (k = 1 to 17). The sweep ran out of candidates
  before any rejection: **no first rejection exists on this output** (observed 2026-11-28). 17
  full-screen planes (primary + 16 overlays) at 1080x1080 pass TEST_ONLY.
- With every plane scaled 0.5x or 2x on both axes, all 17 planes still pass (observed
  2026-11-28). So no LBM limit showed up in TEST_ONLY at 1080 pixels wide. The profile's
  inferred LBM capacity of 8 layers at 1920 wide (read from source,
  `crates/composition-drm/src/profile/vc4.rs` module doc) is therefore not contradicted.
  Each layer here is narrower (1080), and LBM need grows with width, so this run does not
  test the 1920 case (inferred).
- `--expect-min 17` is the candidate count, so `EXPECT ok` means "every candidate together
  passed". It is not a hardware limit (inferred).
- The cursor plane was not included, so 18 planes at once (with cursor 686) is not measured.

## Modifier sweep: `kms_sweep modifiers`, observed 2026-11-28

Command, once for primary 89 and once for overlay 125:
`kms_sweep modifiers /dev/dri/card1 --plane ID --modifier vc4-t-tiled --modifier sand64 --modifier sand128 --modifier sand256`.
Each listed pair, and each of the four vendor modifiers on every format where the blob does
not list it, gets a zero-filled dumb buffer and one TEST_ONLY request (read from source,
`kms_sweep.rs` header).

Per plane, 174 results. The two planes gave **identical results** apart from the plane id
(observed 2026-11-28; the lines without the plane field compare equal with `cmp`):

| Pair class | Count per plane | ADDFB2 | TEST_ONLY |
|---|---|---|---|
| Listed, linear | 32 | ok | ok |
| Listed, T-tiled (XR24 AR24 AB24 XB24 RG16 BG16 AR15 XR15) | 8 | ok | ok |
| Listed, SAND64 / SAND128 / SAND256 on NV12 and NV21 | 6 | ok | ok |
| Listed, not buildable by the sweep: RGB8/linear, BGR8/linear, P030/SAND128 | 3 | `unsupported-format` | not reached |
| Unlisted vendor pair, buildable | 114 (T-tiled 24, SAND64 30, SAND128 30, SAND256 30) | `EINVAL` | not reached |
| Unlisted vendor pair, not buildable (RGB8, BGR8, P030) | 11 | `unsupported-format` | not reached |

- **Every listed pair the sweep could build passed ADDFB2 and TEST_ONLY**: T-tiled on the
  eight RGB formats and SAND64, SAND128 and SAND256 on NV12 and NV21, on the primary and on
  an overlay (observed 2026-11-28). So on HVS5 the blob and the atomic check agree. HVS6 has
  the opposite case: its blob lists T-tiled and SAND64, but the source refuses them on gen 6
  (read from source, `crates/composition-drm/src/profile/vc4.rs` module doc).
- **Every unlisted vendor pair was refused by ADDFB2 with `EINVAL`** and never reached
  TEST_ONLY (observed 2026-11-28). On this kernel the format/modifier list is enforced at
  framebuffer creation.
- Not measured: RGB8, BGR8 and P030 (the sweep cannot lay them out). The buffers are
  zero-filled, so a pass is not proof that the HVS scans out real tiled or SAND content
  correctly (read from source, `kms_sweep.rs` header).

## Scale ladder: `scale_probe`, observed 2026-11-28

Commands:

1. `scale_probe /dev/dri/card1 --max-factor 32` (destination 540x540, half the output, the
   default).
2. `scale_probe /dev/dri/card1 --dst 1080x1080 --max-factor 4096`: the upscale ladder runs on
   until the source is one pixel.

Both runs test all 17 candidates with XR24. An overlay is tested with an opaque primary under
it, and the primary is tested alone. Upscale factors are 1, 1.25, 1.5, 2, 3, 4, 6, 8, 12, 16,
32 (run 2 then goes on 64, 128, ..., 1024, 1080). Downscale factors are 0.5, 0.75 and 0.9.
Each set is tried on h, v and both (read from source, `scale_probe.rs` header).

Every one of the 1734 `SCALE` lines (714 in run 1, 1020 in run 2) says `test_only=accepted`
(observed 2026-11-28). The `RESULT` lines are the same for all 17 planes apart from the id and
kind:

```
RESULT plane=89 kind=Primary format=XR24 max_upscale_h=32.0000+ max_upscale_v=32.0000+ max_upscale_both=32.0000+ downscale=accepted min_downscale=0.5000
RESULT plane=125 kind=Overlay format=XR24 max_upscale_h=32.0000+ max_upscale_v=32.0000+ max_upscale_both=32.0000+ downscale=accepted min_downscale=0.5000
VERDICT scale_probe: OK 17 plane(s) probed at dst 540x540, resolution 256/65536
RESULT plane=89 kind=Primary format=XR24 max_upscale_h=1080.0000+ max_upscale_v=1080.0000+ max_upscale_both=1080.0000+ downscale=accepted min_downscale=0.5000
RESULT plane=125 kind=Overlay format=XR24 max_upscale_h=1080.0000+ max_upscale_v=1080.0000+ max_upscale_both=1080.0000+ downscale=accepted min_downscale=0.5000
NOTE plane=125 axis=both no rejection up to 1080.0000 (limited by the mode size: the source is one pixel)
VERDICT scale_probe: OK 17 plane(s) probed at dst 1080x1080, resolution 256/65536
```

Judge, `python3 -I scripts/scale-probe-expect.py <log> --profile-up 32 --profile-down 2`, once
per run (exit 0 each; the claim is the current `Vc4Hvs5` `ScaleLimits`, 32x up and 2x down,
read from source, `crates/composition-drm/src/profile/vc4.rs` module doc):

```
SUMMARY planes=17 judged=51 expect=51 ok=51 fail=0 unproven=0 non_monotonic=0 notes=0
VERDICT: PASS
SUMMARY planes=17 judged=51 expect=51 ok=51 fail=0 unproven=0 non_monotonic=0 notes=0
VERDICT: PASS
```

| Plane type | Planes | Largest accepted upscale | Smallest rejected upscale | Downscale tried | Smallest rejected downscale |
|---|---|---|---|---|---|
| Primary | 89 | 1080x on h, v and both (one-pixel source, the ladder's end) | none | 0.5, 0.75, 0.9, all accepted | none found |
| Overlay | 125 to 290 (16) | the same on every plane | none | the same | none found |
| Cursor | 686 | not measured (`scale_probe` skips cursors) | not measured | not measured | not measured |

- **No upscale limit up to a one-pixel source**, on every non-cursor plane (observed
  2026-11-28).
- **The downscale limit is not reached.** The tool stops at 0.5 (read from source,
  `scale_probe.rs` header), and 0.5 passed everywhere. The source predicts a refusal only
  beyond about 32x horizontal downscale (read from source, as cited in
  [`../vc4-hvs-session-cm4-scale-2026-11-28.md`](../vc4-hvs-session-cm4-scale-2026-11-28.md)).
  This stays open: measuring it needs a downscale ladder, which is a new example and outside
  this item.
- The profile claim 32x up / 2x down passes (`ok=51` per run). The real range is wider on the
  up side (observed 2026-11-28).
- Only XR24 was scaled; YUV and tiled sources are not measured.

## Differences from the CM4

CM4 values come from [`../vc4-hvs-session-cm4-scale-2026-11-28.md`](../vc4-hvs-session-cm4-scale-2026-11-28.md)
and the CM4 dumps README
[`crates/composition-drm/tests/data/bcm2711/README.md`](../../crates/composition-drm/tests/data/bcm2711/README.md)
(sweeps observed 2026-11-27 there, kernel `6.12.47+rpt-rpi-v8`).

| Item | RPi4 (6.12.62), observed 2026-11-28 | CM4 (6.12.47), as recorded | Verdict |
|---|---|---|---|
| Output used | HDMI-A-1, 1080x1080, CRTC 100 | DSI-1, 720x1280, CRTC 90 (sweeps); HDMI-A-1 1920x1080 on CRTC 102 (scale session) | differs: other sinks and sizes |
| Candidates | primary + 16 shared overlays = 17 | primary + 16 shared overlays = 17 | same |
| Combos at 1:1 | k = 1 to 17 all accepted, `COMBO_MAX accepted_k=17` (463 requests) | `--max 16`: k = 1 to 16 all accepted, `COMBO_MAX accepted_k=16` (462 requests); k = 17 not tried | same up to 16; k = 17: CM4 not measured |
| Combos scaled | 0.5x and 2x on both axes, `set=0`, k = 1 to 17 all accepted | 0.5x and 2x vertical only, all sets, k = 1 to 16 all accepted | same up to 16 (CM4: vertical scale only); horizontal scale and k = 17: CM4 not measured |
| First rejection | none (candidates ran out at 17) | none up to 16 | same as far as both went |
| Modifier sweep, listed pairs | all buildable listed pairs ADDFB2 ok and TEST_ONLY ok (planes 89, 125) | the same (planes 79, 127, 138) | same |
| Modifier sweep, unlisted vendor pairs | all `addfb=EINVAL` | all `addfb=EINVAL` | same |
| Modifier sweep, per-plane result lines | 174 per plane | 174 per plane, identical apart from the plane id | same (the CM4 plane 79 lines and the Pi 4 plane 89 lines compare equal with `cmp` once the plane field is removed) |
| Upscale | no rejection up to the one-pixel source (1080x) on all 17 planes | no rejection up to 32x on all tested planes; up to the one-pixel source on 91 and 127 (960x h, 540x v at 960x540) | same |
| Downscale | 0.5, 0.75, 0.9 accepted; nothing lower tried | the same | same |
| Planes scaled | all 17 at both destinations | 17 at 960x540 (scale session); 6 at 360x640 and 720x1280 (dumps) | same result; the Pi 4 covers all 17 at the mode size, where the CM4 covered only 2 |
| Cursor scaling | not measured | not measured | same |

## Fold-in proposals

For plan #467. Exact lines to add. This item edits none of these files.

`docs/design/hvs-backend.md` §11, after item 1:

```
   HVS5 on a second board (observed 2026-11-28, Raspberry Pi 4, 6.12.62,
   docs/observed/bcm2711-rpi4-sweep-scale.md): every factor up to a one-pixel source and
   down to 0.5 accepted on primary 89 and all 16 shared overlays at 540x540 and 1080x1080;
   scale-probe-expect against 32x up / 2x down: ok=51, PASS. Downscale below 0.5 still open
   (no example tries it).
```

`docs/design/hvs-backend.md` §11, after item 3 (the TEST_ONLY half):

```
   HVS5 TEST_ONLY (observed 2026-11-28, Raspberry Pi 4): every listed pair the sweep can
   build passes ADDFB2 and TEST_ONLY (T-tiled on 8 RGB formats, SAND64/128/256 on NV12/NV21),
   and every unlisted vendor pair is refused by ADDFB2 with EINVAL. Same as the CM4 on 6.12.47.
```

`docs/design/hvs-backend.md` §11, after item 4:

```
   HVS5 (observed 2026-11-28, Raspberry Pi 4, 1080x1080): TEST_ONLY accepts all 17
   non-cursor planes of the CRTC full-screen at once, at 1:1 and with 0.5x or 2x on both
   axes. No first rejection exists there; MAX_PLANES = 16 is below what TEST_ONLY accepts.
```

`crates/composition-drm/src/profile/vc4.rs`, module doc, at the end of the "Scaling on every
non-cursor plane" item:

```
//!   Re-checked on a Raspberry Pi 4 (BCM2711), kernel `6.12.62+rpt-rpi-v8`
//!   (observed 2026-11-28): primary 89 and all 16 shared overlays accepted
//!   every factor up to a one-pixel source and down to 0.5 at 540x540 and
//!   1080x1080.
```

`crates/composition-drm/src/profile/vc4.rs`, module doc, at the end of the "LBM group" item:

```
//!   Not contradicted by TEST_ONLY: 17 planes at 1080 wide, each scaled 0.5x
//!   or 2x on both axes, passed on a Raspberry Pi 4 (observed 2026-11-28);
//!   the 1920-wide case is not measured on HVS5.
```

`docs/vc4-plane-reach.md`, section "RPi4 (BCM2711)", at the end:

```
TEST_ONLY reach (observed 2026-11-28, docs/observed/bcm2711-rpi4-sweep-scale.md): all 17
non-cursor planes of CRTC 100 pass together (kms_sweep combos, COMBO_MAX accepted_k=17),
one more than MAX_PLANES keeps.
```

`docs/platform-capabilities.md`, in the proposed "Broadcom BCM2711 (VC4 HVS, Raspberry Pi 4)"
table (see the topology page):

```
| Planes at once (TEST_ONLY) | 17 full-screen non-cursor planes at 1080x1080 accepted, also with every plane scaled 0.5x or 2x; no first rejection | observed 2026-11-28 |
| Modifiers (TEST_ONLY) | listed pairs pass, unlisted vendor pairs refused by ADDFB2 (EINVAL); same as the CM4 | observed 2026-11-28 |
| Scaling (TEST_ONLY) | up to a one-pixel source and down to 0.5 on all 17 non-cursor planes; downscale limit not reached | observed 2026-11-28 |
```
