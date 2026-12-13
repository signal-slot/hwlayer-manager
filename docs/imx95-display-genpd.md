# i.MX95 display CSR and block nodes: SCMI power domains and their genpd state

Source study, dated 2026-11-29. Scope: SoW §5.1 / §9 M2 (WP3). Question: which
SCMI power domain does each display-related CSR / block-control node depend
on, what state did Linux leave that domain in, and does Linux keep it on
while Weston runs, or could it release it? The answer decides whether an M7
owner of the display would contend with Linux's genpd. No board was accessed
and nothing was built or run by this item.

Tags, kept apart on purpose:

- **read from source**: a DT node's assignment or a driver's code, at the pin
  in §1. It says what Linux *would* do, not what it did.
- **observed 2026-11-27**: a dated snapshot of the board shows it (§2). This
  is the only evidence of what Linux *did*.
- **inferred**: concluded from the above, not shown by either.

Where a line carries no date, its tag is `read from source` or `inferred`,
never `observed`.

## 1. Sources and pins

One file was re-read here: LX `arch/arm64/boot/dts/freescale/imx95.dtsi`,
fetched from `raw.githubusercontent.com/nxp-imx/linux-imx/5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc/`
on 2026-11-29 (read from source). At that commit `power-domains =
<&scmi_devpd IMX95_PD_DISPLAY>` is on `dispmix_csr` (node at :2350, property
:2357), `displaymix_irqsteer` (:2426, :2437), `lvds_csr` (:2447, :2454),
`ldb0_phy` (:2511, :2519), `ldb1_phy` (:2528, :2536) and `dpu` (:2604, :2723);
`ldb` (:2456), `display_pixel_link` (:2366) and `pixel_interleaver` (:2546)
have none between their node start and the next node's start. These
line numbers differ from the bsp-src doc's (it read a Toradex branch head),
so they are not interchangeable. The six other LX files below could not be
fetched in this session: every other source row is **carried from an earlier
item's pinned read**, with that item named. Line numbers are those the earlier item recorded; they are not
re-checked here. Before quoting one elsewhere, check it with `grep -n` at the
pin.

| Id | Source | Pin | Read by |
|---|---|---|---|
| LX | NXP linux-imx, <https://github.com/nxp-imx/linux-imx>, tag `lf-6.6.52-2.2.2` | commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (tag peel and `lf-6.6.y` tip, `git ls-remote` 2026-11-28, per [imx95-m7-memory-map.md](imx95-m7-memory-map.md)) | [imx95-display-power.md](imx95-display-power.md) §6 (drivers), [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) §3.2 (`imx95.dtsi`) |
| SM | NXP imx-sm, <https://github.com/nxp-imx/imx-sm>, tag `rel_imx_sm_2025q3` | commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` | [imx95-display-power.md](imx95-display-power.md) §2-§4 |
| TDX | Toradex kernel, <https://git.toradex.com/linux-toradex.git>, branch `toradex_6.6-2.2.x-imx` | commit `64f85d65c112c45ceb6c7e0566885afc62b1a551` (the BSP 7.8.0 `SRCREV_machine`, kernel 6.6.157); branch head `8ad2b7ff6b5666b25b1b43819c83b9ae3930b8df` has identical Verdin/Mallow DT files | [imx95-m7-memory-map.md](imx95-m7-memory-map.md) (rows K, T); DT facts in [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) §3.1 |
| OVL | Toradex overlays, <https://git.toradex.com/device-tree-overlays.git>, branch `toradex_6.6-2.2.x-imx` | commit `e9a3ca6fbd6bd5fab7f00cdb87360be44373cf69` | [imx95-verdin-lvds-panel.md](imx95-verdin-lvds-panel.md) §1 |

Limits:

- The Toradex tree's own `imx95.dtsi` and drivers were **not** diffed against
  LX. That the board's kernel shares LX's display drivers is **inferred**.
  The Verdin and Mallow DT files at TDX enable no display node
  (read from source); the board's enabled display nodes come from a panel
  overlay or something not read (inferred, per the bsp-src doc).
- The board's SM configuration (Toradex fork, config `verdin-imx95`) is
  unread; SM permissions below are NXP's `mx95evk` reference.

## 2. Observations used

Two snapshots exist under `docs/imx95-zephyr/`. Both were taken read-only over
ssh on **2026-11-27**; the second file name carries the planner's date
2026-11-28. Weston was `active` at the start and end of both.

| Snapshot | Board clock | pm_genpd summary? | Source |
|---|---|---|---|
| S1 | 2026-11-27 18:49 UTC | **yes**, section `(d) pm_genpd` | [observed-2026-11-27.txt](imx95-zephyr/observed-2026-11-27.txt) |
| S2 | 2026-11-27 23:00 UTC | **no**: DT dumps, devlinks, dmesg only | [observed-2026-11-28.txt](imx95-zephyr/observed-2026-11-28.txt) ([summary](imx95-zephyr/summary-2026-11-28.md) says so too) |

So the only genpd state on record is **one** instant, S1. Not captured in
either: `/proc/cmdline` (so `pd_ignore_unused` is unknown), uptime, per-device
`power/runtime_status` of the CSR nodes, the SCMI state of any domain other
than through genpd, and any state while Weston was stopped.

## 3. What the DT assigns (read from source) and what the board's DT shows (observed 2026-11-27)

SCMI IDs: `IMX95_PD_CAMERA` 3 and `IMX95_PD_DISPLAY` 13 (LX
`include/dt-bindings/power/fsl,imx95-power.h`, as recorded in
[imx95-display-power.md](imx95-display-power.md) §2; read from source). The
`cm7` node's cell is 0x11 = 17 (observed 2026-11-27, S1), so `m7` is 17. The SM
side has no separate LVDS, DSI-PHY or CSR domain (SM `dev_sm_power.h`, read
from source).

| Node (address) | `power-domains` in LX `imx95.dtsi` | Board's running DT | Notes |
|---|---|---|---|
| `dispmix_csr` / `syscon@4b010000` | `IMX95_PD_DISPLAY` (read from source) | cells `0x5c / 0x0d` (observed 2026-11-27, S1) | blk-ctrl clock driver, `fsl,imx95-dispmix-csr` |
| `lvds_csr` / `syscon@4b0c0000` | `IMX95_PD_DISPLAY` (read from source) | `0x5c / 0x0d` (observed 2026-11-27, S1) | `fsl,imx95-dispmix-lvds-csr`; parent of `ldb@4` |
| `ldb0_phy` / `phy@8` in `lvds_csr` | `IMX95_PD_DISPLAY` (read from source) | `0x5c / 0x0d` (observed 2026-11-27, S2) | `fsl,imx95-lvds0-phy` |
| `ldb@4` (LDB) | none; sits in `lvds_csr` (read from source) | no `power-domains` property (observed 2026-11-27, S2) | |
| `display_pixel_link`, `pixel_interleaver` | none (read from source) | no property on `bridge@4b0d0000` (observed 2026-11-27, S2) | |
| `dpu` / `display-controller@4b400000` | `IMX95_PD_DISPLAY` (read from source) | `0x5c / 0x0d` (observed 2026-11-27, S1 and S2) | |
| `displaymix_irqsteer` / `@4b0b0000` | `IMX95_PD_DISPLAY` (read from source) | enabled, domain cells not dumped (not observed) | |
| `mipi_dsi` / `dsi@4acf0000` | `IMX95_PD_CAMERA` (read from source) | `0x5c / 0x03` (observed 2026-11-27, S1) | DSI route only, not the LVDS panel |
| `display_master_csr` | `IMX95_PD_CAMERA` (read from source) | not dumped (not observed) | pixel-link mux |

Phandle `0x5c` is the SCMI `scmi_devpd` provider (inferred; the snapshots do
not resolve it). Which display nodes are enabled is set by an overlay not in
the Verdin/Mallow files (inferred).

## 4. What the drivers do with runtime PM (read from source)

All rows read from source at LX, as recorded by
[imx95-display-power.md](imx95-display-power.md) §6.

| Component | Runtime PM behaviour | Effect on its genpd |
|---|---|---|
| `scmi_pm_domain.c` | one genpd per SCMI domain, `is_off` from the SCMI state at registration; callbacks set then re-read the state; no `ALWAYS_ON` for `display` | the genpd core may power `display` off |
| genpd core | `late_initcall_sync(genpd_power_off_unused)` queues power-off of every genpd unless `pd_ignore_unused`; `genpd_power_off` returns `-EBUSY` while an attached device is not runtime-suspended | domain stays on while any attached device is active **or has runtime PM disabled** |
| DPU `dpu95-drv.c` | `pm_runtime_enable` in probe with no get/put; `runtime_suspend` gates `ocram`/`apb`/`axi`; `runtime_resume` re-initialises QoS, IRQ hardware and submodules | releases `display` when idle, and rewrites DPU state on every resume. What takes the DPU's usage reference while scanning out (presumably the CRTC enable path) is **not read** |
| `imx95-blk-ctrl.c` (dispmix CSR, LVDS CSR) | runtime PM enabled only for the VPU data (`rpm_enabled`); for dispmix and LVDS CSR probe leaves the APB clock on and never puts | if attached, these devices pin the domain on (rpm disabled counts as not suspended). System sleep saves/restores register offset 0 |
| `imx95-ldb.c` | reference taken in `mode_set`, dropped in `atomic_disable`; `runtime_resume` writes 0 to the LDB control register | LDB is a child of `lvds_csr`; its own genpd attachment: none (no `power-domains`) |
| `phy-fsl-imx8mp-lvds.c` | `pm_runtime_enable` only, no callbacks, no get/put | if attached, pins the domain like the CSR nodes |
| `irq-imx-irqsteer.c` | autosuspend 100 ms; saves/restores `CHANMASK`/`CHANCTRL` | releases its reference when no interrupt is in use; Linux-side only (read from source) |

## 5. What the board showed (observed 2026-11-27, S1, 18:49 UTC)

Verbatim shape of section `(d) pm_genpd` of
[observed-2026-11-27.txt](imx95-zephyr/observed-2026-11-27.txt):

| genpd | status | attached devices listed |
|---|---|---|
| `disp` | on | none |
| `m7` | on | `remoteproc-cm7`, runtime status `unsupported` |
| `display` | on | `4b400000.display-controller`, runtime status `active` |
| `camera` | on | none |

Facts that follow directly (observed 2026-11-27, S1):

1. `display` was **on**, with the DPU `active`, while Weston was `active`.
2. The CSR nodes (`4b010000`, `4b0c0000`) and the LVDS PHY, which carry
   `power-domains` index 13 in the board's DT, are **not listed** as devices
   of any genpd. Only the DPU is.
3. `camera` (index 3, the DSI node's domain) was on with no device attached.
4. A genpd named `disp` exists and is on with no device. Which SCMI ID it is
   was not recorded (not observed; see §8).

Not shown: the SM-side aggregate state, other LMs' votes, and whether `display`
was ever off since boot.

## 6. What the observation settles, and what it does not

| Question | Settled? | Reasoning |
|---|---|---|
| Was `display` powered while Weston ran? | **Yes** (observed 2026-11-27, S1: on, DPU active) | one instant only; not a statement about other times |
| Does the DPU hold `display` on through runtime PM? | Partly. DPU `active` is observed (2026-11-27, S1); that it is the holder is **inferred** | the domain cannot be shown to need it: `camera` was on with no devices, so "on" does not imply "held" |
| Do the CSR / PHY nodes pin `display` on through genpd? | **No, they were not attached at S1** (observed 2026-11-27: absent from the child list) | this contradicts the premise of [imx95-display-power.md](imx95-display-power.md) §6's "if attached" sentence; why they are absent is not shown (§8) |
| Would Linux release `display` when Weston stops? | **Not settled.** Source says the DPU could runtime-suspend and, with no other device attached, genpd could power the domain off (read from source / inferred) | no snapshot was taken with Weston stopped (and the board rules forbid stopping it) |
| Does genpd power unused domains off at boot? | **Not settled** | `camera` and `disp` were on with no attached device at S1 (observed 2026-11-27). Either `pd_ignore_unused` is set (cmdline not captured), power-off did not run or failed, or another reason; the earlier prediction that `late_initcall_sync` would power off an unneeded `display` is untested |

## 7. Per-domain table

"Contend" asks: if an M7 owned the DPU/LDB path, would it contend with Linux's
genpd?

| Domain (SCMI ID) | DT consumers (read from source) | Linux runtime-PM behaviour (read from source) | Observed state (observed 2026-11-27, S1) | Would an M7 owner contend? (inferred) |
|---|---|---|---|---|
| `display` (13) | `dispmix_csr`, `lvds_csr`, `ldb0_phy`, `dpu`, `displaymix_irqsteer` | DPU runtime-suspends to idle and re-initialises on resume; CSR and PHY never enable rpm; genpd may power off unused domains | on; only the DPU attached, `active` | **Yes, while Linux binds the DPU.** Linux can vote OFF (DPU idle, suspend, reboot); the aggregate then drops unless another LM holds it. Under stock `mx95evk` permissions the M7 has no vote and cannot switch it (read from source, SM). Even with a vote, Linux's resume path rewrites DPU and LDB registers. With the Linux display nodes disabled the contention is only the boot-time unused-off and system suspend, and S1 suggests unused-off did not act on idle domains (see §6) |
| `camera` (3) | `mipi_dsi`, `display_master_csr` (DSI route; not used by the LVDS panel) | `mipi_dsi` driver not read | on; no device attached | **Not for LVDS scanout** (inferred). Zephyr `soc_init()` also powers it (per [imx95-m7-scmi.md](imx95-m7-scmi.md)), and the SM lists `DC` against it; whether the DPU needs it on is unresolved |
| `disp` (not identified) | none identified; the dtsi `disp_mix` power-domain node is a candidate (inferred, [imx95-dpu-scmi-ids.md](imx95-dpu-scmi-ids.md)) | not read | on; no device attached | **Unknown.** Do not treat as the display mix |
| `m7` (17, from the observed cell) | `remoteproc-cm7` | `imx_rproc` without rpm (status `unsupported` at S1) | on; M7 offline | Not display. Relevant: Linux does not power it off; the board's `m7` was on while the core was offline |
| CSR-level domains | none: no SCMI domain exists for the LVDS CSR, LDB, PHY or DSI PHY; they live in `display` or `camera` | blk-ctrl: clock only | not applicable | Same as the parent domain |

## 8. Open questions

1. Why are `dispmix_csr`, `lvds_csr` and the LVDS PHY absent from the genpd
   child list at S1 although their DT nodes carry `power-domains`? Candidates
   (inferred, untested): the owning device is not a platform device that
   attaches at probe, the driver does not bind, or the summary omits them.
   A re-snapshot with the per-device `power/runtime_status` and
   `power/runtime_enabled` of the three nodes would settle it.
2. Is `pd_ignore_unused` on the kernel command line? Needs `/proc/cmdline`.
3. Which SCMI ID is genpd `disp`? The domain name list from the SCMI power
   protocol (not in either snapshot) would say.
4. What takes the DPU's runtime-PM reference while Weston scans out? Needs
   the DPU CRTC/plane enable path at LX (not read).
5. What does the Toradex SM do on a Linux OFF vote when the M7 holds no vote?
   Needs the unread `verdin-imx95` SM config (owned by item sm-config-swh).
6. Does an M7 access to a powered-off display mix fault or return zeros? Not
   read in any source (as in [imx95-display-power.md](imx95-display-power.md) §7).
7. Are the Toradex 6.6.157 display drivers identical to LX's? Not diffed.

## 9. Proposed corrections to imx95-display-power.md (not applied)

1. §6, last bullets of the observation paragraph: replace "Whether those
   devices are genpd children of `display` was not settled by the snapshots
   (not observed)" with: the S1 `pm_genpd` summary (observed 2026-11-27) lists
   only the DPU under `display`; `4b010000`, `4b0c0000` and its PHY are not
   listed, so they were not pinning the domain at that instant. The
   "if attached, they keep it on" sentence stays as source-level text, but its
   premise is observed false for S1.
2. §6 "At boot" bullet and §7: note that `camera` and `disp` were `on` with no
   attached device at S1 (observed 2026-11-27), so the unused-off prediction
   for `display` is untested rather than expected; name `pd_ignore_unused` as
   an unknown.
3. §6 table, DPU row: add that the holder of the DPU's usage reference while
   scanning out is not read.
4. §2 board-DT row: it cites the 2026-11-27 snapshots; add that
   `displaymix_irqsteer` and `display_master_csr` domain cells were not dumped,
   and that the pm_genpd summary is in S1 only (S2 has none).
5. §7 table, "No" row: the "Scanout stops" outcome should say it depends on
   Linux powering `display` off, which no snapshot shows happening.
6. Add genpd `disp` (unidentified) to §8 (not done / open).

## Not claimed

No timing, no hardware ownership change and no behaviour with Weston stopped
is claimed. Nothing here is a result of M1 or M3.
