# STM32MP257F-DK: CRC-based pixel check for sessions without a picture (runbook)

Date of writing: 2026-11-28. **A host-written procedure. Nothing here was run and no board was touched.** It is built only from two notes of this repository: [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md) (the "CRC note") and [`stm32mp257-session-c-runbook.md`](stm32mp257-session-c-runbook.md) (the "session C runbook"). No kernel source was read for it. Tags: **read from source** means the CRC note says so (and that note says which rows were carried over, not re-read); **inferred** is a conclusion of the CRC note or of this runbook. No statement is tagged as a measurement. These runs are portability evidence only and count toward neither M1, M2 nor M3.

Use this runbook only when the KVM capture still fails (the picture items of session C stay "not run, no picture"). It replaces the colour and quadrant verdicts with *applied / different / unstable* verdicts. It does not replace them with colour verdicts.

## 0. Device rules and the debugfs gate

- ssh plus KVM only; the console is read only; no reboot, no flashing, no change to boot media, U-Boot, DRM, udev or seat configuration, no module load.
- Stop `weston-graphical-session` and `seatd-weston` only for a run. Afterwards `systemctl is-active weston-graphical-session seatd-weston` must print `active` twice (restore step of the session C runbook, section 2). If not, start both again; never reboot.
- Binaries go to a directory under the board's `/tmp` and are removed afterwards. Record host UTC times (the board clock is not synchronised). No board address, host name, relay URL or id goes into a file; `<board>` stands for the ssh target.
- **debugfs needs root and may be absent in the board image.** The CRC files live under `/sys/kernel/debug/dri/<minor>/`. Step C0 below checks this. **If debugfs is not mounted, the path is missing, or `crc/control` does not exist, the runbook stops there and records "not available"** for every CRC row, with the reason. Do not mount debugfs and do not try another way. (The CRC note, section 4, infers that a missing `crc/control` can also mean the RIF firewall removed `caps.crc`; inferred only.)
- **Conflict with the session C runbook, section 0**, which says "no debugfs write". The CRC readout needs one write (`auto` to `crc/control`, CRC note section 2) and opening `crc/data`. The CRC note's "Possible board use" says this needs the owner's approval first. Open row O1. Without that approval no run starts.

## 1. Reading the CRC (common to all checks)

All of this is **inferred** from the generic DRM interface (CRC note, section 2); sessions A and B used the same path.

| What | Value |
| --- | --- |
| Directory | `/sys/kernel/debug/dri/<minor>/crtc-<m>/crc/`, `<minor>` the card's DRM minor, `<m>` the CRTC index; the earlier sessions used `crtc-0` |
| Control file | `crc/control`; write the source name `auto`, the only source the CRC note names (read from source, `ltdc.c:1488-1491`, via the transform note; whether other names are accepted is open row O2) |
| Data file | `crc/data`; one line per frame: frame counter then the value. One 32-bit value per frame for the whole output, all layers and background blended (no region: read from source; one value: inferred) |
| Settle | Skip frames after any change. The driver itself skips 2 frames (read from source, `ltdc.c:1041-1056`); the earlier sessions skipped 3 and read 2. **Rule here: skip 3, read 5 per reading.** |
| Reading | A *reading* is the 5 values after the skip. It is **stable** when all 5 are equal. An unstable reading is recorded as "not stable", never as a verdict (session A recorded a frame-to-frame changing CRC with reflect-x on the primary; the source gives no cause, CRC note section 5) |

One reading, over ssh, while the picture program is holding its frame (`$M` and `$C` set at the terminal):

```sh
D=/sys/kernel/debug/dri/$M/crtc-$C/crc
ssh <board> "echo auto > $D/control; timeout 3 head -n 8 $D/data" > $OUT/crc-CASE-N.txt
date -u +%FT%TZ >> $OUT/clock.txt
```

`head -n 8` is 3 skipped plus 5 read. Whether it ends cleanly on `crc/data` is open row O3.

**C0, precondition check** (read only, before any stop):

```sh
ssh <board> 'id -u; mount | grep -c debugfs; ls /sys/kernel/debug/dri/; ls /sys/kernel/debug/dri/*/crtc-*/crc/'
```

Pass: uid 0, debugfs mounted, `control` and `data` listed. Anything else: write "not available (reason)" in the session file and stop; nothing was stopped yet.

**Pass or fail without a picture.** Four kinds of verdict, all inferred:

1. *Repeatable*: the same case read twice (ideally in two separate runs) gives the same stable value. If not, the case is "not stable" and has no verdict.
2. *Differs*: the case differs from its control (identity, default alpha, other format). Equal means the hardware ignored the change or the program did not apply it; different means it was applied. It does not say how.
3. *Reference*: a stored value from an earlier run of the same program on the same board and tree. It detects change only. The value cannot be predicted on the host: polynomial, seed and byte order are in the reference manual, not in `ltdc.c` (CRC note section 5; open row O4).
4. *Direction* (transforms only): the CRC of the transformed buffer equals the CRC of a host-mirrored source buffer shown unreflected. It is the only check that gives a direction (open row O5).

**What a CRC cannot show, for every check below** (CRC note, sections 3 and 5): which colour appeared; whether quadrants are the right way round without a reference; anything after the LTDC (DSI host, bridge, HDMI, monitor); filter quality. The value is not a per-channel CRC: colours with the same R xor G xor B gave the same value in session A (a session note's own inference). So choose pictures whose quadrant colours differ in R xor G xor B. The `pattern=quadrants` colours (red, green, blue, white) should qualify; confirm on the host before the run (open row O6).

## 2. Q1: twoplane, pixel colours (CRC version)

Commands from session C runbook, section 3. `twoplane` draws a background, a red block and a blue block on two planes.

| Run | Command (inside the stop window) | CRC readings |
| --- | --- | --- |
| Q1a | `twoplane /dev/dri/card0 --frames 600 --swap-z` | normal phase at about 2 s; swapped phase at about 7 s after the start |
| Q1b | `twoplane /dev/dri/card0 --frames 600 --plane-alpha 32768` | about 2 s, and about 7 s as a stability check |
| Q1c (control, added here) | `twoplane /dev/dri/card0 --frames 600` | about 2 s |

Steps: C0; stop; start each program in the background over ssh and take the readings at the times given (host UTC for each); repeat Q1a once for the repeat check; restore and check `active` twice; remove the `/tmp` binaries.

Result (inferred):

- Q1a: the normal reading equals Q1c; the swapped reading differs from normal; the repeat gives the same values. Pass is all three. Equal normal and swapped means the z swap was not applied, or the covered area does not show it.
- Q1b: the alpha 32768 reading differs from Q1c; the 2 s and 7 s readings are equal. Equal to Q1c means plane alpha was ignored.
- Cannot show: that the blue block is on top after the swap (only that it differs); the blended alpha value; premultiplied versus straight interpretation; the Q1 colours. Those stay "not run, no picture".

## 3. Q6: transforms on planes 34, 42 and 49 (CRC version)

Commands from session C runbook, section 4: `plane_commit --device /dev/dri/card0 --hold-ms 10000` with the layer specs `P` (plane 34, XR24, src 1920x1080, dst 0,0,1920x1080), `O` (plane 42, XR24, 640x480 at 640,300) and `S` (plane 49, XR24, 320x240 at 800,420). The bars pattern is identical in every row, so reflect-y looks like rotation 0. Use the `pattern=quadrants` layer option (session C runbook, section 4.1) on every layer, so each flip is a different picture.

Per case: `--test-only-only` first (a case refused there has no CRC step); then the case; one reading at about 3 s and one at about 7 s after the start (10 s hold); also the control.

| Case | Layers | Control |
| --- | --- | --- |
| Q6-p180 | `P` with `rotation=180`, plus `O` | `P`, `O` |
| Q6-pRX | `P` with `rotation=reflect-x`, plus `O` | `P`, `O` |
| Q6-oRX | `P`, `O` with `rotation=reflect-x` | `P`, `O` |
| Q6-oRY | `P`, `O` with `rotation=reflect-y` | `P`, `O` |
| Q6-49RX | `P`, `O`, `S` with `rotation=reflect-x` | `P`, `O`, `S` |
| Q6-49RY | `P`, `O`, `S` with `rotation=reflect-y` | `P`, `O`, `S` |
| Q6-o180 (added here) | `P`, `O` with `rotation=reflect-x+reflect-y` | `P`, `O` |

Result (inferred): *applied* means the control differs from the case, both stable and repeatable. *Direction* means the case equals the CRC of a host-mirrored buffer shown unreflected (open row O5). reflect-x, reflect-y and 180 must differ from each other. On an overlay, 180 is programmed as reflect-x plus reflect-y (CRC note section 5, from the transform note), so reflect-x+reflect-y and 180 should be equal. The session C runbook says the overlay refuses rotate-180, so a plain `180` on plane 42 may fail at `TEST_ONLY`.

Do **not** test 90 or 270: the overlay property refuses them, and a committed 90 or 270 on the primary risks a null `rot_mem` dereference (read from source, CRC note section 5 via the transform note).

Cannot show: the orientation without the direction check or a reference run; which flip happened. The primary reflect-x and 180 cases may be "not stable" (session B); they then have no verdict.

## 4. NV12 on plane 42 (CRC version)

Command from session C runbook, section 4: `P` plus `N` (`plane=42,format=NV12,src=640x480,dst=640,300,640x480`), as `run_case nv12`. Control: `P` plus `O` (XR24, same place). Repeat for each `COLOR_ENCODING` and `COLOR_RANGE` value that `props` lists on plane 42, and record the property values for every reading.

Result (inferred): NV12 differs from XR24; the encodings differ from each other; limited and full range differ. Equal CRCs across encodings mean the property is not applied, or the NV12 content makes the encodings coincide (open row O7). Pass is stable, repeatable and differing.

Cannot show: whether the result is BT.601 or BT.709, or which colour appeared. That needs a host model of the LTDC conversion (CRC note section 5). The NV12 colour verdict stays "not run, no picture".

## 5. Plane-34 scaling (CRC version)

Commands from session C runbook, section 4: `run_case scale34` (`plane=34,format=XR24,src=960x540,dst=0,0,1920x1080`, alone) and optionally `scale34b` (`src=1280x720`). Control: the unscaled `P` alone, same quadrants pattern.

Result (inferred): scaled differs from unscaled; the 960x540 and 1280x720 readings differ from each other; repeatable. Session A's scaled run already showed that the CRC reacts to scaling and matched no simple reference (CRC note section 5).

Cannot show: whether the scaler is correct, its filter, its edges, or that the picture fills the screen. Scaling quality stays "not run, no picture".

## 6. Recording

In a new dated session file (this runbook is not a result): commit, kernel version, host UTC time of every reading, and one row per case: the readings (5 values), stable yes/no, repeat equal yes/no, differs from control yes/no, verdict (applied / not applied / not stable / not available). The evidence tag for a run is used only in that file. End with the `systemctl is-active` output (`active`, `active`), the removed `/tmp` directory, and the state of `crc/control` (open row O3). No board address, host name, relay URL or id.

## 7. Open rows

Not settled by the existing notes; none was researched for this runbook.

| Row | Question | Status |
| --- | --- | --- |
| O1 | Owner approval for one debugfs write (`auto` to `crc/control`) and opening `crc/data`, against "no debugfs write" in the session C runbook section 0 | open; needed before any run (CRC note, "Possible board use") |
| O2 | Which source names `set_crc_source` accepts, and what a `NULL` source does | open: the CRC note marks the body "to re-read" |
| O3 | Whether `verify_crc_source` is the driver's or the DRM core's; whether closing `crc/data` turns the CRC off and `crc/control` needs resetting | open, "to re-read" in the CRC note |
| O4 | Polynomial, seed and byte order of `LTDC_CCRCR`, so a value can be predicted on the host | open: reference manual, not read |
| O5 | Whether `plane_commit` can show a host-mirrored buffer for the direction check | open: not in the notes used |
| O6 | That the quadrant colours differ in R xor G xor B (a host computation, no board) | open, a host step before the run |
| O7 | An NV12 buffer whose colours make COLOR_ENCODING visible in the CRC | open |
| O8 | Whether `caps.crc` controls registration of the `crc/control` file (CRC note section 4) | open, inferred only, "to re-read" |
| O9 | The count of 5 readings after a skip of 3, and the `head` shape, were chosen here, not taken from a record | open: adjust after the first run |

## Related

- [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md)
- [`stm32mp257-session-c-runbook.md`](stm32mp257-session-c-runbook.md)
- [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md)
- [`stm32mp257-ltdc-transform-source.md`](stm32mp257-ltdc-transform-source.md)
