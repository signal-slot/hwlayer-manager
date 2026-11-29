# STM32MP257F-DK: WP5-07 precheck, does session C Q8 show a second output route?

Date of writing: 2026-11-29. This is **portability evidence only**. It counts toward neither M1, M2 nor M3.
Nothing was measured for this note: it reads existing repository docs. No board was used and no file other than this one
was changed.

## Question and short answer

WP5-07 (see [`open-issues.md`](open-issues.md)) asks whether a leased output can run while a compositor (Weston) owns
another connector. Its roadmap entry for the STM32MP257 says to take it up only if session C Q8 shows a second output route.

**Answer: Q8 shows no second route on the DK image. Recommendation: no-go for a board run of WP5-07 on the STM32MP257F-DK
as it stands.** There is one connector, one encoder and one CRTC, and the driver source gives one CRTC for the whole SoC.
A lease needs its own CRTC, so a lease next to Weston cannot be built here, even if the LVDS route were enabled.

## Tags

- **observed** plus a date (for example 2026-11-28): seen on the board in the named session. Only quoted here from
  [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) (Q8). Not re-checked.
- **read from source**: stated by ST's kernel tree, as pinned in
  [`stm32mp257-ltdc-output-routes-source.md`](stm32mp257-ltdc-output-routes-source.md) and
  [`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md) (branch `v6.18-stm32mp`, commit
  `3056405e0479330b0889c2a971452bfd10014b70`). Those notes were read through a web-fetch agent: function names, few line
  numbers. The board kernel is 6.6.129, so v6.18 behaviour on the board is inferred.
- **inferred**: a conclusion from the rows, not stated by any file.

The LVDS source note
`stm32mp257-lvds-source.md` is not in the tree on 2026-11-29 (its item is still in review).
LVDS facts here come from the two notes above only. The WP5 docs
([`wp5-coexistence-survey.md`](wp5-coexistence-survey.md), [`wp5-evidence-index.md`](wp5-evidence-index.md),
[`wp5-proposal.md`](wp5-proposal.md)) were read, not changed.

## 1. What Q8 observed

| # | Row | Tag |
|---|---|---|
| 1 | One connector: `HDMI-A-1` (id 32), connected, 1920x1080. `/sys/class/drm` holds only `card0` and `card0-HDMI-A-1`. No LVDS, DSI or DPI connector exists | observed 2026-11-28 |
| 2 | One encoder (id 31). Its bridge chain is the DSI host (`st,stm32mp25-dsi`) then the ADV7535 HDMI bridge on I2C | observed 2026-11-28 |
| 3 | One CRTC (id 41). Every plane lists `crtc-0` as available. Connector, encoder and plane masks are all 1 | observed 2026-11-28 |
| 4 | `possible_crtcs` of the encoder itself was not printed (`modetest -e` was not run, to stay without a DRM-master program). `0x1` follows from the single CRTC and `encoder_mask=1` | inferred |
| 5 | `possible_clones` was not read on the board | inferred (not observed; source says 0, see row 11) |
| 6 | Device tree: LTDC, DSI and ADV7535 `okay`. LVDS, `panel-lvds` and its backlight `disabled`. The LTDC `port` has two endpoints, one for DSI and one for LVDS | observed 2026-11-28 |
| 7 | Modules: `stm_drm`, `dw_mipi_dsi_stm`, `dw_mipi_dsi`, `adv7511`, `drm_dma_helper`, `galcore`. No LVDS or panel module | observed 2026-11-28 |
| 8 | DRM master: only `seatd` (Weston runs under it). Plane 34 shows Weston's 1920x1080 buffer, planes 42 and 49 idle | observed 2026-11-28 |
| 9 | Second physical sink: none. There is one HDMI sink behind the ADV7535 | observed 2026-11-28 |

## 2. What the source says about a second CRTC or route

| # | Row | Tag |
|---|---|---|
| 10 | One LTDC instance. The driver has `NB_CRTC 1` and calls `drm_vblank_init(ddev, NB_CRTC)` once. Every plane gets `possible_crtcs = 0x1`. No second LTDC node or `ltdc2` was found | read from source |
| 11 | The LTDC makes one encoder per working endpoint of its single port. Each encoder has `possible_clones = 0` ("No cloning support") and `possible_crtcs = 0x1`. So N routes give N encoders and still one CRTC | read from source |
| 12 | `ltdc_crtc_atomic_enable` serves the first encoder found on the CRTC. For an LVDS encoder it sets the pixel-clock parent to the LVDS clock, otherwise to the LTDC kernel clock. The pixel clock has one parent at a time | read from source |
| 13 | A second route exists in the SoC and the device tree: LVDS (compatible `st,stm32mp25-lvds`, output on its port 1, optional port 2 for a dual-link panel). It is a bridge to one panel over one or two links. No code for two independent panels was seen | read from source |
| 14 | The LTDC binding says its two endpoints "cannot be activated simultaneously" | read from source |
| 15 | So the DK offers alternatives (DSI to HDMI, or LVDS, or parallel RGB), never two at once. Even with LVDS enabled there would be two connectors on one CRTC, and switching is a full modeset | inferred |
| 16 | Whether the silicon could drive DSI and LVDS from one LTDC at the same time is not settled: the reference manual was not read for this. The driver does not use such a mode in any case | inferred (open) |
| 17 | The note on routes could not read all of `lvds.c` (the two-output note read about 1000 of 1308 lines); `lvds_probe` and the bridge ops of that note were partly unread | read from source (limit of the read) |

## 3. Go / no-go for WP5-07

**NO-GO on the STM32MP257F-DK for the coexistence test (leased output next to a Weston-owned connector).** Reasons:

| # | Reason | Tag |
|---|---|---|
| 18 | Q8 shows one connector, one encoder, one CRTC. There is no second route to lease | observed 2026-11-28 |
| 19 | A DRM lease hands a CRTC, connectors and planes to the lessee. Weston owns the only CRTC, so nothing is left to lease while it runs. Stopping Weston and leasing the single output would only repeat the standalone lease case that M1 already covers | inferred |
| 20 | The LVDS route is `disabled` in the device tree. Enabling it is a device-tree change on boot media, which the device rules of plan 471 forbid. And with one CRTC it would still give "one of two", not "both" | observed 2026-11-28 (disabled); read from source (one CRTC) |
| 21 | The WP5-07 gap needs "a board with two outputs, or a recorded blocked by hardware" ([`open-issues.md`](open-issues.md)). This board fits the second part. The route-level reason (one CRTC) is stronger than "no second sink is plugged in", which is the reason for the other boards in [`wp5-coexistence-survey.md`](wp5-coexistence-survey.md) | inferred |

Line for the planner: **WP5-07 on STM32MP257F-DK: no-go. Record as blocked by hardware and driver (one CRTC). Do not spend
board time on it.** The fake-backend two-output test models something this driver does not offer and should stay
labelled inferred.

This does not close WP5-07. It only removes this board from the candidate list. Boards with two CRTCs (the RK3588 and
Raspberry Pi 5 entries of the survey) stay as they are.

## 4. What would be needed on the board (only if the owner wants to revisit)

Not run, none of it allowed by the plan-471 device rules. Listed for the record.

| # | Need | Tag |
|---|---|---|
| 22 | A device tree that enables the LVDS node, a panel and its backlight (boot-media change, owner approval), plus an LVDS panel on the connector | inferred |
| 23 | A kernel with `CONFIG_DRM_STM_LVDS` and the LVDS driver (no LVDS module was loaded on 2026-11-28) | observed 2026-11-28 (module absent); inferred (config) |
| 24 | Read-only checks first: `modetest -c -e -p` for `possible_clones` per encoder; `clk_summary` for the pixel-clock parent | inferred |
| 25 | With both routes enabled: an atomic `TEST_ONLY` commit putting both connectors on the one CRTC (expect refusal), each connector alone, and a switch between them with `fifo_underrun_error` watched | inferred |
| 26 | For the true WP5-07 question, a second **CRTC**. That means other hardware, not a setting on this board | inferred |
| 27 | The reference-manual read of the LTDC, DSI and LVDS blocks for a hard output mux or a dual-sink mode (row 16) | inferred |

## 5. Open questions

| # | Question | Tag |
|---|---|---|
| 28 | Does the silicon allow DSI and LVDS from one LTDC at once? Reference manual not read | inferred (open) |
| 29 | `possible_clones` and encoder `possible_crtcs` on the board were never printed | open |
| 30 | The topology doc records an `st,syscon` property on the LTDC node. No file read consumes it, so a hidden route selector cannot be excluded | open (the source notes call it unconsumed: inferred) |
| 31 | Does kernel 6.6.129 behave like v6.18 on the clock-parent branch? The compatible differs (`st,stm32mp25-ltdc` on the board, `st,stm32mp255-ltdc` in 6.18) | inferred (open) |
| 32 | `lvds.c` was only partly read, and `stm32mp257-lvds-source.md` is not merged. Re-check rows 13 and 17 when it lands | open |
| 33 | Does a lease of the single output while Weston is stopped behave like M1's standalone lease on this board? That is not WP5-07, and no run exists | open |
