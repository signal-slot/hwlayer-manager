# Release-fence pending window per board display driver, read from source

Scope: for each display driver used by the five boards of plan #430 and, added later, the Forlinx OK3572-C and the Atmark Armadillo X2, when the
release fence signals relative to the return of the commit that took the
buffer off screen, so whether the fence can still be pending when a
non-blocking commit returns and how long. Host reading only. Nothing here ran
on a board, on vkms or in a harness, and no figure here was measured. Every
statement is tagged **read from source** or **inferred**; no statement is
tagged observed. Board figures come later, from the
`release-producer-pending-<board>-<date>` pages. The page makes no claim
about M1, M2 or M3. It contains no board address, host name or credential.

The generic DRM core path (creation of the out-fence, signalling from the
event send, the non-blocking commit worker) is read in
`release-fence-pending-window-source.md`, which is written by another item
and only cited here by name. Where this page needs a core fact it takes it
from [`release-fence-board-sources.md`](release-fence-board-sources.md)
section (a) and says so.

## Which kernel fence it is

Read from source (`crates/composition-drm/src/releasefence.rs`, module
comment and `ReleaseFences::committed`): the release fence of a buffer is the
`OUT_FENCE_PTR` `sync_file` of the commit that replaced the buffer, one per
CRTC per commit, shared by every buffer that commit takes off screen. It is
not a plane fence and not an implicit `dma_resv` fence.

Read from source (`release-fence-board-sources.md`, section (a), citing
`drm_atomic_uapi.c` `prepare_signaling`, `drm_crtc.c`
`drm_crtc_create_fence`, `drm_file.c` `drm_send_event_helper`, `drm_vblank.c`
`send_vblank_event`): that fence is the fence of the CRTC's pending vblank
event and is signalled by the same call that sends the event
(`dma_fence_signal` or `dma_fence_signal_timestamp` inside
`drm_send_event_helper`). Drivers hold no reference to it. So the question
per driver is: which driver code sends the CRTC event, and when.

Read from source (`release-fence-board-sources.md`, section (d), citing
`drm_atomic_helper_commit_hw_done` and
`drm_atomic_helper_wait_for_flip_done`): a blocking commit does not return
before the event is sent, so its fence is already signalled on return. A
non-blocking commit returns earlier, so the fence can be pending on return
exactly when the driver sends the event from an interrupt after the
commit worker was queued (inferred for the non-blocking case; the worker path
is in `release-fence-pending-window-source.md`).

## Kernels recorded for the boards

The kernels below come from the 2026-12-12 and 2026-12-13 run pages; this
page only restates which kernel string each recorded. Those strings are
recorded observations of those runs, not results of this reading.

| Board | Driver | Kernel string recorded on the run page | Output and mode recorded |
| --- | --- | --- | --- |
| Raspberry Pi 5 | vc4, HVS6 | `6.18.50+rpt-rpi-2712` (`release-producer-rpi5-2026-12-13.md`, observed 2026-12-13) | 1920x1080, `refresh_mhz=60000`, observed 2026-12-13 |
| reTerminal CM4 | vc4, HVS5 | `6.12.47+rpt-rpi-v8` (`release-producer-reterminal-2026-12-13.md`, observed 2026-12-13) | HDMI 1920x1080 at 60 Hz, observed 2026-12-13 |
| Raspberry Pi 4 | vc4, HVS5 | `6.12.62+rpt-rpi-v8` (`release-producer-rpi4-2026-12-12.md`, observed 2026-12-12) | 1080x1080, `refresh_mhz=60069`, observed 2026-12-12 |
| STM32MP257F-DK | stm LTDC | `6.6.129` ST OpenSTLinux (`release-producer-stm32mp257f-dk-2026-12-12.md`, observed 2026-12-12) | 1920x1080 at 60 Hz, observed 2026-12-12 |
| NanoPC-T6 | rockchip VOP2 | `6.18.55-current-rockchip64` Armbian (`release-producer-nanopc-t6-2026-12-13.md`, observed 2026-12-13) | 1920x1080, `refresh_mhz=60000`, observed 2026-12-13 |
| Forlinx OK3572-C | rockchip VOP2 (RK3572, vendor tree) | `6.12.58` Forlinx vendor kernel, no systemd (`release-producer-ok3572-c-2026-12-13.md`, observed 2026-12-13; the same kernel string is the base of `in-fence-ok3572-c-2026-12-12.md`) | `HDMI-A-1`, 1920x1080, `refresh_mhz=60000`, observed 2026-12-13 |
| Atmark Armadillo X2 | imx-drm on `card1` (`card0` is `galcore`), `imx-lcdifv3-crtc` | `6.12.105-0-at` Atmark (`release-producer-armadillo-x2-2026-12-13.md`, `armadillo-x2-hdmi-no-sink-2026-12-13.md`, observed 2026-12-13) | none recorded: on 2026-12-13 `HDMI-A-1` and `LVDS-1` were `disconnected`, no connected sink, so no mode was recorded and the run stopped before any producer started (observed 2026-12-13) |

Window unit used below: one frame period at the mode's refresh rate. At 60 Hz (inferred)
that is about 16.7 ms (arithmetic, inferred); at the Pi 4 mode with
`refresh_mhz=60069` it is about 16.65 ms (arithmetic, inferred). A later
board session may use another mode; the figures scale with it.

Kernel trees used for the reading (none is the exact running kernel; the gap
is stated per driver):

| Driver | Tree and ref read | Gap to the recorded kernel |
| --- | --- | --- |
| vc4 | raspberrypi/linux `rpi-6.18.y` at `16ae2649dcfadf9d81445b1177a3191efa3cb82e` (files `vc4_crtc.c`, `vc4_hvs.c` fetched again for this page on 2026-12-13; `vc4_kms.c` per `vc4-source.md`); `rpi-6.12.y` at `02212865b4a1d97d139e83643b9c740ff1784458` per `release-fence-board-sources.md` | Pi 5 recorded 6.18.50: same series as the read tree. Pi 4 and reTerminal recorded 6.12.x: the 6.12 tree was read by `release-fence-board-sources.md`; this page did not diff 6.12 against 6.18 |
| stm LTDC | mainline `v6.6.129` (`release-fence-board-sources.md`) and `v6.12` (`stm32mp257-ltdc-source.md`) | Running kernel is ST's vendor tree on 6.6.129; ST patches on top are not read (inferred: they could change the path) |
| rockchip VOP2 | mainline `v6.12` (`rk3588-vop2-source.md`) | Running kernel is Armbian 6.18.55; not read. Statements about it are inferred from the v6.12 text |
| rockchip VOP2, vendor (OK3572-C) | `rockchip-linux/kernel`, branch `develop-6.12` at `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2` (head on 2026-12-13; its `Makefile` reads 6.12.69); files `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c` and `rockchip_drm_fb.c`, fetched as single files over raw HTTP on 2026-12-13 | Running kernel is the Forlinx vendor build `6.12.58`. Its exact source was not found public and not read (inferred: it derives from the Rockchip BSP, so the Rockchip tree is the closest). The read tree is 6.12.69, 11 sublevels newer than the running kernel. The mainline `v6.12` reading above is a different file: the vendor `rockchip_drm_vop2.c` is about 20000 lines and names `VOP_VERSION_RK3572` (read from source), mainline does not |
| i.MX8MP LCDIFv3 (Armadillo X2) | `atmark-techno/linux-6.12-at`, tag `6.12.105-r0` (annotated tag object `f407f2092fa6b493cbd5842b57317abd485df15d`, commit `c81457c34d65b452e985ff129784ba7b6ccc7d66`; its `Makefile` reads 6.12.105); files `drivers/gpu/drm/imx/lcdifv3/lcdifv3-crtc.c`, `lcdifv3-kms.c`, `lcdifv3-plane.c` and `drivers/gpu/imx/lcdifv3/lcdifv3-common.c`, `lcdifv3-regs.h`, fetched as single files over raw HTTP on 2026-12-13 | Same version as the recorded `6.12.105-0-at` (read from source, tag name and `Makefile`). That the board's kernel was built from exactly this tag is inferred: the `-0-at` suffix and build date come from the run page, the tag from the repository, and the binary was not compared. The board's own config line (`CONFIG_DRM_IMX_LCDIFV3=y`) is on `armadillo-x2-hdmi-no-sink-2026-12-13.md`, observed 2026-12-13. The DRM core files (`drm_atomic_helper.c`, `drm_vblank.c`, `drm_file.c`) were not read from this tree; core facts are taken from `release-fence-board-sources.md` sections (a) and (d) |

Versions are linked to the fence pieces in [`kernel-versions.md`](kernel-versions.md):
`OUT_FENCE_PTR` first appears in v4.10 (read from source, that page), so
every tree above carries it.

## vc4 (Raspberry Pi 5, Raspberry Pi 4, reTerminal CM4)

### Signal point

- Read from source (rpi-6.18.y `16ae2649`, `drivers/gpu/drm/vc4/vc4_hvs.c`,
  `vc4_hvs_update_dlist`, lines 1211 to 1227, called from
  `vc4_hvs_atomic_flush`, line 1282, and from line 1410 on the path where
  the CRTC is enabled): the driver moves `crtc->state->event` into
  `vc4_crtc->event` and clears the state's pointer. The event is held by the
  driver from the atomic flush, not sent there.
- Read from source (same tree, `vc4_crtc.c`, `vc4_crtc_irq_handler`, line
  896, on `PV_INT_VFP_START` at lines 902 to 904, which calls
  `vc4_crtc_handle_vblank`, line 882, which calls
  `vc4_crtc_handle_page_flip`, line 844): the page-flip handler reads the
  HVS display list the channel is scanning (`SCALER6_DISPX_DL` field
  `LACT` for `gen >= VC4_GEN_6_C`, else `SCALER_DISPLACTX`) and, only when it
  equals `vc4_crtc->current_dlist` (or the CRTC feeds the writeback block),
  calls `drm_crtc_send_vblank_event(crtc, vc4_crtc->event)` (line 865).
  That call signals the out-fence (core step, see above).
- Read from source (`vc4_crtc.c`, `vc4_crtc_irq_handler`, registered with
  `devm_request_irq`, line 1532): the same handler serves every generation;
  the generation only changes which register is read for the active display
  list. So BCM2711 (HVS5) and BCM2712 (HVS6) share the signal point: the
  pixel-valve vertical-front-porch-start interrupt after the new display list
  is the active one.
- Read from source (`vc4-source.md` question 1, `vc4_kms.c`
  `vc4_atomic_commit_tail`): the custom commit tail ends with
  `drm_atomic_helper_wait_for_flip_done`, and `drm_atomic_helper_fake_vblank`
  only serves CRTCs with `no_vblank`. The tail does not send the event of a
  normal CRTC.
- Read from source (`vc4_crtc.c`, `vc4_crtc_send_vblank`, line 625): for a
  CRTC being disabled the event is sent at once. This is not the steady-state
  path.

### Pending on return of a non-blocking commit?

- Inferred: yes, it can be. The fence is signalled from an interrupt that
  follows the flush, and a non-blocking commit returns to the caller before
  the commit tail has finished (the tail waits for that same event). So at
  the return of the commit the fence is normally not yet signalled.
- Inferred: the fence cannot be signalled before the commit's display list
  is live on the CRTC, since the event is sent only from the interrupt and
  only after the equality test on the display list.

### Window, order of magnitude

- Inferred: the shortest pending time is the time from the return of the
  commit to the next `PV_INT_VFP_START`, and the longest in steady state is
  about one frame period, inferred (about 16.7 ms at 60 Hz, arithmetic). A commit
  returning just before the interrupt can see a much shorter window; a
  commit queued just after one sees close to the full period.
- Inferred: if the new display list is not yet active at the first interrupt
  (the `current_dlist` test fails) the event waits for the next one, which
  gives up to about two frame periods. Not read: how often the hardware
  misses a list switch. `release-fence-board-sources.md` (d) says the same.
- Inferred: a commit that is held back by the previous commit on the same
  HVS channel (the `drm_crtc_commit_wait` in `vc4_atomic_commit_tail`, per
  `vc4-source.md`) starts its window later; a producer that sends commits
  back to back at the refresh rate can therefore see the fence of one
  commit pending for more than a frame while it queues. Not read: how the
  harness paces its commits; that is the item that adds `--early-release`.
- Not determined from the source read: the interrupt latency and the
  scheduling of the worker. They add to the window and are expected to be
  small against a frame period (inferred, no figure).

### Differences between the three vc4 boards

- Read from source (this section, same handler for every generation): the
  signal point is the same on BCM2711 and BCM2712.
- Inferred: the window is the same order, one frame period, on all three.
  The Pi 4 mode of `refresh_mhz=60069` makes the period about 16.65 ms (inferred)
  (arithmetic); the others about 16.7 ms at 60 Hz. (inferred)
- Inferred, not read: the reTerminal CM4 and Pi 4 run 6.12.x and the file
  text for 6.12 was read by `release-fence-board-sources.md` at `02212865`
  (lines `vc4_crtc_handle_page_flip` 832, send at 853). This page did not
  re-read it.

## stm32 ltdc (STM32MP257F-DK)

### Signal point

- Read from source (mainline `v6.6.129`,
  `drivers/gpu/drm/stm/ltdc.c`, `ltdc_crtc_atomic_flush`, line 1033, per
  `release-fence-board-sources.md`; `v6.12` same function per
  `stm32mp257-ltdc-source.md` question 3): the flush takes
  `crtc->state->event`, clears it and, under `ddev->event_lock`, calls
  `drm_crtc_arm_vblank_event` if `drm_crtc_vblank_get` returns 0, else
  `drm_crtc_send_vblank_event`. On parts without plane register shadowing it
  first sets `SRCR_VBR`, reload at the next vertical blanking.
- Read from source (`ltdc.c`, `ltdc_irq_thread`, line 708 at `v6.6.129`): on
  the line interrupt `ISR_LIF` the threaded handler calls
  `drm_crtc_handle_vblank`, which sends the armed event and so signals the
  fence. `ltdc_crtc_enable_vblank` (line 1123) enables `IER_LIE`, and
  returns `-EPERM` for a CRTC whose state is not enabled.
- Read from source (`drivers/gpu/drm/stm/drv.c` at `v6.12`, per
  `stm32mp257-ltdc-source.md` question 1): stock `drm_atomic_helper_commit`
  and no custom commit tail, so the default tail waits for flip done after
  `commit_hw_done`.
- Inferred: `drm_crtc_arm_vblank_event` gives the event the sequence of the
  next vblank, so the fence signals at the first line interrupt after the
  flush (`release-fence-board-sources.md` (a)).
- Unknown (not in the source read): whether the shadow-register reload set by
  `SRCR_VBR` has taken effect by that interrupt. The fence may signal at an
  interrupt where the hardware has not yet scanned out the new frame. This
  is hardware behaviour.

### Pending on return of a non-blocking commit?

- Inferred: yes, it can be, for the same reason as vc4: the event is sent
  from the threaded interrupt after the flush. The fence is pending on return
  of a non-blocking commit unless the interrupt has already run.
- Read from source (`ltdc_crtc_atomic_flush`): when `drm_crtc_vblank_get`
  fails (vblank interrupts not enabled for the CRTC) the event goes out
  inside the flush. Inferred: then the fence is signalled before the commit
  returns and cannot be pending. The recorded run
  (`release-producer-stm32mp257f-dk-2026-12-12.md`) is for a connected,
  enabled output, where this case is not expected (inferred).

### Window, order of magnitude

- Inferred: from the return of the commit to the next `ISR_LIF` line
  interrupt: up to about one frame period (about 16.7 ms at 60 Hz, (inferred)
  arithmetic). The line interrupt fires once per frame at the programmed
  line (not read here which line), so the window depends on where that line
  sits in the frame.
- Inferred: the interrupt is handled in a thread (`ltdc_irq` returns
  `IRQ_WAKE_THREAD`, `stm32mp257-ltdc-source.md` question 3), so thread
  scheduling adds to the window; no figure.
- Unknown: ST's vendor patches on 6.6.129. Statements above hold for
  mainline `v6.6.129` and `v6.12` only.

## rockchip vop2 (NanoPC-T6)

### Signal point

- Read from source (mainline `v6.12`,
  `drivers/gpu/drm/rockchip/rockchip_drm_vop2.c`, per
  `rk3588-vop2-source.md` question 4): `vop2_crtc_atomic_flush` (lines 2487
  to 2505) calls `vop2_cfg_done(vp)` (line 2494) and then, under
  `event_lock`, moves `crtc->state->event` to `vp->event` and takes
  `drm_crtc_vblank_get` (line 2499). It does not call
  `drm_crtc_arm_vblank_event`.
- Read from source (same file, `vop2_isr`, line 2567): on `VP_INT_FS_FIELD`
  (line 2595) it calls `drm_crtc_handle_vblank` (line 2596); if `vp->event`
  is set and the `RK3568_REG_CFG_DONE` bit of that video port is clear
  (lines 2599 to 2601) it calls
  `drm_crtc_send_vblank_event(crtc, vp->event)` (line 2602), clears
  `vp->event` and calls `drm_crtc_vblank_put` (line 2604). So the out-fence
  signals at the first frame-start interrupt after the hardware has taken
  the register update.
- Read from source (`vop2.c` lines 1045 to 1050): for a CRTC being disabled
  the event is sent at once.
- Read from source (`rockchip_drm_fb.c` lines 27 to 29 and 92):
  `.atomic_commit_tail = drm_atomic_helper_commit_tail_rpm`. Inferred: stock
  tail, which waits for flip done after `commit_hw_done`; the body of the
  tail was not read by `rk3588-vop2-source.md`.

### Pending on return of a non-blocking commit?

- Inferred: yes, it can be. The event is sent from the VOP2 interrupt,
  after the config-done bit has cleared, which is after the flush.
- Inferred: in this driver the fence cannot signal before the hardware took
  the register update, because of the config-done test at line 2599 to 2601.
  If the bit is still set at a frame start (update not taken yet), the event
  stays for the next one.

### Window, order of magnitude

- Inferred: from the return of the commit to the first frame-start
  interrupt after config-done cleared: up to about one frame period (about
  16.7 ms at 60 Hz, arithmetic). The recorded mode is 1920x1080 at (inferred)
  `refresh_mhz=60000`, observed 2026-12-13.
- Inferred: if config-done is taken only after the next frame start, the
  window is up to about two frame periods. Not read: when the RK3588 takes
  config-done relative to frame start (hardware behaviour).
- Inferred, not read: kernel 6.18.55 of the board against the v6.12 text.
  The `vop2_isr` lines above may have moved; the structure is assumed to
  hold.

## rockchip vop2, vendor tree (Forlinx OK3572-C)

Source read: `rockchip-linux/kernel` `develop-6.12` at `470f9dcc` (see the tree
table). Line numbers below are of that file as fetched on 2026-12-13. Whether
the Forlinx `6.12.58` kernel carries the same text is **inferred** throughout
(the Forlinx source was not found public; not read).

### Signal point

- Read from source (`rockchip_drm_vop2.c`, `vop2_crtc_atomic_flush`, lines
  16692 to 16722): under `irq_lock` it calls `vop2_wb_commit` and
  `vop2_cfg_done(crtc)` (16692), then `vop2_wait_for_irq_handler` (16706),
  then under `event_lock`, if `crtc->state->event` is set, it takes
  `drm_crtc_vblank_get` (16717), moves the event to `vp->event` (16719) and
  clears the state's pointer. It does not call `drm_crtc_arm_vblank_event`
  and does not send the event.
- Read from source (same file, `vop2_handle_vblank`, lines 17249 to 17262):
  under `event_lock`, if `vp->event` is set, it calls
  `drm_crtc_send_vblank_event(crtc, vp->event)` (17257), then
  `drm_crtc_vblank_put` and clears `vp->event`. That call signals the
  out-fence (core step, see above).
- Read from source (same file, `vop2_isr` line 17549, `vop3_vp_isr` line
  17818): on `FS_FIELD_INTR` the handler calls `drm_crtc_handle_vblank` and
  then `vop2_handle_vblank` (lines 17657 to 17658 and 17888 to 17889). In
  `vop2_isr` this is skipped when `vp->skip_vsync` is set and
  `vp->layer_sel_update` is true (line 17656; `skip_vsync` is set at line
  14444, a port-mux change). Which of the two handlers the RK3572 uses is
  chosen by `vop2->merge_irq` (lines 20126 to 20129); not determined here
  from the file. Both end in the same `vop2_handle_vblank`.
- Read from source (same file): unlike the mainline `v6.12` text read for the
  NanoPC-T6, there is no test of the config-done bit before the event is
  sent. The event is sent at the first frame-start interrupt that finds
  `vp->event` set. The flush sets `vp->event` only after `vop2_cfg_done`
  and after `vop2_wait_for_irq_handler`, whose comment (lines 16702 to
  16705) says it keeps an interrupt that fired before `cfg_done` from
  signalling the flip early.
- Read from source (same file, line 6882): for a CRTC being disabled the
  event is sent at once. Not the steady-state path.
- Read from source (`rockchip_drm_fb.c`, lines 271 to 311):
  `.atomic_commit_tail` is the driver's own
  `rockchip_drm_atomic_helper_commit_tail_rpm`, which runs
  `drm_atomic_helper_fake_vblank` (line 297),
  `drm_atomic_helper_commit_hw_done` (line 301) and
  `drm_atomic_helper_wait_for_vblanks` (line 303). Inferred: the tail
  does not send the event of a CRTC with real vblank; and, as in the generic
  case, a blocking commit waits for the event while a non-blocking commit
  returns before the tail finishes.

### Pending on return of a non-blocking commit?

- Inferred: yes, it can be. The event is sent from the frame-start
  interrupt, after the flush, and a non-blocking commit returns before the
  commit tail has waited for it.
- Inferred: the fence cannot signal before `vop2_cfg_done` was written and
  the interrupt handler that was running at that moment had finished. It can
  signal at the first frame start after that, even if the hardware has not
  yet latched the register update (no config-done test in this file).
  Whether the hardware has taken the update by then is hardware behaviour,
  not read.
- Inferred: the `VOP_PENDING_FB_UNREF` flip work (lines 16724 to 16737, run
  from `vop2_handle_vblank`) is a driver-internal framebuffer reference and
  is not the out-fence.

### Window, order of magnitude

- Inferred: from the return of the commit to the next frame-start interrupt:
  up to about one frame period (inferred; about 16.7 ms at 60 Hz, inferred
  arithmetic). The recorded mode is 1920x1080 at `refresh_mhz=60000`, observed
  2026-12-13 (`release-producer-ok3572-c-2026-12-13.md`).
- Inferred: because there is no config-done test, this window is not longer
  than the mainline reading for the NanoPC-T6 (up to about two frame
  periods when config-done is taken late); a missed list switch does not
  hold the event here. Not read: whether the hardware shows the new frame at
  that interrupt.
- Inferred: a `skip_vsync` frame after a port-mux change (`vop2_isr` path)
  skips one `vop2_handle_vblank` call and so can add one frame period for
  that commit. Not expected in a plain flip stream.
- Not determined from the source read: interrupt latency and scheduling. No
  figure.
- Inferred, not read: Forlinx `6.12.58` against `develop-6.12` 6.12.69. The
  lines above may have moved and Forlinx may patch the file; the structure
  is assumed to hold. The recorded run page reports
  `kernel_fence_minus_flip_ns` median 454 ns, observed 2026-12-13; it is
  a different quantity (fence time against flip event time), and is not
  compared with the window above.

## i.MX8MP LCDIFv3, Atmark tree (Armadillo X2)

Source read: `atmark-techno/linux-6.12-at`, tag `6.12.105-r0` (commit
`c81457c3`, see the tree table). The tag has the same version as the
recorded running kernel `6.12.105-0-at`. Files are cited as `file:function`;
the fetch gave no line numbers. Whether the running binary is built from this
tag is **inferred** throughout.

Which driver this is: read from source (`lcdifv3-crtc.c`) the platform
driver is `imx-lcdifv3-crtc` and it is the NXP downstream LCDIFv3 CRTC driver
(`MODULE_DESCRIPTION("NXP i.MX LCDIFV3 DRM CRTC driver")`), under
`drivers/gpu/drm/imx/lcdifv3`, not the mainline `drivers/gpu/drm/mxsfb/lcdif_kms.c`.
Observed 2026-12-13 (`armadillo-x2-hdmi-no-sink-2026-12-13.md`): the boot log
binds `imx-lcdifv3-crtc.0` and `.1` to `imx-drm` and the config has
`CONFIG_DRM_IMX_LCDIFV3=y`. So the board's driver is this one. Inferred:
[`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md) reads the mainline
`lcdif_kms.c`, a different file, so its signal-point rows (event armed in
`atomic_flush`, handler checks `SHADOW_LOAD_EN`) are not carried over here.

### Signal point

- Read from source (`lcdifv3-crtc.c:lcdifv3_crtc_atomic_begin`): the
  `.atomic_begin` helper calls `drm_crtc_vblank_on`, then under `event_lock`,
  if `crtc->state->event` is set, `drm_crtc_vblank_get` (wrapped in
  `WARN_ON`), `drm_crtc_arm_vblank_event` and clears the state's pointer.
  The event, and with it the out-fence, is armed here, before the plane's
  `atomic_update` runs.
- Read from source (`lcdifv3-crtc.c:lcdifv3_crtc_atomic_flush`): the flush
  helper only calls `lcdifv3_en_shadow_load`, which sets
  `CTRLDESCL0_5_SHADOW_LOAD_EN` (`lcdifv3-common.c:lcdifv3_en_shadow_load`).
  It does not touch the event.
- Read from source (`lcdifv3-plane.c:lcdifv3_plane_atomic_update`): the plane
  update writes the pixel format and the framebuffer address
  (`lcdifv3_set_pix_fmt`, `lcdifv3_set_fb_addr`).
- Read from source (`lcdifv3-crtc.c:lcdifv3_crtc_vblank_irq_handler`): the
  interrupt handler calls `drm_crtc_handle_vblank` and then
  `lcdifv3_vblank_irq_clear`. It does not read `SHADOW_LOAD_EN` and does not
  test whether the hardware took the update. The interrupt is `VS_BLANK`
  (`INT_STATUS_D0_VS_BLANK`, `lcdifv3-common.c:lcdifv3_vblank_irq_enable`
  and `lcdifv3-regs.h`). `drm_crtc_handle_vblank` sends an armed event
  through the core (`release-fence-board-sources.md` section (a); the core
  file was not read from this tree).
- Read from source (`lcdifv3-crtc.c:lcdifv3_crtc_atomic_disable`): on CRTC
  disable a pending event is sent at once with `drm_crtc_send_vblank_event`.
  Not the steady-state path.
- Read from source (`lcdifv3-kms.c:lcdifv3_drm_atomic_commit_tail`): the
  driver's own `atomic_commit_tail` runs `commit_modeset_disables`,
  `commit_modeset_enables`, `commit_planes` (`DRM_PLANE_COMMIT_ACTIVE_ONLY`),
  `commit_hw_done`, `wait_for_vblanks`, `cleanup_planes`. It has no
  `drm_atomic_helper_fake_vblank` call, and the driver never sends the event
  in the flush. Inferred: so the only steady-state sender is the
  `VS_BLANK` handler through `drm_crtc_handle_vblank`.
- Read from source (`lcdifv3-kms.c`): `.atomic_commit =
  drm_atomic_helper_commit`, `.fb_create = drm_gem_fb_create`; the plane
  helper funcs (`lcdifv3-plane.c`) hold only `atomic_check`, `atomic_update`,
  `atomic_disable`, so no `prepare_fb` and no `atomic_async_update`
  (inferred: the core defaults apply, as in the mainline reading).

### Pending on return of a non-blocking commit?

- Inferred: yes, it can be. The event is armed in the commit tail and sent
  from the `VS_BLANK` interrupt. A non-blocking commit returns before the
  tail has waited for it, so the fence can still be pending on return.
- Inferred, differs from the mainline LCDIF reading: because the event is
  armed in `atomic_begin` and the handler does not test `SHADOW_LOAD_EN`, a
  `VS_BLANK` interrupt that lands between `atomic_begin` and the shadow
  load in `atomic_flush` would send the event, and so signal the fence, for
  a frame that does not yet show the new buffer. Not read: whether the
  hardware latches `VS_BLANK` relative to the shadow load in a way that
  rules this out (hardware behaviour, no reference manual read). The
  span between `atomic_begin` and `atomic_flush` is short compared with a
  frame (inferred, no figure).
- Inferred: the fence cannot signal before `atomic_begin` has run, which is
  after the core's `wait_for_fences` in the worker; an unsignalled
  `IN_FENCE_FD` therefore delays the arming of the event as well.

### Window, order of magnitude

- Inferred: from the return of the commit to the next `VS_BLANK` interrupt
  after `atomic_begin`: up to about one frame period (inferred; about 16.7 ms
  at 60 Hz, inferred arithmetic). The mode of the board is not known: no
  connected sink on 2026-12-13, so no mode was recorded (observed
  2026-12-13). Any figure in ms here is for a 60 Hz mode and is inferred.
- Inferred: there is no config-done or shadow-load test before the event is
  sent, so unlike the NanoPC-T6 reading no second frame period is added by a
  late latch; instead the event can signal early (previous section).
- Not determined from the source read: interrupt latency and scheduling.
  No figure.
- Inferred, not read: the exact Atmark build against the tag
  `6.12.105-r0`. The tag name matches the recorded version; patches in
  the binary that are not in the tag were not looked for.
- Not run: no release fence was produced on this board
  (`release-producer-armadillo-x2-2026-12-13.md`, observed 2026-12-13), so
  there is no board figure to compare with.

## Summary

All entries are read from source or inferred; none is observed. Window
unit: one frame period at the mode's refresh rate.

| Driver | Boards | Fence signals at (read from source) | Can be pending on return of a non-blocking commit (inferred) | Window, steady state (inferred) |
| --- | --- | --- | --- | --- |
| vc4 | Pi 5, Pi 4, reTerminal CM4 | `drm_crtc_send_vblank_event` from `vc4_crtc_handle_page_flip`, on `PV_INT_VFP_START`, once the active display list is the committed one | yes | up to about one frame period; up to about two if the list switch misses a frame |
| stm ltdc | STM32MP257F-DK | `drm_crtc_handle_vblank` from `ltdc_irq_thread` on `ISR_LIF`, event armed in `ltdc_crtc_atomic_flush` | yes, except when vblank cannot be taken and the event is sent inside the flush | up to about one frame period |
| rockchip vop2 | NanoPC-T6 | `drm_crtc_send_vblank_event` from `vop2_isr` on `VP_INT_FS_FIELD`, after config-done is clear | yes | up to about one frame period; up to about two if config-done is taken late |
| rockchip vop2, vendor tree | Forlinx OK3572-C | `drm_crtc_send_vblank_event` from `vop2_handle_vblank`, called from `vop2_isr` or `vop3_vp_isr` on `FS_FIELD_INTR`; `vp->event` set after `vop2_cfg_done`, no config-done test | yes | up to about one frame period (running kernel inferred from the tree) |
| i.MX8MP LCDIFv3 (`imx-lcdifv3-crtc`, NXP downstream) | Armadillo X2 | `drm_crtc_handle_vblank` from the `VS_BLANK` handler `lcdifv3_crtc_vblank_irq_handler`; event armed in `lcdifv3_crtc_atomic_begin`, handler does not test `SHADOW_LOAD_EN` | yes | up to about one frame period; the event can also signal before the new buffer is latched (Atmark tag `6.12.105-r0`, running binary inferred from the tag) |

What the board pages will have to show, as a comparison and not a test of
this reading: for each board the count of fences pending on receipt and the
wait time, per `release-producer-pending-<board>-<date>`. Differences from
the table are findings for those pages. The 2026-12-13 pages reported fences
already signalled on receipt because `Released` reached the producer after
the flip; that is a property of the harness ordering, not a statement about
these drivers.

## Not covered

- The generic DRM core path of a non-blocking commit: see
  `release-fence-pending-window-source.md`.
- Latency under load, underrun, or a stopped CRTC (unknown).
- Any measurement (not measured).
