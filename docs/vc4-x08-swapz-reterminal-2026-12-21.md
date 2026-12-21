# reTerminal (CM4, BCM2711, vc4): X-08 `twoplane --swap-z` board check at the integration tip, observed 2026-12-21

The X-08 board check that was never done: `twoplane --swap-z` on a vc4 board,
run at the integration tip `8d052963` on the Seeed reTerminal (Raspberry Pi
Compute Module 4, BCM2711, `vc4`). X-08 (read from source,
[`open-issues.md`](open-issues.md)): the swapped `EXPECT` block used to be
printed before `twoplane` found that the swap cannot run; the fix prints
`EXPECT phase=swapped skipped reason=fixed-zpos` instead, and a later commit
makes the `VERDICT` line say the swap was skipped. This page is the board
rerun of `--swap-z` on vc4 that the X-08 line of `open-issues.md` records as
not done ("No board rerun of `--swap-z` on vc4 was done in this item").
Earlier vc4 observations of the same fix are in
[`vc4-plane-reach.md`](vc4-plane-reach.md) (CM4, RPi4, RPi5, observed
2026-11-27/28). The A1-A6 regression of the same board session is
[`board-regression-reterminal-2026-12-21.md`](board-regression-reterminal-2026-12-21.md).

**The screen is not observed.** The KVM of this board is away, there is no
capture path of any kind, and nothing captures the DSI panel, so no picture of
the run on this page exists and no `camera-check.py` verdict exists
(**not observed** everywhere).

## Portability evidence only

This run is portability evidence (SoW §5.4, §10). It never counts toward M1,
M2 or M3: M1 is the i.MX95 Linux run, M2 the i.MX95 Zephyr comparison and M3
the AM62P run. No line of this page satisfies an acceptance condition of those
milestones, and none should be cited as doing so.

Tags: **observed 2026-12-21** (seen in this run; board `date -u`, which agreed
with the host UTC clock), **read from source** (file named), **inferred** (a
conclusion, not seen), **not measured** (not done).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `8d052963` (`8d052963e746ecee2d44fe927ff94955b35cc7cd`, tip of `main` this item started from; working tree clean) | observed 2026-12-21 |
| Build | `scripts/cross-aarch64.sh --locked -p composition-drm --example probe --example twoplane` (`toolchain: active, target: aarch64-unknown-linux-musl, rustc 1.100.1 (20ddd0171 2026-11-25)`, linker rust-lld of the active toolchain). `probe` 747000 bytes, sha256 `477252723c650fb26237a9998996c376ebee622fa68e2fd2d85b8fb26f1655a1`; `twoplane` 980608 bytes, sha256 `3a64ddb724eb66e9b01d177bcabf63f8210197861b198df270281f7c618e0abd`; `file(1)` on both: "ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped". The same sha256 on the board after the copy | observed 2026-12-21 |
| Board | Raspberry Pi Compute Module 4 Rev 1.0 (`/proc/device-tree/model`), in a Seeed reTerminal | observed 2026-12-21 |
| Kernel | `6.12.47+rpt-rpi-v8` (`uname -r`), the same as on 2026-12-11/12/19 | observed 2026-12-21 |
| DRM device | `/dev/dri/card0`, driver `vc4` (`probe`: `device /dev/dri/card0, driver vc4`; `twoplane`: `DRIVER vc4 version 0.0.0 date 0 desc Broadcom VC4 graphics`). `card1` is the v3d GPU and was not touched | observed 2026-12-21 |
| Outputs | `probe`: output 0 CRTC 102 1920x1080 @ 60.000 Hz (HDMI-A-1), output 1 CRTC 90 720x1280 @ 60.000 Hz (DSI-1); both connectors read `connected` in sysfs. `twoplane` used its default output 0: `MODE 1920x1080@60.000Hz output 0 (crtc 102) of 2` | observed 2026-12-21 |
| User | the board's ordinary user through the `video` group; no `sudo` was used | observed 2026-12-21 |
| Capture | **none**: the KVM is away and nothing captures the DSI panel. The screen is not observed for the run of this page | observed 2026-12-21 |
| Serial console | leased, not used: ssh worked throughout | observed 2026-12-21 |
| Board time | found state 06:44:00, guard stop 06:44:09, `probe` 06:44:11, `twoplane` `DATE 2026-12-21T06:44:15Z` to exit 06:44:25 (all `date -u`, host UTC) | observed 2026-12-21 |

## State the board was found in

At 06:44:00 UTC, before anything was copied (observed 2026-12-21,
[`board-before.txt`](board-regression/reterminal-2026-12-21/board-before.txt)):

- `/proc/uptime` 172541.31 s at 06:44:00, so the board booted at about
  06:48 UTC on 2026-12-19 (inferred from the uptime; this item did not reboot
  it). That is the same boot as the 2026-12-19 A4/A6 session, which inferred
  the same boot time from its own uptime reading
  ([`board-scenarios-a4-a6-reterminal-2026-12-19.md`](board-scenarios-a4-a6-reterminal-2026-12-19.md));
- `display-manager`, `lightdm`, `gdm`, `sddm`, `greetd`, `weston`,
  `slint-launcher`: all `inactive`; `slint-launcher` `disabled`; no compositor,
  `twoplane`, `probe` or `drm-harness` process (`pgrep` exit 1);
- connectors `DSI-1 connected`, `HDMI-A-1 connected`, `HDMI-A-2 disconnected`,
  `Writeback-1 connected`. The `Writeback-1 connected` reading differs from the
  `Writeback-1 unknown` of the 2026-12-19 page; nothing in this session
  explains it and it was not examined (not measured);
- `/tmp` held `.font-unix`, `.ICE-unix`, five `systemd-private-*` directories,
  `.X11-unix`, `.XIM-unix`; dmesg 722 lines;
- `sh scripts/drm-holders.sh` piped over ssh: `HOLDER none`, and no `CLIENT`
  row with master `y` — nobody held DRM master.

`display-guard.sh detect` printed nothing (exit 0); `stop` printed
`DISPLAY-GUARD none`, `stop exit 0`, and wrote an empty state file (0 bytes) at
the absolute path under `/tmp` that the work directory has
([`display-stop.txt`](board-regression/reterminal-2026-12-21/display-stop.txt),
written from the stdout of that ssh call). Nothing had to be stopped.

## The run

Commands (observed 2026-12-21), with the ssh destination written `<board>` and
the board work directory `$W` (a `mktemp -d` directory under `/tmp`; `probe`,
`twoplane`, `drm-harness`, `board-scenarios.sh` and `display-guard.sh` were
copied into it and made executable with `chmod +x` after the copy, per the run
rule):

```
ssh <board> -- 'sh $W/display-guard.sh detect; sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- '$W/probe /dev/dri/card0'
ssh <board> -- '$W/twoplane /dev/dri/card0 --swap-z'
```

`probe` (observed 2026-12-21, verbatim lines):

```
device /dev/dri/card0, driver vc4
output 0: crtc 102 1920x1080 @ 60.000 Hz
output 1: crtc 90 720x1280 @ 60.000 Hz
KEPT output=0 crtc=102 primary=91 overlay=127,138,149,160,171,182,193,204,215,226,237,248 cursor=688 dropped_reachable=259,270,281,292
KEPT output=1 crtc=90 primary=79 overlay=127,138,149,160,171,182,193,204,215,226,237,248 cursor=677 dropped_reachable=259,270,281,292
```

Both primary planes read `zpos fixed 0` in the `probe` plane list (observed
2026-12-21), the fixed zpos of vc4 that makes the swap unrunnable (read from
source, [`vc4-plane-reach.md`](vc4-plane-reach.md)). The `KEPT` lines show the
X-09 behaviour: 16 planes kept in all (79, 91, the 12 overlays 127 to 248, the
cursors 677 and 688), every one of them reaching at least one probed output,
and the four reachable overlays 259, 270, 281, 292 dropped by the 16-plane cap
(inferred from the two `KEPT` lines and the plane list).

`twoplane /dev/dri/card0 --swap-z` (observed 2026-12-21), the lines this page
is about, verbatim and in printed order:

```
PLAN from frame 0:
  layer 0 (background) -> plane 91 Primary zpos 0 src 0,0 1920x1080 dst 0,0 1920x1080
  layer 1 (overlay) -> plane 127 Overlay zpos 1 src 0,0 384x540 dst 960,270 384x540
SWAPZ skipped: a plane of the plan has a fixed zpos
EXPECT phase=swapped skipped reason=fixed-zpos
RESULT frames=600 committed=600 latched=600 released=1198 dropped=0 late=0 period_ms=16.667 latch_interval_mean_ms=16.663 latch_interval_max_ms=16.809 elapsed_s=9.987
RELEASE after the run: released 1200 of 1200 buffer uses, 0 still on screen
VERDICT twoplane: PASS 600 frames on two planes, 600 latched, 1198 released, 0 late, driver vc4 mode 1920x1080@60.000Hz, swapz=skipped(fixed-zpos)
```

The full output also carries the eight `EXPECT phase=normal` lines between the
`SWAPZ skipped` line and the skipped-swap `EXPECT` line, the `DATE`, `KERNEL`,
`DEVICE`, `DRIVER`, `PROFILE`, `MODE`, `PLANE`, `BUFFERS` and `GEOMETRY` lines
before the plan, and `twoplane exit 0` (observed 2026-12-21). No unmarked
`EXPECT phase=swapped` line was printed (observed 2026-12-21).

## Verdict

- **The X-08 fix holds on this board at the integration tip** (observed 2026-12-21):
  `twoplane --swap-z` printed the one marked line
  `EXPECT phase=swapped skipped reason=fixed-zpos` after the `SWAPZ skipped`
  line, and no unmarked swapped `EXPECT` block.
- **The VERDICT line says the swap was skipped** (observed 2026-12-21): it ends
  with `swapz=skipped(fixed-zpos)`. This answers the question the 2026-11-28
  CM4 run left open in [`vc4-plane-reach.md`](vc4-plane-reach.md) ("The
  `VERDICT` line still does not say that `--swap-z` was skipped"): at this tip
  it does, on this board. The RPi4 post-fix run of 2026-11-28 showed the same
  field (observed 2026-11-28, same page).
- The run itself passed: 600 frames, 600 latched, 0 dropped, 0 late, exit 0
  (observed 2026-12-21).
- The plan is the same two planes the earlier CM4 post-fix runs used (primary
  91 bottom, overlay 127 top; observed 2026-12-21, compared with observed
  2026-11-27/28 in [`vc4-plane-reach.md`](vc4-plane-reach.md)). The drawing
  itself is on the HDMI output, as in the 2026-11-28 CM4 session (there
  640x480@75, the KVM's console mode) and the 2026-12-11/12/19 sessions
  (1920x1080@60); the 2026-11-27 runs drew on the DSI panel instead, because
  HDMI was disconnected then (observed 2026-11-27/28, same page).
- The screen content of the run is **not observed** (no capture path); the
  `EXPECT phase=normal` lines were not checked against a picture
  (**not measured**).

## End state

The display was inactive before and after (display-guard stopped nothing, so
nothing had to be restored): `restore` printed `DISPLAY-GUARD none` and
`restore exit 0`, and all seven units were `inactive` after, as at found
([`display-restore.txt`](board-regression/reterminal-2026-12-21/display-restore.txt)).
`slint-launcher` stayed `disabled`. No `drm-harness`, `twoplane` or `probe`
process was running after (pgrep exit 1). The connectors were unchanged
(`DSI-1 connected`, `HDMI-A-1 connected`, `HDMI-A-2 disconnected`,
`Writeback-1 connected`). dmesg held 722 lines after the run, the same as at
found: the X-08 run added no kernel line (observed 2026-12-21).

The work directory was removed and `/tmp` listed exactly the same 11 entries
(with `.` and `..`) as at found; `diff` of the two listings was empty
([`board-after.txt`](board-regression/reterminal-2026-12-21/board-after.txt);
[`board-before.txt`](board-regression/reterminal-2026-12-21/board-before.txt)).

A final ssh check at 06:53:02 UTC, after the cleanup and the regression run of
the same session, confirmed all of it again: `/tmp` identical (no `/tmp/rg.*`
directory left), the seven units `inactive`, `slint-launcher` `disabled`, no
compositor or harness process, the four connectors as found, dmesg 722 lines
([`final-check.txt`](board-regression/reterminal-2026-12-21/final-check.txt)).
The board is as it was found (observed 2026-12-21).

No package was installed, no module loaded, no unit enabled, disabled, started
or stopped, no DRM, udev, seat or boot configuration changed, and the board was
not rebooted.

## Not measured

- The screen: no picture of the `twoplane` run exists (no capture path; the KVM
  is away and nothing captures the DSI panel). **Not observed.**
- `camera-check.py` and any `EXPECT`-file check of the normal phase: not run,
  because there is no picture. **Not measured.**
- The DSI-1 output (output 1): `twoplane` used output 0; the DSI panel was not
  driven by this run. **Not measured.**
- The `Writeback-1 connected` sysfs reading: not examined. **Not measured.**