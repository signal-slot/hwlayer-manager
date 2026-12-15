# i.MX95 M2: blocker report for Zephyr display ownership on the M7 (DRAFT)

**Draft, as of the integration tip, 2026-11-29 (first written 2026-11-28).
Later board runs update it.**
Update 2026-11-29: the Verdin System Manager config has since been read
(host-only source read, tagged **read from source**), and B1 and B3 now cite
its verdict, [imx95-verdin-sm-config.md §9.5](imx95-verdin-sm-config.md#95-verdict).
Nothing in it is a new finding. It collects what the merged documents of this
repository already record, so that SoW §5.1 / WP3 ("if firmware, resource
assignment or drivers block it, write an evidence-based blocker report plus a
runnable reduced-scope bring-up") has one page to start from.

Board: Toradex Verdin iMX95 on a Mallow carrier, 10.1" LVDS panel, Reference
Multimedia Image 7.8.0, kernel 6.6.157-7.8.0 (not Torizon). Scope: M2 only.
No claim here is about another SoC, and nothing here is a claim toward M1 or M3.

## How to read this report

- Every row names the repository document that records the fact, quotes it,
  and keeps **that document's own tag**: **observed** (with its date, e.g. 2026-11-27),
  **read from source** (with the pin the document gives) or
  **inferred**. The "Doc date" column is the date the document gives for
  itself. This report adds no fact of its own and re-tags nothing.
- **Confirmed** means a merged document records it as observed or read from
  source, for the thing it is about. **Unconfirmed** means the documents
  record it only as inferred, or record that the source needed was not read.
  The verdict for each blocker says which.
- Where two documents disagree, §8 lists the disagreement. This report does
  not resolve it.
- Only the integration tip was read. Documents that other items are still
  changing are cited as they stand at the tip; a later edit may change a
  quote.
- Nothing on the board was run for this report. The only observed records in
  the repository are the two read-only Linux-side snapshots
  [observed-2026-11-27.txt](imx95-zephyr/observed-2026-11-27.txt) and
  [observed-2026-11-28.txt](imx95-zephyr/observed-2026-11-28.txt); both were
  taken on 2026-11-27 (the second file name carries the planner's date). They
  show what Linux holds. They show no M7 run, no scanout, no VSYNC and no
  latch ([m2-status.md](m2-status.md), the paragraph "Hardware: no M2 item is done on hardware").

## 1. Summary

| # | Blocker | Verdict | Inside the board rules to remove? |
| --- | --- | --- | --- |
| B1 | The SM/LM assignment gives the DPU, LDB, display clocks and display power domain to Linux (§2) | **Confirmed from source for the Verdin's shipped config** (`verdin-imx95.cfg` at the Toradex pin, read 2026-11-29; [§9.5](imx95-verdin-sm-config.md#95-verdict)). That the board runs that SM build is inferred. Not observed on hardware | No. Needs an SM image, which lives in the eMMC boot area |
| B2 | Linux holds and uses the display now (§3) | **Confirmed** (observed 2026-11-27) | Partly. Unbinding Linux's drivers is within the letter of the rules but does not give the M7 access |
| B3 | Linux cannot start the M7 through remoteproc on the shipped SM (§4) | **No-go, read from source / inferred** ([§9.5](imx95-verdin-sm-config.md#95-verdict) item 1): no `CPU_M7P` line for AP-S or AP-NS, only `LMM_1 NOTIFY`. The denial itself was **not observed**: no start was attempted | No. Needs an SM change (B1) or a boot container carrying an M7 image; both are boot-area writes |
| B4 | Upstream Zephyr has no LDB/LVDS driver, and its DPU driver is single-plane, blocking and has no latch event (§5) | **Confirmed** (read from source) | Yes for host work. An out-of-tree driver is writable; running it still needs B1 |
| B5 | Memory and bus access: TRDC rules, the DPU's bus-master reach and the scanout carve-out (§6) | **Unconfirmed**. TRDC/DID rules are unread. With B1 as read, the M7 would hold no DPU in any case | Carve-out choice is host work |
| B6 | Stream split: the DPU's two display streams cannot be divided between Linux (A55) and the M7 to get around B1 (see [imx95-dpu-stream-split.md](imx95-dpu-stream-split.md) §6) | **Not possible with the shipped software; possible only with SM, Linux dpu95/LDB and Zephyr driver changes (X1-X6)** (inferred, 2026-11-29; no board access) | No. X1, X2, X3 and X6 need boot-container, kernel or rootfs changes; it is a larger change than a whole hand-over |

Reduced-scope path if B1 stays: [imx95-m7-reduced-scope.md](imx95-m7-reduced-scope.md)
(§7).

## 2. B1: System Manager (SM) logical-machine assignment

**What blocks.** Under the Verdin's shipped config, as read on 2026-11-29,
every display resource (`DC` and its sub-blocks, `LVDS`, `BLK_CTRL_DISPLAYMIX`,
the video PLL, the pixel clocks, `LDB_PLL`) belongs to the A55/Linux agent
AP-NS. The M7's logical machine LM1 lists none, so the M7 cannot be granted
the display by any action on the M7 or on Linux. `PD_DISPLAY` has no line of
its own and follows the display resources to AP-NS.

| Evidence | Document | Tag and date | Doc date |
| --- | --- | --- | --- |
| `verdin-imx95.cfg` at Toradex `imx-sm-toradex` commit `9e5555333eb27c75dc670945443a13dfc2760f16`: AP-NS `DC OWNER, test` (l. 614), `DC0` (615), `DC1` (616), the 14 sub-block lines `DC_2DBLIT` to `DC_YUV3` all `OWNER` (617-630); `BLK_CTRL_DISPLAYMIX OWNER` (596); `LVDS OWNER` (791); `MIPI_DSI OWNER` and `MIPI_PHY OWNER` (794, 795); `VIDEO_PLL1 OWNER` (879); `CLOCK_DISP1PIX`, `CLOCK_DISP2PIX`, `CLOCK_DISP3PIX` `ALL` (570-572); `LDB_PLL ALL` (584) | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4, verdict in [§9.5](imx95-verdin-sm-config.md#95-verdict) item 2 | read from source | 2026-11-29 |
| LM1 `M7` (`rpc=scmi, boot=2, skip=1`, DID 4, l. 334) holds `M7P OWNER` (388), `PD_M7 test` (403), `IRQSTEER_M7 OWNER` (391), `LPUART3 OWNER, test` (396), `MU5_A`, `MU7_B`, `MU8_B` (399-401) and its own memory: `M7MIX DATA` (416, 417) and `DDR EXEC 0x080000000-0x089FFFFFF` (418). "Any display, pixel, LDB, DSI, DISPLAYMIX or display PD entry in LM1: none in 334-428" | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.3, §9.4 | read from source | 2026-11-29 |
| The Verdin file differs from `mx95evk.cfg` in the same tree by 24 insertions and 21 deletions (GPIO, CAN, UART, RTC, WDOG); "None of the changes touches a `DC*`, `LVDS`, `MIPI_*`, `BLK_CTRL_DISPLAYMIX`, display clock, PLL, `CPU_M7P`, `M7P` or `LMM_*` line" | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.2 | read from source | 2026-11-29 |
| Verdict: "Can the display belong to the M7? Not with this SM image." Scanout from the M7 "would need a rebuilt SM (`m33_image`) and boot container" and "is **not possible on the shared farm board**" | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) [§9.5](imx95-verdin-sm-config.md#95-verdict) item 2 | read from source (the lines); inferred (the board-rule consequence, and that the board runs this SM build, §9.1) | 2026-11-29 |
| The DPU's blit unit 9 sits in the same DPU window and power domain, so it "is blocked the same way" | [imx95-dpu-blit.md](imx95-dpu-blit.md) §3.4 row on SM rights, §5 | read from source; that blit has no separate assignment is inferred | 2026-11-28 |
| Re-run of the ownership script on the same `verdin-imx95.cfg` at `9e5555333eb27c75dc670945443a13dfc2760f16`: all display rows (DPU and sub-blocks, `BLK_CTRL_DISPLAYMIX`, `LVDS`, `MIPI_DSI`, `MIPI_PHY`, pixel clocks, `LDB_PLL`, `VIDEO_PLL1`) are LM2 / AP-NS; LM1 (M7) has none; `CPU_M7P` has no row in LM2, only `LMM_1 NOTIFY`. "This agrees with §9.5 ... and does not contradict it". The `PD_DISPLAY` bundling follows the display resources (the doc marks that as inferred); it compared only two files at one fork commit, not NXP's file | [imx95-verdin-sm-owners.md](imx95-verdin-sm-owners.md) §3, §5, §6 | read from source (the rows); inferred (the `PD_DISPLAY` bundling, and any difference from NXP's `af1e3702` file) | 2026-11-29 |

The rows below are the earlier, NXP-config evidence, kept as it was. The rows
above corroborate them for the Verdin; they do not replace them.

| Evidence | Document | Tag and date | Doc date |
| --- | --- | --- | --- |
| "Every display resource (DC and all sub-blocks, LVDS, DSI, DISPLAYMIX block control, video PLL, pixel and LDB clocks, and with them `PD_DISPLAY`) is in the AP-NS agent, and LM1 has none (read from source for `mx95evk`; inferred for Verdin)." | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §5 | read from source, NXP imx-sm tag `lf-6.6.52-2.2.2` = commit `af1e37026c6ba19cdca98fd6e91494efd3e7b5ec` (`mx95evk.cfg`); inferred for Verdin | 2026-11-28 |
| "`configs/verdin-imx95.cfg` file **could not be read** from this node ... every conclusion about the Verdin drawn from them is **inferred for Verdin**." Toradex builds its own fork with `SYSTEM_MANAGER_CONFIG = "verdin-imx95"` | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §1, §2.1 | read from source (the recipe); the cfg itself not obtained | 2026-11-28 |
| Stock assignment table: LM1 `M7` has `M7P`, `IRQSTEER_M7`, `LPUART3` and similar, "**no** display, pixel clock, LVDS or DSI entry"; `DC*`, `LVDS`, `BLK_CTRL_DISPLAYMIX`, `VIDEO_PLL1` are `OWNER` of the AP-NS agent; `CLOCK_DISP*PIX` and `LDB_PLL` are `ALL` for AP-NS | [imx95-sm-display-lm.md](imx95-sm-display-lm.md) §2 | read from source (imx-sm@af1e3702, NXP `mx95evk`); the doc says the rows are about NXP's config, not the Verdin's | 2026-11-28 |
| `PD_DISPLAY`: under `mx95evk` the M7 agent has no `pdPerms[PD_DISPLAY]`; `POWER_STATE_SET` needs at least `SET`, otherwise `SM_ERR_DENIED`. "Under `mx95evk`, the M7 cannot switch the display domain at all." | [imx95-display-power.md](imx95-display-power.md) §4 | read from source (rows); the consequence is inferred | 2026-11-28 |
| Display clocks: the M7 can read rates, parents and state with no permission; "M7 under stock: enable any display clock: **No**, `SM_ERR_DENIED`"; set rate or parent: "**No**" | [imx95-display-clocks.md](imx95-display-clocks.md) §5 | read from source (NXP imx-sm, same pin); Verdin SM equality inferred | 2026-11-28 |
| "No NXP config gives the display to an M7 LM that runs next to Linux." `mx95alt` is the only one where the M7 reaches the display, and there the M7 and A55 share one LM | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §1 | read from source (S1); "no isolation" inferred | 2026-11-28 |
| The board's SM identity is only "SCMI v2.1, vendor `NXP:IMX`, firmware version 0x23e". "The version does not name a cfg." There is no sysfs or debugfs entry for the cfg name, LM names or states | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §1; [observed-2026-11-28.txt](imx95-zephyr/observed-2026-11-28.txt) | observed 2026-11-27 | 2026-11-28 (feasibility); snapshot run 2026-11-27 |
| M7 start and stop from the A55 side is also assignment-dependent: AP-NS has only `LMM_1 NOTIFY` and no `CPU_M7P` line in the AP-S or AP-NS API blocks | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §4 | read from source (the absence); inferred for Verdin | 2026-11-28 |

**Verdict.** **Read from source for both NXP's `mx95evk` and the Verdin's
shipped `verdin-imx95.cfg`** (2026-11-29): the display is AP-NS's and the M7
has no display right. **Inferred**: that the SM image inside this board's
BSP 7.8.0 is the one at that Toradex commit (the pin is a mirror branch head,
not the 7.8.0 tag, [§9.1](imx95-verdin-sm-config.md#91-pin)). **Not
observed on hardware**: no M7 access to a display resource was attempted.

**What would change the verdict.** A different SM build: a config with the
display lines moved into LM1 (as drafted in
[imx95-sm-display-lm.md](imx95-sm-display-lm.md), not built), a Toradex edit
to the display or M7 sections after the pin read, or a board that in fact
runs a different SM than the one read. Installing any of these means writing
the boot container in the eMMC boot area, which this project's board rules do
not allow, so none can be tried on the farm's shared board.

**What would unblock it.**

| Action | Inside the board rules? | Source |
| --- | --- | --- |
| Read `configs/verdin-imx95.cfg` at the fork SRCREV | Done 2026-11-29 (above). Remaining host-only reading: the BSP 7.8.0 pin of the SM ([§9.1](imx95-verdin-sm-config.md#91-pin)) | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §7, §9 |
| An SM cfg that moves the display lines to LM1 and gives the M7 agent `PD_DISPLAY`, `CLOCK_DISP1PIX`, `LDB_PLL` (drafted, not built, not validated) | **No.** The SM image is in the boot container; the board rules forbid writing the eMMC boot partitions. "A bad SM image can also leave the board unbootable" | [imx95-sm-display-lm.md](imx95-sm-display-lm.md) §3, §6 (inferred design); [imx95-display-handover.md](imx95-display-handover.md) §7: mechanism (a) "forbidden; owner only" (inferred) |
| A dedicated board with a recovery path independent of the eMMC boot area and a fallback copy of the stock container | A board-owner decision, outside this farm's shared board. The handover doc lists it as the question for the owner | [imx95-sm-display-lm.md](imx95-sm-display-lm.md) §6; [imx95-display-handover.md](imx95-display-handover.md) §7 |
| An M7 `PD_DISPLAY` vote alone (one-token cfg change) keeps the domain powered while Linux uses it | No, still an SM rebuild. It also "does not stop Linux from resetting or reprogramming the blocks inside the mix" | [imx95-display-power.md](imx95-display-power.md) §4 (inferred) |

## 3. B2: Linux holds the display

**What blocks.** Linux runs the DPU, the LDB channel for the panel, the pixel
link, the display power domain and the display clocks, with Weston active.
Two masters on one DPU is not a supported state, and the M7 has no grant to
take it from Linux (B1).

| Evidence | Document | Tag and date | Doc date |
| --- | --- | --- | --- |
| "Linux holds the DPU (`nxp,imx95-dpu`, `okay`, `imx95-dpu` DRM device on minor 0, fb0), the LDB (`fsl,imx95-ldb`, channel 0 `okay`), the pixel link and the DISPLAYMIX CSRs. Weston was active before and after the snapshot" | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §1 ("Observed on the board") | observed 2026-11-27 | 2026-11-28 |
| "Linux scans out and runs on the display power domain (`display` `on`, DPU `active`), and the DISP AXI (800 MHz), APB (133 MHz) and OCRAM (400 MHz) clocks are enabled" | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §1 | observed 2026-11-27 | 2026-11-28 |
| The raw lines: DPU registered as DRM device ("Initialized imx95-dpu"), `fb0`, DPU power state `active`, Weston `active` at start and end | [observed-2026-11-27.txt](imx95-zephyr/observed-2026-11-27.txt) | observed 2026-11-27 | run 2026-11-27 |
| "Observed (2026-11-27): on this board the DPU is not available to a Zephyr driver. It is held by Linux with the display powered, and its interrupts are routed through Linux's tree." Which irqsteer lines reach the M7 "was not observed" | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §5 | observed 2026-11-27 | 2026-11-28 |
| Power: "On the shared board with stock-like SM permissions, the M7 can neither keep the display domain on nor switch it"; if Linux votes `PD_DISPLAY` off, the mix loses power and the DPU interrupts stop | [imx95-display-power.md](imx95-display-power.md) §7 | inferred | 2026-11-28 |
| Two display-side Linux findings in the snapshots: one DPU, one `ldb` node, one pixel link and one display power domain "are all held by one Linux driver instance"; a `Failed to create device link` line from the LDB did not stop the display coming up | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §4, §3 | observed 2026-11-27 | 2026-11-28 |
| Ways to hand the display over, against the rules. (a) SM cfg change: forbidden. (b) DT overlay in the boot partition: forbidden. (b') runtime overlay: "no configfs in the NXP tree; R5", not available. (c) sysfs unbind of the DPU and LDB drivers: "no under stock SM; yes only after (a)" for the M7 programming the DPU, "allowed but risky". (d) sharing, the M7 renders and Linux scans out: allowed, "not an M2 scanout proof" | [imx95-display-handover.md](imx95-display-handover.md) §7 | read from source (kernel and imx-mkimage pins in the doc); verdicts inferred | 2026-11-28 |

**Verdict.** Confirmed: Linux holds the display today (observed 2026-11-27).
The snapshots are not an ownership proof for the M7
([m2-status.md](m2-status.md), M2-01 row, "Evidence" cell: "the verdict stays open").

**What would unblock it.** Linux must let go and the M7 must be granted the
route, and the second needs B1.

| Action | Inside the board rules? | Source |
| --- | --- | --- |
| Runtime unbind of the DPU and LDB drivers through sysfs, with Weston stopped and restored | "Allowed but risky": within the letter of R1 to R4, "R5 at risk"; "not for non-owners". It gives the M7 nothing under the stock SM | [imx95-display-handover.md](imx95-display-handover.md) §5, §7 (inferred) |
| Device-tree overlay disabling the display nodes, applied at boot | **No.** Needs a boot-partition or `/boot` change (R1, R3) | [imx95-display-handover.md](imx95-display-handover.md) §4, §7 (inferred) |
| Keep Linux scanning out and have the M7 only render into shared memory (candidate (d)/C) | Yes. Not a Zephyr scanout proof | [imx95-display-handover.md](imx95-display-handover.md) §7; [imx95-m7-reduced-scope.md](imx95-m7-reduced-scope.md) §5 |

## 4. B3: starting the M7 from Linux remoteproc

**What blocks.** The M7 is `offline` and no M7 image is installed
(observed 2026-11-27). Linux `imx_rproc` starts the core through a TF-A SiP call that
uses the SCMI CPU protocol on `CPU_M7P` as the secure AP agent. On the
Verdin's shipped config neither AP-S nor AP-NS holds a right on `CPU_M7P`, so
the start is expected to be denied.

| Evidence | Document | Tag and date | Doc date |
| --- | --- | --- | --- |
| "`CPU_M7P` anywhere outside LM1: none (the only `CPU_M7P` lines are 347, 354, 359)": LM1's own boot list (`PD_M7 start=1, stop=2`; `CPU_M7P start=2, stop=1`). Neither AP-S nor AP-NS has one | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4 | read from source (`verdin-imx95.cfg` at `9e5555333eb27c75dc670945443a13dfc2760f16`) | 2026-11-29 |
| AP-NS has `LMM_1 NOTIFY` (l. 585) only; AP-S has no `LMM_` line. The M7 agent has `LMM_2 ALL` (381) and `SYS ALL` (384), the reverse direction | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4 | read from source | 2026-11-29 |
| `CpuStart` (`rpc_scmi_cpu.c:686`, check 704-709) and `CpuStop` (738, check 756-761) return `SM_ERR_DENIED` below `EXCLUSIVE`; `LmmBoot` (`rpc_scmi_lmm.c:759`), `LmmReset`, `LmmShutdown`, `LmmPowerOn` deny below `PRIV`; `LmmNotify` needs only `NOTIFY` | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4 | read from source (same pin, `sm/rpc/scmi/`) | 2026-11-29 |
| Verdict: "Can the Linux LM start the M7 by remoteproc? No, under this config"; the gate is closed "as **no-go on the shipped SM** (inferred from the source read)". "Nothing was run on a board, so the denial itself is not observed" | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) [§9.5](imx95-verdin-sm-config.md#95-verdict) item 1 | read from source (the lines and checks); inferred (that the generated `cpuPerms` for the M7 are `NONE`, and that the board runs this SM) | 2026-11-29 |
| LM1 is `boot=2, skip=1`: the SM boots it if the boot container holds an M7 image. The Verdin recipe has `IMXBOOT_TARGETS = "flash_a55"`, so none is expected | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.4, §2.1 | read from source (`boot=2, skip=1`, the recipe); inferred (no M7 image in the container) | 2026-11-29 |

**What would change the verdict.** An SM that gives AP-S `CPU_M7P` (NXP's
`configs/other/mx95evkrpmsg.cfg` does, read from source) or `LMM_1 PRIV`, a
boot container with an M7 image, or a different SM build on the board. Each is
a boot-area write, which the board rules do not allow. Only an attempted
start would turn the no-go into an observation, and the repository records
no decision to attempt one.

The rows below are the earlier evidence, from before the config was read.

| Evidence | Document | Tag and date | Doc date |
| --- | --- | --- | --- |
| "Gate: not met. The core is `offline` (observed 2026-11-27), but nothing shows that the System Manager lets the Linux side start or stop `CPU_M7P`. The Toradex SM configuration was not read, and NXP's default `mx95evk` refuses it (read from source)." Check (c) "Not met" | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §8 | observed 2026-11-27 (state); read from source (NXP cfg); gate verdict as the doc states it | 2026-11-28 |
| `remoteproc1` (`imx-rproc`) `offline`, default firmware name; `remoteproc0` is the NPU core; `firmware_class` path empty (writability "not tested"); no M7 file in `/lib/firmware` | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §2, §8; [observed-2026-11-27.txt](imx95-zephyr/observed-2026-11-27.txt) | observed 2026-11-27; re-read read-only in the m7-run2 look, observed 2026-11-28 06:59 UTC (as the feasibility doc dates it) | 2026-11-28 |
| "M7 started from Linux remoteproc: not expected to work under an `mx95evk`-like config (inferred for Verdin) ... Whether `verdin-imx95.cfg` adds `CPU_M7P` or `LMM_1` rights for AP-S or AP-NS ... is the one question that decides the remoteproc gate. It stays **open**." Toradex facts read: `IMXBOOT_TARGETS = "flash_a55"` and no M7 firmware in the machine config | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §5 | read from source (Toradex recipe); the rest inferred | 2026-11-28 |
| The 6.6 `imx_rproc` start path is the SiP call; "`imx_rproc_detach()` returns `-EOPNOTSUPP`"; Linux's SCMI node has no 0x80 (LMM) or 0x82 (CPU) protocol. The kernel driver variant on the board is still to be confirmed by dmesg | [imx95-m7-rproc-load.md](imx95-m7-rproc-load.md) (start, stop and detection; "What m7-run must check", item 1) | read from source (linux-imx `lf-6.6.52-2.2.2`, as that doc pins it); board variant not yet checked | 2026-11-28 |
| Boot-address and ELF-fit risks: a Zephyr ELF has no `.interrupts` section, and any segment outside the ITCM/DTCM windows or the M7 memory-regions fails "bad phdr da". TCM writes happen from Linux before the SiP START; "whether AP-NS may write the M7 TCM under the Toradex SM config is unknown ... can take Linux down (inferred)" | [imx95-m7-rproc-load.md](imx95-m7-rproc-load.md) (boot address; "What m7-run must check", items 4 and 5) | read from source (rows); the crash risk inferred | 2026-11-28 |
| Outcome of the two M7 run items: both skipped, nothing loaded, nothing changed on the board. "Check (c) ... therefore stays open, and no planner decision accepts a single `start` attempt as that evidence" | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §8 ("M7 run (skipped 2026-11-28)", "m7-run2 outcome") | observed 2026-11-28 (the read-only look); the skip is a recorded outcome | 2026-11-28 |

**Verdict.** **No-go on the shipped SM, read from source and inferred**
([§9.5](imx95-verdin-sm-config.md#95-verdict) item 1). It is not an observed
failure: the core was never asked to start, and the board's SM build is not
shown to match the file read. The older "not met" gate wording in the rows
above predates the config read.

**What would unblock it.**

| Action | Inside the board rules? | Source |
| --- | --- | --- |
| Close gate check (c) by reading the Verdin SM cfg (same action as B1) | Done 2026-11-29: closed as no-go (inferred) | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §7 item 1 (inferred plan); [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) [§9.5](imx95-verdin-sm-config.md#95-verdict) |
| A planner decision that one `start` attempt (now expected to be denied; it could only turn the inferred no-go into an observation) of a harmless image on the offline core is itself the evidence | The Linux-side steps (a `firmware_class` path under `/tmp`, the remoteproc `firmware` and `state` attributes) "need no persistent change (inferred)" and write nothing to the rootfs, the U-Boot environment or the eMMC boot partitions. The doc names the remaining risk: a start that works with a bad image followed by a refused stop, and "the farm has no remote power control for this board". Not decided in any merged document | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §2, §8 |
| An SM config granting the A55 side `CPU_M7P` (NXP's `configs/other/mx95evkrpmsg.cfg` does for AP-S) | No. It is an SM image change (B1). NXP states `configs/other` is "delivered as is and not maintained or tested" | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §1 |

Even if the start works, the documents say it only supports an M7 hello and
an ownership probe, not scanout ([imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md)
§8: "It does not put a Zephyr image on the display").

## 5. B4: drivers

Related, not a driver gap: Zephyr's SCMI client at `v4.5.0` matches the NXP
SM's protocol versions for the protocols the planned read-only probe uses
(Base, Power, System, Clock, Pinctrl) and has no LMM client (read from source
and inferred, [imx95-scmi-protocol-compat.md](imx95-scmi-protocol-compat.md)
§5, 2026-11-28). That document predates the Verdin config read, so its
transport rows are for `mx95evk`; the Verdin file does show the M7 agent
`SCMI_AGENT0` on `mu=9` (read from source,
[imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.3).

**What blocks.** Two gaps in upstream Zephyr, both read from source: no
driver for the LVDS route the Verdin's panel uses, and a DPU driver that does
not offer what the engine needs for latch reporting or overlay.

| Evidence | Document | Tag and date | Doc date |
| --- | --- | --- | --- |
| "No LDB/LVDS driver/binding was found ... the Mallow-carrier LVDS panel path through the DISPLAYMIX LDB is not covered by upstream Zephyr; a reduced-scope bring-up would need either a DSI-to-LVDS bridge path (not part of this board, **not examined**) or an out-of-tree LDB driver" | [imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md) §7 | read from source (Zephyr `main` `e53873cbd0ef45d63ef9ded1a45d10717e7c71d7`, `hal_nxp` `1a8937f3f8dfe5c68f59cc2a0c0c0fccdb096650`); the consequence inferred | 2026-11-28 |
| The board's panel is `panel-lvds` on LDB channel 0 and its DSI node is `disabled` | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §6 (B5 row) | observed 2026-11-27 | 2026-11-28 |
| "No LDB, LVDS CSR, PHY, pixel-link or interleaver node, binding or driver exists in upstream Zephyr"; the HAL carries NXP's LDB directories but "no Zephyr driver or SoC code references them" | [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) §5.1 | read from source (via the cited sibling notes) | 2026-11-28 |
| An out-of-tree LDB driver is a design only: L0 to L9 estimated at "about 8-13 working days, **inferred**", "**not measured**". "L10 is the real risk: nothing in this note shows the M7 can reach any of these registers or clocks on the Verdin" | [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) §8 | inferred (estimates); not measured | 2026-11-28 |
| Latch reporting: the DPU driver enables only the ExtDst0 shadow-load interrupt; "records nothing else: no timestamp, counter or callback"; `display_write` blocks on a semaphore with `K_FOREVER`; "the framework hook exists ... but the DPU driver does not implement it" | [imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md) §5, §8(a) | read from source (same pins); the needed changes inferred | 2026-11-28 |
| Base-address discrepancy: the ISR and enable call use a hard-coded base that differs from the devicetree `reg` base by `0x380000`. "**Unresolved** ... either ... another alias of the same block ... or a latent bug ... that would leave the ISR never seeing a flag and the first `display_write` blocked forever. It must be settled on hardware or with the reference manual" | [imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md) §5 | read from source; explanation inferred, unresolved | 2026-11-28 |
| The DPU interrupt is delivered only if a board enables the display irqsteer (disabled in the Zephyr dtsi); "the SM must allow the M7 to take the interrupt (**not examined**)" | [imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md) §5, §8(a) item 6 | read from source (`disabled`); the need inferred | 2026-11-28 |
| Overlay: the pipeline is fixed (one fetch unit into one layer blend into one external destination), the display API has no plane concept, no z-order, alpha or scaling is reachable, and only RGB565, RGB888 and ARGB8888 are offered | [imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md) §8(b) | read from source for the pipeline and formats; the rest inferred | 2026-11-28 |

**Verdict.** Confirmed as gaps in upstream source at the pins above. They are
not a hardware result. Whether a custom driver would work on the board is
**unconfirmed**, and the LDB design note says so itself.

**What would unblock it.**

| Action | Inside the board rules? | Source |
| --- | --- | --- |
| An out-of-tree Zephyr LDB module (binding, register layer, SCMI clock/power glue) built on the host at the pinned upstream Zephyr | Yes, host work. The doc leaves open whether it lives out of tree or goes upstream ("**NOT decided**"). The module `zephyr-drivers/imx95_ldb` is now in the tip and host-built on Zephyr v4.5.0 on 2026-12-15 (host build, not run on any board; [m2-status.md](m2-status.md), M2-10 row) | [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) §8 |
| A non-blocking commit, a latch event with a timestamp and frame number, the ISR base taken from the devicetree, and a multi-plane extension of the DPU driver | Yes, host work. Using it needs B1 and B5 to be resolved on the board | [imx95-m7-dpu-driver.md](imx95-m7-dpu-driver.md) §8 (inferred) |
| Reference manual access to settle the LDB register questions and the base discrepancy | Not a board-rule question. The LDB note records "RM access (**not** known to be available)" | [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) §8 (L1) |
| Run the driver on the Verdin | Needs B1 (the M7's grants), B3 (a start) and B5 | [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) §6, §8 |

## 6. B5: memory and TRDC

**What blocks.** A scanout buffer needs memory that Linux does not allocate,
that the M7 may write and that the DPU may fetch. The documents find a
candidate carve-out, but whether the DPU's bus transactions and the M7's
accesses are permitted rests on TRDC and domain-ID rules that no document has
read.

| Evidence | Document | Tag and date | Doc date |
| --- | --- | --- | --- |
| The only DDR the Verdin DT reserves for the M7: a 16 MiB `no-map` region at the bottom of DDR, listed in the `remoteproc-cm7` node's `memory-region`; "the 26 MiB beyond `m7_reserved` lies in `linux_cma`'s range, so that board's window is too large for this DT" (Zephyr's `m7/ddr` board claims 42 MiB) | [imx95-m7-memory-map.md](imx95-m7-memory-map.md) §2 | read from source (the 7.8.0 kernel source "K" the doc names); the reading is inferred; "not a board observation" | 2026-11-28 |
| Region-by-region DPU fetch verdict: DDR in `m7_reserved` "**expected yes**" (inferred); TCM "**not found**"; OCRAM "**not found**". "Whether the DPU transactions are permitted there depends on whose domain they carry (EVK: A55 grants do not list `0x80000000-0x87FFFFFF`)" | [imx95-m7-memory-map.md](imx95-m7-memory-map.md) §3 | read from source (grants, 40-bit DMA mask); verdicts inferred | 2026-11-28 |
| "Whether the DPU may bus-master into `m7_reserved` under the Verdin SM configuration, and whether it can reach any M7MIX address (**not found**)" | [imx95-m7-memory-map.md](imx95-m7-memory-map.md) §6 | not found | 2026-11-28 |
| "A DPU-side check before any claim: that the DPU transactions may read `0x80000000-0x80FFFFFF` under the Verdin SM config. The EVK excerpt suggests the A55-owned DPU may not; the answer decides whether Linux must hand the DPU to the M7's logical machine first" | [imx95-m7-memory-map.md](imx95-m7-memory-map.md) §5 | inferred | 2026-11-28 |
| "Which DID the DPU masters under, and are TRDC rules in place? **Open**"; "TRDC/DID rules are unread" | [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §6; [m2-status.md](m2-status.md) (M2-09) | open; no tag | 2026-11-28 |
| Without TRDC rights for the M7 domain, "the first register write faults"; "Nothing about the Verdin's TRDC set-up was read" | [imx95-m7-ldb-driver.md](imx95-m7-ldb-driver.md) §4.3 | inferred | 2026-11-28 |
| Framebuffer placement rules: use DDR, never TCM, until a probe shows the DPU can fetch from it; place buffers "inside a carve-out Linux does not map or allocate (a `no-map` region)"; "whether the DPU belongs to the M7 at all, is the ownership question". The stock driver does no cache maintenance; the costs are "not measured" | [imx95-m7-fb-memory.md](imx95-m7-fb-memory.md) §7, §8, §9 | inferred (design note); observed 2026-11-27 for the Linux reserved-memory list it quotes | 2026-11-28 |
| Linux-side limits on loading into M7 DDR: segments may go only to the TCM windows or to memory-regions not named `vdev*`; "an address outside those fails with 'bad phdr da'" | [imx95-m7-memory-map.md](imx95-m7-memory-map.md) §2 ("Further facts") | read from source (`imx_rproc.c`) | 2026-11-28 |
| SM side: the M7's DDR grant overlaps the A55 non-secure grant for part of one window. "how the SM resolves it is not known" | [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §4; [imx95-sm-display-lm.md](imx95-sm-display-lm.md) §2 | read from source (the overlap, NXP `mx95evk`); the resolution is unknown | 2026-11-28 |

**Verdict.** **Unconfirmed.** The carve-out is a documented candidate
(inferred). Whether the DPU or the M7 may use it is open, because the TRDC
and DID rules were not read and the Verdin SM config was not obtained.

**What would unblock it.**

| Action | Inside the board rules? | Source |
| --- | --- | --- |
| Read the TRDC/DID setup for the DPU and the display blocks (host-only source reading), and the Verdin SM config for the M7's memory grants | Yes. Not done: [m2-status.md](m2-status.md) M2-09 says "TRDC/DID rules are unread" | [imx95-m7-memory-map.md](imx95-m7-memory-map.md) §6; [m2-status.md](m2-status.md) (M2-09) |
| Fix the carve-out in the board's Zephyr devicetree to match the Linux carve-out, with the nocache first-bring-up option | Yes, host work. It is a contract with the Linux DT, which this farm cannot change | [imx95-m7-memory-map.md](imx95-m7-memory-map.md) §5 (inferred); [imx95-m7-fb-memory.md](imx95-m7-fb-memory.md) §8 |
| A new carve-out in Linux's device tree, or a changed SM memory grant | No. A DT change is a boot-chain write (R1, R3), and a grant change is an SM image change (B1) | [imx95-sm-display-lm.md](imx95-sm-display-lm.md) §3, §6 (inferred) |

## 7. Reduced-scope path

If B1 is not lifted, the repository's runnable fallback keeps the display with
Linux and asks what the M7 can still prove:
[imx95-m7-reduced-scope.md](imx95-m7-reduced-scope.md). Its own words: "It is
a fallback, not parity with the Linux result and not M2." Its three
candidates are A (an M7 read-only probe of DPU register ownership), B (the
engine on the M7 with the plan reported over a log channel) and C (the M7
renders into shared memory and Linux scans out an overlay). All need B3 (a
start of the M7 from remoteproc), so B3 is the first thing to settle for any
board work. The doc's statements about what a step proves are inferred and
"everything below is not measured" (2026-11-28).

## 8. Where the documents disagree

Noted, not resolved.

| # | Disagreement | Where |
| --- | --- | --- |
| D1 | **Size of the `rsc-table` reserved region. Settled in the other docs; the earlier 1 MiB figure is stale.** [imx95-m7-fb-memory.md](imx95-m7-fb-memory.md) §7 now gives `rsc-table@88220000` as `0x1000` (4 KiB), tagged observed 2026-11-27 (snapshot `reg` bytes) and also read from source in the Toradex 7.8.0 kernel (`imx95-verdin.dtsi:182-185`). [imx95-m7-rproc-load.md](imx95-m7-rproc-load.md#notes-for-other-documents) records the snapshot `reg` as `00000000 88220000 00000000 00001000` (4 KiB, observed 2026-11-27) and that the earlier 1 MiB statement was corrected. [imx95-m7-memory-map.md](imx95-m7-memory-map.md) §2 reads 4 KiB in the kernel source (read from source, confirmed 2026-11-28) and says there is no known mismatch with the snapshot; it does not re-check the running board. [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §3 records 4 KiB, and [observed-2026-11-27.txt](imx95-zephyr/observed-2026-11-27.txt) shows a size word of `0x1000`. The three docs now agree on 4 KiB; the 1 MiB figure is no longer current (checked against those docs 2026-12-08; board not re-read). The 1 MiB `vdevbuffer` is a different region | fb-memory, memory-map, rproc-load, feasibility |
| D2 | **State of the Toradex SM config.** [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) (header and §3) says no Toradex `imx-sm` fork was found and `git.toradex.com/imx-sm.git` does not exist. [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §2 reads from the Toradex recipe that the fork is `imx-sm-toradex` with `SYSTEM_MANAGER_CONFIG = "verdin-imx95"`, but could not read its cfg. The two agree that the cfg was not read; they differ on whether a fork exists. **Since 2026-11-29** [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9 has read the cfg and a fork exists (`imx-sm-toradex`), so the feasibility doc's statement is out of date on that point (read from source) | feasibility, verdin-sm-config |
| D3 | **Remoteproc gate: "open" or "no-go".** [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §5 says the gate "stays **open** until P4 is read". [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §8 (m7-run2 outcome) says the sm-config-read handoff said "to treat the gate as no-go" and that check (c) stays open. [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §9.5 has since closed it as no-go (inferred); this report follows §9.5 and counts no failed start, because none was attempted | verdin-sm-config, feasibility |
| D4 | **Pin for the SM source.** [imx95-sm-display-lm.md](imx95-sm-display-lm.md) §1 pins meta-imx at `e1ec1a20d573e3913f4ad90fa36546ed2bc87715`; [imx95-verdin-sm-config.md](imx95-verdin-sm-config.md) §2 and [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) (S2) pin the same branch at `474d2b45015f73e6b0d77729e2028b00e008f730`. Both give the same imx-sm commit (`af1e37026c6b...`), which all the SM rows depend on | sm-display-lm, verdin-sm-config, feasibility |
| D5 | **Line-number quality of SM citations.** [imx95-display-clocks.md](imx95-display-clocks.md) §1 says its line numbers "are approximate"; [imx95-display-power.md](imx95-display-power.md) §1 says its SM line numbers were checked against a clone and "are exact". Quotes of lines from either should be re-checked with `grep -n` at the pin | display-clocks, display-power |
| D6 | **Which memory region is the M7's seventh `memory-region`.** [imx95-zephyr-feasibility.md](imx95-zephyr-feasibility.md) §3 says the link to the board's 16 MiB region is "inferred (phandles were not mapped)". [imx95-m7-memory-map.md](imx95-m7-memory-map.md) §2 reads it from the kernel source node (`m7_reserved`), not the board | feasibility, memory-map |

## 9. What this report does not claim

- No scanout, VSYNC or latch result exists for the M7 on this board. Nothing
  was run on hardware for M2, and the only board records are Linux-side
  snapshots.
- The M7's inability to start from Linux and to own the display is **read
  from source and inferred**, from the Verdin config at one Toradex commit
  ([§9.5](imx95-verdin-sm-config.md#95-verdict)). It is not observed: no start
  was attempted and no M7 access to a display resource was tried. That the
  board runs that SM build is inferred.
- No evidence from another SoC is used. Rows that cite NXP's EVK configs or
  the NXP Verdin files say so, and are about those files only.
- The M2 comparison with Linux needs a scene run on the M7. None exists
  ([m2-status.md](m2-status.md), M2-07 row, "Evidence" cell).

When a later board run records an observed result for any row above, update
that row's verdict and tag, with the date of the run, and keep the document
that records it as the link.
