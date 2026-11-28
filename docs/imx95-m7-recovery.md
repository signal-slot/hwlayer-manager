# i.MX95 M7: what happens to the display when the M7 stops, faults or restarts

Date of this note: 2026-11-28. Scope: SoW §5.1 / §9 M2 (WP3), mixed-criticality
question: if the M7 owns (part of) the display, what do a `remoteproc` stop, a
crash or a restart do to it? Source read only. No board was accessed and
nothing here is a hardware result.

Tags: **read from source** (a pinned file and function, with a line number
where this note could count one) and **inferred** (my deduction; no source
states it). Nothing is **observed** except the two board facts quoted from
[imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) in section 2.

## 1. Sources and their limits

| # | Source | Pin | Tag |
|---|---|---|---|
| S1 | NXP imx-sm, <https://github.com/nxp-imx/imx-sm> | tag `lf-6.6.52-2.2.2` = commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` (the same pin as P1 of [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)); files fetched as `https://raw.githubusercontent.com/nxp-imx/imx-sm/lf-6.6.52-2.2.2/<path>` | read from source |
| S2 | NXP `linux-imx`, <https://github.com/nxp-imx/linux-imx> | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (L1 of [imx95-m7-rproc-load.md](imx95-m7-rproc-load.md)); raw files under `https://raw.githubusercontent.com/nxp-imx/linux-imx/lf-6.6.52-2.2.2/` | read from source |
| S3 | Upstream Zephyr, <https://github.com/zephyrproject-rtos/zephyr> | tag `v4.5.0`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` (the `ZEPHYR_TAG` of `scripts/prepare-zephyr.sh`, line 17; read in a local checkout whose `.git/packed-refs` peels `refs/tags/v4.5.0` to that commit) | read from source |

Caveats, stated plainly:

- **Not the board's own SM.** The board runs Toradex Reference Multimedia
  7.8.0, which builds Toradex's imx-sm fork with `verdin-imx95.cfg`; that file
  was never read ([imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)).
  Everything about the SM below is NXP's `mx95evk` configuration at S1. Its
  code paths (CPU stop, LM shutdown, fault dispatch) are common code; its
  **cfg-dependent** facts (stop lists, fault reactions, who owns what) are not
  known for the Verdin and are marked **for mx95evk**.
- **Line numbers.** The S1 and S2 files were read through a fetch tool that
  returns file text without line numbers, so this note cites those rows by
  file and function, not by line, rather than guess. The exceptions are the
  `imx_rproc.c` rows, whose lines were already pinned at S2 in
  [imx95-m7-rproc-load.md](imx95-m7-rproc-load.md) (section (a)), and the S3
  rows, which were counted in a local checkout. Long files (`fsl_cpu.c`,
  `remoteproc_core.c`, `config.md`) were truncated or summarised by the tool
  in part; rows that depend on the unread part say so. A pinning pass in the
  style of the `sm-lm-pin` item should add the S1 and S2 line numbers.
- TF-A (`imx-atf@8ec7e38`) was not re-read; the SMC-to-SCMI step comes from
  [imx95-sm-linux-interfaces.md](imx95-sm-linux-interfaces.md) section 3.

## 2. The starting point (no contradiction intended)

| Fact | Source | Tag |
|---|---|---|
| Linux stops the M7 with one SiP SMC `IMX_SIP_RPROC` (`0xC2000005`) sub-op `STOP` (2); `res.a1` non-zero logs "Not in wfi, force stopped"; the audio clock is disabled and mailboxes freed on success | S2 `drivers/remoteproc/imx_rproc.c` `imx_rproc_stop`, `:440-483`, SMC `:463-469` (lines from [imx95-m7-rproc-load.md](imx95-m7-rproc-load.md) (a)) | read from source (S2) |
| TF-A turns STOP into SCMI CPU `CPU_STOP`, then base-protocol `RESET_AGENT_CONFIG` for the agent `"M7"`, with the TF-A agent's rights | [imx95-sm-linux-interfaces.md](imx95-sm-linux-interfaces.md) section 3 | read from source (imx-atf@8ec7e38) |
| Stock `mx95evk` gives the M7 LM no display resource; the display (`DC*`, `LVDS`, `MIPI_DSI`, display pixel clocks, `BLK_CTRL_DISPLAYMIX`) belongs to the AP-NS agent | [imx95-sm-display-lm.md](imx95-sm-display-lm.md) section 2 (`configs/mx95evk.cfg`, imx-sm@af1e3702) | read from source (S1) |
| On the board `remoteproc1` (`imx-rproc`) was `offline` and no M7 start was ever attempted; whether the Linux-side agent may start/stop `CPU_M7P` is open | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) sections 2 and 8 | observed (2026-11-27); open |

**Consequence that frames the rest.** On the stock assignment the M7 owns no
display resource, so a stop of the M7 cannot reach the display through
ownership: nothing the M7 holds is a display resource. Sections 3 to 7 answer
the harder question the SoW poses: what would happen if a configuration such
as [imx95-sm-display-lm.md](imx95-sm-display-lm.md) gave the M7 the DPU and
LDB.

## 3. What a remoteproc stop does to the M7 LM

| Row | What the source shows | Source | Tag |
|---|---|---|---|
| A remoteproc stop is **CPU_STOP**, not an LM shutdown: `CpuStop` needs `cpuPerms[cpuId] >= EXCLUSIVE` (else `SM_ERR_DENIED`) and calls `LMM_CpuStop` directly, bypassing `LMM_SystemLmShutdown` | S1 `sm/rpc/scmi/rpc_scmi_cpu.c`, `CpuStop` | read from source (S1) |
| `LMM_CpuStop` stops the CPU (`SM_CPUSTOP`) and drops that CPU's power-domain retention votes (`SM_POWERRETMODESET`); it powers no domain off | S1 `sm/lmm/lmm_cpu.c`, `LMM_CpuStop` | read from source (S1) |
| `DEV_SM_CpuStop` sets run mode STOP through `CPU_RunModeSet` | S1 `devices/MIMX95/sm/dev_sm_cpu.c`, `DEV_SM_CpuStop` | read from source (S1) |
| `CPU_RunModeSet(..., STOP)`: if not already stopped, force the MIX voting logic ON, assert the CPU platform reset (`CPU_ResetSet`; for the M7 `SRC_MixSetResetLine(RST_LINE_M7MIX, ...)`) and reset the CPU's watchdogs (`CPU_WdogReset`; WDOG5 for the M7, `RST_LINE_WAKEUPMIX_WDOG_5`). The rest of the function was beyond the truncated fetch | S1 `devices/MIMX95/drivers/fsl_cpu.c`, `CPU_RunModeSet`, `CPU_ResetSet`, `s_cpuWdogInfoM7P`; tail unread | read from source (S1), partial |
| So a remoteproc stop **resets the M7 core and its MIX reset line and holds it**; the M7 power domain `PD_M7` stays powered, the LM's state stays "booted" and no stop list runs | the four rows above | inferred (S1 read, no run) |
| TF-A then issues `RESET_AGENT_CONFIG` for agent `"M7"`; `RPC_SCMI_Reset` was **not read**. The LMM dispatch hook only clears that agent's notification masks, and the CPU hook reverts a reset vector the agent had set (both from the tool's summary of the unread tail of `rpc_scmi_lmm.c` / `rpc_scmi_cpu.c`) | [imx95-sm-linux-interfaces.md](imx95-sm-linux-interfaces.md) section 3; S1 `sm/rpc/scmi/rpc_scmi_{lmm,cpu}.c` (summary) | read from source (S1), summary only |
| Linux's own state: `state_store` `stop` calls `rproc_shutdown` then `rproc_stop` then `imx_rproc_stop`; the core ends `offline`. `detach` returns `-EOPNOTSUPP` for the SMC method | S2 `drivers/remoteproc/remoteproc_sysfs.c` `state_store`; `imx_rproc.c` `imx_rproc_detach` | read from source (S2) |

**LM-level stop is a different, heavier path.** It is what an SCMI LMM
`LMM_SHUTDOWN` / `LMM_RESET` request or an SM fault reaction takes, not a
remoteproc stop.

| Row | What the source shows | Source | Tag |
|---|---|---|---|
| `LmmShutdown` and `LmmReset` need `lmmPerms[lmId] >= PRIV` on the target LM and refuse the caller's own LM; they call `LMM_SystemLmShutdown` / `LMM_SystemLmReset` | S1 `sm/rpc/scmi/rpc_scmi_lmm.c` | read from source (S1) |
| A **graceful** shutdown only notifies the LM; a **forced** one runs `LMM_DoShutdown`. A reset is `LMM_DoShutdown` then `LMM_DoBoot` (the warm flag only changes the notification parameter) | S1 `sm/lmm/lmm_sys.c`, `LMM_SystemLmShutdown`, `LMM_SystemLmReset` | read from source (S1) |
| `LMM_DoShutdown` does four things: run the LM's configured **stop list** (`LM_ProcessStop`), reset the LM's RPC configuration (`LMM_RpcReset`), notify the other LMs, record state OFF and the shutdown reason | S1 `sm/lmm/lmm_sys.c`, `LMM_DoShutdown` | read from source (S1) |
| `LM_ProcessStop` acts only on resources named in the stop list: a power domain goes OFF (`LMM_PowerStateSet(..., OFF)`), a clock is disabled (`LMM_ClockEnable(..., false)`), a CPU is stopped | S1 `sm/lmm/lmm_sys.c`, `LM_ProcessStop` | read from source (S1) |
| The M7 stop list **for mx95evk** is `CPU_M7P` (stop order 1) then `PD_M7` (power off, order 2): no clock, no reset, no other domain. Same in `config_lmm.h` and the cfg (`PD_M7 start=1, stop=2`, `CPU_M7P start=2, stop=1`) | S1 `configs/mx95evk/config_lmm.h`, `configs/mx95evk.cfg` | read from source (S1); for mx95evk |
| Power-domain state is a per-LM vote aggregated with **MAX**: an LM's stop clears only its own vote, so a domain another LM still votes for stays on | S1 `sm/lmm/lmm_power.c`, `LMM_PowerStateSet` | read from source (S1) |
| Ownership of resources (SCMI permission tables, TRDC) is generated from the cfg and fixed. No code that releases or hands M7-owned resources to another LM on stop was found in the files read (not a whole-tree search) | S1 files above | read from source (S1), negative result |

## 4. Does DPU and LDB state survive an M7 stop?

No source states this for the DPU and LDB; the answer is built from where the
reset and the power-off land.

| Row | Basis | Tag |
|---|---|---|
| A remoteproc stop (CPU_STOP) resets `RST_LINE_M7MIX` and WDOG5 only. The DPU, LVDS and display clocks sit in `DISPLAYMIX` with `PD_DISPLAY`, a different domain from `PD_M7`, per [imx95-display-power.md](imx95-display-power.md) and the `displaymix.cfg` read at S1 (imx95-sm-display-lm.md section 2). So the stop does not reset or power down the DPU/LDB | inferred (S1 read; no source says the reset line has no display reach) |
| An LM shutdown or reset with the **mx95evk** stop list powers down `PD_M7` only. The display domain is not in that list, so it survives (the stock M7 does not own it anyway) | read from source (S1), for mx95evk; consequence inferred |
| If a configuration gave the M7 the display and **kept** the stock stop list (CPU, `PD_M7`), the display domain, pixel clocks and LDB would not be switched off by an LM shutdown or reset either. The DPU would keep fetching the last committed frame from DDR until a driver stops it (the fetch is in hardware; `PD_DISPLAY` stays on). The frame buffer is DDR the M7 does not own exclusively and is not cleaned by the SM | inferred |
| If that configuration instead **added** `PD_DISPLAY` or the display clocks to the M7 stop list (the design option "stop list tears the display down"), the display would go dark at every M7 stop, crash or restart | inferred; a design choice in the cfg, not a fixed behaviour |
| The DPU's own register state after the M7's stop is whatever the M7 driver left. A restarted M7 driver cannot assume the DPU is idle, nor that it is running. Stale shadow-load or command-sequencer state is possible but nothing read says so | inferred |
| Scan-out needs the pixel clock and PLL (`DISP*PIX`, `LDB_PLL`, `VIDEO_PLL1`). These are SM-held clocks: an M7 stop does not disable them unless on its stop list; an `LMM_SS_CLK` entry would | read from source (S1, `LM_ProcessStop`) for the mechanism; the rest inferred |

## 5. Can Linux take the display back afterwards?

| Row | Basis | Tag |
|---|---|---|
| Not by the stop itself. Ownership is static in the cfg: a stopped M7 LM does not hand its resources to AP-NS. Linux can use a display resource only if the cfg already grants the AP agent its permissions (and TRDC allows its domain). On stock `mx95evk` it does, because the AP-NS agent owns them | S1 `configs/mx95evk.cfg`; section 3 last row | read from source (S1); for mx95evk |
| In a **shared** configuration (AP-NS and the M7 both with rights on the same DC/LDB resources), Linux could in principle program the hardware after the M7 is stopped. Nothing prevents two drivers writing the same registers while the M7 runs: SM permissions gate SCMI calls and TRDC gates bus access per domain, not "who currently drives" | inferred |
| In a **split** configuration where the M7 owns the display and Linux has no rights, Linux can take it back only by an SM configuration change, i.e. a new SM image (SM/boot container), which the board rules forbid on the shared board (see [imx95-display-handover.md](imx95-display-handover.md)) | inferred (config facts S1; board rule from that doc) |
| Linux's display drivers bind at boot. After an M7 stop Linux's DRM state still reflects what Linux last committed (Weston holds the display on the board now); it does not learn that another master changed the hardware. A DPU left in the M7's state after the stop would not match Linux's cached state, so Linux would need to re-commit a full modeset | inferred (S2 not read for the DRM driver; kernel DRM behaviour in general) |
| remoteproc has no display hook: `imx_rproc` neither saves nor restores DPU state and has no notifier for a display client | read from source (S2 `imx_rproc.c`, no such reference in the functions read) |

## 6. What a fault in the M7 does

**SM side.**

| Row | What the source shows | Source | Tag |
|---|---|---|---|
| An M7 lockup, an M7 `SYSRESETREQ` and a WDOG5 expiry are each delivered to the SM as an interrupt (`CM7_LOCKUP_IRQHandler`, `CM7_SYSRESETREQ_IRQHandler`, `WDOG5_IRQHandler`) which call `FaultHandler` with `DEV_SM_FAULT_M7_LOCKUP`, `_M7_RESET`, `_WDOG5`. The M7 core's own reset is therefore not automatic: the SM reacts | S1 `devices/MIMX95/sm/dev_sm_handlers.c` | read from source (S1) |
| `FaultHandler` builds a reset record (`DEV_SM_REASON_FCCU`, the fault id) and calls `DEV_SM_FaultComplete`; if the reaction fails it completes a **whole-system reset** (`DEV_SM_SystemRstComp`) | S1 `dev_sm_handlers.c`, `FaultHandler`; `devices/MIMX95/sm/dev_sm_fault.c`, `DEV_SM_FaultComplete` | read from source (S1) |
| `LMM_FaultComplete` looks the fault up in `SM_LM_FAULT_DATA` and acts: `LMM_REACT_LM_RESET` calls `LMM_SystemLmReset(..., warm=false, graceful=false)` (forced shutdown and boot of the LM); `LMM_REACT_LM_SHUTDOWN` a forced shutdown; `LMM_REACT_FUSA` returns an error and leaves the fault pending. A board hook `BRD_SM_FaultReactionGet` may alter this and was not read | S1 `sm/lmm/lmm_fault.c`, `LMM_FaultComplete`, `LMM_FaultReactionGet` | read from source (S1) |
| **For mx95evk** `M7_LOCKUP`, `M7_RESET`, `WDOG5` and `SW1` map to `LMM_REACT_LM_RESET` on LM 1 (the M7); `SW0` to `FUSA`; AP faults `WDOG3`, `WDOG4`, `SW2` reset LM 2. The cfg lines are `FAULT_M7_LOCKUP OWNER, reaction=lm_reset` etc. in the M7 LM block. Each reaction is confined to its own LM | S1 `configs/mx95evk/config_lmm.h` (`SM_LM_FAULT_DATA`), `configs/mx95evk.cfg` | read from source (S1); for mx95evk |
| The M7 LM is declared `LM1 name="M7", rpc=scmi, boot=2, skip=1, did=4, safe=seenv` and owns `WDOG5` | S1 `configs/mx95evk.cfg` | read from source (S1); for mx95evk |
| So an M7 crash or watchdog bite, **if** the M7's firmware armed WDOG5 and the cfg is like mx95evk, ends in an LM reset: the M7 is shut down by `LMM_DoShutdown` (stop list: `CPU_M7P`, `PD_M7` off) and **booted again** by `LMM_DoBoot` from its configured boot image (`boot=2`, the M7 image in the container). It does not return to a Linux-loaded image | inferred (reaction path read; no run) |
| A crash that is none of lockup, SYSRESETREQ or WDOG5 (e.g. a hang with interrupts masked and no watchdog armed) raises no SM event | inferred |

**What that means for a restart under Linux.**

| Row | Basis | Tag |
|---|---|---|
| Linux is **not told**. `imx_rproc` has no source of crash reports for this SoC: its only `rproc_report_crash(..., RPROC_WATCHDOG)` call is in the SCU reboot notifier (`imx_rproc_partition_notify`), registered only on the SCU branch of `imx_rproc_detect_mode`. The M7 resets under the SM while the remoteproc state still says `running` | S2 `drivers/remoteproc/imx_rproc.c` (`imx_rproc_partition_notify`, `imx_rproc_detect_mode`; function-level) | read from source (S2) |
| `rproc_trigger_recovery` acts only from state `crashed`, and the `recovery` sysfs file (default "enabled") cannot create that state. Nothing in the i.MX95 path sets `crashed`, so `echo recover > recovery` is a no-op there. `RPROC_FEAT_ATTACH_ON_RECOVERY` is set only on the SCU branch | S2 `remoteproc_sysfs.c` `recovery_store`; `remoteproc_core.c` `rproc_trigger_recovery`, `rproc_crash_handler_work` (the core file was only partly read; those two rows are from the fetch summary); `imx_rproc.c` `imx_rproc_detect_mode` | read from source (S2), partial |
| After an SM-side LM reset the M7 reboots into the **container's** image (or none, if the cfg has no boot image). If Linux had loaded a different ELF through remoteproc, that image is gone; Linux still shows `running`, and a later `stop` goes through the same CPU_STOP | inferred |
| The remoteproc driver also does not reload the ELF: the only restart Linux knows is `stop` followed by `start`, which rewrites TCM/DDR from the ELF and starts at its `.interrupts` address | read from source (S2, `imx_rproc.c:393-438`, `:440-483`, `:711-747` from the load doc) |
| The kernel's SCMI layer at this tag carries no CPU or LMM vendor protocol: `drivers/firmware/arm_scmi/` has `imx-sm-bbm.c` and `imx-sm-misc.c` only, and `imx95.dtsi` has no cm7 node (boards add their own). `imx_rproc` makes no SCMI call, so there is no Linux-visible notification of an LM reset | S2 directory listing and `imx95.dtsi` (summary for the tail) | read from source (S2), summary only |

**Zephyr side (what the M7 firmware itself does).**

| Row | Source | Tag |
|---|---|---|
| Default fatal-error handler: `k_sys_fatal_error_handler` logs, then either `sys_reboot(SYS_REBOOT_WARM)` (if `CONFIG_RESET_ON_FATAL_ERROR`) or `arch_system_halt`, which locks interrupts and spins forever. `CONFIG_RESET_ON_FATAL_ERROR` is a `bool` with no default in its entry, i.e. off unless an app selects it | S3 `kernel/fatal.c:22-33` (halt), `:38-52` (handler, `:44-49` the reset branch); `lib/os/Kconfig:135-139` | read from source (S3) |
| The Cortex-M `sys_arch_reboot` (weak) is `NVIC_SystemReset()`, i.e. a `SYSRESETREQ` | S3 `arch/arm/core/cortex_m/scb.c:41-46` | read from source (S3) |
| Chain on the M7 (this combination was not run): a Zephyr fatal error with `RESET_ON_FATAL_ERROR` → `SYSRESETREQ` → SM `CM7_SYSRESETREQ_IRQHandler` → `lm_reset` (for mx95evk). Without that option a fatal error spins with interrupts locked: only a WDOG5 bite (if armed) or an operator action ends it | S3 rows above and S1 section 6 | inferred |
| The M7 device tree has `wdog5` at `0x424b0000`, `nxp,wdog32`, clock `IMX95_CLK_32K`, interrupt 79, `status = "disabled"`; the i.MX95 EVK M7 board sets it `okay` and aliases it as `watchdog0` | S3 `dts/arm/nxp/imx/nxp_imx95_m7.dtsi:1235-1244`; `boards/nxp/imx95_evk/imx95_evk_mimx9596_m7.dts:18`, `:308-310` | read from source (S3) |
| The driver (`wdt_mcux_wdog32.c`) arms the watchdog only when an application installs a timeout and calls `wdt_setup`; with a callback it sets `enableInterrupt`, and the ISR (`:225-`) clears the flags and calls it. Nothing in the SoC code or the board enables it by itself, so **a stock Zephyr M7 image arms no watchdog** and the SM sees no WDOG5 event from it | S3 `drivers/watchdog/wdt_mcux_wdog32.c:202`, `:225-240`; `soc/nxp/imx/imx9/imx95/m7/soc.c` (no `wdog` reference by grep) | read from source (S3) for the code; "arms none" inferred |
| Whether a WDOG5 timeout in WDOG32 hardware resets the core directly or only interrupts the SM is not shown in the sources read. imx-sm treats `WDOG5_IRQHandler` as a fault, which is what S1 shows | S1 `dev_sm_handlers.c`; hardware reset-enable not read | read from source (S1) for the SM side; hardware side open |

## 7. The three questions, answered

| Question | Answer | Tag |
|---|---|---|
| What does a remoteproc stop do to the M7 LM? | `CPU_STOP`: the M7 core is reset (`M7MIX` reset line, WDOG5 reset) and held; `PD_M7` stays on; the LM is not shut down, no stop list runs; M7-owned resources are not released or reassigned. Linux ends `offline` | read from source (S1, S2) for the calls; "stays on" inferred |
| Does DPU/LDB state survive? | Yes by the mechanism, in the stock stop list and a CPU_STOP: neither touches `PD_DISPLAY`. Whatever the M7's driver left stays in force; only a cfg that puts display domain or clocks on the stop list changes that | inferred |
| Can Linux take the display back? | Only if the cfg already gave the AP agent rights; ownership does not move on stop. On the board's shared SM image this means the stock assignment where Linux already owns it (the M7 owns no display resource today) | read from source (S1) + inferred |
| What does an M7 fault do? | SM: lockup, SYSRESETREQ or WDOG5 trigger an LM reset of the M7 only (**for mx95evk**), reboot to the container's M7 image. Linux learns nothing and recovery via remoteproc does not apply. Zephyr by default halts silently and arms no watchdog | read from source (S1, S2, S3) + inferred |

## 8. Consequences for the M2 plan (all inferred)

1. **Stock assignment first.** With the M7 owning no display resource, an M7
   stop or crash cannot blank the display. The risk appears only once a
   configuration moves display resources to the M7.
2. **Two stop paths to test separately** on a dedicated board: `remoteproc`
   stop (CPU_STOP) and SM LM reset (fault or `LMM_RESET`). Their effects on
   `PD_M7` and on an owned display differ (section 3).
3. **A display-owning M7 needs a heartbeat Linux can see.** Nothing in S2
   reports an M7 reset, so the rpmsg log channel
   ([imx95-m7-rpmsg-log.md](imx95-m7-rpmsg-log.md)) or a shared-memory
   counter is the only way Linux would notice an M7 restart.
4. **Decide the stop list.** Whether a crash should leave the last frame on
   screen (keep the stock list) or blank it (add display clocks/domain) is a
   cfg choice with the safety consequence of a frozen image.
5. **Zephyr app settings to choose** if the M7 is to recover itself:
   `CONFIG_RESET_ON_FATAL_ERROR` and an armed WDOG5, accepting that the SM then
   reboots the container's M7 image, not the Linux-loaded one.
6. **Read next (not done here):** `RPC_SCMI_Reset`, `DEV_SM_PowerStateSet`,
   `BRD_SM_FaultReactionGet`, the truncated tail of `CPU_RunModeSet`, the
   Verdin `verdin-imx95.cfg` (stop lists and fault reactions there), and
   Toradex's kernel DT for the cm7 node; plus a line-number pass for S1 and S2.

## 9. What would settle the inferred rows

All need a dedicated i.MX95 board with a display-owning SM configuration and
are outside the shared board's rules: stop and reset the M7 while the DPU
scans out, and check whether the picture persists and whether Linux can
re-commit. No such measurement exists; none is claimed here.
