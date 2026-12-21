# Raspberry Pi 5 (BCM2712, HVS6): flip/latch counts and a commit sent before the flip event (HVS Q6)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Short board session answering question 6 of [`hvs-backend-design.md`](hvs-backend-design.md) section 7
("Whether a not-yet-latched HVS commit may be replaced, and what the backend then reports") for
BCM2712 HVS6 on the Raspberry Pi 5, with the merged `pending_probe` example
(`crates/composition-drm/examples/pending_probe.rs` at integration tip 425ab0c36461, read from
source) driven through its four cases and judged with `scripts/pending-probe-expect.py`
([README](../scripts/pending-probe-expect-README.md)). This run makes real commits; like every
session run it is portability evidence and never counts toward M1, M2 or M3. The page holds no
address, host name or serial. Procedure: `rk-hvs-session-checklist.md`.

Tags: **observed** on 2026-11-29 = measured on the board (host UTC, from the tool's own `DATE`
line); **read from source** = from the named file; **inferred** = derived here.

## Setup, observed 2026-11-29

| Item | Value |
|---|---|
| Board | Raspberry Pi 5 Model B (BCM2712, HVS6), Raspberry Pi OS Lite arm64 (observed 2026-11-29) |
| Kernel (`uname -r`) | `6.18.50+rpt-rpi-2712` (observed 2026-11-29) |
| DRM device | `/dev/dri/card1`; `props` printed `device /dev/dri/card1, driver vc4 0.0.0` (card0 is v3d, as in [`vc4-hvs-session-rpi5-modes-2026-11-28.md`](vc4-hvs-session-rpi5-modes-2026-11-28.md)) (observed 2026-11-29) |
| Tool | `pending_probe` and `props`, cross-built on the host with `scripts/cross-aarch64.sh --locked -p composition-drm --example pending_probe --example props`; `file` printed `ELF 64-bit LSB executable, ARM aarch64, ... statically linked` for both (observed 2026-11-29, build host); copied to the board's `/tmp`, removed afterwards (observed 2026-11-29) |
| DRM source | master, taken by `pending_probe` itself and released at exit; every case ended `RESTORE ok` and exit status 0 (observed 2026-11-29) (read from source, `pending_probe.rs`) |
| Connector / CRTC | connector 35 (HDMI-A-1) on CRTC 94 (index 2), running mode `1920x1080@60`, no modeset (observed 2026-11-29) |
| Overlay plane | 107, `type ... = 0 (Overlay)`, `possible_crtcs 0b1110 (crtc indices [1,2,3])` — the first plane of the shared overlay pool reaching CRTC 94 — taken from `props`, not hard-coded (observed 2026-11-29) |
| Primary / cursor | primary plane 83 (`type ... = 1 (Primary)`, current crtc 94, fb 680); cursor plane 657 (`type ... = 2 (Cursor)`, crtc indices [2]) (observed 2026-11-29) |
| Display manager before | `display-guard.sh stop` printed `DISPLAY-GUARD none` (exit 0): no display unit was active, nothing was stopped (observed 2026-11-29 02:36Z) |
| Display manager after | `display-guard.sh restore` printed `DISPLAY-GUARD none` (exit 0), `detect` printed no unit, and `systemctl is-active` said `inactive` for `display-manager.service`, `gdm`, `lightdm`, `sddm`, `weston` — none had been running, so none had to be started again; the units are as found (observed 2026-11-29) |
| Display after | `HDMI-A-1` status `connected`, first mode `1920x1080`, unchanged; every case printed `RESTORE ok` (observed 2026-11-29, sysfs read) |
| Cleanup | the session directory under `/tmp` was removed; `ls` of `/tmp` afterwards showed only the pre-existing `systemd-private-*` and socket directories (observed 2026-11-29) |
| KVM picture | not taken (optional for this item): `pending_probe` restores the display at exit, so no run leaves a stable picture to photograph (inferred from `pending_probe.rs`); the state of the display is recorded from sysfs instead |

Runs, in order, each `pending_probe /dev/dri/card1 --plane 107 <case>` (host UTC from the tool's
`DATE` lines, observed 2026-11-29):

| Case | DATE | Exit |
|---|---|---|
| `--flips 8` | 2026-11-29T02:37:41Z | 0 |
| `--replace` | 2026-11-29T02:37:48Z | 0 |
| `--replace-blocking` | 2026-11-29T02:38:00Z | 0 |
| `--cursor-move` | 2026-11-29T02:38:07Z | 0 |
| `--replace` repeat 2 | 2026-11-29T02:38:31Z | 0 |
| `--replace` repeat 3 | 2026-11-29T02:38:31Z | 0 |

All cases ran on the overlay plane 107 of the primary (only connected) CRTC 94, with the running
mode — the probe commits with the CRTC already active and makes no modeset (`START crtc_active=1`,
`MODE ... (running mode, no modeset)` in every log).

## Flip/latch counts (`--flips 8`), observed 2026-11-29

Eight nonblocking `NONBLOCK | PAGE_FLIP_EVENT` commits, each waited for. Verbatim log:

```text
DATE 2026-11-29T02:37:41Z
KERNEL 6.18.50+rpt-rpi-2712
DEVICE /dev/dri/card1
DRIVER vc4 version 0.0.0
MODE 1920x1080@60Hz connector 35 crtc 94 (running mode, no modeset)
START crtc_active=1 overlay=107 primary=83 primary_fb=680 fresh_primary=0
OVERLAY size=960x540 dst=480,270 buffers=3
SETUP commit=ok
SETUP events=1
FLIP n=1 fb=684 commit=ok seq=2171355 ts_us=36230830379 vblank_before=2171354 vblank_after=2171355 submit_to_event_us=16614 errno=0 return_us=33
FLIP n=2 fb=685 commit=ok seq=2171356 ts_us=36230847045 vblank_before=2171355 vblank_after=2171356 submit_to_event_us=16658 errno=0 return_us=11
FLIP n=3 fb=683 commit=ok seq=2171357 ts_us=36230863712 vblank_before=2171356 vblank_after=2171357 submit_to_event_us=16648 errno=0 return_us=17
FLIP n=4 fb=684 commit=ok seq=2171358 ts_us=36230880379 vblank_before=2171357 vblank_after=2171358 submit_to_event_us=16661 errno=0 return_us=8
FLIP n=5 fb=685 commit=ok seq=2171359 ts_us=36230897045 vblank_before=2171358 vblank_after=2171359 submit_to_event_us=16655 errno=0 return_us=11
FLIP n=6 fb=683 commit=ok seq=2171360 ts_us=36230913712 vblank_before=2171359 vblank_after=2171360 submit_to_event_us=16658 errno=0 return_us=8
FLIP n=7 fb=684 commit=ok seq=2171361 ts_us=36230930378 vblank_before=2171360 vblank_after=2171361 submit_to_event_us=16659 errno=0 return_us=8
FLIP n=8 fb=685 commit=ok seq=2171362 ts_us=36230947045 vblank_before=2171361 vblank_after=2171362 submit_to_event_us=16659 errno=0 return_us=8
SUMMARY flips: submitted=8 events=8 missed=0 mean_interval_us=16666 seq_gaps=0
RESTORE ok
VERDICT pending_probe: DONE
```

Judged with `python3 scripts/pending-probe-expect.py <log> --expect-flips 8` on the saved log
(observed 2026-11-29, host):

```text
PENDING commits=8 flips=8 latched=8 missed=0
EXPECT ok
```

Every commit was accepted and produced exactly one page-flip event (`errno=0` on every line, the
`WAIT_VBLANK` counter advanced by exactly 1 per flip, sequence gaps 0, mean event interval 16666 us
= one 60 Hz period). The commit ioctls themselves returned in 8–33 us (observed 2026-11-29).

## Replace before the flip event (`--replace`), observed 2026-11-29

Commit A (nonblocking), then B's `TEST_ONLY` and real B while A is still pending. Verbatim log:

```text
DATE 2026-11-29T02:37:48Z
KERNEL 6.18.50+rpt-rpi-2712
DEVICE /dev/dri/card1
DRIVER vc4 version 0.0.0
MODE 1920x1080@60Hz connector 35 crtc 94 (running mode, no modeset)
START crtc_active=1 overlay=107 primary=83 primary_fb=680 fresh_primary=0
OVERLAY size=960x540 dst=480,270 buffers=3
SETUP commit=ok
SETUP events=1
A commit=ok fb=684 errno=0 return_us=14
B_TEST_ONLY commit=ok fb=685 errno=0 return_us=10
B commit=EBUSY fb=685 errno=16 return_us=8
EVENT n=1 seq=2171726 ts_us=36237013680
VBLANK before=2171725 after=2171732
EVENTS arrived=1 expected=1 a_event=yes b_event=n/a
COUNTS a_events=1 b_events=n/a c_events=n/a extra_events=0
PLANE_FB plane=107 fb=684 shows=A
VERDICT replace_pending: refused errno=EBUSY
RESTORE ok
VERDICT pending_probe: DONE
```

Judged with `python3 scripts/pending-probe-expect.py <log> --expect-replace ebusy` on the saved
log (observed 2026-11-29, host):

```text
PENDING replace result=ebusy
EXPECT ok
```

Two repeats at 02:38:31Z, key lines verbatim (observed 2026-11-29):

```text
A commit=ok fb=684 errno=0 return_us=17   | A commit=ok fb=684 errno=0 return_us=12
B_TEST_ONLY commit=ok fb=685 errno=0 return_us=7   | B_TEST_ONLY commit=ok fb=685 errno=0 return_us=6
B commit=EBUSY fb=685 errno=16 return_us=7   | B commit=EBUSY fb=685 errno=16 return_us=5
EVENTS arrived=1 expected=1 a_event=yes b_event=n/a (both repeats)
PLANE_FB plane=107 fb=684 shows=A (both repeats)
VERDICT replace_pending: refused errno=EBUSY (both repeats)
```

Three runs out of three: the not-yet-latched commit A cannot be replaced by a second nonblocking
commit B; B returns `-EBUSY` at the ioctl in 5–8 us (refused at once, not queued). The same state
as B passes `TEST_ONLY` while A is pending, so the refusal is about the pending commit, not about
the requested content (observed 2026-11-29). The refused commit leaves no trace: the plane's
`FB_ID` still reports A's framebuffer, A's event arrives exactly once (`extra_events=0`), and the
first commit is unaffected (observed 2026-11-29).

## Blocking commit while pending (`--replace-blocking`), observed 2026-11-29

Same as `--replace` but B carries no `NONBLOCK`. Verbatim log:

```text
DATE 2026-11-29T02:38:00Z
KERNEL 6.18.50+rpt-rpi-2712
DEVICE /dev/dri/card1
DRIVER vc4 version 0.0.0
MODE 1920x1080@60Hz connector 35 crtc 94 (running mode, no modeset)
START crtc_active=1 overlay=107 primary=83 primary_fb=680 fresh_primary=0
OVERLAY size=960x540 dst=480,270 buffers=3
SETUP commit=ok
SETUP events=1
A commit=ok fb=684 errno=0 return_us=16
B commit=ok fb=685 errno=0 return_us=33280
EVENT n=1 seq=2172468 ts_us=36249380280
EVENT n=2 seq=2172469 ts_us=36249396947
VBLANK before=2172467 after=2172475
EVENTS arrived=2 expected=2 a_event=yes b_event=yes
COUNTS a_events=1 b_events=1 c_events=n/a extra_events=0
PLANE_FB plane=107 fb=685 shows=B
VERDICT replace_pending_blocking: accepted
RESTORE ok
VERDICT pending_probe: DONE
```

B is accepted — but it *waits* rather than replaces: the ioctl returned after 33280 us
(about two 60 Hz vblank periods) and then both commits latched, one event each
(`a_events=1 b_events=1`, sequences 2172468 and 2172469, 16667 us apart), no duplicate events
(observed 2026-11-29). `pending-probe-expect.py` reads the A/B lines and prints
`PENDING replace result=accepted` followed by `PENDING truncated=yes (no VERDICT line)` (exit 1):
the script judges the `--replace` case's `VERDICT replace_pending:` label and does not know the
`replace_pending_blocking:` label (read from source, `pending-probe-expect.py` `VERDICT` regex), so
the verdict for this case is the probe's own line `VERDICT replace_pending_blocking: accepted`
(observed 2026-11-29).

## Cursor-only commit while pending (`--cursor-move`), observed 2026-11-29

A (overlay, nonblocking), then commit C touching only cursor plane 657, before A's event.
Verbatim log:

```text
DATE 2026-11-29T02:38:07Z
KERNEL 6.18.50+rpt-rpi-2712
DEVICE /dev/dri/card1
DRIVER vc4 version 0.0.0
MODE 1920x1080@60Hz connector 35 crtc 94 (running mode, no modeset)
START crtc_active=1 overlay=107 primary=83 primary_fb=680 fresh_primary=0
OVERLAY size=960x540 dst=480,270 buffers=3
CURSOR plane=657 size=64x64
SETUP commit=ok
SETUP events=1
A commit=ok fb=684 errno=0 return_us=23
C commit=EBUSY plane=657 errno=16 return_us=11
EVENT n=1 seq=2172883 ts_us=36256296910
VBLANK before=2172882 after=2172889
EVENTS arrived=1 expected=1 a_event=yes b_event=n/a
COUNTS a_events=1 b_events=n/a c_events=n/a extra_events=0
PLANE_FB plane=107 fb=684 shows=A
VERDICT cursor_move_pending: refused errno=EBUSY
RESTORE ok
VERDICT pending_probe: DONE
```

Even the cursor is refused: an *atomic* commit that changes only the cursor plane gets `-EBUSY`
while the overlay flip is pending on the same CRTC (observed 2026-11-29). `pending_probe` sends C
through the atomic ioctl, not the legacy cursor ioctl (read from source, `pending_probe.rs` uses
the same `AtomicModeReq`/`atomic_commit` path for C), so this is the atomic path's stall check,
exactly as [`kms-async-update-source.md`](kms-async-update-source.md) predicts for it (read from
source). `pending-probe-expect.py` prints nothing for this log and exits 0 — it has no replace
data to judge; the probe's own `VERDICT cursor_move_pending: refused errno=EBUSY` line is the
verdict (observed 2026-11-29).

## Q6 answer: `replace_pending` is `false` on BCM2712 HVS6, observed 2026-11-29

Measured on the board (observed 2026-11-29, kernel `6.18.50+rpt-rpi-2712`, CRTC 94, overlay plane
107):

1. A nonblocking commit that has not latched yet **cannot be replaced**. Any second nonblocking
   commit touching the same CRTC — whatever plane it names — returns `-EBUSY` at the ioctl, at
   once (5–8 us), until the first commit's flip event has been delivered. Three of three runs.
2. The refusal reports nothing else: no event for B, no change to the plane's committed state
   (`PLANE_FB ... shows=A`), no duplicate or merged event for A (`arrived=1`, `extra_events=0`).
   A `TEST_ONLY` of the refused state passes while pending, so the state itself is valid — only
   the timing is refused.
3. A **blocking** commit while pending is accepted without `-EBUSY`, waits inside the ioctl for
   the pending commit to latch (here 33280 us, about two vblank periods), and then both commits
   latch in order with one event each. So even blocking B does not *replace* A: both are shown.
4. An atomic cursor-only commit is refused the same way, so an atomic client has no async escape
   hatch while a commit is pending.

For the engine: `Capabilities::replace_pending` must stay `false` for HVS6 (and this is the same
value `Capabilities::default()` already uses, read from source
`crates/composition-core/src/caps.rs`); a backend commit refused with `EBUSY` is a *retry-later*
condition, not a planning refusal, and must not be reported as `Latched` — the `Latched` event
belongs to the commit whose flip event arrived. This settles Q6 for the measured kernel and
confirms the source-side prediction of [`vc4-replace-pending-source.md`](vc4-replace-pending-source.md)
("a second nonblocking atomic commit ... is refused at the ioctl with `-EBUSY`"; "a blocking
commit waits, it does not replace") and of [`drm-nonblock-commit-source.md`](drm-nonblock-commit-source.md)
(the `stall_checks` mechanism) (read from source); every observed line matches those predictions
(inferred). The kernel caveat of Q7 applies unchanged: this is the running kernel
`6.18.50+rpt-rpi-2712`, whose relation to the source pin is covered by
[`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md).

Flip/latch arithmetic for the same CRTC, for whatever consumes it: with each commit waited for,
8 commits gave 8 events, sequence +1 each, mean interval 16666 us, zero missed, zero extra
(observed 2026-11-29). A `Latched`-per-event mapping therefore has a 1:1 event basis on this
kernel.

## Not done here

- No downscale ladder, no extra plane-type sweep and no HDMI modes: not this item's scope. The
  modes half is already recorded in
  [`vc4-hvs-session-rpi5-modes-2026-11-28.md`](vc4-hvs-session-rpi5-modes-2026-11-28.md) and the
  scale/CRTC-arithmetic half in
  [`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md).
- No KVM picture: optional for this item, and no case leaves a committed picture standing (every
  case ends `RESTORE ok`) (inferred from `pending_probe.rs`).
- No second CRTC and no second output: the only connected connector is 35 (observed 2026-11-29).
- The legacy cursor ioctl was not exercised: `pending_probe`'s C is atomic (read from source);
  whether the legacy path behaves differently is tracked elsewhere as a source question, not
  measured here (inferred).
- One sample per blocking/cursor case (observed 2026-11-29); only `--replace` was run three times.

## Left as found

`display-guard.sh stop` had stopped nothing (`DISPLAY-GUARD none`), and `restore` reported the
same (exit 0); the five display units were `inactive` before and `inactive` after, so nothing was
started, stopped or enabled (observed 2026-11-29). The session directory, both binaries and the
guard copy were removed from the board's `/tmp`; afterwards `/tmp` held only the pre-existing
`systemd-private-*` and socket directories, and `HDMI-A-1` still read `connected` with first mode
`1920x1080` (observed 2026-11-29). No DRM, udev, seat or boot configuration was touched, no module
loaded, no reboot.
