# i.MX95 M7: what happens to the display when the M7 stops, faults or restarts

Date of this note: 2026-11-28. Scope: SoW §5.1 / §9 M2 (WP3), mixed-criticality
question: if the M7 owns (part of) the display, what do a `remoteproc` stop, a
crash or a restart do to it? Source read only. No board was accessed and
nothing here is a hardware result.

Tags: **read from source** (a pinned file and function, with a line number
where this note could count one) and **inferred** (my deduction; no source
states it). Nothing is **observed** except the two board facts (observed 2026-11-27) quoted from
[imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) in section 2.

## 1. Sources and their limits

| # | Source | Pin | Tag |
|---|---|---|---|
| S1 | NXP imx-sm, <https://github.com/nxp-imx/imx-sm> | tag `lf-6.6.52-2.2.2` = commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` (the same pin as P1 of [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)); files fetched as `https://raw.githubusercontent.com/nxp-imx/imx-sm/lf-6.6.52-2.2.2/<path>` | read from source |
| S2 | NXP `linux-imx`, <https://github.com/nxp-imx/linux-imx> | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (L1 of [imx95-m7-rproc-load.md](imx95-m7-rproc-load.md)); raw files under `https://raw.githubusercontent.com/nxp-imx/linux-imx/lf-6.6.52-2.2.2/` | read from source |
| S3 | Upstream Zephyr, <https://github.com/zephyrproject-rtos/zephyr> | tag `v4.5.0`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` (the `ZEPHYR_TAG` of `scripts/prepare-zephyr.sh`, line 17; read in a local checkout whose `.git/packed-refs` peels `refs/tags/v4.5.0` to that commit) | read from source |
| S4 | Toradex imx-sm fork, <https://git.toradex.com/imx-sm-toradex.git> | commit `9e5555333eb27c75dc670945443a13dfc2760f16` (committed 2026-02-10; the `SRCREV` and the pin of §9 of [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)); files read with `git show 9e5555333eb27c75dc670945443a13dfc2760f16:<path>` in a blob-less clone; line numbers are counted in that output on 2026-11-29. Cited below as "S4 `path:line`" | read from source |

Caveats, stated plainly:

- **The board's own SM.** The board runs Toradex Reference Multimedia
  7.8.0, which builds Toradex's imx-sm fork with `verdin-imx95.cfg`. That
  file is now read at S4 (2026-11-29). The rows that were marked **for
  mx95evk** are each settled below as **Verdin (read from source, S4)** or
  kept with the reason. S4 is the commit the 7.8.0 recipe names; that the
  board's flashed SM is that build is **inferred** (not observed). The
  common-code rows (CPU stop, LM shutdown, fault dispatch) are still cited
  at S1: S4 is a fork of the same code, but S1 and S4 were not diffed, so
  the files re-read at S4 are named where it matters.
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
| The same holds on the **Verdin**: the display resources are AP-NS lines (`:570-572`, `:584`, `:596`, `:614-630`, `:791-795`, `:879`) and the M7 LM block `:334-428` has none | S4 `configs/verdin-imx95.cfg` | Verdin (read from source, S4) |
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
| `CPU_RunModeSet(..., STOP)`: if not already stopped, force the MIX voting logic ON, assert the CPU platform reset (`CPU_ResetSet`; for the M7 `SRC_MixSetResetLine(RST_LINE_M7MIX, ...)`) and reset the CPU's watchdogs (`CPU_WdogReset`; WDOG5 for the M7, `RST_LINE_WAKEUPMIX_WDOG_5`). | S1 `devices/MIMX95/drivers/fsl_cpu.c`, `CPU_RunModeSet`, `CPU_ResetSet`, `s_cpuWdogInfoM7P` | read from source (S1) |
| The tail of `CPU_RunModeSet` for STOP, read at S4 (`devices/MIMX95/drivers/fsl_cpu.c:1079-1196`, function `:978-1206`), when the CPU is not already stopped: force the MIX voting logic ON (`CPU_LpmConfigDeInit(..., ON_ALWAYS)`, `:1084`), mask the CPU's top-level IRQs (`:1089`), reset sleep mode and wake sleeping CPUs (`:1095`, `:1102`), busy-wait until the CPU's MIX is power-ready (`:1108-1115`), inhibit the GPC handshake (`:1118`), **assert** the CPU platform reset and wait for it (`:1124-1132`), reset the CPU's WDOGs (`:1143`), **deassert** the reset and wait (`:1149-1157`), disable the SM IRQs for the CPU (`:1162`), take the CPU out of the MIX voting logic (`ON_NEVER`, `:1168`), re-init peripheral LPIs (`:1174`), reset the CPU semaphore (`:1180`), restore the GPC handshake (`:1186`) and clear LP compute (`:1192`). No power-domain off appears in it; `CPU_WaitSet(..., true)` is **not** called in the STOP case (it is only in START, `:1008`, `:1044`) | S4 `devices/MIMX95/drivers/fsl_cpu.c:978-1206` | read from source (S4) |
| So a remoteproc stop **pulses the M7's platform reset (assert then deassert) and its WDOG reset, and powers no domain**; `PD_M7` stays powered, the LM's state stays "booted" and no stop list runs. Whether the core is then *held* (rather than released to run from ROM/vector) depends on a CPUWAIT state this function does not set; that is not read here | the rows above | inferred (S1/S4 read, no run) |
| TF-A then issues `RESET_AGENT_CONFIG` for agent `"M7"` (base protocol). `RPC_SCMI_Reset(scmiInst)`, read at S4, loops over all agents whose `scmiInst` matches and calls `RPC_SCMI_BaseDispatchReset(g_scmiConfig[scmiInst].lmId, agentId, true)` for each, stopping at the first error (`sm/rpc/scmi/rpc_scmi.c:448-472`; loop `:453-468`, call `:459-460`). It touches SCMI agent state only; no CPU, clock or power call. That `RESET_AGENT_CONFIG` itself reaches this function is **not** shown (the base-protocol handler was not read); its only caller is `LMM_RpcReset` (`sm/lmm/lmm.c:267-277`, call at `:277`), itself called from `sm/lmm/lmm_sys.c:1088` (the `LMM_DoShutdown` path; header comment `sm/rpc/scmi/rpc_scmi.h:238`: "only called from LMM_RpcReset() when an LM is powered off or reset"), all read at S4 (grep over `sm/`), so it runs on an LM shutdown or reset and **not** on a remoteproc CPU_STOP. The LMM dispatch hook only clears that agent's notification masks, and the CPU hook reverts a reset vector the agent had set (both from the tool's summary of the unread tail of `rpc_scmi_lmm.c` / `rpc_scmi_cpu.c`) | [imx95-sm-linux-interfaces.md](imx95-sm-linux-interfaces.md) section 3; S1 `sm/rpc/scmi/rpc_scmi_{lmm,cpu}.c` (summary) | read from source (S1), summary only |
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
| The M7 stop list on the **Verdin** is `CPU_M7P` (stop order 1) then `PD_M7` (power off, order 2): no clock, no reset, no other domain. The same lines appear for `msel` 0, 1 and 2: `PD_M7 start=1, stop=2` and `CPU_M7P start=2, stop=1` at `:346-347`, `:353-354`, `:358-359`; the LM block is `LM1 name="M7", ... boot=2, skip=1` at `:334`. This is identical to the earlier `mx95evk` reading. The generated `config_lmm.h` for the Verdin was not read; the cfg is the source | S4 `configs/verdin-imx95.cfg:334`, `:346-347`, `:353-354`, `:358-359` | Verdin (read from source, S4) |
| `DEV_SM_PowerStateSet`, which the `PD_M7` power-off ends in, read at S4: OFF is refused with `SM_ERR_POWER` while any child domain is powered (`!PWR_AnyChildPowered`, `:199`, `:210`); otherwise it clears the MIX transaction blocking (`:202`), runs `DEV_SM_PowerDownPre` and, if that succeeds, `SRC_MixSoftPowerDown` (`:203-205`). ON requires the parent powered (`:178`, else `SM_ERR_POWER` `:195`). A reserved domain returns `SM_ERR_NOT_FOUND` (`:169-171`). It has no per-LM vote of its own; the MAX vote of the previous row decides whether it is called (that last link is inferred, `lmm_power.c` was not re-read at S4) | S4 `devices/MIMX95/sm/dev_sm_power.c:165-221` | read from source (S4); vote link inferred |
| Power-domain state is a per-LM vote aggregated with **MAX**: an LM's stop clears only its own vote, so a domain another LM still votes for stays on | S1 `sm/lmm/lmm_power.c`, `LMM_PowerStateSet` | read from source (S1) |
| Ownership of resources (SCMI permission tables, TRDC) is generated from the cfg and fixed. No code that releases or hands M7-owned resources to another LM on stop was found in the files read (not a whole-tree search) | S1 files above | read from source (S1), negative result |

## 4. Does DPU and LDB state survive an M7 stop?

No source states this for the DPU and LDB; the answer is built from where the
reset and the power-off land.

| Row | Basis | Tag |
|---|---|---|
| A remoteproc stop (CPU_STOP) resets `RST_LINE_M7MIX` and WDOG5 only. The DPU, LVDS and display clocks sit in `DISPLAYMIX` with `PD_DISPLAY`, a different domain from `PD_M7`, per [imx95-display-power.md](imx95-display-power.md) and the `displaymix.cfg` read at S1 (imx95-sm-display-lm.md section 2). So the stop does not reset or power down the DPU/LDB | inferred (S1 read; no source says the reset line has no display reach) |
| An LM shutdown or reset with the **Verdin** stop list (`CPU_M7P`, `PD_M7`; S4 `configs/verdin-imx95.cfg:346-347`) powers down `PD_M7` only. The display domain is not in that list, so it survives (the shipped M7 LM does not own it anyway: no display, pixel, LDB, DSI or DISPLAYMIX line in `:334-428`, per §9.4 of [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)) | Verdin (read from source, S4); consequence inferred |
| If a configuration gave the M7 the display and **kept** the stock stop list (CPU, `PD_M7`), the display domain, pixel clocks and LDB would not be switched off by an LM shutdown or reset either. The DPU would keep fetching the last committed frame from DDR until a driver stops it (the fetch is in hardware; `PD_DISPLAY` stays on). The frame buffer is DDR the M7 does not own exclusively and is not cleaned by the SM | inferred |
| If that configuration instead **added** `PD_DISPLAY` or the display clocks to the M7 stop list (the design option "stop list tears the display down"), the display would go dark at every M7 stop, crash or restart | inferred; a design choice in the cfg, not a fixed behaviour |
| The DPU's own register state after the M7's stop is whatever the M7 driver left. A restarted M7 driver cannot assume the DPU is idle, nor that it is running. Stale shadow-load or command-sequencer state is possible but nothing read says so | inferred |
| Scan-out needs the pixel clock and PLL (`DISP*PIX`, `LDB_PLL`, `VIDEO_PLL1`). These are SM-held clocks: an M7 stop does not disable them unless on its stop list; an `LMM_SS_CLK` entry would | read from source (S1, `LM_ProcessStop`) for the mechanism; the rest inferred |

## 5. Can Linux take the display back afterwards?

| Row | Basis | Tag |
|---|---|---|
| Not by the stop itself. Ownership is static in the cfg: a stopped M7 LM does not hand its resources to AP-NS. Linux can use a display resource only if the cfg already grants the AP agent its permissions (and TRDC allows its domain). On the Verdin it does: the AP-NS agent owns `DC`, `DC0`, `DC1` and the 14 `DC_*` sub-blocks, `BLK_CTRL_DISPLAYMIX`, `LVDS`, `MIPI_DSI`, `MIPI_PHY` and `VIDEO_PLL1`, and has `ALL` on `CLOCK_DISP1PIX`..`CLOCK_DISP3PIX` and `LDB_PLL` | S4 `configs/verdin-imx95.cfg:596` (`BLK_CTRL_DISPLAYMIX`), `:614-630` (`DC*`), `:570-572`, `:584`, `:791`, `:794-795`, `:879` (the `AP-NS` agent is `SCMI_AGENT2` at `:556`; line numbers re-checked in the S4 file on 2026-11-29); section 3 last row | Verdin (read from source, S4) |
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
| `LMM_FaultComplete` looks the fault up in `SM_LM_FAULT_DATA` and acts: `LMM_REACT_LM_RESET` calls `LMM_SystemLmReset(..., warm=false, graceful=false)` (forced shutdown and boot of the LM); `LMM_REACT_LM_SHUTDOWN` a forced shutdown; `LMM_REACT_FUSA` returns an error and leaves the fault pending. A board hook `BRD_SM_FaultReactionGet` may alter this (read next row). Line numbers at S4: `LMM_FaultComplete` `:55-127` (reaction switch `:77-114`, `LMM_REACT_LM_RESET` `:93-96`, `FUSA` `:104-107`), `LMM_FaultReactionGet` `:132-159` (table lookup `:150-151`, board hook `:154`) | S1 `sm/lmm/lmm_fault.c`, `LMM_FaultComplete`, `LMM_FaultReactionGet`; S4 `sm/lmm/lmm_fault.c:55-159` | read from source (S1, S4) |
| `BRD_SM_FaultReactionGet` on the Verdin build (the Verdin `Makefile` links `brd_sm_tdx_common.o`, `boards/tdx-verdin-imx95/sm/Makefile:61-62`) only **prints** the reaction (`Reset LM %u` etc., `printf` then `BRD_SM_ResetRecordPrint`) and returns `SM_ERR_SUCCESS`; it assigns neither `*reaction` nor `*lm`, so it does not change the cfg's reaction. An unknown reaction value returns `SM_ERR_INVALID_PARAMETERS`. The custom board fault handler `BRD_SM_CustomFault` returns success and does nothing | S4 `boards/tdx-common/sm/brd_sm_tdx_common.c:241-288` (hook), `:293-297` (custom fault) | read from source (S4) |
| On the **Verdin** `M7_LOCKUP`, `M7_RESET`, `WDOG5` and `SW1` are owned by LM1 with `reaction=lm_reset`; `SW0` has `reaction=fusa`. The AP LM: `SW2` and `WDOG4` are `lm_reset` but **`WDOG3` is `sys_reset`**, which differs from the `mx95evk` reading that all three AP faults reset LM 2. The SM LM: `SW3` `grp_reset`, `SW4` and `DRAM` `sys_reset`. The M7 reactions stay confined to the M7 LM. That the generated `SM_LM_FAULT_DATA` follows these cfg lines is inferred (`config_lmm.h` for the Verdin was not read) | S4 `configs/verdin-imx95.cfg:422-426` (M7), `:537-539` (AP), `:326-328` (SM) | Verdin (read from source, S4); generated table inferred |
| The M7 LM is declared `LM1 name="M7", rpc=scmi, boot=2, skip=1, did=4, safe=seenv`, and owns `WDOG5` (`:407`), `M7P` (`:388`) and `LPUART3` | S4 `configs/verdin-imx95.cfg:334`, `:407` | Verdin (read from source, S4) |
| So an M7 crash or watchdog bite, **if** the M7's firmware armed WDOG5, ends in an LM reset: the M7 is shut down by `LMM_DoShutdown` (stop list: `CPU_M7P`, `PD_M7` off) and **booted again** by `LMM_DoBoot` from its configured boot image (`boot=2, skip=1`, `:334`: the M7 image in the container, skipped if there is none; the Verdin container is inferred to have none, so the reboot would leave the M7 without an image). It does not return to a Linux-loaded image | inferred (reaction path read; no run) |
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
| Chain on the M7 (this combination was not run): a Zephyr fatal error with `RESET_ON_FATAL_ERROR` → `SYSRESETREQ` → SM `CM7_SYSRESETREQ_IRQHandler` → `M7_RESET` fault → `lm_reset` (Verdin, S4 `configs/verdin-imx95.cfg:423`; the `SYSRESETREQ`-to-`M7_RESET` mapping is from the S1 handler rows). Without that option a fatal error spins with interrupts locked: only a WDOG5 bite (if armed) or an operator action ends it | S3 rows above and S1 section 6 | inferred |
| The M7 device tree has `wdog5` at `0x424b0000`, `nxp,wdog32`, clock `IMX95_CLK_32K`, interrupt 79, `status = "disabled"`; the i.MX95 EVK M7 board sets it `okay` and aliases it as `watchdog0` | S3 `dts/arm/nxp/imx/nxp_imx95_m7.dtsi:1235-1244`; `boards/nxp/imx95_evk/imx95_evk_mimx9596_m7.dts:18`, `:308-310` | read from source (S3) |
| The driver (`wdt_mcux_wdog32.c`) arms the watchdog only when an application installs a timeout and calls `wdt_setup`; with a callback it sets `enableInterrupt`, and the ISR (`:225-`) clears the flags and calls it. Nothing in the SoC code or the board enables it by itself, so **a stock Zephyr M7 image arms no watchdog** and the SM sees no WDOG5 event from it | S3 `drivers/watchdog/wdt_mcux_wdog32.c:202`, `:225-240`; `soc/nxp/imx/imx9/imx95/m7/soc.c` (no `wdog` reference by grep) | read from source (S3) for the code; "arms none" inferred |
| Whether a WDOG5 timeout in WDOG32 hardware resets the core directly or only interrupts the SM is not shown in the sources read. imx-sm treats `WDOG5_IRQHandler` as a fault, which is what S1 shows | S1 `dev_sm_handlers.c`; hardware reset-enable not read | read from source (S1) for the SM side; hardware side open |

## 7. The three questions, answered

| Question | Answer | Tag |
|---|---|---|
| What does a remoteproc stop do to the M7 LM? | `CPU_STOP`: the M7 core is reset (`M7MIX` reset line, WDOG5 reset) and held; `PD_M7` stays on; the LM is not shut down, no stop list runs; M7-owned resources are not released or reassigned. Linux ends `offline` | read from source (S1, S2) for the calls; "stays on" inferred |
| Does DPU/LDB state survive? | Yes by the mechanism, in the stock stop list and a CPU_STOP: neither touches `PD_DISPLAY`. Whatever the M7's driver left stays in force; only a cfg that puts display domain or clocks on the stop list changes that | inferred |
| Can Linux take the display back? | Only if the cfg already gave the AP agent rights; ownership does not move on stop. On the board's shared SM image this means the stock assignment where Linux already owns it (the M7 owns no display resource today) | read from source (S1) + inferred |
| What does an M7 fault do? | SM: lockup, SYSRESETREQ or WDOG5 trigger an LM reset of the M7 only (Verdin, S4 `configs/verdin-imx95.cfg:422-426`), reboot to the container's M7 image if the boot container holds one (the Verdin container is inferred to hold none, §9.4 of [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)). Linux learns nothing and recovery via remoteproc does not apply. Zephyr by default halts silently and arms no watchdog | read from source (S1, S2, S3) + inferred |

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
6. **Read since (2026-11-29, S4):** `RPC_SCMI_Reset`, `DEV_SM_PowerStateSet`,
   `BRD_SM_FaultReactionGet`, the tail of `CPU_RunModeSet` and the Verdin
   `verdin-imx95.cfg` stop lists and fault reactions (sections 3 and 6).
   **Still open:** Toradex's kernel DT for the cm7 node, the Verdin's generated
   `config_lmm.h`, the base-protocol `RESET_AGENT_CONFIG` handler, and a
   line-number pass for the S1 and S2 rows that still cite functions only.

## 9. What would settle the inferred rows

All need a dedicated i.MX95 board with a display-owning SM configuration and
are outside the shared board's rules: stop and reset the M7 while the DPU
scans out, and check whether the picture persists and whether Linux can
re-commit. No such measurement exists; none is claimed here.
