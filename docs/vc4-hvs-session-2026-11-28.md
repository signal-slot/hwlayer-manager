# VC4 HVS sessions on the Pi 5 and the reTerminal CM4: downscale floor, overlay `replace_pending`, kernel-tag source check

Dated 2026-11-28 (host UTC, 23:10 to 23:20). Follows the earlier sessions
([`vc4-hvs-session-rpi5-scale-2026-11-28.md`](vc4-hvs-session-rpi5-scale-2026-11-28.md),
[`vc4-hvs-session-cm4-scale-2026-11-28.md`](vc4-hvs-session-cm4-scale-2026-11-28.md),
[`vc4-hvs-session-cm4-pending-basic-2026-11-28.md`](vc4-hvs-session-cm4-pending-basic-2026-11-28.md))
and answers what those left open in [`hvs-backend-design.md`](hvs-backend-design.md) §7:
Q1 (the downscale floor below 0.5), Q6 (an overlay-plane commit replaced before its flip
event, on the Pi 5, and on the CM4 HDMI output), Q7 (do the source rows match the boards'
kernels) and Q10 (still open). Tags: **observed** = measured on the board on the stated date;
**read from source** = read in the named file at the named commit; **inferred** = drawn from
those. These runs are portability evidence and count toward no milestone (M1, M2, M3).

## Setup

| Item | Pi 5 (BCM2712, HVS6) | reTerminal CM4 (BCM2711, HVS5) |
|---|---|---|
| Kernel | `6.18.50+rpt-rpi-2712 #1 SMP PREEMPT Debian 1:6.18.50-1+rpt1 (2026-09-11)` | `6.12.47+rpt-rpi-v8 #1 SMP PREEMPT Debian 1:6.12.47-1+rpt1 (2025-09-16)` |
| Device | `/dev/dri/card1`, `vc4` | `/dev/dri/card0`, `vc4` |
| Output used | HDMI-A-1, CRTC 94, 1920x1080@60 (running mode, no modeset) | HDMI, CRTC 102, running mode 640x480@75 (no modeset); the DSI panel was not touched |
| Plane used | overlay 107 (primary 83 below it) | overlay 127 (primary 91 below it) |
| Display manager | `display-manager`, `lightdm`, `gdm`, `sddm` all `inactive` before and after; nothing was stopped, so `scripts/display-guard.sh` was not needed | `display-manager`, `lightdm`, `gdm`, `sddm`, `weston` all `inactive` before and after |
| Tools | `probe`, `props`, `scale_probe`, `pending_probe` and the new `downscale_probe` of `composition-drm`, cross-built `aarch64-unknown-linux-musl` (`rust-lld`), copied to `/tmp`, run with `sudo`, removed afterwards | `probe`, `scale_probe`, `pending_probe`, `downscale_probe`, same build and cleanup |
| `hvs_underrun` | `0` after (read through debugfs) | not read |

All of the above: observed 2026-11-28. Both boards were left as found: only systemd private
directories remain in `/tmp`. The Pi 5's KVM and the reTerminal's (nonexistent) camera were not
used; none of these questions needs a picture.

## Q1: the downscale floor below 0.5 (observed 2026-11-28)

`scale_probe` stops at 0.5 on the downscale side. `downscale_probe`
(`crates/composition-drm/examples/downscale_probe.rs`, new, host-tested, `TEST_ONLY` only) puts a
whole 1920x1080 source on one overlay at 0,0 and shrinks the destination by ratios up to the
one-pixel destination, per axis and on both. A run with `--max-ratio 4096` on each board:

```text
RESULT plane=107 kind=Overlay format=XR24 max_ratio_h=1920.0000+ max_ratio_v=1080.0000+ max_ratio_both=1080.0000+   (Pi 5)
RESULT plane=127 kind=Overlay format=XR24 max_ratio_h=1920.0000+ max_ratio_v=1080.0000+ max_ratio_both=1080.0000+   (CM4)
```

`TEST_ONLY` rejects no downscale at all, down to a one-pixel destination, on either generation
(observed 2026-11-28), and upscale was likewise accepted up to 256x on both
(`scale_probe --max-factor 256`, observed 2026-11-28). The kernel's own scale check is no
limit here: the plane check calls `drm_atomic_helper_check_plane_state` with min 1 and max
`INT_MAX` (`vc4_plane_setup_clipping_and_scaling`, read from source in `vc4_plane.c` at
`rpi-6.18.y` 6.18.50 and `rpi-6.12.y` 6.12.47, same lines in both).

**But accepted is not safe above 31:1.** The same runs wrote kernel `WARNING` lines at
`vc4_write_tpz` (`vc4_plane.c`) from `vc4_plane_atomic_check`, during `TEST_ONLY` requests. To
find where they start, `downscale_probe --max-ratio N` was run for N = 16, 31, 32, 40, 64 and the
count of new `vc4_write_tpz` warnings in `dmesg` was read after each:

| `--max-ratio` | new warnings, Pi 5 | new warnings, CM4 | requests accepted / rejected (both boards) |
|---|---|---|---|
| 16 | 0 | 0 | 30 / 0 |
| 31 | 0 | 0 | 33 / 0 |
| 32 | 2 | 2 | 33 / 0 |
| 40 | 4 | 6 | 36 / 0 |
| 64 | 4 | 6 | 36 / 0 |

(observed 2026-11-28; the earlier unlimited run left 22 warnings on the CM4 and some on the
Pi 5, so `dmesg` on both boards now holds `vc4_write_tpz` traces dated 2026-11-28 that are ours.)
The threshold is a ratio of 32. Cause, read from source: the TPZ scale field is
`SCALER_TPZ0_SCALE_MASK = VC4_MASK(28, 8)`, 21 bits (`vc4_regs.h`, same line content at 6.12.47
and 6.18.50), and `VC4_SET_FIELD` does `WARN_ON(!FIELD_FIT(...))` before it masks the value. The
scale is a 16.16 value of source over destination, so 21 bits hold ratios below 32.0. At 32:1 or
more the driver warns and programs a truncated scale: the commit is accepted and wrong
(inferred from the field width and the warning count; the picture was not looked at).

For the profile: the 2x downscale claim in `crates/composition-drm/src/profile/vc4.rs` is far
inside the measured range and stays. A planner that wants to use more must stay below 32:1
whatever `TEST_ONLY` says; that cap is not in the profile today, and it is recorded here as a
finding, not changed (the profile is held by another plan).

## Q6: overlay `replace_pending` (observed 2026-11-28)

The earlier record used the primary flip path (and, on the CM4, a DSI overlay). This run puts
the overlay on the HDMI CRTC of each board with `pending_probe --plane ID --replace`: commit A
nonblocking with an event, a `TEST_ONLY` of B, then B before A's event.

```text
Pi 5   A commit=ok  B_TEST_ONLY commit=ok  B commit=EBUSY errno=16  EVENTS arrived=1 expected=1 a_event=yes b_event=n/a
       PLANE_FB plane=107 fb=684 shows=A   VERDICT replace_pending: refused errno=EBUSY   RESTORE ok
CM4    A commit=ok  B_TEST_ONLY commit=ok  B commit=EBUSY errno=16  EVENTS arrived=1 expected=1 a_event=yes b_event=n/a
       PLANE_FB plane=127 fb=728 shows=A   VERDICT replace_pending: refused errno=EBUSY   RESTORE ok
```

So an overlay commit that has not latched cannot be replaced on either generation: the second
commit is refused with `EBUSY`, `TEST_ONLY` for it passes (the refusal is a commit-time one),
and the first commit's flip completes with exactly one event. As a blocking commit,
`--replace-blocking`, B is accepted after waiting for A: `commit=ok` after 33277 us on the Pi 5
and 26773 us on the CM4, with two events (`a_events=1 b_events=1`). On the Pi 5 a cursor-plane-only
commit sent before A's event is also refused with `EBUSY` (`--cursor-move`: `C commit=EBUSY
plane=657`). `--flips 20` gave `submitted=20 events=20 missed=0 seq_gaps=0` with a mean interval of
16666 us on the Pi 5 (60 Hz) and 13333 us on the CM4 (75 Hz). The profile's `replace_pending:
false` for both generations is confirmed for overlays too.

## Q5 again, from `props` on the Pi 5 (observed 2026-11-28)

Counting the 56 planes by type and `possible_crtcs`: 4 primaries (one per CRTC), 4 cursors
(635, 646, 657, 668, one per CRTC), 16 overlays on CRTCs 1 to 3 (ids 107 to 272) and 32 overlays
on CRTC 0 (283 to 624). This is the arithmetic already recorded; it agrees. The engine's view
of HDMI-A-1 keeps primary 83, overlays 107 to 250 and cursor 657, and drops overlays 261 and 272
(`KEPT ... dropped_reachable=261,272`, `probe`).

## Q7: the source rows against the running kernels (read from source, 2026-11-28)

[`vc4-rk-kernel-compare.md`](vc4-rk-kernel-compare.md) compared by commit history. This is the
direct comparison. `Makefile` at the two tags says `6.18.50` and `6.12.47`
(`raspberrypi/linux` `cff533aec2fa601846766b32ff57204e0a61bed7` for tag `stable_20260911` and
`359f37f0faefb712add32a39f98751aea67d5c1f` for tag `stable_20250916`), the same versions the boards
report; their package dates match the tag dates (inferred: the Debian package is built from the
tag of the same date, the tag itself was not verified against the package). The files of
`drivers/gpu/drm/vc4/` were fetched from those two commits and from the design's pin
`16ae2649dcfadf9d81445b1177a3191efa3cb82e` and compared line by line (changed lines, `diff`
count of `<` and `>`):

| File | 6.18.50 vs pin | 6.12.47 vs pin | 6.12.47 vs 6.18.50 |
|---|---|---|---|
| `vc4_plane.c` | 293 | 378 | 147 |
| `vc4_hvs.c` | 116 | 254 | 138 |
| `vc4_kms.c` | 2 | 63 | 61 |
| `vc4_crtc.c` | 14 | 59 | 45 |
| `vc4_drv.h` | 4 | 43 | 39 |
| `vc4_hdmi.c` | 41 | 499 | 466 |

The rows the profile and the design actually rely on were then read at each of the three
commits (read from source): the scale check (`drm_atomic_helper_check_plane_state(..., 1,
INT_MAX, ...)`), the rotation property (`ROTATE_0 | ROTATE_180 | REFLECT_X | REFLECT_Y` on
every plane), `load_tracker_enabled` set only in the gen 4 branch, and the HDMI variant
`max_pixel_clock` values (162 MHz, 600 MHz, `HDMI_14_MAX_TMDS_CLK` 340 MHz, 600 MHz, 600 MHz).
All of them are the same at all three, apart from line numbers. So the files differ, but the
rows of the design that were checked do not: for those rows the running kernels match the pin.
The 293 lines in `vc4_plane.c` between the Pi 5's kernel and the pin were not read hunk by hunk,
so rows outside the list above stay as `vc4-rk-kernel-compare.md` rated them. (The `props` dumps
print the current rotation value, `rotate-0`, not the supported set, so the rotation row is
source only.)

## Q10: still open

`/sys/class/drm/card1-HDMI-A-1/modes` lists nothing above 1920x1080 (20 modes, EDID of the
attached sink) and HDMI-A-2 is disconnected (observed 2026-11-28), so a 4K or 600 MHz
limit cannot be shown with this sink. Source: the BCM2712 variants carry
`max_pixel_clock = 600000000` at the pin, 6.18.50 and (for the HDMI 2.0 variants) 6.12.47
(read from source, `vc4_hdmi.c`), and `vc4_hdmi_mode_valid` refuses a clock above it and above
340 MHz when HDMI 2.0 is not enabled. Measuring it needs a `mode_test` run with a 4K-capable sink (read from source)
or a synthetic mode; neither exists here.

## Not done here

- No picture was taken (no KVM check): none of these questions is about what is shown.
- The NanoPC-T6 could not be reached in this task; see
  [`rk3588-vop2-session-2026-11-28b.md`](rk3588-vop2-session-2026-11-28b.md).
- `scripts/vkms-vm-test.sh` for the new example: see the commit message and the report.
