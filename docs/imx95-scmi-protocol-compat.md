# i.MX95 SCMI protocol compatibility: Zephyr's client at our pin against the NXP System Manager

Source study, 2026-11-28. No board was accessed in this item and nothing was
built or run. Every row is tagged **observed** (with its date),
**read from source** or **inferred**. Nothing here is a claim from another SoC.

Question: can the SCMI client of upstream Zephyr, at the commit
`scripts/prepare-zephyr.sh` fetches, talk to the System Manager (SM) of the
i.MX95 from the Cortex-M7, well enough to run the read-only ownership probe
`tests/board/imx95_m7_scmi_probe/` (described in
[imx95-m7-scmi.md](imx95-m7-scmi.md))?

## 1. Pinned sources

| # | Source | Pin | Tag |
|---|---|---|---|
| Z | Zephyr, <https://github.com/zephyrproject-rtos/zephyr> | tag `v4.5.0`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` (`ZEPHYR_TAG=v4.5.0` in `scripts/prepare-zephyr.sh:17`; the commit is `HEAD` of the existing workspace in the dependency cache, `VERSION` 4.5.0) | read from source |
| S | NXP imx-sm, <https://github.com/nxp-imx/imx-sm> | tag `lf-6.6.52-2.2.2`, commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` ("SM-237: Update RN", `SM_VERSION = imx_sm_2025q3`, `sm/makefiles/build_info.mak:33`) | read from source |
| O1 | [imx95-zephyr/observed-2026-11-27.txt](imx95-zephyr/observed-2026-11-27.txt), lines 203-211 and 172-194 | snapshot of the Linux side of the board, 2026-11-27 | observed 2026-11-27 |
| O2 | [imx95-zephyr/observed-2026-11-28.txt](imx95-zephyr/observed-2026-11-28.txt), lines 124-133 | same, 2026-11-28 | observed 2026-11-28 |

How S was read: the imx-sm files were fetched over HTTPS at the tag (raw
file view), not cloned. The fetch tool returns no line numbers, so the
`file:line` citations for S were counted from the text by the reader. Where a
line was not counted the citation names the function instead. Counts inside
`configs/mx95evk.cfg` can be off by one or two and are marked `~`. All Z line
numbers were taken from the checkout.

**The Toradex System Manager is not S.** Toradex builds its own fork,
`imx-sm-toradex`, with config `verdin-imx95`, based on NXP `lf-6.6.52-2.2.1` or
later; that config file could not be read
([imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §1, §2). Everything
below taken from S is therefore **inferred for Verdin** as soon as it is
applied to the board. The one thing that is directly observed on the board is
the Base protocol line in O1/O2.

## 2. What the board's SM reports (observed 2026-11-27 and 2026-11-28)

Both snapshots were taken from Linux, that is from the A55 logical machine's
non-secure agent, not from the M7 agent.

| Line (dmesg) | Value (observed 2026-11-27/28) | Source |
|---|---|---|
| `SCMI Protocol v2.1 'NXP:IMX' Firmware version 0x23e` | Base protocol 2.1 (0x20001), vendor `NXP`, sub-vendor `IMX`, implementation version 0x23e = 574 | observed 2026-11-27 (O1:205); observed 2026-11-28 (O2:127) |
| `NXP SM MISC Version 1.1` | vendor protocol MISC (0x84) 0x10001 | observed 2026-11-27 (O1:207); observed 2026-11-28 (O2:129) |
| `NXP SM BBM Version 1.0` | vendor protocol BBM (0x81) 0x10000 | observed 2026-11-27 (O1:209); observed 2026-11-28 (O2:131) |
| `scmi-perf-domain: Initialized 13 performance domains` | Performance protocol (0x13) answers for Linux | observed 2026-11-27 (O1:206); observed 2026-11-28 (O2:128) |
| DT `firmware/scmi/protocol@NN` nodes: 0x11, 0x12, 0x13, 0x14, 0x15, 0x19, 0x81, 0x84 (no 0x80, no 0x82) | the protocols Linux's DT asks for | observed 2026-11-27 (O1:172-194) |

What the observation does not give: any M7-agent fact, the Clock, Power,
System, Pinctrl, LMM or CPU versions of this SM, the SM configuration name
(O2 says none is shown anywhere on the board), and whether the board's SM is
built from the S commit.

The value 0x23e is the SM build number. In S the implementation version is
`SM_BUILD` (`BaseDiscoverImplementationVersion`, `sm/rpc/scmi/rpc_scmi_base.c`),
generated as `git rev-list --count --first-parent HEAD` of the SM checkout at
build time (`sm/makefiles/build_info.mak:74-77`; read from source). Which
commit count 574 corresponds to was not worked out here, so 0x23e does not
show that the Toradex SM equals S (inferred).

## 3. Protocol matrix

Columns: **SM version** is S's `PROTOCOL_VERSION` (`sm/rpc/scmi/rpc_scmi_<name>.c:48`,
ID from `sm/rpc/scmi/rpc_scmi.h`), all read from source; the observed column
repeats the board's value where O1/O2 show one. **Zephyr** is the client at
pin Z; its version is what Zephyr declares as supported and compares with the
SM's (`core.c:222-262`, explained in §4.1).

| Protocol (ID) | SM version (S) | Value seen on board (dated per cell) | Zephyr support at Z | Version match | What the probe needs it for | Gap | Tags |
|---|---|---|---|---|---|---|---|
| Base (0x10) | 0x20001, `rpc_scmi_base.c:48`; ID `rpc_scmi.h:64` | 0x20001, vendor `NXP:IMX`, impl 0x23e (observed 2026-11-27) | **yes**: `drivers/firmware/scmi/base.c`, platform info `:191`, discover agent `:253`, protocol defined `:15-16`; version `include/.../scmi/base.h:26` 0x20001. Only built with `CONFIG_ARM_SCMI_BASE_HELPERS=y` (no default, `Kconfig:107-110`); the probe sets it | equal | vendor, sub-vendor, impl version, protocol and agent counts, own agent name, agent names (`main.c` `probe_base`) | none on paper | read from source; version observed 2026-11-27 |
| Power domain (0x11) | 0x30001, `rpc_scmi_power.c:48`; ID `:66` | not shown (Linux DT lists it, observed 2026-11-27) | **yes**: `power.c:28` state get, `:67` state set; protocol defined `:11-12`; version `power.h:29` 0x30001; built by default when the DT node is enabled (`Kconfig:41-44`) | equal | `POWER_STATE_GET` of domains 13 (DISPLAY) and 3 (CAMERA) via `scmi_power_state_get` | none. The SM's `PowerStateGet` (`COMMAND_POWER_STATE_GET` 0x5, `rpc_scmi_power.c:56`) has no permission check, only a range check (NOT_FOUND). The probe therefore reads the state of a domain the M7 does not own; the answer shows the state, **not** ownership | read from source; SM check not run |
| System power (0x12) | 0x20001, `rpc_scmi_sys.c:48`; ID `:68` | not shown (Linux DT lists it, observed 2026-11-27) | **yes**: `system.c:11`; version `system.h:32` 0x20001; registered when the M7 DT node is enabled (`Kconfig:69-72`) | equal | nothing; it is registered only because the M7 dtsi enables the node, so the core negotiates it at boot (§4.1) | none. The probe must not call it | read from source |
| Performance (0x13) | 0x40000, `rpc_scmi_perf.c:48`; ID `:70` | Linux initializes 13 performance domains (observed 2026-11-27) | **no**: only the ID constant, `util.h:439-448` | n/a | nothing | none for the probe | read from source |
| Clock (0x14) | 0x30000, `rpc_scmi_clock.c:48`; ID `:72` | not shown (Linux DT lists it, observed 2026-11-27) | **yes**: `clk.c` rate get `:82`, parent get `:156`, config get `:273`, attributes `:379` (v3 layout when SM major >= 3, `:390`), get permissions `:397`; protocol defined by the clock driver `drivers/clock_control/clock_control_arm_scmi.c:175-178`; version `clk.h:44` 0x30000 | equal | per display clock: `CLOCK_ATTRIBUTES` (0x3), `RATE_GET` (0x6), `CONFIG_GET` (0xB), `PARENT_GET` (0xE), `GET_PERMISSIONS` (0xF); message IDs in `clk.c:17-29` equal the SM's `COMMAND_*` (`rpc_scmi_clock.c:51-65`) | none for the IDs. Semantics: for a clock with no M7 permission the SM answers `CLOCK_ATTRIBUTES` with success and the "restricted" bit, `GET_PERMISSIONS` with success and 0, and `RATE_GET`, `CONFIG_GET`, `PARENT_GET` with success (no permission check; only an out-of-range ID gives NOT_FOUND). So the probe will print `ok` with `restricted=1` and `permissions=0x0` rather than `denied`; its `denied` branch is not reached by these queries on this SM. Zephyr returns only the lower 32 bits of the rate | read from source |
| Sensor (0x15) | 0x30001, `rpc_scmi_sensor.c:48`; ID `:74` | not shown (Linux DT lists it, observed 2026-11-27) | **no**: only the ID constant | n/a | nothing | none | read from source |
| Reset (0x16) | 0x30001, `rpc_scmi_reset.c:48`; ID `:76` | not shown | **partial**: `reset.c`, version `reset.h:43` 0x30001; not named in the M7 dtsi, so not registered in the probe | equal | nothing | none | read from source |
| Voltage (0x17) | 0x20001, `rpc_scmi_voltage.c:48`; ID `:78` | not shown | **no** | n/a | nothing | none | read from source |
| Pin control (0x19) | 0x10000, `rpc_scmi_pinctrl.c:48`; ID `:80` | not shown (Linux DT lists it, observed 2026-11-27) | **yes**: `pinctrl.c:10-11`, version `pinctrl.h:60` 0x10000; registered because the M7 dtsi has the node (`Kconfig:33-37`) | equal | nothing; negotiated at boot only | the SM answers `PROTOCOL_VERSION` for every listed protocol (§4.1), so registration does not fail the init | read from source |
| NXP LMM (0x80) | 0x10001, `rpc_scmi_lmm.c:48`; ID `:82` | not in Linux's DT, no `lmm` driver in the scmi_protocol list (observed 2026-11-28, O2:20-28) | **no**: `drivers/firmware/scmi/nxp/` has only `cpu.c` and `shmem.c`; no ID constant | n/a | would be the only way to ask the SM which logical machine owns which resource and what state each LM is in | **gap**: the probe cannot ask who owns the DPU. It reports only what the M7 agent itself may do (permission bits) | read from source; absence observed 2026-11-28 |
| NXP BBM (0x81) | 0x10000, `rpc_scmi_bbm.c:48`; ID `:84` | 1.0 (observed 2026-11-27) | **no** | n/a | nothing | none | read from source |
| NXP CPU (0x82) | 0x10000, `rpc_scmi_cpu.c:48`; ID `:86` | not in Linux's DT (observed 2026-11-27) | **yes, vendor extension**: `nxp/cpu.c:11-12`, ID 130 `nxp/cpu.h:32`, version `cpu.h:50` 0x10000; built only with `NXP_SCMI_CPU_DOMAIN_HELPERS`, which the probe turns off (`prj.conf`) so the protocol is not registered and the SoC init sends no CPU request (`soc/nxp/imx/imx9/imx95/m7/soc.c:178-180,369-377`) | equal if enabled | nothing | none | read from source |
| NXP FUSA (0x83) | 0x10000, `rpc_scmi_fusa.c:48`; ID `:88`; only `#ifdef USES_FUSA` (`rpc_scmi_internal.h:70-72`) | not shown | **no** | n/a | nothing | none | read from source |
| NXP MISC (0x84) | 0x10001, `rpc_scmi_misc.c:48`; ID `:90` | 1.1 (observed 2026-11-27) | **no** | n/a | would give build info (`MISC_DISCOVER_BUILD_INFO`: `SM_BUILD`, commit, date) and board/device controls | **gap**, minor: the SM commit of the board's SM cannot be read by Zephyr; only Base's implementation version can | read from source |

Vendor strings: `SCMI_VENDOR "NXP"` and `SCMI_SUB_VENDOR "IMX"`
(`sm/rpc/scmi/rpc_scmi_internal.h:77,80`) equal what the board reports
(observed 2026-11-27).

## 4. How Zephyr's client behaves against this SM

### 4.1 Boot-time negotiation, the one hard failure point

- Every protocol registered in the image goes through `scmi_core_protocol_setup()`
  (`core.c:264-299`): channel setup, then `scmi_core_protocol_negotiate()`
  (`core.c:222-262`). A negative return from either aborts the transport
  initialisation (`core.c:292-294`). (read from source)
- Negotiation asks the SM for the protocol version. If the SM's version is
  less than or equal to Zephyr's, it is accepted without a further message
  (`core.c:246-249`). Only a newer SM version triggers
  `PROTOCOL_VERSION_NEGOTIATE`, and failing that Zephyr only logs a warning
  (`core.c:251-259`). (read from source)
- For all five protocols the probe registers (Base, Power, System, Clock,
  Pinctrl), Zephyr's constant equals S's version
  exactly (matrix §3). Against S, no negotiation message is sent and no
  warning is logged. (read from source; the registered set is inferred from
  Kconfig defaults, §6)
- The SM answers `PROTOCOL_VERSION` for every protocol in its list to every
  agent. The dispatcher is a plain switch on the protocol ID with no
  per-agent check (`RPC_SCMI_A2pSubDispatch`, `sm/rpc/scmi/rpc_scmi.c`), and
  `RPC_SCMI_ProtocolListGet` returns one static list with no per-agent
  filter (`rpc_scmi.c`, `s_protocolList`). Permissions gate individual
  commands only. So the M7 agent's missing display resources do not make the
  boot-time negotiation fail. (read from source, S config `mx95evk`; inferred
  for the Toradex SM)

### 4.2 Transport: doorbell, shared memory and CRC

| Item | Zephyr at Z | SM (S, `mx95evk`) | Verdict | Tag |
|---|---|---|---|---|
| Doorbell | `mboxes = <&mu5 0>`, one channel for all protocols (`dts/arm/nxp/imx/nxp_imx95_m7.dtsi:74-79`); the reply callback is registered on the same doorbell (`mailbox.c:99-116`) | M7 agent `MAILBOX type=mu, mu=9` (cfg ~359-364). `mu=9` indexes `MU_BASE_PTRS` in `devices/MIMX95/MIMX95_MU.h` (`mb_mu.c:60`): index 9 is `MU5_B`, the SM-side half of the pair whose other half `MU5_A` is a resource the M7 LM owns (cfg `MU5_A OWNER`, ~385-404) | consistent for the EVK config | read from source |
| Shared memory | `reg = <0x44611000 0x80>` (`dtsi:67-70`), i.e. `MU5_A` base + 0x1000 | `MB_MU_SmaGet` (`mb_mu.c` ~116-129): `sma` from config, else MU base + 0x1000, + doorbell index x 128. `mx95evk` sets none, so the SM's channel 0 is `MU5_B` + 0x1000 = `0x44621000` | plausible, **unconfirmed**: nothing read shows that the A and B windows are the same SRAM | inferred |
| Channels | one `tx` channel, db0 | M7 agent has three SMT channels: db0 A2P, db1 P2A notify, db2 P2A priority (cfg ~359-364; `config_smt.h`, 7 channels in total) | Zephyr uses only the first; no notification channel, so SM notifications to the M7 are unused (the probe needs none) | read from source |
| Buffer layout | `struct scmi_shmem_layout`, `res1[2]` at offsets 0x8 and 0xC (`shmem.h:57`) | `rpc_smt_buf_t`: `impStatus` at 0x08, `impCrc` at 0x0C, `length` at 0x14, header at 0x18 (`rpc_smt.c:62-72`); payload 100 bytes (`rpc_smt.h`, buffer 128, header 24) | layouts agree | read from source |
| CRC | with `CONFIG_ARM_SCMI_NXP_VENDOR_EXTENSIONS` the strong `scmi_shmem_vendor_write_message()` writes `crc32_ieee` into `res1[1]` when `res1[0] == 3` (`nxp/shmem.c:17-50`; the weak no-op is `shmem.c:62-67`; called at `shmem.c:185`). The board defconfig sets the option (`boards/nxp/imx95_evk/imx95_evk_mimx9596_m7_defconfig:16`) and the probe does not clear it | the M7 channels carry `.crc = SM_SMT_CRC_CRC32` (`config_smt.h`). `RPC_SMT_Rx` recomputes the CRC of the configured type and answers `SM_ERR_CRC_ERROR` on mismatch, ignoring the agent-written type. `RPC_SMT_Init` and every `RPC_SMT_Tx` write the configured type into `impStatus` (`rpc_smt.c` ~147) | works **if** `res1[0]` still holds 3 when Zephyr writes (the SM put it there) **and** the two CRC32 variants are equal. `CRC_Crc32` in S `crc.c` was not read, so the polynomial and initial value are unchecked. Without the vendor option Zephyr would send CRC 0 and the SM would reject every request | read from source; CRC equality inferred |
| Error reply | a bad reply header is only logged by the callback (`mailbox.c:21-24`) | a CRC error is answered with header 0 (derived from reading `RPC_SCMI_A2pDispatch`, not run) | a CRC mismatch would surface as a timeout or a header mismatch, not as a clean status | inferred |
| Reply wait | semaphore, default 500 us (`Kconfig:92-94`); the probe raises it to 10 ms | n/a | adequate if the SM runs | read from source |

The first-request ordering also matters: if the M7 starts before the SM has run
`RPC_SMT_Init` for the channel, `res1[0]` would be 0 and Zephyr would send an
uncheckable request. Whether that can happen (the SM LM table marks LM1 `boot=2,
skip=1`, cfg ~330) was not resolved (inferred).

### 4.3 What this SM does to the probe's queries

Derived from the SM handlers, S `mx95evk`. The M7 LM there is given no
display resource: its resource list has the M7 core, CAN,
LPUART3, MUs and timers, no `CLK_*`, `PD_DISPLAY`, `DC*`, `LVDS`
or `MIPI_*` entry (cfg ~330-423). LM2 "AP" owns the display controller,
`BLK_CTRL_DISPLAYMIX`, `LVDS`, `MIPI_DSI`, `MIPI_PHY`, `VIDEO_PLL1`, `LDB_PLL`
and has `ALL` on the three `DISPnPIX` clocks (cfg ~558-633). (All read from
source; the counts of the cfg lines are approximate.)

| Probe query | Expected answer from this SM for a clock or domain the M7 has no right on | Tag |
|---|---|---|
| `clock.attributes` | success, restricted bit set | read from source |
| `clock.permissions` | success, 0 | read from source |
| `clock.rate`, `clock.config`, `clock.parent` | success with the live value, no permission check | read from source |
| `power.state` | success with the live state, no permission check | read from source |
| ID out of range (`>= SM_NUM_CLOCK`, `>= SM_NUM_POWER`) | `NOT_FOUND`, shown as `not_found` | read from source |
| any write | `DENIED` (clock rate/parent set below EXCLUSIVE, config set below SET, power set below SET), but the probe sends none | read from source |

So the probe, if it runs, would show the live clock rates and states and the
M7's lack of rights. It does not by itself show which LM owns the DPU
(that needs LMM, matrix row 0x80), though restricted + zero permissions on
all display clocks would be consistent with Linux owning them (inferred).

## 5. Verdict on the probe app as written (inferred)

- **Protocol level: compatible.** For every protocol the probe registers
  (Base, Power, System, Clock, Pinctrl), Zephyr's supported version equals
  the version of the NXP SM at `lf-6.6.52-2.2.2`, the message IDs used by the
  probe match, and S answers all of them for the M7 agent. The only
  version observed on the board (Base 2.1, 0x20001) equals both. The probe
  uses no protocol that Zephyr lacks (no LMM, MISC, BBM, Perf, Sensor).
- **Transport: probably compatible on the EVK configuration, unproven on the
  Verdin.** Doorbell MU5, the buffer layout and the CRC32 mechanism fit
  together on paper. Three points are open: the A/B windows of MU5 SRAM
  being the same memory, `crc32_ieee` equalling the SM's `CRC_Crc32`, and,
  above all, the M7 agent of the Toradex SM configuration, which was not
  read and which decides whether any of this exists on the board.
- **Result of the probe if it gets that far:** informative about the M7's
  rights and the live state, but not a statement of ownership, because it
  has no LMM client and the SM does not answer denial on read commands.
- **So: the probe can run in principle; whether it does on this board is
  decided by the Toradex SM configuration, not by Zephyr.** No part of this
  was exercised.

Missing pieces, in the order they block the run (all inferred):

1. The Toradex `verdin-imx95` SM config: that the M7 LM has an SCMI agent on
   MU5 with a shared-memory window matching `0x44611000`, and CRC mode. The
   `imx-sm-toradex` file is the open item in
   [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md). If the config
   gives the M7 no SCMI agent, `scmi_core_transport_init` fails or the first
   request times out.
2. `crc.c` of the SM against Zephyr's `crc32_ieee`, and the MU5 A/B SRAM
   mapping (SM reference manual or a first log from the board).
3. A build of the probe to confirm the protocols it registers
   (`CONFIG_ARM_SCMI_*` as resolved by Kconfig, dtsi nodes `scmi_devpd`,
   `scmi_system`, `scmi_clk`, `scmi_iomuxc`). The list in §3 comes from Kconfig
   defaults and the dtsi read, not from a build.
4. For an ownership answer, an LMM (0x80) client: Zephyr has none at this pin,
   and Linux's DT does not use it either (observed 2026-11-28). A small
   out-of-tree client over the same SMT channel would be needed; its message
   set was not read in this item.
5. The SM build behind 0x23e: the Toradex fork commit at the board's BSP
   (the 7.8.0 image) to confirm S is the right reference; the commit count
   574 of the first-parent history was not mapped to a commit.
6. The M7 start path (whether the SM LM table lets Linux remoteproc start
   LM1 and in what order relative to the SMT channel init) is covered by
   other docs, not here.
