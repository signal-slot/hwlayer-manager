# RK3588 VOP2 AFBC session, NanoPC-T6 (2026-12-14): real AFBC scanout, two Clusters, 5-plane request, cursor

First real AFBC scanout on the RK3588: Arm AFBC 16x16 frame buffers built on the CPU by
`afbc_probe` (`crates/composition-drm/examples/afbc_probe.rs`, encoder `afbc_probe/afbc.rs`,
layout read from source in [`afbc-layout-source-2026-12-14.md`](afbc-layout-source-2026-12-14.md))
were committed to Cluster planes, held on screen and judged on KVM stills with
`scripts/camera-check.py`. It covers the RK3588 "not measured" rows on AFBC, two Clusters, a
5-plane request (lead L-d) and the cursor plane, and checks the predictions of
[`rk3588-vop2-afbc-source-2026-12-14.md`](rk3588-vop2-afbc-source-2026-12-14.md) §6.
Preflight (read-only, same day):
[`rk3588-afbc-cursor-preflight-2026-12-14.md`](rk3588-afbc-cursor-preflight-2026-12-14.md).
Raw files (every log, still, expect JSON, camera-check output, debugfs read and the dmesg of the
session): [`rk3588-vop2-afbc-cursor-2026-12-14/`](rk3588-vop2-afbc-cursor-2026-12-14/).

**Portability evidence only.** This page is non-milestone evidence and says nothing about M1, M2 or M3.

Tags: **observed (NanoPC-T6, 2026-12-14)** = seen on the board in this session (board
`date -u` 19:26:10Z to 19:36:01Z); **read from source** = a statement of a named file;
**inferred** = reasoning, not seen; **not measured**.

## Verdicts at a glance

| Question | Answer | afbc_probe | camera-check (KVM levels) | Tag |
|---|---|---|---|---|
| Real AFBC scanout, one Cluster (plane 45, Cluster2) | accepted and **decoded correctly** with AFBC 16x16 plain, SPARSE, YTR+SPARSE and YTR | `TEST_ONLY ok`, `COMMIT ok`, `VERDICT afbc_probe: DONE` (4 runs) | `VERDICT: PASS` (4 stills) | observed (NanoPC-T6, 2026-12-14) |
| Two Clusters with AFBC in one request | accepted and decoded: 33 + 45 (preset) and 45 + 51; **no quirk warning** | `TEST_ONLY ok`, `COMMIT ok`, `QUIRK-WARN no`, `VERDICT afbc_probe: DONE` | `VERDICT: PASS` (2 stills) | observed (NanoPC-T6, 2026-12-14) |
| 5-plane request with AFBC (lead L-d) | **refused** `EINVAL` at TEST_ONLY and at commit, by the CRTC check, as with linear buffers on 2026-12-14: AFBC does not change the refusal. Four planes with three AFBC Clusters are accepted and decoded | five: `TEST_ONLY EINVAL`, `COMMIT EINVAL`, `VERDICT afbc_probe: DONE`; four: `TEST_ONLY ok`, `COMMIT ok` | five: `VERDICT: PASS` against "screen unchanged" (FAIL against the commit's EXPECT, as a refusal must); four: `VERDICT: PASS` | observed (NanoPC-T6, 2026-12-14) |
| Cursor plane | **not applicable**: no plane has `type` Cursor; `probe` prints `cursor=-` | n/a | n/a | observed (NanoPC-T6, 2026-12-14) |

## 1. Setup

| Item | Value | Tag |
|---|---|---|
| Kernel | `6.18.55-current-rockchip64`, uptime 9 h 27 min at the first ssh, no reboot in the session | observed (NanoPC-T6, 2026-12-14) |
| DRM device | `/dev/dri/card0`, driver `rockchip` 1.0.0; connector 84 `HDMI-A-1` on CRTC 81, 1920x1080@60, running mode kept (no modeset) | observed (NanoPC-T6, 2026-12-14) ([`02-probe-before.txt`](rk3588-vop2-afbc-cursor-2026-12-14/02-probe-before.txt)) |
| Planes | 33 Cluster0 (Primary, CRTC 81 only), 39 Cluster1 (Primary, CRTC 82 only), 45 Cluster2, 51 Cluster3, 57 Esmart0, 63 Esmart1, 69 Esmart2, 75 Esmart3 (Overlay, both CRTCs); Cluster planes list the nine AFBC 16x16 modifiers only, Esmart planes `LINEAR` only (as in the preflight) | observed (NanoPC-T6, 2026-12-14) ([`01-props-before.txt`](rk3588-vop2-afbc-cursor-2026-12-14/01-props-before.txt)) |
| Tools | `afbc_probe`, `probe`, `props`, `plane_commit`, built with `scripts/cross-aarch64.sh --locked -p composition-drm --example afbc_probe --example probe --example props --example plane_commit` (static aarch64 musl, rustc 1.100.1) at commit `1aa2d452`; copied with `scripts/display-guard.sh` into one `mktemp -d` directory under the board's `/tmp`, run as root | observed (NanoPC-T6, 2026-12-14) |
| Display holders | `display-guard.sh detect` printed nothing; `stop` printed `DISPLAY-GUARD none` (exit 0); `systemctl is-active display-manager gdm gdm3 lightdm sddm weston` printed `inactive` six times ([`00-guard-before.txt`](rk3588-vop2-afbc-cursor-2026-12-14/00-guard-before.txt)) | observed (NanoPC-T6, 2026-12-14) |
| Screen as found | fbcon text console on plane 33 (fb 90, XR24, linear). Before each run the console was cleared (`printf '\033[2J\033[H' > /dev/tty1`, a screen write, no setting) so that the stills hold no console text and the background reads black | observed (NanoPC-T6, 2026-12-14) |
| drm.debug | `0` at the start; set to `0x16` only around the five-plane commit and written back (`DRM-DEBUG-OLD 0`, `DRM-DEBUG-SET 22`, `DRM-DEBUG-RESTORED 0`); `0` at the end | observed (NanoPC-T6, 2026-12-14) |
| Kernel log | `afbc_probe` read `/dev/kmsg` (`DMESG source=kmsg`) in every run and printed `DMESG-NEW` and `QUIRK-WARN` per phase; the whole log was also read before and after the session | observed (NanoPC-T6, 2026-12-14) |
| KVM | the board's NanoKVM on HDMI-A-1, 1920x1080 JPEG through the lease's MCP screenshot tool (`scripts/kvm-snapshot.sh` needs the KVM web login, which this session does not have) | observed (NanoPC-T6, 2026-12-14) |

### How the stills were taken and judged

Every commit was held 30 s (`--hold-ms 30000`). About 8 s into the hold the VOP2 debugfs summary
and the DRM atomic state were read (`*-vop2-summary-hold.txt`, `*-drm-state-hold.txt`), then two
KVM shots were taken at two different JPEG qualities (the stale-frame trap of
[`rk3588-vop2-session-2026-12-14.md`](rk3588-vop2-session-2026-12-14.md) §4.2); the second shot is
the judged still kept in the raw directory. To make a stale frame visible, the one-cluster
variants were each placed at a different position. The first shot of every pair showed the same
picture as the second (observed (NanoPC-T6, 2026-12-14)); the first shots are not kept.

Judging: `python3 -I scripts/twoplane-expect.py RUN.txt --out DIR --panel full` turns the
`EXPECT` lines into `RUN-expect-commit.json` (full-scale colours, tolerance 40). On this KVM a
full-scale red reads about 210, so that file fails the red quadrant by distance 44-45 whatever
the display does (observed 2026-12-14 in
[`rk3588-vop2-session-2026-12-14.md`](rk3588-vop2-session-2026-12-14.md) §4.2, and again here).
Each JSON was therefore also written with this KVM's measured levels in place of the full-scale
colours (red 210,0,1; green 25,254,5; blue 1,2,217; white 235,235,235, the values of that page
§3.1), same regions and tolerance: `RUN-expect-commit-kvm-levels.json`. `camera-check.py STILL
JSON --panel full --rotation 0` was run against both; the KVM-levels verdict is the one quoted,
and the stock verdict is in every `*-camera-check.txt` too. In every stock FAIL below only the
red regions fail, at distance 44.0 or 45.0 (observed (NanoPC-T6, 2026-12-14)).

## 2. Real AFBC scanout on one Cluster

TEST_ONLY of the preset first ([`10-one-cluster-test-only.txt`](rk3588-vop2-afbc-cursor-2026-12-14/10-one-cluster-test-only.txt)):
`PRESET one-cluster planes=45`, `ADDFB2 plane=45 ok`, `TEST_ONLY ok`, `QUIRK-WARN no
phase=test-only`, `VERDICT afbc_probe: DONE` (observed (NanoPC-T6, 2026-12-14)).

Then four commits on plane 45 (Cluster2) over the fbcon primary, XR24, 960x528 (60x33
superblocks), `pattern=quadrants`, 1:1:

| Run | Modifier | dst | afbc_probe | `STATE fb_modifier` | VOP2 summary | camera-check (KVM levels) | Tag |
|---|---|---|---|---|---|---|---|
| [`20-one-cluster-sparse`](rk3588-vop2-afbc-cursor-2026-12-14/20-one-cluster-sparse.txt) (preset) 19:27:08Z | `0x0800000000000041` AFBC 16x16 SPARSE | 480,276 | `TEST_ONLY ok`, `COMMIT ok`, `RECOVER ok`, `RESTORE ok` | `0x0800000000000041` | not read in this run | `VERDICT: PASS` | observed (NanoPC-T6, 2026-12-14) |
| [`21-one-cluster-plain`](rk3588-vop2-afbc-cursor-2026-12-14/21-one-cluster-plain.txt) 19:28:51Z | `0x0800000000000001` AFBC 16x16 | 240,136 | same | `0x0800000000000001` | `Cluster2-win0: ACTIVE`, `format: XR24 ...[AFBC]`, `dst: pos[240, 136] rect[960 x 528]` | `VERDICT: PASS` | observed (NanoPC-T6, 2026-12-14) |
| [`22-one-cluster-ytr-sparse`](rk3588-vop2-afbc-cursor-2026-12-14/22-one-cluster-ytr-sparse.txt) 19:29:31Z | `0x0800000000000051` AFBC 16x16 YTR SPARSE | 720,416 | same | `0x0800000000000051` | `[AFBC]` | `VERDICT: PASS` | observed (NanoPC-T6, 2026-12-14) |
| [`23-one-cluster-ytr`](rk3588-vop2-afbc-cursor-2026-12-14/23-one-cluster-ytr.txt) 19:30:08Z | `0x0800000000000011` AFBC 16x16 YTR | 400,500 | same | `0x0800000000000011` | `[AFBC]` | `VERDICT: PASS` | observed (NanoPC-T6, 2026-12-14) |

Every run printed `DMESG-NEW phase=hold count=0 matched=0`, `QUIRK-WARN no phase=hold`,
`DMESG-NEW phase=restore count=0`, `QUIRK-WARN no phase=restore`: no kernel line at all during
or after the AFBC commit (drm.debug 0) (observed (NanoPC-T6, 2026-12-14)). The verdict lines of
the preset run ([`20-one-cluster-sparse-camera-check.txt`](rk3588-vop2-afbc-cursor-2026-12-14/20-one-cluster-sparse-camera-check.txt),
still [`20-one-cluster-sparse.jpg`](rk3588-vop2-afbc-cursor-2026-12-14/20-one-cluster-sparse.jpg)):

```text
VERDICT afbc_probe: DONE
PASS  45-tl            measured (210.0,  0.0,  1.0) expected (210.0,  0.0,  1.0) distance    0.0 tol  40.0
PASS  45-tr            measured ( 25.0,254.0,  5.0) expected ( 25.0,254.0,  5.0) distance    0.0 tol  40.0
PASS  45-bl            measured (  2.0,  1.0,219.0) expected (  1.0,  2.0,217.0) distance    2.4 tol  40.0
PASS  45-br            measured (235.0,235.0,235.0) expected (235.0,235.0,235.0) distance    0.0 tol  40.0
VERDICT: PASS
```

(stock file: `FAIL 45-tl ... distance 45.0`, `VERDICT: FAIL`, the KVM level effect of §1.)
The other stills: [`21-one-cluster-plain.jpg`](rk3588-vop2-afbc-cursor-2026-12-14/21-one-cluster-plain.jpg),
[`22-one-cluster-ytr-sparse.jpg`](rk3588-vop2-afbc-cursor-2026-12-14/22-one-cluster-ytr-sparse.jpg),
[`23-one-cluster-ytr.jpg`](rk3588-vop2-afbc-cursor-2026-12-14/23-one-cluster-ytr.jpg), each with its
`*-camera-check.txt`.

Edges, measured on the stills (first and last lit pixel along one row and one column): the
window sits exactly at its `dst` in all four runs (sparse 480..1439 x 276..803, plain
240..1199 x 136..663, YTR+SPARSE 720..1679 x 416..943, YTR 400..1359 x 500..1027), the size of the
source; the quadrant split is at the superblock row 16 (y = dst + 256), as the encoder places it
(observed (NanoPC-T6, 2026-12-14)).

Reading: the encoder's layout (header stride from `pitches[0]`, payload stride 1024, sparse and
non-sparse body, YTR) is decoded by the RK3588 Cluster window into the intended picture, for all
four modifier variants tried (observed (NanoPC-T6, 2026-12-14)). CBR variants were not tried
(listed, encodable; time). Prediction P1 of the source page (accepted, no warning, `[AFBC]` in the
summary): matching.

## 3. Two Clusters with AFBC in one request

| Run | Planes | afbc_probe | VOP2 summary | Edges on the still | camera-check (KVM levels) | Tag |
|---|---|---|---|---|---|---|
| [`10-two-clusters-test-only`](rk3588-vop2-afbc-cursor-2026-12-14/10-two-clusters-test-only.txt) 19:27:00Z | 33 + 45, preset | `TEST_ONLY ok`, `QUIRK-WARN no phase=test-only` | n/a | n/a | n/a | observed (NanoPC-T6, 2026-12-14) |
| [`30-two-clusters`](rk3588-vop2-afbc-cursor-2026-12-14/30-two-clusters.txt) 19:30:44Z | 33 (Cluster0, primary) at 120,276 + 45 (Cluster2) at 1080,276, each 704x528 AFBC 16x16 SPARSE, preset | `TEST_ONLY ok`, `COMMIT ok`, `STATE` both `fb_modifier=0x0800000000000041`, `QUIRK-WARN no` (hold, restore), `RECOVER ok`, `RESTORE ok` | both `ACTIVE`, `[AFBC]`, `dst: pos[120, 276]` and `pos[1080, 276]` | **104..807 and 1064..1767** (16 px left of `dst`), y 276..803 | `VERDICT: PASS` | observed (NanoPC-T6, 2026-12-14) |
| [`32-two-clusters-45-51`](rk3588-vop2-afbc-cursor-2026-12-14/32-two-clusters-45-51.txt) 19:32:09Z | 45 (Cluster2) at 120,276 + 51 (Cluster3) at 1080,276, same buffers, fbcon primary left as found | same lines, `QUIRK-WARN no` | both `[AFBC]` | 120..823 and 1080..1783 (at `dst`) | `VERDICT: PASS` | observed (NanoPC-T6, 2026-12-14) |

Verdict lines of the preset run ([`30-two-clusters-camera-check.txt`](rk3588-vop2-afbc-cursor-2026-12-14/30-two-clusters-camera-check.txt),
still [`30-two-clusters.jpg`](rk3588-vop2-afbc-cursor-2026-12-14/30-two-clusters.jpg)):

```text
VERDICT afbc_probe: DONE
PASS  33-tl            measured (211.0,  0.0,  0.0) expected (210.0,  0.0,  1.0) distance    1.4 tol  40.0
PASS  33-tr            measured ( 23.0,255.0,  6.0) expected ( 25.0,254.0,  5.0) distance    2.4 tol  40.0
PASS  33-bl            measured (  0.0,  1.0,216.0) expected (  1.0,  2.0,217.0) distance    1.7 tol  40.0
PASS  33-br            measured (235.0,235.0,235.0) expected (235.0,235.0,235.0) distance    0.0 tol  40.0
PASS  45-tl            measured (211.0,  0.0,  0.0) expected (210.0,  0.0,  1.0) distance    1.4 tol  40.0
PASS  45-tr            measured ( 23.0,255.0,  6.0) expected ( 25.0,254.0,  5.0) distance    2.4 tol  40.0
PASS  45-bl            measured (  0.0,  1.0,216.0) expected (  1.0,  2.0,217.0) distance    1.7 tol  40.0
PASS  45-br            measured (235.0,235.0,235.0) expected (235.0,235.0,235.0) distance    0.0 tol  40.0
VERDICT: PASS
```

(The 45+51 run's verdict is in
[`32-two-clusters-45-51-camera-check.txt`](rk3588-vop2-afbc-cursor-2026-12-14/32-two-clusters-45-51-camera-check.txt),
still [`32-two-clusters-45-51.jpg`](rk3588-vop2-afbc-cursor-2026-12-14/32-two-clusters-45-51.jpg).)

No kernel line in either run: `DMESG-NEW phase=hold count=0`, `QUIRK-WARN no` (observed
(NanoPC-T6, 2026-12-14)). The RK3572 vendor-kernel warning `Cluster1 should not be enabled
before Cluster0` is absent here, as predicted (P2, P2b of the source page: matching). The two
Clusters 33 and 39 named in P2 cannot share a CRTC on this board (39 is CRTC 82 only), so the
pairs were 33 + 45 and 45 + 51 (observed (NanoPC-T6, 2026-12-14)).

### 3.1 The 16 px shift when plane 33 does not start at x = 0

The preset run showed both windows 16 px left of their `dst`, while the VOP2 summary held the
requested positions. Three controls (each with a still, a log and a `VERDICT: PASS` at KVM
levels):

| Run | Request | Edges on the still | Tag |
|---|---|---|---|
| [`31-one-cluster-x120`](rk3588-vop2-afbc-cursor-2026-12-14/31-one-cluster-x120.txt) | 45 alone, AFBC, dst 120,276 (fbcon primary full screen) | 120..823: at `dst` | observed (NanoPC-T6, 2026-12-14) |
| [`33-primary-afbc-x120`](rk3588-vop2-afbc-cursor-2026-12-14/33-primary-afbc-x120.txt) | 33 alone, AFBC, dst 120,276; summary `dst: pos[120, 276]` | 104..807: 16 px left | observed (NanoPC-T6, 2026-12-14) |
| [`34-primary-linear-x120`](rk3588-vop2-afbc-cursor-2026-12-14/34-primary-linear-x120.txt) | 33 alone, **linear** XR24 through `plane_commit`, dst 120,276; summary without `[AFBC]`, `dst: pos[120, 276]` | 104..807: 16 px left | observed (NanoPC-T6, 2026-12-14) |

So the shift follows plane 33 (Cluster0, the primary) being placed away from x = 0, with AFBC
or linear alike, and moves the other window of the same request too (run 30); it is not an AFBC
effect (observed (NanoPC-T6, 2026-12-14)). Whether the whole video port output moves (which a
black background cannot show) or only the windows, and why, was not examined; the source was
not read for it (not measured). The camera-check regions sit at quadrant centres and pass with
the shift; a check of window edges would not.

## 4. Five planes with AFBC (lead L-d)

TEST_ONLY of the preset ([`10-five-planes-test-only.txt`](rk3588-vop2-afbc-cursor-2026-12-14/10-five-planes-test-only.txt)) and then the commit with drm.debug `0x16`
([`40-five-planes.txt`](rk3588-vop2-afbc-cursor-2026-12-14/40-five-planes.txt)):
`PRESET five-planes planes=33,45,51,57,63`; 33 full screen 1920x1080 AFBC SPARSE (120x68
superblocks), 45 and 51 320x176 AFBC SPARSE, 57 and 63 320x176 linear (Esmart lists no AFBC);
all five `ADDFB2 ... ok`.

```text
TEST_ONLY EINVAL
COMMIT EINVAL
STATE plane=33 fb=90 zpos=0 fb_modifier=0x0000000000000000
STATE plane=45 fb=0 zpos=2
...
QUIRK-WARN no phase=hold
RECOVER ok
RESTORE ok
QUIRK-WARN no phase=restore
VERDICT afbc_probe: DONE
```

The drm.debug lines of the refused check ([`40-five-planes.txt`](rk3588-vop2-afbc-cursor-2026-12-14/40-five-planes.txt), kernel pointers replaced by `<ptr>`):

```text
[drm:drm_atomic_normalize_zpos] [PLANE:33:Cluster0-win0] normalized zpos value 0
[drm:drm_atomic_normalize_zpos] [PLANE:45:Cluster2-win0] normalized zpos value 1
[drm:drm_atomic_normalize_zpos] [PLANE:51:Cluster3-win0] normalized zpos value 2
[drm:drm_atomic_normalize_zpos] [PLANE:57:Esmart0-win0] normalized zpos value 3
[drm:drm_atomic_normalize_zpos] [PLANE:63:Esmart1-win0] normalized zpos value 4
[drm:drm_atomic_helper_check_planes] [CRTC:81:video_port0] atomic driver check failed
[drm:drm_atomic_check_only] atomic driver check for <ptr> failed: -22
```

The pair appears twice (TEST_ONLY, then the commit), with no `[PLANE:...] atomic driver check
failed` line (observed (NanoPC-T6, 2026-12-14)). These are the lines of the linear five-plane
refusal of [`rk3588-vop2-session-2026-12-14.md`](rk3588-vop2-session-2026-12-14.md) §2.2: every
plane check, AFBC ones included, passes and the CRTC count check (`nplanes > nlayers`, read from
source there) refuses. **AFBC does not change the refusal of a fifth plane** (observed
(NanoPC-T6, 2026-12-14)); prediction P3: matching.

Picture ([`40-five-planes.jpg`](rk3588-vop2-afbc-cursor-2026-12-14/40-five-planes.jpg),
[`40-five-planes-camera-check.txt`](rk3588-vop2-afbc-cursor-2026-12-14/40-five-planes-camera-check.txt)):
the screen kept the cleared console (black). Against the commit's own EXPECT file every one of
the 20 regions fails (`VERDICT: FAIL`, both colour sets), which is what a refused commit must
give. Against [`40-five-planes-expect-refused-screen-unchanged.json`](rk3588-vop2-afbc-cursor-2026-12-14/40-five-planes-expect-refused-screen-unchanged.json)
(the same 20 regions, all black: the "nothing was applied" hypothesis):

```text
PASS  33-tl            measured (  0.0,  0.0,  0.0) expected (  0.0,  0.0,  0.0) distance    0.0 tol  40.0
...
PASS  63-br            measured (  0.0,  0.0,  0.0) expected (  0.0,  0.0,  0.0) distance    0.0 tol  40.0
VERDICT: PASS
```

(observed (NanoPC-T6, 2026-12-14)).

Four planes, the same layers without 63 ([`41-four-planes.txt`](rk3588-vop2-afbc-cursor-2026-12-14/41-four-planes.txt), 19:34:57Z):
`TEST_ONLY ok`, `COMMIT ok`, `STATE` 33/45/51 `fb_modifier=0x0800000000000041`, 57
`0x0000000000000000`, `QUIRK-WARN no`, `RECOVER ok`, `RESTORE ok`, `VERDICT afbc_probe: DONE`;
still [`41-four-planes.jpg`](rk3588-vop2-afbc-cursor-2026-12-14/41-four-planes.jpg): the full-screen AFBC
primary and the three tiles, `VERDICT: PASS` at KVM levels over 16 regions
([`41-four-planes-camera-check.txt`](rk3588-vop2-afbc-cursor-2026-12-14/41-four-planes-camera-check.txt)) (observed (NanoPC-T6, 2026-12-14)).
Three AFBC Clusters scan out together with an Esmart plane on one CRTC; all four Clusters on one
CRTC cannot be tried here (39 is CRTC 82 only), so P3c is answered for three Clusters only.

Side observation from the drm.debug window: during the 30 s hold of the refused five-plane
request, `vop2_plane_atomic_update ... update Cluster0-win0[1920x1080->1920x1080@0x0]
fmt[XR24 ...]` was logged 151 times, about every 0.2 s, with the console frame buffer
([`93-dmesg-session-new.txt`](rk3588-vop2-afbc-cursor-2026-12-14/93-dmesg-session-new.txt)) (observed
(NanoPC-T6, 2026-12-14)). They look like fbcon cursor-blink updates (inferred); why they ran while
`afbc_probe` held the device was not examined (not measured). They did not show in the committed
runs' pictures, whose stills show the committed frames.

## 5. Cursor plane

`probe --raw` before and after: `KEPT output=0 crtc=81 primary=33 overlay=45,51,57,63,69,75
cursor=- dropped_reachable=-`; every plane's `type` is Primary (33, 39) or Overlay (the other
six), none has value 2 (Cursor); `DRM_CAP_CURSOR_WIDTH/HEIGHT` 64x64 belongs to the legacy cursor
ioctl ([`02-probe-before.txt`](rk3588-vop2-afbc-cursor-2026-12-14/02-probe-before.txt)) (observed (NanoPC-T6, 2026-12-14)).
Cursor plane position and scaling are therefore **not applicable** on this board; the
`plane_commit` cursor flag has no plane to drive. Why VOP2 on RK3588 exposes no cursor plane is
read from source in [`rk3588-vop2-cursor-source-2026-12-14.md`](rk3588-vop2-cursor-source-2026-12-14.md).

## 6. Kernel log before and after

- Before the session, the drm/vop2/rockchip/afbc lines of the log
  ([`04-dmesg-before-drm-lines.txt`](rk3588-vop2-afbc-cursor-2026-12-14/04-dmesg-before-drm-lines.txt)):
  95 lines from the boot and from later USB re-enumerations of the KVM; no `afbc` line and no display warning or refusal; the only `Failed` lines are 13 boot-time `rockchip-pm-domain ... Failed to enable supply: -517` (probe deferral) and device-link lines (observed (NanoPC-T6, 2026-12-14)).
- Per run, `afbc_probe` printed `DMESG-NEW` and `QUIRK-WARN` after the hold and after the
  restore: `count=0` and `QUIRK-WARN no` in every run without drm.debug; the five-plane run with
  drm.debug printed 1253 then 35 debug lines, `QUIRK-WARN no` (observed (NanoPC-T6, 2026-12-14)).
- After the session, every new line of the log
  ([`93-dmesg-session-new.txt`](rk3588-vop2-afbc-cursor-2026-12-14/93-dmesg-session-new.txt), 1329 lines, all from the
  drm.debug window): no `afbc`, warning, error, timeout or underrun line;
  `python3 -I scripts/drm-dmesg-scan.py 93-dmesg-session-new.txt --soc rk3588` printed
  `DMESG-SCAN: rk3588 clean` (observed (NanoPC-T6, 2026-12-14)).

## 7. Against the read-from-source predictions

[`rk3588-vop2-afbc-source-2026-12-14.md`](rk3588-vop2-afbc-source-2026-12-14.md) §6:

| # | Prediction | Observed | Mark |
|---|---|---|---|
| P1 | one Cluster, listed 16x16 modifier, valid buffer: accepted, no warning, `[AFBC]` in the summary | accepted for plain, SPARSE, YTR, YTR+SPARSE; no kernel line; `[AFBC]` shown; picture correct (§2) | matching; observed (NanoPC-T6, 2026-12-14) |
| P1b | undersized plain dumb buffer: ADDFB2 `EINVAL` | not tried (`afbc_probe` always allocates the encoder's size) | not measured |
| P1c | unlisted 32x8: ADDFB2 `EINVAL` | not tried (`afbc_probe` refuses an unlisted pair before ADDFB2) | not measured |
| P1d | width not a multiple of 4 | not tried | not measured |
| P2, P2b | two Clusters: accepted, no quirk warning | 33 + 45 and 45 + 51 accepted, decoded, no warning (§3) | matching (33 + 39 impossible on one CRTC here); observed (NanoPC-T6, 2026-12-14) |
| P3 | five planes with AFBC Clusters: refused `-22` by the CRTC check, no plane line | exactly that (§4) | matching; observed (NanoPC-T6, 2026-12-14) |
| P3b | fifth plane an Esmart with AFBC: plane-stage refusal | not reachable: Esmart lists no AFBC and `afbc_probe` refuses an unlisted pair | not measured |
| P3c | four Clusters AFBC: accepted | three Clusters AFBC + one Esmart linear accepted and decoded (§4); four Clusters impossible on CRTC 81 | matching for three; observed (NanoPC-T6, 2026-12-14) |

## 8. Board state afterwards

- `props` after = `props` before, byte for byte; `probe --raw` after = before; the VOP2 summary
  after = before (Cluster0-win0 ACTIVE, XR24, 1920x1080, Video Port1 DISABLED)
  ([`90-props-after.txt`](rk3588-vop2-afbc-cursor-2026-12-14/90-props-after.txt),
  [`91-probe-after.txt`](rk3588-vop2-afbc-cursor-2026-12-14/91-probe-after.txt),
  [`92-vop2-summary-after.txt`](rk3588-vop2-afbc-cursor-2026-12-14/92-vop2-summary-after.txt)) (observed (NanoPC-T6, 2026-12-14)).
- The DRM atomic state dump differs in three lines only: `normalized-zpos` of the disabled
  planes 45, 51, 57 reads 1, 2, 3 instead of 2, 3, 4
  ([`03-drm-state-before.txt`](rk3588-vop2-afbc-cursor-2026-12-14/03-drm-state-before.txt),
  [`92-drm-state-after.txt`](rk3588-vop2-afbc-cursor-2026-12-14/92-drm-state-after.txt)) (observed (NanoPC-T6, 2026-12-14)).
  That field is the kernel's derived value from the last atomic check that included those planes
  (the four-plane run), not a property; the `zpos` properties are unchanged (`props` identical)
  (inferred).
- drm.debug `0`, as found; `display-guard.sh restore` printed `DISPLAY-GUARD none`, exit 0; the
  six `systemctl is-active` lines `inactive`, as before; no `afbc_probe` or `plane_commit` process
  left ([`94-guard-after.txt`](rk3588-vop2-afbc-cursor-2026-12-14/94-guard-after.txt)) (observed (NanoPC-T6, 2026-12-14)).
- `/tmp`: the session directory removed; `ls -la /tmp` shows only the entries that were there
  at the start ([`95-tmp-after.txt`](rk3588-vop2-afbc-cursor-2026-12-14/95-tmp-after.txt)) (observed (NanoPC-T6, 2026-12-14)).
- The fbcon console stays cleared on screen until it next prints (a screen write, no setting).
- No reboot, no power cycle, no serial console input, no module load, no DRM, udev, seat or boot
  configuration change (observed (NanoPC-T6, 2026-12-14), the commands of this session).

Redaction of the raw files: kernel pointers in drm.debug lines replaced by `<ptr>`, nonzero
buffer addresses of the VOP2 summary and the debug lines by `<addr>`, then
`scripts/redact-session-logs.sh` over the directory. The full kernel log before and after is not
kept (it carries the KVM's USB identifiers); the drm lines before and every new line after are.

## 9. Not measured, with reasons

- AFBC CBR variants (`0x...81`, `0x...91`, `0x...c1`, `0x...d1`) and YTR+SPLIT+SPARSE
  (`0x...71`): CBR is listed and encodable but was not tried in the time box; SPLIT is refused by
  the encoder.
- AFBC formats other than XR24 (AR24, XB24, AB24 are listed and supported by `afbc_probe`): not
  tried.
- Scaling, rotation or a non-zero source offset with AFBC: `afbc_probe` scans out 1:1 from the
  whole buffer.
- Four AFBC Clusters on one CRTC, and 33 + 39 together: plane 39 reaches CRTC 82 only, whose
  connector is disconnected.
- P1b, P1c, P1d, P3b of the source page: not reachable with `afbc_probe` as it is (it allocates
  the right size and refuses unlisted pairs), or not tried.
- The cause of the 16 px shift of §3.1 and of the fbcon updates during the refused hold: not
  examined.
- Cursor plane position and scaling: not applicable (no cursor plane, §5).

## Rows for platform-capabilities (RK3588)

Ready to copy into the RK3588 section of [`platform-capabilities.md`](platform-capabilities.md)
by the follow-up item; each row cites this page.

| Capability | Value on NanoPC-T6 (6.18.55-current-rockchip64) | Tag |
|---|---|---|
| Real AFBC scanout | Cluster plane 45 (Cluster2) scans out CPU-built Arm AFBC 16x16 XR24 buffers correctly with plain, SPARSE, YTR and YTR+SPARSE: `TEST_ONLY ok`, `COMMIT ok`, `[AFBC]` in the VOP2 summary, no kernel line, KVM still `VERDICT: PASS` (4 runs) | observed (NanoPC-T6, 2026-12-14) ([page](rk3588-vop2-afbc-cursor-2026-12-14.md) §2) |
| Two Clusters with AFBC in one request | 33 + 45 and 45 + 51, AFBC 16x16 SPARSE: accepted, both decoded (`VERDICT: PASS`); no quirk warning (absent); 33 + 39 cannot share a CRTC | observed (NanoPC-T6, 2026-12-14) ([page](rk3588-vop2-afbc-cursor-2026-12-14.md) §3) |
| 5-plane request with AFBC | refused `EINVAL` at TEST_ONLY and commit by the CRTC check (`[CRTC:81:video_port0] atomic driver check failed`, -22), as with linear buffers: AFBC does not change the 4-plane limit; screen unchanged (`VERDICT: PASS` against "unchanged"). Four planes, three of them AFBC Clusters, accepted and decoded | observed (NanoPC-T6, 2026-12-14) ([page](rk3588-vop2-afbc-cursor-2026-12-14.md) §4) |
| Cursor plane | none (no plane of type Cursor; `cursor=-`); cursor position and scaling not applicable | observed (NanoPC-T6, 2026-12-14) ([page](rk3588-vop2-afbc-cursor-2026-12-14.md) §5) |
| Primary (Cluster0) placed away from x = 0 | the windows of the request appear 16 px left of `dst` on the HDMI capture (AFBC and linear alike) while the VOP2 summary holds the requested `dst`; cause not examined | observed (NanoPC-T6, 2026-12-14) ([page](rk3588-vop2-afbc-cursor-2026-12-14.md) §3.1) |
