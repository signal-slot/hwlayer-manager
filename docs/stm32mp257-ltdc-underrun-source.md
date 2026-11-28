# STM32MP257 LTDC: FIFO underrun, transfer error and recovery path, read from one pinned source

Date: 2026-11-29. Status: **host-only source note. No board, KVM or console was used. Nothing here is `observed`.** Every timing is `not measured`.

## Pinned source and a limit of this pass

| Item | Value |
| --- | --- |
| Tree | `STMicroelectronics/linux`, branch `v6.6-stm32mp`, commit `548f960c059bc4b9165cb69895fd67551f6061ca`. This is the commit the LTDC notes [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md), [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md) and [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md) pin. [`stm32mp257-ltdc-vblank-source.md`](stm32mp257-ltdc-vblank-source.md) pins another commit (branch `v6.18-stm32mp`, `3056405e0479330b0889c2a971452bfd10014b70`, cited by function only). This note stays with `548f960c` because that is the pin with line numbers. |
| Files | `drivers/gpu/drm/stm/ltdc.c` (2943 lines) and `ltdc.h` of that commit, e.g. <https://raw.githubusercontent.com/STMicroelectronics/linux/548f960c059bc4b9165cb69895fd67551f6061ca/drivers/gpu/drm/stm/ltdc.c> |
| **Limit** | In this session the sandbox refused every network fetch (the `curl` of the source needed an approval that was not given), so `ltdc.c` was **not re-downloaded**. The line numbers and excerpts below are carried from [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md), whose author read the whole file at this commit. A row tagged `read from source` therefore means "read from source at `548f960c` by that note, not re-read here". A board session or a later pass with network access should re-check the cited lines (see the open questions). |

Tags: `read from source` (stated by the code at the pin, with the carry-over caveat above), `inferred` (reasoned from that code, the DRM core or this repository), `not measured` (a timing).

## 1. Interrupt sources the driver enables

| Source (register bit as named in the source) | Enabled by the driver? | Where | Tag |
| --- | --- | --- | --- |
| `IER_LIE` (line interrupt) | Yes, by `enable_vblank` and by the CRC source; cleared only when neither user remains | `ltdc.c:1447-1474` | read from source |
| `IER_FUWIE` (FIFO underrun warning), `IER_FUEIE` (FIFO underrun error), `IER_TERRIE` (transfer error) | Yes, together, on every CRTC enable: `IER_FUWIE \| IER_FUEIE \| IER_TERRIE` | `ltdc.c:1266` (`ltdc_crtc_atomic_enable`) | read from source |
| `IER_FURIE` (FIFO underrun in rotation) | Only when a plane update programs the rotation path (`GCR_ROTEN`); cleared at CRTC disable | `ltdc.c:1781-1784`, `1299` | read from source |
| `IER_RRIE` (register reload) | **No.** Defined and part of `IER_MASK`, never set. `ISR_RRIF` is never tested | defines at `ltdc.c:191`, `202`; `IER_MASK` `195`, used `2736` | read from source |
| `IER_CRCIE` (CRC error) | **No**, same as `IER_RRIE` (`ISR_CRCIF` never tested) | `ltdc.c:193`, `204` | read from source |

Other facts, `read from source`: the bit names are `IER_*` (`188-195`) and `ISR_*` (`199-205`); `FUT_DFT` is 128 (`267`) and is written to `LTDC_FUT` on every CRTC enable when `caps.fifo_threshold` is set, which is true on the MP25 (HW version 0x040100 / 0x040101) (`1274-1276`, `2552-2574`). Probe clears all enables with `IER_MASK` and zeroes the counters (`2735-2745`). The register reload is requested with `LXRCR_VBR` / `SRCR_VBR` and its completion is not waited for, so a reload that does not happen is silent (`read from source`, per the note above).

## 2. What the handlers do

| Step | Behaviour | Where | Tag |
| --- | --- | --- | --- |
| IRQ lines | `nb_irq = 2` on the MP25. Both lines use the hard handler `ltdc_irq` and the threaded handler `ltdc_irq_thread`, `IRQF_ONESHOT` | `ltdc.c:2751-2762` | read from source |
| Hard handler `ltdc_irq` | Reads `LTDC_ISR` into the single field `ldev->irq_status`, writes the same value to `LTDC_ICR` (clears the flags), then wakes the thread | `ltdc.c:1041-1056` | read from source |
| Two lines, one `irq_status` | Two close interrupts could overwrite each other's status before the thread reads it, so a count could be lost | `ltdc.c:1050`, `1011-1036` | inferred |
| Threaded handler `ltdc_irq_thread` | Only counts, under `err_lock`: `ISR_TERRIF` -> `transfer_err++`, `ISR_FUEIF` -> `fifo_err++`, `ISR_FUWIF` -> `fifo_warn++`, `ISR_FURIF` -> `fifo_rot++`. It prints nothing and has no rate limit. Vblank and page-flip events are handled in the same thread | `ltdc.c:1005-1039` (counters `1028-1035`) | read from source |
| Where the message is printed | **Not in either IRQ handler.** Three `DRM_WARN` calls sit at the end of `ltdc_plane_update` (the plane atomic-update path): `ltdc transfer error: %d`, `ltdc fifo rotation error`, and on the MP25 `ltdc fifo underrun: please verify display mode`. Each is followed by clearing its counter | `ltdc.c:2017-2041` (transfer `2020-2023`, rotation `2025-2028`, underrun `2030-2034`) | read from source |
| Consequence for timing | An underrun with no later plane update gives no message. A sustained underrun gives at most one line per plane update. How long the delay is: | same | inferred; delay `not measured` |
| Underrun *warning* (`ISR_FUWIF`) on MP25 | Counted only. The warn counter is compared with the threshold in the `else` branch, taken when `caps.fifo_threshold` is false, so no message on the MP25 | `ltdc.c:2030-2040` | read from source |

Quoted strings (verbatim from the carried read): `DRM_WARN("ltdc fifo underrun: please verify display mode\n")` (`ltdc.c:2030-2034`), `DRM_WARN("ltdc fifo rotation error\n")` (`2025-2028`).

### Can a client read the error?

| Channel | Result | Where | Tag |
| --- | --- | --- | --- |
| KMS property, atomic ioctl result, DRM event, uevent | None. The page-flip event is armed on vblank regardless of the counters, so a frame with an underrun still gets its event | `ltdc.c:1005-1039`, `1347-1370`; the engine's `read_events` turns only page-flip events into `Latched` (`crates/composition-drm`, `lib.rs:993-1060`) | read from source (driver); inferred (that no other event path carries it) |
| debugfs file of its own | None: `ltdc.c` has no `debugfs_create_*` and no `drm_debugfs_*` call | whole file | read from source |
| debugfs `state` | Yes, indirectly: `.atomic_print_state` on the CRTC prints `transfer_error`, `fifo_underrun_error`, `fifo_underrun_warning`, `fifo_underrun_rotation`, `fifo_underrun_threshold` | `ltdc.c:1523-1534`, tables `1536-1560` | read from source |
| What the counters mean | Counts since the last matching warning, the last plane update that warned, or the last CRTC disable. Not lifetime values | `ltdc.c:1330-1336`, `2019-2041`, `2741-2744` | read from source |
| `dmesg` | The only text trace (the three strings above); no CRTC, plane or count of events in the underrun line | the `DRM_WARN` calls | read from source (strings); inferred (that it is the only trace) |

The file that serves the `state` dump is the DRM core's, not the LTDC driver's (`inferred`, DRM core not read here).

## 3. Reset, disable, reload after an error, and later commits

| Claim | Where | Tag |
| --- | --- | --- |
| After an underrun, transfer error or rotation underrun the driver only counts and, at the next plane update, warns. It does not stop the CRTC, reset the controller, clear a layer, change the threshold or schedule a modeset | `ltdc_irq_thread` `1005-1039`, warn block `2017-2041` contain no such call | read from source |
| The threshold is the constant `FUT_DFT`; it is not adapted | `ltdc.c:267`, `1274-1276`, `2745` | read from source |
| The only reset of the block is at probe, and only when `GCR_LTDCEN` is clear (`reset_control_assert` / `deassert`) | `ltdc.c:2718-2729` | read from source |
| So a later atomic commit is **not rejected or altered** because of an earlier underrun: no error flag is consulted in `atomic_check` or `atomic_update` (the counters are only read to print and clear them). The warning is printed as a side effect of that commit | the warn block is inside `ltdc_plane_update`; no check in the plane or CRTC check path was reported by the carried read | inferred (the check paths were not re-read here) |
| What the hardware does after an underrun (scan-out continues, a line or frame may be wrong until the FIFO refills) | not in `ltdc.c` | inferred (reference manual not read) |
| The only driver-side clean restart is a modeset: `ltdc_crtc_atomic_enable`, on an already powered block, disables all layers, commits that immediately and clears `GCR_LTDCEN`, then reprograms timing and re-enables `IER_FUWIE \| IER_FUEIE \| IER_TERRIE` and `LTDC_FUT`. The counters are cleared by `ltdc_crtc_atomic_disable`, not by the enable | `ltdc.c:1147-1170`, `1190-1276`, `1282-1344` (`1330-1336`) | read from source |
| Enable failures (clock parent, pixel-clock rate, PM resume) print `DRM_ERROR` and return from a `void` helper without enabling the controller, while the commit returns 0 | `ltdc.c:1118-1134`, `1166-1169` | read from source (messages, returns); inferred (commit result) |

## 4. What this means for A6 and for trace events

Sources in this repository: `docs/stm32mp257-a6-recovery-analysis.md` does not exist on this tip, so the A6 result is cited from [`stm32mp257-board-scenarios-2026-11-28-trace.md`](stm32mp257-board-scenarios-2026-11-28-trace.md) (A6 `FAIL`: 359 commits, 358 ok, 1 error; the engine keeps the on-screen buffers as `Scanning` when a commit is refused while the CRTC is off) and from [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md).

- **A6 and underrun are separate.** The recorded A6 failure is a refused commit during the CRTC-off phase and buffer state in the engine; nothing in the driver's underrun path can refuse a commit or change buffer state (sections 2 and 3). Whether an underrun happened in that run was not recorded (the run read no `dmesg` or `state` counters). `inferred`.
- **Recovery after loss runs through a modeset.** The A6 recovery commit re-enables the CRTC; per section 3 that path disables all layers, clears `GCR_LTDCEN` and re-arms the error interrupts, so it also clears any stale scan-out error state in hardware. `inferred` from the code read; effect `not measured`.
- **No trace event can carry an underrun.** KMS gives no signal (section 2), so `--trace` has no event for it, and `trace-check` counts (`latched`, commit counts) cannot show one. A run with an underrun can pass every count. `inferred` from the driver (no signal) and the engine (it reads only page-flip events).
- **A trace-side check, if wanted, has to come from outside KMS:** `dmesg` before and after (with a final plane update to flush the warning), or the `state` file counters read before they are cleared by a CRTC disable. Neither is done by the scenario runner today (per the recovery note). This is a proposal, not a fix; `inferred`.
- **X-03 value:** the LTDC counts add no non-NXP evidence about errors; they only show the engine ran on this driver without KMS-visible errors.

## Open questions for a board session (2026-11-29)

1. Re-download `ltdc.c` at `548f960c` (and at the board's real kernel commit) and re-check the cited lines `1005-1056`, `1266`, `1330-1336`, `2017-2041`. Does the shipped kernel match this pin?
2. Does the board's `state` debugfs show non-zero `fifo_underrun_*` after a 1080p run with all three planes active? Read it before any CRTC disable.
3. Does `dmesg` show `ltdc fifo underrun: please verify display mode` during A1-A6 or the session C runs? `not measured`.
4. Is the unwaited register reload (`LXRCR_VBR`) ever late enough to matter under load? `not measured`.
5. Does the second IRQ line ever fire, and can the shared `irq_status` lose a count (section 2)?
6. Did an underrun occur in the A6 run that failed? Re-run A6 with `dmesg` and `state` reads around the loss and recovery.
