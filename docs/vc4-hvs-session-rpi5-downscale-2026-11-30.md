# Raspberry Pi 5 (BCM2712, HVS6) session B: downscale ladder and plane types

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Answers the rest of HVS Q1 (how far a plane may downscale) and the rest of HVS Q5 (plane types and
per-CRTC plane arithmetic; are the extra per-CRTC planes cursors) of
[`hvs-backend-design.md`](hvs-backend-design.md) section 7 for HVS6. Tags: "observed" = measured
on the board on 2026-11-30 (host UTC), **read from source** = from the linked source study or the
named file, **inferred** = derived here. Predictions written before the session:
`vc4-downscale-session-predictions.md` (Q1) and
`bcm2712-session-b-predictions.md` (Q5). Earlier sessions on
the same board: [scale](vc4-hvs-session-rpi5-scale-2026-11-28.md),
[modes](vc4-hvs-session-rpi5-modes-2026-11-28.md) (Q10: not repeated here),
[pending-basic](vc4-hvs-session-rpi5-pending-basic-2026-11-29.md). Everything here is portability
evidence and never counts toward M1, M2 or M3. The page holds no address, host name or serial.

## Summary

| Question | Answer | Tag |
|---|---|---|
| Q1, downscale | `TEST_ONLY` refused **no** downscale ratio on the primary or on any of the 16 overlays of the HDMI CRTC: up to 1/1920 horizontal and 1/1080 vertical with a 1920x1080 source, and up to 1/128 on either axis with a 64x64 destination. No `min_rejected` exists on this kernel | observed (2026-11-30, host UTC) |
| Q1, caveat | From ratio 32 on, the kernel accepts the request but logs a `WARNING` per check (`vc4_plane.c:681` in `vc4_write_tpz` horizontally; `vc4_plane.c:2254` in `vc6_plane_mode_set` vertically with a 7680-byte pitch from ratio 63.5 on). Acceptance past 1/31 is therefore not a usable range | observed (2026-11-30, host UTC); "not usable" is inferred |
| Q1, upscale | Not re-run: session A already ran `scale_probe --max-factor 4096` (no rejection up to 1920x) | observed (2026-11-28, host UTC) in the scale session doc |
| Q5, counts | 4 CRTCs, 56 planes: 4 primary, 48 overlay, 4 cursor. Per CRTC 34 / 18 / 18 / 18 | observed (2026-11-30, host UTC) |
| Q5, extra planes | The one plane each CRTC reaches beyond its primary and overlays is typed **Cursor**, reaches only that CRTC, and has zpos 17 in range 1..17 | observed (2026-11-30, host UTC) |

## Setup, observed 2026-11-30

| Item | Value |
|---|---|
| Board | Raspberry Pi 5 Model B, Raspberry Pi OS Lite arm64 |
| Kernel (`uname -r`) | `6.18.50+rpt-rpi-2712` |
| Session time | 2026-11-30T01:06:05Z to 01:07:31Z (host UTC); every tool's `DATE` line reads `2026-11-30T01:06:05Z`, the primary-plane retry `2026-11-30T01:06:35Z` |
| Device | `/dev/dri/card1` = `vc4`, given explicitly; `card0` is v3d |
| Mode in use | HDMI-A-1 = connector 35 on CRTC 94, 1920x1080 @ 60 Hz |
| DRM access | DRM master, taken by each example itself (no lease) |
| Display manager | `scripts/display-guard.sh detect` printed nothing and `stop` printed `DISPLAY-GUARD none`: no display unit was active, so none was stopped. After the run `restore` printed `DISPLAY-GUARD none`; `display-manager` was `inactive` and the tty1 getty unit `active`, as before |
| Build | `probe`, `props`, `downscale_probe`, `downscale_ladder` (and `scale_probe`, not run) cross-built with `scripts/cross-aarch64.sh` (aarch64 musl, static), copied to one directory under `/tmp` on the board |
| Cleanup | the directory was removed; `ls -A /tmp` afterwards lists only the six entries that were there before the session |
| Changes to the display | none: both downscale tools issue only `DRM_MODE_ATOMIC_TEST_ONLY` requests (read from source, the `//!` headers of `crates/composition-drm/examples/downscale_probe.rs` and `downscale_ladder.rs`); `probe` and `props` only read |
| Screen before / after | two HDMI-capture screenshots (before the copy, after the cleanup) compared with `scripts/camera-check.py --compare`: `VERDICT: PASS`, both regions at distance 0.0 (see "Board left as found") |

Commands, in order, all exit 0 except the last:

1. `probe --raw /dev/dri/card1`
2. `props /dev/dri/card1`
3. `downscale_probe /dev/dri/card1` (default `--max-ratio 64`)
4. `downscale_probe /dev/dri/card1 --max-ratio 4096`
5. `downscale_ladder /dev/dri/card1` (default ratios 1/2 to 1/40, destination 64x64)
6. `downscale_ladder /dev/dri/card1 --ratios 1/31,1/32,1/33,1/64,1/128`
7. `downscale_ladder /dev/dri/card1 --plane 83 --ratios 1/2,...,1/128`: exit 2,
   `VERDICT downscale_ladder: FAIL no overlay plane to test`. The ladder tool tests overlay planes
   only, so the primary has no fixed-destination row (a tool limit, not a board result).

`scripts/downscale-probe-expect.py` had not merged when this was written, so the raw lines are
quoted instead of a judged table.

## Q1: downscale, source fixed at the mode size (`downscale_probe`), observed 2026-11-30

Source 1920x1080 XR24, destination shrinks; axes `h`, `v` and `both`. 17 planes: primary 83 and
overlays 107, 118, 129, 140, 151, 162, 173, 184, 195, 206, 217, 228, 239, 250, 261, 272. Cursor
planes are excluded by the tool (read from source, its header), so cursor 657 was not tried.

Run 3 (`--max-ratio 64`): 612 `SHRINK` lines, all `test_only=accepted errno=0`, none rejected.
Run 4 (`--max-ratio 4096`): 867 `SHRINK` lines, all accepted, none rejected. Result lines (the 16
overlay lines are identical apart from the plane id):

```
RESULT plane=83 kind=Primary format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=107 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
RESULT plane=272 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=64.0000+ max_ratio_both=64.0000+
VERDICT downscale_probe: OK 17 plane(s) probed at src 1920x1080, resolution 256/65536
RESULT plane=83 kind=Primary format=XR24 max_ratio_h=1920.0000+ max_ratio_v=1080.0000+ max_ratio_both=1080.0000+
RESULT plane=107 kind=Overlay format=XR24 max_ratio_h=1920.0000+ max_ratio_v=1080.0000+ max_ratio_both=1080.0000+
RESULT plane=272 kind=Overlay format=XR24 max_ratio_h=1920.0000+ max_ratio_v=1080.0000+ max_ratio_both=1080.0000+
VERDICT downscale_probe: OK 17 plane(s) probed at src 1920x1080, resolution 256/65536
```

The steps of run 4 for overlay 107, axis `h` (the other planes and axes follow the same ladder; `+`
means the ladder ended without a rejection):

```
SHRINK plane=107 axis=h src=1920x1080 dst=960x1080 ratio=2.0000 test_only=accepted errno=0
SHRINK plane=107 axis=h src=1920x1080 dst=640x1080 ratio=3.0000 test_only=accepted errno=0
SHRINK plane=107 axis=h src=1920x1080 dst=480x1080 ratio=4.0000 test_only=accepted errno=0
SHRINK plane=107 axis=h src=1920x1080 dst=320x1080 ratio=6.0000 test_only=accepted errno=0
SHRINK plane=107 axis=h src=1920x1080 dst=240x1080 ratio=8.0000 test_only=accepted errno=0
SHRINK plane=107 axis=h src=1920x1080 dst=160x1080 ratio=12.0000 test_only=accepted errno=0
SHRINK plane=107 axis=h src=1920x1080 dst=120x1080 ratio=16.0000 test_only=accepted errno=0
SHRINK plane=107 axis=h src=1920x1080 dst=60x1080 ratio=32.0000 test_only=accepted errno=0
SHRINK plane=107 axis=h src=1920x1080 dst=30x1080 ratio=64.0000 test_only=accepted errno=0
SHRINK plane=107 axis=h src=1920x1080 dst=15x1080 ratio=128.0000 test_only=accepted errno=0
SHRINK plane=107 axis=h src=1920x1080 dst=8x1080 ratio=240.0000 test_only=accepted errno=0
SHRINK plane=107 axis=h src=1920x1080 dst=4x1080 ratio=480.0000 test_only=accepted errno=0
SHRINK plane=107 axis=h src=1920x1080 dst=2x1080 ratio=960.0000 test_only=accepted errno=0
SHRINK plane=107 axis=h src=1920x1080 dst=1x1080 ratio=1920.0000 test_only=accepted errno=0
NOTE plane=107 axis=h no rejection up to 1920.0000
NOTE plane=107 axis=v no rejection up to 1080.0000
NOTE plane=107 axis=both no rejection up to 1080.0000
```

Vertical steps are whole-pixel destinations, so the ratios requested were 15.8824 (`dst=1920x68`),
31.7647 (`1920x34`), 63.5294 (`1920x17`), 135, 270, 540 and 1080.

## Q1: downscale, destination fixed at 64x64 (`downscale_ladder`), observed 2026-11-30

Destination 64x64 XR24, source grows on one axis (`w`: N*64 by 64, `h`: 64 by N*64). 16 overlay
planes (107 to 272). Run 5: 304 `DOWNSCALE` lines accepted, none rejected, no `SKIP`. Run 6: 176
accepted, none rejected, no `SKIP`. Lines for overlay 107 (identical on the other 15 apart from the
plane id):

```
DOWNSCALE plane=107 axis=base ratio=1/1 src=64x64 dst=64x64 test_only=accepted errno=0
DOWNSCALE plane=107 axis=w ratio=1/2 src=128x64 dst=64x64 test_only=accepted errno=0
DOWNSCALE plane=107 axis=w ratio=1/4 src=256x64 dst=64x64 test_only=accepted errno=0
DOWNSCALE plane=107 axis=w ratio=1/8 src=512x64 dst=64x64 test_only=accepted errno=0
DOWNSCALE plane=107 axis=w ratio=1/16 src=1024x64 dst=64x64 test_only=accepted errno=0
DOWNSCALE plane=107 axis=w ratio=1/24 src=1536x64 dst=64x64 test_only=accepted errno=0
DOWNSCALE plane=107 axis=w ratio=1/31 src=1984x64 dst=64x64 test_only=accepted errno=0
DOWNSCALE plane=107 axis=w ratio=1/32 src=2048x64 dst=64x64 test_only=accepted errno=0
DOWNSCALE plane=107 axis=w ratio=1/33 src=2112x64 dst=64x64 test_only=accepted errno=0
DOWNSCALE plane=107 axis=w ratio=1/40 src=2560x64 dst=64x64 test_only=accepted errno=0
RESULT plane=107 axis=w format=XR24 max_accepted=1/40 min_rejected=none
DOWNSCALE plane=107 axis=h ratio=1/31 src=64x1984 dst=64x64 test_only=accepted errno=0
DOWNSCALE plane=107 axis=h ratio=1/32 src=64x2048 dst=64x64 test_only=accepted errno=0
DOWNSCALE plane=107 axis=h ratio=1/33 src=64x2112 dst=64x64 test_only=accepted errno=0
DOWNSCALE plane=107 axis=h ratio=1/40 src=64x2560 dst=64x64 test_only=accepted errno=0
RESULT plane=107 axis=h format=XR24 max_accepted=1/40 min_rejected=none
VERDICT downscale_ladder: OK 16 plane(s) probed at dst 64x64
DOWNSCALE plane=107 axis=w ratio=1/64 src=4096x64 dst=64x64 test_only=accepted errno=0
DOWNSCALE plane=107 axis=w ratio=1/128 src=8192x64 dst=64x64 test_only=accepted errno=0
RESULT plane=107 axis=w format=XR24 max_accepted=1/128 min_rejected=none
DOWNSCALE plane=107 axis=h ratio=1/64 src=64x4096 dst=64x64 test_only=accepted errno=0
DOWNSCALE plane=107 axis=h ratio=1/128 src=64x8192 dst=64x64 test_only=accepted errno=0
RESULT plane=107 axis=h format=XR24 max_accepted=1/128 min_rejected=none
VERDICT downscale_ladder: OK 16 plane(s) probed at dst 64x64
```

## Q1: kernel warnings during the accepted checks, observed 2026-11-30

The kernel log (`journalctl -k`, read after the runs) holds a `WARNING` with a call trace for
many of the accepted checks. Two sites, both reached from `vc4_plane_atomic_check` under
`drm_atomic_check_only`, so they come from `TEST_ONLY` checks, not from a commit:

```
WARNING: CPU: 0 PID: ... at drivers/gpu/drm/vc4/vc4_plane.c:681 vc4_write_tpz+0xc8/0xf0 [vc4]
 vc4_write_tpz+0xc8/0xf0 [vc4] (P)
 vc4_write_scaling_parameters+0x114/0x178 [vc4]
 vc6_plane_mode_set+0x8d0/0xc18 [vc4]
 vc4_plane_atomic_check+0x5c/0xa30 [vc4]
WARNING: CPU: 1 PID: ... at drivers/gpu/drm/vc4/vc4_plane.c:2254 vc6_plane_mode_set+0x9dc/0xc18 [vc4]
 vc6_plane_mode_set+0x9dc/0xc18 [vc4] (P)
 vc4_plane_atomic_check+0x5c/0xa30 [vc4]
```

Warnings per run (one process each), counted in the journal:

| Run | Planes | `:681` (`vc4_write_tpz`) | `:2254` (`vc6_plane_mode_set`) | Requests that explain the count (inferred) |
|---|---|---|---|---|
| 3 `downscale_probe`, max 64 | 17 | 68 = 17 x 4 | 34 = 17 x 2 | `:681`: horizontal 32 and 64, on `h` and on `both`. `:2254`: vertical 63.5294, on `v` and on `both` |
| 4 `downscale_probe`, max 4096 | 17 | 238 = 17 x 14 | 204 = 17 x 12 | `:681`: the 7 horizontal ratios from 32 to 1920 on `h`, 7 on `both`. `:2254`: the 6 vertical requests from 63.5294 to 1080 on `v`, 6 on `both` |
| 5 `downscale_ladder`, default | 16 | 48 = 16 x 3 | 0 | `:681`: `w` at 1/32, 1/33, 1/40 |
| 6 `downscale_ladder`, 1/31 to 1/128 | 16 | 64 = 16 x 4 | 0 | `:681`: `w` at 1/32, 1/33, 1/64, 1/128 |

What this shows:

- **Horizontal ratio 32 is where the warning starts; 31 and below are silent** (observed
  2026-11-30: the counts above fit only if 1/31 and 31.7647 give no warning and 32.0 does). The
  register dump of a `:681` warning shows the value `0x200000` next to `0x3c`, which is the 16.16
  ratio 32.0 with a 60-pixel destination (inferred from the dump). This is the 21-bit TPZ scale
  field of the source study: largest ratio 0x1FFFFF / 65536 = 31.99998 (read from source,
  [`vc4-hvs-scaling-source.md`](vc4-hvs-scaling-source.md) section 1.2).
- **The running kernel warns where the source pin refuses.** At the pin the same condition returns
  `-EINVAL` (read from source, the same section); this kernel build is older than that change and
  was predicted to accept (read from source, [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md)
  row R1; prediction in `vc4-downscale-session-predictions.md`
  section 4.3). The acceptance at 1/32 confirms that reading; that this build warns instead of
  staying silent was not predicted.
- **Vertical: no `:681` warning at any ratio**, and a `:2254` warning only with the 1920-wide
  source (pitch 7680) from 63.5294 on, never with the 64-wide source (pitch 256) up to 1/128.
  That fits a line-skip factor capped by pitch (read from source for the cap,
  [`vc4-hvs-scaling-source.md`](vc4-hvs-scaling-source.md) section 1.4; that `:2254` is that cap is
  inferred, the line was not read in this build's source).
- No refusal for LBM, UPM, load or clock at any step (observed 2026-11-30: no rejected line), as
  predicted for one plane at a time.
- What the picture looks like past ratio 32 is **not measured**: nothing was committed.

Each warning marks the kernel as tainted (`W`). `/proc/sys/kernel/tainted` read 512 after the
session; the journal of the same boot already holds the same two warnings from 2026-11-28 and
2026-11-29, so the taint was there before this session (observed 2026-11-30).

### Q1 against the predictions

| Prediction (section 4.2 / 4.3 of the predictions doc) | Result | Tag |
|---|---|---|
| 1/2, 1/3, 1/4, 1/6, 1/8, 1/16: accept on primary and overlay | accepted on primary 83 and all 16 overlays, `h`, `v`, `both` | observed (2026-11-30, host UTC) |
| Cursor column | not tried: both tools exclude cursor planes | read from source (tool headers) |
| Load / clock: no refusal | no refusal | observed (2026-11-30, host UTC) |
| Horizontal 1/32 on this kernel: no refusal expected | accepted, with a kernel warning per check | observed (2026-11-30, host UTC) |
| Vertical, pitch 7680: "depends on the build, unknown" | accepted up to 1/1080, with a `:2254` warning from 63.5294 on | observed (2026-11-30, host UTC) |

### Q1 answer for HVS6

| Row | Value | Tag |
|---|---|---|
| Smallest downscale accepted by `TEST_ONLY`, primary | 1/1920 horizontal, 1/1080 vertical (one-pixel destination: the tool's end, not a rejection) | observed (2026-11-30, host UTC) |
| Smallest downscale accepted by `TEST_ONLY`, overlay | the same, on each of the 16; and 1/128 with a 64x64 destination (8192-pixel source) | observed (2026-11-30, host UTC) |
| Smallest rejected downscale | none found on kernel `6.18.50+rpt-rpi-2712` | observed (2026-11-30, host UTC) |
| Largest ratio without a kernel warning | 31.7647 vertical and 1/31 horizontal tried; 32.0 horizontal warns | observed (2026-11-30, host UTC) |
| Primary and overlay differ | no | observed (2026-11-30, host UTC) |
| Limit a profile should claim | below 32 per axis (the field limit), not "unlimited": the kernel's acceptance past it comes with a warning here and is `-EINVAL` at the source pin | inferred |
| Upscale beyond 2x | covered by session A (`--max-factor 4096`, no rejection); not repeated | observed (2026-11-28, host UTC) in [the scale session](vc4-hvs-session-rpi5-scale-2026-11-28.md) |

## Q5: plane types and per-CRTC arithmetic, observed 2026-11-30

`probe --raw` lists 4 CRTCs (59, 78, 94, 106; only 94 active) and 56 planes. First and last line of
each group:

```
plane 48 type primary possible crtcs 0b1 (59)
plane 67 type primary possible crtcs 0b10 (78)
plane 83 type primary possible crtcs 0b100 (94)
plane 95 type primary possible crtcs 0b1000 (106)
plane 107 type overlay possible crtcs 0b1110 (78 94 106)
plane 272 type overlay possible crtcs 0b1110 (78 94 106)
plane 283 type overlay possible crtcs 0b1 (59)
plane 624 type overlay possible crtcs 0b1 (59)
plane 635 type cursor possible crtcs 0b1 (59)
plane 646 type cursor possible crtcs 0b10 (78)
plane 657 type cursor possible crtcs 0b100 (94)
plane 668 type cursor possible crtcs 0b1000 (106)
```

`scripts/plane-count-expect.py --expect-planes 56 --expect-crtcs 4` on that output exits 0 and
prints:

```
crtcs: 4
planes: 56
  primary: 4
  overlay: 48
  cursor: 4
crtc 59: 34 planes (primary 1, overlay 32, cursor 1)
  beyond primary+overlays: 1 (all cursor)
crtc 78: 18 planes (primary 1, overlay 16, cursor 1)
  beyond primary+overlays: 1 (all cursor)
crtc 94: 18 planes (primary 1, overlay 16, cursor 1)
  beyond primary+overlays: 1 (all cursor)
crtc 106: 18 planes (primary 1, overlay 16, cursor 1)
  beyond primary+overlays: 1 (all cursor)
shared planes: 16
extra planes are cursors: yes, on every crtc
MAX_PLANES 16: total 56, largest per-crtc 34; caps would hide planes
```

Plane listing (types and zpos from `props`, the `type` and `zpos` property lines):

| Planes | Count | Type | `possible_crtcs` | zpos range | zpos value |
|---|---|---|---|---|---|
| 48, 67, 83, 95 | 4 | Primary | own CRTC only: 0b1, 0b10, 0b100, 0b1000 | 0..0, immutable | 0 |
| 107 to 272 (step 11) | 16 | Overlay | 0b1110: CRTCs 78, 94, 106 (shared) | 1..17 | 1 to 16 in id order |
| 283 to 624 (step 11) | 32 | Overlay | 0b1: CRTC 59 only | 1..17 | 1 to 32 in id order |
| 635, 646, 657, 668 | 4 | Cursor | own CRTC only: 0b1, 0b10, 0b100, 0b1000 | 1..17 | 17 |

Quoted `props` lines:

```
plane 83: possible_crtcs 0b100 (crtc indices [2]), current crtc Some(94), fb Some(680)
    type (id 8): enum {Overlay=0, Primary=1, Cursor=2} [immutable] = 1 (Primary)
    zpos (id 93): range 0..=0 [immutable] = 0
plane 272: possible_crtcs 0b1110 (crtc indices [1,2,3]), current crtc None, fb None
    type (id 8): enum {Overlay=0, Primary=1, Cursor=2} [immutable] = 0 (Overlay)
    zpos (id 282): range 1..=17 = 16
plane 624: possible_crtcs 0b1 (crtc indices [0]), current crtc None, fb None
    type (id 8): enum {Overlay=0, Primary=1, Cursor=2} [immutable] = 0 (Overlay)
    zpos (id 634): range 1..=17 = 32
plane 635: possible_crtcs 0b1 (crtc indices [0]), current crtc None, fb None
    type (id 8): enum {Overlay=0, Primary=1, Cursor=2} [immutable] = 2 (Cursor)
    zpos (id 645): range 1..=17 = 17
plane 657: possible_crtcs 0b100 (crtc indices [2]), current crtc None, fb None
    type (id 8): enum {Overlay=0, Primary=1, Cursor=2} [immutable] = 2 (Cursor)
    zpos (id 667): range 1..=17 = 17
```

Over all 56 planes the `zpos` property has range 0..0 immutable on 4 planes and 1..17 on 52.

The engine view printed by `probe` for the connected output:

```
KEPT output=0 crtc=94 primary=83 overlay=107,118,129,140,151,162,173,184,195,206,217,228,239,250 cursor=657 dropped_reachable=261,272
```

### Q5 against the predictions

| Row of `bcm2712-session-b-predictions.md` | Result | Tag |
|---|---|---|
| A1: 4 CRTCs | 4 | observed (2026-11-30, host UTC) |
| A2: 56 planes | 56 | observed (2026-11-30, host UTC) |
| A3: 4 primary, 48 overlay, 4 cursor | as predicted | observed (2026-11-30, host UTC) |
| A4: reach per CRTC index 34 / 18 / 18 / 18 | as predicted (CRTC ids 59 / 78 / 94 / 106) | observed (2026-11-30, host UTC) |
| A5: display CRTC = 1 primary + 16 shared overlays + 1 cursor | as predicted for CRTC 94 and 106 | observed (2026-11-30, host UTC) |
| A6: CRTC index 0 = 1 primary + 32 overlays + 1 cursor, no shared overlay | as predicted (CRTC 59) | observed (2026-11-30, host UTC) |
| A7: CRTC index 1 takes the shared overlays | holds: CRTC 78 reaches 18 with the 16 shared overlays; A8 (the swapped case) did not occur | observed (2026-11-30, host UTC) |
| B1: the extra plane per CRTC is a Cursor | `extra planes are cursors: yes, on every crtc` | observed (2026-11-30, host UTC) |
| B2: a cursor reaches its own CRTC only | masks 0b1, 0b10, 0b100, 0b1000 | observed (2026-11-30, host UTC) |
| B3: cursor ids 635, 646, 657, 668, after all overlays | the same ids | observed (2026-11-30, host UTC) |
| B4: plane 635 is typed Cursor | `= 2 (Cursor)` | observed (2026-11-30, host UTC) |
| B5: cursor zpos value 17 | 17 on all four | observed (2026-11-30, host UTC) |
| B6: cursor zpos range 1..17; CRTC 0 may read 1..33 at the pin | 1..17 on all four, CRTC 0 included | observed (2026-11-30, host UTC) |
| B7: 32 overlays with mask 0b1, 16 with 0b1110, all Overlay | as predicted | observed (2026-11-30, host UTC) |
| B8: primaries reach their own CRTC, zpos immutable 0 | as predicted | observed (2026-11-30, host UTC) |
| B9: the 34 planes of CRTC index 0 cannot drive HDMI-A-1 | `downscale_probe` prints `possible_on_crtc false` for plane 48; masks 0b1 exclude CRTC 94 | observed (2026-11-30, host UTC) |
| C1: the engine keeps 16 of the 18 reachable planes; 261 and 272 are cut | the `KEPT` line above | observed (2026-11-30, host UTC) |
| D1 to D9 (how many planes one frame can enable) | not run in this session: `kms_sweep` was outside its task | inferred (no result) |

One thing the predictions did not name: the 32 overlays of CRTC 59 carry zpos values 1 to 32 while
their property range reads 1..17, so 15 of them hold a value outside their own range (observed
2026-11-30). The kernel-compare doc says the range of these planes changed after this kernel
package (read from source, [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md) row R23). They
cannot drive an HDMI output, so this does not touch the display path (inferred).

### Q5 answer for HVS6

| Row | Value | Tag |
|---|---|---|
| CRTCs / planes | 4 / 56 | observed (2026-11-30, host UTC) |
| Planes by type | 4 primary, 48 overlay, 4 cursor | observed (2026-11-30, host UTC) |
| Reach per CRTC | 34 (1 + 32 + 1), 18 (1 + 16 + 1), 18, 18 | observed (2026-11-30, host UTC) |
| Are the extra per-CRTC planes cursors | yes: one Cursor plane per CRTC, reaching that CRTC only | observed (2026-11-30, host UTC) |
| Shared planes | the 16 overlays 107 to 272, among CRTCs 78, 94 and 106 | observed (2026-11-30, host UTC) |
| zpos | primary fixed 0; overlays and cursors mutable 1..17; cursor default 17 | observed (2026-11-30, host UTC) |
| Against `MAX_PLANES` 16 | 18 planes reach the HDMI CRTC, 16 are kept (2 overlays dropped). Raising the limit is a composition-core decision and is not made here | observed (2026-11-30, host UTC) for the counts; the decision is open |

## Q10

Not repeated. All 20 listed HDMI modes were accepted on `TEST_ONLY` in
[the modes session](vc4-hvs-session-rpi5-modes-2026-11-28.md) (observed 2026-11-28, host UTC).

## Board left as found, observed 2026-11-30

- Display manager: none was active before, none was stopped, none is active after
  (`DISPLAY-GUARD none` on `stop` and on `restore`); the tty1 getty unit is `active`.
- `/tmp`: the session directory is gone; the listing equals the one taken before the session.
- HDMI-A-1 still reads `connected`; no real commit was made, so the mode and the console
  framebuffer (plane 83, fb 680) were never replaced.
- Screen: screenshots through the HDMI capture before and after show the same tty1 login text.
  `scripts/camera-check.py BEFORE EXPECT --compare AFTER` with a text-block and a background
  region, both "same":

```
PASS  background       measured ( 16.0, 16.0, 16.0) expected ( 17.0, 17.0, 17.0) distance    1.7 tol  40.0
PASS  compare text_block       want same    distance    0.0 threshold  30.0  A ( 23.2, 23.2, 23.2) B ( 23.2, 23.2, 23.2)
PASS  compare background       want same    distance    0.0 threshold  30.0  A ( 16.0, 16.0, 16.0) B ( 16.0, 16.0, 16.0)
VERDICT: PASS
```

- Not undone: about 650 warning traces were added to the kernel log by runs 3 to 6. The taint flag
  itself was already set before the session.

## Still open after this session

- Q1: the picture of a committed plane at and past ratio 32 (needs a real commit and a capture).
- Q1: a fixed-destination ladder on the primary plane (`downscale_ladder` tests overlays only) and
  any downscale on a cursor plane (both tools skip cursors).
- Q1: formats other than XR24 (YUV has its own chroma TPZ path; read from source,
  [`vc4-hvs-scaling-source.md`](vc4-hvs-scaling-source.md) section 1.2).
- Q5: predictions D1 to D9 (planes per frame against the UPM and LBM pools).
