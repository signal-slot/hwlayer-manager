# Expected verdicts on ST LTDC with `liftoff-modeset on`, from source (STM32MP257F-DK)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-12-15 for item `expect-stm32-modeset` of plan #454, before the run of item `board-stm32-modeset`.
**This page predicts from source. No board was used, nothing was run, and it makes no hardware claim.** The run page triages its results against this page.
The result is portability evidence only. It is outside milestones M1 to M3 and is never claimed for one.
It does not replace [`liftoff-board-expect-stm32mp257-source.md`](liftoff-board-expect-stm32mp257-source.md) (2026-12-13), which stays as written. That page predicts the plane rules and the blend question, and those rows still hold here. This page adds only what the modeset changes.

## 0. What the run asks, and what was read

**The run** (item `board-stm32-modeset`): the 35 frames of `tools/liftoff-crosscheck/frames/board/stm32mp257f-dk.xcheck`, with a copy that has the directive `liftoff-modeset on`. Weston is stopped by `scripts/display-guard.sh`, so CRTC 41 has no mode. For each frame `driver_real` adds the connector's `CRTC_ID`, a `MODE_ID` blob of the connector's preferred mode and `ACTIVE=1` to libliftoff's request, and passes `DRM_MODE_ATOMIC_ALLOW_MODESET` to `liftoff_output_apply`. Every request is `TEST_ONLY`. Nothing is committed. (The option is built by item `le-modeset-option`; **I have not read its code**, so how it picks the "preferred" mode when no mode has the preferred flag is taken up in M1 below.)

**Sources read for this page** (all fetched 2026-12-15 into the dependency cache, read in full where the lines are cited):

| Source | Pin | Short name |
| --- | --- | --- |
| libliftoff `alloc.c`, `plane.c` | commit `c4226a7` (`c4226a79b7a5`), the pin of `build-liftoff*.sh` | LL |
| ST `drivers/gpu/drm/stm/ltdc.c`, `drv.c` | `STMicroelectronics/linux` at `548f960c059b` (tag `v6.6-stm32mp-r3.1`, the 6.6.129 tree) | LT, DRV |
| ST `drivers/gpu/drm/stm/dw_mipi_dsi-stm.c`, `drivers/gpu/drm/bridge/synopsys/dw-mipi-dsi.c` | same commit | DSI (as read by [`stm32mp257-dsi-modeset-source.md`](stm32mp257-dsi-modeset-source.md); `core:1041-1057` re-read here) |
| ST `drivers/gpu/drm/bridge/adv7511/adv7511_drv.c`, `adv7533.c` | same commit | ADV |

The DRM core (`drm_atomic_helper.c`, `drm_atomic.c`, `drm_bridge.c`, mode sorting and pruning) was **not** read. Every statement about it is tagged **inferred**.
That the board runs exactly `548f960c` is inferred ([`liftoff-board-expect-stm32mp257-source.md`](liftoff-board-expect-stm32mp257-source.md) §0). Earlier board pages are cited only as comparison and say so; nothing here is a board claim.

Tags: **read from source** (file and lines above) / **inferred**. Every timing is **not measured**: this page gives none.

## 1. What the modeset changes, and what it does not

| # | Statement | Tag |
| --- | --- | --- |
| C1 | **libliftoff's placement does not depend on the CRTC state.** The CRTC properties are added by `driver_real`, not by libliftoff. In `liftoff_output_apply` the flags only travel to `device_test_commit` (`alloc.c:549`, `877`, `1082`). `plane_apply` runs before any test commit and decides on properties only (`plane.c`; `alloc.c:526-549`). So the placement of the 2026-12-13 prediction (0 layers placed on `opaque` frames, 1 layer on the two `premul` frames) is unchanged. Only the kernel's answer to each `TEST_ONLY` changes: it is now asked, where it was skipped on 34 of 35 frames. | read from source (LL) |
| C2 | **The blend finding stays.** A `blend=opaque` layer (value 2) and a `blend=coverage` layer (value 1) fail `plane_apply` on every plane, because LTDC has no `pixel blend mode` property and libliftoff's skip rule passes value 0 only. LTDC creates no such property: `ltdc.c` has no `drm_plane_create_blend_mode_property` call and creates only `alpha` and `zpos` (LT `2228`, `2259-2308`). The C driver uses the kernel values when no plane has the property (`driver_real.c:469-500`; the 2026-12-13 `driver.err` line of that name records it, comparison only). | read from source (LL, LT, `driver_real.c`) |
| C3 | **For a frame with nothing placed, libliftoff makes no test commit during its search.** Every candidate dies in `plane_apply` (`-EINVAL`, `alloc.c:524-534`). The only kernel call for such a frame is `driver_real`'s own final `TEST_ONLY` of: the CRTC properties, the mode blob and every plane disabled (`alloc.c:1064-1080` disables all planes first). So on 32 of the 34 frames the run asks the kernel exactly one question: "enable CRTC 41 at the preferred mode with no plane at all". | read from source (LL); the final test of `driver_real` is inferred from `PROTOCOL-real.md` ("Frame mapping") |
| C4 | The Rust planners are not changed by the option. Their requests already carried `CRTC_ID`, `MODE_ID` and `ACTIVE=1` with `ALLOW_MODESET` (`crates/composition-drm/src/lib.rs:1206-1234`, `1354-1366`, read for the 2026-12-13 page). So the **advise** and **engine** columns below are the ones that run recorded, carried forward. | read from source; the carried values are those of `liftoff-board-stm32mp257f-dk-2026-12-13.md` §4 (observed there; carried here as the unchanged baseline, not claimed again) |

## 2. Can the modeset itself be refused? The kernel path, read

A `TEST_ONLY` with `ALLOW_MODESET` on a CRTC that goes from off to on runs the DRM atomic check: `drm_atomic_helper_check` (DRV `38`: `.atomic_check = drm_atomic_helper_check`). That runs the modeset check (connector, encoder and bridge `mode_valid` for the new mode and the bridge `mode_fixup`), then every plane's `atomic_check`, then the CRTC's. That ordering and the helper's hooks are DRM core behaviour: **inferred**. The driver-side hooks that it reaches are read below. For a 1920x1080 preferred mode (CEA 1080p60: pixel clock 148500 kHz, 24 bits per pixel on the DSI link, 4 lanes):

| # | Hook | What it tests | Result for 1080p60 | Tag |
| --- | --- | --- | --- | --- |
| M-LT | `ltdc_encoder_mode_valid` (LT `2320-2368`) | `clk_round_rate(ltdc_clk, 148500000)` against the pad limit; the MP25 platform data sets **150 MHz** (DRV `289`; no `HWVER_40100` override in LT `2552-2580`). Above it: `MODE_CLOCK_HIGH`. A mode with the **preferred** flag returns `MODE_OK` after that check; any other mode must also round to within 5 per mille (`clock_tolerance`, LT `778-780`, i.e. about 742 kHz at 148.5 MHz). | passes if the rounded clock is at most 150 MHz. **Which rate the clock tree gives is not in the files read**, so a rate above 150 MHz (a coarse divider) is the one way this hook refuses 1080p, and I cannot exclude it. Expected to pass | read from source (code); inferred (rate) |
| M-ADV1 | `adv7533_mode_valid`, reached through `adv7511_bridge_mode_valid` for type ADV7535 (ADV `adv7511_drv.c:916-926`, `adv7533.c:103-121`) | `mode->clock > 148500` is `MODE_CLOCK_HIGH` | 148500 is **not** above 148500: passes **with no margin** | read from source |
| M-ADV2 | same function | `clock * bpp > 891000 * num_dsi_lanes`, with bpp from the DSI format (RGB888, so 24) and `num_dsi_lanes` from the DT (`adi,dsi-lanes = <4>`, `stm32mp257-dk-dt-display-source.md` row for `adv7535`) | 148500 * 24 = 3 564 000, and 891000 * 4 = 3 564 000: not above, so passes **with no margin** | read from source |
| M-ADV3 | `adv7533_mode_fixup` (`adv7533.c:123-146`) | picks 4 lanes above 80 MHz and 3 at or below; if that differs from the current DSI lane count it **detaches and re-attaches the DSI device**, a side effect inside a `TEST_ONLY` check, and fails the fixup if that fails | 148.5 MHz gives 4 lanes, the same as the DT: no change, no side effect | read from source (code); that the fixup runs in the check is inferred (bridge core not read) |
| M-DSI1 | `dw_mipi_dsi_bridge_mode_valid` (`dw-mipi-dsi.c:1041-1057`) to `dw_mipi_dsi_stm_phy_141_mode_valid` (`dw_mipi_dsi-stm.c:1126-1150`) | lane rate `clock * bpp / lanes` = 891 000 kbps, inside 80 000 to 2 500 000 kbps (the 1.41 limits) | passes (no `+20 %` margin is added: the ADV mode flags have no burst bit) | read from source |
| M-DSI2 | same function, non-burst branch (`:1152-1222`) | PLL search must reach the pixel clock within 5 per mille; HSYNC at least one 4-byte packet; HFP or HBP at least the HS-LP-HS turnaround | not decidable from the files alone for the exact EDID timings. **Expected to pass**: the same pad of checks accepted 1080p60 and 1080p50 in the A5 modeset trace ([`stm32mp257-dsi-modeset-source.md`](stm32mp257-dsi-modeset-source.md), "Comparison with the A5 row") | read from source (checks); inferred (outcome) |
| M-CRTC | `ltdc_crtc_atomic_check` (LT `1372-1384`) | forces `mode_changed` when `active_changed`; no other test; no check that a primary plane is in the state (neither `drm_atomic_helper_check_crtc_primary_plane` nor a similar call appears in LT or DRV) | no refusal from this hook | read from source |
| M-PL | `ltdc_plane_atomic_check` (LT `1566-1605`) | returns `0` at once for a plane with no framebuffer; otherwise only the scaling rules of the 2026-12-13 page | with every plane disabled, nothing to refuse | read from source |
| M-FMT | per-layer format limit | `non_alpha_only_l1` is `false` on `HWVER_40100/40101` (LT `2561`), so no format is confined to layer 1 | no format refusal tied to the modeset | read from source |
| M-CORE | DRM core: `ALLOW_MODESET` present, CRTC with `enable` and a valid mode, no "active needs a plane" rule | the flag is passed by the option; a request with an enabled CRTC and **no plane at all** is not refused by the core | inferred (core not read) |

**Reading of the table.** There is no check in the files read that refuses an enabled CRTC with no plane, and no format limit that the modeset adds. The two hooks that sit at their limit are the ADV7535's (148 500 kHz and 891 000 per lane), and they pass because the test is "above", not "at or above". **The 1080p60 mode is exactly on that limit. It leaves no room for any other mode.**

### Where a refusal could still come from

| # | Case | What would be seen | Tag |
| --- | --- | --- | --- |
| R1 | **The "preferred" mode is not 1080p.** The sink's own preferred mode may have been pruned by the bridge `mode_valid` (clock above 148500), and `driver_real` may then take the first mode. The DRM core sorts preferred modes first and prunes modes that fail `mode_valid`, so the first mode is the preferred one when any is flagged: **inferred**. The Rust side took the connector's first mode, 1920x1080, in every request of the 2026-12-13 run (comparison only: `liftoff-board-stm32mp257f-dk-2026-12-13.md` §4, "What the Rust `TEST_ONLY` requests asked"). If `driver_real` picks a different mode, M-LT, M-ADV and M-DSI apply to that mode. The run page must print the mode `driver_real` used (a header line, or `driver.err`). | inferred |
| R2 | M-LT rounds above 150 MHz: **every** frame would read `reject:EINVAL` on the final test, because the request is the same on all 34 frames. The Rust requests, with the same mode and the same CRTC state, were accepted in the earlier run (comparison only), which makes this unlikely. | inferred |
| R3 | A request with **no plane** is refused by the core (the "active CRTC needs a plane" question, M-CORE). Then the 32 frames with 0 placed read `reject:EINVAL placed=0/n`, while the 2 frames with one placed layer read `accept`. The 2026-12-13 page names this as its L9. It would not change any placement. | inferred |
| R4 | DSI or ADV state left over from Weston. A `TEST_ONLY` check writes no register (the glue's `mode_set` only stores the mode, DSI row 21). The one side effect in the path is M-ADV3, and it does nothing here. | read from source (DSI row 21, M-ADV3) |
| R5 | `MODE_ID` blob is not accepted: a blob is not a kernel rule that depends on the driver. A refusal there would come from `driver_real` itself (`blob create` failing) and would be reported by the driver as an error, not as a verdict. | inferred |

**Overall (inferred):** the modeset is **accepted** by the kernel on every frame, and the verdict differences below follow from placement alone. Most likely single surprise: R3 (zero-plane request). Next: R1 (a mode other than 1080p).

## 3. Predicted verdicts, per frame

Notation as the run's `liftoff.out`: `accept placed=m/n`, with `n` the frame's layer count. All cells are **inferred** from §1, §2 and the 2026-12-13 page rows they cite, unless the tag says "read from source". Under the main prediction (§2 overall) **libliftoff is `accept` on 34 frames, and on 32 of them places nothing**. The `advise` column is carried from the 2026-12-13 run (C4). The class follows `classify` (`tools/liftoff-crosscheck/src/real.rs:1070-1089`, read from source): both `accept` and `advise` placed more than libliftoff gives `advise-more-planes`.

Basis column: C2 = layer is `opaque` or `coverage`, nothing placed (read from source); C5 = the premul rule: an AR24 `premul` layer passes the skip rule and goes on the first plane in order, 34 (read from source for the rule and the plane walk, `alloc.c`, `plane.c`; that 34 comes first in the plane list is inferred from the id order of the probe).

| # | Frame | libliftoff | advise (carried) | Class | Basis, and what else the modeset could change |
| --- | --- | --- | --- | --- | --- |
| 0 | `two-planes` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2, C3 |
| 1 | `rotate` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2, C3 |
| 2 | `move-0` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2, C3 |
| 3 | `move-900` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2, C3 |
| 4 | `move-1800` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2, C3 |
| 5 | `move-2700` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2, C3 |
| 6 | `a-over-b` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2, C3. No background layer: only R3 is at stake |
| 7 | `b-over-a` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2, C3 |
| 8 | `alpha-plane` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2, C3. Layer alpha 32768 is not asked: the layer is dropped before it reaches a plane |
| 9 | `alpha-pixel` | **accept 1/2**: the AR24 `premul` layer on plane 34, the XR24 layer composed | accept 2/2 | `advise-more-planes` | C5. The request has one plane enabled (960x540 window on the primary): no plane limit refuses it (M-PL, L7, D7 of the 2026-12-13 page) |
| 10 | `combo-1-layer-full` | accept 0/1 | accept 1/1 | `advise-more-planes` | C2, C3 |
| 11 | `combo-2-layers` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2, C3 |
| 12 | `combo-3-layers` | accept 0/3 | accept 3/3 | `advise-more-planes` | C2, C3 |
| 13 | `combo-4-layers` | accept 0/4 | accept 2/4, target on 34, layers 2 and 3 on 42 and 49 | `advise-more-planes` | C2, C3 |
| 14 | `combo-5-layers` | accept 0/5 | accept 2/5 | `advise-more-planes` | C2, C3 |
| 15 | `combo-6-layers` | accept 0/6 | accept 2/6 | `advise-more-planes` | C2, C3 |
| 16 | `combo-7-layers` | accept 0/7 | accept 2/7 | `advise-more-planes` | C2, C3 |
| 17 | `combo-1-layer-partial` | accept 0/1 | accept 1/1 | `advise-more-planes` | C2, C3. A request with no primary content has no driver refusal (M-CRTC) |
| 18 | `combo-plane-alpha-50` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2, C3 |
| 19 | `combo-argb-opaque` | accept 0/2 | accept 1/2 (`BLEND`) | `advise-more-planes` | C2: an `opaque` AR24 layer is value 2, so it is refused by libliftoff too |
| 20 | `combo-blend-premultiplied` | **accept 1/2**: the AR24 `premul` layer (240x135) on 34 | accept 2/2 | `advise-more-planes` | C5 |
| 21 | `combo-blend-coverage` | accept 0/2 | accept 1/2 (`BLEND`) | `advise-more-planes` | C2 (value 1 is not 0) |
| 22 | `combo-upscale-2x` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2: the layer is `opaque`, so the kernel is not asked about its scaling. The scaling rule is not exercised by libliftoff here |
| 23 | `combo-downscale-2x` | accept 0/2 | accept 1/2 (`SCALING`) | `advise-more-planes` | C2 |
| 24 | `combo-rotate-90` | accept 0/2 | accept 1/2 (`TRANSFORM`) | `advise-more-planes` | C2. Nothing is sent to the primary at 90 degrees, so the unsafe committed-rot90 path is not reached (and nothing is committed) |
| 25 | `combo-off-screen` | accept 0/2 | accept 1/1 (the invisible layer dropped) | `advise-more-planes` | C2 |
| 26 | `combo-partly-off-screen` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2 |
| 27 | `combo-nv12` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2. The `opaque` blend value refuses the NV12 layer on every plane, before the format is looked at |
| 28 | `combo-nv12-upscale-2x` | accept 0/2 | accept 1/2 (`Backend`, 4 kernel `EINVAL` on the Rust side) | `advise-more-planes` | C2 |
| 29 | `combo-unsupported-format-HWLX` | `skipped:unsupported-format placed=0/2` | skipped (`buffer-14-not-made`) | `not-compared(liftoff-skipped)` | the format check runs before the CRTC check in `driver_real` (as the 2026-12-13 `liftoff.out` shows, comparison only), so the modeset does not reach it |
| 30 | `zpos-distinct-3` | accept 0/3 | accept 3/3 | `advise-more-planes` | C2, C3 |
| 31 | `zpos-inverted-3` | accept 0/3 | accept 3/3 | `advise-more-planes` | C2, C3 |
| 32 | `zpos-sparse-3` | accept 0/3 | accept 3/3 | `advise-more-planes` | C2, C3 |
| 33 | `zpos-bg-on-top-2` | accept 0/2 | accept 2/2 | `advise-more-planes` | C2, C3 |
| 34 | `combo-4-layers-beyond-planes` | accept 0/4 | accept 2/4 | `advise-more-planes` | C2, C3 |

### Predicted tally (inferred)

- **libliftoff**: 34 `accept` (frames 9 and 20 place 1 of 2, the other 32 place 0), 1 `skipped:unsupported-format` (frame 29). **No `skipped:crtc-inactive` frame is expected any more.** That is the change from 2026-12-13: 34 of 35 skipped become 34 of 35 asked.
- **Classes**: `advise-more-planes` = 34 and `not-compared(liftoff-skipped)` = 1. No `same-split`, `liftoff-more-planes`, `verdict-disagree` or `both-reject` (every frame has `advise` accept with at least 1 placed, and libliftoff places at most 1).
- **advise**: unchanged, 34 accept (24 with every layer placed, 10 with composed layers) and 1 skipped (C4).
- **engine**: unchanged, 24 accept and 10 reject (C4; reasons as the 2026-12-13 page lists).
- **Number of verdict differences between the modeset and the 2026-12-13 run**: only the libliftoff column changes, on 34 frames.

### If the main prediction does not hold

| Observation | Meaning | Tag |
| --- | --- | --- |
| 34 frames read `reject:EINVAL placed=0/n`, including frames 9 and 20 | The modeset itself is refused (R1 or R2). Class would be `verdict-disagree` on 34 frames. Check the mode `driver_real` used, the module parameter `clock_tolerance`, and the kernel's log lines of the bridge. | inferred |
| 32 frames read `reject:EINVAL placed=0/n`, frames 9 and 20 read `accept 1/2` | A request with no plane is refused (R3, L9 of the 2026-12-13 page). Placement is as predicted. Class `verdict-disagree` on those 32. | inferred |
| Some frames `skipped:crtc-inactive` | The option was not on for that run (the copy of the frame file lacks the directive, or the driver was an older build). Not a kernel result. | inferred |
| Frames 9 or 20 read `accept 0/2` | The skip rule or the premul value differs from the reading (`driver.err`'s `pixel blend mode values` line says which numbering was used). | read from source (LL), inferred (outcome) |
| Any libliftoff placement of an `opaque` layer | Contradicts C2. Finding for the run page, not a triage note. | inferred |

## 4. What the modeset run settles that the 2026-12-13 run could not

1. **Lead L-1 on a real device** (an `opaque` layer on a plane with no blend property): answered by frames 9 and 20 (1 placed) against the 32 frames with 0 placed. The planner comparison stays masked by it, as the 2026-12-13 page's §3.1 and G1 say; a `premul` variant of the frame file would lift the mask. That is outside this item.
2. **The first kernel verdict on libliftoff's own `TEST_ONLY` on this board**: the final test of a request with all planes disabled (32 frames) and with one plane (2 frames).
3. **Whether the DSI and ADV7535 hooks accept the preferred mode in a libliftoff-made request.** Predicted to pass at the exact limits of M-ADV1 and M-ADV2.

## 5. Caveats

- A `TEST_ONLY` accept is not a picture. This page says nothing about colour, tearing or timing.
- A mode with a pixel clock above 148 500 kHz cannot be in the connector's list on this bridge, and 1080p60 sits exactly on the limit (M-ADV1, M-ADV2).
- The DRM core is not read. M-CORE, R1 and the check order in §2 depend on it.
- This page does not read the option's own code (item `le-modeset-option`, still changing). If that code builds a different request than the one named in the task (for example it adds the mode blob only on frames with a placed layer), §1 C3 and §3 change.
- No board address, host name, serial number, credential or UART path is in this file.
