# STM32MP257 LTDC: FIFO underrun, transfer error and recovery path, read from one pinned source

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Date: 2026-11-29. Status: **host-only source note. No board, KVM or console was used. Nothing here is `observed`.** Every timing is `not measured`.

## Pinned source

| Item | Value |
| --- | --- |
| Tree | `STMicroelectronics/linux`, branch `v6.18-stm32mp`, commit `3056405e0479330b0889c2a971452bfd10014b70`. This is the pin of [`stm32mp257-ltdc-vblank-source.md`](stm32mp257-ltdc-vblank-source.md). The older notes [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md) and [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md) pin the `v6.6-stm32mp` commit `548f960c059bc4b9165cb69895fd67551f6061ca`; their line numbers differ by a few lines from the ones here |
| File | `drivers/gpu/drm/stm/ltdc.c` (2941 lines), downloaded with `curl` and read with line numbers in this pass: <https://raw.githubusercontent.com/STMicroelectronics/linux/3056405e0479330b0889c2a971452bfd10014b70/drivers/gpu/drm/stm/ltdc.c>. All line numbers below are its lines |
| Not read | `ltdc.h`, the reference manual, the DRM core (`drm_atomic_helper.c`, `drm_debugfs`), and the board's real kernel commit (unknown: the board's kernel may differ from this pin) |

Tags: `read from source` (stated by the code at the pin, at the pin above), `inferred` (reasoned from that code, the DRM core or this repository), `not measured` (a timing).

## 1. Interrupt sources the driver enables

| Source (register bit as named in the source) | Enabled by the driver? | Where | Tag |
| --- | --- | --- | --- |
| `IER_LIE` (line interrupt) | Yes, by `enable_vblank` and by the CRC source; cleared only when neither user remains | `ltdc.c:1455`, `1472` (`IER_LIE` set/clear), `1489`, `1494` (CRC) | read from source |
| `IER_FUWIE` (FIFO underrun warning), `IER_FUEIE` (FIFO underrun error), `IER_TERRIE` (transfer error) | Yes, together, on every CRTC enable: `IER_FUWIE \| IER_FUEIE \| IER_TERRIE` | `ltdc.c:1265` (`ltdc_crtc_atomic_enable`) | read from source |
| `IER_FURIE` (FIFO underrun in rotation) | Only when a plane update programs the rotation path (`GCR_ROTEN`); cleared at CRTC disable | `ltdc.c:1788` (set, in `ltdc_plane_update`), `1298` (cleared in `ltdc_crtc_atomic_disable`) | read from source |
| `IER_RRIE` (register reload) | **No.** Defined and part of `IER_MASK`, never set. `ISR_RRIF` is never tested | defines at `ltdc.c:188`, `199`; `IER_MASK` `192`, used at `2741` | read from source |
| `IER_CRCIE` (CRC error) | **No**, same as `IER_RRIE` (`ISR_CRCIF` never tested) | `ltdc.c:190`, `201` (a grep of the file finds only these defines and `IER_MASK`) | read from source |

Other facts, `read from source`: the bit names are `IER_*` (`185-192`) and `ISR_*` (`196-202`), e.g. `#define IER_FUEIE BIT(6) /* Fifo Underrun Error Interrupt Enable */` (`189`); `FUT_DFT` is 128 (`264`) and is written to `LTDC_FUT` on every CRTC enable when `caps.fifo_threshold` is set, which is true on the MP25 (HW version 0x040100 / 0x040101) (`1274-1275`; caps `2571-2583`, `ldev->caps.fifo_threshold = true;` at `2583`). Probe clears all enables with `IER_MASK` and zeroes the counters (`2741-2750`). The register reload is requested with `LXRCR_VBR` / `SRCR_VBR` and its completion is not waited for, so a reload that does not happen is silent (`read from source`, per the note above).

## 2. What the handlers do

| Step | Behaviour | Where | Tag |
| --- | --- | --- | --- |
| IRQ lines | `nb_irq = 2` on the MP25. Both lines use the hard handler `ltdc_irq` and the threaded handler `ltdc_irq_thread`, `IRQF_ONESHOT` | `ltdc.c:2756-2766` | read from source |
| Hard handler `ltdc_irq` | Reads `LTDC_ISR` into the single field `ldev->irq_status`, writes the same value to `LTDC_ICR` (clears the flags), then wakes the thread | `ltdc.c:1041-1056` (`ldev->irq_status = readl_relaxed(ldev->regs + LTDC_ISR);` `1050`, `writel_relaxed(..., LTDC_ICR)` `1051`) | read from source |
| Two lines, one `irq_status` | Two close interrupts could overwrite each other's status before the thread reads it, so a count could be lost | `ltdc.c:1050`, `1011-1035` | inferred |
| Threaded handler `ltdc_irq_thread` | Only counts, under `err_lock`: `ISR_TERRIF` -> `transfer_err++`, `ISR_FUEIF` -> `fifo_err++`, `ISR_FUWIF` -> `fifo_warn++`, `ISR_FURIF` -> `fifo_rot++`. It prints nothing and has no rate limit. Vblank and page-flip events are handled in the same thread | `ltdc.c:1005-1038` (counters `1026-1035`) | read from source |
| Where the message is printed | **Not in either IRQ handler.** Three `drm_warn(plane->dev, ...)` calls sit at the end of `ltdc_plane_update` (the plane atomic-update path): `ltdc transfer error: %d`, `ltdc fifo rotation error`, and on the MP25 `ltdc fifo underrun: please verify display mode`. Each is followed by clearing its counter | `ltdc.c:2025-2047` (transfer `2026-2029`, rotation `2031-2034`, underrun `2037-2040`) | read from source |
| Consequence for timing | An underrun with no later plane update gives no message. A sustained underrun gives at most one line per plane update. How long the delay is: | same | inferred; delay `not measured` |
| Underrun *warning* (`ISR_FUWIF`) on MP25 | Counted only. The warn counter is compared with the threshold in the `else` branch, taken when `caps.fifo_threshold` is false, so no message on the MP25 | `ltdc.c:2036-2046` (the `else` branch with `fifo_warn >= fifo_threshold` is `2041-2045`) | read from source |

Quoted: `drm_warn(plane->dev, "ltdc fifo underrun: please verify display mode\n");` (`ltdc.c:2038`), `drm_warn(plane->dev, "ltdc fifo rotation error\n");` (`2032`). The `ltdc.c:1005-1038` handler body is `if (ldev->irq_status & ISR_FUEIF) ldev->fifo_err++;` (`1029-1030`) and its three siblings.

### Can a client read the error?

| Channel | Result | Where | Tag |
| --- | --- | --- | --- |
| KMS property, atomic ioctl result, DRM event, uevent | None. The page-flip event is armed on vblank regardless of the counters, so a frame with an underrun still gets its event | `ltdc.c:1005-1038`, `1346-1366` (`drm_crtc_arm_vblank_event` at `1364`); the engine's `read_events` turns only page-flip events into `Latched` (`crates/composition-drm`, `lib.rs:993-1060`) | read from source (driver); inferred (that no other event path carries it) |
| debugfs file of its own | None: `ltdc.c` has no `debugfs_create_*` and no `drm_debugfs_*` call | whole file | read from source |
| debugfs `state` | Yes, indirectly: `.atomic_print_state` on the CRTC prints `transfer_error`, `fifo_underrun_error`, `fifo_underrun_warning`, `fifo_underrun_rotation`, `fifo_underrun_threshold` | `ltdc.c:1522-1533`, hooked at `1544` and `1558` | read from source |
| What the counters mean | Counts since the last matching warning, the last plane update that warned, or the last CRTC disable. Not lifetime values | `ltdc.c:1330-1335`, `2025-2047`, `2746-2749` | read from source |
| `dmesg` | The only text trace (the three strings above); no CRTC, plane or count of events in the underrun line | the `drm_warn` calls | read from source (strings); inferred (that it is the only trace) |

The file that serves the `state` dump is the DRM core's, not the LTDC driver's (`inferred`, DRM core not read here).

## 3. Reset, disable, reload after an error, and later commits

| Claim | Where | Tag |
| --- | --- | --- |
| After an underrun, transfer error or rotation underrun the driver only counts and, at the next plane update, warns. It does not stop the CRTC, reset the controller, clear a layer, change the threshold or schedule a modeset | `ltdc_irq_thread` `1005-1038`, warn block `2025-2047` contain no such call | read from source |
| The threshold is the constant `FUT_DFT`; it is not adapted | `ltdc.c:264`, `1274-1275`, `2750` | read from source |
| The only reset of the block is at probe, and only when `GCR_LTDCEN` is clear (`reset_control_assert` / `deassert`) | `ltdc.c:2727-2729` | read from source |
| So a later atomic commit is **not rejected or altered** because of an earlier underrun: no error flag is consulted in `atomic_check` or `atomic_update` (the counters are only read to print and clear them). The warning is printed as a side effect of that commit | the warn block is inside `ltdc_plane_update`; a grep of the four counters shows no other use | read from source (every use of `transfer_err`, `fifo_err`, `fifo_warn`, `fifo_rot` in the file is in the handler, the warn block, the disable reset, the state print and probe); inferred (the consequence for commits) |
| What the hardware does after an underrun (scan-out continues, a line or frame may be wrong until the FIFO refills) | not in `ltdc.c` | inferred (reference manual not read) |
| The only driver-side clean restart is a modeset: `ltdc_crtc_atomic_enable`, on an already powered block, disables all layers, commits that immediately and clears `GCR_LTDCEN`, then reprograms timing and re-enables `IER_FUWIE \| IER_FUEIE \| IER_TERRIE` and `LTDC_FUT`. The counters are cleared by `ltdc_crtc_atomic_disable`, not by the enable | `ltdc.c:1147-1170`, `1265-1275`, `1281-1344` (counters cleared `1330-1335`) | read from source |
| Enable failures (clock parent, pixel-clock rate, PM resume) print `drm_err` and return from a `void` helper without enabling the controller, while the commit returns 0 | `ltdc.c:1117-1132`, `1167` | read from source (messages, returns); inferred (commit result) |

## 4. What this means for A6 and for trace events

Sources in this repository: `stm32mp257-a6-recovery-analysis.md` analyses the A6 failure. The A6 result of 2026-11-28 is cited from `stm32mp257-board-scenarios-2026-11-28-trace.md` (A6 `FAIL`: 359 commits, 358 ok, 1 error; the engine keeps the on-screen buffers as `Scanning` when a commit is refused while the CRTC is off), kept here as history. The newest scenario record, [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md) (main `eee299cb`, observed 2026-12-08), prints `A6 display-recovery PASS`. The driver side is in [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md).

- **A6 and underrun are separate.** The recorded A6 failure is a refused commit during the CRTC-off phase and buffer state in the engine; nothing in the driver's underrun path can refuse a commit or change buffer state (sections 2 and 3). Whether an underrun happened in that run was not recorded (the run read no `dmesg` or `state` counters). `inferred`.
- **Recovery after loss runs through a modeset.** The A6 recovery commit re-enables the CRTC; per section 3 that path disables all layers, clears `GCR_LTDCEN` and re-arms the error interrupts, so it also clears any stale scan-out error state in hardware. `inferred` from the code read; effect `not measured`.
- **No trace event can carry an underrun.** KMS gives no signal (section 2), so `--trace` has no event for it, and `trace-check` counts (`latched`, commit counts) cannot show one. A run with an underrun can pass every count. `inferred` from the driver (no signal) and the engine (it reads only page-flip events).
- **A trace-side check, if wanted, has to come from outside KMS:** `dmesg` before and after (with a final plane update to flush the warning), or the `state` file counters read before they are cleared by a CRTC disable. Neither is done by the scenario runner today (per the recovery note). This is a proposal, not a fix; `inferred`.
- **X-03 value:** the LTDC counts add no non-NXP evidence about errors; they only show the engine ran on this driver without KMS-visible errors.

## Open questions for a board session (2026-11-29)

1. Which kernel commit does the board run, and does its `ltdc.c` match this pin at `1005-1056`, `1265`, `1330-1335`, `2025-2047`?
2. Does the board's `state` debugfs show non-zero `fifo_underrun_*` after a 1080p run with all three planes active? Read it before any CRTC disable.
3. Does `dmesg` show `ltdc fifo underrun: please verify display mode` during A1-A6 or the session C runs? `not measured`.
4. Is the unwaited register reload (`LXRCR_VBR`) ever late enough to matter under load? `not measured`.
5. Does the second IRQ line ever fire, and can the shared `irq_status` lose a count (section 2)?
6. Did an underrun occur in the A6 run that failed? Re-run A6 with `dmesg` and `state` reads around the loss and recovery.
