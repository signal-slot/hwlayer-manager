# ADV7535 bridge: EDID read, mode list and mode filtering, read from source

Date of reading: 2026-11-29. **Nothing here is a board measurement.** Every row is tagged **read from source** (stated by the code read) or **inferred** (a conclusion drawn from it). No board was touched and no address appears in this file.

## Pin

| Item | Value | Tag |
| --- | --- | --- |
| Source | Mainline Linux tag **v6.18**, `drivers/gpu/drm/bridge/adv7511/adv7511_drv.c` and `adv7533.c` (`adv7533.c` is 185 lines). Raw files: `https://raw.githubusercontent.com/torvalds/linux/v6.18/drivers/gpu/drm/bridge/adv7511/adv7511_drv.c` and the same path with `adv7533.c`. | read from source |
| Line numbers | `adv7511_drv.c` (1507 lines) was re-fetched with `curl` on 2026-11-29 and the cited anchors were checked with `grep -n`: 516 (`adv7511_get_edid_block`), 540 (200 ms wait), 604 (`drm_edid_read_custom`), 823 (`tmds_char_rate_valid`), 844 (`adv7533_mode_valid` call), 988, 1323, 1423/1434 (`max_lane_freq_khz`), 1439 (`hpd_override_enable`) all match. The other `adv7511_drv.c` numbers were taken from a web-fetch helper's hand count and not individually checked. `adv7533.c` could not be re-fetched (`curl` returned an HTTP error), so every `adv7533.c:N` number is the helper's count and unchecked: spot-check before relying on one. | caveat |
| Board kernel | The STM32MP257F-DK runs a 6.6-based ST kernel (see the other STM32MP257 baselines), not v6.18. That its adv7511 driver behaves like v6.18 is **not established**: the EDID and mode-filter code was reworked between 6.6 and 6.18 (see "Not read"). | inferred |

`adv7511_drv.c:N` and `adv7533.c:N` below are lines of those files at v6.18.

## 1. How the EDID is read

| Fact | Where | Tag |
| --- | --- | --- |
| The bridge registers `DRM_BRIDGE_OP_DETECT \| DRM_BRIDGE_OP_EDID \| DRM_BRIDGE_OP_HDMI`, plus `DRM_BRIDGE_OP_HPD` only when the I2C device has an interrupt. The bridge type is `DRM_MODE_CONNECTOR_HDMIA`. So EDID and mode listing go through the bridge-connector helper, not through a driver-owned connector | `adv7511_drv.c:1323-1327`, `1353` | read from source |
| Bridge funcs: `.mode_valid`, `.attach`, `.detect`, `.edid_read`, `.atomic_enable/disable`, `.hdmi_tmds_char_rate_valid` | `adv7511_drv.c:976-988` | read from source |
| `attach` forwards to a next bridge if one is set. It creates a connector (`drm_bridge_connector_init`) only when the caller did **not** pass `DRM_BRIDGE_ATTACH_NO_CONNECTOR`; with the flag it makes none | `adv7511_drv.c:847-865`, `760-774` | read from source |
| `.edid_read` calls `adv7511_edid_read()`, which wraps `drm_edid_read_custom(connector, adv7511_get_edid_block, adv7511)` (the call itself is at line 604) | `adv7511_drv.c:587-610`, `882-888` | read from source |
| EDID can only be read with the chip powered: if `adv7511->powered` is false the helper calls `__adv7511_power_on()`, rewrites `ADV7511_REG_EDID_I2C_ADDR` (it may be cleared), reads, then calls `__adv7511_power_off()` again | `adv7511_drv.c:592-607` | read from source |
| Block read: `adv7511_get_edid_block()` rejects `len > 128`. Per 256-byte segment (`block / 2`) it reads `ADV7511_REG_DDC_STATUS`; if the status is not 2 it clears `edid_read`, writes the segment number to `ADV7511_REG_EDID_SEGMENT` and waits up to **200 ms** for the EDID-ready condition. It then reads the segment from the EDID I2C address in four transfers of 64 bytes into a 256-byte buffer, and copies the 128-byte half for even or odd `block` | `adv7511_drv.c:516-581` | read from source |
| The wait is `wait_event_interruptible_timeout` when the I2C device has an IRQ, otherwise a poll of `adv7511_irq_process()` every 25 ms. It returns `-EIO` if `edid_read` never became true | `adv7511_drv.c:493-514` | read from source |
| `edid_read` is set in `adv7511_irq_process()` on `INT0_EDID_READY` **or** `INT1_DDC_ERROR`, so a DDC error ends the wait early and counts as "read done"; the data transfer that follows then decides success | `adv7511_drv.c:461-467` | read from source |
| `INT0_EDID_READY \| INT0_HPD` and `INT1_DDC_ERROR` are enabled in `__adv7511_power_on()` when an IRQ exists | `adv7511_drv.c:311-323` | read from source |

## 2. How modes are filtered

| Fact | Where | Tag |
| --- | --- | --- |
| The driver has no `get_modes` of its own at v6.18. The mode list comes from the EDID that `drm_edid_read_custom()` returns, through the bridge-connector helper. The driver only reads `connector->display_info.is_hdmi` (lines 232 and 243) | `adv7511_drv.c:232`, `243`, `604` | read from source |
| The helper code that turns the EDID into probed modes and calls the bridge `mode_valid` (`drm_bridge_connector.c`, `drm_edid.c`) was **not** read | | not read |
| Bridge `mode_valid`: for a chip without DSI it returns `MODE_OK`; otherwise it returns `adv7533_mode_valid()` | `adv7511_drv.c:835-845` | read from source |
| `adv7533_mode_valid()` (the DSI lane and clock limit): `bpp = mipi_dsi_pixel_format_to_bpp(dsi->format)`; the mode is refused with `MODE_CLOCK_HIGH` if `mode->clock * bpp > max_lane_freq_khz * num_dsi_lanes`; otherwise `MODE_OK`. That is the only mode check in the function: no resolution, refresh or sync check | `adv7533.c:100-111` | read from source |
| The DSI format the driver attaches with is `MIPI_DSI_FMT_RGB888` (24 bpp), so the test is `clock * 24 > max_lane_freq_khz * lanes`. DSI mode flags are video, sync pulse, no EoT packet, HSE | `adv7533.c:150-153` | read from source |
| Lane count comes from the DT property `adi,dsi-lanes`, accepted only for 2 to 4; the return value of the property read is not checked, so a missing property reads an uninitialised value | `adv7533.c:162-171` | read from source |
| Chip limits: ADV7511 `max_mode_clock_khz` 165000, no lane limit; ADV7533 `max_mode_clock_khz` 80000, `max_lane_freq_khz` 800000; **ADV7535** `max_mode_clock_khz` 148500, `max_lane_freq_khz` 891000, `hpd_override_enable` true | `adv7511_drv.c:1410-1440` (ADV7535 at 1430-1440) | read from source |
| Second filter, on the TMDS character rate: `adv7511_bridge_hdmi_tmds_char_rate_valid()` returns `MODE_CLOCK_HIGH` if `tmds_rate > 1000 * max_mode_clock_khz`. This is a separate limit from the lane limit and applies to every chip variant | `adv7511_drv.c:822-833` | read from source |
| Worked numbers with the 4-lane case, **inferred** from the two formulas above and the chip table: ADV7535 with 2 lanes allows `clock <= 891000*2/24 = 74250` kHz, with 3 lanes 111375 kHz, with 4 lanes 148500 kHz (which equals `max_mode_clock_khz`, so 4 lanes make the two limits agree). 1080p60 needs 148500 kHz and so needs 4 lanes; 1080p at 30 Hz or 720p60 (74250 kHz) fit 2 lanes. These are bounds from the source, not a list of modes the board shows | `adv7533.c:107`, `adv7511_drv.c:1433-1434` | inferred |
| Which `adi,dsi-lanes` value the DK device tree gives was **not** read here, so which row applies to the board is not known | | not read |
| Refresh handling at modeset: `adv7511_mode_set()` sets the low-refresh-rate field from `drm_mode_vrefresh()` (<=24, <=25, <=30 Hz, else none). It is a register setting, not a filter | `adv7511_drv.c:727-741` | read from source |

## 3. Fallback when the EDID read fails

| Fact | Where | Tag |
| --- | --- | --- |
| `adv7511_edid_read()` returns whatever `drm_edid_read_custom()` returns. The driver adds no default modes, no fixed mode and no "failed to get EDID" handling of its own | `adv7511_drv.c:587-610` | read from source |
| A failed block read (`-EIO` after the 200 ms wait, or an I2C error) is returned up to `drm_edid_read_custom()` as the block callback result | `adv7511_drv.c:536-543`, `561-566` | read from source |
| What the core does with a failed or empty EDID (typically: the connector's mode list stays empty, or the core adds its standard fallback modes) is core behaviour that was **not** read, so this file does not state it | | not read |
| Detect side: `adv7511_detect()` reports `connected` from the `ADV7511_STATUS_HPD` bit and `disconnected` if the status register read fails. It re-powers the chip when a pending HPD interrupt and an already powered chip show a reconnect; for the ADV7535 (`hpd_override_enable`) it re-enables the HPD override bit instead of the HPD source bits | `adv7511_drv.c:612-654` | read from source |
| `adv7511_hpd_work()` applies the same rule on an interrupt: status from the register, re-power on a plug while powered, and `drm_bridge_hpd_notify()` only if the status changed | `adv7511_drv.c:404-436` | read from source |
| The ADV7535 needs the HPD override bit set at power-on, per the comment | `adv7511_drv.c:325-337` | read from source |

## 4. What this means for the A5 modeset scenario

All rows here are **inferred** from the source above (v6.18, not the board's kernel). None is observed.

- A5 needs a second mode that the DSI path accepts. On an ADV7535 with 2 lanes the lane test alone removes every mode above 74250 kHz; with 4 lanes it removes above 148500 kHz. If the scenario picks a mode from the connector's list it is already filtered by this check, so a mode taken from that list should pass this driver's `mode_valid`. A mode forced from outside the list (a user-supplied mode blob) goes through the same bridge `mode_valid` during atomic check, as far as the core calls it, which was not read. (inferred)
- The mode list depends on the sink's EDID read through the bridge. If that read fails, the driver offers nothing of its own, so the list is whatever the core produces; the driver gives no guarantee of a fallback mode. A5 on a board whose sink EDID cannot be read could therefore find no second mode. (inferred)
- Re-power of the bridge on a plug event while powered (`adv7511_detect`, `adv7511_hpd_work`) means a modeset that follows a hotplug should see a re-initialised bridge, not stale registers. (inferred)
- Connector naming: the bridge type is `DRM_MODE_CONNECTOR_HDMIA`, so the kernel connector for this bridge is an HDMI-A connector. The name the kernel gives it (`HDMI-A-n`) is built in the DRM core from that type, which was **not** read. That the name seen by the harness was once `HDMIA-1` is therefore a harness spelling matter, consistent with, but not proven by, this source. (inferred)
- Pixel clock on the LTDC side and the DSI host's own limits are not covered here. See the LTDC mode_valid and DSI host notes when they land.

## Not read

- `drivers/gpu/drm/display/drm_bridge_connector.c`: how `.edid_read`, `.mode_valid` and `.detect` are wired to the connector, the connector name, and what happens when the EDID is NULL.
- `drivers/gpu/drm/drm_edid.c` (`drm_edid_read_custom`, `drm_edid_connector_add_modes`, retries and the fallback modes) and the core's `drm_helper_probe_single_connector_modes` (the 640x480 fallback, `mode_valid` calls).
- `drivers/gpu/drm/drm_connector.c` connector name creation.
- The ST 6.6 tree's `adv7511_drv.c`: the driver changed between 6.6 and 6.18 (the bridge-connector `DRM_BRIDGE_OP_EDID` and `hdmi_tmds_char_rate_valid` paths read above), so the ST kernel on the board may have a driver-owned `get_modes` and `mode_valid` with different limits. Not compared.
- The DK device tree: `adi,dsi-lanes`, `adi,disable-timing-generator`, the interrupt line, the I2C address and sink description.
- The DSI host driver (`dw-mipi-dsi-stm`) and its `mode_valid`, the LTDC `mode_valid`, and the pixel clock tree.
- `adv7511_drv.c` outside the ranges cited: probe (`1213-1373` only skimmed), regmap tables, CSC (`adv7511_set_config_csc`), audio, CEC, the infoframe functions (`890-974`) and the register defaults in `adv7511.h`.
- The meaning of DDC status value 2 in `adv7511_get_edid_block` (line 536) and the chip's EDID retry behaviour: datasheet, not source.
