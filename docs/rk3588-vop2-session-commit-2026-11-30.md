# RK3588 VOP2 overlay commit session, NanoPC-T6 (2026-11-30): flip, latch and replace-before-flip (Q9)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Answers **Q9** of [`rk3588-backend-design.md`](rk3588-backend-design.md) section 7 (overlay flip and
`Latched` semantics; nothing had been committed on VOP2 before), and adds the visible result of
equal `zpos` that the [zpos session](rk3588-vop2-zpos-session-2026-11-28.md) left open (part of Q6).
The predictions written before the run are in
`rk3588-commit-session-predictions.md`; section 6 below fills
their last column. The steps followed [`rk3588-session-steps.md`](rk3588-session-steps.md) session 1
and the hygiene of [`rk-hvs-session-checklist.md`](rk-hvs-session-checklist.md). How the backend
turns flip events into `Latched` is in [`composition-drm-latch-path.md`](composition-drm-latch-path.md).

**Portability evidence.** This session never counts toward M1, M2 or M3.

Tags: **observed** = run on the board, with the date and the host UTC time from the tool's own
`DATE` line; **read from source** = read in the file named; **inferred** = reasoned, not measured.

## 1. Setup

| Item | Value | Tag |
|---|---|---|
| Board time | first ssh 01:13:34Z, last `rm` 01:18:29Z: about 5 minutes | observed 2026-11-30 01:13Z |
| Kernel (`uname -r`) | `6.18.55-current-rockchip64`, driver `rockchip` 1.0.0, `/dev/dri/card0` (the `probe` `driver` line) | observed 2026-11-30 01:13Z |
| Output | connector 84 (HDMI-A) connected, CRTC 81, 1920x1080@60Hz running; connector 87 disconnected, CRTC 82 inactive. Every tool ran on the running mode with no modeset | observed 2026-11-30 01:14Z |
| Planes | Primary 33 (CRTC 81 only, showed fbcon framebuffer 90), Primary 39 (CRTC 82 only), Overlays 45, 51, 57, 63, 69, 75 (both CRTCs). 33, 39, 45, 51 list 126 AFBC-modified formats; 57 to 75 list 21 linear formats. No Cursor-type plane. `driver cap async page flip: 0`, `atomic async page flip: 0` | observed 2026-11-30 01:13Z |
| Overlay used | plane **57** (linear `AR24`, listed for CRTC 81; an Esmart window by the class split of [`rk3588-vop2-session-rotation-2026-11-28.md`](rk3588-vop2-session-rotation-2026-11-28.md), inferred from its format list) | observed 2026-11-30 01:14Z |
| Tools | `probe`, `props`, `pending_probe`, `plane_commit`, `twoplane`, built with `scripts/cross-aarch64.sh --locked -p composition-drm --example ...` (static aarch64 musl) at commit `5c8ccd6`, copied with `display-guard.sh` into one new directory under the board's `/tmp` | observed 2026-11-30 01:13Z |
| Step wrapper | every board command ran under `timeout` (30 s for read-only and replace steps, 60 s for `--flips 60` and `twoplane`, 40 s for the 20 s `plane_commit` holds) | observed 2026-11-30 01:14Z |
| Display manager | no display manager unit is installed (`systemctl list-unit-files` lists no `display-manager`, `gdm`, `lightdm`, `sddm` or `weston` unit); `systemctl is-active` printed `inactive` for all five before and after. Every DRM-master step was bracketed by `display-guard.sh stop` / `restore`, which printed `DISPLAY-GUARD none` and exit 0 each time | observed 2026-11-30 01:18Z |
| Kernel log | `dmesg` had 181 lines before the first step and 181 after the last; no line was added during the session (so no `wait layer cfg done timeout`, `wait port_mux done timeout` or other VOP2 message) | observed 2026-11-30 01:18Z |
| Plane state found | `plane_commit` read plane 63 with `alpha 32768`, which no step of this session touched (left from earlier use, inferred); every other plane had alpha 65535. Left as found | observed 2026-11-30 01:16Z |

## 2. `pending_probe --flips 60` (overlay flip and latch counts)

Command: `pending_probe --device /dev/dri/card0 --plane 57 --flips 60` (overlay 960x540 at
480,270, 3 buffers). Output, with FLIP lines 5 to 59 shortened to the six slow ones:

```text
DATE 2026-11-30T01:14:43Z
KERNEL 6.18.55-current-rockchip64
DEVICE /dev/dri/card0
DRIVER rockchip version 1.0.0
MODE 1920x1080@60Hz connector 84 crtc 81 (running mode, no modeset)
START crtc_active=1 overlay=57 primary=33 primary_fb=90 fresh_primary=0
OVERLAY size=960x540 dst=480,270 buffers=3
SETUP commit=ok
SETUP events=1
FLIP n=1 fb=95 commit=ok seq=28595790 ts_us=478252589025 vblank_before=28595789 vblank_after=28595790 submit_to_event_us=16595 errno=0 return_us=36
FLIP n=2 fb=96 commit=ok seq=28595791 ts_us=478252605690 vblank_before=28595790 vblank_after=28595791 submit_to_event_us=16620 errno=0 return_us=37
FLIP n=3 fb=94 commit=ok seq=28595793 ts_us=478252639021 vblank_before=28595791 vblank_after=28595793 submit_to_event_us=33276 errno=0 return_us=16675
FLIP n=4 fb=95 commit=ok seq=28595794 ts_us=478252655686 vblank_before=28595793 vblank_after=28595794 submit_to_event_us=16622 errno=0 return_us=35
...
FLIP n=15 fb=94 commit=ok seq=28595806 ts_us=478252855678 vblank_before=28595804 vblank_after=28595806 submit_to_event_us=33269 errno=0 return_us=16677
FLIP n=26 fb=96 commit=ok seq=28595818 ts_us=478253055670 vblank_before=28595816 vblank_after=28595818 submit_to_event_us=33262 errno=0 return_us=16684
FLIP n=37 fb=95 commit=ok seq=28595830 ts_us=478253255662 vblank_before=28595828 vblank_after=28595830 submit_to_event_us=33269 errno=0 return_us=16678
FLIP n=48 fb=94 commit=ok seq=28595842 ts_us=478253455654 vblank_before=28595840 vblank_after=28595842 submit_to_event_us=33265 errno=0 return_us=16677
FLIP n=60 fb=94 commit=ok seq=28595855 ts_us=478253672312 vblank_before=28595853 vblank_after=28595855 submit_to_event_us=33267 errno=0 return_us=16676
SUMMARY flips: submitted=60 events=60 missed=0 mean_interval_us=18360 seq_gaps=6
RESTORE ok
VERDICT pending_probe: DONE
```

Judge, `python3 -I scripts/pending-probe-expect.py LOG --expect-flips 60` (exit 0):

```text
PENDING commits=60 flips=60 latched=60 missed=0
EXPECT ok
```

Summary of the 60 `FLIP` lines (counted on the host from the log):

| Measure | Value | Tag |
|---|---|---|
| Commits accepted / events / missed | 60 / 60 / 0; every `FLIP` line has `commit=ok errno=0` and a `seq` | observed 2026-11-30 01:14Z |
| `submit_to_event_us` | 54 flips between 16540 and 16646 (one frame at 60 Hz); 6 flips (n = 3, 15, 26, 37, 48, 60) at 33262 to 33276 (two frames) | observed 2026-11-30 01:14Z |
| `seq` | rises by 1 per flip, except by 2 on exactly those six flips (`seq_gaps=6`); `vblank_after - vblank_before` is 1, or 2 on the same six | observed 2026-11-30 01:14Z |
| `return_us` (nonblocking commit ioctl) | 32 to 51 µs on 54 flips; **16675 to 16684 µs on the same six flips**: those nonblocking ioctls blocked for one frame before they returned `ok` | observed 2026-11-30 01:14Z |
| Period of the slow flips | event timestamps of consecutive slow flips are 216657, 199992, 200000, 199992 and 216658 µs apart: about every 200 ms | observed 2026-11-30 01:14Z |

Reading:

- Each accepted overlay commit got exactly one flip event, and none was lost or doubled. In the
  backend, each event that finds a pending submission becomes one `Latched`
  ([`composition-drm-latch-path.md`](composition-drm-latch-path.md) section 3, read from source).
  So on this board one overlay commit maps to one `Latched` (inferred from the 60/60 counts).
- The six slow flips are not missed flips. In each one the commit ioctl itself waited one frame,
  and then the event came one frame after that. A nonblocking atomic commit that waits a frame
  inside the ioctl is not what the predictions expected (F9). The 200 ms period (observed 2026-11-30) matches the
  default blink period of the fbcon text cursor. Primary 33 was showing the fbcon framebuffer, so
  a periodic fbdev or console update holding the CRTC or its locks is a plausible cause. This is
  **inferred only**: no trace was taken, and the cause is open. A backend would see a ~16.7 ms
  stall inside `present()` about every 200 ms (observed 2026-11-30) while fbcon owns the primary's framebuffer.

## 3. Replace before the flip event

### 3.1 `--replace`, three samples

Command: `pending_probe --device /dev/dri/card0 --plane 57 --replace`, three times in a row. First
sample in full:

```text
DATE 2026-11-30T01:15:27Z
KERNEL 6.18.55-current-rockchip64
DEVICE /dev/dri/card0
DRIVER rockchip version 1.0.0
MODE 1920x1080@60Hz connector 84 crtc 81 (running mode, no modeset)
START crtc_active=1 overlay=57 primary=33 primary_fb=90 fresh_primary=0
OVERLAY size=960x540 dst=480,270 buffers=3
SETUP commit=ok
SETUP events=1
A commit=ok fb=95 errno=0 return_us=45
B_TEST_ONLY commit=ok fb=96 errno=0 return_us=23
B commit=EBUSY fb=96 errno=16 return_us=19
EVENT n=1 seq=28598442 ts_us=478296787220
VBLANK before=28598441 after=28598448
EVENTS arrived=1 expected=1 a_event=yes b_event=n/a
COUNTS a_events=1 b_events=n/a c_events=n/a extra_events=0
PLANE_FB plane=57 fb=95 shows=A
VERDICT replace_pending: refused errno=EBUSY
RESTORE ok
VERDICT pending_probe: DONE
```

| Sample | DATE | A | B_TEST_ONLY | B (errno, return_us) | EVENTS / COUNTS | PLANE_FB | Tag |
|---|---|---|---|---|---|---|---|
| 1 | 2026-11-30T01:15:27Z | ok, 45 µs | ok, 23 µs | `EBUSY` errno=16, 19 µs | `arrived=1 expected=1 a_event=yes b_event=n/a`; `a_events=1 b_events=n/a extra_events=0` | shows=A | observed 2026-11-30 01:15Z |
| 2 | 2026-11-30T01:15:27Z | ok, 46 µs | ok, 22 µs | `EBUSY` errno=16, 19 µs | same | shows=A | observed 2026-11-30 01:15Z |
| 3 | 2026-11-30T01:15:27Z | ok, 51 µs | ok, 23 µs | `EBUSY` errno=16, 21 µs | same | shows=A | observed 2026-11-30 01:15Z |

Judge, `python3 -I scripts/pending-probe-expect.py LOG --expect-replace ebusy`, once per sample
(exit 0 each):

```text
PENDING replace result=ebusy
EXPECT ok
PENDING replace result=ebusy
EXPECT ok
PENDING replace result=ebusy
EXPECT ok
```

Result: a second nonblocking commit sent before the pending overlay commit has flipped is
**refused with `EBUSY` (errno 16) within about 20 µs** (observed 2026-11-30). A is not replaced and still flips (one
event, the plane keeps A's framebuffer), in all three samples (observed 2026-11-30 01:15Z). The
`TEST_ONLY | NONBLOCK` check of the same B is **accepted** while A is pending. This settles the
B_TEST_ONLY question that `rk3588-commit-session-predictions.md`
row R2 left for this session: on VOP2 a TEST_ONLY pass does not mean the real nonblocking commit
will be taken while another one is pending. The usage example in `pending_probe.rs` and the
example row in `composition-drm-latch-path.md` print `B_TEST_ONLY commit=EBUSY`, which is not what
VOP2 does (observed 2026-11-30 01:15Z).

### 3.2 `--replace-blocking`

```text
DATE 2026-11-30T01:15:28Z
A commit=ok fb=94 errno=0 return_us=47
B commit=ok fb=95 errno=0 return_us=33196
EVENT n=1 seq=28598477 ts_us=478297370530
EVENT n=2 seq=28598478 ts_us=478297387196
VBLANK before=28598476 after=28598484
EVENTS arrived=2 expected=2 a_event=yes b_event=yes
COUNTS a_events=1 b_events=1 c_events=n/a extra_events=0
PLANE_FB plane=57 fb=95 shows=B
VERDICT replace_pending_blocking: accepted
RESTORE ok
VERDICT pending_probe: DONE
```

(The `KERNEL` to `SETUP events=1` lines are the same as in 3.1.) A blocking B is accepted, but it
**blocks for 33196 µs (two frames)** (observed 2026-11-30). Then A's and B's events come one frame apart (`seq`
28598477, 28598478; timestamps 16666 µs apart) (observed 2026-11-30), so both commits were shown in order. This is a
wait, not a replacement (observed 2026-11-30 01:15Z).

Judge on this log: `pending-probe-expect.py` does not parse the `replace_pending_blocking` verdict,
so it printed the following and exited non-zero. That is a limit of the judge (already noted in the
predictions doc), not a failed run:

```text
PENDING replace result=accepted
PENDING truncated=yes (no VERDICT line)
```

### 3.3 `--cursor-move`

```text
DATE 2026-11-30T01:15:28Z
OVERLAY size=960x540 dst=480,270 buffers=3
CURSOR plane=none
VERDICT cursor_move_pending: skipped (no cursor plane with ARGB8888)
VERDICT pending_probe: DONE
```

VOP2 exposes no Cursor-type plane on CRTC 81, so this case cannot be run on this board and no
commit C was sent (observed 2026-11-30 01:15Z). `pending-probe-expect.py` printed nothing for this
log and exited 0.

## 4. Real overlay commit with KVM pictures

The pictures were HDMI captures from the board's KVM (1920x1080 JPEG, edge to edge), judged with
`scripts/twoplane-expect.py LOG --out DIR --panel full` and
`python3 -I scripts/camera-check.py PICTURE DIR/expect-commit.json --panel full --rotation 0`. The
pictures stay out of git: the console that shows outside the runs prints device identifiers.

### 4.1 Distinct `zpos`: primary 33 at 0, overlay 57 at 1

```text
DATE 2026-11-30T01:16:13Z
LAYER plane=33 format=XR24 src=1920x1080 dst=0,0,1920x1080 zpos=0 rotation=none alpha=none pattern=quadrants
LAYER plane=57 format=AR24 src=640x360 dst=100,80,640x360 zpos=1 rotation=none alpha=none pattern=quadrants
TEST_ONLY ok
COMMIT ok
HOLD ms=20000
STATE plane=33 fb=94 zpos=0 rotation=0x1 alpha=65535
STATE plane=57 fb=95 zpos=1 rotation=0x1 alpha=65535
CRTC active=1
RECOVER ok
RESTORE ok
VERDICT plane_commit: DONE
```

The first capture taken during the hold still showed the text console: the KVM had served an old
frame. A second capture a few seconds later, still inside the hold, showed the four primary
quadrants and the overlay's quadrants at 100,80 to 740,440 (observed 2026-11-30 01:16Z). The
`camera-check` verdict on that picture, at the default tolerance of 40:

```text
PASS  33-tr            measured ( 23.0,255.0,  6.0) expected (  0.0,255.0,  0.0) distance   23.8 tol  40.0
PASS  33-bl            measured (  1.0,  0.0,218.0) expected (  0.0,  0.0,255.0) distance   37.0 tol  40.0
PASS  33-br            measured (235.0,235.0,235.0) expected (255.0,255.0,255.0) distance   34.6 tol  40.0
FAIL  57-tl            measured (210.0,  0.0,  0.0) expected (255.0,  0.0,  0.0) distance   45.0 tol  40.0
PASS  57-tr            measured ( 23.0,255.0,  6.0) expected (  0.0,255.0,  0.0) distance   23.8 tol  40.0
PASS  57-bl            measured (  1.0,  0.0,218.0) expected (  0.0,  0.0,255.0) distance   37.0 tol  40.0
PASS  57-br            measured (235.0,235.0,235.0) expected (255.0,255.0,255.0) distance   34.6 tol  40.0
VERDICT: FAIL
```

The verdict as run is **FAIL**, on one region. The failing region is the overlay's top-left
quadrant: red overlay over the primary's red quadrant. It measured red 210 against 255. Every
full-scale channel in the picture measured low (white 235, blue 218, red 210), the same in the
primary's own quadrants. That pattern fits a capture with limited-range or compressed levels, not
a misplaced or missing overlay (inferred). The overlay itself is shown by 57-tr (green), 57-bl
(blue) and 57-br (white), which all sit inside the primary's red quadrant and all passed. A
diagnostic rerun of the judge with `twoplane-expect.py --tolerance 50` gave `VERDICT: PASS` on all
seven regions. That rerun is a diagnostic, not the verdict.

### 4.2 Equal `zpos`: primary 33 at 0, overlay 57 at 0 (the open part of Q6)

```text
DATE 2026-11-30T01:17:16Z
TEST_ONLY ok
COMMIT ok
HOLD ms=20000
STATE plane=33 fb=92 zpos=0 rotation=0x1 alpha=65535
STATE plane=57 fb=95 zpos=0 rotation=0x1 alpha=65535
CRTC active=1
RECOVER ok
RESTORE ok
VERDICT plane_commit: DONE
```

The real commit with both planes at `zpos` 0 is **accepted**, and the readback keeps both at 0
(observed 2026-11-30 01:17Z). With equal `zpos`, `plane_commit` printed `EXPECT` lines for the
primary only, so the as-run verdict covers the primary only:

```text
PASS  33-tr            measured ( 23.0,255.0,  6.0) expected (  0.0,255.0,  0.0) distance   23.8 tol  40.0
PASS  33-bl            measured (  1.0,  0.0,218.0) expected (  0.0,  0.0,255.0) distance   37.0 tol  40.0
PASS  33-br            measured (235.0,235.0,235.0) expected (255.0,255.0,255.0) distance   34.6 tol  40.0
VERDICT: PASS
```

Two captures during the hold, a few seconds apart, both showed **the overlay above the primary**.
They look the same as 4.1. Judged against the 4.1 expectation (overlay on top), they get the same
result as 4.1: six PASS and 57-tl FAIL at 45.0, for the same level reason (observed 2026-11-30
01:17Z). A control capture taken after the run showed the text console again, so the KVM frame did
refresh between the runs (observed 2026-11-30 01:18Z).

Reading: with equal `zpos`, the primary (lower plane id, Cluster) is below and overlay 57 (Esmart)
is above. That is the order the plane ids give: the DRM core normalises equal `zpos` by plane object id,
lowest at the bottom, and Rockchip turns normalisation on
([`rk3588-vop2-zpos-source.md`](rk3588-vop2-zpos-source.md) sections 1 and 2, read from source;
that the picture follows this rule is inferred). Only one pair
was tried. Whether the order follows plane id or window class cannot be told apart from this one
pair (inferred).

### 4.3 `twoplane`: did not run

```text
DATE 2026-11-30T01:18:21Z
PROFILE Generic
MODE 1920x1080@60.000Hz output 0 (crtc 81) of 1
VERDICT twoplane: FAIL no primary plane with a linear 32-bit RGB format: driver rockchip mode 1920x1080@60.000Hz
```

`twoplane` stopped before its first commit. The plane list it printed for primary 33 holds AFBC
modifiers only: no linear entry is kept, and the kernel lists none (observed 2026-11-30 01:18Z).
This is the RK Q1 format finding ([`rk3588-format-cap-finding.md`](rk3588-format-cap-finding.md))
showing up as a failed run: the composition-drm `Generic` profile cannot put a dumb (linear)
buffer on a Cluster primary. `plane_commit` and `pending_probe` could, because they give the
primary a linear dumb buffer through raw properties. So the committed/latched counts in this doc
come from `pending_probe` (section 2), not from `twoplane`. The run was not retried.

## 5. Q9 answer

| Q9 part | Answer | Tag |
|---|---|---|
| Does a real overlay commit flip on VOP2? | Yes. 60 of 60 nonblocking overlay commits on plane 57 were accepted, and each got exactly one flip event (`missed=0`). The picture shows the overlay where it was placed | observed 2026-11-30 01:14Z / 01:16Z |
| Latched semantics | One event per commit, so one `Latched` per accepted commit in the backend's mapping. The event comes one frame after the commit (16.5 to 16.7 ms), or two frames on the periodic slow flips | observed 2026-11-30 01:14Z; mapping read from source (`composition-drm-latch-path.md` section 3) |
| Nonblocking ioctl time | About 30 to 50 µs, except about every 200 ms when it blocks one frame (cause open; fbcon cursor blink suspected, inferred) | observed 2026-11-30 01:14Z |
| Can a pending commit be replaced (`replace_pending`)? | **No.** A second nonblocking commit before the flip gets `EBUSY` in about 20 µs. The pending commit keeps its event and its framebuffer. Three of three samples. This supports `replace_pending = false` for `Rk3588` | observed 2026-11-30 01:15Z |
| TEST_ONLY while pending | A `TEST_ONLY` of the same B is **accepted** while A is pending, so a TEST_ONLY pass does not mean a pending-time commit will be taken | observed 2026-11-30 01:15Z |
| Blocking second commit | Accepted after a 2-frame wait (33196 µs). Both commits flip, one frame apart | observed 2026-11-30 01:15Z |
| Cursor commit while pending | Not runnable: VOP2 exposes no Cursor plane | observed 2026-11-30 01:15Z |
| Equal `zpos` visible result (Q6 part) | Accepted on a real commit; overlay 57 shown above primary 33 | observed 2026-11-30 01:17Z |

Q9 is answered for one overlay on one active CRTC with the fbcon console on the primary. Still
open: the cause of the periodic one-frame block, and behaviour with the second CRTC active
(HDMI-A-2 was disconnected; cabling was not changed).

## 6. Predictions from `rk3588-commit-session-predictions.md`, filled

| Row | Prediction | Session result |
|---|---|---|
| F1 | setup accepted, one event | confirmed: `SETUP commit=ok`, `SETUP events=1` (observed 2026-11-30 01:14Z) |
| F2 | all N commits accepted | confirmed: 60 `commit=ok`; `EXPECT ok` (observed 2026-11-30 01:14Z) |
| F3 | one event per commit | confirmed: `submitted=60 events=60 missed=0`; `PENDING commits=60 flips=60 latched=60 missed=0` (observed 2026-11-30 01:14Z) |
| F4 | latched = commits | confirmed: `latched=60` (observed 2026-11-30 01:14Z) |
| F5 | no lost or doubled event | confirmed: `missed=0`, no `seq=n/a` (observed 2026-11-30 01:14Z) |
| F6 | event 1 to 2 frames after commit | confirmed: 16540 to 33276 µs (observed 2026-11-30 01:14Z) |
| F7 | `seq` rises; gaps possible | confirmed: `seq_gaps=6`, `mean_interval_us=18360` (observed 2026-11-30 01:14Z) |
| F8 | vblank counter moves | confirmed: `vblank_after - vblank_before` = 1 or 2 on every flip (observed 2026-11-30 01:14Z) |
| F9 | nonblocking ioctl returns well under a frame | **refuted on 6 of 60**: 32 to 51 µs normally, 16675 to 16684 µs about every 200 ms (observed 2026-11-30 01:14Z) |
| F10 | no layer-wait log lines | confirmed: no `dmesg` line added (observed 2026-11-30 01:18Z); the six two-frame flips are periodic, not random outliers |
| F11 | picture shows the overlay | confirmed by eye and by the six overlay-region PASS lines; the verdict as run is FAIL on 57-tl because of capture levels (section 4.1) (observed 2026-11-30 01:16Z) |
| R1 | A accepted | confirmed: `A commit=ok ... errno=0` x3 (observed 2026-11-30 01:15Z) |
| R2 | `B_TEST_ONLY commit=ok` | confirmed x3: `B_TEST_ONLY commit=ok ... errno=0` (observed 2026-11-30 01:15Z) |
| R3 | B refused `EBUSY` | confirmed x3: `B commit=EBUSY ... errno=16`; `PENDING replace result=ebusy`, `EXPECT ok` (observed 2026-11-30 01:15Z) |
| R4 | B returns at once | confirmed: 19 to 21 µs (observed 2026-11-30 01:15Z) |
| R5 | one event, A's | confirmed: `EVENTS arrived=1 expected=1 a_event=yes b_event=n/a` (observed 2026-11-30 01:15Z) |
| R6 | counts | confirmed: `COUNTS a_events=1 b_events=n/a c_events=n/a extra_events=0` (observed 2026-11-30 01:15Z) |
| R7 | plane shows A | confirmed: `PLANE_FB plane=57 ... shows=A` x3 (observed 2026-11-30 01:15Z) |
| R8 | verdict refused EBUSY | confirmed: `VERDICT replace_pending: refused errno=EBUSY` x3 (observed 2026-11-30 01:15Z) |
| R9 | kernel answer supports `replace_pending=false` | consistent with R3, R5 and R8 (inferred from the observed lines) |
| R10 | vblank moves | confirmed: `VBLANK before=28598441 after=28598448` (observed 2026-11-30 01:15Z) |
| B1 | blocking B accepted | confirmed: `B commit=ok ... errno=0` (observed 2026-11-30 01:15Z) |
| B2 | B waits longer than nonblocking | confirmed: 33196 µs against A's 47 µs (observed 2026-11-30 01:15Z) |
| B3 | two events in order | confirmed: `seq` 28598477 then 28598478 (observed 2026-11-30 01:15Z) |
| B4 | counts | confirmed: `COUNTS a_events=1 b_events=1 c_events=n/a extra_events=0` (observed 2026-11-30 01:15Z) |
| B5 | plane shows B | confirmed: `PLANE_FB ... shows=B` (observed 2026-11-30 01:15Z) |
| B6 | verdict accepted | confirmed: `VERDICT replace_pending_blocking: accepted` (observed 2026-11-30 01:15Z) |
| C1 | no cursor plane | confirmed: `CURSOR plane=none` (observed 2026-11-30 01:15Z) |
| C2, C3 | if a cursor plane exists | not applicable (C1 holds) |
| C4 | legacy cursor ioctl | not covered by this session (as predicted) |

## 7. Board left as found

- `rm -rf` of the session directory under `/tmp`. Afterwards `ls /tmp` showed only the two systemd
  private directories that were there before (observed 2026-11-30 01:18Z).
- Display manager: none is installed. All five candidate units were `inactive` before and after,
  and every `display-guard.sh restore` printed `DISPLAY-GUARD none` with exit 0
  (observed 2026-11-30 01:18Z).
- Every `pending_probe` and `plane_commit` run printed `RESTORE ok`. The control capture after the
  last picture showed the text console on the primary again, and the connector was still
  `connected` (observed 2026-11-30 01:18Z).
- No DRM, udev, seat or boot configuration was changed. No module was loaded. There was no reboot
  and no flash.
