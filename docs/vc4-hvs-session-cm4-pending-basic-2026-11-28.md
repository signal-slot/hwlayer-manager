# reTerminal (CM4, BCM2711, HVS5): replace_pending and flip/latch counts, basic session

Dated 2026-11-28 (host UTC). Answers the HVS5 part of [`hvs-backend-design.md`](hvs-backend-design.md) §7 Q6 (`replace_pending`: can a commit that has not latched be replaced, and what is reported), using the `pending_probe` example (`crates/composition-drm/examples/pending_probe.rs`). It is compared with the source read in [`vc4-replace-pending-source.md`](vc4-replace-pending-source.md). The run is portability evidence and never counts toward M1, M2 or M3. The blocking-B and cursor-move cases are not part of this session.

## Setup

| Item | Value | Tag |
|---|---|---|
| Board | Seeed reTerminal, Raspberry Pi CM4 (BCM2711, HVS5), no camera | observed 2026-11-28 |
| Kernel (`uname -r`) | `6.12.47+rpt-rpi-v8` | observed 2026-11-28 |
| DRM driver | `vc4` (card0) | observed 2026-11-28 |
| Tools | `pending_probe` and `props` of `composition-drm`, cross-built static aarch64 musl with `scripts/cross-aarch64.sh --locked -p composition-drm --example <name>` at integration tip f16fb63; copied to the board's `/tmp` | observed 2026-11-28 |
| DRM access | master, opened directly (no lease). `pending_probe` got master without any stop | observed 2026-11-28 |
| Display owner before | `lightdm`, `gdm`, `sddm`, `weston`: all `inactive`. Nothing was stopped, so `display-guard.sh` was not run | observed 2026-11-28 |
| Display owner after | the same four units `inactive` (none was running, so none had to be restored) | observed 2026-11-28 |
| Output and plane | built-in DSI panel, running mode 720x1280@60 (CRTC 90, index 2); overlay plane 127 (type Overlay, possible on CRTC indices 1-5). No modeset was made | observed 2026-11-28 |
| Cleanup | binaries and both output files removed from `/tmp`; `ls /tmp` then showed only systemd private directories and one directory that was there before the session and is not ours. `props` after the runs showed CRTC 90 still on 720x1280@60 and plane 127 with no CRTC and no fb, as `RESTORE ok` said | observed 2026-11-28 |

Commands: `pending_probe --device /dev/dri/card0 --connector 47 --plane 127 --flips 30` and `pending_probe --device /dev/dri/card0 --connector 47 --plane 127 --replace` (3 buffers by default). Both exited 0. `scripts/pending-probe-expect.py` does not exist on the tip used, so the judgement below is the probe's own VERDICT and SUMMARY lines.

## `--flips 30` (raw, observed 2026-11-28)

```text
DATE 2026-11-28T19:18:58Z
KERNEL 6.12.47+rpt-rpi-v8
DEVICE /dev/dri/card0
DRIVER vc4 version 0.0.0
MODE 720x1280@60Hz connector 47 crtc 90 (running mode, no modeset)
START crtc_active=1 overlay=127 primary=79 primary_fb=722 fresh_primary=0
OVERLAY size=360x640 dst=180,320 buffers=3
SETUP commit=ok
SETUP events=1
FLIP n=1 fb=728 commit=ok seq=6118621 ts_us=113558730072 vblank_before=6118620 vblank_after=6118621 submit_to_event_us=14674
FLIP n=2 fb=729 commit=ok seq=6118622 ts_us=113558746806 vblank_before=6118621 vblank_after=6118622 submit_to_event_us=16718
FLIP n=3 fb=727 commit=ok seq=6118623 ts_us=113558763539 vblank_before=6118622 vblank_after=6118623 submit_to_event_us=16677
FLIP n=4 fb=728 commit=ok seq=6118624 ts_us=113558780273 vblank_before=6118623 vblank_after=6118624 submit_to_event_us=16708
FLIP n=5 fb=729 commit=ok seq=6118625 ts_us=113558797007 vblank_before=6118624 vblank_after=6118625 submit_to_event_us=16716
FLIP n=6 fb=727 commit=ok seq=6118626 ts_us=113558813740 vblank_before=6118625 vblank_after=6118626 submit_to_event_us=16705
FLIP n=7 fb=728 commit=ok seq=6118627 ts_us=113558830474 vblank_before=6118626 vblank_after=6118627 submit_to_event_us=16715
FLIP n=8 fb=729 commit=ok seq=6118628 ts_us=113558847208 vblank_before=6118627 vblank_after=6118628 submit_to_event_us=16709
FLIP n=9 fb=727 commit=ok seq=6118629 ts_us=113558863942 vblank_before=6118628 vblank_after=6118629 submit_to_event_us=16716
FLIP n=10 fb=728 commit=ok seq=6118630 ts_us=113558880675 vblank_before=6118629 vblank_after=6118630 submit_to_event_us=16710
FLIP n=11 fb=729 commit=ok seq=6118631 ts_us=113558897409 vblank_before=6118630 vblank_after=6118631 submit_to_event_us=16713
FLIP n=12 fb=727 commit=ok seq=6118632 ts_us=113558914143 vblank_before=6118631 vblank_after=6118632 submit_to_event_us=16715
FLIP n=13 fb=728 commit=ok seq=6118633 ts_us=113558930877 vblank_before=6118632 vblank_after=6118633 submit_to_event_us=16713
FLIP n=14 fb=729 commit=ok seq=6118634 ts_us=113558947610 vblank_before=6118633 vblank_after=6118634 submit_to_event_us=16713
FLIP n=15 fb=727 commit=ok seq=6118635 ts_us=113558964344 vblank_before=6118634 vblank_after=6118635 submit_to_event_us=16716
FLIP n=16 fb=728 commit=ok seq=6118636 ts_us=113558981078 vblank_before=6118635 vblank_after=6118636 submit_to_event_us=16716
FLIP n=17 fb=729 commit=ok seq=6118637 ts_us=113558997812 vblank_before=6118636 vblank_after=6118637 submit_to_event_us=16721
FLIP n=18 fb=727 commit=ok seq=6118638 ts_us=113559014545 vblank_before=6118637 vblank_after=6118638 submit_to_event_us=16702
FLIP n=19 fb=728 commit=ok seq=6118639 ts_us=113559031279 vblank_before=6118638 vblank_after=6118639 submit_to_event_us=16713
FLIP n=20 fb=729 commit=ok seq=6118640 ts_us=113559048013 vblank_before=6118639 vblank_after=6118640 submit_to_event_us=16712
FLIP n=21 fb=727 commit=ok seq=6118641 ts_us=113559064747 vblank_before=6118640 vblank_after=6118641 submit_to_event_us=16714
FLIP n=22 fb=728 commit=ok seq=6118642 ts_us=113559081480 vblank_before=6118641 vblank_after=6118642 submit_to_event_us=16714
FLIP n=23 fb=729 commit=ok seq=6118643 ts_us=113559098214 vblank_before=6118642 vblank_after=6118643 submit_to_event_us=16714
FLIP n=24 fb=727 commit=ok seq=6118644 ts_us=113559114948 vblank_before=6118643 vblank_after=6118644 submit_to_event_us=16716
FLIP n=25 fb=728 commit=ok seq=6118645 ts_us=113559131682 vblank_before=6118644 vblank_after=6118645 submit_to_event_us=16715
FLIP n=26 fb=729 commit=ok seq=6118646 ts_us=113559148415 vblank_before=6118645 vblank_after=6118646 submit_to_event_us=16714
FLIP n=27 fb=727 commit=ok seq=6118647 ts_us=113559165149 vblank_before=6118646 vblank_after=6118647 submit_to_event_us=16716
FLIP n=28 fb=728 commit=ok seq=6118648 ts_us=113559181883 vblank_before=6118647 vblank_after=6118648 submit_to_event_us=16714
FLIP n=29 fb=729 commit=ok seq=6118649 ts_us=113559198616 vblank_before=6118648 vblank_after=6118649 submit_to_event_us=16716
FLIP n=30 fb=727 commit=ok seq=6118650 ts_us=113559215351 vblank_before=6118649 vblank_after=6118650 submit_to_event_us=16735
SUMMARY flips: submitted=30 events=30 missed=0 mean_interval_us=16733 seq_gaps=0
RESTORE ok
VERDICT pending_probe: DONE
```

## `--replace` (raw, observed 2026-11-28)

```text
DATE 2026-11-28T19:18:59Z
KERNEL 6.12.47+rpt-rpi-v8
DEVICE /dev/dri/card0
DRIVER vc4 version 0.0.0
MODE 720x1280@60Hz connector 47 crtc 90 (running mode, no modeset)
START crtc_active=1 overlay=127 primary=79 primary_fb=722 fresh_primary=0
OVERLAY size=360x640 dst=180,320 buffers=3
SETUP commit=ok
SETUP events=1
A commit=ok fb=728
B_TEST_ONLY commit=ok fb=729
B commit=EBUSY fb=729
EVENT n=1 seq=6118654 ts_us=113559282285
VBLANK before=6118653 after=6118654
EVENTS arrived=1 expected=1 a_event=yes b_event=n/a
PLANE_FB plane=127 fb=728 shows=A
VERDICT replace_pending: refused errno=EBUSY
RESTORE ok
VERDICT pending_probe: DONE
```

## Verdict lines quoted

- `SUMMARY flips: submitted=30 events=30 missed=0 mean_interval_us=16733 seq_gaps=0` (observed 2026-11-28)
- `VERDICT replace_pending: refused errno=EBUSY` (observed 2026-11-28)

## Answer to HVS5 Q6

- **Flip/latch counts** (observed 2026-11-28): 30 nonblocking overlay commits, each waited for, gave 30 accepted commits, 30 events, no missed event and no sequence gap. Every event's `seq` was one above the `vblank_before` counter read before that commit, and `vblank_after` equalled `seq`. The mean event interval was 16733 µs, about one 60 Hz frame; `submit_to_event_us` was 14674 to 16735. So on this board and kernel each commit latched at the next vblank, one commit per frame.
- **Replace before the flip** (observed 2026-11-28): commit A was accepted, a `TEST_ONLY | NONBLOCK` commit of B was accepted, and the real nonblocking commit B returned `EBUSY` at the ioctl. Only A's event arrived (`arrived=1 expected=1`, `b_event=n/a`), and the plane's `FB_ID` stayed A's. B was not queued and nothing was dropped, so a commit that has not latched **cannot be replaced** on HVS5; the kernel reports `EBUSY` rather than a dropped event. For the engine this means `replace_pending = false` is the right value for HVS5, and a second commit before the event is `PresentError::Busy` (inferred from `vc4-replace-pending-source.md` §1, which describes the engine's mapping).
- A `TEST_ONLY` check does not predict this refusal: the test commit of B passed where the real one failed (observed 2026-11-28). The busy check is applied to real nonblocking commits only, so a planner must not rely on `TEST_ONLY` to find it (inferred from this one run; one sample).

## Comparison with the source read

[`vc4-replace-pending-source.md`](vc4-replace-pending-source.md) §2.1 (read from source, `rpi-6.12.y` 8f5f2e1) predicts that a second nonblocking atomic commit on a CRTC before the first one's flip event is refused with `-EBUSY`, nothing queued, nothing dropped, the first event still sent. The measurement **matches** that prediction: `EBUSY`, one event, plane still on A. The source note's §2.3 says the atomic ioctl never takes the in-place async path; this run is consistent with that (B was not applied in place), though it does not test the legacy cursor path. Whether the board's kernel build equals the source commit is HVS Q7 and is not decided here; the kernel string is `6.12.47+rpt-rpi-v8`.

## Limits

- One run per mode, one overlay plane, one CRTC (the DSI panel), one kernel. HDMI output and the BCM2712 board are not covered (HVS6 has its own session).
- The pictures were not judged: the board has no camera, and `PLANE_FB` is the kernel's committed state, not what the panel scans out.
- A board layout note (observed 2026-11-28): `props` listed six CRTCs and a second connected output (HDMI-A-1, 640x480@75 on CRTC 102) besides the DSI panel on this run; the probe was pointed at the DSI connector explicitly.
- Not measured here: blocking B and cursor move (`cm4-hvs5-pending-session`), downscale.
- Portability evidence only; it never counts toward M1, M2 or M3.
