# NanoPC-T6: why the KVM shows stripes, 2027-01-01

Plan #506, item `t6-picture`. The stills of the
[earlier page](presented-extra-nanopc-t6-2027-01-01.md#the-picture-not-measured) showed stripes instead of the harness
scene. This page finds out why and says what the presented-modes session on this board can do.

**A CPU blend is not hardware composition.** The pictures here are portability evidence and never count toward M1, M2 or
M3. No timing is reported.

Tags: **observed 2027-01-01** (printed or captured in this session, or computed from such a capture), **inferred**,
**read from source**, **not measured**. Host names, addresses and serial numbers are left out.

## Result

- **The board's output is right; the KVM misreads it.** The board sends 1920x1080, the KVM returns 1024x768. The stills
  are the 1920x1080 picture, 2 bytes per pixel, cut into rows of 1024 pixels (observed 2027-01-01 for the arithmetic
  below; inferred as the cause).
- **The stills do change with the scene**, and the top 409 of 1080 lines can be put back together from one still
  ([how](#how-to-get-a-still)). In four stills of the composed frame, the rectangle and every visible bar are exactly
  where the harness draws them (observed 2027-01-01).
- **No directly valid still was obtained.** Why the KVM holds 1024x768, and what makes it let go, is not measured.
- **The KVM stopped answering** when the harness's `modeset` scenario changed the output to 1280x720, and was still down
  at the end of this session ([below](#the-kvm-stopped-answering)). Until it answers again, no still of any kind is
  possible on this board.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Source | `a49871233cfb`, no code changed | observed 2027-01-01 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`; sha256 `712503b5b832f4a3d46f0ae00872bb39e187bd32d07a6f2b64273e98334318e1` on host and board, the same binary as the earlier page's | observed 2027-01-01 |
| Kernel | `6.18.55-current-rockchip64` | observed 2027-01-01 |
| Display clients | none: `display-guard.sh detect` printed nothing, `display-manager` inactive, no process held a DRM node. The text console was on plane 33 | observed 2027-01-01 |
| Governor | `ondemand` on all three policies; not changed | observed 2027-01-01 |
| KVM | `cube_screenshot` only. No key, mouse input or setting was sent | observed 2027-01-01 |

## What the board sends and what the KVM returns

| | Board (DRM state and EDID) | KVM | Tag |
| --- | --- | --- | --- |
| Connector | `HDMI-A-1`, connector 84, CRTC 81, connected | not reported | observed 2027-01-01 |
| Size | 1920x1080, total 2200x1125, 60 Hz | `width` 1024, `height` 768 in every answer | observed 2027-01-01 |
| Pixel clock | 148.5 MHz, TMDS character rate 148.5 MHz | not reported | observed 2027-01-01 |
| Colour on the link | RGB, 8 bits, limited range | not reported; the layout below is 2 bytes per pixel, so the KVM converts to 4:2:2 | observed 2027-01-01; the conversion is inferred |
| Framebuffer | XR24 linear 1920x1080, console and harness alike | | observed 2027-01-01 |
| EDID of the KVM | preferred 1920x1080 at 148.5 MHz; 1024x768 is one of the other modes it offers | | observed 2027-01-01 |

The mode was 1920x1080 at every read of the DRM state outside the `modeset` run. The tool has no call that reports the
KVM's input, so the size of its still is all it says.

## Why it looks like stripes

If a 1920-wide picture is stored line after line and read back 1024 pixels per row, then:

| Prediction (inferred) | Seen in the stills taken during the run (observed 2027-01-01) |
| --- | --- |
| the red rectangle, which starts at line 270, starts at row 270 x 1920 / 1024 = 506.25 | red starts at row 506 |
| a vertical bar moves left by 1920 - 1024 - 1024 = -128 pixels per line, so a 32-pixel bar becomes columns 128 pixels apart, made of 32-pixel dashes | eight columns 128 pixels apart, dashes 32 pixels wide |
| 1024 x 768 pixels hold 409.6 lines of 1920 | the unfolded still has lines 0 to 408 |

**Two layouts were seen.** The first idle still of this session, and all five of the earlier page, look different: fine
olive stripes. There the JPEG's brightness holds the raw bytes, colour and brightness alternating, so one line is 3840
bytes and a 16-line text row repeats every 16 x 3840 / 1024 = 60 rows, as seen. Taking every second byte gave readable
console text or the harness's bars (observed 2027-01-01). In that layout only 204 lines fit, and they do not start at
line 0 of the picture. All stills from 13:26:55 on had the first layout. Why it changed is not measured.

**Correction to the reading of the earlier page** (that page is not edited): its stills do contain scenes, but late ones.
`still-during-1.jpg`, taken during its run, unfolds to the text console, and `still-after-idle.jpg`, taken 19 s after its
run, unfolds to the harness's rectangle and bars (observed 2027-01-01). So the capture also lags, as
[seen on this board before](../rk3588-vop2-session-2026-12-14.md).

**Most likely cause (inferred):** the KVM's capture kept a 1024x768 size that does not belong to its present input.
Its stills of this board were 1920x1080 up to 2026-12-29
([page](rk3588-nanopc-t6-metrics-2026-12-29.md)), and the board was booted on 2026-12-31 at 01:32 UTC (observed), so the
size changed between those stills and 2027-01-01. Whether the boot, a KVM setting or a fault in its detection did it is
not measured.

## The composed frame

Run: `rotate`, 700 frames with today's in-place blend, 13:26:30 to 13:28:00 UTC, exit 0 (observed 2027-01-01):

```sh
taskset -c 4 drm-harness --device /dev/dri/card0 --source kernel-lease --planes=57 --precompose --frame-records --frames 700 rotate
```

The lease was primary plane 33 and Esmart plane 57, and the plan was `plan step=rotate layers=2 assigned=1 planes=57`.
During the run plane 57 was the only plane in use, with a 1920x1080 XR24 framebuffer of `drm-harness`.

The harness draws the bar of frame `n` at column `8n mod 1889` of the background and `480 + (8n mod 929)` inside the
rectangle (read from source: `tools/drm-harness/src/scenarios.rs`, `rotate`; lines counted from the top, columns from the
left). Unfolding each still gives the bars in columns (observed 2027-01-01):

| still | background bar, above the rectangle | `n` from it (inferred) | rectangle bar, predicted | rectangle bar, seen |
| --- | --- | --- | --- | --- |
| [`still-during-1.jpg`](nanopc-t6-kvm-picture-2027-01-01/still-during-1.jpg) | 1368 to 1399 | 171 | 919 to 950 | 919 to 950 |
| [`still-during-2.jpg`](nanopc-t6-kvm-picture-2027-01-01/still-during-2.jpg) | 1400 to 1431 | 175 | 951 to 982 | 951 to 982 |
| [`still-during-3.jpg`](nanopc-t6-kvm-picture-2027-01-01/still-during-3.jpg) | 1432 to 1463 | 179 | 983 to 1014 | 983 to 1014 |
| [`still-during-4.jpg`](nanopc-t6-kvm-picture-2027-01-01/still-during-4.jpg) | 231 to 262 | 265 | 742 to 773 | 742 to 773 |

Each `n` is the only one below 700 that fits. The rectangle starts at line 270 and column 480 in all four, and it covers
the background bar: in still 3 only columns 1440 to 1463 of that bar, right of the rectangle, show in its lines. So both
layers are present, in the right order and from the same frame, in the part that can be seen (inferred).

![Unfolded still 1](nanopc-t6-kvm-picture-2027-01-01/still-during-1-unfolded.png)

Also unfolded: [still 4](nanopc-t6-kvm-picture-2027-01-01/still-during-4-unfolded.png).

Limits of an unfolded still:

- **Only lines 0 to 408.** That is 139 of the rectangle's 540 lines. Its lower and right-bottom parts are not measured.
- **Colour is not usable below line 270.** The JPEG shares colour between neighbouring rows, which here come from
  different parts of a line, so red and blue bands appear in the rectangle and beside it. Brightness is right. Above line
  270, where neighbours have the same colour, the background reads about (1, 29, 128), a dark blue.
- Faint repeated dashes beside the bars come from the same mixing and from JPEG compression (inferred).

## The KVM stopped answering

To see whether a mode change makes the KVM detect its input again, the harness's own scenario was run once. It restores
the mode itself:

```sh
drm-harness --device /dev/dri/card0 --source master --seconds 35 --mode 1280x720@60 modeset
```

| Time (UTC) | What | Tag |
| --- | --- | --- |
| 13:28:18 | last still taken, console, 1024x768 | observed 2027-01-01 |
| 13:28:26 to 13:29:02 | `modeset` run, 1280x720 and back to 1920x1080, exit 0 | observed 2027-01-01 |
| from 13:28:46 | the first request was accepted and then closed without an answer; from then on every connection was refused | observed 2027-01-01 |
| about 13:33 | still refused, about 4 minutes after the mode was restored; last try | observed 2027-01-01 |

The board still reads the KVM as connected and sends 1920x1080. The most likely reading is that the KVM's service
crashed on the change of input size (inferred from the order of events; its logs were not read). Nothing was done to
restart it, because restarting devices is outside this item. So whether a mode change cures the 1024x768 size is not
measured. On 2026-12-19 the same KVM kept working through a
`modeset` run to 1920x1080@50, which keeps the size ([page](../board-regression-nanopc-t6-2026-12-19.md)).

## How to get a still

For the presented-modes session on this board:

1. **First, somebody with access to the KVM must get its service running again.** Restarting the KVM may also cure the
   size (not measured). If stills are still 1024x768 afterwards, the next thing to look at is the KVM's own capture
   resolution setting: it should follow the input or be 1920x1080. This session did not see or change that setting.
2. **Before the runs, take a still and check its size.** If it is 1920x1080, use stills as on the other boards: several
   per mode, at different `quality` values, and trust a late one, because the capture lags.
3. **If it is 1024x768 with dashes on dark blue, unfold it** with the lines below. Check that the rectangle starts at line
   270 and column 480 and that both bars give the same `n`. Write that lines 409 to 1079, and colours below line 270, are
   not measured. Two modes can be compared only on brightness and only in those lines.
4. **If it is 1024x768 with fine olive stripes**, do not use it. Take another one later in the run.
5. **If the KVM does not answer, the picture stays not measured.** The timing runs do not need it.
6. **Do not run `modeset` or any other mode change on this board while stills are needed.**
7. **Never commit a still of the text console, folded or not.** It unfolds to readable text, which can hold identifiers,
   and a text scan does not see it. Take committed stills late in a run and unfold them first to check.

```python
import sys
import numpy as np
from PIL import Image

pixels = np.asarray(Image.open(sys.argv[1]).convert("RGB")).reshape(-1, 3)
lines = len(pixels) // 1920
Image.fromarray(pixels[: lines * 1920].reshape(lines, 1920, 3)).save(sys.argv[2])
```

## Stills

| file | taken (UTC) | what it shows |
| --- | --- | --- |
| `still-during-1.jpg` to `-3.jpg` | 13:26:55 to 13:26:57, 25 s into the run | the folded scene, as returned by the KVM |
| `still-during-4.jpg` | 13:27:09 | the same, later frame |
| `still-during-1-unfolded.png`, `-4-unfolded.png` | computed | lines 0 to 408 of the scene |
| not committed: one before the run (13:25), two after it (13:28:15 to 13:28:18) | | the folded text console; the first was unfolded and its text holds an identifier |

The committed stills were looked at, folded and unfolded: no text and no identifier in them (observed 2027-01-01).

## VERDICT lines

Observed 2027-01-01:

```
run1: VERDICT rotate PASS 700 frames, 3 buffers per plane, 1399 releases in order, 0 dropped, 4651 missed vblanks; composed 700 (layer 1 into layer 0, 362880000 pixels)
modeset720: VERDICT modeset PASS 1920x1080@60 -> 1280x720@60: 61 commits latched before, 2101 after the switch; 1920x1080@60 restored
```

## End state

Read back at 13:31:58 UTC after the temporary directory was removed (observed 2027-01-01):

- Display clients as found: none. The text console is on plane 33 again, `HDMI-A-1` connected and enabled at 1920x1080
  and 148.5 MHz.
- Governor `ondemand` on all three policies, as found. No harness process left, no failed unit.
- Temporary directory removed. Nothing installed, no module loaded (same module count), no reboot, no boot setting
  changed. The kernel log had 907 lines before the runs and at the end.
- **Not as found: the KVM does not answer.** No KVM setting, EDID or firmware was changed.

## Not measured

- A still in the KVM's right size, and the composed frame below line 408.
- Why the KVM holds 1024x768, why its stills had two layouts, and why its service stopped.
- Whether a restart of the KVM or a changed setting cures the size.
