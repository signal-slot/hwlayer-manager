# AM62P MCU R5F: is there a secure-proxy interrupt line in its VIM? Source study

Source study, 2026-12-12. It settles the disagreement recorded in
[am62p-r5f-tisci-board-facts-source.md](am62p-r5f-tisci-board-facts-source.md):
yakogl says the MCU Cortex-R5F's interrupt controller (VIM) has no secure-proxy
(SEC_PROXY) line, and TI's TISCI guide names `CPU0_INTR_79` for it. No board
was used, nothing was built and no file of yakogl was changed.

## Tags and pins

- **read from source**: read in the document named, at the pin named here.
- **inferred**: a conclusion from the above, not checked on a device.
- **not found**: looked for in the places named, not there.
- **not measured**: no source here and no device run covers it. Nothing was run;
  this file has no device data.

Pins:

- TISCI User Guide, AM62PX chapters, "latest" at 2026-12-12 (TI documents have
  no commit): `sec_proxy.html` and `interrupt_cfg.html` under
  <https://software-dl.ti.com/tisci/esd/latest/5_soc_doc/am62px/>. A later
  release can differ.
- yakogl `main`, commit `5aec72f0a115cd3cdc48de26b704d5d41e3f82aa` (committed
  2026-12-12), file `driver/include/yakogl_drv/tisci_poll.h`
  (<https://github.com/signal-slot/yakogl/blob/5aec72f0a115cd3cdc48de26b704d5d41e3f82aa/driver/include/yakogl_drv/tisci_poll.h>).

## 1. The two claims

- yakogl, `tisci_poll.h:5-6` (**read from source**): "Minimal polling TISCI
  client for cores without a secure-proxy RX interrupt (the AM62P MCU R5F: no
  SEC_PROXY line in its VIM)." The same header is the reason yakogl polls.
- TISCI `sec_proxy.html`, table "Thread Allocation per Secure Proxy",
  DMASS0_SEC_PROXY_0, thread 18 (**read from source**): direction read, 6
  messages, host `MCU_0_R5_0`, "response", threshold interrupt and error
  interrupt both `MCU_R5FSS0_CORE0/CPU0_INTR_79`. Thread 19 (write, 5 messages,
  "low_priority") has "N/A" for both.

## 2. The line and its path

- **read from source**: the secure proxy's interrupt for thread 18 is input 79
  of the MCU R5F core 0 (`AM62PX_DEV_MCU_R5FSS0_CORE0`, interrupt name
  `cpu0_intr`). `cpu0_intr` is the destination interrupt name the TISCI interrupt tables use
  for this core. **inferred**: it is the R5F's interrupt controller input.
- **read from source**: `interrupt_cfg.html`, section "DMASS0_INTAGGR_0
  Interrupt Aggregator Virtual Interrupt Destinations": the row
  `AM62PX_DEV_DMASS0_INTAGGR_0 (Reserved by System Firmware) | IA device ID 28 |
  virtual interrupt 183 | AM62PX_DEV_MCU_R5FSS0_CORE0 | cpu0_intr | 79`.
  Virtual interrupts 168 to 182 of the same table go to `cpu0_intr` 64 to 78
 . So input 79 is fed by the interrupt aggregator
  DMASS0_INTAGGR_0, virtual interrupt 183, and TISCI marks that as reserved
  for the firmware.
- **read from source**: no interrupt router is on this path: the table that
  lists input 79 is an aggregator table. The router tables
  (WKUP_MCU_GPIOMUX_INTROUTER0 outputs 4 to 7, `cpu0_intr` 104 to 107;
  MAIN_GPIOMUX_INTROUTER0 outputs 34 and 35, `cpu0_intr` 32 and 33) do not
  list 79.
- **inferred**: the path is secure proxy thread 18, then DMASS0_INTAGGR_0
  virtual interrupt 183, then VIM input 79 of the MCU R5F core. The TISCI page
  does not draw this chain in one place; it follows from the two tables above
  naming the same input.
- **inferred**: using the line means the aggregator virtual interrupt is
  already set up by the firmware (the row is "Reserved by System Firmware", so
  a host cannot assign it with the interrupt-management messages). Whether the
  firmware has actually enabled it for host 30 is **not measured**.
- **not found**: the AM62P TRM's interrupt table (a PDF) was not read, so the
  VIM input numbering (whether "CPU0_INTR_79" equals VIM input 79 without an
  offset) is **not found** here. The VIM base and register layout are also not
  taken from it.

## 3. Which claim is right

- **inferred**: yakogl's statement is wrong as worded. TI's public TISCI guide
  names a secure-proxy interrupt for the MCU R5F's response thread (thread 18),
  an aggregator output that reaches the R5F's interrupt input 79. The R5F
  therefore has a SEC_PROXY line, at least on paper.
- **inferred**: yakogl's choice to poll can still be right for other reasons:
  the virtual interrupt is marked "Reserved by System Firmware", and the TX
  thread (19) has no interrupt at all. The first is a reason a host might not
  be able to configure it, not proof that the line is absent. The TISCI guide
  says nothing on whether a host may unmask it.
- **read from source**: the board-facts study's "does Zephyr's driver fit"
  question is therefore not settled by the header: Zephyr v4.5.0 has no AM62P
  devicetree (see the board-facts study, section 2), so the missing piece is a
  devicetree node, not hardware.
- **not found**: any statement in TI's public pages that the line does not
  exist; and any yakogl text giving a source for its claim (the comment has no
  citation).

## 4. Not measured

- **not measured**: whether the interrupt fires on the board, whether firmware
  has it enabled for host 30, and whether polling is needed.
- **not measured**: whether the Torizon firmware matches the TISCI release read
  here.

## 5. Not read, and what would close it

- The AM62P TRM interrupt table for the MCU R5F VIM (input 79, trigger type).
- The device tree or SDK interrupt map of TI's MCU+ SDK for the AM62P (not
  read).
- A device observation: unmask input 79, send a TISCI request on thread 19,
  see whether input 79 pends. That belongs to a board item, not to this
  study.
