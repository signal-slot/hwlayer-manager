# STM32MP257F-DK: predicted pictures for the Q-02 and Q-03 transforms

Written 2026-12-26. **Host-only prediction. No board was used, no picture was taken, and nothing here is a measurement.** It is portability evidence at most, never M1, M2 or M3. Tags, each with the date it was made: **read from source** (stated by code or documentation read on that date), **inferred** (a conclusion drawn from those lines), **predicted** (what a picture should show if the inference holds). A board result exists only after `scripts/camera-check.py` has judged a real KVM still and the verdict is recorded on a dated session page.

Cases covered (five): Q-02 rotate-180 on plane 34, Q-02 reflect-x on plane 34, Q-03 reflect-x, reflect-y and reflect-x+reflect-y on planes 42 and 49. (The task text names "reflect-x, -y, both"; that is three transforms on two planes, plus the two on plane 34. Section 4 gives one entry per transform and plane.)

## 1. The source picture

Read from source 2026-12-26: `crates/composition-drm/examples/plane_commit.rs` (the program the session-C runbook, `git show 3ec4792b:docs/stm32mp257-session-c-runbook.md`, runs for these cases; `tools/drm-harness` draws other scenes and is not used for Q-02/Q-03).

| Pattern | Content | Tag |
| --- | --- | --- |
| `bars` (default) | Eight vertical bars, left to right: white, yellow, cyan, green, magenta, red, blue, black (`BARS`, `bar_at`). Every row is identical. | read from source 2026-12-26 |
| `quadrants` (`,pattern=quadrants` on a layer spec) | Top left red `#ff0000`, top right green `#00ff00`, bottom left blue `#0000ff`, bottom right white `#ffffff` (`QUADRANTS`, `quadrant_at`; the split is at half the width and half the height). | read from source 2026-12-26 |

The bars show only the left/right order, so they cannot tell reflect-y from no change, nor 180 from reflect-x. The quadrant pattern marks all four corners with four different colours, so each of the four transforms below gives a different picture. **Use `quadrants` to judge Q-02 and Q-03**; keep the bars cases for continuity with session B (inferred 2026-12-26, from the two fill functions).

The mirror acts on the source rectangle; the destination window does not move (read from source 2026-12-26: `docs/stm32mp257-ltdc-transform-source.md`, section 5, and `plane_commit.rs` `quadrant_screen_pos`).

## 2. What the quadrants must show

The transforms form a group of four: no change, reflect-x (left/right swap), reflect-y (top/bottom swap) and both (= rotate-180). Colour at each *screen* corner of the layer's window (predicted 2026-12-26, from the source picture of section 1; `plane_commit` computes the same positions, `quadrant_screen_pos`: rotate 180 maps (a,b) to (4-a,4-b), reflect-x a to 4-a, reflect-y b to 4-b):

| Transform | Top left | Top right | Bottom left | Bottom right |
| --- | --- | --- | --- | --- |
| none (rotation 0) | red | green | blue | white |
| reflect-x | green | red | white | blue |
| reflect-y | blue | white | red | green |
| reflect-x+reflect-y, or rotate-180 | white | blue | green | red |

Every pair of rows differs in **all four** corners (inferred 2026-12-26: each transform moves every quadrant to a different place than any other one). So a wrong transform shows as four failing regions, not one. Two or three failing regions out of four point at something else (an overlapping layer, alpha, a window edge, tearing), not at the property.

## 3. What the LTDC driver advertises (read from source)

| Source | Finding | Tag |
| --- | --- | --- |
| Upstream Linux **v6.12**, `drivers/gpu/drm/stm/ltdc.c` (raw file of tag v6.12, `Makefile` VERSION 6 PATCHLEVEL 12, fetched and read 2026-12-26) | `ltdc_crtc_init` sets `supported_rotations = DRM_MODE_ROTATE_0 \| DRM_MODE_REFLECT_X \| DRM_MODE_REFLECT_Y` and creates the `rotation` property with it on the primary and on every overlay, only when `ldev->caps.plane_rotation` is true (`ltdc.c:1644`, `1659-1661`, `1694-1696`). `plane_rotation` is true for `HWVER_40100` (`ltdc.c:1859`), false for the 1.x and 2.x versions. So in v6.12 **every plane offers reflect-x and reflect-y and none offers rotate-180**. | read from source 2026-12-26 (v6.12) |
| v6.12 plane update | Reflect-x: start address moved to the last byte of the first line and `LXCR_HMEN` set (`ltdc.c:1347-1348`, `1469-1470`). Reflect-y: start address moved down by `pitch * (height-1)` and the pitch written as `0x10000 - pitch` (`ltdc.c:1350-1351`, `1360-1361`). There is no rotate-180 code; rotate-180 would be reflect-x plus reflect-y. | read from source 2026-12-26 (v6.12) |
| ST tree `v6.6-stm32mp` (the family of the board's 6.6.129, `docs/stm32mp257-kernel-version-source-2026-12-14.md`), as read in `docs/stm32mp257-ltdc-transform-source.md` | Primary: 0, reflect-x, reflect-y, plus 90/180/270 when `crtc_rotation` was true at property creation (true on this board, per that page's ordering finding). Overlays 42 and 49: only 0, reflect-x, reflect-y. 180 is programmed as reflect-x plus reflect-y (`ltdc.c:1695-1696` of that tree). | read from source 2026-11-28, cited 2026-12-26 (not re-read today) |
| Kernel difference | The board runs 6.6.129 (ST tree), not v6.12. The v6.12 upstream file therefore **does not decide** what the board offers for rotate-180 on plane 34: upstream refuses it, the ST tree reading says plane 34 offers it. Which is right for the board is a `props` / `TEST_ONLY` observation, not a source one. | inferred 2026-12-26 |

Consequences for the cases (inferred 2026-12-26):

- Reflect-x and reflect-y on planes 34, 42 and 49 are offered by both trees; a `TEST_ONLY` refusal of them would be a defect to record.
- Rotate-180 on plane 34: expected offered on the board (ST tree reading) but **not** by v6.12 upstream. A `TEST_ONLY` of EINVAL is then an answer ("the board's kernel does not offer it"), not a failure of the session; no picture follows.
- Rotate-180 on planes 42 and 49 is refused by both trees (the DRM core rejects a value outside the property mask). That is not one of the five cases; if tried, EINVAL is the expected result.
- Do not commit 90 or 270 (`docs/stm32mp257-plane34-rotation-defect.md`).

## 4. The five entries

Setup shared by all five (the commands are those of the session-C runbook, section 4 and 4.1; this page does not restate them): `plane_commit` with the layer under test at `pattern=quadrants`, full alpha, no `bars` layer in the same request, and a `zpos=N` on each layer so no layer's samples are dropped as covered (`plane_commit.rs` header; `twoplane-expect.py` drops the whole `commit` phase if any layer is `bars` or has alpha below 65535).

Region positions below are for layers placed as in the runbook: plane 34 at `0,0 1920x1080`, plane 42 at `640,300 640x480`, plane 49 at `800,420 320x240`. `plane_commit` prints the exact `EXPECT` lines itself; these are the same centres of the four quadrants of the layer's window, a quarter and three quarters of its width and height (predicted 2026-12-26).

### E1. Plane 34, rotate-180 (Q-02)

- Expected picture (predicted 2026-12-26): the full screen with white top left, blue top right, green bottom left, red bottom right (centres near x 480 and 1440, y 270 and 810).
- Wrong results:
  - Red top left, green top right, blue bottom left, white bottom right = **rotate-180 left unchanged** (property ignored).
  - Green, red / white, blue = shown as reflect-x only (vertical half missing).
  - Blue, white / red, green = shown as reflect-y only.
  - No picture and `TEST_ONLY` EINVAL = not offered (see section 3; for the board's ST tree this would contradict the reading, record it as such).
- With bars (session-B continuity): black, blue, red, magenta, green, cyan, yellow, white left to right, the same as reflect-x (inferred 2026-12-26). A bars picture cannot separate E1 from E2.

### E2. Plane 34, reflect-x (Q-02)

- Expected (predicted 2026-12-26): green top left, red top right, white bottom left, blue bottom right.
- Wrong results: unchanged (red, green / blue, white) = property ignored; blue, white / red, green = **reflect-y shown instead of reflect-x**; white, blue / green, red = both applied (shown as 180).
- With bars: the same reversed order as E1. Reported earlier (session B, as cited by the transform-source page) that the primary's CRC changed from frame to frame with reflect-x and 180: take three stills 3, 5 and 7 s after the start, as the runbook says, and compare them; say "no defect seen in 3 grabs", not "stable".

### E3. Planes 42 and 49, reflect-x (Q-03)

- Expected (predicted 2026-12-26): within the layer's window only, green top left, red top right, white bottom left, blue bottom right. Plane 42's window is `640,300 640x480` (centres x 800 and 1120, y 420 and 660); plane 49's window is `800,420 320x240` (centres x 880 and 1040, y 480 and 600). The primary and, for plane 49, plane 42 behind it stay unmirrored. Where plane 49 sits on plane 42, `plane_commit` drops 42's samples that 49 covers (here 42's quadrant centres at x 800, y 420 lie at plane 49's corner; read the printed `EXPECT` lines to see which survive).
- Wrong results: window unchanged = property ignored on that plane; blue, white / red, green = reflect-y instead of reflect-x; the primary mirrored as well = the property was applied to the wrong plane; a mirrored window with a shifted or torn edge = fetch problem (see the transform-source page, section 4).

### E4. Planes 42 and 49, reflect-y (Q-03)

- Expected (predicted 2026-12-26): blue top left, white top right, red bottom left, green bottom right, in the layer's window only.
- Wrong results: unchanged = property ignored (**with bars this is indistinguishable from a correct reflect-y**, which is why quadrants are required); green, red / white, blue = **reflect-x shown instead of reflect-y**; white, blue / green, red = both applied.

### E5. Planes 42 and 49, reflect-x+reflect-y (Q-03)

Written as `rotation=reflect-x+reflect-y`. Not 180: planes 42 and 49 refuse rotate-180 (section 3).

- Expected (predicted 2026-12-26): white top left, blue top right, green bottom left, red bottom right, in the layer's window only. This is the same picture as E1 for the window, since 180 and both reflections are programmed alike (inferred 2026-12-26).
- Wrong results: unchanged = ignored; one flip only (green, red / white, blue = x only; blue, white / red, green = y only). Session B reported the overlay's CRC changing from frame to frame with this transform, so take three stills here too.

## 5. How `scripts/camera-check.py` should judge each case

Read from source 2026-12-26: `scripts/camera-check-README.md`, `scripts/twoplane-expect-README.md`.

| Question | Answer | Tag |
| --- | --- | --- |
| Command | `python3 scripts/camera-check.py GRAB EXPECT.json --rotation 0 --panel full`. `--rotation 0` because the KVM still is upright (the default is 180, for the board camera); `--panel full` because a KVM still shows the whole screen edge to edge. Exit 0 = PASS, 1 = FAIL, 2 = input error. | read from source 2026-12-26 |
| EXPECT file | Write the layer with `pattern=quadrants` and give the program's log to `scripts/twoplane-expect.py LOG --out DIR`, which writes `expect-commit.json` (rotation 0, panel full, tolerance 40, a 0.02 square around each sample point). No hand-written file is needed. | read from source 2026-12-26 |
| Verdict rule | Each region is the mean colour of a 16x16 grid in its square; PASS if the Euclidean RGB distance to `expect` is within `tolerance` (40). The verdict is PASS only if every region passes. | read from source 2026-12-26 |
| Fit to these cases | The four colours are far apart (nearest pair, blue to white, is about 360 in RGB). A correct transform measures near 0 on a KVM still, a wrong one over 300. The default tolerance 40 is therefore enough and should not be raised: a wider one only hides partly wrong results. | inferred 2026-12-26 |
| Reading a FAIL | All four regions fail: the transform shown is another one; find it in the tables of sections 2 and 4 from the measured colours. Some regions fail: not a transform result. | inferred 2026-12-26 |
| Overlap | A sample covered by another layer of equal or higher or unknown `zpos` is dropped by `plane_commit`, so plane 49 on plane 42 may leave fewer than four regions for plane 42. Judge plane 42 and plane 49 in separate requests if this leaves too few. | read from source 2026-12-26 (`plane_commit.rs` header) |
| Bars cases | With `pattern=bars` `twoplane-expect.py` writes no `commit` file. Use the runbook's `bars-expect.py` file (mirror-x reverses the bar order) and say in the record that reflect-y is judged "unchanged, no defect", not "flipped". | read from source 2026-12-26 (runbook) |
| `--compare` | Not needed: each still is judged against an absolute expectation. | inferred 2026-12-26 |
| Photo metadata | `scripts/strip-photo-meta.py FILE...` removes EXIF/XMP/comments from JPEG and PNG before a picture is committed; `--check` only reports. Run it on every still that goes into the tree, after camera-check (it does not re-encode). | read from source 2026-12-26 (`strip-photo-meta-README.md`) |
| Look at the still too | Camera-check measures only the sample squares. Open each PNG and record tearing, a shifted or wrong column or row at the window edges, black or flickering output, differences between the three stills. | inferred 2026-12-26 |

## 6. What was not done

No board, KVM, ssh or console was used. The v6.12 file was read in a scratch directory and not kept. The ST tree rows are quoted from `docs/stm32mp257-ltdc-transform-source.md` (read 2026-11-28) and were not read again here. Nothing in the open-questions, platform-capabilities or open-issues pages was edited.
