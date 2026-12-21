# ADV7535 bridge (adv7511 driver): modeset, hotplug detect and connector naming, read from one pinned source

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Date of reading: 2026-11-29. **Nothing here is a board measurement and no board was touched.** Every row is tagged **read from source** (stated by the code read) or **inferred** (a conclusion drawn from it). EDID reading and the mode list are left to `docs/stm32mp257-adv7535-edid-source.md` and are not covered here.

## Pinned source

One tree only: ST's public `STMicroelectronics/linux`, branch `v6.6-stm32mp`, commit `548f960c059bc4b9165cb69895fd67551f6061ca` (the branch head per `git ls-remote` on 2026-11-29; the same commit as `docs/stm32mp257-dsi-modeset-source.md`). Fetched with git (`git fetch --depth 1 --filter=blob:none` of that commit from <https://github.com/STMicroelectronics/linux.git>), files read with `git show 548f960c059bc4b9165cb69895fd67551f6061ca:PATH`:

| Short name | Path at `548f960c` | Lines |
| --- | --- | --- |
| `drv:N` | `drivers/gpu/drm/bridge/adv7511/adv7511_drv.c` | 1453 |
| `7533:N` | `drivers/gpu/drm/bridge/adv7511/adv7533.c` | 220 |
| `h:N` | `drivers/gpu/drm/bridge/adv7511/adv7511.h` | 428 |
| `conn:N` | `drivers/gpu/drm/drm_connector.c` (only the name table and `__drm_connector_init`) | |
| `dsi:N` | `drivers/gpu/drm/bridge/synopsys/dw-mipi-dsi.c` (only `dw_mipi_dsi_bridge_attach`) | |

That the board's 6.6.129 kernel was built from this commit is **inferred**, for the reasons given in `docs/stm32mp257-dsi-modeset-source.md` ("Why this tag"). Note that `docs/stm32mp257-adv7535-edid-source.md` read mainline v6.18, not this tree; the 6.6 driver read here differs from it (for example, here the bridge creates its own connector in `adv7511_connector_init`, not through `drm_bridge_connector_init`).

## Bridge registration (read from source)

| # | Fact | Where | Tag |
| --- | --- | --- | --- |
| 1 | `adi,adv7535` selects type `ADV7535`; the type comes from the OF match data. | `drv:1403`, `drv:1225` | read from source |
| 2 | For ADV7533/ADV7535, probe parses `adi,dsi-lanes` (2 to 4, else `-EINVAL`), the DSI host node from OF graph port 0, and `use_timing_gen` = not `adi,disable-timing-generator`. | `7533:197-213`, `drv:1233-1234` | read from source |
| 3 | Probe ends with the chip powered off (`adv7511_power_off`), `powered = false`, `status = disconnected`. | `drv:1221-1222`, `drv:1307` | read from source |
| 4 | Bridge ops are `DRM_BRIDGE_OP_DETECT \| DRM_BRIDGE_OP_EDID`, plus `DRM_BRIDGE_OP_HPD` **only if the I2C client has an IRQ**; `bridge.type = DRM_MODE_CONNECTOR_HDMIA`. | `drv:1319-1324` | read from source |
| 5 | The bridge funcs are the legacy (non-atomic) set: `enable`, `disable`, `mode_set`, `mode_valid`, `mode_fixup`, `attach`, `detect`, `get_edid`, `hpd_notify`. No `pre_enable`/`post_disable`, no atomic hooks. | `drv:983-993` | read from source |
| 6 | The threaded IRQ handler is requested only if `i2c->irq` is set; then the bridge registers a DSI device on the host (`adv7533_attach_dsi`): RGB888, `MIPI_DSI_MODE_VIDEO \| VIDEO_SYNC_PULSE \| NO_EOT_PACKET \| VIDEO_HSE`, lanes from DT. A missing host returns `-EPROBE_DEFER`. | `drv:1330-1345`, `7533:162-195` | read from source |

## Enable, disable and mode_set (read from source)

| # | Fact | Where | Tag |
| --- | --- | --- | --- |
| 7 | `mode_set` (`adv7511_bridge_mode_set` to `adv7511_mode_set`): with `embedded_sync` it writes the sync decoder registers from the adjusted mode; otherwise it works out H/V sync inversion. It writes the low-refresh field (register `0x4a` for non-ADV7511 types) for modes at 24, 25 or 30 Hz or below, writes the sync polarity bits in register `0x17`, copies the adjusted mode to `curr_mode` and stores `f_tmds = mode->clock`. It does not power the chip. | `drv:907-914`, `drv:706-805` | read from source |
| 8 | `mode_fixup` for ADV7533/7535 picks 4 DSI lanes if `mode->clock > 80000` (kHz), else 3; if that differs from the current count it detaches and re-attaches the DSI device with the new count, and fails the fixup if the re-attach fails. | `drv:928-938`, `7533:123-146` | read from source |
| 9 | Because of row 8, a 1080p mode (148.5 MHz) runs on 4 lanes and a mode at 80 MHz or below on 3, whatever `adi,dsi-lanes` says; a mode change across 80 MHz renegotiates the lane count with the DSI host during the atomic check. | `7533:130-143` | inferred |
| 10 | `enable` = `adv7511_power_on`: clear `POWER_DOWN`; if there is an IRQ, enable the `EDID_READY` and `HPD` interrupts and `DDC_ERROR`; for ADV7535 set `POWER2_HPD_OVERRIDE` (other types: HPD source "none", the comment says to ignore HPD pulses for a few seconds after enabling); `regcache_sync` (registers are lost on power-down or HPD low); then for 7533/7535 `adv7533_dsi_power_on`; `powered = true`. | `drv:893-898`, `drv:328-379` | read from source |
| 11 | `adv7533_dsi_power_on`: if the timing generator is used, program it from `curr_mode` (pixel-clock divider by lane count, H/V totals, sync widths and porches in the CEC register map); write the lane count; reset (or disable) the internal timing generator; write `0x03 = 0x89` ("enable hdmi"), `0x55 = 0` (test mode off), and the fixed CEC-map patch. | `7533:66-93`, `7533:27-64` | read from source |
| 12 | `disable` = `adv7511_power_off`: for ADV7535 clear `HPD_OVERRIDE`; set `POWER_DOWN`; mask `DDC_ERROR`; `regcache_mark_dirty`; then `adv7533_dsi_power_off` (`0x03 = 0x0b`, timing generator off); `powered = false`. | `drv:900-905`, `drv:381-403`, `7533:95-101` | read from source |
| 13 | Order on the chain: `mode_set` must run before `enable`, since row 11 programs the timing generator from `curr_mode`, which only row 7 fills. That the DRM bridge core calls `mode_set` before `enable` (and how this interleaves with the DSI host's `atomic_pre_enable`/`atomic_enable`, `docs/stm32mp257-dsi-modeset-source.md` rows 22 to 25) is DRM core behaviour, not read here. | `7533:30`, `drv:797` | inferred |
| 14 | A mode change is therefore a full power-down and power-up of the ADV7535 with a register-cache resync, if the core runs `disable`/`enable` for it; the driver has no in-place mode switch. Consistent with the A5 modeset PASS in `docs/stm32mp257-board-scenarios-2026-11-28-trace.md`; the trace does not show the bridge cycling. | `drv:893-905` | inferred |
| 15 | `mode_valid` for ADV7535 (the 6.6 tree): `MODE_CLOCK_HIGH` above 148500 kHz, or if `clock * bpp` exceeds 891000 times the DT lane count. Mode-list consequences are left to the EDID note. | `drv:916-926`, `7533:103-121` | read from source |

## Hotplug detect and connector status (read from source)

| # | Fact | Where | Tag |
| --- | --- | --- | --- |
| 16 | Connector status comes from the HPD bit (bit 6) of the status register: set means `connected`, clear (or a failed I2C read) means `disconnected`. Both the detect path and the HPD work read it the same way. | `drv:653-668`, `drv:434-440`, `h:155` | read from source |
| 17 | Detect (`adv7511_detect`, used by both the connector's `.detect` and the bridge's `.detect`): also reads and clears a pending HPD interrupt bit; if connected, an HPD interrupt was pending and the chip is powered, it marks the cache dirty and runs `adv7511_power_on` again (the chip resets itself on unplug), and re-reads the modes when called with a connector; otherwise it re-arms HPD sensing (ADV7535: `HPD_OVERRIDE` set). Stores the result in `adv7511->status`. | `drv:653-695`, `drv:409-425` | read from source |
| 18 | **With an IRQ:** the handler clears both interrupt registers and, if the HPD bit was set and the bridge has an encoder, schedules `hpd_work`. The work reads status, re-powers a powered chip on a disconnected-to-connected transition, and if the status changed either sends `drm_kms_helper_hotplug_event` (when the driver's own connector exists) or `drm_bridge_hpd_notify` (when it does not). | `drv:500-507`, `drv:467-498`, `drv:427-465` | read from source |
| 19 | **Polling or interrupt, per connector:** the driver's own connector gets `polled = DRM_CONNECTOR_POLL_HPD` when the I2C client has an IRQ, else `POLL_CONNECT \| POLL_DISCONNECT`, which leaves it to the DRM poll helper to call `.detect` periodically. That the poll helper does so (and at what period) is DRM core behaviour, not read here. | `drv:864-868` | read from source (flag); inferred (poll behaviour) |
| 20 | `attach` also enables the HPD interrupt if there is an IRQ. `hpd_notify` only invalidates the CEC physical address on disconnect. | `drv:952-954`, `drv:974-981` | read from source |
| 21 | Whether the DK's device tree gives the ADV7535 node an `interrupts` property (so which of rows 18 and 19 applies on the board) was **not read**. The node is `adi,adv7535` at `hdmi@3d`, `okay`, per `docs/platform-capabilities.md` (STM32MP257 section). | | inferred |
| 22 | ADV7535 specific: HPD needs `POWER2_HPD_OVERRIDE` set while powered (comment at `drv:355`); it is cleared on power-off. While the bridge is powered off, sensing is re-armed only by detect (row 17). Whether the status register's HPD bit stays valid while the chip is in power-down (so whether a disabled output still reports hotplug) is not settled by the code. | `drv:355-360`, `drv:384-386`, `drv:683-686` | read from source (code); inferred (behaviour while off) |

## Connector type and KMS name (read from source)

| # | Fact | Where | Tag |
| --- | --- | --- | --- |
| 23 | The LTDC attaches its first bridge with flags 0 (`docs/stm32mp257-ltdc-output-format-source.md`, "Encoder and bridge attach"). The DSI host's `attach` sets the encoder type to `DRM_MODE_ENCODER_DSI` and attaches the next bridge (the ADV7535) with the **same** flags. | `dsi:1059-1070` | read from source |
| 24 | With no `DRM_BRIDGE_ATTACH_NO_CONNECTOR` flag, `adv7511_bridge_attach` calls `adv7511_connector_init`, which makes the connector with `drm_connector_init(..., DRM_MODE_CONNECTOR_HDMIA)`. With the flag, a bridge-connector helper would use `bridge.type`, also `DRM_MODE_CONNECTOR_HDMIA` (row 4). Either way the type is HDMI-A. | `drv:940-950`, `drv:854-882`, `drv:1324` | read from source (driver); inferred (helper path, not read) |
| 25 | Row 23 and 24 together: on this chain the ADV7535 driver creates the connector itself, through `adv7511_connector_init`. | `dsi:1068`, `drv:946-947` | inferred |
| 26 | The KMS name is made by the DRM core: `connector->name = "%s-%d"` of the type's entry in `drm_connector_enum_list` and a per-type id allocated from 1. The entry for `DRM_MODE_CONNECTOR_HDMIA` is the string `"HDMI-A"`. So the first HDMI-A connector is named `HDMI-A-1`, which matches the observed `card0-HDMI-A-1` sysfs entry. | `conn:91-103`, `conn:256-267` | read from source (name rule); the sysfs name is observed 2026-11-28 in `docs/stm32mp257-board-scenarios.md` |
| 27 | The kernel never produces the string `HDMIA-1`: neither this driver nor the name table spells the type without the hyphen. The `HDMIA-1` in the A5 BLOCKED row comes from the harness formatting the Rust `Debug` name of the interface, as `docs/stm32mp257-board-scenarios.md` (bug 1) already says. Nothing in the bridge driver needs a change for that bug. | `conn:103`, `drv:872` | inferred |

## Not read

- `drm_bridge.c`: the call order of `mode_set`, `enable` and `disable` across the DSI host and the ADV7535 (rows 13 and 14 stay inferred).
- `drm_probe_helper.c`: the poll helper's period and how `POLL_HPD` and `POLL_CONNECT | POLL_DISCONNECT` are handled (row 19).
- `drm_bridge_connector.c` (only relevant with `DRM_BRIDGE_ATTACH_NO_CONNECTOR`, which this chain does not pass).
- The STM32MP257F-DK device tree: whether the ADV7535 has an IRQ line (row 21).
- `adv7511_get_edid`, `adv7511_get_modes` and the CEC and audio files: EDID and modes belong to `docs/stm32mp257-adv7535-edid-source.md`.
