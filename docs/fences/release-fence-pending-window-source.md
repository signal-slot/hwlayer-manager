# Release-fence pending window after a nonblocking commit returns, read from source

Date: 2026-12-13. How long a fence handed out by `OUT_FENCE_PTR` can still be
pending when a nonblocking atomic commit returns, on the three display drivers
the plan #430 board runs use: vc4 (Raspberry Pi 4, Raspberry Pi 5, reTerminal
CM4), rockchip VOP2 (NanoPC-T6) and stm LTDC (STM32MP257F-DK). Input to the
`drm-harness --early-release` runs, where the harness sends `Released` with the
replacing commit's out-fence right after the commit returns. **This page is
portability evidence only. It reads source: no board, vkms or host run was
made, no timing was measured, and nothing is claimed about M1, M2 or M3.**

Tags: **read from source** = the cited `file:function` at the named tree, as
fetched 2026-12-13; **inferred** = a conclusion drawn from what was read. No
statement here is **observed**; no timing figure is given. Citations are
`file:function`, not line numbers.

The core mechanics are already written down and are linked, not repeated:
[`drm-core-source.md`](drm-core-source.md),
[`drm-core-atomic-uapi.md`](drm-core-atomic-uapi.md),
[`drm-core-atomic-helper.md`](drm-core-atomic-helper.md) (§3 for the event and
out-fence signal) and [`stm32mp257-ltdc-source.md`](stm32mp257-ltdc-source.md).
This page adds the ordering against the ioctl return and the driver-by-driver
event sites.

## Trees read

Kernel versions are those recorded on the 2026-12-13 release-producer pages and
the 2026-12-12 STM32MP257F-DK page. Files were fetched as raw text over HTTPS
from the named tree and read in full for the functions cited.

| Board page | Kernel recorded there (observed on that page) | Tree read here | Match |
|---|---|---|---|
| `release-producer-rpi5-2026-12-13.md` | `6.18.50+rpt-rpi-2712` | raspberrypi/linux branch `rpi-6.18.y`, head `7b0090ac2e6e` on 2026-12-13, and mainline `v6.18` | head of the branch is not the build that ran; the vc4 files may differ from the board's build |
| `release-producer-reterminal-2026-12-13.md` | `6.12.47+rpt-rpi-v8` | raspberrypi/linux branch `rpi-6.12.y`, head `02212865b4a1` on 2026-12-13, and mainline `v6.12` | same caveat |
| `release-producer-rpi4-2026-12-12.md` | `6.12.62+rpt-rpi-v8` | same as reTerminal | same caveat |
| `release-producer-nanopc-t6-2026-12-13.md` | `6.18.55-current-rockchip64` (Armbian) | mainline `v6.18` (`drivers/gpu/drm/rockchip/rockchip_drm_vop2.c`); [`rk3588-vop2-source.md`](rk3588-vop2-source.md) read `v6.12` | the Armbian patch set was not read |
| `release-producer-stm32mp257f-dk-2026-12-12.md` | `6.6.129` (ST OpenSTLinux) | mainline `v6.6`, `v6.12`, `v6.18` `drivers/gpu/drm/stm/ltdc.c` (identical event logic at all three) | the ST vendor tree was not read; mainline `ltdc.c` stands in for it |

Mainline `v6.6` and `v6.18` are the pins of `drm-core-source.md`
(`ffc253263a13…` and `7d0a66e4bb90…`). The mainline `drm_atomic_uapi.c`,
`drm_atomic_helper.c`, `drm_vblank.c`, `drm_file.c` and `drm_crtc.c` were read
at `v6.6`, `v6.12` and `v6.18`; the statements in §1 hold at all three unless
a line says otherwise.

## 1. DRM core: when the out-fence is signalled

| # | Statement | Tag |
|---|---|---|
| 1.1 | The ioctl creates the out-fence before the commit. `drm_atomic_uapi.c:prepare_signaling` runs before the commit call in `drm_mode_atomic_ioctl`. For a CRTC with `OUT_FENCE_PTR` it allocates a `drm_pending_vblank_event`, creates the fence with `drm_crtc_create_fence`, writes an unused fd number to the user pointer in `setup_out_fence` (`put_user`), and sets `crtc_state->event->base.fence = fence`. The fence is therefore tied to the same event that a `DRM_MODE_PAGE_FLIP_EVENT` flip event uses. | read from source (`v6.6`, `v6.12`, `v6.18`) |
| 1.2 | The fd becomes visible to user space only after the commit call returns. `setup_out_fence` makes the `sync_file` but does not install it; `drm_atomic_uapi.c:complete_signaling` calls `fd_install` after `drm_atomic_nonblocking_commit` / `drm_atomic_commit` returned success. So a producer cannot hold the fd before the ioctl returns. | read from source (`v6.6`, `v6.12`, `v6.18`) |
| 1.3 | For `DRM_MODE_ATOMIC_NONBLOCK` the ioctl returns after `drm_atomic_helper_commit` has done `drm_atomic_helper_swap_state` and `queue_work(system_unbound_wq, …)`; the plane programming runs later in `commit_tail` on the worker. Details and the `-EBUSY` rule: [`drm-core-atomic-helper.md`](drm-core-atomic-helper.md) §2. This holds for drivers that use `drm_atomic_helper_commit`; vc4 sets `.atomic_commit = drm_atomic_helper_commit` in `vc4_kms.c` (`v6.18`; own `atomic_commit_tail`, §2.1). | read from source (`drm_atomic_helper.c:drm_atomic_helper_commit`, `v6.18`; vc4 `.atomic_commit` as stated); for VOP2 and LTDC the `.atomic_commit` assignment was not read: **inferred** |
| 1.4 | The fence is signalled only by sending the event. `drm_file.c:drm_send_event_helper` calls `dma_fence_signal_timestamp(e->fence, timestamp)` (or `dma_fence_signal`) on `e->fence` and completes `e->completion` in the same locked call. Callers reach it through `drm_vblank.c:send_vblank_event` ← `drm_crtc_send_vblank_event` (immediately, for the most recently processed vblank) or ← `drm_handle_vblank_events` (for events queued by `drm_crtc_arm_vblank_event`, when the vblank counter passes the armed sequence). `drm_vblank.c:send_vblank_event` passes the vblank timestamp `now` to the fence. | read from source (`v6.18`; `drm_send_event_helper` also in [`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md) §4 at `v7.0`) |
| 1.5 | So the out-fence signals when the **driver** sends or arms-and-fires the CRTC event, never at ioctl return by core code itself. A driver that sends the event synchronously inside the commit (no-vblank CRTCs: `drm_atomic_helper_fake_vblank`) signals it in the worker, not in the ioctl, for a nonblocking commit. The ioctl-return moment and the signal moment are two different points; the signal can come before or after the return only through the worker's timing. | read from source for the mechanism (1.1 to 1.4); the "before or after" sentence is **inferred** |
| 1.6 | `-EBUSY` rule: a nonblocking commit is refused while the previous commit on the same CRTC has not completed `flip_done`. `flip_done` completes when the event is sent (`drm_atomic_helper_setup_commit`: `event->base.completion = &commit->flip_done`). So the previous frame's out-fence being signalled and `flip_done` happen in the same locked call (1.4). | read from source (`v6.18`, via [`drm-core-atomic-helper.md`](drm-core-atomic-helper.md) §3 and §2) |

What 1.1 to 1.6 give, together (**inferred**): at the moment a nonblocking
commit returns, the replacing commit's out-fence cannot have been signalled
by the commit's own flip unless the worker already ran, programmed the hardware
and the driver's event path fired. For every driver below the event fires at or
after a vblank interrupt that follows the hardware update, so the fence is
pending at return except when that vblank is already past (drivers that send
the event synchronously, see §2.1 disabled-CRTC case).

## 2. Per driver: where the vblank event, and so the fence, is sent

### 2.1 vc4 (Raspberry Pi 4, Raspberry Pi 5, reTerminal CM4)

| # | Statement | Tag |
|---|---|---|
| 2.1.1 | The event is moved from `crtc->state->event` to `vc4_crtc->event` during the plane/dlist update, not sent there. `vc4_hvs.c:vc4_hvs_update_dlist` takes `drm_crtc_vblank_get`, then under `dev->event_lock` sets `vc4_crtc->event = crtc->state->event` and `crtc->state->event = NULL` (for CRTCs that do not feed the TXP, or when the TXP is armed). Same code in `v6.12`, `v6.18`, `rpi-6.12.y` and `rpi-6.18.y`. | read from source |
| 2.1.2 | The event is sent from the frame interrupt. `vc4_crtc.c:vc4_crtc_handle_vblank` calls `drm_crtc_handle_vblank` and then `vc4_crtc_handle_page_flip`, which under `event_lock` calls `drm_crtc_send_vblank_event(crtc, vc4_crtc->event)` and clears the pointer only if `vc4_crtc->current_dlist` equals the display-list the HVS is currently scanning out (`SCALER_DISPLACTX(chan)`; on gen 6 `SCALER6_DISPX_DL(chan)` field `LACT`) or the CRTC feeds the writeback (TXP). The signal therefore waits for the HVS to start reading the new display list. Same logic in the four trees. | read from source |
| 2.1.3 | One exception sends the event at once: `vc4_crtc.c:vc4_crtc_send_vblank` calls `drm_crtc_send_vblank_event` on `crtc->state->event` under `event_lock`. It is called from `vc4_hvs.c:vc4_hvs_atomic_flush` when `drm_dev_enter` fails (device unplugged) and from the CRTC disable path in `vc4_crtc.c` (`vc4_crtc.c:vc4_crtc_atomic_disable` ends with `vc4_crtc_send_vblank` "after disabling the CRTC if someone was waiting it", `v6.18`). A fence for such a commit is signalled inside the worker, and possibly before the ioctl returns; the release-producer scenes keep the CRTC enabled, so this path is not expected there. | read from source for the call sites; "not expected there" is **inferred** |
| 2.1.4 | vc4 has its own tail. `vc4_kms.c:vc4_atomic_commit_tail` calls `drm_atomic_helper_commit_planes`, `drm_atomic_helper_commit_modeset_enables`, `drm_atomic_helper_fake_vblank`, `drm_atomic_helper_commit_hw_done` and then `drm_atomic_helper_wait_for_flip_done` (present in `v6.18` and `rpi-6.18.y`; `rpi-6.12.y` the `commit_planes`/`fake_vblank`/`hw_done` order is the same, and the `wait_for_flip_done` call was not checked there). `fake_vblank` only acts on CRTCs with `no_vblank`; it does not apply to vc4's real CRTCs. The worker therefore blocks on `flip_done`, i.e. on the same event send as 2.1.2. | read from source (`v6.18`, `rpi-6.18.y`); the `rpi-6.12.y` `wait_for_flip_done` point is **not read** |
| 2.1.5 | vc4 does not wait for `IN_FENCE_FD` itself; see [`vc4-source.md`](vc4-source.md) §1 and §3. That is about in-fences and not about this page. | read from source (by citation) |

### 2.2 rockchip VOP2 (NanoPC-T6)

| # | Statement | Tag |
|---|---|---|
| 2.2.1 | The event is parked in the atomic flush, not sent. `rockchip_drm_vop2.c:vop2_crtc_atomic_flush` calls `vop2_cfg_done(vp)` (writes the config-done bit; the shadow registers latch at the next frame start), then under `event_lock` does `drm_crtc_vblank_get` and stores `vp->event = crtc->state->event`, `crtc->state->event = NULL`. It does not call `drm_crtc_arm_vblank_event`. Same in `v6.12` and `v6.18`. | read from source |
| 2.2.2 | The event is sent from the VOP2 interrupt handler on `VP_INT_FS_FIELD` (frame start): `rockchip_drm_vop2.c:vop2_isr` (`v6.12`, `v6.18`; `v6.18` also has the same block in `rk3576_vp_isr`) calls `drm_crtc_handle_vblank`, then, if `vp->event` is set, reads `RK3568_REG_CFG_DONE` and only when the bit of this video port is **clear** (hardware has taken the config) calls `drm_crtc_send_vblank_event(crtc, vp->event)`, clears `vp->event` and `drm_crtc_vblank_put`. If the bit is still set, the event stays and the next frame-start interrupt tests again. | read from source (`v6.12`, `v6.18`) |
| 2.2.3 | Disabled-CRTC case: `rockchip_drm_vop2.c:vop2_crtc_atomic_disable` sends `crtc->state->event` at once with `drm_crtc_send_vblank_event` (`v6.12` line region 1045 to 1050 per [`rk3588-vop2-source.md`](rk3588-vop2-source.md) §4; same call at `v6.18` in the same function). | read from source |
| 2.2.4 | Not read: the Armbian `6.18.55-current-rockchip64` patch set and any vendor VOP2 changes. The mainline `v6.18` code is used as the stand-in. | not read; stand-in is **inferred** to apply |

### 2.3 stm LTDC (STM32MP257F-DK)

| # | Statement | Tag |
|---|---|---|
| 2.3.1 | The event is armed, not sent, in the atomic flush. `ltdc.c:ltdc_crtc_atomic_flush` sets the shadow-reload request (`regmap_set_bits(…, LTDC_SRCR, SRCR_VBR)` when the plane registers are not shadowed by the hardware itself, "update planes at next vblank"), then under `event_lock`: if `drm_crtc_vblank_get(crtc) == 0` calls `drm_crtc_arm_vblank_event(crtc, event)`, else `drm_crtc_send_vblank_event(crtc, event)`. Identical at `v6.6`, `v6.12`, `v6.18`. | read from source |
| 2.3.2 | The armed event fires from the line interrupt: `ltdc.c:ltdc_irq_thread` calls `drm_crtc_handle_vblank(crtc)` on `ISR_LIF`; `drm_vblank.c:drm_handle_vblank_events` then sends every armed event whose sequence has passed (`drm_crtc_arm_vblank_event` set `e->sequence` to the accurate vblank count + 1). Same at `v6.6`, `v6.12`, `v6.18`. See also [`stm32mp257-ltdc-source.md`](stm32mp257-ltdc-source.md) §3. | read from source |
| 2.3.3 | The `drm_crtc_send_vblank_event` fallback in 2.3.1 fires inside the worker when vblank interrupts cannot be enabled; with a running CRTC `drm_crtc_vblank_get` succeeds, so the armed path is the normal one. | read from source for the fallback; "normal one" **inferred** |
| 2.3.4 | Not read: the ST OpenSTLinux `6.6.129` tree; mainline `v6.6` stands in. | not read; stand-in **inferred** |

## 3. What this predicts for the pending window

All of this section is **inferred** from §1 and §2. **Nothing here was
measured and no figure is observed.** The 2026-12-13 release-producer pages
report only `Released` delivered after the replacing frame had latched, and
those reports are not evidence about a fence taken at commit return.

- **P1 (inferred).** On all three drivers, the out-fence of a nonblocking commit
  is signalled by the vblank (frame-start or line) interrupt that follows the
  worker's hardware update: vc4 after the HVS is scanning the new display list
  (2.1.2), VOP2 at the first frame-start interrupt with the config-done bit
  cleared (2.2.2), LTDC at the first line interrupt after the event is armed
  (2.3.2). A fence handed to the producer when the ioctl returns (1.2) is
  therefore still pending at that moment unless that interrupt has already
  run.
- **P2 (inferred).** The upper bound of the window is about one frame period:
  the worker needs some time after the ioctl returns, and the event fires at
  the next vblank, so the window is at most roughly one refresh interval plus
  the worker latency, about 16.7 ms at 60 Hz (inferred, not measured). VOP2 can add one more frame when
  the config-done bit is still set at the first interrupt (2.2.2). vc4 can
  also wait one more frame while `current_dlist` differs from the active
  display list (2.1.2). LTDC arms against `drm_crtc_accurate_vblank_count + 1`
  and fires at the next line interrupt (2.3.2). This is a bound from the code
  structure, not a duration taken from any run; the actual distribution is
  *not measured*.
- **P3 (inferred).** The lower bound is zero: if the worker and the interrupt
  both run before the producer reads `Released` and polls the fd, the fence is
  already signalled on receipt. The planned `was_pending=` count says how often
  that happens on each board; it is *not measured* on any of them.
- **P4 (inferred).** A producer that waits on the fence blocks for at most the
  remaining window of P2 under normal operation. A stuck vblank interrupt, a
  disabled CRTC (2.1.3, 2.2.3) or `-EBUSY` on the next commit (1.6) are the
  outside cases; none is expected in the scenes the harness runs.
- **P5 (inferred).** The Raspberry Pi 4, Raspberry Pi 5 and reTerminal share
  the vc4 event path (2.1) in source, so differences between them in a later
  run would come from the HVS generation (`SCALER_DISPLACTX` vs
  `SCALER6_DISPX_DL`), the pixel valve or the display mode, not from a
  different event site.

## Not read, and open

- ST OpenSTLinux `6.6.129`, Armbian rockchip64 `6.18.55` and the exact
  Raspberry Pi OS builds `6.12.47`, `6.12.62`, `6.18.50` of the board runs:
  trees were not fetched at those exact commits (not read).
- `drm_atomic_helper_wait_for_flip_done` in `rpi-6.12.y` `vc4_kms.c` (not read).
- Which driver sets `drm_atomic_helper_commit` as `.atomic_commit` was not
  re-read here (1.3 is inferred for these drivers).
- Dependency of the window on mode and refresh rate: *not measured*.
- Portability evidence only: nothing here concerns M1, M2 or M3.
