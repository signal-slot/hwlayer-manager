# RK3572 VOP2 AFBC, Cluster AFBC quirk, 5-plane request and cursor, Forlinx OK3572-C (2026-12-14), with KVM stills

Board session on the Forlinx OK3572-C (SoC RK3572, Forlinx vendor kernel 6.12.58, Buildroot, no
systemd) that covers what [`rk3572-vop2-session-2026-12-14.md`](rk3572-vop2-session-2026-12-14.md)
§2 and §8 left as not measured: real AFBC scanout from a CPU-built AFBC buffer, the Cluster AFBC
quirk warning at commit time, both Cluster planes with AFBC in one request, a request with five
planes on one CRTC, and the cursor plane Cursor0 (position, size, scaling, zpos). Tools:
`afbc_probe` and `plane_commit --allow-cursor` of `crates/composition-drm`. Preflight:
[`rk3572-afbc-cursor-preflight-2026-12-14.md`](rk3572-afbc-cursor-preflight-2026-12-14.md);
predictions: [`rk3572-vop2-afbc-cursor-source-2026-12-14.md`](rk3572-vop2-afbc-cursor-source-2026-12-14.md)
and [`rk3572-vop2-5plane-source-2026-12-14.md`](rk3572-vop2-5plane-source-2026-12-14.md).

**Portability evidence only.** These findings are non-milestone and say nothing about M1, M2 or
M3; nothing here counts toward any of them.

Tags: **observed (OK3572-C, 2026-12-14)** = seen on the board in this session (board `date -u`,
UTC); **read from source** = read in the named page or file at its named revision; **inferred** =
reasoned, not measured; **not measured**. "VV2" line numbers are those of the vendor-kernel pin
of the source pages (`rockchip-linux/kernel` `develop-6.12`, commit
`470f9dccbdc42e7b8a824d0a5c5640a10e9457d2`, `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c`), a
stand-in for the Forlinx tree, which is not public (read from source,
[`rk3572-display-source.md`](rk3572-display-source.md) Q2).

Raw files: [`rk3572-vop2-afbc-cursor-2026-12-14/`](rk3572-vop2-afbc-cursor-2026-12-14/). Every run
has `NAME.txt` (the tool's stdout and stderr, with `BOARD-DATE` and `EXIT` lines added by the
session's ssh wrapper) and `NAME-dmesg.txt` (kernel log line count before, the last line before,
every new line after, and the count of quirk lines in the whole log). Every picture has `NAME-2.jpg`
(the KVM still judged), `expect-NAME.json` and `expect-NAME-kvmlevels.json`, and
`NAME-camera-check.txt`.

## Verdicts at a glance

| Case | Verdict | Tag |
|---|---|---|
| Real AFBC scanout (Cluster0 149, AFBC 32x8) | **works**: XR24 with plain 32x8, SPARSE, YTR, SPARSE+YTR and CBR, CPU-encoded by `afbc_probe`, each committed and shown with the right quadrants, `VERDICT: PASS` on all five stills; `STATE ... fb_modifier=` confirms the AFBC frame buffer was the one scanned out | observed (OK3572-C, 2026-12-14) |
| AFBC on Cluster1 167 alone, first AFBC since boot | **works** on screen (`VERDICT: PASS`); **no quirk warning**: `QUIRK-WARN no phase=hold`, on VP0 (HDMI) and on VP1 (DSI) | observed (OK3572-C, 2026-12-14) |
| Cluster AFBC quirk warning | **absent from this kernel**: the boot partition's kernel image (same `uname -v` build string as the running kernel) does not contain the text `Cluster1 should not be enabled before Cluster0`, while it does contain other VOP2 strings such as `Cursor must at the top layer`. The Forlinx 6.12.58 tree has no such `DRM_WARN` (inferred from the strings; the source pin has it, VV2 8764-8767, read from source) | observed (OK3572-C, 2026-12-14) |
| Both Clusters with AFBC in one request | **works**: TEST_ONLY ok, COMMIT ok, both pictures `VERDICT: PASS`, `QUIRK-WARN no` | observed (OK3572-C, 2026-12-14) |
| `afbc_probe --preset five-planes` | **usage error before anything is sent**: `VERDICT afbc_probe: FAIL preset five-planes: 4 non-cursor plane(s) on the CRTC, five-planes needs 5` (the preset leaves cursor planes out; CRTC 94 has four non-cursor planes) | observed (OK3572-C, 2026-12-14) |
| Four planes on CRTC 94 with AFBC on both Clusters (59 linear, 149 AFBC, 167 AFBC, 184 linear) | **works**: TEST_ONLY ok, COMMIT ok, `VERDICT: PASS` | observed (OK3572-C, 2026-12-14) |
| Five planes on CRTC 94 including Cursor0 (59, 149, 167, 184, 77; linear, `plane_commit`) | **works**: TEST_ONLY ok, COMMIT ok, `VERDICT: PASS`. A five-plane request with AFBC on the Clusters and the cursor in one request was **not measured** (no tool builds it: `afbc_probe` refuses cursor planes, `plane_commit` writes no AFBC) | observed (OK3572-C, 2026-12-14) |
| Cursor0 placement 1:1 | **works**: 64x64 at 0,0; 64x64 at 1888,1048 (clipped to 32x32 at the bottom-right corner); 64x64 at -32,-32 (clipped to 32x32 at the top-left); 256x256 in the middle; all `VERDICT: PASS` | observed (OK3572-C, 2026-12-14) |
| Cursor0 size limit | 257x257: `TEST_ONLY EINVAL`, `COMMIT EINVAL`, kernel `Invalid source: 257x257. max input: 256x256 at Cursor0` | observed (OK3572-C, 2026-12-14) |
| Cursor0 scaling | **refused**: 64x64 to 128x128 (2x up) and 128x128 to 64x64 (2x down) both `TEST_ONLY ERANGE`, `COMMIT ERANGE`, no kernel line, as `SCALE_RATE 1..=1` says | observed (OK3572-C, 2026-12-14) |
| Cursor0 wholly off-screen | `TEST_ONLY ok`, `COMMIT ok`, kernel `Cursor0 is invisible(...)` | observed (OK3572-C, 2026-12-14) |
| Cursor0 below the primary in zpos | **accepted but shown wrongly**: TEST_ONLY ok, COMMIT ok, kernel `*ERROR* Cursor must at the top layer`, and the KVM shows the cursor with the full-screen primary **not visible** (black); the as-requested expectation gives `VERDICT: FAIL`, the "cursor only" one `VERDICT: PASS` | observed (OK3572-C, 2026-12-14) |

## 1. Setup

| Item | Value | Tag |
|---|---|---|
| Board time | first look 19:26:36Z; Weston stopped 19:27:27Z, restored 19:59:42Z; board `/tmp` session directory removed at 20:00Z | observed (OK3572-C, 2026-12-14) |
| Kernel, boot | `6.12.58 #1 SMP Wed Jun  3 17:53:48 CST 2026`; uptime 12 min at the start, 45 min at the end, no reboot; `/proc/cmdline` the same before and after (same md5; the line itself is not stored because it names the console UART) ([`system-before.txt`](rk3572-vop2-afbc-cursor-2026-12-14/system-before.txt), [`system-after.txt`](rk3572-vop2-afbc-cursor-2026-12-14/system-after.txt)) | observed (OK3572-C, 2026-12-14) |
| DRM | `/dev/dri/card0`, `rockchip` 4.0.0; HDMI-A-1 is connector 230 on CRTC 94 (VP0) at 1920x1080@60; DSI-1 is connector 257 on CRTC 141 (VP1), 1024x600 ([`probe-before.txt`](rk3572-vop2-afbc-cursor-2026-12-14/probe-before.txt)) | observed (OK3572-C, 2026-12-14) |
| Planes | 59 Esmart0 (Primary, VP0), 149 Cluster0-win0, 167 Cluster1-win0, 184 Msmart0, 77 Cursor0; plane `alpha` 65535 and `pixel blend mode` Pre-multiplied on every plane at the start ([`props-before.txt`](rk3572-vop2-afbc-cursor-2026-12-14/props-before.txt)); the 50% `alpha` of plane 149 seen by the earlier session was gone after the reboot | observed (OK3572-C, 2026-12-14) |
| AFBC pairs the encoder can build | `python3 -I scripts/afbc-modifier-pick.py probe-before.txt` picks XR24 `0x0800000000000042` (AFBC 32x8+SPARSE) for 149 and 167; `--all` lists XR24, AR24, XB24, AB24 under 32x8 with every combination of SPARSE, YTR, CBR; nothing for 59, 184, 77 (linear only) | observed (OK3572-C, 2026-12-14) |
| Tools | `afbc_probe`, `plane_commit`, `probe`, `props` built with `scripts/cross-aarch64.sh --locked -p composition-drm --example afbc_probe --example plane_commit --example probe --example props` (static aarch64 musl) at commit `1aa2d452`, copied with `scripts/display-guard.sh` into one `mktemp -d` directory under the board's `/tmp`, run as root | observed (OK3572-C, 2026-12-14) |
| Display guard | `sh display-guard.sh detect` printed `init.d/S49weston`; `stop` printed `DISPLAY-GUARD stopped init.d/S49weston`, exit 0, `pidof weston` empty afterwards ([`guard-stop.txt`](rk3572-vop2-afbc-cursor-2026-12-14/guard-stop.txt)); `restore` printed `DISPLAY-GUARD restored init.d/S49weston active`, exit 0 ([`guard-restore.txt`](rk3572-vop2-afbc-cursor-2026-12-14/guard-restore.txt)). One stop and one restore for the session | observed (OK3572-C, 2026-12-14) |
| drm.debug | read `0` before and after; **not changed** in this session (the quirk warning is a `DRM_WARN`, printed whatever drm.debug is: read from source, VV2 8764-8767) | observed (OK3572-C, 2026-12-14) |
| KVM | the leased NanoKVM on HDMI-A-1, 1920x1080 JPEG from its MCP screenshot tool; two shots per picture, the second one judged with `python3 -I scripts/camera-check.py STILL FILE --panel full --rotation 0` | observed (OK3572-C, 2026-12-14) |

**Expectation files.** `expect-NAME.json` is `scripts/twoplane-expect.py` applied to the run's
`EXPECT` lines (full-scale colours #ff0000, #00ff00, #0000ff, #ffffff, tolerance 40).
`expect-NAME-kvmlevels.json` has the same regions with this KVM's measured levels of those colours
from the earlier session (red (222,0,15), green (30,255,20), blue (18,1,230), white 235, black 16;
[`rk3572-vop2-session-2026-12-14.md`](rk3572-vop2-session-2026-12-14.md) §1, observed there). Both
are judged and both verdicts are in each `-camera-check.txt`. Against full scale the distances are
31 to 38.5 (inside 40, but close); against the KVM levels they are 0 to 3.2 (observed (OK3572-C,
2026-12-14)). The cursor runs use `--size 0.01` (a 19 px square; the 0.02 default would spill over
a 32 px quadrant) and add black (16) samples 16 px outside the expected visible box, so a box of the
wrong size or place fails (inferred from the layout).

**KVM stale first shot.** After a mode set the KVM's first screenshot sometimes still showed the
previous picture: the first shot of q1b showed the Weston desktop although the commit was done, and
the first shot after the Weston restore showed the k11b cursor
([`weston-after-1-stale.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/weston-after-1-stale.jpg), judged
`VERDICT: FAIL` in [`weston-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/weston-camera-check.txt))
(observed (OK3572-C, 2026-12-14)). Every verdict below is from a later shot, and each AFBC variant
was placed at a different position so a stale frame cannot pass (inferred from the layouts).

**VOP state between runs.** Weston's stop left both video ports disabled (`Crtc atomic disable
vp0` in the log, `CRTC active=0` and `START crtc_active=0` in the first runs), and every run ended
with its CRTC switched off again (`RESTORE ok`, `vop disable intf:800`); debugfs `summary` read
`Video Port0: DISABLED`, `Video Port1: DISABLED` between runs (observed (OK3572-C, 2026-12-14)). So
every run started from a VOP with no VP active, the state in which the source resets
`cluster_once_enabled` (VV2 6209-6211, read from source) (inferred).

## 2. Real AFBC scanout on Cluster0 (run 2)

All on connector 230 / CRTC 94, plane 149, format XR24, `pattern=quadrants`, zpos 1, the primary not
in the request (off, since the CRTC was off). TEST_ONLY of each modifier first
(`--test-only-only`), then a commit held 12 s:

| Run (board time) | Modifier | Placement | TEST_ONLY | COMMIT | `STATE fb_modifier` | Picture | Tag |
|---|---|---|---|---|---|---|---|
| c0b 19:30:25Z (`--preset one-cluster`) | `0x0800000000000042` AFBC 32x8+SPARSE | 960x528 at 480,276 | ok | ok | `0x0800000000000042` | `VERDICT: PASS` | observed (OK3572-C, 2026-12-14) |
| c1 19:30:54Z | `0x0800000000000002` AFBC 32x8 (plain) | 640x352 at 64,64 | ok | ok | `0x0800000000000002` | `VERDICT: PASS` | observed (OK3572-C, 2026-12-14) |
| c2 19:31:13Z | `0x0800000000000012` 32x8+YTR | 640x352 at 1216,64 | ok | ok | `0x0800000000000012` | `VERDICT: PASS` | observed (OK3572-C, 2026-12-14) |
| c3 19:31:32Z | `0x0800000000000052` 32x8+SPARSE+YTR | 640x352 at 64,664 | ok | ok | `0x0800000000000052` | `VERDICT: PASS` | observed (OK3572-C, 2026-12-14) |
| c4 19:31:52Z | `0x0800000000000082` 32x8+CBR | 640x352 at 1216,664 | ok | ok | `0x0800000000000082` | `VERDICT: PASS` | observed (OK3572-C, 2026-12-14) |
| c0 (TEST_ONLY only) | `0x08000000000000c2` 32x8+SPARSE+CBR | 960x544 at 480,268 | ok | not committed | n/a | none | observed (OK3572-C, 2026-12-14) |

Every run printed `ADDFB2 plane=149 ok`, `RECOVER ok`, `RESTORE ok`, `QUIRK-WARN no phase=hold`,
`QUIRK-WARN no phase=restore`, `VERDICT afbc_probe: DONE`, exit 0, and the kernel log of each run
has only the mode set and disable lines (no `afbc`, no `*ERROR*`) (observed (OK3572-C, 2026-12-14)).
Files: [`c0b-one-cluster-preset-commit.txt`](rk3572-vop2-afbc-cursor-2026-12-14/c0b-one-cluster-preset-commit.txt),
[`c0b-one-cluster-preset-2.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/c0b-one-cluster-preset-2.jpg),
[`c0b-one-cluster-preset-commit-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/c0b-one-cluster-preset-commit-camera-check.txt);
[`c1-afbc-32x8-plain-commit.txt`](rk3572-vop2-afbc-cursor-2026-12-14/c1-afbc-32x8-plain-commit.txt),
[`c1-afbc-32x8-plain-2.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/c1-afbc-32x8-plain-2.jpg),
[`c1-afbc-32x8-plain-commit-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/c1-afbc-32x8-plain-commit-camera-check.txt);
[`c2-afbc-32x8-ytr-commit.txt`](rk3572-vop2-afbc-cursor-2026-12-14/c2-afbc-32x8-ytr-commit.txt),
[`c2-afbc-32x8-ytr-2.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/c2-afbc-32x8-ytr-2.jpg),
[`c2-afbc-32x8-ytr-commit-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/c2-afbc-32x8-ytr-commit-camera-check.txt);
[`c3-afbc-32x8-sparse-ytr-commit.txt`](rk3572-vop2-afbc-cursor-2026-12-14/c3-afbc-32x8-sparse-ytr-commit.txt),
[`c3-afbc-32x8-sparse-ytr-2.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/c3-afbc-32x8-sparse-ytr-2.jpg),
[`c3-afbc-32x8-sparse-ytr-commit-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/c3-afbc-32x8-sparse-ytr-commit-camera-check.txt);
[`c4-afbc-32x8-cbr-commit.txt`](rk3572-vop2-afbc-cursor-2026-12-14/c4-afbc-32x8-cbr-commit.txt),
[`c4-afbc-32x8-cbr-2.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/c4-afbc-32x8-cbr-2.jpg),
[`c4-afbc-32x8-cbr-commit-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/c4-afbc-32x8-cbr-commit-camera-check.txt);
TEST_ONLY: `c0a-one-cluster-preset-testonly.txt` and `c0-afbc-32x8*-testonly.txt` in the raw
directory. The c0b lines:

```text
PRESET one-cluster planes=149
LAYER plane=149 format=XR24 modifier=0x0800000000000042 name=afbc-32x8-sparse src=960x528 dst=480,276,960x528 zpos=1 pattern=quadrants
ADDFB2 plane=149 ok fb=267
TEST_ONLY ok
COMMIT ok
STATE plane=149 fb=267 zpos=1 fb_modifier=0x0800000000000042
QUIRK-WARN no phase=hold
QUIRK-WARN no phase=restore
VERDICT afbc_probe: DONE
--- c0b-one-cluster-preset-2.jpg against expect-c0b-one-cluster-preset-commit-kvmlevels.json
PASS  149-tl           measured (221.0,  0.0, 18.0) expected (222.0,  0.0, 15.0) distance    3.2 tol  40.0
PASS  149-tr           measured ( 29.0,255.0, 21.0) expected ( 30.0,255.0, 20.0) distance    1.4 tol  40.0
PASS  149-bl           measured ( 19.0,  0.0,230.0) expected ( 18.0,  1.0,230.0) distance    1.4 tol  40.0
PASS  149-br           measured (235.0,235.0,235.0) expected (235.0,235.0,235.0) distance    0.0 tol  40.0
VERDICT: PASS
```

(observed (OK3572-C, 2026-12-14); the full-scale file gives `VERDICT: PASS` too.) The encoder
writes uncompressed superblocks and splits the quadrants on superblock boundaries, so the picture
checks the header, body offsets, sparse and non-sparse layout and the YTR and CBR handling, but not
the subblock order inside a superblock (read from source, `afbc_probe.rs` header; the order is
inferred there). With YTR the encoder applies the forward transform and the colours came out right,
so the VOP applied the inverse (inferred from the PASS). No still showed garbage (observed
(OK3572-C, 2026-12-14)). Formats other than XR24 (AR24, XB24, AB24 are listed and encodable) were
not committed (not measured).

## 3. The Cluster AFBC quirk (run 3)

### 3.1 Order of the runs

The source says the warning depends on `cluster_once_enabled`, which a Cluster0 AFBC update sets
and only a VOP disable clears (VV2 1078-1088, 6209-6211, 8769-8770, read from source), so the order
was chosen on purpose and is recorded here (board times; observed (OK3572-C, 2026-12-14)):

1. Fresh boot (uptime 12 min), Weston using Esmart0 and Esmart1 only; debugfs `state`: 149 and 167
   `crtc=(null) fb=0`; no quirk line in the 1159-line boot log. That Cluster0 had not carried AFBC
   since boot is inferred from this (nothing else uses the card; Weston does not put AFBC on a
   Cluster plane on this image as far as the summary showed).
2. **q1a 19:27:39Z** Cluster1 167 AFBC 32x8+SPARSE alone, TEST_ONLY.
3. **q1b 19:27:45Z** the same, committed on CRTC 94 (VP0), held 15 s. First AFBC commit of the boot.
4. **q2a 19:28:45Z** `--preset two-clusters` (149 and 167, AFBC 32x8+SPARSE), TEST_ONLY.
5. **q2b 19:28:47Z** the same, committed.
6. **q3 19:29:29Z** Cluster1 167 AFBC alone again, on CRTC 141 (VP1, DSI), committed (log only:
   the KVM shows HDMI, not DSI). Added because the source page predicts that the warning may be
   missing on a VP whose initial window map already holds Cluster0 (its §2.3).
7. Then the Cluster0 runs of §2 (c0 to c4) and the 4-plane run of §4.

Between all of these both VPs were disabled (§1), so each run started with
`cluster_once_enabled` cleared by the source's rule (inferred).

### 3.2 Results

| Run | Request | TEST_ONLY | COMMIT | QUIRK-WARN | Quirk lines in the log | Picture | Tag |
|---|---|---|---|---|---|---|---|
| q1a | 167 AFBC alone, VP0 | ok | not sent | `no phase=test-only` | 0 | none | observed (OK3572-C, 2026-12-14) |
| q1b | 167 AFBC alone, VP0, 960x544 at 480,268 | ok | ok | `no phase=hold`, `no phase=restore` | 0 | `VERDICT: PASS` | observed (OK3572-C, 2026-12-14) |
| q2a | 149 + 167 AFBC, VP0 | ok | not sent | `no phase=test-only` | 0 | none | observed (OK3572-C, 2026-12-14) |
| q2b | 149 + 167 AFBC, VP0, 704x528 at 120,276 and 1080,276 | ok | ok | `no phase=hold`, `no phase=restore` | 0 | `VERDICT: PASS` | observed (OK3572-C, 2026-12-14) |
| q3 | 167 AFBC alone, VP1 (DSI), 512x304 at 256,148 | ok | ok | `no phase=hold`, `no phase=restore` | 0 | not taken (DSI has no KVM) | observed (OK3572-C, 2026-12-14) |

The q1b and q2b lines:

```text
LAYER plane=167 format=XR24 modifier=0x0800000000000042 name=afbc-32x8-sparse src=960x544 dst=480,268,960x544 zpos=1 pattern=quadrants
TEST_ONLY ok
COMMIT ok
STATE plane=167 fb=259 zpos=1 fb_modifier=0x0800000000000042
QUIRK-WARN no phase=hold
QUIRK-WARN no phase=restore
VERDICT afbc_probe: DONE
PRESET two-clusters planes=149,167
STATE plane=149 fb=260 zpos=1 fb_modifier=0x0800000000000042
STATE plane=167 fb=267 zpos=2 fb_modifier=0x0800000000000042
QUIRK-WARN no phase=hold
QUIRK-WARN no phase=restore
VERDICT afbc_probe: DONE
```

The q1b kernel log, all new lines: the VP0 mode set (`vop2_crtc_atomic_enable] Update mode to
1920x1080p60`, HDMI PHY lock, `vp0 post enable for intf:800`) and, after the hold, `vop disable
intf:800`, `Crtc atomic disable vp0`; no warning ([`q1b-cluster1-alone-commit-dmesg.txt`](rk3572-vop2-afbc-cursor-2026-12-14/q1b-cluster1-alone-commit-dmesg.txt))
(observed (OK3572-C, 2026-12-14)). Camera checks: q1b `VERDICT: PASS` (KVM levels: distances 3.2,
1.4, 1.4, 0.0), q2b `VERDICT: PASS` with eight regions
([`q1b-cluster1-alone-commit-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/q1b-cluster1-alone-commit-camera-check.txt),
[`q1b-cluster1-alone-2.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/q1b-cluster1-alone-2.jpg),
[`q2b-two-clusters-commit-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/q2b-two-clusters-commit-camera-check.txt),
[`q2b-two-clusters-2.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/q2b-two-clusters-2.jpg),
[`q3-cluster1-alone-vp1-dsi.txt`](rk3572-vop2-afbc-cursor-2026-12-14/q3-cluster1-alone-vp1-dsi.txt))
(observed (OK3572-C, 2026-12-14)).

### 3.3 Why there is no warning

[`kernel-image-strings.txt`](rk3572-vop2-afbc-cursor-2026-12-14/kernel-image-strings.txt): a
read-only `grep -a -c` over the eMMC partition named `boot` (nothing written, no mount) gives
`Cluster1 should not be enabled before Cluster0: 0`, `should not be enabled (any): 0`,
`Cursor must at the top layer: 1`, `Crtc atomic disable: 1`, and the running kernel's
`uname -v` string `#1 SMP Wed Jun  3 17:53:48 CST 2026` twice (observed (OK3572-C, 2026-12-14)).
So the kernel on the board was built from a tree whose VOP2 driver has no such warning, while it
does have the cursor zpos check of the same file (inferred from the strings; that the boot
partition holds the running kernel is inferred from the matching build string and the
uncompressed text). The rule of the source pin (a `DRM_WARN`, VV2 8757-8771, read from source)
therefore cannot be seen on this board, and AFBC on Cluster1 alone was shown correctly here
(observed (OK3572-C, 2026-12-14)). Whether the hardware needs the order on other kernels is not
measured.

## 4. Four and five planes on CRTC 94 (run 4)

`afbc_probe --preset five-planes` stops before anything is sent:

```text
VERDICT afbc_probe: FAIL preset five-planes: 4 non-cursor plane(s) on the CRTC, five-planes needs 5
EXIT 2
```

([`f1-five-planes-testonly.txt`](rk3572-vop2-afbc-cursor-2026-12-14/f1-five-planes-testonly.txt))
(observed (OK3572-C, 2026-12-14)). CRTC 94 reaches 59, 149, 167, 184 and the cursor 77; the preset
counts non-cursor planes and `afbc_probe` refuses cursor planes (read from source, `afbc_probe.rs`
header). So two requests were run instead, with the same tiles (primary full-screen quadrants; tiles
of 320x176 at 800,182 (149), 800,722 (167), 320,452 (184); cursor 128x128 at 1376,476):

| Run (time) | Tool | Planes (modifier) | TEST_ONLY | COMMIT | Picture | Tag |
|---|---|---|---|---|---|---|
| f2/f3 19:32:21Z / 19:32:24Z | `afbc_probe --layer` x4 | 59 linear, 149 AFBC 32x8+SPARSE, 167 AFBC 32x8+SPARSE, 184 linear (zpos 0..3) | ok | ok; `STATE` shows `fb_modifier=0x0800000000000042` on 149 and 167, `0x0` on 59 and 184; `QUIRK-WARN no` | `VERDICT: PASS` (16 regions) | observed (OK3572-C, 2026-12-14) |
| f4/f5 19:33:00Z / 19:33:01Z | `plane_commit --allow-cursor` | 59, 149, 167, 184 XR24 linear, 77 AR24 linear (zpos 0..4) | ok | ok; `STATE` lists all five planes with their fb | `VERDICT: PASS` (20 regions) | observed (OK3572-C, 2026-12-14) |

Files: [`f3-four-planes-afbc-commit.txt`](rk3572-vop2-afbc-cursor-2026-12-14/f3-four-planes-afbc-commit.txt),
[`f3-four-planes-afbc-2.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/f3-four-planes-afbc-2.jpg),
[`f3-four-planes-afbc-commit-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/f3-four-planes-afbc-commit-camera-check.txt);
[`f5-five-planes-cursor-commit.txt`](rk3572-vop2-afbc-cursor-2026-12-14/f5-five-planes-cursor-commit.txt),
[`f5-five-planes-cursor-2.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/f5-five-planes-cursor-2.jpg),
[`f5-five-planes-cursor-commit-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/f5-five-planes-cursor-commit-camera-check.txt).
The f5 state lines:

```text
LAYER plane=77 format=AR24 src=128x128 dst=1376,476,128x128 zpos=4 rotation=none alpha=none pattern=quadrants kind=cursor
TEST_ONLY ok
COMMIT ok
STATE plane=59 fb=267 zpos=0 rotation=0x1 alpha=65535
STATE plane=149 fb=296 zpos=1 rotation=0x1 alpha=65535
STATE plane=167 fb=300 zpos=2 rotation=0x1 alpha=65535
STATE plane=184 fb=301 zpos=3 rotation=0x1 alpha=65535
STATE plane=77 fb=302 zpos=4 rotation=0x1 alpha=65535
VERDICT plane_commit: DONE
```

(observed (OK3572-C, 2026-12-14).) **Caveat on these two stills:** the tiles were placed across
the primary's quadrant borders, and half of each tile's quadrants have the same colour as the
primary under them (149 top half, 167 bottom half, 184 left half, the cursor's right half), so
those samples pass whether the tile is there or not. The samples that tell are 149-bl and 149-br,
167-tl and 167-tr, 184-tr and 184-br, 77-tl and 77-bl, and each of them passes (KVM levels,
distances 0.0 to 3.2) (inferred from the layout; observed values in the camera-check files). The
still shows each tile at its place by eye too.

So five planes on one VP are accepted and shown, with the cursor as the fifth; the four
non-cursor planes take AFBC on both Clusters in one request (observed (OK3572-C, 2026-12-14)).
AFBC Clusters plus the cursor in one request is not measured (no tool).

## 5. Cursor0 (run 5)

All with `plane_commit --connector 230 --allow-cursor`, plane 77, AR24, `pattern=quadrants`, the
cursor alone on CRTC 94 unless noted (a cursor-only request was accepted at TEST_ONLY first, k0)
(observed (OK3572-C, 2026-12-14)). Each run's `LAYER` line ends in `kind=cursor`.

| Run (time) | src → dst | TEST_ONLY | COMMIT | Kernel log (besides mode set/disable) | Picture | Tag |
|---|---|---|---|---|---|---|
| k1 19:33:53Z | 64x64 → 0,0 64x64 | ok | ok | none | `VERDICT: PASS` (4 quadrants + black right and below) | observed (OK3572-C, 2026-12-14) |
| k4 19:34:17Z | 64x64 → 1888,1048 64x64 (half off right and bottom) | ok | ok | none | `VERDICT: PASS`: only the red 32x32 quadrant at the corner, black left and above | observed (OK3572-C, 2026-12-14) |
| k5 19:34:39Z | 64x64 → -32,-32 64x64 (negative X/Y) | ok | ok | none | `VERDICT: PASS`: only the white 32x32 quadrant at the origin, black right and below | observed (OK3572-C, 2026-12-14) |
| k6 19:58:13Z | 256x256 → 832,412 256x256 | ok | ok | none | `VERDICT: PASS` (4 quadrants + 4 black samples around) | observed (OK3572-C, 2026-12-14) |
| k7 19:33:41Z | 257x257 → 800,400 257x257 | `EINVAL` | `EINVAL` | `*ERROR* Invalid source: 257x257. max input: 256x256 at Cursor0` (twice) | none (nothing shown) | observed (OK3572-C, 2026-12-14) |
| k8 19:33:43Z | 64x64 → 928,508 128x128 (2x up) | `ERANGE` | `ERANGE` | none | none | observed (OK3572-C, 2026-12-14) |
| k9 19:33:45Z | 128x128 → 928,508 64x64 (2x down) | `ERANGE` | `ERANGE` | none | none | observed (OK3572-C, 2026-12-14) |
| k10 19:33:47Z | 64x64 → 1984,1144 (wholly off-screen) | ok | ok | `*ERROR* Cursor0 is invisible(src: pos[0, 0] rect[64 x 64] dst: pos[1984, 1144] rect[64 x 64]` (twice) | not taken | observed (OK3572-C, 2026-12-14) |
| k11b 19:59:03Z | primary 59 XR24 full screen at zpos 1, cursor 256x256 → 200,200 at zpos 0 | ok | ok | `[drm:vop3_setup_alpha] *ERROR* Cursor must at the top layer` | cursor shown, primary **not** shown: as-requested `VERDICT: FAIL`, cursor-only `VERDICT: PASS` | observed (OK3572-C, 2026-12-14) |

Every run ended `RECOVER ok`, `RESTORE ok`, `VERDICT plane_commit: DONE`, exit 0 (observed
(OK3572-C, 2026-12-14)). The cursor verdict lines quoted from the logs:

```text
k1   TEST_ONLY ok      COMMIT ok      VERDICT plane_commit: DONE
k4   TEST_ONLY ok      COMMIT ok      VERDICT plane_commit: DONE
k5   TEST_ONLY ok      COMMIT ok      VERDICT plane_commit: DONE
k6   TEST_ONLY ok      COMMIT ok      VERDICT plane_commit: DONE
k7   TEST_ONLY EINVAL  COMMIT EINVAL  VERDICT plane_commit: DONE
k8   TEST_ONLY ERANGE  COMMIT ERANGE  VERDICT plane_commit: DONE
k9   TEST_ONLY ERANGE  COMMIT ERANGE  VERDICT plane_commit: DONE
k10  TEST_ONLY ok      COMMIT ok      VERDICT plane_commit: DONE
k11b TEST_ONLY ok      COMMIT ok      VERDICT plane_commit: DONE
```

The k6 camera check (KVM levels):

```text
PASS  77-tl            measured (221.0,  0.0, 18.0) expected (222.0,  0.0, 15.0) distance    3.2 tol  40.0
PASS  77-tr            measured ( 29.0,255.0, 21.0) expected ( 30.0,255.0, 20.0) distance    1.4 tol  40.0
PASS  77-bl            measured ( 19.0,  0.0,230.0) expected ( 18.0,  1.0,230.0) distance    1.4 tol  40.0
PASS  77-br            measured (235.0,235.0,235.0) expected (235.0,235.0,235.0) distance    0.0 tol  40.0
PASS  outside-right    measured ( 16.0, 16.0, 16.0) expected ( 16.0, 16.0, 16.0) distance    0.0 tol  40.0
PASS  outside-below    measured ( 16.0, 16.0, 16.0) expected ( 16.0, 16.0, 16.0) distance    0.0 tol  40.0
PASS  outside-left     measured ( 16.0, 16.0, 16.0) expected ( 16.0, 16.0, 16.0) distance    0.0 tol  40.0
PASS  outside-above    measured ( 16.0, 16.0, 16.0) expected ( 16.0, 16.0, 16.0) distance    0.0 tol  40.0
VERDICT: PASS
```

(observed (OK3572-C, 2026-12-14).) Files per run: `kN-*.txt`, `kN-*-dmesg.txt`, and for the
pictures [`k1-cursor-64-origin-2.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/k1-cursor-64-origin-2.jpg)
with [`k1-cursor-64-origin-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/k1-cursor-64-origin-camera-check.txt),
[`k4-cursor-64-offedge-2.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/k4-cursor-64-offedge-2.jpg) with
[`k4-cursor-64-offedge-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/k4-cursor-64-offedge-camera-check.txt),
[`k5-cursor-64-negative-2.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/k5-cursor-64-negative-2.jpg) with
[`k5-cursor-64-negative-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/k5-cursor-64-negative-camera-check.txt),
[`k6-cursor-256-middle-2.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/k6-cursor-256-middle-2.jpg) with
[`k6-cursor-256-middle-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/k6-cursor-256-middle-camera-check.txt),
[`k11b-cursor-below-primary-1.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/k11b-cursor-below-primary-1.jpg) with
[`k11b-cursor-below-primary-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/k11b-cursor-below-primary-camera-check.txt).

Reading against the predictions of
[`rk3572-vop2-afbc-cursor-source-2026-12-14.md`](rk3572-vop2-afbc-cursor-source-2026-12-14.md)
(its table, rows 8 to 13 and 7): positions inside, partly off the right and bottom, and at negative
X/Y are accepted and clipped; a wholly invisible cursor is accepted with the `is invisible` error;
257 is refused with the `max input: 256x256` error; 2x up and 2x down are refused with `ERANGE` and
no driver line; all as predicted (observed (OK3572-C, 2026-12-14); predictions read from source
there). The cursor-below-primary row predicted `Cursor must at the top layer` and "cursor blend not
programmed"; the board printed that error, and the picture showed the cursor while the primary
plane it was asked to go under did not appear at all (observed (OK3572-C, 2026-12-14)). Why
the primary vanishes is not known (not measured; the alpha setup returning early is a guess,
inferred).

**k11a and k6a.** The first cursor-below-primary run (k11a, cursor at 832,412) printed the same
answers and the same `Cursor must at the top layer` line, but its stills looked like k6's last
frame and could be stale, so k11b repeated it at another position; k11a has a log only
([`k11a-cursor-below-primary.txt`](rk3572-vop2-afbc-cursor-2026-12-14/k11a-cursor-below-primary.txt)).
The first 256x256 attempt (k6a) was started during an outage of this task machine's forwarding to
the board (ssh, KVM and serial all timed out from about 19:35Z to 19:56Z); no output came back, and
the kernel log later shows one 10 s VP0 enable and disable at kernel time 1769 s with no error
line, most likely that attempt
([`k6a-cursor-256-attempt-outage.txt`](rk3572-vop2-afbc-cursor-2026-12-14/k6a-cursor-256-attempt-outage.txt))
(observed (OK3572-C, 2026-12-14); "most likely" is inferred). The board did not reboot (uptime 43
min at 19:57Z) and was not touched from the serial console (only its status was read).
`k5-cursor-64-negative-dmesg.txt` was rebuilt from a later full `dmesg` for the same reason; it
says so in its first lines.

## 6. Kernel log before and after

Every run has its before/after file (`*-dmesg.txt`). Over the whole session the new kernel lines
are: mode set and disable lines for VP0 and VP1 (one pair per committed run), the two `Invalid
source: 257x257` errors (k7), the two `Cursor0 is invisible` errors (k10), and one `Cursor must at
the top layer` per k11 run. No `afbc` line, no `Cluster1 should not be enabled` line (count 0 in the
whole log after every run), no other `*ERROR*` (observed (OK3572-C, 2026-12-14)).

## 7. Board state afterwards

- Weston: `DISPLAY-GUARD restored init.d/S49weston active`, exit 0 at 19:59:42Z; `pidof weston`
  printed `1978`, `pidof weston weston-keyboard weston-desktop-shell` three PIDs; debugfs `clients`
  lists `weston` with master `y`; VP0 and VP1 active with Esmart0 and Esmart1
  ([`guard-restore.txt`](rk3572-vop2-afbc-cursor-2026-12-14/guard-restore.txt),
  [`system-after.txt`](rk3572-vop2-afbc-cursor-2026-12-14/system-after.txt)) (observed (OK3572-C,
  2026-12-14)). The image has no `systemctl`; `pidof` is the check.
- Final KVM still: the Weston desktop with the black side bars,
  [`weston-after-2.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/weston-after-2.jpg), judged against the
  sanity file of the earlier session
  ([`expect-weston-desktop.json`](rk3572-vop2-afbc-cursor-2026-12-14/expect-weston-desktop.json),
  copied):

  ```text
  --- weston-after-2.jpg
  PASS  desktop-centre   measured (129.8,121.8,119.8) expected (128.0,122.0,122.0) distance    2.8 tol  40.0
  PASS  left-bar         measured ( 16.0, 16.0, 16.0) expected ( 16.0, 16.0, 16.0) distance    0.0 tol  40.0
  PASS  right-bar        measured ( 16.0, 16.0, 16.0) expected ( 16.0, 16.0, 16.0) distance    0.0 tol  40.0
  VERDICT: PASS
  ```

  The as-found still [`weston-before.jpg`](rk3572-vop2-afbc-cursor-2026-12-14/weston-before.jpg)
  gives `VERDICT: PASS` against the same file
  ([`weston-camera-check.txt`](rk3572-vop2-afbc-cursor-2026-12-14/weston-camera-check.txt))
  (observed (OK3572-C, 2026-12-14)).
- Plane properties: [`props-after.txt`](rk3572-vop2-afbc-cursor-2026-12-14/props-after.txt) differs
  from [`props-before.txt`](rk3572-vop2-afbc-cursor-2026-12-14/props-before.txt) only in the frame
  buffer ids of planes 59 and 106 (Weston's new buffers, `fb Some(303)` → `Some(304)`) and the
  date line; `alpha`, `pixel blend mode`, `zpos`, `rotation` and every other value are the same
  (observed (OK3572-C, 2026-12-14)). Unlike the earlier session nothing set a blend mode.
- Kernel, boot: same `uname -v` and `/proc/cmdline` before and after, no reboot, drm.debug `0`
  throughout, connectors `connected` before and after (observed (OK3572-C, 2026-12-14)).
- `/tmp`: the session directory removed; `ls -la /tmp` shows `.rkaiq_3A`, `dbus`, `fontconfig`,
  `lighttpd`, `resolv.conf` as before; no tool process left (observed (OK3572-C, 2026-12-14)).
- Nothing written to DRM, udev, seat or boot configuration; the eMMC was only read (one `grep -a`
  of the `boot` partition, §3.3); no power cycle, no serial console input (observed (OK3572-C,
  2026-12-14), the commands of this session).

## 8. Not measured, with reasons

- A request with AFBC on both Clusters **and** the cursor (five planes with AFBC): `afbc_probe`
  refuses cursor planes and `plane_commit` writes no AFBC (read from source, both headers).
- `afbc_probe --preset five-planes` on this board: the preset needs five non-cursor planes, CRTC 94
  has four (observed (OK3572-C, 2026-12-14) usage error, §4).
- AFBC formats other than XR24 on screen (AR24, XB24, AB24 listed and encodable), sizes that are
  not whole superblocks, and AFBC 16x16 (not listed, refused at ADDFB2 by the earlier session).
- The Rockchip `0x0b` modifiers: the encoder does not build them.
- SPLIT 32x8 pairs: listed, but the encoder refuses SPLIT (read from source, `afbc_probe.rs`).
- The quirk warning itself: the kernel image has no such text (§3.3), so no ordering of runs can
  make it appear on this image; what the hardware does on Cluster1-first AFBC on other kernels is
  not known.
- An AFBC picture on DSI (VP1): no KVM on that output; q3 is log only.
- Cursor formats other than AR24 on screen, cursor `alpha` and blend modes, cursor rotation, and
  Cursor1 (124) on VP1.
- Cursor sizes between 64 and 256 other than 128 (f5) and 256 (k6), and fewer than 4 visible pixels
  (the `min size is 4x4` error of the source page).
- Why the primary is not shown when the cursor is below it (k11b), and whether other planes behave
  the same under the cursor.
- The subblock order inside an AFBC superblock: the encoder's uncompressed superblocks with one
  colour per superblock make the picture independent of it.

## Rows for platform-capabilities (RK3572)

Ready to copy into the RK3572 section of [`platform-capabilities.md`](platform-capabilities.md) by
the follow-up item; each row cites this page.

| Capability | Value on OK3572-C (Forlinx 6.12.58) | Tag |
|---|---|---|
| Real AFBC scanout | Cluster0 149: XR24 AFBC 32x8 plain, SPARSE, YTR, SPARSE+YTR and CBR, CPU-encoded, committed and shown correctly (KVM `VERDICT: PASS` each); Cluster1 167 SPARSE likewise | observed (OK3572-C, 2026-12-14) ([page](rk3572-vop2-afbc-cursor-2026-12-14.md) §2, §3) |
| Two Clusters with AFBC in one request | TEST_ONLY ok, commit ok, both shown (`VERDICT: PASS`) | observed (OK3572-C, 2026-12-14) ([page](rk3572-vop2-afbc-cursor-2026-12-14.md) §3) |
| Cluster AFBC quirk | no warning in any order (Cluster1 alone first after VOP off on VP0 and VP1, both together); the board kernel has no `Cluster1 should not be enabled before Cluster0` text; Cluster1-first AFBC shown correctly | observed (OK3572-C, 2026-12-14) ([page](rk3572-vop2-afbc-cursor-2026-12-14.md) §3) |
| Planes per CRTC (commit) | 5 on CRTC 94 committed and shown: 59, 149, 167, 184 + Cursor0 77 (linear); 4 with AFBC on both Clusters committed and shown; `afbc_probe --preset five-planes` stops (4 non-cursor planes) | observed (OK3572-C, 2026-12-14) ([page](rk3572-vop2-afbc-cursor-2026-12-14.md) §4) |
| Cursor plane | AR24 1:1 at 64x64 and 256x256, clipped at the right/bottom edge and at negative X/Y, shown correctly; 257x257 `EINVAL` (`max input: 256x256`); wholly off-screen accepted with `is invisible` error | observed (OK3572-C, 2026-12-14) ([page](rk3572-vop2-afbc-cursor-2026-12-14.md) §5) |
| Cursor scaling | none: 2x up and 2x down refused with `ERANGE` at TEST_ONLY and commit | observed (OK3572-C, 2026-12-14) ([page](rk3572-vop2-afbc-cursor-2026-12-14.md) §5) |
| Cursor zpos | must be top: below the primary it is accepted, the kernel prints `Cursor must at the top layer`, and the primary is not shown | observed (OK3572-C, 2026-12-14) ([page](rk3572-vop2-afbc-cursor-2026-12-14.md) §5) |
