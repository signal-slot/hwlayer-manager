# i.MX95: what A55 Linux suspend does to an M7-owned display

Date of this note: 2026-11-29. Scope: SoW §5.1 / §9 M2 (WP3). Source study
only. No board was accessed, nothing was built or run, and **no hardware
claim is made**. Recovery after an M7 crash is out of scope (owned
by the m7-recovery-read item); this note covers
only A55 Linux system suspend and Linux LM reset or shutdown.

Question: if the M7 owned the display route in its own logical machine (LM),
what would an A55 Linux suspend, or a reset of the Linux LM, do to it under
the NXP System Manager (SM)?

Tags: **read from source** (pin in §1) or **inferred**. Nothing here is
**observed**. Function names stand in for line numbers where the fetch used
for this note could not count lines; those rows say "by name" and the
line numbers are therefore not claimed.

## 1. Sources and pins

| ID | Source | Pin |
|---|---|---|
| S1 | NXP imx-sm, <https://github.com/nxp-imx/imx-sm>: `sm/lmm/lmm_sys.c`, `lmm_power.c`, `lmm_clock.c`, `sm/rpc/scmi/rpc_scmi_lmm.c`, `devices/MIMX95/sm/dev_sm_{power,system,cpu}.c`, `devices/MIMX95/drivers/fsl_cpu.c`, `sm/doc/config.md`, `configs/mx95evk.cfg` | tag `lf-6.6.52-2.2.2` = commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec`, the pin of [imx95-sm-display-lm.md](imx95-sm-display-lm.md) §1 |
| S2 | Toradex `imx-sm-toradex`, `configs/verdin-imx95.cfg` (display and M7 rights, read in [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9) | `https://git.toradex.com/imx-sm-toradex.git` at `9e5555333eb27c75dc670945443a13dfc2760f16` |
| S3 | NXP linux-imx, <https://github.com/nxp-imx/linux-imx>: `drivers/remoteproc/imx_rproc.c`, `drivers/firmware/imx/`, `drivers/firmware/arm_scmi/` (incl. `scmi_power_control.c`), `include/linux/scmi_nxp_protocol.h`, `arch/arm64/boot/dts/freescale/imx95.dtsi` | tag `lf-6.6.52-2.2.2` = commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` (the L1 of [imx95-m7-rproc-load.md](imx95-m7-rproc-load.md)) |
| S4 | NXP imx-atf, <https://github.com/nxp-imx/imx-atf>: `plat/imx/imx95/imx95_psci.c`, `imx95_lmm.c`, `imx95_m7.c` | tag `lf-6.6.52-2.2.2` (commit hash not looked up) |

Limits, stated plainly:

- All raw files were read over HTTPS through a fetch helper that returned
  summaries for long files (`config.md`, `rpc_scmi_lmm.c`, `fsl_cpu.c`,
  most of `imx95.dtsi`). Statements resting on such a summary are marked
  "summary" and should be re-read at the pin before anyone relies on them.
- S1 and S3 are NXP's `lf-6.6.52-2.2.2`, not the Toradex 7.8.0 image
  (kernel 6.6.157-7.8.0). Whether the board's SM, TF-A and kernel match them
  is **inferred** only (see the same caveat in
  [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §2 and
  [imx95-m7-rproc-load.md](imx95-m7-rproc-load.md)).
- The Verdin SM configuration (S2) was read; its display and M7 rights are
  those of `mx95evk` ([imx95-verdin-sm-config.md](imx95-verdin-sm-config.md)
  §9.2). The "what is unknown without the Verdin cfg" of the task is
  therefore narrower than it was: the cfg is known, but the SM binary in the
  7.8.0 image is not shown to be built from it (§6).

## 2. Starting point (not repeated here)

In the stock and Verdin configurations the display (`DC*`, `LVDS`,
`MIPI_DSI`, `BLK_CTRL_DISPLAYMIX`, pixel and LDB clocks, `VIDEO_PLL1`) is held
by the AP-NS agent, and the M7 LM holds none of it
([imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4,
[imx95-sm-display-lm.md](imx95-sm-display-lm.md) §2; read from source).
"M7 owns the display" is therefore the **inferred** design of
[imx95-sm-display-lm.md](imx95-sm-display-lm.md), not the shipped state. This
note asks only what SM and Linux would do to such a design. Power-domain and
clock background: [imx95-display-power.md](imx95-display-power.md),
[imx95-display-clocks.md](imx95-display-clocks.md). Whether Linux itself
survives losing the display: `docs/imx95-linux-display-loss.md`
(a sibling item; not yet merged, so not linked).

## 3. What the SM does when an LM suspends

| # | Finding | Source | Tag |
|---|---|---|---|
| 3.1 | `LMM_SystemLmSuspend` only sends a `LMM_TRIGGER_PARM_LM_SUSPEND` notification to the target LM. It changes no power domain, clock or PLL. `LMM_SystemLmWake` is the same with `..._LM_WAKE`. | S1 `sm/lmm/lmm_sys.c`, by name | read from source |
| 3.2 | An LM becomes "suspended" in `LMM_SystemCpuModeChanged` when it is `LMM_STATE_LM_ON` and has no active CPUs; the SM then notifies all LMs. This changes no resources either. `DEV_SM_SystemTick` polls the M7P and A55P CPUs for it. | S1 `lmm_sys.c`, `dev_sm_system.c`, by name | read from source |
| 3.3 | Whole-system `LMM_SystemSuspend` / `LMM_SystemWake` only notify all LMs. | S1 `lmm_sys.c`, by name | read from source |
| 3.4 | No `sleep` or `lm_sleep` key exists in the LM section of `mx95evk.cfg` or in the documented LM keys (`boot`, `skip`, `rtime`, `safe`, `group`, `auto`, `default`, `MODE msel=`, per-resource `start=`/`stop=`). | S1 `sm/doc/config.md` (summary), `configs/mx95evk.cfg` | read from source |
| 3.5 | Consequence: **the SM has no per-LM "sleep" setting that powers a mix down on that LM's suspend.** Nothing in the flows read in 3.1-3.3 touches `DEV_SM_PD_DISPLAY`, the display clocks, or the VIDEO or LDB PLLs. | S1, the absence in the files listed in §1 | read from source (the absence); the claim is limited to the files read, see §6 |

## 4. Shared power domains and clocks across LMs

| # | Finding | Source | Tag |
|---|---|---|---|
| 4.1 | Power state is tracked per LM and aggregated by **MAX**: `s_powerState[domainId][lmId]` is set in `LMM_PowerStateSet`, the new state is the MAX over LMs, then `SM_POWERSTATESET` is called with it. The aggregate is recomputed only when some LM calls the set function; an LM's suspend does not trigger it. | S1 `sm/lmm/lmm_power.c`, by name | read from source |
| 4.2 | `LMM_PowerStateReset` clears the departing LM's entry to OFF, so a domain another LM holds ON stays on. I did not find where it is called. | S1 `lmm_power.c`, by name | read from source (the call site was not found) |
| 4.3 | Clock enables are per LM and aggregated by **OR** (`s_clockState[clockId][lmId]`, `LMM_ClockEnable`): a clock is on while any LM wants it. Clock parent and rate are **not** shared: they pass straight to the device and the last caller wins. | S1 `sm/lmm/lmm_clock.c`, by name | read from source |
| 4.4 | `DEV_SM_PowerStateSet` refuses to turn a domain off while any child domain is powered (`PWR_AnyChildPowered`, error `SM_ERR_POWER`), and refuses to turn one on if the parent is off. Only two states exist, OFF and ON. | S1 `devices/MIMX95/sm/dev_sm_power.c`, by name | read from source |
| 4.5 | Per the config doc, SET rights are aggregated across agents and LMs ("a clock will be on if any agent needs the clock on"). PRIV rights are aggregated per LM by the LMM. EXCLUSIVE gets no aggregation, and the doc names "handing a display over from one LM to another" as its example. | S1 `sm/doc/config.md` (summary) | read from source (summary) |
| 4.6 | Display resources in the shipped cfg are `OWNER` or `ALL` for AP-NS only, so under that cfg the SM would aggregate nothing across LMs for them: there is one holder. In the inferred M7-owned design the votes would come from one LM too, unless Linux keeps a vote (§7). | S2, S1 `configs/mx95evk.cfg`; [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4 | inferred (the design), read from source (the cfg) |

## 5. System-level sleep: what gates it

| # | Finding | Source | Tag |
|---|---|---|---|
| 5.1 | `DEV_SM_SystemIdle` enters system sleep only if no SM-active flag is set and `CPU_SystemSleepStatusGet` reports `CPU_SLEEP_MODE_SUSPEND`; otherwise the SM stays in RUN and executes WFI. `DEV_SM_SystemSleep` re-checks the status. | S1 `dev_sm_system.c`, by name | read from source |
| 5.2 | The gate is the **CPU sleep mode, not the LM state**: the status starts at SUSPEND and takes the lowest mode across CPUs, skipping CPUs that are "sleep forced" (and LP-compute CPUs). `CPU_Init` forces sleep on every CPU except M33P, so a CPU that was never started does not block system sleep. `s_lmState` and `LMM_SystemLmSuspend` are not part of the gate. | S1 `fsl_cpu.c` (summary), `dev_sm_system.c` | read from source (summary) |
| 5.3 | So a **running M7 CPU (not forced to sleep, not in SUSPEND) keeps the whole system out of SUSPEND**, with A55 Linux "suspended" or not. | follows from 5.1-5.2 | inferred |
| 5.4 | `LMM_SystemSleepModeSet` takes the MAX of the sleep modes of all LMs and the OR of their flags. | S1 `lmm_sys.c`, by name | read from source |
| 5.5 | When system sleep does happen, `DEV_SM_SystemSleep` powers down DDRMIX (after DDR retention), NOCMIX and WAKEUPMIX, subject to per-CPU mix LPM settings; the SYSPLL1 chain is disabled only at the "parked" performance level; the VIDEO and AUDIO PLLs only get their bypass setting changed. The M7 clocks are set to stay on in sleep modes (`BLK_CTRL_S_AONMIX_M7_CFG_CORECLK_FORCE_ON_MASK`). No line touches DISPLAYMIX. | S1 `dev_sm_system.c` and the init code, by name | read from source |
| 5.6 | NOCMIX and DDRMIX are the paths to memory and the interconnect that a DPU scanout would use. If the system ever reached SUSPEND with a live DPU, those mixes would be powered down under it; the display would not survive that. That the M7-owned display is incompatible with system SUSPEND follows, but 5.3 says the SM would not enter it while the M7 runs. | S1 as 5.5; the DPU's memory path is from [imx95-m7-memory-map.md](imx95-m7-memory-map.md) | inferred |

## 6. What Linux does to the M7 on suspend

| # | Finding | Source | Tag |
|---|---|---|---|
| 6.1 | `imx_rproc.c` has no `dev_pm_ops`, no suspend or resume function, no runtime PM, and no `.shutdown`. The i.MX95 M7 uses method `IMX_RPROC_SMC`; no SCMI LMM method exists at this tag ([imx95-m7-rproc-load.md](imx95-m7-rproc-load.md) (a), which cites `imx_rproc.h:19-27`, `imx_rproc.c:387-391`). | S3 `imx_rproc.c` | read from source |
| 6.2 | The kernel has no SCMI LMM protocol driver at this tag: `drivers/firmware/imx/` has `sm-bbm.c` and `sm-misc.c`, `scmi_nxp_protocol.h` defines only `SCMI_PROTOCOL_IMX_BBM` (0x81) and `SCMI_PROTOCOL_IMX_MISC` (0x84), and `imx95.dtsi` has no protocol 0x80 node. The A55 kernel therefore cannot issue an LMM suspend, reset or shutdown for any LM; only the SMC route (6.5) exists. See also [imx95-sm-linux-interfaces.md](imx95-sm-linux-interfaces.md). | S3 file listing and headers (`imx95.dtsi`: first 40 % verbatim, rest a summary) | read from source |
| 6.3 | System suspend enters the SM through TF-A's PSCI code, not through `imx_rproc`: `imx_pwr_domain_suspend` sets the A55 resume vector, powers down the cluster, and via the SCMI CPU protocol sets the A55P, NOC and WAKEUP mix low-power modes ("Setup NOC and WAKEUP MIX to power down when Linux suspends") and the wake mask and sleep mode. It makes no call to the M7 and does not name the display. | S4 `imx95_psci.c`, by name | read from source |
| 6.4 | The only system-power call on suspend is conditional on a NETC interrupt being a wake source: `scmi_sys_pwr_state_set(..., SCMI_SYS_PWR_FORCEFUL_REQ, mode)` with a sleep-mode field. It is a system power state request with the sleep-mode bits, not an LMM call. Whether it applies on the Verdin is unknown. | S4 `imx95_psci.c`, by name | read from source; applicability to the Verdin is inferred |
| 6.5 | TF-A's `imx_lmm_handler` handles two SMC sub-functions, `IMX_SIP_LMM_BOOT` and `IMX_SIP_LMM_SHUTDOWN` (graceful). Nothing in `imx95_psci.c` calls them, and no Linux file read here issues them. `imx95_m7.c` handles the `IMX_SIP_SRC_M4_*` calls: `STOP` runs `scmi_core_stop` on the M7 CPU and then an agent reset for the agent named "M7". | S4 `imx95_lmm.c`, `imx95_psci.c`, `imx95_m7.c`, by name | read from source (callers were not searched tree-wide) |
| 6.6 | On a normal Linux suspend, **no read path stops, resets, or suspends the M7 or its LM.** An M7 that Linux did not start is attached as `RPROC_DETACHED` at probe (via `IMX_SIP_RPROC_STARTED`; TF-A returns 1 when the M7 run mode is START or SLEEP), and `imx_rproc_detach` returns `-EOPNOTSUPP` on i.MX95. | S3 `imx_rproc.c`, S4 `imx95_m7.c`, by name | read from source |
| 6.7 | NXP's `scmi_power_control.c` registers on the SCMI system power state notifier: it is the SM that asks Linux to suspend (`SCMI_SYSTEM_SUSPEND` or `SCMI_IMX_SYSTEM_FULL_SUSPEND` leads to `pm_suspend(PM_SUSPEND_MEM)`, for graceful requests only). The kernel does not ask the SM to suspend an LM. | S3 `scmi_power_control.c`, by name | read from source |
| 6.8 | On driver remove, `imx_rproc_remove` calls `rproc_del`, which stops a running remoteproc through `ops->stop`, an SMC STOP that ends in `scmi_core_stop` plus an agent reset (6.5). Whether a `RPROC_DETACHED` M7 is stopped by `rproc_del` was not read. No shutdown or reboot path calls `imx_rproc_stop`; the PSCI reset and off paths use a forceful `scmi_sys_pwr_state_set` with no M7-specific call. | S3 `imx_rproc.c`; S4 `imx95_psci.c`; remoteproc core not read | read from source (driver); the `rproc_del` to `ops->stop` step is inferred |

## 7. Does the display, its power domain and its clocks stay up?

Answer for the **inferred** design in which the M7 LM (not AP-NS) holds the
display resources, derived from §3-§6 and tagged **inferred** throughout and not
measured on the board:

1. **Linux system suspend (A55 only).** The SM does nothing to DISPLAYMIX,
   the display clocks or the PLLs on `LMM_SystemLmSuspend` or on an LM entering
   the suspended state (3.1, 3.2, 3.5). The aggregation is by vote, recomputed
   only on a set call (4.1, 4.3). So, **if** the M7 holds the votes and Linux
   holds none, a Linux suspend leaves the display power domain and clocks as
   the M7 set them. Linux's own drivers would, however, run their normal
   `suspend` path before TF-A is reached, and in the stock design those are
   what turn the display clocks and the power domain off; in an M7-owned
   design Linux must not own those devices at all, which is what
   `docs/imx95-m7-linux-dt-release.md` designs (a
   sibling item, not yet merged, so not linked). That part is outside the SM and not read here.
2. **System sleep.** While the M7 CPU is running and not sleep-forced, the SM
   stays out of SUSPEND (5.1-5.3), so DDRMIX, NOCMIX and WAKEUPMIX are not
   powered down under the DPU. If the M7 stops or sleeps and Linux suspends,
   the system may reach SUSPEND and those mixes go down (5.5, 5.6); the display
   would be lost then. This is the case to avoid by keeping the M7 running.
3. **Linux LM reset or shutdown.** `LMM_SystemLmReset` with `graceful == false`
   runs `LMM_DoShutdown` then `LMM_DoBoot` for that LM only; `LM_ProcessStop`
   applies only the LM's own `stop=` entries (PD off, clock off, CPU stop),
   MAX/OR-aggregated, so a PD or clock the M7 votes for stays on (4.1, 4.3).
   The shipped cfg lists no display `start=` or `stop=` entry for either the
   AP or M7 LM, so a Linux LM reset would not by itself touch the display
   resources. A graceful reset only sends a notification. `LMM_DoShutdown` then
   calls `LMM_RpcReset` on the LM's agents, and whether that clears per-LM votes
   was **not read** (`LmmResetAgentConfig` in `rpc_scmi_lmm.c`).
   S1 `lmm_sys.c`, `lmm_power.c`, `lmm_clock.c`, `mx95evk.cfg`, by name.
4. **Who can do it.** `LmmReset`, `LmmShutdown`, `LmmBoot` need PRIV and reject
   the caller's own LM. In the Verdin cfg AP-NS has only `LMM_1 NOTIFY`, so
   Linux cannot reset the M7 LM through SCMI, while the M7 agent has
   `LMM_2 ALL` and may reset the AP LM
   ([imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4; read from
   source). Together with 6.2 this means a Linux LM reset would come from the
   SM itself (a fault reaction such as `lm_reset`, or the M7 agent), not from
   Linux code.

## 8. Flags and settings that decide it, and what is unknown

Cfg and runtime settings that would decide the outcome (read from source
unless stated):

| Setting | Effect | Where |
|---|---|---|
| Holder and rights of `DC*`, `LVDS`, `BLK_CTRL_DISPLAYMIX`, clocks, `VIDEO_PLL1` (`OWNER`, `ALL`, `EXCLUSIVE`, `SET`) | who votes, and whether votes aggregate | S1 `config.md`, `mx95evk.cfg`; S2 |
| LM `start=` / `stop=` lines for PD, clock, CPU | the only resource changes on LM boot, shutdown, reset | S1 `config.md`, `lmm_sys.c` |
| Fault `reaction=` (`lm_reset`, `sys_reset`; Verdin: `FAULT_WDOG3` is `sys_reset`) | whether a fault resets one LM or the system | S1 `config.md`; S2 diff in [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.2 |
| LM `safe=` and `rtime` | how an LM is shut down and restarted; semantics were not read | S1 `config.md` (summary of key names only) |
| Per-CPU mix LPM settings and CPU sleep mode set by TF-A over the SCMI CPU protocol | which mixes power down at system sleep; the hardware voting by DISPLAYMIX in particular is **not read** | S4 `imx95_psci.c`; S1 `dev_sm_cpu.c` |
| M7 CPU running vs forced sleep | gates system SUSPEND | S1 `fsl_cpu.c` (summary) |

Unknown (not read, or not knowable from source):

1. Whether the Verdin 7.8.0 image's SM, TF-A and kernel are the S1, S3, S4
   builds. The Verdin cfg is the S2 commit, but the SM binary was not tied to
   it ([imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.1).
2. How hardware (GPC and SRC) treats DISPLAYMIX when the A55 sleeps: the
   files that would show it (`fsl_power.c`, `dev_sm_clock.c`, `rpc_scmi_cpu.c`,
   `rpc_scmi_power.c`, `rpc_scmi_sys.c`, `lmm_cpu.c`, `lmm_perf.c`, the board
   sleep hooks and the `device.cfg` entry for `PD_DISPLAY`) were not read.
3. Whether `LmmResetAgentConfig` and `LMM_RpcReset` clear per-LM power and
   clock votes, and where `LMM_PowerStateReset` is called.
4. Which drivers Linux would still bind to display devices in an M7-owned
   design, and what their suspend callbacks do: Linux-side, outside the SM.
5. Line numbers for most S1, S3 (suspend side) and S4 rows: by name only.
6. Any Toradex change to the above (their kernel, TF-A or SM patches): the
   Toradex trees were not read for suspend.
7. The behaviour on the real board: nothing was measured.

## 9. Suggested follow-ups (not done here)

- Re-read the not-read files in §8 at the same pin and count lines.
- If the board is later used: a dated, board-side suspend test belongs to a
  board item under [imx95-m7-runbook.md](imx95-m7-runbook.md), not to this
  note.
