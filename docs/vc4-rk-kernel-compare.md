# vc4 source rows against the RPi boards' running kernels (HVS Q7)

Written 2026-11-28 (host UTC) on the host. No board was visited. This page
answers question 7 of [hvs-backend-design.md](hvs-backend-design.md) §7
("which kernel"): do the vc4 source rows, read at `rpi-6.18.y` commit
`16ae2649dcfadf9d81445b1177a3191efa3cb82e`, match what the Raspberry Pi 5
(BCM2712, HVS6) and the reTerminal CM4 (BCM2711, HVS5) actually run?

Short answer: **no, not row for row.** The pin was made on 2026-11-26. The
Pi 5's package was built on 2026-09-11, and about twenty `vc4_plane.c`
commits (most of them on 2026-11-17) sit between the two. The CM4 runs 6.12
and its package is from 2025-09-16, with six `vc4_plane.c` commits between it
and the 6.12 tip that the source docs read. The source rows that cite the
pin for HVS6 are therefore **not** safe claims about the Pi 5 where one of
those commits touches the row. Two differences are also confirmed by the
boards' own records (rows R15 and C7).

Tags: **read from source** = a statement about the history of a path at a
named branch, taken from the GitHub commits list (see "How this was read");
**observed** = a dated board fact copied from `docs/platform-capabilities.md`; **inferred** =
a comparison or mapping drawn by this page. Verdict words: **same**,
**differs**, **not checked**, and **still open** (the row cannot be settled
here, reason given).

## Running kernels

| Board | Kernel string | Tag |
| --- | --- | --- |
| Raspberry Pi 5 (BCM2712, HVS6) | `6.18.50+rpt-rpi-2712 #1 SMP PREEMPT Debian 1:6.18.50-1+rpt1 (2026-09-11) aarch64` | observed 2026-11-28 ([docs/platform-capabilities.md (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5), [docs/platform-capabilities.md (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5), [docs/platform-capabilities.md (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5)) |
| reTerminal CM4 (BCM2711, HVS5) | `6.12.47+rpt-rpi-v8 #1 SMP PREEMPT Debian 1:6.12.47-1+rpt1 (2025-09-16) aarch64` | observed 2026-11-28 ([docs/platform-capabilities.md (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal), [docs/platform-capabilities.md (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal), [docs/platform-capabilities.md (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal)) |

`uname -r` and `uname -v` are in those records. No `docs/vc4-hvs-session-*.md`
had been merged when this page was written, so no session output was used.
The date in `uname -v` is the Debian package's date (inferred: the build date
of the kernel package). The exact `raspberrypi/linux` commit the package was
built from is **not** recorded anywhere; this page uses the date as an upper
bound (inferred): a commit committed after the package date cannot be in the
running kernel.

## How this was read

- Trees compared: the pin `rpi-6.18.y` @
  `16ae2649dcfadf9d81445b1177a3191efa3cb82e` (committer date 2026-11-26
  18:04 UTC, tree at
  https://github.com/raspberrypi/linux/tree/16ae2649dcfadf9d81445b1177a3191efa3cb82e/drivers/gpu/drm/vc4),
  and the `rpi-6.12.y` tip that the source docs read
  (`8f5f2e15840330091c7116b2ef9454108d4bc423`, 2026-11-23).
- **No tree was fetched.** The brief asked for a shallow sparse fetch into the
  dependency cache. Every `git fetch`, `git remote add`, `curl` and `gh`
  command was refused on this node, so there is no checkout of either branch
  and **no `vc4_plane.c` was diffed**. What was read instead is the commit
  history of single files, through the GitHub commits list (path filter, with
  `since` and `until`), 2026-11-28, via a web reader. The reader returned
  only part of the longer lists verbatim; the rest came as its own summary.
  Commit subjects and dates from the summarised part are as reliable as that
  summary. read from source (history of the path, by subject); no hunk was
  read.
- Consequence: a **differs** below means "a commit whose subject names this
  behaviour lies between the board's package date and the cited ref". A
  **same** means "no commit in that window touches the file", or, for
  `vc4_plane.c`, "no commit subject in the window concerns this behaviour"
  (inferred; the diff was not read). **not checked** means a subject might
  touch the row but is not specific enough to decide.
- Line numbers in the rows are those of the source docs, carried over. They
  were not re-counted here.
- Windows used (committer dates, UTC):
  - Pi 5, pin side: commits after 2026-09-11 up to the pin. `vc4_plane.c`: 24
    since 2026-09-01; the last one before 2026-09-12 is `11d29aa`
    (2026-06-09, "Skip input lines when doing a large downscale"). `vc4_hvs.c`
    (8 since 2026-09-01): suspend/resume, DMA device, min-clocks request,
    "Tabulate the PPF filter kernel", unbind fix; none about LBM or UPM sizes.
    `vc4_crtc.c` and `vc4_regs.h`: one commit, `aa4df0e` (2026-11-17,
    interlaced scanout position). `vc4_txp.c`: none. `vc4_drv.c`: 11, of which
    seven are firmware-KMS, suspend and DMA-device changes.
    `vc4_hdmi.c`: 15 (scrambling, audio, suspend, PHY power-down).
  - CM4, 6.12 side: commits after 2025-09-16 up to the 6.12 tip.
    `vc4_plane.c`: six, `f55958e` 2025-11-03 and `df1d52b` 2025-11-04 (swap
    Cb/Cr for YVU formats), `d04e379` and `a8c4c46` 2025-12-04 (dead
    `channels_scaled` code; "TPZ scaling modes cannot reduce lbm size when
    alpha-less"), `590178d` 2026-01-13 (async commit buffer address when
    vertically flipped), `80bdb25` 2026-03-04 ("Add support for RGB[AX]8888
    and BGR[AX]8888 formats"). The last one before 2025-09-17 is `c4d7426`
    (2025-07-16, P01x and Q01x formats). `vc4_hvs.c`: `8d376f1` (2025-09-16,
    GEN_6D YUV matrices; same day as the package, HVS6 only) and later
    unbind/min-clocks fixes.

## Package pins found 2026-11-29

Found 2026-11-29 (host UTC). raspberrypi/linux has tags named after the
package dates. A blob-less depth-1 fetch of the three revisions below was made
into the workspace clone on 2026-11-29 (the earlier pass could not fetch), and
the files named in the rows were read with `git show REV:path`:

- `stable_20260911` = `cff533aec2fa601846766b32ff57204e0a61bed7`, committed
  2026-09-10 13:34 +0100. Its `Makefile` says `VERSION = 6`, `PATCHLEVEL = 18`,
  `SUBLEVEL = 50`, which is the Pi 5's `6.18.50+rpt`. read from source. That it
  is the exact commit of the Debian package is inferred (same version, tag date
  one day before the package date).
- `stable_20250916` = `359f37f0faefb712add32a39f98751aea67d5c1f`, committed
  2025-09-15 12:44 +0100, `Makefile` 6.12.47, the CM4's `6.12.47+rpt`. read from
  source; exact-commit claim inferred in the same way.
- Pin `16ae2649dcfadf9d81445b1177a3191efa3cb82e` is the `rpi-6.18.y` head
  (read from source: `git ls-remote`, 2026-11-29).

Below, "6.18.50" means `stable_20260911`, "pin" means `16ae2649`, and "6.12.47"
means `stable_20250916`. Rows R7, R8, R17, R21, R25 to R28 and C12 were settled
by reading the files at these revisions; line numbers are those of the
revision named. This replaces the "No tree was fetched" statements below for
those rows only; the other rows are still by commit subject.

## Rows: the Pi 5 (HVS6) against the 6.18 pin

Source docs: [vc4-scale-limits-source.md](vc4-scale-limits-source.md) (rows
S-n), [vc4-formats-source.md](vc4-formats-source.md) (F-n),
[vc4-transform-source.md](vc4-transform-source.md) (T-n),
[bcm2712-plane-count-source.md](bcm2712-plane-count-source.md) (P-n, its own
S-numbers). Only HVS6 rows are compared here; the HVS5 columns of the 6.18
pin have no board running them.

| Row | Source row (doc, function or line carried from it) | Verdict | Reason | Tag |
| --- | --- | --- | --- | --- |
| R1 | S: horizontal downscale -EINVAL beyond 31.99998x (TPZ check, `vc4_plane.c:686-690`) | differs | The check was added by `8c4f2d0` "Reject a horizontal downscale that overflows the TPZ scale", 2026-11-17, after the 2026-09-11 package. The running kernel most likely has no such refusal, i.e. it behaves like the 6.12 column of the source doc (accepted, truncated field). | read from source (history), inferred |
| R2 | S: vertical line skip and its -EINVAL (`vc4_plane_set_vdownsample`, `vc4_plane.c:1421-1452`, `:2087-2088`) | differs | The line skip itself exists before the package (`11d29aa`, 2026-06-09). Its limits come from `68d8e92` "Keep the vertical line skip within the hardware limits" and `1f086f0` "Multiply the chroma pitch by the line skip", both 2026-11-17, after it. The `max_tile_skip` / `max_pitch` refusal quoted from the pin may be absent or different on the Pi 5. | read from source (history), inferred |
| R3 | S: scaling mode per axis (`vc4_get_scaling_mode`, `vc4_plane.c:329-342`) | differs | `069d5c6` "Don't treat a fractional source as unscaled" (2026-11-17) concerns the `NONE` rule (`dst == src >> 16`). | read from source (history), inferred |
| R4 | S: no refusal other than a missing CRTC state and margins (`vc4_plane.c:593-621`) | differs | `7484579` "Reject YUV444 sources too wide for the doubled width" and `2798693` "Reject YUV sources smaller than a chroma sample" (both 2026-11-17) add refusals. | read from source (history) |
| R5 | S: upscale constants, TPZ upscale writes `(1<<16)+1` (`vc4_plane.c:707-713`) | differs | `00a8cba` "Only use the TPZ upscale for RGB at an integer position" (2026-11-17) changes when TPZ upscale is used. | read from source (history), inferred |
| R6 | S: scale field widths, 17-bit PPF and 21-bit TPZ (`vc4_regs.h:1333`, `:1348`) | same | `vc4_regs.h` has one commit in the window, `aa4df0e` (interlaced position bit); it does not name the scale fields. | read from source (history), inferred |
| R7 | S, F, T: source width on gen 6, no check; wider sources truncate (`vc4_plane.c:2289-2296`) | same | `vc4_plane.c`, `vc6_plane_mode_set`: no gen-6 source-width check at either revision. Pin: width = `vc4_src_span(src_x, src_w[0])` at `:2084`, written as `VC4_SET_FIELD(width - 1, SCALER6_POS2_SRC_WIDTH)` at `:2292-2295` (a field write, so a wider value truncates). 6.18.50: width = `src_w[0] >> 16` at `:1988` (plus one pixel for a fractional edge, `:2033-2034`), same `SRC_WIDTH` write at `:2217-2221`. The only width comparison in the file is the gen-5 `FIELD_MAX(SCALER5_POS2_WIDTH_MASK)` check at pin `:1729` (6.18.50 has none). The claim "no check on gen 6" holds at both; how the width is computed differs (partial-pixel span). | read from source |
| R8 | S: HVS6 LBM capacity 1024 units, 64 handles (`vc4_hvs.c:1693-1711`, `vc4_drv.h:304`) | same | `vc4_hvs.c`: `lbm_size = 1024;` at pin `:1709` and 6.18.50 `:1683` (HVS6 branch); `drm_mm_init(&hvs->lbm_mm, 0, lbm_size)` at pin `:1717`, 6.18.50 `:1691`. `vc4_drv.h`: `#define VC4_NUM_LBM_HANDLES 64` at `:304` at both revisions (also `VC4_NUM_UPM_HANDLES 32` at `:317`). | read from source |
| R9 | S: LBM need, `__vc6_lbm_size` (`vc4_plane.c:931`) and the 240-of-1024 worked number | differs | `fee384e` (round up LBM width of subsampled channels), `76999cf` (LBM for YUV444 chroma), `0f9adcd` (size the LBM from the pixels actually fetched), `9cef3b4` (size the vc6 LBM for H-TPZ from the destination width), all 2026-11-17. | read from source (history) |
| R10 | S: LBM failure errors, `vc4_plane_allocate_lbm` (`vc4_plane.c:1142`, `:1159`) | same | No subject in the window concerns the allocator. | inferred |
| R11 | S: UPM allocation on every plane | same | No `vc4_hvs.c` or `vc4_plane.c` subject concerns UPM. | inferred |
| R12 | S: resulting boundary table for HVS6 at 6.18 | differs | It depends on R1, R2, R9. For this board the 6.12 column is the nearer guess for horizontal downscale (inferred); the board sweep of the planned downscale probe decides. | inferred |
| R13 | F: `hvs_formats[]` is 45 entries, XR24 ... S016 in table order (`vc4_plane.c:41-315`) | same | RGB[AX]8888 was added on this branch on 2026-04-20 (`268b9eb`), before the package. The board's list holds RX24 RA24 BX24 BA24 at positions 5 to 8 and the IN_FORMATS blob has 45 formats (observed 2026-11-28). No format commit follows the package. | read from source (history), observed 2026-11-28 |
| R14 | F: modifier array order and per-format rules (`vc4_plane.c:2858-2881`, `vc4_format_mod_supported:2761-2837`), except the gen-6 refusal | same | No subject in the window concerns it. | inferred |
| R15 | F, T: on gen >= 6 `T_TILED` and `SAND64` are refused for every format (`vc4_plane.c:2767-2771`); 49 pairs | differs | **Confirmed by the board.** `7f362e5` "hvs6: Don't advertise T-tiled or SAND64 modifiers" is dated 2026-11-17. The Pi 5's IN_FORMATS (observed 2026-11-28) lists `0x0700000000000001` T-tiled for XR24 AR24 AB24 XB24 RG16 BG16 AR15 XR15 and code 3 for NV12 NV21, in addition to codes 4 (NV12 NV21 P030) and 5 (NV12 NV21): 44 linear + 8 + 2 + 3 + 2 = 59 pairs, not 49. The recorded doc matches code 3 with SAND128 from memory; the source docs' blob order (SAND64 = 3, SAND128 = 4, SAND256 = 5) says code 3 is SAND64 (inferred). | observed 2026-11-28, read from source (history), inferred |
| R16 | T: rotation mask 0, 180, reflect-x, reflect-y on every plane (`vc4_plane_init`, `vc4_plane.c:2896-2900`) | same | Observed 2026-11-28 on the Pi 5: rotate-0, 180, reflect-x, reflect-y, no 90/270 ([docs/platform-capabilities.md (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5)). No window commit names the mask. | observed 2026-11-28 |
| R17 | T: reflect-x and reflect-y programming on gen 6 (`vc6_plane_mode_set`, `vc4_plane.c:2111-2113`, `:2271`, `:2314`) | same | Flip programming is identical in form. Pin (`vc6_plane_mode_set`): `src_y += height - 1` when `REFLECT_Y` at `:2113-2114`; `SCALER6_POS0_HFLIP` for `REFLECT_X` at `:2271`; `SCALER6_PTR0_VFLIP` for `REFLECT_Y` at `:2314`. 6.18.50: `:2023-2024`, `:2198`, `:2239`. Only the value of `height` differs (pin: `vc4_src_span`, `:2085`; 6.18.50: `src_h[0] >> 16`, `:1989`), as in R7. The async path (R18) is a separate row. | read from source |
| R18 | T: async path, `vc4_plane_async_set_fb` takes `ptr0_src_offset` (pin) | differs | `b0b7d20`, 2026-11-17, is that change (the 6.12 side has the older form, see C10). The running 6.18.50 kernel most likely has the older form. | read from source (history), inferred |
| R19 | P: S1 plane properties (rotation, alpha, blend, colour encoding, scaling filter, chroma siting) in `vc4_plane_init` | differs | Chroma-siting default changed by `bb74628` "Default vertical chroma siting to interstitial" (2026-09-23) and `268c0eb` (ignore siting on a non-subsampled axis). The property set is not named by any subject. | read from source (history) |
| R20 | P: S2 one Primary per CRTC (`vc4_crtc_init`); S9 CRTC data and HDMI/TXP bindings | same | `vc4_crtc.c` has only the interlaced-position commit; `vc4_txp.c` none. Observed 2026-11-28: four CRTCs, four primaries, 56 planes ([docs/platform-capabilities.md (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5), [hvs-backend-design.md](hvs-backend-design.md) §7 Q4). | read from source (history), observed 2026-11-28 |
| R21 | P: S3 `vc4_plane_create_additional_planes` runs after `component_bind_all`, only when `!vc4->firmware_kms` (`vc4_drv.c:vc4_drm_bind`) | same | `vc4_drv.c`: `component_bind_all`, then `if (!vc4->firmware_kms)` calling `vc4_plane_create_additional_planes(drm)`, at pin `:418`, `:426-427`; 6.18.50 `:405`, `:413-414`. Same order and same condition. What differs is the code before it: the pin has `fkms = firmware_kms()` at `:341`, 6.18.50 has an `if (firmware && !firmware_kms())` guard at `:395`; neither touches the additional-planes call. | read from source |
| R22 | P: S4, S6 counts (16 shared overlays, 32 TXP overlays, a cursor per CRTC) | same | 4 + 16 + 32 + 4 = 56 planes observed on the Pi 5 (observed 2026-11-28). `fda2f62` (2026-11-26) concerns the zpos range of the writeback overlays, not the count. | observed 2026-11-28, inferred |
| R23 | P: S6 to S8 zpos ranges (shared overlays 1..17; TXP overlays 1..33; cursor 17) | differs | `fda2f62` "Fix the zpos range of the writeback overlay planes" (2026-11-26) changes the TXP overlay range. The shared-overlay range 1..=17 was observed 2026-11-28 and matches the row; the TXP overlay range was not recorded. | read from source (history), observed 2026-11-28 |
| R24 | P: S11, S13 HVS6 channels, output-to-FIFO map, LBM and UPM sizes (`vc4_hvs.c`, `vc4_drv.h`) | same | `vc4_hvs.c` commits in the window do not concern them (see R8). | inferred |
| R25 | P: S12 dlist size from `SCALER6_CXM_SIZE` | same | `vc4_hvs.c`: `dlist_size = HVS_READ(SCALER6_CXM_SIZE);` (with `4096` only under a KUnit test) at pin `:1654-1656` and 6.18.50 `:1628-1630`, then `drm_mm_init(&hvs->dlist_mm, dlist_start, dlist_size)` at pin `:1670`, 6.18.50 `:1644`. The value of the register itself is a board fact and is not read here. | read from source |
| R26 | HDMI limits, `docs/bcm2712-hdmi-limits-source.md` | same | `vc4_hdmi.c`: `HDMI_14_MAX_TMDS_CLK (340 * 1000 * 1000)` at `:117` at both the pin and 6.18.50. `vc4_hdmi_connector_clock_valid`: the three `MODE_CLOCK_HIGH` returns at `:1667-1668`, `:1670-1671`, `:1674-1677` at both. BCM2712 variants: `.max_pixel_clock = 600000000`, `unsupported_odd_h_timings = false`, `unsupported_int_odd_h_timings = true` at pin `:3409`, `:3418-3419` (HDMI0) and `:3437`, `:3446-3447` (HDMI1); 6.18.50 `:3394`, `:3403-3404` and `:3422`, `:3431-3432`. `scdc_enabled = true` in bind: pin `:3219-3220`, 6.18.50 `:3204-3205`. The cited bodies are unchanged; only the variant tables moved (15 lines). | read from source |
| R27 | Replace-pending, `vc4-replace-pending-source.md` | same | `vc4_kms.c` has the same line numbers at the pin and 6.18.50 for the cited items: `vc4_atomic_commit_tail` at `:422`, `drm_atomic_helper_commit_planes` `:519`, `commit_hw_done` `:526`, `legacy_cursor_update = false` unless firmware KMS `:559-560`, `.atomic_commit_tail` `:1160`, `.atomic_commit = drm_atomic_helper_commit` `:1165`, `:1171`, `async_page_flip = true` `:1215`. The replace-pending doc cites the pin, so it holds for the Pi 5 on these lines. | read from source |
| R28 | Any row quoted from `vc4_kms.c`, `vc4_hdmi.c` bodies or `drm_fourcc.h` | same | `vc4_kms.c` and the cited `vc4_hdmi.c` bodies: see R26 and R27 (same). `drm_fourcc.h`: `DRM_FORMAT_MOD_BROADCOM_VC4_T_TILED` is code 1 (`:1109`), SAND32/64/128/256 are codes 2/3/4/5 (`:1139-1146`), UIF is 6 (`:1176`), identical at the pin and 6.18.50. So code 3 is SAND64, which confirms the inference in R15. | read from source |

## Rows: the CM4 (HVS5) against the 6.12 tip

The 6.12 tip is what [vc4-scale-limits-source.md](vc4-scale-limits-source.md),
[vc4-formats-source.md](vc4-formats-source.md) and
[vc4-transform-source.md](vc4-transform-source.md) call "6.12". The 6.18 pin
rows for HVS5 have no board and are not compared.

| Row | Source row (6.12 column) | Verdict | Reason | Tag |
| --- | --- | --- | --- | --- |
| C1 | S: horizontal downscale not checked (`vc4_write_tpz` is `void`) | same | None of the six `vc4_plane.c` commits after the package concerns the TPZ scale. | read from source (history), inferred |
| C2 | S: no line skip, no `max_pitch`, no vertical refusal | same | Same reason. The CM4's code is the older 6.12 state. | inferred |
| C3 | S: no source width or height check | same | Same reason. | inferred |
| C4 | S: scaling mode choice and upscale rows | same | Same reason. | inferred |
| C5 | S: LBM capacity 60 K words, 64 handles (`vc4_hvs.c`, `vc4_drv.h:325`) | same | `vc4_hvs.c` after the package: GEN_6D matrices (HVS6), unbind and min-clocks fixes. None is HVS5 LBM. `vc4_drv.h` not listed: handle count **not checked**. | inferred |
| C6 | S: LBM need, `__vc4_lbm_size` (`vc4_plane.c:752`) | differs | `a8c4c46` "TPZ scaling modes cannot reduce lbm size when alpha-less" (2025-12-04) and `d04e379` (remove dead `channels_scaled` code) change the LBM size choice. The CM4 package is from 2025-09-16. | read from source (history) |
| C7 | F: `hvs_formats[]` is 45 entries with RX24 RA24 BX24 BA24 at positions 5 to 8 | differs | **Confirmed by the board.** `80bdb25` adds those four on 2026-03-04, after the package. The CM4's 32 listed formats run XR24 AR24 AB24 XB24 RG16 ... with no RX24 RA24 BX24 BA24 in positions 5 to 8 (observed 2026-11-28, [docs/platform-capabilities.md (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal); the list is cut at 32, but those positions are inside the cut, so their absence is real). Likely 41 formats and 49 pairs instead of 45 and 53 (count inferred). Note that P030 does not appear either in the first 32, where the source table puts it at position 25 (after NV61); it is not explained by any commit here. | observed 2026-11-28, read from source (history), inferred |
| C8 | F: modifier array order and rules on gen 5 (`vc4_plane.c:2858-2881`) | same | No window subject concerns them. The CM4 modifier set was not recorded (the probe prints fourccs only, [docs/platform-capabilities.md (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal)), so it is **not confirmed by the board**. | inferred |
| C9 | T: rotation mask and gen-5 programming (`vc4_plane_mode_set`, `vc4_plane.c:1405-1408`, `:1684-1689`) | same | No subject concerns the mask or the flip bits. The CM4's supported mask was not read (observed 2026-11-28 shows the current value only). | inferred |
| C10 | T: async path, `vc4_plane_async_set_fb` adds the `REFLECT_Y` move itself (6.12, `vc4_plane.c:2425-2444`) | differs | `590178d` "Correct buffer address on async commit when vertically flipped" (2026-01-13) changed that code after the package. | read from source (history) |
| C11 | F: YUV plane order of Cb/Cr for YVU formats | differs | `f55958e`, `df1d52b` (2025-11-03, -04) swap Cb/Cr pointers and offsets for YVU. The source docs do not cite this row; listed because it changes what YV12/YV16/YV24 mean on the CM4 against the tip. | read from source (history) |
| C12 | Replace-pending (`vc4_kms.c`) and HDMI limits on HVS5 | same | 6.12.47 against the pin for the same cited items. `vc4_kms.c` (6.12.47): `vc4_atomic_commit_tail` `:388`, `commit_planes` `:483`, `commit_hw_done` `:490`, `legacy_cursor_update = false` `:529-530`, `.atomic_commit_tail` `:1129`, `.atomic_commit` `:1134`, `:1140`, `async_page_flip = true` `:1184` (matches the replace-pending doc, which cites `:1184` for 6.12). `vc4_hdmi.c` (6.12.47): `MODE_CLOCK_HIGH` returns `:1735-1745`; BCM2711 HDMI0 `.max_pixel_clock = 600000000` `:3476`, HDMI1 `= HDMI_14_MAX_TMDS_CLK` `:3506`, `unsupported_odd_h_timings = true` `:3485`, `:3515`; this matches H4 of the HDMI source doc. | read from source |

## What this changes for HVS Q7

1. **Pi 5.** Do not read the pin's HVS6 scale-limit, line-skip, LBM, modifier
   and async rows as claims about the running `6.18.50+rpt` kernel. Two are
   already contradicted by the board record (R15, modifiers; R13 is the one
   place where the pin and the board agree). The scale sweep on the Pi 5 is the
   authority for ratios; an acceptance above 31.99998x on that board would
   mean the TPZ check (R1) is absent (inferred).
2. **CM4.** The 6.12 tip differs in the LBM size and in four more formats
   (C6, C7). The scale rows (C1 to C4) are the same code as the running
   kernel, by commit subject only.
3. **Rows settled 2026-11-29:** R7, R8, R17, R21, R25 to R28 and C12 were read
   at the package tags (see "Package pins found 2026-11-29") and all match the
   pin for the cited items. No row is still open. The other rows are still by
   commit subject; a diff of `vc4_plane.c` between `stable_20260911` and the
   pin would turn their "after the package date" into a fact.
4. Wording for the design doc (not edited here, by the item's contract): Q7
   can be marked **answered: the rows do not all match**, with this page as
   the link, and the open rows above as the remainder.

## RK Q2

The RK3588 half of this question (VOP2 source rows against the NanoPC-T6's
running kernel) is answered in [rk3588-kernel-compare.md](rk3588-kernel-compare.md).
It is not repeated here.

## Not done

- No tree was fetched (git, curl and gh were refused on this node), so no
  hunk was read and every "same" is by commit subject or by an empty file
  history.
- No board was visited; no vendor or Armbian tree was read.
- No existing doc was edited.
