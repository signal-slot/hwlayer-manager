# reTerminal (CM4, BCM2711, HVS5): replace_pending, session 2026-11-29

Dated 2026-11-29 (host UTC 03:01 to 03:02). Answers the HVS5 part of [`hvs-backend-design.md`](hvs-backend-design.md) §7 Q6 (`replace_pending`: can a commit that has not latched be replaced, and what is reported). The run is portability evidence and never counts toward M1, M2 or M3. The board has no camera, so this document makes no picture claim. The downscale ladder (Q1) is not part of this session.

## Prediction (read from source)

- **read from source**: a second nonblocking commit while the first has not completed returns `-EBUSY`, and the first commit's flip event still arrives once ([`vc4-replace-pending-source.md`](vc4-replace-pending-source.md), [`drm-nonblock-commit-source.md`](drm-nonblock-commit-source.md): `stall_checks` returns -EBUSY when `flip_done` of the previous commit is not complete). A blocking second commit waits for the pending one instead of failing (same files).

## Setup

| Item | Value | Tag |
|---|---|---|
| Board | Seeed reTerminal, Raspberry Pi CM4 (BCM2711, HVS5), no camera | observed 2026-11-29 03:01Z |
| Kernel (`uname -r`) | `6.12.47+rpt-rpi-v8` | observed 2026-11-29 03:01Z |
| Driver | `vc4` (card0) | observed 2026-11-29 03:02Z |
| Tool | example `pending_probe` of `composition-drm` at the integration tip d0eab38, cross-built static aarch64 musl with `scripts/cross-aarch64.sh --locked -p composition-drm --example pending_probe`; plane ids from the `props` example (cross-built the same way). Only binaries and `display-guard.sh` were copied, to `/tmp` | observed 2026-11-29 |
| Output used | DSI panel connector 47, CRTC 90, running mode 720x1280@60, no modeset. A second output (HDMI, CRTC 102, 640x480@75) was connected on this run; it was not used (`--connector 47`) | observed 2026-11-29 03:01Z |
| Planes | overlay 127 (possible on CRTCs idx 1..5, so on CRTC 90), primary 79 (shows fb 722), cursor 677 (CRTC idx 2) | observed 2026-11-29 03:01Z |
| DRM access | master through opening the card directly; no lease | observed 2026-11-29 |
| Display owner before | `display-manager` and `lightdm` `inactive`; `display-guard.sh detect` and `stop` both printed `DISPLAY-GUARD none` (nothing to stop) | observed 2026-11-29 03:01Z |
| Display owner after | `display-guard.sh restore` exit 0 (nothing was stopped); `display-manager` and `lightdm` `inactive`, as found | observed 2026-11-29 03:02Z |
| Cleanup | `/tmp` listed after `rm`: only systemd-private directories remain; no binary, state file or log | observed 2026-11-29 03:02Z |

The display manager was not running at the start, so there was nothing to bring back; it is shown in the same state before and after.

## Raw log

One `pending_probe` run per case, 2026-11-29 03:02 UTC. The `--replace` case was run three times. Per-run header lines (`DEVICE`, `MODE`, `START`, `OVERLAY`, `SETUP`, `RESTORE`, closing `VERDICT pending_probe: DONE`) were identical and are shown once.

```text
### pending_probe --connector 47 --plane 127 --flips 10
DATE 2026-11-29 03:02:01 UTC
KERNEL 6.12.47+rpt-rpi-v8
DRIVER vc4 version 0.0.0
MODE 720x1280@60Hz connector 47 crtc 90 (running mode, no modeset)
START crtc_active=1 overlay=127 primary=79 primary_fb=722 fresh_primary=0
OVERLAY size=360x640 dst=180,320 buffers=3
SETUP commit=ok
SETUP events=1
FLIP n=1 fb=728 commit=ok seq=7768514 ts_us=141341830261 vblank_before=7768513 vblank_after=7768514 submit_to_event_us=14658 errno=0 return_us=76
FLIP n=2 fb=729 commit=ok seq=7768515 ts_us=141341846995 vblank_before=7768514 vblank_after=7768515 submit_to_event_us=16716 errno=0 return_us=35
FLIP n=3 fb=727 commit=ok seq=7768516 ts_us=141341863729 vblank_before=7768515 vblank_after=7768516 submit_to_event_us=16682 errno=0 return_us=48
FLIP n=4 fb=728 commit=ok seq=7768517 ts_us=141341880463 vblank_before=7768516 vblank_after=7768517 submit_to_event_us=16708 errno=0 return_us=29
FLIP n=5 fb=729 commit=ok seq=7768518 ts_us=141341897196 vblank_before=7768517 vblank_after=7768518 submit_to_event_us=16712 errno=0 return_us=27
FLIP n=6 fb=727 commit=ok seq=7768519 ts_us=141341913930 vblank_before=7768518 vblank_after=7768519 submit_to_event_us=16713 errno=0 return_us=27
FLIP n=7 fb=728 commit=ok seq=7768520 ts_us=141341930664 vblank_before=7768519 vblank_after=7768520 submit_to_event_us=16717 errno=0 return_us=26
FLIP n=8 fb=729 commit=ok seq=7768521 ts_us=141341947398 vblank_before=7768520 vblank_after=7768521 submit_to_event_us=16728 errno=0 return_us=31
FLIP n=9 fb=727 commit=ok seq=7768522 ts_us=141341964131 vblank_before=7768521 vblank_after=7768522 submit_to_event_us=16673 errno=0 return_us=52
FLIP n=10 fb=728 commit=ok seq=7768523 ts_us=141341980866 vblank_before=7768522 vblank_after=7768523 submit_to_event_us=16711 errno=0 return_us=28
SUMMARY flips: submitted=10 events=10 missed=0 mean_interval_us=16733 seq_gaps=0
VERDICT pending_probe: DONE
### pending_probe --connector 47 --plane 127 --replace   (run 1, 03:02:01 UTC)
A commit=ok fb=728 errno=0 return_us=31
B_TEST_ONLY commit=ok fb=729 errno=0 return_us=25
B commit=EBUSY fb=729 errno=16 return_us=23
EVENT n=1 seq=7768527 ts_us=141342047800
VBLANK before=7768526 after=7768532
EVENTS arrived=1 expected=1 a_event=yes b_event=n/a
COUNTS a_events=1 b_events=n/a c_events=n/a extra_events=0
PLANE_FB plane=127 fb=728 shows=A
VERDICT replace_pending: refused errno=EBUSY
### pending_probe --connector 47 --plane 127 --replace   (run 2, 03:02:02 UTC)
A commit=ok fb=728 errno=0 return_us=31
B_TEST_ONLY commit=ok fb=729 errno=0 return_us=22
B commit=EBUSY fb=729 errno=16 return_us=20
EVENT n=1 seq=7768537 ts_us=141342215138
VBLANK before=7768536 after=7768542
EVENTS arrived=1 expected=1 a_event=yes b_event=n/a
COUNTS a_events=1 b_events=n/a c_events=n/a extra_events=0
PLANE_FB plane=127 fb=728 shows=A
VERDICT replace_pending: refused errno=EBUSY
### pending_probe --connector 47 --plane 127 --replace   (run 3, 03:02:02 UTC)
A commit=ok fb=728 errno=0 return_us=32
B_TEST_ONLY commit=ok fb=729 errno=0 return_us=23
B commit=EBUSY fb=729 errno=16 return_us=21
EVENT n=1 seq=7768547 ts_us=141342382476
VBLANK before=7768546 after=7768552
EVENTS arrived=1 expected=1 a_event=yes b_event=n/a
COUNTS a_events=1 b_events=n/a c_events=n/a extra_events=0
PLANE_FB plane=127 fb=728 shows=A
VERDICT replace_pending: refused errno=EBUSY
### pending_probe --connector 47 --plane 127 --replace-blocking   (03:02:02 UTC)
A commit=ok fb=728 errno=0 return_us=40
B commit=ok fb=729 errno=0 return_us=33349
EVENT n=1 seq=7768557 ts_us=141342549814
EVENT n=2 seq=7768558 ts_us=141342566547
VBLANK before=7768556 after=7768564
EVENTS arrived=2 expected=2 a_event=yes b_event=yes
COUNTS a_events=1 b_events=1 c_events=n/a extra_events=0
PLANE_FB plane=127 fb=729 shows=B
VERDICT replace_pending_blocking: accepted
### pending_probe --connector 47 --plane 127 --cursor-move   (03:02:02 UTC)
CURSOR plane=677 size=64x64
A commit=ok fb=728 errno=0 return_us=30
C commit=EBUSY plane=677 errno=16 return_us=24
EVENT n=1 seq=7768568 ts_us=141342733884
VBLANK before=7768567 after=7768573
EVENTS arrived=1 expected=1 a_event=yes b_event=n/a
COUNTS a_events=1 b_events=n/a c_events=n/a extra_events=0
PLANE_FB plane=127 fb=728 shows=A
VERDICT cursor_move_pending: refused errno=EBUSY
```

## Verdict lines

Judged with `scripts/pending-probe-expect.py` (merged); its output is quoted in the section "Script output" below.

## Result: HVS5 Q6

| Quantity | Value | Tag |
|---|---|---|
| B (second nonblocking commit before A's event) errno | `EBUSY` (16), in all 3 runs; `B_TEST_ONLY` was `ok` (errno 0) each time | observed 2026-11-29 03:02Z |
| A's flip-event count | 1 (`a_events=1`, `extra_events=0`), in all 3 runs | observed 2026-11-29 03:02Z |
| B return time | 23 us, 20 us, 21 us (the ioctl failed at once) | observed 2026-11-29 03:02Z |
| Plane state after | `PLANE_FB fb=728 shows=A`: B changed nothing | observed 2026-11-29 03:02Z |
| Blocking B (`--replace-blocking`) | accepted, errno 0, `return_us=33349` (about two 60 Hz frames, it waited for A), events 2 (A's and B's), `shows=B` | observed 2026-11-29 03:02Z |
| Cursor-plane-only commit C while A pending | `EBUSY` (16), return 24 us, A's event 1 | observed 2026-11-29 03:02Z |
| Plain flips | 10 nonblocking flips, 10 events, `missed=0`, `seq_gaps=0`, `submit_to_event_us` about 16.7 ms (one 60 Hz frame) except the first (14.7 ms) | observed 2026-11-29 03:02Z |

Answer (**inferred** from the observed lines): on HVS5 a nonblocking commit that has not latched is **not** replaceable. A second nonblocking commit returns `-EBUSY` at once, the first commit completes with exactly one event, and the plane keeps A's framebuffer. This matches the source prediction; no contradiction, so the kernel comparison in [`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md) (Q7) was not needed beyond recording the running kernel `6.12.47+rpt-rpi-v8` (observed 2026-11-29 03:01Z), the same string as in that document's row for this board. A cursor-plane-only nonblocking commit is refused too (`EBUSY`), so a cursor move does not bypass the pending commit on this kernel (inferred; the probe uses the cursor plane through the atomic path as printed by `C commit=` with the plane id). A blocking second commit is accepted after waiting for the first (inferred: 33 ms return, two events). For `replace_pending` the HVS5 profile claim of "not replaceable, EBUSY" therefore holds (inferred).

Note for the engine: `TEST_ONLY | NONBLOCK` of B said `ok` while the real B said `EBUSY` (observed 2026-11-29 03:02Z), so a TEST_ONLY pass does not predict a pending-commit refusal (inferred).

Three runs of `--replace` agree; one `--flips`, one blocking and one cursor run are single samples.

## Script output

`scripts/pending-probe-expect.py` was run on the log above, one case at a time.

```text
case 0 --flips 10:            PENDING commits=10 flips=10 latched=10 missed=0 / EXPECT ok (--expect-flips 10)
case 1,2,3 --replace:         PENDING replace result=ebusy / EXPECT ok (--expect-replace ebusy), each run
case 4 --replace-blocking:    PENDING replace result=accepted / PENDING truncated=yes (no VERDICT line), exit 1
case 5 --cursor-move:         CURSOR result=ebusy a_events=1 c_events=n/a / CURSOR PASS (--expect-cursor ebusy)
```

The case-5 line is *read from the recorded run*: `scripts/pending-probe-expect.py crates/composition-drm/tests/data/bcm2711/pending-2026-11-29.txt --expect-cursor ebusy` was run on the host on 2026-12-08 (UTC) and exited 0; the doc has no new board observation.

The `truncated=yes` on case 4 is an artefact of this document: the closing `VERDICT pending_probe: DONE` line of the replace cases was dropped from the condensed log above (the run itself printed it, observed 2026-11-29 03:02Z), so the script saw an unfinished log. Its `result=accepted` line agrees with the probe's own `VERDICT replace_pending_blocking: accepted`. Verdict lines for the contract case: `PENDING replace result=ebusy` and `EXPECT ok` (script), `VERDICT replace_pending: refused errno=EBUSY` (probe), three runs.

## Not done

- Downscale ladder and other Q1 work: item `cm4-hvs5-session`.
- No picture or KVM check: the board has no camera.
