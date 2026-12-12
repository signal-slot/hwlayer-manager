# TISCI board facts for the AM62P MCU R5F: source study

Source study, 2026-12-12. It supplies the facts that
[am62p-r5f-tisci-options-source.md](am62p-r5f-tisci-options-source.md) lists as
missing (its section 6, items 1 and 2): the TISCI host ID of the MCU Cortex-R5F
of the AM62P, its secure-proxy threads, and what the public board
configuration says about it. **This file chooses no option.** Section 4 says
which options the facts allow or rule out; that part is **inferred** and the
decision is the owner's. No board was used, no file of yakogl or Zephyr was
changed, and nothing was built.

## Tags and pins (2026-12-12)

- **read from source**: read in the document, file and line named, at the pin
  named here. TI documents have no commit; they are the "latest" TISCI User
  Guide at the date above (page footer: TISCI 12.02.03, copyright 2016-2026),
  and a later release can differ.
- **inferred**: a conclusion from the above, not checked on a device.
- **not found**: looked for in the places named, not there.
- **not measured**: no source here and no observation covers it. This file has
  no observation (no *observed* line): nothing was run.

Pins:

- TISCI User Guide, AM62PX chapters, under
  <https://software-dl.ti.com/tisci/esd/latest/5_soc_doc/am62px/> (pages
  `hosts.html`, `sec_proxy.html`, `processors.html`, `devices.html`).
- U-Boot (mainline) commit `496cb67596cf83a0c75a9ccf138c6fb4069c730f`, files
  under `board/ti/am62px/`
  (<https://github.com/u-boot/u-boot/tree/496cb67596cf83a0c75a9ccf138c6fb4069c730f/board/ti/am62px>).
- Linux (mainline) commit `c7e6e95444f8ce006354c276220cbcf1948d086a`, files
  under `arch/arm64/boot/dts/ti/`
  (<https://github.com/torvalds/linux/tree/c7e6e95444f8ce006354c276220cbcf1948d086a/arch/arm64/boot/dts/ti>).
- Toradex U-Boot, branch `toradex_ti-u-boot-2024.04`, commit
  `3eafd228d8e0c958a7aa166bb171b57db5fe43cd`, files under
  `board/toradex/verdin-am62p/`
  (<https://git.toradex.com/cgit/u-boot-toradex.git/tree/board/toradex/verdin-am62p?id=3eafd228d8e0c958a7aa166bb171b57db5fe43cd>).
- Zephyr tag v4.5.0, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`
  (<https://github.com/zephyrproject-rtos/zephyr/tree/41d10b59730406bbab4ca9f1fbbe9e96aafb4966>),
  read from the checkout at the Zephyr workspace; hal_ti is the checkout at
  commit `53c80140dd69905cc5e034f637eff9c66b2f9654`.

In the tables below, "TISCI hosts" is the page `hosts.html`, "TISCI sproxy" is
`sec_proxy.html`, "TISCI proc" is `processors.html`, "TISCI dev" is
`devices.html`, all under the AM62PX path above.

## 1. The facts

| Fact | Value | Source | Tag |
|---|---|---|---|
| TISCI host ID of the MCU R5F | **30**, host name `MCU_0_R5_0`, security status Non Secure, "MCU R5" | TISCI hosts, table "Enumeration of Host IDs" | read from source |
| Host IDs of the other hosts (for contrast) | A53_2 = 12 (non secure, the one Linux uses), WKUP_0_R5_0 = 35 (secure, boot), WKUP_0_R5_1 = 36 (non secure), DM = 254, TIFS = 0, A53_0 = 10, A53_1 = 11, A53_3 = 13, A53_4 = 14 | TISCI hosts, same table | read from source |
| Linux's own TISCI host ID | 12 (`ti,host-id = <12>`), with `mboxes = <&secure_proxy_main 12>, <&secure_proxy_main 13>` and `mbox-names = "rx", "tx"` | Linux `k3-am62p-j722s-common-main.dtsi:214-221` | read from source |
| Secure proxy that carries the MCU R5F's threads | `DMASS0_SEC_PROXY_0`, ID 0 (the other, `SA3_SS0_SEC_PROXY_0`, ID 1, carries only the HSM threads) | TISCI sproxy, tables "Enumeration of Secure Proxies" and "Thread Allocation per Secure Proxy" | read from source |
| RX thread (firmware to the R5F, "response") | **thread 18**, direction read, 6 messages, host `MCU_0_R5_0` | TISCI sproxy, DMASS0_SEC_PROXY_0 table | read from source |
| TX thread (R5F to the firmware, "low_priority") | **thread 19**, direction write, 5 messages, host `MCU_0_R5_0` | TISCI sproxy, same table | read from source |
| Interrupt of the RX thread, as named by TI | "threshold" and "error" interrupt both `MCU_R5FSS0_CORE0/CPU0_INTR_79` (input 79 of the core named "CPU0" of the MCU R5F subsystem). The TX thread has "N/A" | TISCI sproxy, row for thread 18 | read from source |
| What the number 79 is in the R5F's interrupt controller (VIM) and how it is wired | not decoded here: the AM62P TRM's interrupt table was not read | the TISCI page names only the input; the TRM is a PDF not read | not found. 2026-12-12: [am62p-r5f-secproxy-irq-source.md](am62p-r5f-secproxy-irq-source.md) found that yakogl's claim of no SEC_PROXY line is contradicted by TISCI and TI sources, and that one line is marked 'Reserved by System Firmware' (tags are kept in that study) |
| A response-only thread of the DM for the same host | thread 63, direction write, 6 messages, "DM nonsec_MCU_0_R5_0_response_tx" (the DM's own channel back to the host; not one of the R5F's two threads) | TISCI sproxy, same table | read from source |
| The pattern matches Linux's host | A53_2 (host 12): thread 12 read (response) and thread 13 write (low_priority), the same pair Linux names as `rx`/`tx` | TISCI sproxy (rows 12, 13); Linux `k3-am62p-j722s-common-main.dtsi:214-221` | read from source |
| Rule that ties host to thread | the secure proxy channel of a message must match the host ID in it, "only the HostID listed in the Host Name column can use the Secure Proxy channel associated with it" | TISCI hosts, Introduction | read from source |
| Secure proxy register regions Linux uses | `target_data` 0x4d000000, `rt` 0x4a600000, `scfg` 0x4a400000 (each 0x80000 long), node `secure_proxy_main`, and the Linux RX interrupt for host 12 is GIC SPI 34 | Linux `k3-am62p-j722s-common-main.dtsi:90-100` | read from source |
| The same regions in Zephyr's AM64x file (another SoC, for shape only) | `target_data` 0x4d000000, `rt` 0x4a600000, `scfg` 0x4a400000, the same bases and sizes as the AM62P in Linux; for the AM64x R5F `dmsc` gets `ti,host-id = <38>`, `mboxes = <&secure_proxy_main 6>, <&secure_proxy_main 7>` and two VIM interrupts | Zephyr `dts/vendor/ti/am64x_main.dtsi:28-34`, `dts/arm/ti/am64x_r5f0_1.dtsi:25-35` | read from source |
| TISCI processor ID of the MCU R5F | 0x03 `MCU_R5FSS0_CORE0` (not a host ID) | TISCI proc, table "Enumeration of Processor IDs"; Linux `k3-am62p-j722s-common-mcu.dtsi:202` (`ti,sci-proc-ids = <0x03 0xff>`) | read from source |
| Linux's device ID of the MCU R5F core and cluster | `ti,sci-dev-id = <9>`; cluster power domain `<&k3_pds 7 ...>` | Linux `k3-am62p-j722s-common-mcu.dtsi:193-201` | read from source |
| The MCU R5F's mailbox to Linux (not TISCI) | `mboxes = <&mailbox0_cluster1 &mbox_mcu_r5_0>` with `ti,mbox-rx = <0 0 0>`, `ti,mbox-tx = <1 0 0>`; enabled by `k3-am62p-ti-ipc-firmware.dtsi`, which the Verdin dtsi includes (`k3-am62p-verdin.dtsi:1464`) | Linux `k3-am62p-ti-ipc-firmware.dtsi:31-37,59-68` | read from source |
| Device IDs yakogl uses by default | 231 `DSS_DSI0`, 232 `DSS1`, 238 `DPHY_TX0`, 244 `OLDI1_VD` | TISCI dev, device table (the yakogl values are those quoted in [am62p-r5f-tisci-options-source.md](am62p-r5f-tisci-options-source.md), section 1) | read from source |
| Host entry for host 30 in the resource management board configuration | present: a `host_cfg` entry for host 30 with `allowed_atype: 0x2A` etc. (the same values as hosts 12 and 36), and `resasg_entries` for host 30: type 192 resources 34 to 35, type 320 resources 4 to 7, and further entries (types 1676-1679, 1695-1698, 1802, 1805, 1936, 1937, 1942, 1943, 1955, 1956, 1961, 1962, 1964: 21 entries of 139 in total) | U-Boot `board/ti/am62px/rm-cfg.yaml:26-33` (host_cfg), `:259-262`, `:283-287` and the other entries with `host_id: 30` | read from source |
| What those resource entries are | the types are resource assignment types (interrupt routers, DMA channels, rings and similar). The numeric types were not decoded to names here | U-Boot `rm-cfg.yaml`; TISCI `resasg_types.html` has the name table | not found (not decoded) |
| Device and clock permissions for host 30 (may it switch DSS1, DSS_DSI0, DPHY_TX0, set a clock) | no entry in `rm-cfg.yaml`, `tifs-rm-cfg.yaml`, `board-cfg.yaml` or `sec-cfg.yaml` names a device or a clock for any host. The TISCI "device" message only defines an exclusive-claim flag: a second host's request fails if another host holds the device exclusively | U-Boot `board/ti/am62px/*.yaml`; TISCI message docs, "Set Device State", flag `TISCI_MSG_FLAG_DEVICE_EXCLUSIVE` (`2_tisci_msgs/pm/devices.html`) | not found for a per-host allow list; read from source for the exclusive flag |
| Secure-host and processor control section of the security board configuration | `sec-cfg.yaml` has a `processor_acl_list` and a `host_hierarchy` table; every row read is zero (`processor_id: 0`, `proc_access_master: 0`, `host_id: 0`, `supervisor_host_id: 0`), so no entry names the MCU R5F host | U-Boot `board/ti/am62px/sec-cfg.yaml:12-190` | read from source |
| Main-domain secure proxy enabled in the board configuration | `disable_main_nav_secure_proxy: 0`, `main_isolation_enable: 0x5A` and `main_isolation_hostid: 0x2` | U-Boot `board/ti/am62px/board-cfg.yaml` (control and secproxy sections) | read from source |

Reading the table:

- **inferred**: the pair (host 30, rx thread 18, tx thread 19) is fixed by
  the firmware's thread table. The firmware accepts a message only on the
  channel of the host named in it, so any TISCI client of the MCU R5F has to
  use exactly these.
- **inferred**: Linux does not use threads 18 and 19. Its A53 host uses
  12 and 13 (Linux dts above), so there is no thread clash between Linux and
  an R5F client.
- `ti,sci-proc-ids = <0x03 0xff>` in Linux is how *Linux* boots the core
  through the firmware; that request goes out under host 12. It says
  nothing about what host 30 may ask for.

## 2. Where it was looked for, and what is not there

- **TI TISCI User Guide, AM62PX**: host table, secure proxy thread table,
  processor table and device table were read. The TISCI pages for the board
  configuration describe the structure of the configuration (chapter 3), not
  the Verdin's values. The MCU R5F's host has **no** device or clock rule in
  anything read (see the row above).
- **U-Boot `board/ti/am62px/`** (`rm-cfg.yaml`, `tifs-rm-cfg.yaml`,
  `sec-cfg.yaml`, `board-cfg.yaml`, read from source): host 30 appears in the
  resource assignment lists. `tifs-rm-cfg.yaml` has the same host entries
  (`host_id: 30` at lines 27, 272, 296 and later). There is no per-host list of
  allowed devices or clocks. **not found**: a table that grants the MCU R5F the
  DSS devices.
- **Linux `k3-am62p-*.dtsi`**: no node has `ti,sci-host-id` (that property
  does not exist in these files; the property of the TISCI node is
  `ti,host-id`, read from source at `...-common-main.dtsi:216`). The R5F core
  node has `ti,sci-dev-id` and `ti,sci-proc-ids` but **no** `mboxes` pointing at
  a secure proxy: its `mboxes` is the mailbox to Linux
  (`k3-am62p-ti-ipc-firmware.dtsi:64`). So Linux's device tree does not record
  host 30 or threads 18 and 19; they come from the TISCI documents.
- **Zephyr v4.5.0** (`dts/arm/ti`, `dts/vendor/ti`, `drivers/firmware/tisci`,
  read from source): there is no AM62P devicetree, and no node with host
  ID 30 or thread numbers 18 and 19 (`grep` for `k2g-sci` over `dts/` hits only
  `am64x_main.dtsi` and the AM64x R5F files). The AM64x R5F files show the
  shape a node would take: `ti,host-id`, two `mboxes` entries (the second is the
  firmware's transmit thread), and two edge interrupts of the VIM for the
  secure proxy (`am64x_r5f0_1.dtsi:25-35`). The AM64x file gives its R5F RX
  threads as interrupts. That does not carry over to the AM62P by itself.
- **hal_ti** (checkout above): holds only `mspm0`, `simplelink`,
  `simplelink_lpf3`, `tivaware` and the module file. **not found**: any TISCI,
  sciclient or secure proxy material (case-insensitive search).
- **yakogl**: not read again; its claims are those quoted in
  [am62p-r5f-tisci-options-source.md](am62p-r5f-tisci-options-source.md).

## 3. Can the Torizon BSP's board configuration be read from source only?

- **read from source**: yes for the inputs. Toradex keeps the board
  configuration of the Verdin AM62P as four YAML files in its U-Boot branch
  `toradex_ti-u-boot-2024.04`, directory `board/toradex/verdin-am62p/`:
  `board-cfg.yaml`, `pm-cfg.yaml`, `rm-cfg.yaml`, `sec-cfg.yaml`. The R5 SPL
  target is `configs/verdin-am62p_r5_defconfig` (`TARGET_VERDIN_AM62P_R5`,
  `K3_LOAD_SYSFW`).
- **read from source**: Toradex's `rm-cfg.yaml`, `sec-cfg.yaml` and
  `board-cfg.yaml` equal TI's `board/ti/am62px/` files read above, except that
  one resource count in `rm-cfg.yaml` is 626 in the Toradex file and 625 in
  the mainline file, at the entry that starts at resource 909 of type 1805 (the
  entry for host 30 is the line before, and is the same: start 781, 128
  resources). So the host 30 entries above are the same in the Toradex file.
  `pm-cfg.yaml` has 12 lines and was not interpreted.
- **not measured**: that the firmware on the Torizon board was built from
  these files. The BSP build recipe (the Yocto layer that makes `tiboot3.bin`
  and `tispl.bin`) was **not found** in what was read, and neither the
  binary's configuration blob nor the firmware's answer was read from the
  board. The firmware release also decides the behaviour (the TISCI guide is
  version 12.02.03; the firmware on the board is **not measured**).
- **inferred**: the configuration can be read from source only, up to the
  point that the binary matches; the one thing the files do not give is
  per-host device and clock permission (section 2), so a source-only reading
  cannot say whether host 30 may power the DSS.

## 4. What the facts allow or rule out (inferred)

All of this is **inferred**; nothing was run. The options are those of
[am62p-r5f-tisci-options-source.md](am62p-r5f-tisci-options-source.md),
section 4. No choice is made here.

- **(a) no TISCI on the R5F.** Not affected by the new facts. Neither allowed
  nor ruled out further: the facts say nothing about whether Linux keeps the
  DSS on, which is what (a) depends on.
- **(b) Zephyr's `ti_sci` driver on the R5F.** The host ID and thread pair
  that its node needs are now known (host 30, threads 18 and 19, in the order
  rx 18, tx 19 following Linux's `rx`, `tx` order), so the first "Needs" item
  of (b) has a source, with the AM64x R5F files as the pattern for the node.
  The second item (an RX interrupt) is **not ruled out**: the TISCI document
  names an R5F interrupt for thread 18 (`CPU0_INTR_79`). 2026-12-12:
  [am62p-r5f-secproxy-irq-source.md](am62p-r5f-secproxy-irq-source.md) found
  that yakogl's statement that the R5F has "no SEC_PROXY line in its VIM"
  (`tisci_poll.h:5-6`) is contradicted by TISCI and TI sources, and that one
  line is marked 'Reserved by System Firmware' (**inferred**, tags are kept in
  that study). The TRM VIM table's trigger type for input 79 and whether the
  interrupt fires on the board are **not measured**. If the interrupt is
  used, (b) also needs a Zephyr AM62P devicetree (none exists in v4.5.0) and
  the tail-byte fix in the options
  study. It is not ruled out and not shown to work.
- **(c) yakogl's own polling client.** The thread numbers it needs are now
  known, and the proxy region bases are public (section 1). It is **allowed**
  in the sense that no fact found makes it impossible. Open: whether the
  R5F sees those regions at the same addresses as Linux (not read), and
  whether firmware grants host 30 the DSS devices (below). The header's
  reason for polling (no interrupt) is contradicted by the
  [secure-proxy interrupt study](am62p-r5f-secproxy-irq-source.md) (line
  found in TISCI and TI sources; not measured on the board); polling is then
  a choice and no longer a need.
- **For (b) and (c) alike: a gap remains.** Nothing read says whether host 30
  may switch DSS1 (232), DSS_DSI0 (231), DPHY_TX0 (238) or OLDI1_VD (244) on,
  or set their clocks. The board configuration files have no such list; the
  only visible rule is the exclusive-claim flag of the TISCI device
  message. If Linux holds a device exclusively, host 30's request fails; if
  not, its request can succeed and acts on a device Linux is also using. That
  stays **not measured**, and is the question that only the board can answer
  (a TISCI device-state query from the R5F, or a read of the firmware's
  device state).
- **What the facts do not do:** they do not rule out any of the three
  options. They remove the "host ID and threads unknown" objection from (b)
  and (c) and move the open questions to the interrupt line and to host 30's
  permissions.

## 5. Not found / not measured, in one list

1. The AM62P TRM VIM table's trigger type for input 79, and whether the
   interrupt fires on the board (the line itself was found in TISCI and TI
   sources: [am62p-r5f-secproxy-irq-source.md](am62p-r5f-secproxy-irq-source.md)).
2. The R5F's address map for the secure proxy regions (same bus address as
   Linux, or another).
3. Per-host permission to switch the DSS, DSI, D-PHY and OLDI devices, and to
   set clocks, in the board configuration.
4. The decoded names of the resource types of host 30's `rm-cfg.yaml` entries.
5. The BSP recipe that links the Toradex YAML files to the firmware image on
   the board, the firmware image's own version, and the configuration the
   board actually runs.
6. yakogl's header claim ("no SEC_PROXY line in its VIM"): settled as far as
   sources go, 2026-12-12: contradicted by TISCI and TI sources, see
   [am62p-r5f-secproxy-irq-source.md](am62p-r5f-secproxy-irq-source.md). Its
   board behaviour stays not measured (item 1).
