# TISCI options for the AM62P MCU R5F display path (B5): source study

Source study, 2026-12-12. It is input for an owner decision about blocker B5 of
[am62p-r5f-yakogl-gap.md](am62p-r5f-yakogl-gap.md): yakogl has no TISCI client
that the MCU Cortex-R5F of the Verdin AM62P can use. **This file chooses no
option.** It lists what yakogl's display drivers ask the TI system firmware
for, and what each way of answering costs. No board was used, no file in
yakogl or Zephyr was changed, and nothing was built.

**Update 2026-12-12 (board-facts study).** [am62p-r5f-tisci-board-facts-source.md](am62p-r5f-tisci-board-facts-source.md) now records the MCU R5F's
TISCI host ID and secure-proxy threads, which this file first listed as not
recorded. Per that study (**read from source**, TISCI User Guide AM62PX): host
ID 30 (`MCU_0_R5_0`), RX thread 18 and TX thread 19 of `DMASS0_SEC_PROXY_0`,
and the RX thread's interrupt named `MCU_R5FSS0_CORE0/CPU0_INTR_79`. The
sentences below that said these were unknown now cite it; the text of the
options is otherwise unchanged. What the facts make easier or harder is in
section 5a (**inferred**). This file still chooses no option.

**Correction 2026-12-12 (secure-proxy interrupt study).**
[am62p-r5f-secproxy-irq-source.md](am62p-r5f-secproxy-irq-source.md) read TI's
TISCI guide against yakogl's `tisci_poll.h:5-6` and found (**read from
source**) that the guide names a secure-proxy interrupt for the MCU R5F's RX
thread 18, reaching R5F interrupt input 79 (`CPU0_INTR_79`). It found no TI
text saying the line is absent. So the statement quoted in section 1 and in
option (b), "no SEC_PROXY line in its VIM", is wrong as worded (**inferred**,
per that study's section 3). Still **not measured**: that the interrupt fires on
the board, that the firmware has it enabled for host 30, and the TRM's VIM
table (not read). What this affects (**inferred**; no option is chosen): (b)
loses its stated objection, so interrupt-driven operation through Zephyr's
driver is not ruled out by hardware, and what remains is a missing AM62P
devicetree node; (c) is not required by the missing line, so polling becomes a
choice, since TI marks the virtual interrupt "Reserved by System Firmware" and
the TX thread 19 has none; (a) is not affected. Where the text below says the
objection is unresolved, read this correction with it.

## Tags and pins (2026-12-12)

- **read from source**: read in the file and line named. For yakogl the commit
  is `cff840fa56bc67393457931325f37719f2044849` (the commit the gap study used;
  the clone at <https://github.com/signal-slot/yakogl> was read at that commit
  with `git archive`, so its tree was not touched). Zephyr is the checkout at
  tag v4.5.0, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`
  (<https://github.com/zephyrproject-rtos/zephyr/tree/41d10b59730406bbab4ca9f1fbbe9e96aafb4966>).
  The hal_ti module is the checkout at commit `53c80140dd69905cc5e034f637eff9c66b2f9654`.
- **observed (date)**: seen on a device, with the date and the report that
  records it. This file has no new observation. Every *observed* line cites
  [m3-am62p-report.md](m3-am62p-report.md) (session 2026-11-30).
- **inferred**: a conclusion from the above, not checked on a device.
- **not measured**: no source and no observation covers it.

In this file "TISCI" is the TI System Control Interface, the message protocol
to the TI system firmware (the DM firmware and the security firmware) through
a secure proxy mailbox.

## 1. What yakogl's drivers ask TISCI for

All calls go through the nine functions of
`driver/include/yakogl_drv/tisci_poll.h:21-35` (read from source). Three
drivers use them. The bridge driver does not.

### DSS (`driver/drivers/display/display_am62p_dss_rust.c`)

All calls are in `dss_power_and_clocks()` (`:278-332`; read from source). The
function is the whole TISCI use of the DSS driver.

| Call | Where | What for | Failure handling |
|---|---|---|---|
| `device_ensure_on(dev_id)` | `:291` | switch the DSS power domain on (the devicetree default is 232 for DSS1, `dts/arm64/ti/ti_am62p54_a53.dtsi:128`) | returns the error, init fails (`:292-295`) |
| `device_ensure_on(aux_dev_ids[i])` | `:297` | the extra power domain (244 in `ti_am62p54_a53.dtsi:130`) | returns the error (`:298-301`) |
| `clock_set_freq(dev_id, vp_clk_id, 95 %, target, 105 %)` | `:305` | set the video-port clock to pixel clock times `vp-clk-div` | on error: read the clock with `clock_get_freq` (`:313`); if it is within 5 % of the target, continue with a warning ("Another host (Linux) may own the clock", `:308-316`); else return the error (`:317-321`) |
| `clock_set_state(dev_id, fck_clk_id, true)` | `:323` | enable the functional clock | result ignored |
| `clock_set_state(dev_id, vp_clk_id, true)` | `:324` | enable the video-port clock | result ignored |
| `clock_get_freq(dev_id, vp_clk_id)` | `:327` | log the actual clock | only a log line (`:328-329`) |

- `device_ensure_on` asks first whether the device is on (`tisci_zephyr.c:46-54`)
  and sends the power-on request only when it is not (read from source). The
  header says "power on unless another host already holds it on (no request in
  that case)" (`tisci_poll.h:24`).
- The whole function returns 0 without any TISCI call when the node has no
  `tisci` phandle (`display_am62p_dss_rust.c:284-287`, log line "no TISCI:
  assuming DSS already powered and clocked"; read from source).
  `cfg->tisci` is `DEVICE_DT_GET_OR_NULL(...)` (`:429`).

### Cadence DSI host and D-PHY (`driver/drivers/mipi_dsi/dsi_cdns_rust.c`)

`cdns_power()` (`:52-84`) and `psm_hz()` (`:88-102`) (read from source):

| Call | Where | What for | Failure handling |
|---|---|---|---|
| `device_ensure_on(dsi_dev)` | `:64` | DSI host power domain (the devicetree default is 231, `ti_am62p54_a53.dtsi:147`) | returns the error |
| `device_ensure_on(dphy_dev)` | `:69` | D-PHY power domain (238, `ti_am62p54_a53.dtsi:148`) | returns the error |
| `clock_set_parent(dphy_dev, dphy_pllref, parent)` | `:75` | select the D-PHY PLL reference | ignored |
| `clock_set_freq(dphy_dev, dphy_pllref, pll_ref_hz x3)` | `:77` | PLL reference exactly 25 MHz (read from source) (`pll-ref-hz`, `ti_am62p54_a53.dtsi:149`) | ignored |
| `clock_set_state(.., true)` for `dphy_pllref`, `dphy_psm`, `dsi_pclk`, `dsi_sysclk` | `:79-82` | enable the four clocks | ignored |
| `clock_get_freq(dphy_dev, dphy_psm)` | `:96` | read the PSM clock when the devicetree has no `psm-clk-hz`; else assume 25 MHz (read from source) with a warning (`:100-101`) | falls back |

- Without a `tisci` phandle `cdns_power()` returns 0 (`:57-60`, log line "no
  TISCI: assuming DSI/DPHY powered and clocked"). `psm_hz()` skips the call
  when `c->tisci` is NULL (`:96`) (read from source).

### SN65DSI8x bridge (`driver/drivers/display/bridge_sn65dsi8x.c`)

- It makes no TISCI call. The file does not contain the string "tisci"
  (read from source: `grep -i tisci` over the file is empty). The bridge is
  programmed over I2C.
- **inferred**: the I2C controller that carries the bridge is a separate
  power domain. `tisci_power_on.c` (`:5-15`) exists to switch such devices on
  "when the previous OS (Linux, before a kexec) left peripherals such as I2C1
  powered down". It is a pseudo device of the A53 build only: it needs
  `YAKOGL_DRV_TISCI_ZEPHYR` (`Kconfig.am62p:43`), and calls
  `device_ensure_on` at `:41`.

### Other callers and the missing implementation

- Callers of the nine functions in `driver/`: the two shims above, and
  `tisci_power_on.c:41` (read from source: search for `yakogl_drv_tisci_`).
- The only implementation is `driver/lib/tisci_zephyr/tisci_zephyr.c`, which
  maps each function to one call of Zephyr's TISCI driver:
  `version` to `tisci_cmd_get_revision` (`:19`), `device_on` to
  `tisci_cmd_get_device[_exclusive]` (`:42-43`), `device_off` to
  `tisci_cmd_put_device` (`:58`), `device_is_on` to `tisci_cmd_dev_is_on`
  (`:64`), `clock_set_state` to `tisci_cmd_get_clock` or
  `tisci_cmd_put_clock` (`:75-76`), `clock_set_parent` to
  `tisci_cmd_clk_set_parent` (`:82`), `clock_set_freq` to
  `tisci_cmd_clk_set_freq` (`:88`), `clock_get_freq` to
  `tisci_cmd_clk_get_freq` (`:94`) (read from source).
- It is built only with `CONFIG_YAKOGL_DRV_TISCI_ZEPHYR`
  (`driver/zephyr/CMakeLists.txt:378-382`), which is `default y` and
  `depends on TISCI` (`driver/zephyr/Kconfig.am62p:30-37`). The help says "The
  MCU R5F firmware uses a polling client instead" (`:36-37`).
- The comments name a file `drivers/firmware/tisci_poll.c`
  (`tisci_zephyr.c:8`; `tisci_poll.h:5-8` describes it: "Speaks the same
  messages as Zephyr's interrupt-driven TISCI driver, over the main secure
  proxy threads assigned to the host in the TI board configuration"). That file
  is not in the tree: `driver/drivers/firmware/` holds only `tisci_power_on.c`
  (read from source: directory listing at the pinned commit).
- `tisci_poll.h:5-6` gives the reason the R5F cannot use Zephyr's driver: "no
  SEC_PROXY line in its VIM". **inferred**: that is yakogl's statement; it was
  not checked against the TRM here (**not measured**).
- The Kconfig of the A53 path carries a workaround for Zephyr's secure proxy
  mailbox driver (`Kconfig.am62p:14-28`): the tail bytes of a message whose
  length is not a multiple of four are sent in reverse order, so a 14-byte
  `SET_CLOCK_STATE` or `SET_CLOCK_PARENT` request arrives with its last two
  fields swapped. **read from source**: Zephyr v4.5.0
  `drivers/mbox/mbox_ti_secproxy.c:243-255` builds the trailing word with
  `data_trail <<= 8` over the bytes in order, which is the big-endian packing
  the Kconfig text describes. The A53 build of yakogl swaps that source for its
  own copy (`YAKOGL_DRV_MBOX_TI_SECURE_PROXY_TAIL_FIX`, `:14-17`).

## 2. Zephyr v4.5.0 and hal_ti: what exists

All **read from source** at the Zephyr and hal_ti commits above.

- `drivers/firmware/tisci/Kconfig:4-10`: `config TISCI`, `default y`,
  `depends on DT_HAS_TI_K2G_SCI_ENABLED`, `select MBOX`. Binding
  `dts/bindings/firmware/ti,k2g-sci.yaml:10-30`: required `reg`,
  `ti,host-id`, `mboxes` and `mbox-names` ("tx" and "rx"); optional
  `ti,is-secure`.
- Transfer path, `drivers/firmware/tisci/tisci.c`: `tisci_do_xfer()` sends
  with `mbox_send_dt()` (`:220`); the response waits on a semaphore that the
  mailbox RX callback gives (`:102-108`, `:133`), with a timeout of
  `max_rx_timeout_ms` (set to 10000 at `:1663`). A
  second request waits on `data_sem` (`:69`). With `is-secure` a 4-byte
  header is added in front of each message (`:195-216`).
- `tisci_init()` registers the RX callback and calls `mbox_set_enabled_dt()`
  on the RX channel (`:1613-1632`).
- The mailbox driver for the secure proxy,
  `drivers/mbox/mbox_ti_secproxy.c`: `secproxy_mailbox_set_enabled()` returns
  `-EINVAL` with "No interrupt configured for channel" when the channel has no
  interrupt (`:327-330`) and otherwise calls `irq_enable()` (`:337`). The
  binding makes `interrupts` and `interrupt-names` required
  (`dts/bindings/mbox/ti,secure-proxy.yaml:14-18`). **inferred**: Zephyr's
  TISCI driver cannot receive a reply on a core whose secure proxy RX thread
  has no interrupt, and neither driver has a polling mode.
- Devicetree support: the only `ti,k2g-sci` node is in
  `dts/vendor/ti/am64x_main.dtsi:15-26` (disabled), with the secure proxy node
  at `:28-34`; the AM64x R5F files enable it and assign its mailbox threads
  (`dts/arm/ti/am64x_r5f0_1.dtsi:25-27`, `am64x_r5f1_1.dtsi:25-27`). The J722S
  R5F files (`dts/arm/ti/j722s_mcu_r5.dtsi`, `j722s_mcu.dtsi`) have no
  `ti,k2g-sci` node. Zephyr has no AM62P devicetree (`dts/arm64/ti/` has
  AM62x and AM62L A53 files only) (read from source: `grep k2g-sci` over
  `dts/`).
- hal_ti (`modules/hal/ti`) holds, in this checkout, only `dts/ti/mspm0`,
  `mspm0`, `simplelink`, `simplelink_lpf3`, `tivaware` and `zephyr/module.yml`;
  a case-insensitive search for "tisci" and "sciclient" finds nothing (read
  from source). So hal_ti does not provide TISCI message definitions or a
  polling client: the message structures are in Zephyr's own
  `drivers/firmware/tisci/tisci.h`.
- The TISCI commands in `tisci.c` cover everything section 1 needs
  (`tisci_cmd_get_device` `:691`, `tisci_cmd_put_device` `:717`,
  `tisci_cmd_dev_is_on` `:780`, `tisci_cmd_get_clock` `:569`,
  `tisci_cmd_put_clock` `:587`, `tisci_cmd_clk_set_parent` `:479`,
  `tisci_cmd_clk_set_freq` `:388`, `tisci_cmd_clk_get_freq` `:418`,
  `tisci_cmd_get_revision` `:1165`).

## 3. What this repository already knows about the DSS state at R5F start

- **observed (2026-11-30)** ([m3-am62p-report.md](m3-am62p-report.md),
  "State before anything was changed"): before the R5F was started, Linux's
  CRTC was active, the DSS second video port was enabled (`CONTROL` read as
  enabled, GO clear), the lite pipeline was enabled on overlay layer 0, and
  `tidss`, `cdns-dsi` and `panel-lvds` were bound. The R5F was started with
  `echo start` through remoteproc, and `tidss` was left bound.
- **observed (2026-11-30)** (same report, "Run" and the scene tables): the R5F
  image's eight scenes ran and `RESULT PASS (8 scenes, ...)` was printed in two
  runs; the photographs passed `camera-check`.
- **read from source**: the remoteproc driver study
  [am62p-r5f-remoteproc-source.md](am62p-r5f-remoteproc-source.md) describes the
  start and stop path of the MCU R5F core; it does not name TISCI host IDs for
  the core. [am62p-dss-sharing-source.md](am62p-dss-sharing-source.md),
  section (b), says that in TI's shared-mode layout the remote core owns the
  global configuration and "tidss skips PM-domain attach and `pm_runtime_enable`",
  and "**not found**: the TISCI host IDs and `ti,sci-dev-id` values for the
  remote core's DSS clock and power requests". It also says TI's documented
  remote core is the DM R5, not the MCU R5F.
- **inferred**: on 2026-11-30 the DSS was powered and clocked by Linux (tidss
  with runtime power management) when the R5F started, because Linux was
  driving the same video port at that time. The report does not record a TISCI
  query, so which firmware devices and clocks were on, and which host held
  them, is **not measured**.
- **not measured**: whether the 2026-11-30 image contained any TISCI call, and
  whether the R5F could reach the secure proxy at all. That image was built
  from yakogl `7468578be43b` (report, "Firmware image"); that commit was not
  read for this study.
- **not measured**: the video-port clock and the D-PHY and DSI clocks as Linux
  left them, and the DSI clock rate the panel needs from an R5F-owned
  configuration. [am62p-dss-sharing-source.md](am62p-dss-sharing-source.md)
  records only that Linux's tidss owns `fck` and the global setup in the
  unshared mode.

## 4. Options

Each option is described by what it needs and what can go wrong. They are not
ranked.

### (a) No TISCI on the R5F: Linux and the DM firmware have set up the DSS

Idea: build the R5F image with no `tisci` phandle in the DSS and DSI nodes, so
that both shims take their "assuming ... already powered and clocked" path.

Needs:

- Nothing new in yakogl for the shims' own logic: both already return 0 at
  `display_am62p_dss_rust.c:284-287` and `dsi_cdns_rust.c:57-60` (read from
  source). This repository's R5F board nodes are already written without the
  phandle ([tests/board/am62p_r5f/README.md](../tests/board/am62p_r5f/README.md),
  item 5).
- The link: the calls after the NULL check are still compiled
  (`display_am62p_dss_rust.c:291-328`, `dsi_cdns_rust.c:64-82`), and with no
  implementation of the nine functions the link needs them removed. Whether
  the compiler folds the `const` NULL (`:429`) is **not measured**
  ([am62p-r5f-yakogl-gap.md](am62p-r5f-yakogl-gap.md), B5). The gap study
  lists a yakogl "no TISCI" build option as one way out. **inferred**: if the
  calls are not folded, a stub or an upstream option is needed; that is yakogl
  code.
- A statement of who powers and clocks the blocks. Today it is the Linux
  tidss and cdns-dsi drivers (section 3, observed 2026-11-30).

Risks:

- The DSS, DSI and D-PHY must still be on and clocked when the R5F uses them.
  If Linux's drivers are unbound, or runtime power management switches the
  devices off, the R5F's register accesses can hang or read zeros.
  **inferred** from the sharing study (tidss uses runtime PM); **not
  measured**.
- The video-port clock stays at what Linux set. The R5F cannot choose a pixel
  clock, so the display timing must match Linux's. The 2026-11-30 session
  used the second video port at the 1024x600 timing Linux had programmed
  (observed 2026-11-30, report, section "Panel"). A different mode on the R5F
  is **not measured**.
- The M3-03 scenes run while Linux still holds the DSS; whether that holds for
  a whole run (no power-off between scenes) is **not measured**. The 2026-11-30
  run had it hold for two runs of eight scenes (observed 2026-11-30).
- A cold start (Linux not running the display, as in a boot from U-Boot into
  the R5F) has nothing to set the clocks. That use is outside the Torizon
  board test, and is **not measured**.
- yakogl's own scene is that the drivers were written for the A53 first; the
  logged warning "assuming DSS already powered and clocked" would show in the
  trace on every start (read from source).

### (b) Zephyr's `ti_sci` driver on a secure proxy thread for the MCU R5F

Idea: use `ti,k2g-sci` and `ti,secure-proxy` (Zephyr v4.5.0,
`drivers/firmware/tisci/`, `drivers/mbox/mbox_ti_secproxy.c`) on the R5F with
a thread pair of the secure proxy assigned to the R5F's TISCI host, and set
`CONFIG_TISCI` so that `YAKOGL_DRV_TISCI_ZEPHYR` (`default y`,
`Kconfig.am62p:30-33`) builds yakogl's existing wrapper.

Needs:

- An AM62P MCU R5F devicetree with the `ti,k2g-sci` node, the secure proxy
  node, the thread numbers and the host ID. Zephyr has none for the AM62P
  (section 2). The TISCI host ID and the thread pair for the MCU R5F are
  now recorded in [am62p-r5f-tisci-board-facts-source.md](am62p-r5f-tisci-board-facts-source.md) (section 1): host 30, RX thread 18, TX thread 19
  (**read from source**, TISCI User Guide; this file's first version, and the
  sharing study, had found none). What the firmware allows host 30 to request
  for the DSS, DSI and D-PHY devices is **not found** in the board
  configuration files that study read.
- An RX interrupt for the thread. Zephyr's driver needs one:
  `mbox_ti_secproxy.c:327-330`, `ti,secure-proxy.yaml:14-18`, the semaphore
  wait at `tisci.c:133` (read from source). yakogl's header says the AM62P
  MCU R5F has none in its VIM (`tisci_poll.h:5-6`; not checked against the
  TRM). The board-facts study found the TISCI User Guide naming
  `MCU_R5FSS0_CORE0/CPU0_INTR_79` as the RX thread 18 interrupt (**read from
  source**); it does not agree with the header, and the TRM's interrupt table
  was not read, so which is right is **not measured**. So this option needs one of: an interrupt route to the R5F that the
  header's author did not find (**not measured**), or a change to Zephyr's
  driver to poll. A change to Zephyr is an upstream change, not an
  application setting (**inferred**).
- Zephyr's tail-byte bug (section 1, `mbox_ti_secproxy.c:243-255`) fixed:
  yakogl's Kconfig does it for `MBOX_TI_SECURE_PROXY`
  (`Kconfig.am62p:14-17`), so the same switch would be needed here. Without
  it the 14-byte clock requests arrive with swapped fields and are NACKed or
  act on the wrong clock (read from the Kconfig help, `:19-28`).
- A thread of the system's own kernel context to run the requests, if the
  RX path is made interrupt-free by some other means ("a secure proxy
  thread"): the driver serialises requests with one semaphore (`tisci.c:69`)
  and sends under a spinlock (`mbox_ti_secproxy.c:211`). **inferred**: any
  caller works as long as it may block.
- The 32-bit build of the wrapper: `tisci_zephyr.c` uses `uint64_t` clock
  arguments and plain `tisci_cmd_*` calls, with nothing 64-bit specific
  (read from source); whether the whole `yakogl_drv_drivers` library builds
  for the R5F is B1 to B4 of the gap study, not this one.

Risks:

- The R5F, Linux and the DM firmware each have their own TISCI host. A
  request for a device or clock another host holds can be refused. yakogl
  already tolerates this for one case, the video-port clock
  (`display_am62p_dss_rust.c:307-322`), and ignores the result of the
  clock-enable and D-PHY clock calls. Whether the firmware's configuration
  lets the MCU R5F's host switch the DSS devices on, change the clock or
  enable the clocks is **not measured**.
- If it can, the R5F's requests act on a DSS Linux is using at the same time.
  Setting the video-port clock (`:305`) with Linux's tidss running could
  change Linux's pixel clock mid-frame. **inferred**.
- The AM62P is not a Zephyr target for TISCI in this release: the only
  `ti,k2g-sci` user is the AM64x (section 2), so none of the node layout is
  tested upstream for this chip (**inferred**).
- The request's reply travels through the shared secure proxy hardware with a
  10 s timeout (`tisci.c:1663`): an R5F stuck on a missing reply
  would stall the display init for that time (**inferred** from the
  semaphore timeout).
- A request that fails leaves the DSS in an unknown clock state, and the
  shims return the error from init for device power-on and VP clock
  failures (`display_am62p_dss_rust.c:292-301`, `:317-321`).

### (c) Implement yakogl's polling TISCI client

Idea: write `drivers/firmware/tisci_poll.c` in yakogl, the file the comments
already name, so that the nine functions work on the MCU R5F without a
secure-proxy interrupt. This is what the header says the design is
(`tisci_poll.h:1-8`).

Needs:

- A secure proxy thread pair and a TISCI host ID for the MCU R5F: host 30,
  threads 18 and 19 ([am62p-r5f-tisci-board-facts-source.md](am62p-r5f-tisci-board-facts-source.md), section 1; **read from
  source**), the same as in (b). `tisci_poll.h:7-8` says the client uses
  "the main secure proxy threads assigned to the host in the TI board
  configuration", and the polling client built in `power-on-devices`
  (`tisci_power_on.c:6-8`: "The polling TISCI client has this built in
  (power-on-devices)"). The devicetree property is not defined in the
  bindings at the pinned commit (read from source: no other `power-on-devices`
  in `driver/`; so a polling client would also define it).
- Code in yakogl: message packing and the nine requests (the formats are
  already in Zephyr's `drivers/firmware/tisci/tisci.h`, which can be used as a
  reference), a send and a poll on the secure proxy thread status, a message
  sequence number, ACK and NACK handling, and a timeout. About the same
  request set as `tisci_zephyr.c`'s eight calls (section 1). Written in
  yakogl, not in this repository: the owner's rule is that no driver code
  goes into this repository
  ([am62p-r5f-yakogl-gap.md](am62p-r5f-yakogl-gap.md), header).
- The secure proxy message layout as Zephyr's driver writes it, with the
  trailing-word byte order the firmware expects: Zephyr's copy has the
  tail bug (section 1), and yakogl's A53 fix is a Kconfig switch on that
  driver, not a separate implementation (`Kconfig.am62p:14-28`). A new
  polling client has to get the tail right itself (read from source: the bug
  and the fix; **not measured** on the R5F).
- Register access with the ordering the R5F needs (B6 of the gap study): a
  polling client reads status registers in a loop; yakogl's MMIO layer for
  non-aarch64 targets has no barriers (`driver/rust/src/mmio.rs:118-141`,
  read by the gap study, not re-read here) (**inferred** for the client).
- The 32-bit and `TISCI` absent Kconfig path: the polling client is built
  "when `TISCI` is absent" (gap study, B5), so a Kconfig symbol and a
  `CMakeLists.txt` entry beside `:378-382` are needed.

Risks:

- It is new code on a protocol with no test on this core in either
  repository (**not measured**). The only test route here is the Verdin
  board, with the R5F started through remoteproc.
- The same firmware-configuration risk as (b): a request can be refused, and
  the refusal can only be seen on the board.
- It carries the same shared-DSS risk as (b): the R5F's clock and power
  requests can disturb Linux's use of the display.
- yakogl must accept and maintain it; the file is not in this repository
  (the owner's rule).
- The reader of the trace sees TISCI failures as LOG_ERR lines and an init
  failure (`display_am62p_dss_rust.c:293`, `:299`), so a failure mode is
  visible, but a stuck poll without a timeout would not be, unless the
  implementation has one (**inferred**).

## 5. What the three options share

- All three need the B1 to B4 changes before the image builds
  ([am62p-r5f-yakogl-gap.md](am62p-r5f-yakogl-gap.md)). Choosing an option
  does not remove them.
- With (a) alone the existing board nodes need no TISCI parts; (b) and (c)
  add a TISCI node, a host ID and a thread assignment to the board
  description. The numbers are now known (host 30, threads 18 and 19:
  [am62p-r5f-tisci-board-facts-source.md](am62p-r5f-tisci-board-facts-source.md), section 1, **read from source**); whether the
  firmware on the board matches the public configuration is **not measured**.
- Linux keeps the DSS in the 2026-11-30 layout (observed 2026-11-30). Any
  option that powers or clocks a block from the R5F is a second owner of that
  block, and the sharing study found no TI-documented MCU R5F owner of the
  display (section 3).
- The bridge needs no TISCI in any option (section 1).

## 5a. What the board facts change (inferred)

All **inferred** from [am62p-r5f-tisci-board-facts-source.md](am62p-r5f-tisci-board-facts-source.md) (its sections 1 and 4);
nothing was run. No option is chosen here.

- (a): not affected.
- (b): easier, because its node's host ID and thread pair now have a source,
  with the AM64x R5F files as the shape. Not easier for the RX interrupt:
  the TISCI document names an interrupt (`CPU0_INTR_79`), and per the
  [secure-proxy interrupt study](am62p-r5f-secproxy-irq-source.md) (**read from
  source**) it found no TI text saying the line is absent, so yakogl's "no
  SEC_PROXY line in its VIM" is wrong as worded (**inferred**) and (b) loses
  its stated objection. What remains is a missing Zephyr AM62P devicetree node.
  That the interrupt fires and that the firmware enables it for host 30 are
  **not measured**.
- (c): easier, because the thread numbers and the secure proxy region bases
  Linux uses are known. The interrupt line exists for RX thread 18 (see the
  correction in the header; **inferred**), so polling is a choice rather than a
  need; TI marks the virtual interrupt "Reserved by System Firmware" and TX
  thread 19 has none.
- (b) and (c) alike: the open question moves to permissions. The firmware
  shares the DSS with Linux (host 12), and no configuration file read says
  whether host 30 may switch or clock the DSS devices; only a board query can
  show it. Whether the R5F sees the secure proxy regions at Linux's addresses
  is **not measured**.

## 6. Open facts that would settle the choice

None of these is measured or read here; each is a question for the owner or
a later source study or board item.

1. What host 30 (threads 18 and 19, [am62p-r5f-tisci-board-facts-source.md](am62p-r5f-tisci-board-facts-source.md); **read from source**) may
   request (device power, clock set, clock enable) for the DSS, DSI and
   D-PHY devices.
2. Whether the secure proxy RX interrupt works on the board. The
   [secure-proxy interrupt study](am62p-r5f-secproxy-irq-source.md) settled
   that TI names `CPU0_INTR_79` for RX thread 18 and found no text saying the
   line is absent (**read from source**; yakogl's header is wrong as worded,
   **inferred**). Still **not measured**: the TRM's VIM trigger type for input
   79 (TRM not read), that the interrupt fires on the board, and that the
   firmware has it enabled for host 30.
3. What the DSS, DSI, D-PHY and I2C devices' power state and clock rates are
   while Linux runs the display (a read of the firmware's device state, for
   example through a TISCI query from Linux, was not done).
4. Whether the display must work with Linux not running the display (a
   cold start), which only (b) and (c) can serve.

No decision is taken here.

## Recheck (2026-12-12, yakogl c5df3a1ad61996a9bce0d0a86a11d20bb71950ff)

The yakogl lines cited above were checked again at the head of yakogl `main`,
`c5df3a1ad61996a9bce0d0a86a11d20bb71950ff` (81 commits after
`cff840fa56bc`). Earlier text is not rewritten; line numbers above stay as
they were at `cff840fa56bc`.

**read from source** (`git log cff840fa56bc..HEAD` and `git diff` on each path):

- Unchanged, no commit touches them, so every line cited for them still
  holds:
  - `driver/include/yakogl_drv/tisci_poll.h` (`:1-8`, `:21-35`, `:24`);
  - `driver/lib/tisci_zephyr/tisci_zephyr.c` (`:8`, `:46-54` and the call
    table);
  - `driver/drivers/firmware/tisci_power_on.c` (`:5-15`, `:41`);
  - `driver/zephyr/Kconfig.am62p` (`:14-28`, `:30-37`, `:43`);
  - `driver/drivers/display/display_am62p_dss_rust.c` and
    `driver/drivers/mipi_dsi/dsi_cdns_rust.c`;
  - `driver/dts/bindings/firmware/yakogl,tisci-power-on.yaml`.
- Changed: `driver/zephyr/CMakeLists.txt`, one commit (`3143b1387`,
  2026-12-11, an STM32MP2 probe feature list). It adds six lines before the
  TISCI block, so the cited `:378-382` is now `:384-388`. The block's text is
  the same (`if(CONFIG_YAKOGL_DRV_TISCI_ZEPHYR)` with `tisci_zephyr.c` and,
  under `CONFIG_YAKOGL_DRV_TISCI_POWER_ON`, `tisci_power_on.c`).
- `driver/drivers/firmware/` still holds only `tisci_power_on.c`; there is
  still no `tisci_poll.c`, and no Kconfig symbol for a polling client or a
  "no TISCI" build exists in `driver/zephyr/Kconfig.am62p`.
- The Zephyr and hal_ti lines cited in sections 1, 2 and 4
  (`mbox_ti_secproxy.c`, `tisci.c`, `drivers/firmware/tisci/Kconfig`,
  `ti,secure-proxy.yaml`) are not in yakogl; they were read at Zephyr v4.5.0
  and are not part of this recheck.

**inferred**: no option is provided upstream. Option (c), a polling client,
is still only named in comments (`tisci_poll.h`, `tisci_zephyr.c:8`); the
files that would carry option (a) or (b) are unchanged. The open facts of
section 6 are neither answered nor made easier by these 81 commits. No
option is chosen here.
