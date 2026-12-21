# i.MX8M Plus HDMI TX: how "connected" and the EDID are decided (vendor 6.12), read from source

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Date: 2026-12-13. **Host only. No board was touched and nothing here was
measured.** Every claim is tagged `read from source` (file, function and line
at a pinned commit) or `inferred`. The only `observed` lines quote earlier
pages of this repository and carry their own dates. **This page makes no M1,
M2 or M3 claim.**

Why it exists: on the Armadillo X2 `HDMI-A-1` was `connected` at
1920x1080@60 on 2026-11-28 ([`imx8mp-x2-board.md`](imx8mp-x2-board.md)), and
has read `disconnected` with a 0-byte EDID since 2026-12-08 (observed
2026-12-11, `board-regression-armadillo-x2-2026-12-11.md`;
observed 2026-12-13, [`fences/release-producer-armadillo-x2-2026-12-13.md`](fences/release-producer-armadillo-x2-2026-12-13.md)).
This page says what the kernel code does between the HDMI pad and sysfs, so
that the on-board checks at the end can tell the causes apart.

## Source pin

| Item | Value | Tag |
|---|---|---|
| Repository | `https://github.com/atmark-techno/linux-6.12-at` (Atmark's public vendor kernel, the one `imx8mp-lcdif-source.md` already uses) | read from source |
| Tag and commit | tag `6.12.105-r0`, commit `c81457c34d65b452e985ff129784ba7b6ccc7d66` (`git rev-parse HEAD` after checkout, `git describe --exact-match` printed `6.12.105-r0`; commit date 2026-08-24, subject "arm64: dts: armadillo-900: remove PTC5 (SYS LED) pinmux setting") | read from source |
| Match to the board | the board reports `6.12.105-0-at` (observed 2026-11-28, `imx8mp-x2-board.md`). Same sublevel; that the running build is exactly commit `c81457c3` is **inferred**. Atmark's repository has newer tags (`6.12.119-r0` is the newest listed by `git ls-remote` on 2026-12-13), so an exact revision match could not be proven | inferred |
| Not found | the X2's own board `.dts` (compatible `atmark,yakushima-es1`, observed 2026-11-28). It is not in this tree: `git grep yakushima` finds only `armadillo_iotg_g4.dts`, and the only X2 file is `arch/arm64/boot/dts/freescale/armadillo_x2-default-console.dtsi`, which has no HDMI node. So the board-level HDMI wiring (`status = "okay"` for `hdmi`, `hdmiphy`, `hdmi_pavi`, `lcdif3`, any `ddc-i2c-bus`, pinctrl, any 5 V switch) was **not read**. Likewise the shipped kernel `.config` is not in the tree; the closest file is `arch/arm64/configs/x2_defconfig` | read from source (absence); everything about the board's real DT is open |
| NXP fallback | not needed. `lf-6.12.y` of `https://github.com/nxp-imx/linux-imx` is at `df24f9428e38740256a410b983003a478e72a7c0` (`git ls-remote` 2026-12-13); it was not read | read from source |

The checkout was a blobless clone in the dependency cache outside the
repository; nothing is copied here. Paths below are relative to the kernel
root. A line reference `file:N` means
`https://github.com/atmark-techno/linux-6.12-at/blob/c81457c34d65b452e985ff129784ba7b6ccc7d66/<file>#L<N>`.
Files read:

- `https://github.com/atmark-techno/linux-6.12-at/blob/c81457c34d65b452e985ff129784ba7b6ccc7d66/drivers/gpu/drm/imx/dw_hdmi-imx.c`
- `https://github.com/atmark-techno/linux-6.12-at/blob/c81457c34d65b452e985ff129784ba7b6ccc7d66/drivers/gpu/drm/bridge/synopsys/dw-hdmi.c`
- `https://github.com/atmark-techno/linux-6.12-at/blob/c81457c34d65b452e985ff129784ba7b6ccc7d66/drivers/gpu/drm/bridge/imx/imx8mp-hdmi-tx.c`
- `https://github.com/atmark-techno/linux-6.12-at/blob/c81457c34d65b452e985ff129784ba7b6ccc7d66/drivers/phy/freescale/phy-fsl-samsung-hdmi.c`
- `https://github.com/atmark-techno/linux-6.12-at/blob/c81457c34d65b452e985ff129784ba7b6ccc7d66/drivers/pmdomain/imx/imx8mp-blk-ctrl.c`
- `https://github.com/atmark-techno/linux-6.12-at/blob/c81457c34d65b452e985ff129784ba7b6ccc7d66/drivers/gpu/drm/drm_probe_helper.c`
- `https://github.com/atmark-techno/linux-6.12-at/blob/c81457c34d65b452e985ff129784ba7b6ccc7d66/drivers/gpu/drm/drm_sysfs.c`
- `https://github.com/atmark-techno/linux-6.12-at/blob/c81457c34d65b452e985ff129784ba7b6ccc7d66/drivers/gpu/drm/drm_edid.c`
- `https://github.com/atmark-techno/linux-6.12-at/blob/c81457c34d65b452e985ff129784ba7b6ccc7d66/drivers/gpu/drm/drm_modes.c` and `drm_connector.c`
- `https://github.com/atmark-techno/linux-6.12-at/blob/c81457c34d65b452e985ff129784ba7b6ccc7d66/arch/arm64/boot/dts/freescale/imx8mp.dtsi`

## 1. Which driver stack is in use

| Fact | Where | Tag |
|---|---|---|
| Two HDMI TX glue drivers exist in the tree: NXP's downstream `dw_hdmi-imx.c` (platform driver `dwhdmi-imx`, matches `fsl,imx8mp-hdmi`) and the upstream-style `bridge/imx/imx8mp-hdmi-tx.c` (matches `fsl,imx8mp-hdmi-tx`) | `drivers/gpu/drm/imx/dw_hdmi-imx.c:312-320`; `drivers/gpu/drm/bridge/imx/imx8mp-hdmi-tx.c:133-136` | read from source |
| `imx8mp.dtsi` has one HDMI TX node, `hdmi@32fd8000`, `compatible = "fsl,imx8mp-hdmi"`, `status = "disabled"`. So the downstream `dw_hdmi-imx.c` is the one that can bind; `imx8mp-hdmi-tx.c` does not match this node | `imx8mp.dtsi:1850-1851`, `:1862` (status), `:1876-1888` (hdmiphy) | read from source |
| `x2_defconfig` sets `CONFIG_DRM_IMX_HDMI=y` and `CONFIG_PHY_FSL_SAMSUNG_HDMI_PHY=y`, and has no `DRM_IMX8MP_DW_HDMI_BRIDGE` or `DRM_IMX8MP_HDMI_PVI` line. `DRM_IMX_HDMI` selects `DRM_DW_HDMI` and `IMX8MP_HDMI_PAVI` | `arch/arm64/configs/x2_defconfig:1034`, `:1236`; `drivers/gpu/drm/imx/Kconfig:93-99`; `drivers/gpu/drm/bridge/imx/Kconfig:3-9` | read from source |
| The board's running config is that defconfig (or close to it) | not checked. The stack is therefore the downstream one if the shipped config matches | inferred |
| Chain of blocks: `lcdif3` (`fsl,imx8mp-lcdif1`, node `lcd-controller@32fc6000`) -> `hdmi` (DesignWare HDMI TX core, `dw-hdmi.c`) -> external Samsung HDMI PHY `hdmiphy@32fdff00` (`fsl,imx8mp-hdmi-phy`, which also provides the pixel clock `hdmiphy 0`) ; `hdmi_pavi` (PVI/PAI) is a separate node, `fsl,imx8mp-hdmi-pavi`, `status = "disabled"` in the dtsi; power domains come from `hdmi_blk_ctrl` (`fsl,imx8mp-hdmi-blk-ctrl`) | `imx8mp.dtsi:1781-1888` | read from source |
| The glue binds only when PAVI is up: `dw_hdmi_imx_probe` calls `imx8mp_hdmimix_setup()` for `fsl,imx8mp-hdmi`, which returns `-EPROBE_DEFER` while `imx8mp_hdmi_pavi_init()` is NULL (no bound `hdmi_pavi`). `dw_hdmi_probe` then runs, and so does `of_drm_find_bridge(np)`; a failure there returns `-ENODEV` | `drivers/gpu/drm/imx/dw_hdmi-imx.c:269-277`, `:387-406`; `drivers/gpu/drm/imx/imx8mp-hdmi-pavi.c:109-113` | read from source |
| A connector named `HDMI-A-1` exists only if the glue bound and the DRM master bound it as a component. Seeing `HDMI-A-1` in sysfs with `disconnected` therefore means probe succeeded (the connector is created in the bridge attach). It says nothing about why detect returns disconnected | `drivers/gpu/drm/imx/dw_hdmi-imx.c:326-352`; `dw-hdmi.c:2906-2916`, `:2581-2627` | read from source for the code path; the sysfs inference is inferred |

## 2. How the connector status is computed

| Fact | Where | Tag |
|---|---|---|
| The only HPD source is a register read: `read_hpd` returns `connected` iff bit `HDMI_PHY_HPD` (0x02) of `HDMI_PHY_STAT0` is set. This is the DesignWare TX core's view of the HPD pad level. There is no `hpd-gpios` property and no GPIO read anywhere in `dw-hdmi.c` or `dw_hdmi-imx.c` | `dw-hdmi.c:1701-1707`; `drivers/gpu/drm/bridge/synopsys/dw-hdmi.h:368`, `:897`; `dw_hdmi-imx.c:290-296` (`.read_hpd = dw_hdmi_phy_read_hpd`) | read from source |
| Detect does not look at RX sense, EDID or DDC: `dw_hdmi_detect()` is `read_hpd()` and caches the result in `last_connector_result` | `dw-hdmi.c:2459-2467`, `:2504-2510`, `:2995-3000` | read from source |
| The i.MX8MP glue uses the same generic ops (`dw_hdmi_phy_read_hpd`, `_update_hpd`, `_setup_hpd`) and forces the vendor-PHY path (`phy_force_vendor = true`, `phy_name = "samsung_dw_hdmi_phy2"`), so the core ignores `HDMI_CONFIG2_ID` | `dw_hdmi-imx.c:290-307`; `dw-hdmi.c:3211-3227` | read from source |
| The Samsung PHY driver is only a pixel-clock provider and PHY configurator. Its source has no `HPD`, `PHY_STAT0` or detect code. It does not decide connected | `drivers/phy/freescale/phy-fsl-samsung-hdmi.c:591-672` (clock register, probe) and a search of the file for `hpd`, `HPD`, `PHY_STAT` finding nothing | read from source |
| Initial state at probe: `rxsense = true`, `disabled = true`, `phy_mask` unmasks HPD and RX sense, `last_connector_result = disconnected`. `dw_hdmi_init_hw` calls `setup_hpd`, which sets `HDMI_PHY_POL0` for both HPD and RX sense, clears pending interrupts, writes `HDMI_PHY_MASK0` and unmutes the HPD and RX-sense interrupt in `HDMI_IH_MUTE_PHY_STAT0` | `dw-hdmi.c:3354-3366`, `:3288-3301`, `:1724-1743` | read from source |
| The glue runs `dw_hdmi_phy_gen1_reset()` after probe ("reset imx8mp hdmi external phy"), and again in `phy_init`. In the upstream-style `imx8mp-hdmi-tx.c` the reset is in `setup_hpd`; that file is not the bound one here | `dw_hdmi-imx.c:243-257`, `:398-399`; `imx8mp-hdmi-tx.c:56-65` | read from source |
| The IRQ path is the hot-plug path: `dw_hdmi_irq` reads `HDMI_IH_PHY_STAT0`, flips the polarity bit for the edge that fired, calls `dw_hdmi_setup_rx_sense` (power up on HPD, power down when RX sense is lost), and then, when HPD is set, calls `drm_helper_hpd_irq_event()` and `drm_bridge_hpd_notify()` with `connected`; when both HPD and RX sense are clear, with `disconnected` | `dw-hdmi.c:3098-3165`, `:3070-3095` | read from source |
| The HDMI TX interrupt is wired through the HDMI IRQ steer block (`irqsteer_hdmi`, interrupt 0, level high). If that interrupt never arrives, the cached status is not refreshed by hot-plug | `imx8mp.dtsi:1803-1814`, `:1852-1854` | read from source |
| The connector is `DRM_CONNECTOR_POLL_HPD`: no periodic poll is started for it. `drm_kms_helper_poll_init()` is called by `imx-drm-core`, but its poll worker skips connectors whose `polled` is zero or `POLL_HPD`. The cached status therefore changes on (a) an HPD interrupt, (b) a probe by a client (`getconnector`, a sysfs `status` write), or (c) the first probe at DRM/fbdev setup | `dw-hdmi.c:2594`; `drivers/gpu/drm/imx/imx-drm-core.c:335`; `drm_probe_helper.c:754-806` (skip at `:792`) | read from source |

## 3. What the sysfs files do

| File | Behaviour | Where | Tag |
|---|---|---|---|
| `status` (read) | returns the cached `connector->status`. It does **not** call detect. A stale `disconnected` stays until something re-probes | `drivers/gpu/drm/drm_sysfs.c:226-237` | read from source |
| `status` (write `detect`) | sets `connector->force = 0` and calls `fill_modes` (`drm_helper_probe_single_connector_modes`), which calls `detect` again, so it re-reads `PHY_STAT0` live and refreshes the EDID. It is a no-op on the hardware beyond a register read and an EDID read. Writing `on`, `on-digital` or `off` forces the state instead (section 5) | `drm_sysfs.c:185-224`; `drm_probe_helper.c:557-605` | read from source |
| `edid` | shows the connector's EDID blob (the property). When detect says `disconnected` the helper sets the EDID property to NULL, so the file is 0 bytes | `drm_sysfs.c:263-274`; `drm_probe_helper.c:639-645` | read from source |
| `modes`, `enabled`, `dpms` | cached lists and state; `modes` is empty after a `disconnected` probe | `drm_sysfs.c:239-292`; `drm_probe_helper.c:694-697` | read from source |
| `uevent` / `hotplug` | A change of status during a probe sets `delayed_event`, so the hot-plug event reaches user space through the poll worker | `drm_probe_helper.c:607-630` | read from source |

Consequence (inferred): a `disconnected` plus 0-byte EDID reading in sysfs
can be either "the pad really reads low now" or "the pad read low at the last
probe/IRQ and nothing re-read it". Section 7 check 1 separates the two.

## 4. How the EDID is read

| Fact | Where | Tag |
|---|---|---|
| If the DT node has `ddc-i2c-bus`, that adapter is used (`-EPROBE_DEFER` if it is not up yet). Otherwise the core registers its own DDC master (`dw_hdmi_i2c_adapter`, the `I2CM` block of the TX core) and unregisters it on removal. The `imx8mp.dtsi` node has no `ddc-i2c-bus`; the board DT was not read | `dw-hdmi.c:3377-3388`, `:3490-3513`, `:517` (`dw_hdmi_i2c_adapter`); `imx8mp.dtsi:1850-1873` | read from source (code, dtsi); board DT not read |
| EDID reading happens in `get_modes` (not in `detect`): `drm_edid_read_ddc()` first does a one-byte probe of address 0x50 with `drm_probe_ddc()` when the connector is not forced, and returns NULL if that fails. With `force == OFF` it returns NULL at once; with force ON it skips the probe and reads anyway | `dw-hdmi.c:2469-2498`, `:2512-2528`; `drivers/gpu/drm/drm_edid.c:2565-2578`, `:2671-2688` | read from source |
| The internal DDC master waits `HZ/10` for each transfer, tries to unwedge, then returns `-EAGAIN` or `-EIO`; address 0x37 (DDC/CI) is refused with `-EOPNOTSUPP` | `dw-hdmi.c:334-356`, `:427-452` | read from source |
| When `detect` reports `connected` but no EDID block is read, the probe helper adds the failsafe 1024x768 modes (not a 1920x1080 list). So a connected state with 0 EDID bytes would still show 1024x768 modes | `drm_probe_helper.c:647-652` | read from source |
| Pattern seen on the board: `disconnected`, EDID 0 bytes, no modes, and `[drm] Cannot find any crtc or sizes` three times in the boot log | observed 2026-12-11 (`board-regression-armadillo-x2-2026-12-11.md`) | observed 2026-12-11 |
| That pattern matches "detect said `disconnected` so the EDID was dropped without a DDC read", not "connected but the EDID read failed", because the second case would leave 1024x768 modes. The page did not record a DDC error line | inferred from `drm_probe_helper.c:639-652` and the 2026-12-11 observation | inferred |

## 5. `video=HDMI-A-1:e` and `video=HDMI-A-1:D`

| Fact | Where | Tag |
|---|---|---|
| At connector init the command line `video=<connector>:...` is parsed. `e` sets `force = DRM_FORCE_ON` (the connector is treated as connected, digital sink); `D` sets `DRM_FORCE_ON` for HDMI-A (`DRM_FORCE_ON_DIGITAL` only for DVI-I or HDMI-B); `d` sets `DRM_FORCE_OFF`. The kernel logs `forcing <name> connector on` (or off). Only one force letter is accepted. | `drivers/gpu/drm/drm_modes.c:1998-2019`; `drivers/gpu/drm/drm_connector.c:161-174` | read from source |
| With force set, `drm_helper_probe_single_connector_modes` does not call detect: it sets `connected` (ON or ON_DIGITAL) or `disconnected` (OFF) and calls the driver's `force` callback. dw-hdmi's `force` callback sets `hdmi->force`, which makes `dw_hdmi_update_power` power the TX on (ON) or off (OFF), and updates the PHY mask | `drm_probe_helper.c:587-594`; `dw-hdmi.c:2554-2564`, `:2417-2437`, `:2451-2457` | read from source |
| With force ON the EDID is still tried (the DDC probe is skipped, the read is attempted). If the sink is absent, the read returns nothing, and the helper adds failsafe modes (1024x768 and the cmdline mode). The HDMI TX is then enabled with no sink behind it | `drm_edid.c:2676-2682`; `drm_probe_helper.c:647-661` | read from source |
| This board already uses `video=LVDS-1:d` (LVDS forced off, so LVDS-1 can never read `connected`) | observed 2026-11-28 (`imx8mp-x2-board.md`) | observed 2026-11-28 |
| What a forced `HDMI-A-1:e` would mean for a test: `connected` in sysfs and modes appear (failsafe or EDID if one is readable) without any real HPD. It proves the kernel path from CRTC to TX works. It says nothing about the sink or the KVM, and a result gathered this way must be marked **forced** | inferred | inferred |
| Forced ON also marks the cached status connected for `drm-harness`'s connector choice, so the harness would then find an output. A KVM that does not see a picture would still show nothing | inferred | inferred |

## 6. Power domains, clocks and why "disconnected" can mean "not powered"

| Fact | Where | Tag |
|---|---|---|
| The HDMI TX register block is only reachable with the `hdmi-tx` blk-ctrl domain (inside `pgc_hdmimix`) up. Its power-on sets clock bits in `HDMI_RTX_CLK_CTL0/1`, releases `HDMI_RTX_RESET_CTL0` bits and sets `HDMI_TX_CONTROL0` bit 1; the PHY domain `hdmi-tx-phy` (inside `pgc_hdmi_phy`) sets its clock/reset bits and clears `HDMI_TX_CONTROL0` bit 3. Power-off sets bit 3 again for the PHY and clears bit 1 for the TX | `drivers/pmdomain/imx/imx8mp-blk-ctrl.c:390-460`; domain table `:577-588`; `imx8mp.dtsi:1781-1801` | read from source |
| `dw_hdmi_probe` enables the `isfr` and `iahb` clocks (both `devm_clk_get_enabled`) and reads `HDMI_PRODUCT_ID0/1`. A bad ID returns `-ENODEV` ("Unsupported HDMI controller"). It logs `Detected HDMI TX controller v... (SAMSUNG HDMI TX PHY or samsung_dw_hdmi_phy2)` on success | `dw-hdmi.c:3424-3470` | read from source |
| A device with a single `power-domains` entry is attached to the genpd with power-on at probe (`__genpd_dev_pm_attach(..., power_on=true)`). The `hdmi` and `hdmiphy` nodes each have one domain; they stay powered while bound unless runtime PM turns them off. `dw-hdmi-imx` and `dw_hdmi_probe` do not use runtime PM | `drivers/pmdomain/core.c:3173-3187`; `imx8mp.dtsi:1855`, `:1887` | read from source; "stay powered while bound" is inferred |
| The Samsung PHY probe takes a PM runtime reference, registers the clock, and drops it; its `apb` clock is gated in suspend and re-enabled in resume | `phy-fsl-samsung-hdmi.c:623-665`, `:680-705` | read from source |
| If the TX domain or the HDMI clock were off when `PHY_STAT0` is read, the bus read would hang or fault rather than return "HPD low". A clean `disconnected` is therefore not what a powered-off block gives. The kernel probe would also have failed with `-ENODEV` or a bus error, and no connector would exist | inferred from `dw-hdmi.c:3448-3459` | inferred |
| The blk-ctrl and genpd do not gate the HPD pad on their own; the pad's level is not controlled by any code read. The HPD pad is a dedicated SoC pin and its wiring, level shifting and any 5 V load switch are board design (X2 hardware manual and schematic not read) | `imx8mp-blk-ctrl.c:390-460` shows no HPD or 5 V handling; the board side is not in the tree | read from source (absence in this driver); board side inferred |

## 7. What gives `disconnected` with no EDID

Conditions that make `PHY_STAT0.HPD` read 0 or leave a stale cached
`disconnected`. All of them end in `disconnected` and 0 EDID bytes because
`get_modes` clears the EDID property on `disconnected` (section 3).

| # | Cause | Why the code gives `disconnected` | Tag |
|---|---|---|---|
| A | The sink (or KVM output) does not drive HPD high | `read_hpd` is a pad level read, nothing else. No sink 5 V, a sink that is off or in deep standby, or an HPD that the sink only raises with a valid input, all read as 0 | read from source for the read; the causes are inferred |
| B | The board does not supply +5 V on the connector, or does not pass it | the 5 V to the sink is board hardware, not in this kernel's HDMI driver; a sink that derives HPD from the source's 5 V (many do) stays low without it. No GPIO or regulator for it appears in `dw-hdmi.c`, `dw_hdmi-imx.c` or the dtsi `hdmi` node | read from source (nothing in the driver); cause inferred |
| C | The NanoKVM (or its capture device) advertises HPD only when its own input is powered or ready (an HDMI-to-USB or KVM bridge gives no HPD to a source until its host side is awake or until it has an EDID loaded) | HPD stays low at the pad | inferred |
| D | Cable or adapter fault, wrong cable on the wrong connector (the board has two display outputs; LVDS is forced off) | pad low | inferred |
| E | A stale cache: the sink came up after the last HPD interrupt, or the interrupt did not reach the CPU (IRQ steer path). The cached state stays `disconnected` until a probe. `status` read never re-reads | `drm_sysfs.c:226-237`; `dw-hdmi.c:3098-3165`; `drm_probe_helper.c:792` | read from source for the mechanism; the occurrence is inferred |
| F | `video=HDMI-A-1:d` (or a forced `off` written to sysfs) | `force = OFF` sets `disconnected` without a detect | read from source (`drm_modes.c:2008-2013`; `drm_probe_helper.c:587-594`); whether the command line has it is not known: the 2026-11-28 page records only `video=LVDS-1:d` (observed 2026-11-28) |
| G | HDMI TX domain or PHY domain not powered | a bus fault or a failed probe: no `HDMI-A-1` connector would appear (section 6). Since `HDMI-A-1` exists, this is unlikely | inferred |
| H | Probe-order problem (`hdmi_pavi` or the PHY clock not ready), the connector comes up in a half state | a deferred probe yields no connector at all. A connector that exists was created by a completed bind | read from source (`dw_hdmi-imx.c:269-277`, `:326-352`); the conclusion is inferred |
| I | EDID read problem while HPD is high | not the pattern: it would show `connected` with 1024x768 failsafe modes (section 4) | read from source |
| J | Wrong connector name or a harness that does not look at the right card | not a kernel cause; the sysfs reading `disconnected` on `card1-HDMI-A-1` was observed directly | observed 2026-12-11 (`board-regression-armadillo-x2-2026-12-11.md`); the other tool-side question is audited by a separate item |

What can be excluded from the source alone (inferred): the GPU, the Samsung
PHY driver and the PVI/PAI blocks do not take part in the `connected` decision
(sections 1 and 2). The decision is `PHY_STAT0.HPD` plus cached state. What
cannot be excluded: causes A to E, which need a board.

## 8. On-board checks that tell the causes apart

For the diagnosis and rerun items. **Nothing here was run.** Run them in this
order; the first four are read-only. Record each with its date and mark any
step that forces a state as **forced**.

1. **Live HPD against the cache.** Read `status` (cached), then write `detect`
   to it and read `status` and `edid` again. Changed to `connected` ->
   cause E (stale cache or a missed HPD interrupt). Unchanged
   `disconnected` -> the pad itself reads low (A to D, or F). Reversible
   (writing `detect` clears any `force` and re-reads the register; it does
   not change hardware state otherwise). Record `force` was 0 before (it is
   seen in the boot log line `forcing ... connector`).
2. **Kernel command line and boot log.** Read `/proc/cmdline` and the log for
   `forcing HDMI-A-1 connector off` (cause F), `Detected HDMI TX controller`
   (TX alive, ID read OK), any `Unsupported HDMI controller`, `Unable to find
   bridge`, `No pavi info found`, `failed to read ddc node` (probe problems,
   cause H), and `Cannot find any crtc or sizes` (already seen on
   2026-12-11).
3. **Is HDMI TX bound and the domains up.** Check the sysfs driver link of
   the HDMI TX device (`dwhdmi-imx`), the PHY clock in the clock tree and the
   power domain state of the `hdmi-tx` and `hdmi-tx-phy` domains if the
   kernel exposes them (`debugfs` was not mounted on 2026-11-28, so mounting
   it is a state change: record it, or skip). A bound driver with a live
   connector rules out G and H.
4. **Interrupt activity.** Compare the HDMI TX interrupt count in
   `/proc/interrupts` (behind the IRQ steer controller) before and after
   the KVM or cable is moved. No count change on a replug -> the HPD level or
   the IRQ path is dead (A to E); a count change with `disconnected` kept
   -> read polarity or race, not a missing sink.
5. **Dump the HPD register bit, if a read tool exists.** `HDMI_PHY_STAT0` (offset `0x3004`, `dw-hdmi.h:368`) at
   `0x32fd8000 + 0x3004` is the register of section 2. A read via `devmem`
   style access is a read of live hardware: record it as such, and do it only
   if the diagnosis page documents the tool. Bit 1 (0x02) clear -> pad low;
   bit 1 set while the kernel says `disconnected` -> kernel bug or stale
   cache. (The base `0x32fd8000` is from `imx8mp.dtsi:1850`; whether the
   board's DT keeps it is not checked.)
6. **Sink side.** On the KVM host side, check whether the NanoKVM sees a
   source at all and whether its HDMI input advertises HPD (cause C). Swap the
   cable or plug a known good monitor on the same connector (cause D, A).
   A monitor that shows a picture and flips the connector to `connected`
   moves the fault to the KVM.
7. **Re-probe without forcing.** After 1, if the pad still reads low, replug
   the HDMI cable or power-cycle the KVM's HDMI side, then repeat 1 and 4. A
   replug that raises HPD and the IRQ proves the kernel path is healthy.
8. **Only then, a forced mode.** `echo on > status` (or `video=HDMI-A-1:e` on
   the command line for one boot). It tells whether CRTC, TX and PHY can
   produce a signal; the picture leg of the regression must then say
   `forced`. Reverse with `echo detect > status`. Do not leave it set, and do
   not use the forced result to stand in for a sink-detected run.

What each outcome points at:

| Result | Points at |
|---|---|
| `detect` write flips to `connected` | stale cache; fix is a re-probe step in the run (host side) or an IRQ problem |
| pad still low, driver bound, domains up, IRQ silent on replug | no HPD from the sink or the 5 V path (A, B, C, D) |
| `forcing ... off` or a command line with `HDMI-A-1:d` | F: a configuration cause |
| no `Detected HDMI TX controller` line or deferred probe | G or H: a probe cause (but then no connector would exist) |
| forced `on` gives a picture on the KVM | the display path works; the missing piece is HPD or 5 V |
| forced `on` gives no picture on the KVM | the KVM or cable is the cause; the board's TX may still be fine |

## Not claimed

- No board result, and no M1, M2 or M3 claim.
- The X2 board DT and the shipped kernel config were not read (section
  "Source pin"). The only tree read is Atmark's `6.12.105-r0`, and that the
  board runs exactly that revision is inferred.
- Which cause applies on the X2 is not decided here.
