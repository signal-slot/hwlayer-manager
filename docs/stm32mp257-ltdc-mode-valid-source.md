# STM32MP257 LTDC: mode_valid, pixel clock limits and the mode list, read from source (A5 baseline)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Date of writing: 2026-11-28. **Nothing here is a board result and no board was touched.** Every claim carries a tag: **read from source** (stated by kernel code) or **inferred** (a conclusion drawn from it). The observed A5 result is not restated as new evidence; it lives in `stm32mp257-board-scenarios-2026-11-28-trace.md` (and the earlier run in [`stm32mp257-board-scenarios.md`](stm32mp257-board-scenarios.md)).

## Sources and an honest limit

| Name | Repository, ref, commit | Used for |
| --- | --- | --- |
| ST 6.6 | `STMicroelectronics/linux`, branch `v6.6-stm32mp` (tag `v6.6-stm32mp-r3.1`), commit `548f960c059bc4b9165cb69895fd67551f6061ca`, kernel 6.6.129. This is the tree the board runs. | `ltdc.c`, `drv.c`, `ltdc.h` rows, carried over from the earlier notes |
| ST 6.18 | same repository, branch `v6.18-stm32mp` (tag `v6.18-stm32mp-r1`), commit `3056405e0479330b0889c2a971452bfd10014b70` | the diff rows only |
| Mainline v6.12 | `torvalds/linux`, tag `v6.12`, `drivers/gpu/drm/stm/ltdc.c` (<https://raw.githubusercontent.com/torvalds/linux/v6.12/drivers/gpu/drm/stm/ltdc.c>, tag v6.12) | function bodies of `ltdc_crtc_mode_valid` and `ltdc_crtc_mode_fixup`, read in this session |

**Limit.** In this session the three fetches of ST's files (`ltdc.c`, `drv.c` and the binding `Documentation/devicetree/bindings/display/st,stm32-ltdc.yaml` at the 6.6 commit) returned HTTP 429, so the **ST-tree rows are carried over, with their line numbers, from** [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md), [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md) and [the source note](platform-capabilities.md#stm32mp257-ltdc), which read those files earlier. The bodies of the ST `ltdc_encoder_mode_valid` were **not** re-read here; the mainline bodies were. The mainline fetch was truncated by the fetch tool at about 40 kB of 63 kB, so only the parts quoted below were read verbatim. The DT binding, the `dw_mipi_dsi_stm` driver and `adv7511` were **not** read at all; what is said about them is marked open. A later session with working network access should re-read the rows marked "to re-read".

## 1. Where modes are validated

| Claim | Where | Tag |
| --- | --- | --- |
| In ST 6.6 the check is `ltdc_encoder_mode_valid` (an encoder helper). It returns `MODE_CLOCK_HIGH` above the pad limit, and applies a clock tolerance of 5 per mille (module parameter `clock_tolerance`) unless the mode is the preferred one | `ltdc.c:2328-2373`, limit at `2351-2352` (6.6); `2320-2368`, limit at `2343-2344` (6.18) | read from source (carried over) |
| In mainline v6.12 the check is `ltdc_crtc_mode_valid`, a CRTC helper, not an encoder helper. The pad limit and a fixed tolerance are there; the encoder helper is absent | `ltdc.c:ltdc_crtc_mode_valid` (v6.12); `ltdc.c:832`, limit `852` in the version `stm32mp257-ltdc-source-full.md` compared | read from source |
| The two trees therefore put the same rules in different places. For code that must run on the board (ST 6.6) the encoder helper is the one that counts | the rows above | inferred |
| Neither tree has a plane- or framebuffer-level mode check; `ltdc_crtc_atomic_check` only forces `mode_changed` when `active_changed`. There is no bandwidth or FIFO check at check time, so a mode that passes `mode_valid` can still underrun at run time (logged "ltdc fifo underrun: please verify display mode") | `ltdc_crtc_atomic_check`, `ltdc_irq*` (via docs/platform-capabilities.md (STM32MP257 section)) | read from source (carried over); that a TEST_ONLY commit passes for such a combination is inferred |

## 2. Mainline `ltdc_crtc_mode_valid`, read in this session

In v6.12, in this order (`ltdc.c:ltdc_crtc_mode_valid`):

| Step | Code | Tag |
| --- | --- | --- |
| 1 | `target = mode->clock * 1000`; the window is `target ± CLK_TOLERANCE_HZ` with `CLK_TOLERANCE_HZ` = 50 Hz | read from source |
| 2 | `result = clk_round_rate(ldev->pixel_clk, target)`: the clock framework is asked what it can really produce, without changing the rate | read from source |
| 3 | `result > ldev->caps.pad_max_freq_hz` gives `MODE_CLOCK_HIGH`. This test comes **before** the preferred-mode exemption, so the pad limit applies to every mode | read from source |
| 4 | A mode with `DRM_MODE_TYPE_PREFERRED` returns `MODE_OK` here, without the window test. The comment says panels have larger clock tolerances than HDMI | read from source |
| 5 | Otherwise `result` outside the window gives `MODE_CLOCK_RANGE` | read from source |
| 6 | The function checks no width, height, blanking or sync length. A mode with an exact clock but a geometry the LTDC timing registers cannot hold is not rejected here | read from source (absence in the function body); inferred that it falls to the register widths below |

## 3. Pixel clock: rounding, setting and the 6.6 tolerance

| Claim | Where | Tag |
| --- | --- | --- |
| The pad limit is `caps.pad_max_freq_hz`, taken from the match data `ltdc_plat_data`, which has this one field | `ltdc.h:49-51`; `drv.c:269-280` (6.6) | read from source (carried over) |
| For the MP25 compatibles the value is `stm_drm_plat_data_mp25 = { .pad_max_freq_hz = 150000000 }`, used for both `st,stm32mp251-ltdc` and `st,stm32mp255-ltdc`; the non-MP25 data is 90000000 | `drv.c:273-275`, `269-271`, `279-280` | read from source (carried over) |
| The 4.x hardware-version case (the MP25 one) does not override the value. The overrides of 65 MHz and 150 MHz belong to the 1.2.0 and 2.1.1 cases | `ltdc.c:2485` (assignment), `2504`, `2550` (6.6); `2476`, `2495`, `2541` (6.18) | read from source (carried over) |
| The compatible lists differ by branch (6.6 matches `st,stm32mp25-ltdc` for the LVDS-clock choice, 6.18 `st,stm32mp255-ltdc`); the 150 MHz limit is the same | [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md) row 31 | read from source (carried over) |
| The board's selected output is 1920x1080 at 148500 kHz, 1.5 MHz below 150 MHz, so the common 1080p modes pass the pad test; 4K at 30 Hz (297 MHz) and 1080p at 120 Hz would not | arithmetic on the limit; the 148500 kHz is the value recorded in [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) | inferred |
| The tolerance window in 6.6 is 5 per mille of the target: for 148500 kHz that is about 742 kHz either way, against 50 Hz in mainline. So 6.6 accepts a mode whose rounded clock is far from the exact one; mainline rejects it unless the mode is preferred | `clock_tolerance` (`ltdc.c:781` declaration, via docs/platform-capabilities.md (STM32MP257 section)); the 50 Hz is section 2 | read from source (carried over) for the parameter; the numbers are arithmetic, inferred. The exact test in the 6.6 body is to re-read |
| `mode_valid` does not set the rate. Mainline `ltdc_crtc_mode_fixup` calls `clk_set_rate(pixel_clk, mode->clock * 1000)`, fails (`return false`) when that returns an error, and stores `clk_get_rate() / 1000` in `adjusted_mode->clock` | `ltdc.c:ltdc_crtc_mode_fixup` (v6.12) | read from source |
| In ST 6.6 and 6.18 the rate is set in `ltdc_crtc_atomic_enable` to `mode->clock * 1000`; for an LVDS encoder the pixel clock is first reparented to the LVDS clock. The MP255 clocks are `bus`, `lvds` (only when an `st,stm32mp25-lvds` node is available), `ref` as pixel clock and `lcd` as LTDC clock | `ltdc_get_clk`, `ltdc_crtc_atomic_enable` (via docs/platform-capabilities.md (STM32MP257 section)) | read from source (carried over) |
| The ST helper tests for `DRM_MODE_ENCODER_LVDS` while `ltdc_encoder_init` always creates `DRM_MODE_ENCODER_DPI`. So the LVDS-clock branch of the check would not be taken on this board's DSI route | `ltdc_encoder_init`, `ltdc_encoder_mode_valid` (via docs/platform-capabilities.md (STM32MP257 section)) | read from source (carried over); the consequence is inferred |
| In mainline the sync and clock polarity come from the mode and the bridge: `DRM_MODE_FLAG_PHSYNC` sets `GCR_HSPOL`, `PVSYNC` sets `GCR_VSPOL`; the bus flags `DRM_BUS_FLAG_DE_LOW` and `PIXDATA_DRIVE_NEGEDGE` set `GCR_DEPOL` and `GCR_PCPOL`, taken from `bridge->timings->input_bus_flags` or from the connector. ST 6.6 does the same (`ltdc.c:1106-1111`); ST 6.18 reads them from the bridge state (`ltdc.c:1105-1110`) | `ltdc.c:ltdc_crtc_mode_set_nofb` (v6.12); diff note item 3 | read from source |

## 4. Maximum resolution

| Claim | Where | Tag |
| --- | --- | --- |
| The framebuffer size cap is `STM_MAX_FB_WIDTH` = `STM_MAX_FB_HEIGHT` = 2048, used as `mode_config.max_width` and `max_height`. It bounds **framebuffers and plane sizes**, not the CRTC mode; a 1920x1080 mode and buffer fit | `drv.c:35-36`, `94-98` (6.6); `drv.c:33-34`, `94-95` (6.18) | read from source (carried over) |
| A mode wider or taller than 2048 is not rejected by `mode_valid` (section 2 has no size test). Whether the core refuses a framebuffer larger than the cap but accepts the mode, and what the LTDC timing registers can hold, is not in the rows read | section 2; registers not read | inferred (open) |
| `ltdc_plat_data` carries no per-variant size field, and the 6.6 and 6.18 code selects the variant by the hardware identifier register (`ltdc.c:2484`, cases at `2487-2608`), not by compatible. So the source gives **no separate maximum resolution for MP251, MP255 and MP257** apart from the 2048 cap and the 150 MHz pad limit that all three share | `ltdc.h:49-51`; `stm32mp257-ltdc-sync-source.md` "MP25 hardware version" | read from source (carried over) for the facts; the conclusion is inferred |
| What differs per variant is the layer count (`nb_layers`), set by the RIF firewall (a refused `l3` removes layer 3, plane 49) and the scaler layers; see [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) Q4. Neither changes mode validation | `ltdc_get_caps` (via that note) | read from source (carried over) |
| The width and height of the timing fields (SSCR, BPCR, AWCR, TWCR) and ST's reference-manual limits are the place a hardware maximum would be stated. Not read here; `docs/stm32mp257-ltdc-q4-manual.md` (planned, not yet merged) is the item reading the manual for Q4 | none | open |

## 5. Interaction with the DSI and ADV7535 chain (what A5 exercises)

The chain is LTDC, DSI host `dsi@48000000` (`st,stm32mp25-dsi`, driver `dw_mipi_dsi_stm`), ADV7535 at `hdmi@3d` (`adi,adv7535`, driver `adv7511`), HDMI-A connector. It was recorded on the board in [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) (Q8); this note only uses it as the topology.

| Claim | Where | Tag |
| --- | --- | --- |
| The connector's mode list is built by the DRM core from the sink's EDID, read through the ADV7535, and each candidate mode is passed down the chain: connector, bridges (each bridge's `mode_valid`), encoder, CRTC. A mode survives only if every stage accepts it. The LTDC check of sections 2 and 3 is one stage of several | generic DRM probe helpers (`drm_helper_probe_single_connector_modes`, `drm_bridge_chain_mode_valid`); not read in the ST tree | inferred |
| The LTDC stage knows nothing about the sink or the DSI link. It sees only `mode->clock` and the flags. So it passes a mode the DSI lanes or the ADV7535 cannot carry, and the later stage rejects it | sections 2 and 3 | inferred |
| The ADV7535 is driven by `adv7511`, which has its own `mode_valid` and, for the DSI-fed parts, a check against the DSI lane rate. Its limits (pixel clock ceiling, lane-rate formula) were **not read** here | `drivers/gpu/drm/bridge/adv7511/` | open; to re-read. `docs/stm32mp257-adv7535-modeset-source.md` (planned, not yet merged) is the item reading this path |
| The DSI host driver `dw_mipi_dsi_stm` has its own `mode_valid` that checks the pixel clock against the D-PHY and PLL; the limits were **not read** here | `drivers/gpu/drm/stm/dw_mipi_dsi-stm.c` | open; to re-read |
| The LTDC output reaches the DSI host through `endpoint@0` of the LTDC port, so the LTDC pads' 150 MHz limit applies on the DSI route as well as the LVDS one. The LVDS endpoint is off on this image, so no LVDS-specific path applies | DT as recorded in the Q8 note | observed 2026-11-28 (the DT state, in that note); the reading that the pad limit applies is inferred |
| A5 switches 1920x1080@60 to 1920x1080@50 and back. Both candidates are in the sink's list (the sink offers 1920x1080, 1280x720, 800x600 and 720x400 in the earlier run's record). Both have a clock far below the pad limit, so the LTDC stage would not reject either; the 5 per mille tolerance in 6.6 is wide, and an exactly producible clock is not needed for the non-preferred 1080p50 mode | the rows of sections 2 and 3 | inferred. The actual result is in the trace file linked at the top and is not repeated here |
| A non-preferred mode needs a clock within tolerance of the target. On 6.6 that is 5 per mille, so whether `clk_round_rate` lands inside it depends on the board's clock tree (`ref`, PLL dividers), which is not in the files read | `ltdc_encoder_mode_valid` | inferred (open) |
| A mode change through `DRM_MODE_ATOMIC_ALLOW_MODESET` on the same connector goes through the CRTC disable and enable; the pixel clock is set again in `ltdc_crtc_atomic_enable` (section 3). The bridge chain is re-enabled after the CRTC, so the HDMI link retrains during the switch | `ltdc_crtc_atomic_enable`; the bridge order is the generic DRM atomic helper order | inferred |

## 6. What this means for a scenario or planner

| Item | Finding | Tag |
| --- | --- | --- |
| Pick the mode from the connector's list, not from a hardcoded size, as the harness does | the mode list is the intersection of EDID and every stage's `mode_valid` | inferred |
| A candidate with a clock above 150 MHz is rejected by the LTDC stage on every variant of this chip | section 3 | read from source (limit), inferred (for every variant) |
| The 150 MHz limit leaves about 1.5 MHz of room above 1080p60. A scenario asking for a larger mode is expected to be absent from the list, which is a different failure from a commit being refused | sections 3 and 5 | inferred |
| A TEST_ONLY commit with an unlisted mode is refused by the core's mode checks and not by LTDC hardware limits | generic DRM atomic check; not read in ST's tree | inferred |

## Open rows

**Note, 2026-11-29: fetch failed, row 1 stays open.** A second attempt to read the ST 6.6 `ltdc.c` and the `st,stm32-ltdc.yaml` binding at commit `548f960c059bc4b9165cb69895fd67551f6061ca` did not get any file. The shallow `git clone` of `STMicroelectronics/linux` (branch `v6.6-stm32mp`) and the `curl` of the raw files were first refused by the work environment (no network permission). After permission for one request was granted, a `curl -I` of the raw `ltdc.c` at that commit returned HTTP 429 (rate limited, 2026-11-29 08:21 UTC), the same answer as in the 2026-11-28 session. No ST tree under the project's dependency cache holds that commit's `drivers/gpu/drm/stm`, so there was nothing local to read. No row above was changed and no new claim was made.

1. Re-read the ST 6.6 `ltdc_encoder_mode_valid` and `ltdc_crtc_atomic_enable` bodies, and the `st,stm32-ltdc.yaml` binding (for any `max-freq` or `st,burstlen`-like property), when the network allows it. The mainline bodies are quoted above.
2. The `dw_mipi_dsi_stm` and `adv7511` `mode_valid` limits (section 5).
3. The hardware maximum of the LTDC timing fields from the reference manual (section 4).
