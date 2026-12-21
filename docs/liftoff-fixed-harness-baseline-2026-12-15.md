# Fixed-harness baseline: pre-fix figures of the Pi 5, reTerminal and STM32MP257F-DK, and the 2026-12-14 runner method (host-only reference, 2026-12-15)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Three boards are about to get their first fixed-harness libliftoff crosscheck reruns: the Raspberry Pi 5 (BCM2712 / HVS6), the Seeed reTerminal CM4 (BCM2711 / HVS5) and the STM32MP257F-DK (ST LTDC). The harness fixes are L-a (opt-in composition layer in `driver_real`), L-b (per-topology edge rule in the fake model) and L-c (per-plane scaling limits in `real`), in repository commit `244c36078083` and later, plus the new opt-in `liftoff-modeset on` for the DK. This page gathers, in one place, the figures a rerun will be compared against, and the exact runner invocation of the 2026-12-14 plain and comp fixed-harness runs, so the new runs can repeat it.

**Host-only page. Every figure is copied from an existing page; nothing was measured, no board or device was used, and no existing page was changed.** The comparison note of 2026-12-14 is not changed, and the new comparison note is another item's.

**This page is portability evidence only (Portability evidence only, in the pages cited). No M1, M2 or M3 claim is made, and no hardware milestone is claimed.** Each cited run is one device, one kernel and one boot, `TEST_ONLY` only, on synthetic frame shapes. No planner advantage is claimed.

Tags: every figure keeps the tag of the page and section it is copied from, written **observed (board, date)**, **read from source**, **inferred** or **not measured**. A statement made on this page itself (a count or a reading of ancestry) is marked **derived here**. Source pages, cited with section numbers:

| Short name | Page |
| --- | --- |
| Pi5-b | `liftoff-board-rpi5-rerun-2026-12-03.md` (rerun of 2026-12-03); Pi5-a: `liftoff-board-rpi5-2026-11-29.md` |
| RT | `liftoff-board-reterminal-2026-12-14.md` |
| DK | `liftoff-board-stm32mp257f-dk-2026-12-13.md` |
| cmp-12-13, cmp-12-14 | [`liftoff-board-comparison-2026-12-13.md`](liftoff-board-comparison-2026-12-13.md), [`liftoff-board-comparison-2026-12-14.md`](liftoff-board-comparison-2026-12-14.md) |
| OK3572-C-b | [`liftoff-board-ok3572-c-2026-12-14.md`](liftoff-board-ok3572-c-2026-12-14.md) |
| T6-c | [`liftoff-board-nanopc-t6-2026-12-14-b.md`](liftoff-board-nanopc-t6-2026-12-14-b.md) |
| X2711, X2712, XSTM | [`liftoff-board-expect-bcm2711-source.md`](liftoff-board-expect-bcm2711-source.md), [`liftoff-board-expect-bcm2712-source.md`](liftoff-board-expect-bcm2712-source.md), [`liftoff-board-expect-stm32mp257-source.md`](liftoff-board-expect-stm32mp257-source.md) |

## 0. What "pre-fix" means for each board (read before comparing)

- **Pi 5** (Pi5-b §1): built from commit `447a7918e30a` of 2026-12-03, before L-a, L-b and L-c. Pre-fix in the full sense (**derived here** from the commit dates; the fixes are dated 2026-12-14).
- **STM32MP257F-DK** (DK §1): built from `82d7e0eb4a01`, before the fixes (cmp-12-14 §0 reads the same). Its libliftoff column is empty because of the inactive CRTC; that gap is what `liftoff-modeset on` is for.
- **reTerminal** (RT §1): built from `0d7aba9f3132` plus two new frame files. **That commit already contains L-a, L-b and L-c** (**derived here**: `git merge-base --is-ancestor` of `244c36078083`, `dd9a75f4` (L-a), `3dcb3ceb` (L-b) and `6901bda9` (L-c) against `0d7aba9f3132` all succeed). The run was in plain mode, with no composition-layer opt-in (RT intro, §1). So the reTerminal run is a plain run of the fixed binaries, not a pre-fix run, and its `real` header already has the per-plane `scaling=` form. The reterminal's rerun differs from it by the build commit (later), and by the new comp run; the plain figures below are the reference for the plain rerun. The reTerminal page does not itself say that its build had the fixes; it is **derived here**.
- The OK3572-C and NanoPC-T6 runs of 2026-12-14 are the model of the reruns (§4).

## 1. Raspberry Pi 5 (BCM2712 / HVS6), run of 2026-12-03

### 1.1 Kernel, driver, build, header (observed (rpi5, 2026-12-03); Pi5-b §1)

| Item | Value |
| --- | --- |
| Kernel | `6.18.50+rpt-rpi-2712` (package `linux-image-rpi-2712 1:6.18.50-1+rpt1`), the same as on 2026-11-29 |
| DRM driver | `vc4` 0.0.0, `/dev/dri/card1` |
| Board and OS | Raspberry Pi 5 Model B Rev 1.1, Raspberry Pi OS Lite arm64 (Debian 13 trixie) |
| libliftoff | pin `c4226a7` (v0.5.0); libdrm `libdrm-2.4.123` compiled into the static driver |
| Repository commit | `447a7918e30a` (integration tip with the H1 join fix) |
| Frame file | `tools/liftoff-crosscheck/frames/board/rpi5-bcm2712.xcheck`, 35 frames |
| Runner options | `BOARD_SUDO="sudo -n"`, `--device /dev/dri/card1`, `--iterations 100`, no `--display-unit` |
| Blend enum from the device | `opaque=2 premul=0 coverage=1` |
| **`real` header `scaling=` line** | `options: profile=Generic scaling=none` (Pi5-b §1, §5 header table) |
| `device-outputs` / `device-planes` | `94` / `83,107-250 (14 overlays),657` (16 planes, cut by `MAX_PLANES`; Pi5-b §1) |
| Display state | no display unit active; `getty@tty1` active; plane 83 shows an fbcon fb; CRTC 94 `enable=1 active=1` before and after (Pi5-b §2) |

### 1.2 Runner verdict lines (observed (rpi5, 2026-12-03); Pi5-b §2, verbatim)

```
classes: liftoff-more-planes=4 not-compared(liftoff-skipped)=1 same-split=30
restore: ok
run: ok
```

Runner exit status 0, stderr empty. On 2026-11-29 the script itself printed `run: FAILED` (defect H1, hand-repeat); H1 was fixed before this run (Pi5-b intro, §2).

### 1.3 Class counts (observed (rpi5, 2026-12-03); Pi5-b §5 "Summary", same as Pi5-a per Pi5-b §3)

| Class | Frames |
| --- | --- |
| `same-split` | 30 |
| `liftoff-more-planes` | 4 (22, 23, 25, 28) |
| `not-compared(liftoff-skipped)` | 1 (29) |
| `advise-more-planes` | 0 (not printed) |
| total | 35 |

### 1.4 libliftoff skip counts and reasons (observed (rpi5, 2026-12-03); Pi5-b §2, §5)

One frame skipped: frame 29 `skipped:unsupported-format` (`buffer-14-not-made`). Every other frame: `accept`. No `crtc-inactive` skip (CRTC 94 was active).

### 1.5 Per-frame class list, frames 0-34 (observed (rpi5, 2026-12-03); Pi5-b §5)

Frames 0-21: `same-split`. Frame 22 `combo-upscale-2x`, 23 `combo-downscale-2x`: `liftoff-more-planes`. Frame 24 `combo-rotate-90`: `same-split` (libliftoff placed 1/2, Pi5-b §3 and §5). Frame 25 `combo-off-screen`: `liftoff-more-planes`. Frames 26 `combo-partly-off-screen`, 27 `combo-nv12`: `same-split`. Frame 28 `combo-nv12-upscale-2x`: `liftoff-more-planes`. Frame 29 `combo-unsupported-format-HWLX`: `not-compared(liftoff-skipped)`. Frames 30-34 (`zpos-distinct-3`, `zpos-inverted-3`, `zpos-sparse-3`, `zpos-bg-on-top-2`, `combo-14-layers-beyond-planes`): `same-split`.

### 1.6 Frames with more layers than planes (14, 15, 16, 34) and edge frames (25, 26) (observed (rpi5, 2026-12-03); Pi5-b §5 tables)

| Frame | Layers | Class | advise | libliftoff |
| --- | --- | --- | --- | --- |
| 14 `combo-5-layers` | 5 | `same-split` | accept 5/5 | accept 5/5 |
| 15 `combo-6-layers` | 6 | `same-split` | accept 6/6 | accept 6/6 |
| 16 `combo-7-layers` | 7 | `same-split` | accept 7/7 | accept 7/7 |
| 34 `combo-14-layers-beyond-planes` | 14 | `same-split` | accept 14/14 | accept 14/14 |
| 25 `combo-off-screen` | 2 | `liftoff-more-planes` | accept 1/1 (plane 83; the invisible layer left out) | accept 2/2 (planes 83, 657) |
| 26 `combo-partly-off-screen` | 2 | `same-split` | accept 2/2 | accept 2/2 |

On this board no frame has more layers than planes: 14 layers on the 16 planes of the cut (Pi5-b §1, §5). The engine's answer equals `advise` on all six frames (Pi5-b §5). libliftoff `apply` once per frame: 107.6 ms (frame 14), 1.39 s (15), 19.43 s (16), 4.10 s (34), 59.7 µs (25), 59.1 µs (26), single samples (Pi5-b §3, §5). Prediction for the Pi 5 (X2712 §4, inferred): 16 layers accepted, 17 `ENOSPC`; off-screen and partly off-screen layers accepted, clipped.

## 2. Seeed reTerminal CM4 (BCM2711 / HVS5), run of 2026-12-14

### 2.1 Kernel, driver, build, header (observed (reterminal, 2026-12-14); RT §1)

| Item | Value |
| --- | --- |
| Kernel | `6.12.47+rpt-rpi-v8` (package `linux-image-rpi-v8 1:6.12.47-1+rpt1`) |
| DRM driver | `vc4` 0.0.0, `/dev/dri/card0` (`card1` and `renderD128` are `v3d`) |
| Board and OS | Seeed reTerminal, Raspberry Pi Compute Module 4 Rev 1.0, Debian 13 trixie arm64 |
| libliftoff | pin `c4226a7`; libdrm `libdrm-2.4.123` compiled in |
| Repository commit | `0d7aba9f3132` plus two new xcheck files (see §0: the fixes are in this commit) |
| Frame file | `tools/liftoff-crosscheck/frames/board/reterminal-cm4.xcheck`, 35 frames, all on `output=102` |
| Runner options | `BOARD_SUDO="sudo -n"`, `--device /dev/dri/card0`, `--iterations 100`, no `--display-unit`, no opt-in flag |
| Blend enum from the device | `opaque=2 premul=0 coverage=1` |
| **`real` header `scaling=` line** | `options: profile=Generic scaling=79=none,91=none,127=none,138=none,149=none,160=none,171=none,182=none,193=none,204=none,215=none,226=none,237=none,248=none,677=none,688=none` (every plane `none`; RT §1, §10 header table) |
| `device-outputs` / `device-planes` | `102,90` / `79,91,127-248 (12 overlays),677,688` (16 planes, cut by `MAX_PLANES`; two CRTCs active, so the output 102 sees 14 of them, RT §5.2) |
| Display state | CRTCs 90 (DSI) and 102 (HDMI) active, fbcon on the primaries; no display unit stopped (RT §3.1, §3.4) |
| Output used | CRTC 102 (`pixelvalve-2`, HDMI-A-1), 1920x1080 @ 60 Hz |

### 2.2 Runner verdict lines (observed (reterminal, 2026-12-14); RT §3.3, verbatim)

```
classes: liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=29
restore: ok
run: ok
```

Runner exit status 0; `script-stderr.txt` and `crosscheck.err` empty. A first run, discarded for a redaction artefact (the full `user@host` login was given as `BOARD_SSH`, and the scrub replaced a two-letter user name inside ordinary words), had the same verdict lines and classes; the kept run passed the host word only (RT §3.3). See §4.4.

### 2.3 Class counts (observed (reterminal, 2026-12-14); RT §4)

| Class | Frames |
| --- | --- |
| `same-split` | 29 |
| `liftoff-more-planes` | 5 (22, 23, 25, 28, 34) |
| `not-compared(liftoff-skipped)` | 1 (29) |
| `advise-more-planes` | 0 (not printed) |
| total | 35 |

Against the Pi 4 of 2026-12-08 the one extra `liftoff-more-planes` frame is frame 34 (RT §4).

### 2.4 libliftoff skip counts and reasons (observed (reterminal, 2026-12-14); RT §3.3, §4)

One frame skipped: frame 29 `skipped:unsupported-format`, joined unchanged. Every other frame `accept`; the kernel refused none of the requests (RT §4). No `crtc-inactive` skip (CRTC 102 was active).

### 2.5 Per-frame class list, frames 0-34 (observed (reterminal, 2026-12-14); RT §10 per-frame tables)

Identical to the Pi 5 list of §1.5 except frame 34. Frames 0-21: `same-split`. 22, 23: `liftoff-more-planes`. 24 `combo-rotate-90`: `same-split` (libliftoff placed 1/2). 25: `liftoff-more-planes`. 26, 27: `same-split`. 28: `liftoff-more-planes`. 29: `not-compared(liftoff-skipped)`. 30-33: `same-split`. **34 `combo-16-layers-beyond-planes`: `liftoff-more-planes`.**

### 2.6 Frames with more layers than planes (14, 15, 16, 34) and edge frames (25, 26) (observed (reterminal, 2026-12-14); RT §10 tables, §4, §5.2)

| Frame | Layers | Class | advise | engine validate | libliftoff |
| --- | --- | --- | --- | --- | --- |
| 14 `combo-5-layers` | 5 | `same-split` | accept 5/5 | accept (same assignment) | accept 5/5 |
| 15 `combo-6-layers` | 6 | `same-split` | accept 6/6 | accept | accept 6/6 |
| 16 `combo-7-layers` | 7 | `same-split` | accept 7/7 | accept | accept 7/7 |
| 34 `combo-16-layers-beyond-planes` | 16 | `liftoff-more-planes` | accept 13/16, layers 0-2 composed (`Combination`), 33 candidates, 1 check | reject `NoPlane{layer:14;reasons:OUTPUT\|IN_USE}` | accept 16/16 (primary 91, overlays 149-292, cursor 688) |
| 25 `combo-off-screen` | 2 | `liftoff-more-planes` | accept 1/1 (plane 91) | accept 1/1 | accept 2/2 (planes 91, 688) |
| 26 `combo-partly-off-screen` | 2 | `same-split` | accept 2/2 | accept | accept 2/2 |

Frame 34 is the only frame beyond the planes on this board: 16 layers against 14 planes offered on output 102 (RT §5.2, harness artefact of the two-output cut view). libliftoff `apply` once per frame: 269.1 ms (frame 14), 4.05 s (15), 55.60 s (16), 11.71 s (34), 224.4 µs (25), 210.4 µs (26), single samples (RT §4, §10). Prediction (X2711 §4, inferred): 16 layers on 16 planes accepted, "not a refusal on BCM2711"; RT §5.2 records that this held through libliftoff only.

## 3. STM32MP257F-DK (ST LTDC), run of 2026-12-13

### 3.1 Kernel, driver, build, header (observed (stm32mp257f-dk, 2026-12-13, board clock 2026-12-10); DK §1)

| Item | Value |
| --- | --- |
| Kernel | `6.6.129` |
| DRM driver | `stm` 1.0.0, `/dev/dri/card0` |
| Board and OS | STM32MP257F-DK, OpenSTLinux Starter Package (st-image-weston) on the microSD, as leased; LTDC to DSI to an ADV7535 HDMI bridge |
| libliftoff | pin `c4226a7`; libdrm `libdrm-2.4.123` compiled in |
| Repository commit | `82d7e0eb4a01` (before the fixes) |
| Frame file | `tools/liftoff-crosscheck/frames/board/stm32mp257f-dk.xcheck`, 35 frames, `output=41` |
| Runner options | root login from the lease (no `BOARD_SUDO`), `--device /dev/dri/card0`, `--iterations 100`, `--display-unit display-manager` |
| Blend enum from the device | `opaque=2 premul=0 coverage=1`: no plane has the property, so the kernel numbering is used |
| **`real` header `scaling=` line** | `options: profile=Generic scaling=up:0xffffffff/down:0x10000` (a single first-plane value for every plane; DK §1, §9 header table) |
| `device-outputs` / `device-planes` | `41` / `34,42,49` (3 planes, all on CRTC 41) |
| Display state | Weston stopped by `display-guard.sh` and restored (`restore exit 0`, all three units `restored ... active`); once Weston stopped, CRTC 41 had no mode (DK intro, §3, §5.2) |
| Board clock | 2026-12-10 08:17Z when the host read 2026-12-13 15:41Z (three days behind); `result.txt` stamps say 2026-12-10 |

### 3.2 Runner verdict lines (observed (stm32mp257f-dk, 2026-12-13); DK intro, §3, §4)

```
classes: not-compared(liftoff-skipped)=35
restore: ok
run: ok
```

The class line is the DK §4 "Class counts as printed" text (the verbatim runner stdout is in DK §3 and the raw `script-stdout.txt`). The runner prints its verdict lines to stdout only; DK copied them to `summary.txt` by hand (DK intro, §5.3 L-c).

### 3.3 Class counts (observed (stm32mp257f-dk, 2026-12-13); DK §4)

| Class | Frames |
| --- | --- |
| `not-compared(liftoff-skipped)` | 35 (34 `skipped:crtc-inactive`, frame 29 `skipped:unsupported-format`) |
| every other class | 0 |

### 3.4 libliftoff skip counts and reasons (observed (stm32mp257f-dk, 2026-12-13); DK §4)

- **34 frames `skipped:crtc-inactive`** (frames 0-28 and 30-34): `placed=0/n apply_ns=0 test_ns=0`.
- **1 frame `skipped:unsupported-format`** (frame 29): the format check runs before the CRTC check.
- Cause (DK §5.2): `driver_real` skips a frame whose CRTC has no active mode (`PROTOCOL-real.md` "Frame mapping"); with Weston stopped CRTC 41 had no mode. The reading that the stop turned the CRTC off is **inferred** there. L-e / lead L-a of DK §5.3: give `driver_real` an opt-in modeset; this is the new `liftoff-modeset on`.

### 3.5 Per-frame class list, frames 0-34 (observed (stm32mp257f-dk, 2026-12-13); DK §9 per-frame tables)

Every frame 0-34 is `not-compared(liftoff-skipped)`: libliftoff `skipped:crtc-inactive` on 0-28 and 30-34, `skipped:unsupported-format` on 29. The class column therefore says nothing about libliftoff's allocation (DK §4, §7).

### 3.6 Frames with more layers than planes (14, 15, 16, 34) and edge frames (25, 26) (observed (stm32mp257f-dk, 2026-12-13); DK §9 tables, §4)

The DK frame 34 is `combo-4-layers-beyond-planes` (4 layers, 3 planes); frames 13-16 and 34 are the five plane-count frames (DK §4, §5.1).

| Frame | Layers | Class | advise | engine validate | libliftoff |
| --- | --- | --- | --- | --- | --- |
| 14 `combo-5-layers` | 5 | `not-compared(liftoff-skipped)` | accept 2/5, target on 34, layers on 42 and 49, three composed (`Combination`), median 554.5 µs | reject `NoPlane{layer:3;reasons:IN_USE}` | `skipped:crtc-inactive` |
| 15 `combo-6-layers` | 6 | same | accept 2/6, four composed, median 602.5 µs | same reject | `skipped:crtc-inactive` |
| 16 `combo-7-layers` | 7 | same | accept 2/7, five composed, median 650.8 µs | same reject | `skipped:crtc-inactive` |
| 34 `combo-4-layers-beyond-planes` | 4 | same | accept 2/4, two composed, median 488.5 µs | same reject | `skipped:crtc-inactive` |
| 25 `combo-off-screen` | 2 | same | accept 1/1 (plane 34), median 436.9 µs | accept 1/1 | `skipped:crtc-inactive` |
| 26 `combo-partly-off-screen` | 2 | same | accept 2/2 (planes 34, 42), median 449.6 µs | accept 2/2 | `skipped:crtc-inactive` |

Every Rust-side check on this board included a CRTC enable at 1920x1080 with `ALLOW_MODESET` (read from source, `crates/composition-drm/src/lib.rs:1206-1234`; DK §4), so the Rust times are not comparable with plane-only check times (DK §4, inferred). The Rust-side rows agreed with the prediction on 34 of 34 compared frames (DK intro, §5.2); the prediction is XSTM §5 (inferred): libliftoff `accept 0/n` on `opaque` layers, `alpha-pixel` and `combo-blend-premultiplied` 1/2. **Lead L-1 (the blend question, XSTM §3.1) is not settled** by the 2026-12-13 run (DK intro). That is the question the `liftoff-modeset on` run answers or does not answer.

## 4. The 2026-12-14 fixed-harness runs: runner invocation and frame-file copy method

Read from OK3572-C-b §1, §9 (page of the Forlinx OK3572-C) and T6-c §1, §3.2, §10 (page of the NanoPC-T6); both observed 2026-12-14. The ssh destination is written `<board>` on those pages and here; it is read from the lease environment and not written to any file.

### 4.1 Common invocation (observed (ok3572-c, 2026-12-14); observed (nanopc-t6, 2026-12-14))

Binaries (both pages, §1 and §9 / §10): built from commit `244c36078083`, copied into one bin directory as `driver_real` and `liftoff-crosscheck`:

```
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh                         # cross mode -> liftoff-real-driver (copied as BIN/driver_real)
scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml   # -> BIN/liftoff-crosscheck
```

Plain run (frame file unchanged) and comp run (the copy), with the same options in both (OK3572-C-b §9, T6-c §10):

```
BOARD_SSH=<board> bash scripts/liftoff-board-run.sh --bin-dir BIN \
    --frames tools/liftoff-crosscheck/frames/board/<board-file>.xcheck \
    --device /dev/dri/card0 --out plain --iterations 100
BOARD_SSH=<board> bash scripts/liftoff-board-run.sh --bin-dir BIN \
    --frames <copy with the opt-in>.xcheck \
    --device /dev/dri/card0 --out comp --iterations 100
```

- Options in all four runs: `--device /dev/dri/card0 --iterations 100`; **no `--display-unit`**. `BOARD_SSH` is the host word (root login on both boards, so no `BOARD_SUDO`). The OK3572-C-b and T6-c pages give `--device /dev/dri/card0`; the Pi 5 run of 2026-12-03 used `card1` (Pi5-b §1), so use the card the board's own `driver.err` and probe name.
- Verdict lines were `restore: ok` and `run: ok` on every run (OK3572-C-b intro, §3; T6-c §3.2).
- Outputs per run: `result.txt`, `liftoff.out`, `driver.err`, `crosscheck.err`, `header.txt`, `summary.txt`, plus the runner's `script-stdout.txt`, `script-stderr.txt`, `script-exit.txt` (`echo "runner exit $?"`) (OK3572-C-b intro; T6-c `session.sh`).
- After the runs: `python3 -I scripts/liftoff-real-compare.py --old-label <old> --new-label <new> <old result.txt> <new result.txt>` for each pair; every file through `scripts/redact-board-log.sh`; `scripts/check-no-board-secrets.sh -- <page> <raw directory>` (OK3572-C-b §9; T6-c §10).

### 4.2 Frame-file copy for the comp run (observed (ok3572-c, 2026-12-14); observed (nanopc-t6, 2026-12-14))

The opt-in is a header directive: `liftoff-composition-layer <on|off>`, at most once, after `origin` and before the first `frame`; the default is off (`tools/liftoff-crosscheck/c/real/PROTOCOL-real.md`, "Composition-layer opt-in"; read from source). It is the only way to switch it on, because the runner passes the driver only the frame file.

- **OK3572-C-b §9**: `sed '27a liftoff-composition-layer on' frames/board/ok3572-c-rk3572.xcheck > comp/ok3572-c-rk3572-comp.xcheck`. Line 27 of that file is its `origin` line (**derived here** by reading the committed file today). The page's own description is "a copy that adds `liftoff-composition-layer on` after `origin`" (OK3572-C-b intro, "Raw files").
- **T6-c intro, §1, `session.sh`**: the same plus `liftoff-composition-layer on` after `origin`, with two comment lines above it saying why the copy exists. The copy is kept in the page's raw directory. The committed frame file is not changed.
- The committed board frame files are never edited for a comp run; the copy is kept with the run's raw files (both pages).
- For the three new boards the `origin` line is at line 15 in `rpi5-bcm2712.xcheck`, line 2 in `reterminal-cm4.xcheck` and line 31 in `stm32mp257f-dk.xcheck` (**derived here**, from the committed files at repository tip `940ecbfa`; check again with `grep -n '^origin'` before using a line number, or insert the directive with a command that matches the `origin` line instead of a number).
- **`liftoff-modeset on`** (DK run) is not in the committed `PROTOCOL-real.md` on this tip: it is delivered by another item of the plan (`le-modeset-option`, in review). Its directive syntax, position and exact spelling are therefore **not read here**; take them from that item's `PROTOCOL-real.md` once merged. This page does not predict them.

### 4.3 Board state handling in the two runs

| Item | OK3572-C-b (§1, §3) | T6-c (§3.1, `session.sh`) |
| --- | --- | --- |
| Display unit | none (image without systemd); weston found running and stopped and restarted with `scripts/display-guard.sh` detect / stop / restore around both runs | all display units inactive; `display-guard.sh` not run, nothing to stop |
| Read-only state files | `conditions.sh` output before and after (`conditions-before.txt`, `conditions-after.txt`) | `conditions-before.txt`, `conditions-after.txt` |
| Result | CRTCs switched off by the weston stop, so libliftoff `skipped:crtc-inactive` on 34 of 35 frames (OK3572-C-b §2) | CRTC 81 active (fbcon); libliftoff ran; classes plain `advise-more-planes=1 liftoff-more-planes=5 not-compared(liftoff-skipped)=1 same-split=28`, comp `advise-more-planes=5 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=28` (T6-c §3.2) |

`scripts/display-guard.sh` goes around any DRM-master session in a rerun (item rule). On a board with a compositor unit the guard stop switches the CRTC off, as on the OK3572-C of 2026-12-14 and the DK of 2026-12-13; the Pi 5 and reTerminal pages recorded no active display unit (Pi5-b §2; RT §3.1).

### 4.4 Pitfall carried from the reTerminal page (observed (reterminal, 2026-12-14); RT §3.3)

Give `BOARD_SSH` the host word, not the full `user@host`: the runner's scrub replaces the user part wherever it occurs, and a short user name damaged ordinary words (`alpha-pixel`, `rpt-rpi-v8`, `pixel blend mode`) in the first reTerminal run. The frame file's `origin` line also must not contain the board word, or the scrub rewrites it (RT §3.3; T6-c intro and OK3572-C-b intro record the same rewrite of the fixture path).

## 5. What a rerun should be compared on

A checklist for the board items and the comparison note, no new claim:

1. Kernel string, driver and card node (§1.1, §2.1, §3.1), and whether the kernel changed (the OK3572-C and NanoPC-T6 were rebooted between sessions; T6-c §1).
2. Build commit: `244c36078083` or later (the Pi 5 and DK baselines predate it; the reTerminal baseline already has it, §0).
3. Runner verdict lines `restore: ok` and `run: ok`, and the runner's `classes:` line (§1.2, §2.2, §3.2).
4. Class counts and the per-frame class list (§1.3-§1.5, §2.3-§2.5, §3.3-§3.5).
5. libliftoff skip counts: Pi 5 and reTerminal 1 (frame 29); DK 35 (34 `crtc-inactive`, 1 `unsupported-format`). For the DK run with `liftoff-modeset on`, the number of `skipped:crtc-inactive` frames is the first figure to read (§3.4).
6. The `scaling=` line of the `real` header (Pi 5 `scaling=none`; reTerminal per-plane `none`; DK `up:0xffffffff/down:0x10000`; §1.1, §2.1, §3.1). After L-c the Pi 5 and DK headers are expected in the per-plane form; that is **inferred** from OK3572-C-b §1 and T6-c §1, **not measured** for these boards.
7. Frames 14, 15, 16, 34 (more layers than planes on the DK; frame 34 only on the reTerminal; none on the Pi 5) and edge frames 25, 26 (§1.6, §2.6, §3.6).
8. Composition layer (comp run): the figures of the plain run above are the reference; a comp run has no pre-fix figure on any of the three boards (**not measured**).

## 6. Limits

- Copy only: the figures are as printed on the source pages; none was re-measured or re-derived from the raw `result.txt` files, except the ancestry check and the line numbers marked **derived here**.
- Times are single samples per frame for libliftoff and medians over 100 iterations for the Rust planners, at unpinned governors; no cross-board speed statement is made (Pi5-b §3; RT §4; DK §4).
- The Pi 5 and DK baselines are pre-fix; the reTerminal baseline is a plain run of fixed binaries (§0).
- Portability evidence only; no M1, M2 or M3 claim; no hardware milestone is claimed.
