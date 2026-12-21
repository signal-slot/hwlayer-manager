# RK3588 HDMI-TX connected detection and the display session's evidence: source reading

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Plan #460, item `hdmi-sink-source`, 2026-12-15. This is a source-reading note for the second
NanoPC-T6-2 session (the one that cables a NanoKVM, an HDMI capture device acting as sink, to the
board). The first session
([`panthor-producer-run-nanopc-t6-2-2026-12-15.md`](panthor-producer-run-nanopc-t6-2-2026-12-15.md))
found both HDMI connectors `disconnected`, so every display scenario was BLOCKED
`no connected output`. This note says how the kernel decides `connected`, what that implies for a
NanoKVM, and what to record. It was written on the host from source. No board or other device was
used, and nothing was measured. It is portability evidence only and makes no M1, M2 or M3 claim.

Every claim is tagged `read from source (file: function)` or `inferred`. `inferred` means the
source read does not show it directly (generic DRM behaviour in files not opened, userspace
tool behaviour, the physical board, the sink's behaviour). Nothing here is `observed`.

## 1. Scope and what was not read

| Item | Value | Tag |
|---|---|---|
| Kernel source | Upstream stable `v6.18.65`, shallow fetch of the tag from the kernel.org stable tree on 2026-12-15. The second board reports `6.18.65-current-rockchip64` (its `environment.txt`), so the version matches the mainline base | read from source (`environment.txt`; tag fetched) |
| Files read | `drivers/gpu/drm/rockchip/dw_hdmi_qp-rockchip.c`, `rockchip_drm_vop2.c`, `rockchip_drm_drv.c`; `drivers/gpu/drm/bridge/synopsys/dw-hdmi-qp.c`; `drivers/gpu/drm/display/drm_bridge_connector.c`, `drm_hdmi_state_helper.c`; `drivers/gpu/drm/bridge/display-connector.c`; `drivers/gpu/drm/drm_probe_helper.c`, `drm_sysfs.c`, `drm_debugfs.c`, `drm_connector.c` (parts); `arch/arm64/boot/dts/rockchip/rk3588-nanopc-t6.dtsi`, `rk3588-nanopc-t6.dts`, `rk3588-nanopc-t6-lts.dts`, `rk3588-base.dtsi`, `rk3588-extra.dtsi` | read from source |
| Distribution patches | The board runs an Armbian `current-rockchip64` kernel. Armbian's patch set and its own device tree for this board were **not read**. Everything below holds for the board only as far as its HDMI, VOP2 and DT files match upstream | inferred |
| PHY | `drivers/phy/rockchip/phy-rockchip-samsung-hdptx.c` was not read. Nothing here depends on it for `connected` (section 3), but it matters for whether a mode can be lit once connected | not read |
| Measured | Nothing. No HPD level, no EDID, no cable, no KVM behaviour was observed | not measured <!-- claims-ok --> |
| NanoKVM | Its firmware, whether it drives HPD when powered, and its EDID behaviour are not in any kernel source and were not looked up | not measured |

## 2. Question 1: which HDMI-TX ports the DT enables and how they map to connectors

| Question | Answer | Where | Tag |
|---|---|---|---|
| Which HDMI-TX controllers are enabled? | Both. `&hdmi0` and `&hdmi1` are set `status = "okay"`, with their `hdptxphy0` and `hdptxphy1` PHYs, VOP `&vop` and its MMU. The LTS variant and the plain `.dts` include the same `.dtsi` and add no HDMI override | `rk3588-nanopc-t6.dtsi` (`&hdmi0`, `&hdmi1`, `&hdptxphy0`, `&hdptxphy1`, `&vop`, `&vop_mmu`); `rk3588-nanopc-t6.dts`, `rk3588-nanopc-t6-lts.dts` (no hdmi/vop lines) | read from source |
| What does each TX drive, and from which video port? | `hdmi0` takes `vp0` (endpoint `ROCKCHIP_VOP2_EP_HDMI0`) and `hdmi1` takes `vp1` (`ROCKCHIP_VOP2_EP_HDMI1`). Each output port connects to a plain `hdmi-connector` node of type `a`: `hdmi0-con` and `hdmi1-con` | `rk3588-nanopc-t6.dtsi` (`&vp0`, `&vp1`, `hdmi0-con`, `hdmi1-con`, `&hdmi0_out`, `&hdmi1_out`) | read from source |
| Does the DT name the physical receptacles? | No. The two `hdmi-connector` nodes carry no label, no `label` property and no comment saying which receptacle on the board each is. So "hdmi0 is the receptacle nearest X" cannot be derived from source | `rk3588-nanopc-t6.dtsi` (`hdmi0-con`, `hdmi1-con` nodes) | read from source |
| Which receptacle is which, then? | Unknown from source. The session must establish it by cabling one receptacle and seeing which connector changes (section 5), not assume it | n/a | inferred |
| How are the TX controllers told apart in the driver? | By the memory-resource base of the platform device, matched in `rk3588_hdmi_cfg.port_ids`; index 0 is `hdmi0` (HDMI0 register bits), index 1 is `hdmi1` (HDMI1 bits) | `dw_hdmi_qp-rockchip.c`: `dw_hdmi_qp_rockchip_bind` (port id match), `rk3588_hdmi_cfg` | read from source |
| Where do the DDC and HPD pins come from? | From each TX node's own pinctrl: `hdmim0_tx0_cec`, `hdmim0_tx0_hpd`, `hdmim0_tx0_scl`, `hdmim0_tx0_sda` for `hdmi0`; `hdmim2_tx1_cec`, `hdmim0_tx1_hpd`, `hdmim1_tx1_scl`, `hdmim1_tx1_sda` for `hdmi1`. The board DT overrides none of them | `rk3588-base.dtsi` (`hdmi0`), `rk3588-extra.dtsi` (`hdmi1`); no override in the NanoPC-T6 files | read from source |
| How do the controllers become DRM connector names? | Each TX bind calls `drm_bridge_connector_init()`, which creates an HDMI-A connector. The name is `HDMI-A-<n>` where `n` comes from a per-type counter starting at 1, so `n` follows the order in which the two components bind. The component match list is built from the VOP's `ports` | `drm_bridge_connector.c` (`drmm_connector_hdmi_init`); `drm_connector.c` (`ida_alloc_min(...,1,...)` and `kasprintf "%s-%d"`); `rockchip_drm_drv.c` (`component_match_add` loop over `ports`); `dw_hdmi_qp-rockchip.c`: `dw_hdmi_qp_rockchip_bind` | read from source (the counter and the name format); the order is inferred |
| So is `HDMI-A-1` the `hdmi0` TX? | Probably, since `hdmi0` is the first VOP port target and registers first, but the bind order was not traced to the end and a deferred probe can swap them | n/a | inferred |
| Does an HDMI-RX port show up as a DRM connector? | No. The board's `hdmi_receiver` node (HDMI input, with its own `hpd-gpios` and `hdmirx` pinctrl) belongs to the media driver `drivers/media/platform/synopsys/hdmirx/`, not to DRM. It never appears in `/sys/class/drm` or in `modetest -c`. The `hpd-gpios` there is the RX side's HPD output towards a source, not a TX detect input | `rk3588-nanopc-t6.dtsi` (`&hdmi_receiver`); directory listing of `drivers/media/platform/synopsys/hdmirx` | read from source (node and driver location); that the DRM list never shows it is inferred |
| Which connector names did the first board see? | `card0-HDMI-A-1` and `card0-HDMI-A-2`, both `disconnected`, before and after the session | `panthor-producer-run-nanopc-t6-2-2026-12-15/environment.txt` | read from the first board page's raw data |

## 3. Question 2: how `detect()` decides connected

The chain on this board is: `dw-hdmi-qp` bridge, then the DT `hdmi-connector` (display-connector)
bridge, then the bridge connector the DRM core sees.

| Question | Answer | Where | Tag |
|---|---|---|---|
| Which bridge supplies `detect`? | The Synopsys QP bridge: it advertises `DRM_BRIDGE_OP_DETECT`, `OP_EDID`, `OP_HDMI`, `OP_HDMI_AUDIO` and `OP_HPD`. `drm_bridge_connector_init()` takes the last bridge in the chain with each op, so a later bridge would override | `dw-hdmi-qp.c`: `dw_hdmi_qp_bind` (`bridge.ops = ...`); `drm_bridge_connector.c`: `drm_bridge_connector_init` (the `drm_for_each_bridge_in_chain` loop) | read from source |
| Does the DT `hdmi-connector` bridge take over detect or EDID? | No. `display-connector` only adds `OP_DETECT` / `OP_EDID` when it has a DDC adapter (`ddc-i2c-bus`) or an `hpd-gpios` line. The NanoPC-T6 `hdmi0-con` and `hdmi1-con` nodes have neither, so the QP bridge stays the one that detects and reads EDID | `display-connector.c`: `display_connector_probe` (the `bridge.ddc` and `hpd_gpio` ops lines); `rk3588-nanopc-t6.dtsi` (`hdmi0-con`, `hdmi1-con`) | read from source |
| What does `detect()` read? | One hardware bit: `dw_hdmi_qp_bridge_detect()` calls `phy.ops->read_hpd`, which for RK3588 reads the GRF register `SOC_STATUS1` and tests the HDMI0 or HDMI1 level bit (bit 16 for port 0, bit 24 for port 1). Set means `connected`, clear means `disconnected`. It does not read EDID, it does not probe DDC, and it uses no GPIO line | `dw-hdmi-qp.c`: `dw_hdmi_qp_bridge_detect`; `dw_hdmi_qp-rockchip.c`: `dw_hdmi_qp_rk3588_read_hpd`, `RK3588_GRF_SOC_STATUS1`, `RK3588_HDMI0_LEVEL_INT`, `RK3588_HDMI1_LEVEL_INT` | read from source |
| Is that bit the raw HPD pin level? | The register and bit names say "level" of the HPD input of that port, with the HPD IO path enabled in `io_init` (`RK3588_GRF_SOC_CON7`). The source does not say whether the level is filtered or inverted, or what voltage threshold the pad uses | `dw_hdmi_qp-rockchip.c`: `dw_hdmi_qp_rk3588_io_init` | read from source (register and bit names); the pad behaviour is inferred |
| How does a hotplug get noticed? | Interrupt, not polling. The TX has a shared `hpd` interrupt: the hard IRQ masks the HPD interrupt and wakes the thread, the thread clears it and schedules `hpd_work` after a 150 ms debounce, the work calls `drm_helper_hpd_irq_event()`, which re-runs detect on every connector that has `POLL_HPD`. The bridge connector sets `polled = DRM_CONNECTOR_POLL_HPD` because the QP bridge has `OP_HPD`, so there is no periodic poll | `dw_hdmi_qp-rockchip.c`: `dw_hdmi_qp_rk3588_hardirq`, `dw_hdmi_qp_rk3588_irq`, `dw_hdmi_qp_rk3588_hpd_work`, `HOTPLUG_DEBOUNCE_MS`; `drm_probe_helper.c`: `drm_helper_hpd_irq_event`; `drm_bridge_connector.c`: end of `drm_bridge_connector_init` (`polled`) | read from source |
| Is `connector->status` ever refreshed without an event? | Yes: a DRM master calling `GETCONNECTOR` with no mode buffer (what `modetest -c` and most clients do first) triggers a forced re-probe, which runs `detect()` again. A caller that is not the DRM master gets only the cached status. Reading the sysfs `status` file never probes | `drm_connector.c`: `drm_mode_getconnector` (`fill_modes` only if `drm_is_current_master`); `drm_sysfs.c`: `status_show` (returns `connector->status`) | read from source |
| Does a sink that asserts HPD but whose EDID read fails still show as `connected`? | Yes. Status is decided from the HPD level alone (above). The EDID is read afterwards, inside `drm_atomic_helper_connector_hdmi_update()` (called from `detect` because the bridge has `OP_HDMI`): a failed read gives a NULL EDID and `drm_edid_connector_update(connector, NULL)`, but `status` has already been returned as `connected` | `drm_bridge_connector.c`: `drm_bridge_connector_detect` (calls the hdmi hotplug helper, returns the bridge's status unchanged); `drm_hdmi_state_helper.c`: `drm_atomic_helper_connector_hdmi_update`; `dw-hdmi-qp.c`: `dw_hdmi_qp_bridge_edid_read` (`failed to get edid` is only a `dev_dbg`) | read from source |
| What does userspace see in that case? | `status` = `connected`, the sysfs `edid` file is empty, and the mode list is the DRM core's no-EDID fallback (`drm_add_modes_noedid(1024, 768)`, i.e. standard modes up to 1024x768) | `drm_probe_helper.c`: `drm_helper_probe_single_connector_modes` (`count == 0 && status == connected` case); `drm_bridge_connector.c`: `drm_bridge_connector_get_modes` (HDMI bridge: only adds modes from the EDID already stored) | read from source (code path); that the sysfs `edid` file is empty is inferred from `drm_edid_connector_property_show` not being read |
| Can a sink with a valid EDID but no HPD show as connected? | No. With HPD low, `detect()` says `disconnected` and `drm_atomic_helper_connector_hdmi_update()` clears the EDID. No other path (DDC probe, GPIO) can turn it to `connected` on this board's DT | `dw_hdmi_qp-rockchip.c`: `dw_hdmi_qp_rk3588_read_hpd`; `drm_hdmi_state_helper.c`: `drm_atomic_helper_connector_hdmi_update` (the `disconnected` branch) | read from source |
| Is the EDID read itself able to fail while HPD is up? | Yes, in two ways in the driver: the I2C master NACK path returns `-EIO`, and `DDC/CI` address `0x37` is refused on purpose; the segment-pointer address is remapped. A sink that holds HPD high before its DDC is ready would therefore read as connected with no EDID until the next hotplug | `dw-hdmi-qp.c`: the I2C transfer functions (`I2CM_NACK_RCVD_IRQ` handling, the `DDC_CI_ADDR` and `DDC_SEGMENT_ADDR` lines) | read from source (the failure paths); the sink-side timing is inferred |
| What if HPD was already high at boot, before any event? | The status is set by a detect at DRM setup or at the first forced probe, from the same level bit, so no edge is needed. The IRQ unmask in `setup_hpd` only matters for later changes | `dw_hdmi_qp-rockchip.c`: `dw_hdmi_qp_rk3588_setup_hpd`; `drm_probe_helper.c`: `drm_helper_probe_single_connector_modes` | read from source (setup); the exact boot-time detect call is inferred |

## 4. What `enabled` and `edid` in sysfs mean

| File | What it reports | Where | Tag |
|---|---|---|---|
| `status` | The cached `connector->status` as `connected`, `disconnected` or `unknown`. It is not a live read | `drm_sysfs.c`: `status_show` | read from source |
| `enabled` | `enabled` if the connector currently has an encoder attached (it is part of an active pipe), else `disabled`. It says nothing about the sink. A connected but unused output reads `disabled` | `drm_sysfs.c`: `enabled_show` (`connector->encoder`) | read from source |
| `edid` | The raw EDID bytes the core stored from the last update, empty when none | `drm_sysfs.c`: `edid_show` -> `drm_edid_connector_property_show` | read from source (entry point); the empty case is inferred |
| `modes` | The names of the connector's current mode list | `drm_sysfs.c`: `modes_show` | read from source |
| `status` write | Writing `on`, `on-digital`, `off` sets a **forced** state; `detect` clears it. The session must never write it (non-goal: no forcing) | `drm_sysfs.c`: `status_store` | read from source |

## 5. Question 3: what the display session should record

All items below are read-only. None of them changes a connector, a mode or a boot setting. The
session must not write any `status`, `force`, `edid_override`, `video=` or overlay setting.

Evidence checklist, in the order to take it:

1. **Before the KVM is cabled.** `uname -r`; the DRM nodes and their drivers; for each
   `/sys/class/drm/card*-HDMI-A-*`: `status`, `enabled`, `dpms`, `modes`, and the byte size of
   `edid` (a size of 0 means no EDID was stored). Tag: the files are `read from source`
   (section 4); that `dpms` and `modes` exist alongside them is `read from source`
   (`drm_sysfs.c`).
2. **The connector list as the kernel exposes it.** `modetest -c` (or `drm_info`) on the
   Rockchip display node, not the panthor node. Record connector id, name, `connected` or
   `disconnected`, encoder id, mode count and the `EDID` blob line. The list is a forced re-probe
   only when run as DRM master (section 3), so note whether a display server or other master was
   running, and take the sysfs `status` as well, which is the cached copy. Tag: probe behaviour is
   `read from source` (`drm_mode_getconnector`); the tool's output format is `inferred`.
3. **Which interrupt belongs to which TX.** `/proc/interrupts` lines for the HDMI QP `hpd`
   interrupt (the request name is `dw-hdmi-qp-hpd`, shared IRQ, so two lines with that name exist
   once both TXs probe) before and after plugging, noting which counter moved. The `hpd` hardware
   interrupts are numbered 360 (`hdmi0`) and 361 (`hdmi1`) in the SoC DT, so
   `/sys/kernel/irq/*/hwirq` can tie a counter to a TX if the offset of the SPI base (32 on the
   GIC) is applied. Tag: the request name and interrupt numbers are `read from source`
   (`dw_hdmi_qp-rockchip.c`: `dw_hdmi_qp_rockchip_bind`; `rk3588-base.dtsi`, `rk3588-extra.dtsi`);
   the `/proc/interrupts` layout and the offset are `inferred`.
4. **Which platform devices bound.** The bound-device list of the platform driver named
   `dwhdmiqp-rockchip` under the driver's sysfs directory (two entries expected); the `hdptx` PHY
   devices likewise. Tag: the driver name is `read from source`
   (`dw_hdmi_qp_rockchip_pltfm_driver`); the sysfs layout is `inferred`.
5. **Debugfs state readable without changing anything** (debugfs mounted, root). Reading is safe;
   do not write the `force` or `edid_override` files:
   - the per-connector directory (named after the connector): `force` (read it, expect it to show
     that nothing is forced), `output_bpc`, and `infoframes/` for HDMI connectors;
   - `vop2/summary` under the DRM debugfs root: dumps every CRTC's state (which ports are active
     and on which output). Skip `vop2/regs` and `active_regs`, which read VOP registers directly.
   Tag: the files and their modes (`force` and `edid_override` writable, the rest read-only) are
   `read from source` (`drm_debugfs.c`: `drm_debugfs_connector_add`; `rockchip_drm_vop2.c`:
   `vop2_debugfs_list`, `vop2_summary_show`); the wording of their content is `inferred`.
   There is no debugfs file for the HPD level itself: `dw-hdmi-qp.c` and `dw_hdmi_qp-rockchip.c`
   contain no debugfs code (`grep debugfs` is empty), so the HPD bit can only be inferred from
   `status`.
6. **After cabling** (and after the KVM is powered and has had time to settle): repeat 1 to 3,
   then record which connector changed. This also settles the receptacle question of section 2.
   Move the cable to the other receptacle if the first shows no change and record both results.
7. **dmesg**, full text from boot plus a timestamped capture around the plug action.
   - By default the kernel prints **no** line for a hotplug: the status change line is
     `drm_dbg_kms` (`[CONNECTOR:..:HDMI-A-n] status updated from X to Y`, in `check_connector_changed`)
     and the TX's own `connector status changed` is `dev_dbg`. Both are off unless DRM debug or
     dynamic debug is turned on, and turning them on is a runtime setting the session should
     not rely on. So an empty `dmesg` after a plug is not evidence of anything. Tag: `read from
     source` (`drm_probe_helper.c`: `check_connector_changed`; `dw_hdmi_qp-rockchip.c`:
     `dw_hdmi_qp_rk3588_hpd_work`).
   - Lines that are printed unconditionally and worth grepping: `failed to get phy` /
     `Failed to match HDMI port ID` / `Unable to get rockchip,grf` / `Failed to get clocks` /
     `Failed to request enable GPIO` (TX probe failures), `failed to init bridge connector`, and
     `i2c read error` / `i2c write nack!` (a DDC transfer error, that is an EDID read failure). Tag: `read from source`
     (`dw_hdmi_qp-rockchip.c`: `dw_hdmi_qp_rockchip_bind`; `dw-hdmi-qp.c`: I2C read and write paths).
   - The kernel's uevent: a hotplug sends `HOTPLUG=1` for the card (or a connector-specific
     hotplug) through `drm_kms_helper_hotplug_event` and `drm_kms_helper_connector_hotplug_event`.
     If `udevadm monitor` (or a uevent listener) is running while plugging, it is the one
     sanctioned runtime proof of an edge. Tag: the call sites are `read from source`
     (`drm_helper_hpd_irq_event`); the tool use is `inferred`.
8. **The probe line of the TX itself** is not printed on success, so absence of an error is the
   only signal. The panthor lines are not relevant to this question. Tag: `read from source`
   (`dw_hdmi_qp_rockchip_bind` has no success message).

What to write into the board page: every value above, with the time each was taken relative to the
cabling and the KVM's power state, and an explicit "not captured" for anything skipped.

## 6. Question 4: what could still keep a NanoKVM-attached port disconnected

The kernel's decision needs exactly one thing: the HPD level for that port high at the TX pad
(section 3). So every cause below is a reason the level is low or the session reads the wrong
connector. Source tells us the decision rule, not why a given sink does or does not drive HPD.

| Cause | Why it gives `disconnected` | Check | Tag |
|---|---|---|---|
| The KVM is on the wrong receptacle: the board's HDMI **input** instead of an output | The HDMI-RX is not a DRM connector (section 2); a sink cabled to it can never turn a DRM connector `connected` | Both outputs must be cabled to the board's HDMI output receptacles. Confirm with section 5 step 6: no DRM connector changes when cabled to the RX side | read from source (RX is a media driver); the physical labelling is inferred |
| The KVM is on an output receptacle, but the session looks at the other connector | Connector names do not tell which receptacle is which (section 2) | Record both connectors before and after, and test both receptacles | read from source (no labels in the DT) |
| The KVM's HDMI side is not powered or not booted | A sink that does not drive its HPD line low-to-high leaves the level low; whether a KVM powers HPD from the cable's 5 V or from its own supply is not in source | Record KVM power and boot state; repeat after it is fully up | inferred (sink behaviour); 5 V and HPD wiring not read |
| A cable, adapter or the KVM's connector does not carry HPD (some HDMI to capture adapters, or cheap cables, do not) | Same: the level stays low even with a powered sink | Another cable or direct sink as control; record which | inferred |
| HPD comes up late, after the plug event was already handled | The edge is detected by interrupt and debounced 150 ms, then a detect reads the current level, so a later rise is also caught, but only if the interrupt fires; a missed edge leaves the cached status stale until the next probe | After the KVM is up, run `modetest -c` as master or wait for a client's probe, then recheck `status`. Note whether `status` and the interrupt counter agree | read from source (the IRQ and debounce path); the stale-status case is inferred |
| HPD up but the EDID read fails | Still `connected` (section 3), with no EDID and fallback modes; this is not a reason for `disconnected`. It does matter for what the session can light: modes would then not be the KVM's real ones | Record `edid` size 0 together with `status=connected` | read from source |
| The TX or the PHY did not probe | If `dwhdmiqp-rockchip` did not bind, the connector would usually not exist at all; the first board shows both connectors exist | Section 5 item 4 | inferred |
| A DRM client or `modetest` that is not master reads a cached status | The status can be older than the cable state | Take the sysfs status, which is the cache, and a master probe, and write both down | read from source |
| The session writes `status` or sets `force` by mistake | It would show `connected` on a sink that is not there, a false positive | Do not | read from source (`status_store`, `drm_helper_probe_single_connector_modes` force branch) |

### The honest fallback

If after the checklist no connector reads `connected`, the session records the evidence from
section 5 (sysfs status, `enabled`, `edid` size, `modetest -c`, the interrupt counters before and
after, the dmesg capture with its limits, what was cabled where, the KVM's power state) and reports
`PANTHOR_RUN_VERDICT BLOCKED no connected output`, as the first session did. It does **not** force a
connector (`status` write, `video=...e`, debugfs `force`, `edid_override`), and does not change the
kernel command line, a device-tree overlay or any boot setting to make an output appear. A forced
connector would show a frame to nobody, and an F1 to F4 or implicit-sync result on it would be
exactly the false pass the harness avoids.

## 7. Summary of what is known and what is not

- Read from source: both TX controllers are enabled; `connected` is the HPD level bit of that TX
  in a GRF status register and nothing else; EDID is read afterwards and its failure does not turn
  `connected` into `disconnected`; hotplug is by interrupt with a 150 ms debounce; the HDMI-RX is
  not a DRM connector; no hotplug line is printed by default; `status` is a cache.
- Inferred: which receptacle is `HDMI-A-1`; how the NanoKVM drives HPD; pad behaviour of the level
  bit; the exact sysfs layout of platform devices and interrupts; tool output formats.
- Not measured: everything about the real board and the NanoKVM.
- Not read: Armbian's kernel patches and device tree; the HDMI PHY driver; the NanoKVM.
