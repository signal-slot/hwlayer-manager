# STM32MP257 LTDC: when the page-flip event is sent, read from source

Date of writing: 2026-11-29. **Nothing here is a measurement and no board was touched.** Every row carries **read from source** (stated by the code, with file, function and line) or **inferred** (a conclusion drawn from it). Nothing on this page says anything about M1, M2 or M3; it supports the non-milestone board figures of SoW §10 (X-04).

## Sources and limits

| Item | Value |
| --- | --- |
| ST tree | `STMicroelectronics/linux`, branch `v6.6-stm32mp`, commit `548f960c059bc4b9165cb69895fd67551f6061ca` (`git ls-remote` 2026-11-29; same commit as [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md)) |
| ST `ltdc.c` | `drivers/gpu/drm/stm/ltdc.c` of that commit, downloaded line-numbered (90373 bytes): <https://raw.githubusercontent.com/STMicroelectronics/linux/548f960c059bc4b9165cb69895fd67551f6061ca/drivers/gpu/drm/stm/ltdc.c>; line numbers below are its lines |
| ST `drv.c` | same commit (7680 bytes); `grep` finds no `platform_get_irq`/`request_threaded_irq` there — the IRQs are requested in `ltdc_load` of `ltdc.c` | read from source |
| Mainline reference | torvalds/linux tag `v6.12`, peeled commit `adc218676eef25575469234709c2d87185ca223a` (`git ls-remote` 2026-11-29): <https://raw.githubusercontent.com/torvalds/linux/adc218676eef25575469234709c2d87185ca223a/drivers/gpu/drm/stm/ltdc.c> (63073 bytes) |
| Companion pages | the threaded handler internals, the error counters and the never-enabled `IER_RRIE` reload interrupt are established in [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md); plane blending in [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md). Cited, not repeated |
| Not read | the LTDC hardware manual (RM0472/PM0718), the DRM core (`drm_atomic_helper.c`, `drm_vblank.c` — the generic vblank timestamp and event-send path is the sibling DRM-core source page of this plan, not yet merged), the device tree interrupt cells |

## 1. The event path of an ordinary page flip

| Step | Where | Tag |
| --- | --- | --- |
| The commit's CRTC `atomic_flush` runs once per atomic commit; it does **not** send the event itself when vblank is available | `ltdc_crtc_atomic_flush`, `ltdc.c:1347-1370` | read from source |
| With an event: `drm_crtc_vblank_get(crtc) == 0` → `drm_crtc_arm_vblank_event(crtc, event)` (1364-1365); only if that ref-get fails → `drm_crtc_send_vblank_event` immediately (1366-1367), both under `event_lock` | `ltdc.c:1360-1368` | read from source |
| An armed event is sent later by the DRM vblank core — in LTDC's case from the threaded IRQ handler: `ISR_LIF` (line event, `ltdc.c:199`) and `ldev->vblank_active` → `drm_crtc_handle_vblank(crtc)`, which delivers the armed event | `ltdc_irq_thread`, `ltdc.c:1005-1039` (`1012-1014`) | read from source |
| `vblank_active` is set only by `ltdc_crtc_enable_vblank` (which also sets `IER_LIE`, 1455-1456) and cleared by `ltdc_crtc_disable_vblank` (1470); the line interrupt therefore only reaches `drm_crtc_handle_vblank` while a vblank user (the armed event, or CRC) holds it | `ltdc.c:1447-1474` | read from source |
| `.get_vblank_timestamp = drm_crtc_vblank_helper_get_vblank_timestamp`, so the event's in-kernel timestamp is the vblank core's computed time, not an LTDC register | `ltdc.c:1544`, `1556` | read from source |
| Hard handler only reads `LTDC_ISR` into one shared `irq_status` field, clears `ICR` and wakes the thread; both of the two MP25 IRQ lines use this handler pair (`IRQF_ONESHOT`) | `ltdc.c:1041-1057`; request loop `2752-2759`, `nb_irq = 2` at `2562`; race caveat in the recovery page | read from source |

**Answer in one line**: on STM32MP257 the LTDC driver sends the page-flip event from the **line event** (`ISR_LIF`/`IER_LIE`) handled in `ltdc_irq_thread` via `drm_crtc_handle_vblank` — **not** from `ltdc_crtc_atomic_flush`, **not** from a reload (`ISR_RRIE`) interrupt, and **not** from any FIFO-underrun interrupt; the reload interrupt `IER_RRIE` is never enabled at all (grep of this file: `#define` + `IER_MASK` only — recovery page).

## 2. Position relative to the shadow-register reload

| Fact | Where | Tag |
| --- | --- | --- |
| STM32MP25 LTDC is `HWVER_40100/40101`, for which `caps.plane_reg_shadow = true` | `ltdc.c:2552-2574` (flag at `2565`) | read from source |
| So the global `SRCR_VBR` writes are **skipped** on this chip: in `atomic_flush` (`if (!plane_reg_shadow)`, 1356-1358) and in `atomic_enable` (1268-1270) | `ltdc.c:1356-1358`, `1268-1270` | read from source |
| The reload actually requested for a plane flip is the **per-layer** `LXRCR_VBR` (mask-write `IMR|VBR|GRMSK ← VBR`) at the end of `ltdc_plane_update` | `ltdc.c:2012-2015` | read from source |
| `SRCR` is "Shadow Reload Configuration"; `VBR` is "Vertical Blanking Reload" — reload is pending until the next vertical blank | `ltdc.c:79`, `173-174`, `253-255` | read from source (bit meaning); inferred (that no code waits for completion) |
| Plane updates run before `atomic_flush` in the default commit tail, so a flip programs `LXRCR_VBR` and arms the event within one commit | generic helper ordering, not read this session | inferred |
| The driver never writes `GC1R_LNIP` (157) or `GC1R_IPP` (159): the line-event position is the hardware default | grep of this file: `#define` lines only | read from source |
| `ltdc_crtc_get_scanout_position` counts the raster from `BPCR`'s active start and returns negative `vpos` before it — the driver models the line event as the **start of the active frame**, with blanking before it | `ltdc.c:1386-1437` (`1399-1401` comment, `1416-1426`) | read from source (computation); inferred (that this fixes the hardware event position) |

Ordering inside one frame, **inferred** from the two rows above: commit → `LXRCR_VBR` pending; at the next vertical blank the layer shadow registers reload; at the following active-frame start `ISR_LIF` fires and the armed event is sent. So the event is sent *after* the reload took effect, in the same frame boundary — the frame that begins at that active start is already fetched with the new addresses. The event and the content flip therefore differ by at most the vertical-blanking time, not by a frame. The hardware manual's exact default line-event position was **not read yet**.

## 3. What that means for commit-to-latched on the STM32MP257F-DK

| Consequence | Tag |
| --- | --- |
| m2scene's `latched` stamp is the time the flip event is *received* in userspace; on this driver that event leaves the kernel at the first active-frame start after the commit, so commit-to-latched ≈ the wait to the next frame start: bounded by ~one refresh period, median ≈ half a period, plus threaded-IRQ, vblank-core and wakeup latency | inferred |
| A commit landing just after a line event reloads one full frame later: late flips show as extra whole refresh periods in the metric, not as small drift | inferred |
| The event fires *before* the new frame has been displayed (only started) and before the DSI/ADV7535 pipeline delay — event-time is an upper bound for "on the panel" by the rest of one frame plus pipeline, which is not measured anywhere | inferred; pipeline delay **not read yet** |
| Distortion cases to watch in raw logs: event sent without frame sync when `drm_crtc_vblank_get` fails (`ltdc.c:1366-1367`, CRTC inactive), and immediate flush on disable (`1338-1344`) — both would produce near-zero commit-to-latched; mode-set paths leave `drm_crtc_vblank_off`/`on` around CRTC disable/enable (`1292`, `1272`) | read from source (code), inferred (that m2scene's normal runs keep the CRTC active) |
| Error IRQs share the handler and `irq_status` (race caveat, recovery page); an underrun burst cannot delay the line-event send path itself — errors only bump counters there | read from source + inferred |
| Bandwidth and power: no instrument on the farm — **not available** | — |

## 4. Compared with mainline v6.12

| Point | ST `v6.6-stm32mp` | mainline `v6.12` | Tag |
| --- | --- | --- | --- |
| Threaded handler | `ISR_LIF` → `handle_vblank` only `if (ldev->vblank_active)` (1012-1014) | `ISR_LIF` → `drm_crtc_handle_vblank` unguarded (712-713) | read from source |
| `atomic_flush` | 1347-1370, skips global `SRCR_VBR` when `plane_reg_shadow`, arm/send-with-fallback | 1029-1054: same condition (1041-1042) and same arm/send (1044-1053), plus a CLUT update (1038) | read from source |
| `HWVER_40100` caps | `plane_reg_shadow = true` (2565) | `plane_reg_shadow = true` (1856, case at 1844) | read from source |
| Plane reload | per-layer `LXRCR_VBR` (2012-2015, 2079-2082) | per-layer `LXRCR_VBR` (1475-1477, 1516-1518) | read from source |
| Net effect on flip-event timing | same for this board: event at the first active-frame start after the pending `LXRCR_VBR` reload | — | inferred |

## 5. Open points — not read yet

- RM0472/PM0718: the exact default position of the line event within the frame (`GC1R_LNIP`/`IPP` reset value) and whether `LXRCR_VBR` reloads at blank start or blank end.
- DRM core semantics of the armed-event send and its timestamp (sibling source page).
- Whether `ltdc_crtc_atomic_enable`'s first frame needs a reload at all (registers written before `GCR_LTDCEN`, 1278-1279 — not traced register by register).
