# i.MX95 Messaging Units on the M7 path: SCMI, rpmsg and Linux's own SCMI channel

Date of reads: 2026-11-29. Nothing here was observed on a board; this note
needs no board access and records no board value.

Tags: **read from source** (content seen at the pin below) and **inferred**
(my deduction from sources, not seen anywhere). Nothing is **observed** here.
Where a line number is given it was counted from the text as read; where a
fetch did not give reliable line numbers the entry says "not numbered" and
names the symbol or text instead.

This note answers one question: which Messaging Unit (MU) instance serves
which channel, for the three channels that matter to the M7 display work.
Facts already recorded elsewhere are linked, not repeated:

- Zephyr's SCMI client, its protocols and error mapping:
  [imx95-m7-scmi.md](imx95-m7-scmi.md) (transport table at "Transport").
- The rpmsg log path, the resource table and the Linux carve-outs:
  [imx95-m7-rpmsg-log.md](imx95-m7-rpmsg-log.md).
- What Linux shows userspace about the SM, and which SM permission applies to
  `imx_rproc`: [imx95-sm-linux-interfaces.md](imx95-sm-linux-interfaces.md).
- The SM logical-machine assignment of display resources:
  [imx95-sm-display-lm.md](imx95-sm-display-lm.md); the Toradex SM
  configuration state: [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md).

## 1. Pins

| Tree | Pin | Used for |
|---|---|---|
| NXP imx-sm, <https://github.com/nxp-imx/imx-sm> | commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` (tag `rel_imx_sm_2025q3` = `lf-6.6.52-2.2.2`, the pin of [imx95-sm-display-lm.md](imx95-sm-display-lm.md)) | `configs/mx95evk.cfg`, `sm/rpc/mb_mu/mb_mu.c`, `sm/rpc/mb_mu/mb_mu_config.h`, `devices/MIMX95/MIMX95_MU.h`, `devices/MIMX95/MIMX95_COMMON.h`, `devices/MIMX95/sm/dev_sm_handlers.c` |
| NXP kernel, <https://github.com/nxp-imx/linux-imx> | commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (tag `lf-6.6.52-2.2.2`) | `arch/arm64/boot/dts/freescale/imx95.dtsi`, `drivers/remoteproc/imx_rproc.c`, `drivers/mailbox/imx-mailbox.c` |
| Toradex kernel, <https://git.toradex.com/linux-toradex.git> | commit `8ad2b7ff6b5666b25b1b43819c83b9ae3930b8df` (branch `toradex_6.6-2.2.x-imx`), as pinned by [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) | `imx95-verdin.dtsi` facts quoted from that note only. `imx95.dtsi` of the 7.8.0 kernel tree (`64f85d65`, section 3.3) was read for `mu7` on 2026-12-08, **read from source**; the tree named in this row is a different commit |
| Toradex kernel (second pin), <https://git.toradex.com/linux-toradex.git> | commit `64f85d65c112c45ceb6c7e0566885afc62b1a551` (branch `toradex_6.6-2.2.x-imx`, 6.6.157; read 2026-12-07, recorded in [imx95-m7-rpmsg-log.md](imx95-m7-rpmsg-log.md) section 0) | `drivers/remoteproc/imx_rproc.c`, `drivers/mailbox/imx-mailbox.c` only; that it is the running 6.6.157-7.8.0 kernel is inferred |
| Zephyr, <https://github.com/zephyrproject-rtos/zephyr> | tag `v4.5.0` = commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`, the `ZEPHYR_TAG` that `scripts/prepare-zephyr.sh` fetches (checked in the local workspace checkout: its `HEAD` is that commit and `VERSION` has `PATCHLEVEL = 0`) | `dts/arm/nxp/imx/nxp_imx95_m7.dtsi`, `drivers/mbox/mbox_nxp_imx_mu.c`, `drivers/ipm/ipm_mbox.c`, `drivers/ipm/ipm_imx.c`, `drivers/firmware/scmi/mailbox.c`, `samples/subsys/ipc/openamp_rsc_table/**`, `dts/bindings/mbox/nxp,mbox-imx-mu.yaml` |

Limits that apply to every statement:

- The imx-sm and NXP-kernel pins are NXP's `lf-6.6.52-2.2.2`. The board runs
  Toradex's 6.6.157-7.8.0 kernel and an SM that reports firmware version
  0x23e (observed 2026-11-27, see
  [imx95-sm-linux-interfaces.md](imx95-sm-linux-interfaces.md) section 1).
  That either matches these pins is **inferred** and unchecked.
- The SM facts come from NXP's **EVK** configuration `mx95evk.cfg`. No Verdin
  `.cfg` was read ([imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)), so
  every statement that the Verdin uses the same MU assignment is **inferred**.
- The imx-sm fetch gave no line numbers for the long headers; `.cfg` lines are
  quoted by text. The fetched `.cfg` was counted twice by hand and the two
  counts differ by one line, so `.cfg` line numbers are not given.
- imx-sm, `imx95.dtsi` and `imx_rproc.c`/`imx-mailbox.c` (NXP pin) were read
  through a web fetch. The Toradex `imx_rproc.c` and `imx-mailbox.c` were
  read later (2026-12-07, pin `64f85d65`, recorded in
  [imx95-m7-rpmsg-log.md](imx95-m7-rpmsg-log.md) section 0). For `imx95.dtsi` only the first part (up to the `lpspi8` node,
  which includes the `sram0`, `firmware/scmi`, `mu7` and `mu8` nodes) came
  back verbatim; the `mu1`..`mu6` entries in section 3 come from a model
  summary of the remainder and are marked.

## 2. The model: one MU = an A side and a B side

**read from source** (imx-sm `MIMX95_MU.h`, `mb_mu.c`, `mx95evk.cfg`):

- Each MU instance has two register windows, an `_A` and a `_B` side. For the
  SCMI MUs the SM always uses the `_B` side (`MUn_B OWNER`, `MUn_A TEST_MU` in
  the SM's own LM0 for MU1..MU6) and the agent's core uses the `_A` side.
  `MAILBOX type=mu, mu=N` indexes `MU_BASE_PTRS`, ordered
  `MU1_A, MU1_B, MU2_A, MU2_B, ...`, so `mu=9` is `MU5_B`, `mu=1` is `MU1_B`
  and `mu=3` is `MU2_B`.
- The MU's register facts the sources give (SM's view): `MU1_A`/`MU1_B`
  `0x44220000`/`0x44230000`; `MU2_A`/`MU2_B` `0x445B0000`/`0x445C0000`;
  `MU5_A`/`MU5_B` `0x44610000`/`0x44620000`; `MU7_A`/`MU7_B`
  `0x42430000`/`0x42440000`; `MU8_A`/`MU8_B` `0x42730000`/`0x42740000`
  (`MIMX95_MU.h`, macros `AON__MUI_A1__MUA_BASE` ... `WAKEUP__MUI_A8__MUB_BASE`,
  not numbered).
- A transport channel is a **GenInt doorbell plus shared memory**: the sender
  fills a buffer and writes `GenInt0 << db` (`MU_TriggerInterrupts`,
  `mb_mu.c`, not numbered). The SM takes the shared buffer from the MU's own
  SRAM: when the config sets no `sma`, `sma = MU base + 0x1000`, plus
  `db * SM_MB_MU_BUF_SIZE` (`0x80`) per doorbell (`mb_mu.c`, `mb_mu_config.h`).
  The SM's `MB_MU_Handler(mb)` then dispatches `RPC_SMT_Dispatch` for the
  transport `SM_XPORT_SMT` (`dev_sm_handlers.c`, not numbered).
- The rpmsg-style channels are not SM transports: they are plain MU use
  between Linux and the M7 (section 4) and the SM is not on that path
  (**inferred**: nothing in `mx95evk.cfg` names an SM channel for them; the
  SM only lists the M7's `MU7_B` as an M7 resource).

## 3. Which MU serves which channel

### 3.1 Summary

| Channel | MU instance and sides | Doorbell / data channel | M7-side IRQ | Tag |
|---|---|---|---|---|
| M7 to SM (SCMI) | `MU5`: M7 on `MU5_A`, SM on `MU5_B` | M7 `SCMI_AGENT0 "M7"`, `db=0` a2p, `db=1` p2a_notify, `db=2` p2a_priority; Zephyr uses only channel 0 | 205 (Zephyr `mu5` node) | read from source (inferred for the Verdin) |
| Linux to M7 (rpmsg/imx_rproc) | `MU7`: Linux on `MU7_A`, M7 on `MU7_B` | Linux DT `&mu7 0 1` (tx), `&mu7 1 1` (rx), `&mu7 3 1` (rxdb); Zephyr `<&mu7 1>` for both | 207 (Zephyr `mu7` node) | read from source; pairing inferred |
| Linux to SM (SCMI) | `MU2`: Linux (AP-NS) on `MU2_A`, SM on `MU2_B` | `SCMI_AGENT2 "AP-NS"`, `db=0` a2p, `db=1` p2a_notify; Linux DT `<&mu2 5 0>, <&mu2 3 0>, <&mu2 3 1>, <&mu2 5 1>` | not an M7 IRQ (Linux GIC SPI 226 for `MU2_A`) | read from source (inferred for the Verdin) |

The four instances the SM config gives the M7 LM are `MU5_A`, `MU7_B`,
`MU8_B` and `MU_ELE5`; the M7 uses two of them in Zephyr's DT (`mu5`, `mu7`).

### 3.2 M7 to SM (SCMI)

- **Config, read from source** (imx-sm `configs/mx95evk.cfg`, LM1 `M7`,
  `SCMI_AGENT0 name="M7"`): `MAILBOX type=mu, mu=9, test=8, priority=high`,
  with three channels: `db=0 ... type=a2p`, `db=1 ... type=p2a_notify,
  notify=24`, `db=2 ... type=p2a_priority`, all `xport=smt, check=crc32,
  rpc=scmi`. `mu=9` is `MU5_B` (the SM's side) and `test=8` is `MU5_A`.
  The M7 LM lists `MU5_A`, `MU7_B`, `MU8_B` and `MU_ELE5` as `OWNER`
  resources (these four lines are cited in
  [imx95-sm-display-lm.md](imx95-sm-display-lm.md) section 2 at
  imx-sm@af1e3702 lines 397-400).
- **Shared memory, read from source and derived**: with no `sma` in the
  config, the SM's rule gives buffers at `MU5_B` base `+ 0x1000 + db * 0x80`.
  Zephyr's M7 DT puts its SCMI shared memory at `0x44611000`, size `0x80`
  (`nxp_imx95_m7.dtsi:67-70`), which is `MU5_A` base `+ 0x1000`, the same MU
  SRAM seen through the A window. That the A and B windows alias one SRAM is
  **inferred** from the two addresses differing by exactly the A/B stride
  (`0x10000`) and from the SM's use of base `+ 0x1000`; it is the only reading
  under which Zephyr's default works against this SM.
- **Zephyr node, read from source** (v4.5.0): `scmi` has
  `mboxes = <&mu5 0>; mbox-names = "tx";`
  (`nxp_imx95_m7.dtsi:74-79`); `mu5: mailbox@44610000`,
  `compatible = "nxp,mbox-imx-mu"`, `interrupts = <205 0>`, enabled by default
  (`:869-874`). Only channel 0 is wired. `db=1` (p2a_notify) and `db=2`
  (p2a_priority) have no `rx` entry, and `scmi_mbox_setup_chan` returns
  `-ENOTSUP` ("RX channel not defined") for an RX channel without one
  (`drivers/firmware/scmi/mailbox.c:101-109`). So SM notifications to the M7
  agent are not received by this DT (read from source); the SM still sends them
  if the M7 subscribes, which Zephyr's protocols at this pin do not do
  (**inferred**; see [imx95-m7-scmi.md](imx95-m7-scmi.md)).
- **Reply path, read from source and inferred**: with no `tx_reply` mbox, the
  reply callback is registered on the same `tx` channel
  (`mailbox.c:101-102,111`); the driver turns channel 0 into `GenInt0` on
  send and into the callback on a `GenInt0` interrupt (`mbox_nxp_imx_mu.c:
  37-39,60-70,198-207`). The SM rings its own doorbell with the same
  `GenInt0 << db` rule, so the reply to `db=0` arrives as `GenInt0` on
  `MU5_A` (**inferred**; the SM's reply code was not read beyond
  `MU_TriggerInterrupts`).
- **Interrupt, read from source**: 205 in Zephyr's M7 DT. The SM's M33 header
  names the same number for the same side (`MU5_A_IRQn = 205`,
  `MIMX95_COMMON.h`, not numbered). Whether the M7's NVIC numbering equals
  the M33's header numbering in general is **inferred**; the Zephyr DT is the
  authority for the M7 and gives 205 and 207, which both match.
- **CRC**: the SM config sets `check=crc32` on all three M7 channels; Zephyr
  has an NXP shmem hook for it (`drivers/firmware/scmi/nxp/shmem.c`, in
  [imx95-m7-scmi.md](imx95-m7-scmi.md)). Whether the hook is selected for the
  Verdin board build is not read here.

### 3.3 Linux to M7 (imx_rproc and rpmsg)

- **Linux DT, read from source** (Toradex tree, as recorded in
  [imx95-verdin-bsp-src.md](imx95-verdin-bsp-src.md) section 3.1,
  `imx95-verdin.dtsi:44-53`): `cm7: remoteproc-cm7`,
  `compatible = "fsl,imx95-cm7"`, `mbox-names = "tx", "rx", "rxdb"`,
  `mboxes = <&mu7 0 1 &mu7 1 1 &mu7 3 1>`; `&mu7` is `status = "okay"`.
  The `mu7` node itself is **read from source** in the Toradex tree
  (`git.toradex.com/linux-toradex.git` at
  `64f85d65c112c45ceb6c7e0566885afc62b1a551`, `@TDX` as in
  [imx95-m7-rpmsg-log.md](imx95-m7-rpmsg-log.md) section 0; read 2026-12-08):
  `arch/arm64/boot/dts/freescale/imx95.dtsi:973-980` is `mu7: mailbox@42430000`
  with `compatible = "fsl,imx95-mu", "fsl,imx8ulp-mu"`,
  `reg = <0x42430000 0x10000>`, `interrupts = <GIC_SPI 234
  IRQ_TYPE_LEVEL_HIGH>`, `clocks = <&scmi_clk IMX95_CLK_BUSWAKEUP>`,
  `#mbox-cells = <2>` and `status = "disabled"`. It has **no `power-domains`
  property** and no `fsl,mu-side-b`. The Verdin file
  `imx95-verdin.dtsi:569-571` enables it (`&mu7 { status = "okay"; };`), and
  the `cm7: remoteproc-cm7` node at `imx95-verdin.dtsi:44-53`
  (`compatible = "fsl,imx95-cm7"`, `power-domains = <&scmi_devpd IMX95_PD_M7>`,
  `mbox-names = "tx", "rx", "rxdb"`, `mboxes = <&mu7 0 1 &mu7 1 1 &mu7 3 1>`)
  references it. So the Toradex node equals the NXP one in every property
  listed above (no longer inferred). `0x42430000` is `MU7_A` and SPI 234 is
  the number the SM header gives `MU7_A_IRQn`, so Linux holds the A side.
  Whether the running kernel was built from `64f85d65` is **inferred** and
  not claimed here.
- **What the three cells mean, read from source** (`imx-mailbox.c`, NXP pin,
  not numbered): `<&muN type idx>`, channel slot `type * 4 + idx`; `type`
  0 = TX, 1 = RX, 2 = TXDB, 3 = RXDB, 4 = RST, 5 = TXDB_V2. So Linux's three
  entries are TX register 1, RX register 1 and RXDB (GenInt/GIP bit) 1 of
  `MU7_A`.
- **What `imx_rproc` actually requests, read from source**
  (`imx_rproc.c` at the NXP pin, not numbered): `imx_rproc_xtr_mbox_init`
  requests `tx` and `rx` only. `rxdb` is not requested anywhere in the file.
  `imx_rproc_kick` sends `vqid << 16` as a data message on `tx`.
  The start and stop method for `fsl,imx95-cm7` is `IMX_RPROC_SMC`
  (`IMX_SIP_RPROC` start/stop/started), not an SM call from Linux itself; the
  SM check that this implies is in
  [imx95-sm-linux-interfaces.md](imx95-sm-linux-interfaces.md). If the node has
  no `mbox-names`, no mailbox is requested at all, so a trace-only M7 image
  needs no MU ([imx95-m7-rpmsg-log.md](imx95-m7-rpmsg-log.md)).
- **Zephyr side, read from source** (v4.5.0): the i.MX95 M7 DT keeps `mu7`
  `status = "disabled"` (`nxp_imx95_m7.dtsi:876-882`, `reg = <0x42440000 ...>`,
  `interrupts = <207 0>`). The `openamp_rsc_table` sample enables it for this
  board (`boards/imx95_evk_mimx9596_m7.overlay:27-37`): a `zephyr,mbox-ipm`
  node with `mboxes = <&mu7 1>, <&mu7 1>`, `mbox-names = "tx", "rx"`, and
  `chosen zephyr,ipc = &mailbox0`. `0x42440000` is `MU7_B`: the M7 holds the B
  side of the MU whose A side Linux holds.
- **How a kick travels, read from source and inferred.**
  - Linux to M7: Linux writes `vqid << 16` to TR1 of `MU7_A` through its `tx`
    channel (type 0, index 1). The Zephyr driver's ISR reads RR1 when
    `kMU_Rx1FullFlag` is set and calls the registered callback for channel 1
    with a 4-byte message (`mbox_nxp_imx_mu.c:41-42,185-225`).
  - M7 to Linux: the sample calls `ipm_send(dev, 0, id, &id, 4)` because
    `IPM_MAX_DATA_SIZE` defaults to 1024 (> 0) (`main_remote.c:34-38,143`,
    `drivers/ipm/Kconfig`). `ipm_mbox_send` passes the data to `mbox_send_dt`
    (`ipm_mbox.c:68-78`), and the MU driver does `MU_SendMsg` on channel 1
    for sizes up to 4 bytes (`mbox_nxp_imx_mu.c:88-97`). That is a TR1 write
    in `MU7_B`, which Linux receives as its `rx` channel (type 1, index 1).
    The doorbell path (`GenInt1`, which Linux's `rxdb` would catch) is used
    only for `ipm_send` with no data (`mbox_nxp_imx_mu.c:68-86`), which this
    sample does not do at this pin.
  - Consequence: the channel pairing `tx idx 1` / `rx idx 1` on the Linux side
    and `<&mu7 1>` on both of Zephyr's mbox entries match without any `rxdb`
    use, so the Linux `rxdb` entry `&mu7 3 1` is unused by the NXP-pin
    `imx_rproc`. [imx95-m7-rpmsg-log.md](imx95-m7-rpmsg-log.md) says the
    `rxdb` doorbell is "what a vring kick from the M7 arrives on (inferred)";
    this note's reading of the two drivers contradicts that for the
    NXP-pin `imx_rproc` and the 4.5.0 sample (**inferred** from source only;
    the Toradex 6.6.157 `imx_rproc.c` at pin `64f85d65` (read 2026-12-07, see
    [imx95-m7-rpmsg-log.md](imx95-m7-rpmsg-log.md) section 0) also requests
    only `tx` and `rx` (`imx_rproc.c:906,911@TDX`), so the contradiction holds
    for it too; **read from source** there, while that the running kernel is
    that commit stays **inferred**).
- **M7-side facts that do not depend on the Linux kernel**: Zephyr's MU
  driver allows 4 channels (`MU_MAX_CHANNELS`, `:22`), enables all four
  GenInt and all four Rx-full interrupts at once on `set_enabled`
  (`:127-153`), and the binding has an `rx-channels` property
  (`dts/bindings/mbox/nxp,mbox-imx-mu.yaml`) that the driver does not read
  at this pin (no use in `mbox_nxp_imx_mu.c`).

### 3.4 Linux's own SCMI channel to the SM

- **Read from source** (NXP `imx95.dtsi`, verbatim part): `sram0` at
  `0x445b1000` size `0x400`, two `arm,scmi-shmem` sections at offsets `0x0` and
  `0x80` (`scmi_buf0`, `scmi_buf1`); `firmware/scmi` with
  `mboxes = <&mu2 5 0>, <&mu2 3 0>, <&mu2 3 1>, <&mu2 5 1>`,
  `shmem = <&scmi_buf0>, <&scmi_buf1>`, and no `mbox-names`. By the type
  encoding above the entries are TXDB_V2 index 0, RXDB index 0, RXDB index 1,
  TXDB_V2 index 1 of `mu2`.
- **SM side, read from source**: `SCMI_AGENT2 name="AP-NS"`,
  `MAILBOX type=mu, mu=3, test=2` (so `MU2_B` for the SM, `MU2_A` for
  Linux), channels `db=0 type=a2p` and `db=1 type=p2a_notify`. The AP-NS LM
  owns `MU2_A`, `MU3_A`, `MU4_A`, `MU6_A`, `MU7_A`, `MU8_A`, `MU_ELE3` and
  `MU_ELE4`. A second agent `SCMI_AGENT1 "AP-S"` (`mu=1`, `MU1_B`) is the
  secure A55 world's channel (`MU1_A`); Linux does not use it (**inferred**:
  Linux runs non-secure).
- **Inferred**: `0x445b1000` is `MU2_A` base `+ 0x1000`, the SM's buffer rule
  seen from the A side, and `scmi_buf1` at `+0x80` is the `db=1` buffer. The
  `mu2` node in the NXP DT sits at `0x445b0000` with GIC SPI 226 (from the
  model summary of the unread tail, not verbatim) and the SM header gives
  `MU2_A_IRQn = 226`, consistent with that.
- Linux's two SCMI doorbells and the M7's `db=0` are different MUs, so
  Linux's SCMI traffic and the M7's SCMI traffic do not share a channel or a
  shared-memory window (**inferred** from the three `mu=` values 9, 1, 3).

## 4. Zephyr drivers and DT nodes for the M7 at v4.5.0

All **read from source** at the Zephyr pin.

| Item | State at the pin | Where |
|---|---|---|
| MU as MBOX | `nxp,mbox-imx-mu`; `CONFIG_MBOX_NXP_IMX_MU` defaults `y` when a node is enabled; init at `PRE_KERNEL_1` with `CONFIG_MBOX_INIT_PRIORITY` (the EVK M7 defconfig sets it to 0) | `drivers/mbox/mbox_nxp_imx_mu.c:165-183`, `drivers/mbox/Kconfig.nxp_imx`, `boards/nxp/imx95_evk/imx95_evk_mimx9596_m7_defconfig:13-14` |
| M7 MU nodes | exactly two: `mu5` (`0x44610000`, IRQ 205, enabled) and `mu7` (`0x42440000`, IRQ 207, disabled). **No `mu8` node and no `MU_ELE5` node**, although the SM gives the M7 `MU8_B` and `MU_ELE5` | `dts/arm/nxp/imx/nxp_imx95_m7.dtsi:869-882` |
| MU as IPM (legacy) | `nxp,imx-mu` and `ipm_imx.c` exist, but no i.MX95 node uses that compatible | `drivers/ipm/Kconfig.imx`, `ipm_imx.c`, `dts/bindings/ipm/nxp,imx-mu.yaml` |
| IPM over MBOX | `zephyr,mbox-ipm` (`CONFIG_IPM_MBOX`, default `y` with such a node); the i.MX95 sample overlay defines `mailbox0` with it | `drivers/ipm/ipm_mbox.c`, `drivers/ipm/Kconfig:66-72`, sample overlay |
| SCMI transport | `arm,scmi` with the mailbox transport in `mailbox.c`; M7 DT uses `<&mu5 0>` `tx` only | `nxp_imx95_m7.dtsi:74-79`, `drivers/firmware/scmi/mailbox.c:133-135` |
| A55 DT | `nxp_mimx95_a55.dtsi` was not read for MU nodes. A grep of the i.MX952 A55 file shows an SCMI node and `scmi_shmem0: memory@445b1000`; an MU wiring of the i.MX95 A55 is not recorded here (item `a55-option` covers the A55 side) | `dts/arm64/nxp/nxp_mimx952_a55.dtsi:86-95` (grep only) |
| Doorbell conventions | channel *n* signalling = `GenInt n`; data = `TR n` (4 bytes max); notification and data callbacks per channel | `mbox_nxp_imx_mu.c:34-42,60-98,185-225` |

The SCMI shared-memory node name is `memory@44611000` for the M7 and
`memory@445b1000` for the i.MX952 A55 file, the latter equal to Linux's
`sram0` base on the i.MX95 (read from source, both; i.MX952 is a different
SoC and nothing here is claimed for it).

## 5. Conflicts with what Linux claims

| # | Item | Finding | Tag |
|---|---|---|---|
| 1 | Same MU instance, different sides | `MU7`: Linux `MU7_A`, M7 `MU7_B`. This is intended: both ends are the same MU. The SM lists `MU7_B` as an M7 resource and `MU7_A` as an AP-NS resource | read from source |
| 2 | `MU5_A` | An M7 resource in the SM config. The NXP `imx95.dtsi` summary did not list a `mu5` node, so Linux does not appear to claim it (the summary was not exhaustive) | read from source for the SM; absence of a Linux node **inferred** |
| 3 | `MU8_B` / `MU8_A` | M7 `MU8_B`, AP-NS `MU8_A`; the NXP DT has a disabled `mu8` (SPI 235, `0x42730000`); Zephyr has no node. Unused by either side in the paths examined | read from source |
| 4 | `MU_ELE5` | An M7 resource (EdgeLock Enclave channel for the M7); Zephyr has no node. Linux's `elemu*` nodes belong to other ELE channels | read from source for the SM entries; claim about Linux's nodes from the model summary |
| 5 | Linux probe of `mu7` | Linux's mailbox driver resets an A-side MU in `imx_mu_init_generic` (only the B side returns early). Linux does this at probe, before `imx_rproc_start` requests channels and before the SMC start. Whether a later Linux reset could drop M7-set interrupt enables is **inferred**: not a problem in the order probe, then start | read from source for the code; ordering inferred |
| 6 | Zephyr enabling `mu7` | The M7 can only run `mu7` if its image enables the node (the sample overlay). The NXP-pin `imx_rproc` requests `tx` and `rx`, which sit on index 1, the channel Zephyr uses on both directions | inferred, from sections 3.3 and 3.4 |
| 7 | SCMI MU/shmem collision | No collision: the three SCMI channels use `MU5`, `MU1` and `MU2` with distinct shared-memory windows; Linux's `sram0` is `MU2`'s | inferred |
| 8 | A different SM cfg | Everything above depends on the Toradex SM config assigning the same MUs. It could differ; if the M7 LM had no `MU5_A`, Zephyr's SCMI would not reach the SM. It could also differ for `MU7_B` | inferred, unchecked |

None of these says the M7 can or cannot be started on this board; the start
path and its permissions are in [imx95-m7-rproc-load.md](imx95-m7-rproc-load.md)
and [imx95-sm-linux-interfaces.md](imx95-sm-linux-interfaces.md).

## 6. Not read, and what would close it

| Gap | Effect | Closing it |
|---|---|---|
| Toradex `imx95.dtsi`, `mu7` node | Closed (read 2026-12-08 at `64f85d65c112c45ceb6c7e0566885afc62b1a551`, section 3.3). Still not read there: the `mu2`, `sram0` and `scmi` nodes, which remain NXP's with the Toradex ones inferred equal | none needed for `mu7`; `git show` of the file for the others |
| Toradex 6.6.157 `imx_rproc.c` and `imx-mailbox.c` | Closed (read 2026-12-07 at commit `64f85d65c112c45ceb6c7e0566885afc62b1a551`, recorded in [imx95-m7-rpmsg-log.md](imx95-m7-rpmsg-log.md) section 0): `tx` and `rx` only, same kick. Open only: that the running kernel is that commit (**inferred**) | none needed for the source question |
| Verdin SM `.cfg` | MU assignment for the M7 and AP-NS LMs inferred from `mx95evk.cfg` | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) |
| SM reply code and the M7's `p2a` notification handling | The reply doorbell number is inferred from the ring code only | read `sm/rpc/smt` and `sm/rpc/scmi` at the pin |
| `imx95.dtsi` tail (`mu1`..`mu6`) | Only a model summary seen; re-read to confirm `mu2` address and SPI | re-fetch the file and `grep -n 'mu2:'` |
| Whether the board's M7 console and rpmsg both need `mu7` | Not a source question; a board result would be needed | a board run, not part of this item |

## 7. Consequences for the M7 work (all inferred)

- The M7 scanout/latch apps need `mu5` and SCMI only if they call SM services;
  they do not need `mu7`. A trace-only log path needs no MU at all.
- An rpmsg echo or log app needs `mu7` enabled in its overlay and
  `CONFIG_IPM`/`CONFIG_MBOX`, with the resource-table mailbox layout of
  [imx95-m7-rpmsg-log.md](imx95-m7-rpmsg-log.md). Using `<&mu7 1>` for both
  directions matches Linux's index-1 `tx`/`rx` entries.
- The kick contradiction in section 3.3 is settled for the source: the
  Toradex `imx_rproc.c` at `64f85d65` (read 2026-12-07) does not request
  `rxdb` either. Do not rely on `rxdb` anywhere; the Zephyr sample works with
  data messages only. That the running image is built from that commit is
  **inferred**.
