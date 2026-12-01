# SL1680 (Luna): DRM probe and scenarios A1-A6 on the board, 2026-12-01

**Scope.** SL1680 (Synaptics) is **not listed in SoW §5.4**. This page is non-milestone and counts toward **none of M1, M2 or M3**; it
says nothing about M1, M2 or M3. It ticks no item of the porting checklist and makes no backend decision. It is session B of plan #492,
after session A ([`sl1680-board-first-contact-2026-11-30.md`](sl1680-board-first-contact-2026-11-30.md), verdict
`STOP-RESTORE: documented`). It answers Q10 (probe), Q11 (A1-A6) and, as far as the tools report it, Q7 (fences, flip events) of
[`../sl1680-sow54-readiness.md`](../sl1680-sow54-readiness.md) §3, and fills in Q5/Q6 (plane formats, zpos and alpha ranges) left open by
session A.

Tags: **observed (2026-12-01, ssh)** or **observed (2026-12-01, KVM)**: printed by a tool on the board, or seen on the KVM, this session.
**inferred**: reasoned, not seen. **not measured**: nothing printed it. Host names, addresses, user names and the board's temporary
directory name are left out. No raw-log directory is committed; the lines below are quoted from the tool output.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Host UTC times | first ssh 16:24:46; deploy 16:40:21; probe 16:40:26; `docker stop keyhole` 16:40:42; runner 16:41:09-16:41:11; `combos` 16:41:40; `video-ui` 16:41:47-16:42:09; `docker start keyhole` 16:42:57; second stop/start 16:44:09-16:44:10; `/tmp` cleaned 16:45:15 | observed (2026-12-01, ssh) |
| Kernel | `uname -r` printed `6.12.11`; the tools' `KERNEL` line also printed `6.12.11` | observed (2026-12-01, ssh) |
| Build commit | `27bbf30` (`git rev-parse --short HEAD`), built on the host with `scripts/cross-aarch64.sh --locked -p composition-drm --example probe --example props --example pending_probe --example zpos_probe` and `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`; `file` printed `ELF 64-bit LSB executable, ARM aarch64, ... statically linked` for all five | observed (2026-12-01, host) |
| Deployed | the five binaries and `scripts/board-scenarios.sh` (unchanged) into one fresh `mktemp -d /tmp/...` directory; a two-line hook script there that appended `date` and its arguments to a file in the same directory | observed (2026-12-01, ssh) |
| Run as | the login user (groups include `video` and `docker`), not root. `sudo -n` used only for read-only debugfs (`/sys/kernel/debug/dri/0/{clients,state}`) and `dmesg`, as session A did | observed (2026-12-01, ssh) |
| Display client | container `keyhole` (Qt eglfs_kms, DRM master of `card0`), stopped with `docker stop keyhole` and started with `docker start keyhole`, exactly as session A documented. `scripts/display-guard.sh` was not used (its candidate list holds systemd display units, not this container) | observed (2026-12-01, ssh) |
| Configuration | no package installed, no boot, U-Boot, display, udev or seat configuration change, no boot-area write, no reboot, no module load. `tailscale` container and `keyhole-soak.service` untouched (the latter was already `inactive` at 16:24:46, before anything was stopped) | observed (2026-12-01, ssh) |
| `/tmp` after | the deploy directory removed; `ls /tmp` lists the same nine entries as at 16:24:46 | observed (2026-12-01, ssh) |
| KVM | three screenshots per state, last one used ([`../kvm-capture-compare.md`](../kvm-capture-compare.md)); all 1920x1080 | observed (2026-12-01, KVM) |

## SCENARIO lines

```
SCENARIO probe PASS
SCENARIO A1-master BLOCKED (two-planes needs a second RGB plane on CRTC 45; overlay 32 lists only YUV formats; planner refused before any commit; runner printed FAIL)
SCENARIO A1-lease BLOCKED (kernel lease created, lessee=1 objects=4; same planner refusal on the leased planes 40,32; runner printed FAIL)
SCENARIO A2 BLOCKED (rotate uses the same two-RGB-layer frame; frame 0 refused by the planner, 0 of 600 presented; runner printed FAIL)
SCENARIO A3 BLOCKED (no first commit to signal: the TERM and KILL runs and both restarts refused by the planner as in A1; runner printed FAIL)
SCENARIO A4 BLOCKED (kernel lease created, but revoke's rotation refused by the planner before the revoke; runner printed FAIL)
SCENARIO A5 BLOCKED (connector has 5 modes and TEST_ONLY accepted 1920x1080@50, but the modeset-before frame was refused by the planner; runner printed FAIL)
SCENARIO A6 BLOCKED (recovery-before frame refused by the planner; no loss was made; runner printed FAIL)
SCENARIO Q7-fences PASS (IN_FENCE_FD on planes 32/37/40 and OUT_FENCE_PTR on CRTCs 45/46 present; presence only)
SCENARIO Q7-flip-events PASS (video-ui: 121 commits, 121 latched, 120 released, 0 dropped, 0 order violations)
SCENARIO Q7-pending_probe BLOCKED (tool needs an XR24 overlay; overlay 32 has none, plane 40 is Primary; refused before any commit)
SCENARIO Q7-fence-signalling NOT-RUN (no tool in the repository attaches IN_FENCE_FD or reads OUT_FENCE_PTR on a real commit with these buffers)
```

All of them observed (2026-12-01, ssh). Why A1-A6 are written as BLOCKED although the runner printed `FAIL`: every harness run stopped at the
engine's planner (`validate: Plan(NoPlane { layer: 1, ... })`) before the first commit, so no row's behaviour (latching, stop/restart,
revoke, modeset, recovery) was exercised. The refusal is the engine planning correctly against what the driver offers (the `combos` run
below marks the same refusal `as_expected=true`); it is not a driver failure and not an engine failure seen on this board (inferred). The
runner's own lines are quoted verbatim below so the classification can be checked.

## Probe (Q10) and plane properties (Q5, Q6)

`probe /dev/dri/card0` (exit 0), verbatim:

```
device /dev/dri/card0, driver synaptics
output 0: crtc 45 1920x1080 @ 60.000 Hz
plane 40 Primary: outputs 0b1, zpos 0..=2, plane alpha true, blend [premultiplied], scaling not claimed
  formats (4): XR24 AR24 XB24 AB24
plane 32 Overlay: outputs 0b1, zpos 0..=2, plane alpha true, blend [premultiplied], scaling not claimed
  formats (6): NV12 NV21 UYVY VYUY YUYV YVYU
plane 37 Primary: outputs 0b0, zpos 0..=2, plane alpha false, blend [premultiplied], scaling not claimed
  formats (6): XR24 AR24 XB24 AB24 NV12 NV21
KEPT output=0 crtc=45 primary=40 overlay=32 cursor=- dropped_reachable=-
```

From `probe --raw` and `props` (observed (2026-12-01, ssh)):

| Item | Value |
| --- | --- |
| Driver | `synaptics` version 1.0.0, "Synaptics DRM Display Driver" |
| Client caps | universal planes true, atomic true |
| Driver caps | addfb2 modifiers 1, dumb buffers 1, dumb prefer shadow 0, cursor 64x64, async page flip 1, atomic async page flip 1 |
| Resources | 2 connectors, 2 CRTCs, 2 encoders, 3 planes (no cursor plane) |
| Connectors | 47 HDMI-A, Connected, encoder 48 → CRTC 45 only; 49 DSI, Disconnected, encoder 50 → CRTC 46 only |
| HDMI modes | 5: 1920x1080@60 (twice), 1920x1080@50, 1280x720@60 (twice) |
| CRTC 45 | active 1920x1080@60; properties ACTIVE, MODE_ID, OUT_FENCE_PTR, VRR_ENABLED (0) |
| CRTC 46 | inactive; same properties |
| Plane 40 (debugfs `PLANE_GFX1`) | Primary, possible_crtcs 0b1 (CRTC 45), IN_FORMATS XR24/AR24/XB24/AB24, all modifier 0x0 (linear) |
| Plane 32 (`PLANE_MAIN`) | Overlay, possible_crtcs 0b1 (CRTC 45), IN_FORMATS NV12/NV21/UYVY/VYUY/YUYV/YVYU, modifier 0x0; **no RGB format** |
| Plane 37 (`PLANE_PIP`) | Primary, possible_crtcs 0b10 (CRTC 46, the DSI CRTC), IN_FORMATS XR24/AR24/XB24/AB24/NV12/NV21, modifier 0x0 |
| zpos (Q6) | mutable range 0..=2 on all three planes (not immutable) |
| alpha (Q6) | mutable range 0..=8191 (13 bit) on planes 32 and 40; plane 37 has no `alpha` property |
| Blend | the engine reads `blend [premultiplied]` (mask 2) on all three; no `pixel blend mode` property is listed by `probe --raw` (inferred: the engine's default) |
| Other plane props | `mute` (mutable boolean) on planes 32 and 40; `IN_FENCE_FD` on all three; no `rotation` property listed by `probe --raw` |
| Values found before any run (16:40:26) | plane 32 zpos 2, alpha 4095; plane 37 zpos 1; plane 40 zpos 0, alpha 8191 |

Consequence for the scenarios (inferred): on the HDMI output the engine has exactly one RGB plane (40) and one YUV-only plane (32).
Every frame of `two-planes`, `rotate`, `revoke`, `modeset` and `recovery` has two RGB layers, so it cannot be mapped. Plane 37, the only
other RGB plane, reaches only CRTC 46 (DSI, disconnected).

`zpos_probe` (exit 0), verbatim:

```
ZPOS case=distinct result=skipped reason=1 plane(s) with mutable zpos on CRTC 0, need 2
ZPOS case=equal result=skipped reason=1 plane(s) with mutable zpos on CRTC 0, need 2
VERDICT zpos_probe: DONE
```

(The tool counts plane 32 out because it can only fill planes with XRGB8888/ARGB8888, inferred from its header; so the zpos questions
were not answered by it. `video-ui` below did commit plane 40 above plane 32 by zpos.)

## Runner A1-A6

Command on the board (after `docker stop keyhole`):

```
sh ./board-scenarios.sh --out OUT --seconds 12 --hold 10 --trace --device /dev/dri/card0 --hook ./hook.sh ./drm-harness
```

Exit status 1. Summary lines, verbatim (observed (2026-12-01, ssh)):

```
A1 startup FAIL host_start=2026-12-01T16:41:09Z host_end=2026-12-01T16:41:09Z host_seconds=0
A2 steady-state FAIL host_start=2026-12-01T16:41:09Z host_end=2026-12-01T16:41:10Z host_seconds=1
A3 stop-restart FAIL host_start=2026-12-01T16:41:10Z host_end=2026-12-01T16:41:10Z host_seconds=0
A4 lease-loss FAIL host_start=2026-12-01T16:41:10Z host_end=2026-12-01T16:41:10Z host_seconds=0
A5 modeset FAIL host_start=2026-12-01T16:41:10Z host_end=2026-12-01T16:41:11Z host_seconds=1
A6 display-recovery FAIL host_start=2026-12-01T16:41:11Z host_end=2026-12-01T16:41:11Z host_seconds=0
RUNNER-EXIT=1
```

Per row, the harness `VERDICT` lines from the `result.txt` files, verbatim:

| Row | Harness verdict | Other lines |
| --- | --- | --- |
| A1 master | `VERDICT two-planes FAIL validate: Plan(NoPlane { layer: 1, reasons: OUTPUT \| FORMAT \| IN_USE })` | `commits=0 latched=0` |
| A1 kernel-lease | `VERDICT two-planes FAIL validate: Plan(NoPlane { layer: 1, reasons: FORMAT \| IN_USE })` | `lease route=kernel device=/dev/dri/card0 lessee=1 connector=47 connector_name=HDMI-A-1 crtc=45 primary=40 overlays=32 objects=4`; `lease_check leased_planes=40,32 engine_planes=40,32 not_leased=- leased_not_seen=- outputs=1` |
| A2 | `VERDICT rotate FAIL frame 0: validate: Plan(NoPlane { layer: 1, reasons: OUTPUT \| FORMAT \| IN_USE }); 0 of 600 frames presented` | `frames=600 presented=0 dropped=0 releases=0 order_violations=0` |
| A3 | the TERM and KILL runs and both restarts: `VERDICT two-planes FAIL validate: Plan(NoPlane { layer: 1, reasons: OUTPUT \| FORMAT \| IN_USE })` | `failed: TERM: no commit before the signal`, `failed: KILL: no commit before the signal` |
| A4 | `VERDICT revoke FAIL validate: Plan(NoPlane { layer: 1, reasons: FORMAT \| IN_USE })` | the kernel lease was created as in A1 (`lessee=1 ... objects=4`); `lease_revoked=0`, no `revoke_result` record |
| A5 | `VERDICT modeset FAIL modeset-before: frame 0: validate: Plan(NoPlane { layer: 1, reasons: OUTPUT \| FORMAT \| IN_USE })` | `modes=5 1920x1080@60 1920x1080@60 1920x1080@50 1280x720@60 1280x720@60`; `mode_candidate index=2 mode=1920x1080@50 name=1920x1080 test_only=ok`; `restored=-` (nothing was switched) |
| A6 | `VERDICT recovery FAIL recovery-before: frame 0: validate: Plan(NoPlane { layer: 1, reasons: OUTPUT \| FORMAT \| IN_USE })` | no loss made, no `recovery_result` record |

With `--trace`, every run's trace parsed (`trace lines=2 failed=0`; `trace-check`: `hdr 1`, `validate 1`, `commit 0`, everything else 0),
so the trace layer agrees with the records on this driver as far as a refused frame goes (observed (2026-12-01, ssh)). The hook was
called for every phase within the same second as the row (16:41:09-16:41:11), so no picture was taken during the runner: nothing was
committed (observed (2026-12-01, ssh)). Hold durations: `--seconds 12` and A2 `--hold 10` (600 frames at an assumed 60 fps) were
requested; no hold took place.

Facts the rows still yielded (observed (2026-12-01, ssh)): a non-root member of `video` became DRM master of `card0` once `keyhole` was
stopped (`master=yes`); `DRM_IOCTL_MODE_CREATE_LEASE` of HDMI-A-1 with CRTC 45 and planes 40 and 32 succeeded twice (A1, A4); a
TEST_ONLY modeset to 1920x1080@50 was accepted (A5). Lease revocation, a real mode switch, stop/restart and display loss were **not
measured**.

## Supplementary harness runs (not rows of A1-A6)

To get one real two-plane commit on this driver, two other scenarios of the same harness binary were run, by hand, with `--trace`.

`drm-harness --device /dev/dri/card0 combos` (TEST_ONLY only, nothing shown; exit 0), verbatim extracts:

```
combo name=1-layer-full layers=1 expect=accept planner=accept planner_planes=40 validate_us=68 test_only=accept planes=40 assigned=1 layer0=plane:40,zpos:0,dst:0,0,1920x1080 as_expected=true
combo name=2-layers layers=2 expect=any planner=refuse planner_reason="NoPlane { layer: 1, reasons: OUTPUT | FORMAT | IN_USE }" test_only=not-run as_expected=true
combo name=nv12 layers=2 expect=any planner=accept planner_planes=40,32 validate_us=178 test_only=accept planes=40,32 assigned=2 layer0=plane:40,zpos:0,dst:0,0,1920x1080 layer1=plane:32,zpos:1,dst:960,540,480x270 as_expected=true
combo name=nv12-upscale-2x layers=2 expect=any planner=refuse planner_reason="NoPlane { layer: 1, reasons: OUTPUT | FORMAT | SCALING }" test_only=not-run as_expected=true
combos_result combos=16 accepted=4 planner_refused=12 test_only_refused=0 errors=0 planes_on_output=2
VERDICT combos PASS 4 accepted, 12 refused by the planner, 0 refused by TEST_ONLY, nothing committed
```

Its RG16 case printed `alloc name=unsupported-format format=RG16 result=register-only error="create dumb buffer: Invalid argument (os
error 22)"`, and `dmesg` then held `[drm:syna_fb_create [syna_drm]] *ERROR* pixel format not supported (format = 909199186)`
(909199186 is the fourcc `RG16`) (observed (2026-12-01, ssh)). Scaling is not claimed on any plane, so every scaled case is refused
by the planner; the hardware's scaler is not exercised by this tool (inferred).

`drm-harness --device /dev/dri/card0 --seconds 20 --trace FILE video-ui` (exit 0), verbatim extracts:

```
video_setup yuv_planes=32 video_buffers=3,4,5 video_size=960x540
candidate name=video-ui layers=3 result=refuse error="Plan(NoPlane { layer: 2, reasons: OUTPUT | IN_USE })"
candidate name=video-ui-no-background layers=2 result=accept planes=32,40
assign step=video-ui-hold layer=0 buffer=3 plane=32 kind=overlay zpos=0 alpha=0xffff blend=Opaque src=0,0,960x540 dst=480,270,960x540
assign step=video-ui-hold layer=1 buffer=2 plane=40 kind=primary zpos=1 alpha=0xffff blend=Premultiplied src=0,0,1920x1080 dst=0,0,1920x1080
hold step=video-ui-hold seconds=20
video_result case=Committed arrangement=video-ui-no-background frames=121 presented=121 video_plane=32 video_plane_kind=overlay ui_plane=40 ui_released=0 video_released=0,0,0 order_violations=0
resources scenario=video-ui wall_ms=22029 cpu_user_ms=10 cpu_sys_ms=20 cpu_pct=0.1 rss_kib=1032 peak_rss_kib=1032
VERDICT video-ui PASS 121 NV12 frames on overlay plane 32 under the ARGB UI on plane 40 (video-ui-no-background)
trace lines=608 failed=0
```

`trace-check` of that trace: `lines 608`, `check 122`, `validate 123`, `commit 121`, `commit_ok 121`, `commit_err 0`, `latched 121`,
`released 120`, `dropped 0`, `latch_timeout 0`, `device_lost 0` (observed (2026-12-01, ssh)). So: the NV12 overlay (plane 32) under the
primary (plane 40) with zpos 0/1, i.e. the Primary **above** the Overlay, was committed and latched 121 times on this driver (observed
(2026-12-01, ssh)).

KVM during the 20 s hold (16:41:51 onwards; three screenshots, last used) (observed (2026-12-01, KVM)): a light grey bar across the top,
a dark grey bar across the bottom, black between them, a large red rectangle in the middle (about x 480-1440, y 270-810 of 1920x1080, the
`dst=480,270,960x540` of the video layer) and a yellow square over its upper-left corner. The first two of the three frames were black.
The harness's `expect` text names a blue background; the arrangement actually committed was `video-ui-no-background` (the 3-layer one
was refused), so black where the UI is transparent is what that arrangement shows (inferred). No `camera-check` was run on the frame
(the frame file stays in the KVM tool's store; not committed).

## Q7: fences and flip events

| Item | Result | Tag |
| --- | --- | --- |
| Fence properties | `drm-harness fence-caps`: `plane 32: IN_FENCE_FD yes`, `plane 37: IN_FENCE_FD yes`, `plane 40: IN_FENCE_FD yes`, `crtc 45: OUT_FENCE_PTR yes`, `crtc 46: OUT_FENCE_PTR yes` | observed (2026-12-01, ssh) |
| Atomic | client cap atomic true; every commit of `video-ui` was an atomic commit with flip event (`commit_ok 121`, `latched 121`) | observed (2026-12-01, ssh) |
| Flip-event timing | `video-ui` per-frame `latency_us` (submit to latch event), 121 frames: min 11038 (frame 0), median 16618, mean 16559, max 16704; none above 20000. One frame period at 60 Hz is 16667 us (inferred: the engine waits for each event before the next submission, so the latency tracks the vblank period) | observed (2026-12-01, ssh) |
| Release order | `order_violations=0`, 120 releases for 121 frames (the last frame stays shown) | observed (2026-12-01, ssh) |
| `pending_probe --plane 32 --flips 60` | `VERDICT pending_probe: FAIL plane 32 does not list XR24`, exit 2; `--plane 40`: `VERDICT pending_probe: FAIL plane 40 is Primary, not an overlay`, exit 2. Nothing committed | observed (2026-12-01, ssh) |
| Replace-before-flip, cursor-move | not measured (pending_probe refused; there is no cursor plane) | not measured |
| IN_FENCE_FD wait, OUT_FENCE_PTR signal time | not measured: no tool attached a fence on this board | not measured |
| Async page flip | driver caps report async page flip 1 and atomic async page flip 1; not exercised | observed (2026-12-01, ssh) caps only |

## Display client: stop, restore, confirmation

| Step | Output | Tag |
| --- | --- | --- |
| Before (16:24:46) | `docker ps`: `keyhole Up 11 minutes`; debugfs `clients`: `keyhole` tgid 301087 master `y` | observed (2026-12-01, ssh) |
| KVM before (16:2x, 3 frames, last used) | the keyhole application full screen: title bar, candidate list on the left with readable text entries (候補 1, 候補 21, 候補 20 with scores), a 3-D shaded map in the middle, a QR code in the right card | observed (2026-12-01, KVM) |
| Stop (16:40:42) | `docker stop keyhole` printed `keyhole`; `docker ps -a`: `keyhole Exited (1) Less than a second ago`; debugfs `clients`: header only, no client | observed (2026-12-01, ssh) |
| KVM after stop (16:40:4x) | the last application frame still on screen (the scanout keeps the last framebuffer, inferred) | observed (2026-12-01, KVM) |
| Restore (16:42:57) | `docker start keyhole` printed `keyhole`; 8 s later `docker ps`: `keyhole Up 8 seconds`; `docker inspect`: `running running=true started=2026-12-01T16:42:57...`; debugfs `clients`: `keyhole` tgid 303914 master `y` | observed (2026-12-01, ssh) |
| Second stop/start (16:44:09-16:44:10) | the same two commands again, to see whether the after-picture below changes on a clean start; `keyhole Up 25 seconds`, `running started=2026-12-01T16:44:10...`, debugfs `clients`: `keyhole` tgid 304160 master `y` | observed (2026-12-01, ssh) |
| Final check (16:45:15) | `docker inspect -f '{{.State.Status}}' keyhole` printed `running` (this is the `systemctl is-active` equivalent: the client is a container, not a unit); `docker ps`: `keyhole Up About a minute`, `tailscale Up 2 days`; `systemctl is-active docker` printed `active` (16:43:05); `systemctl is-active keyhole-soak.service` printed `inactive`, as before the session | observed (2026-12-01, ssh) |
| Application log | `docker logs --since 16:44:00` shows the app running: `MapboxGLMap: OpenGL renderer: PowerVR Rogue GE9920`, `qml: fps idle 60.0` lines | observed (2026-12-01, ssh) |
| KVM after (16:43:2x and 16:44:4x, three frames each, last used) | **the keyhole application is back, full screen**: same title bar, the analysis bar at 100 %, the right card "古墳候補を選んでね", buttons ↺ ↻ 北 立体 地図 and a map in red-relief style. It differs from the before-picture: the map style is red relief instead of grey shade, and the three candidate cards on the left show yellow, green, red and black blocks instead of text. Identical in both after-sets, i.e. also after a clean second start | observed (2026-12-01, KVM) |

Why the after-picture differs (inferred, not proven): `find ~/keyhole -newermt 12:00` (read only) lists `app/main.qml` and
`app/build/keyhole` with mtime **2026-12-01 16:30 UTC** and red-relief map tiles written from 16:28, i.e. the application was rebuilt on
the board by its owner's work during this session, after the before-pictures and before the restore. `docker start` started that new
build. The red-relief style matches the new tiles. Whether the candidate-card blocks are that build's intended look, an artefact of it,
or anything left by this session cannot be told from here; the harness's buffers were freed when it exited and no plane but 40 is on a
CRTC (debugfs `state` at 16:43:35: `PLANE_GFX1` on crtc-0 with fb 55, `PLANE_MAIN` and `PLANE_PIP` `crtc=(null)`). The owner should
look at it.

### Not left as found: plane property values

`props` at 16:43:4x, after the restore, printed plane 32 `zpos = 0`, `alpha = 8191`; plane 37 `zpos = 1`; plane 40 `zpos = 1`,
`alpha = 8191` (observed (2026-12-01, ssh)). Before the runs (16:40:26) they were plane 32 zpos 2 / alpha 4095, plane 40 zpos 0. The
`video-ui` commit set them and the harness does not restore property values of planes it has switched off (inferred). `keyhole` drives
only plane 40 and the screen shows it; the values affect only a client that enables plane 32 without setting zpos and alpha itself
(inferred). Restoring them would need another master client and a stop of `keyhole`; that was not done. They reset at the next boot
(inferred; no reboot was made).

## Kernel log

`sudo -n dmesg | grep -iE "drm|syna|vpp|lease"` after the runs (observed (2026-12-01, ssh)): the `syna_fb_create ... RG16` line above
(from `combos`), `[drm] HDMI connection state changed to : 1`, and a `WARNING: ... drm_atomic_helper_wait_for_vblanks ...` with
`syna_atomic_commit_tail+0x50/0x68 [syna_drm]` in its trace. The WARNING is about 3300 s of kernel time older than the `syna_fb_create`
line (210537 s against 213843 s), i.e. about 55 minutes before the runs and before this session's first ssh (inferred from the
timestamps); it is not from this session. No other DRM line.

## Answers for the readiness page

| Q | Answer from this session |
| --- | --- |
| Q5 | Plane types, possible_crtcs and format lists as in the table above; all linear-only (modifier 0x0) (observed (2026-12-01, ssh)) |
| Q6 | zpos mutable 0..=2 on all planes; alpha 0..=8191 on planes 32 and 40, none on 37; a commit with Primary at zpos 1 over Overlay at zpos 0 latched (observed (2026-12-01, ssh)) |
| Q7 | fence properties present; atomic flips with events latched at the frame period; fence waiting and signalling not measured (see table) |
| Q10 | probe PASS, driver `synaptics`, KEPT `primary=40 overlay=32 cursor=-` (observed (2026-12-01, ssh)) |
| Q11 | A1-A6 BLOCKED by the harness's two-RGB-layer frames against one RGB plane per HDMI CRTC; kernel lease creation and TEST_ONLY modeset work; one NV12-under-ARGB two-plane commit sequence (`video-ui`) PASS (observed (2026-12-01, ssh)) |

What would unblock A1-A6 here (inferred, not done; belongs to other items): harness scenarios whose second layer is NV12/YUYV when the
only overlay is YUV-only, or a run on a sink driven through CRTC 46 (planes 37 only, so still one plane). No code was changed in this
session.
