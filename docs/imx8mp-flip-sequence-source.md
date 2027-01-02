# Why the flip sequence on the Armadillo-X2 gains one extra count per flip, read from source

Written 2027-01-02 for plan #506, item `x2-sequence-source`. Host only: no board was contacted. It is non-milestone
timing evidence and never counts toward M1, M2 or M3.

Tags: **read from source** (the cited lines say it), **inferred** (a conclusion from them), **observed** (a figure of
another page's board run, with its date), **not measured**.

## 1. Short answer

- **The board's display driver switches vblank "on" again in every commit, and the DRM core adds 1 to the count each
  time.** `lcdifv3_crtc_atomic_begin` calls `drm_crtc_vblank_on`, and `drm_reset_vblank_timestamp` stores the count
  plus 1, "to make sure user will never see the same vblank counter value before and after a modeset" (read from
  source, §3).
- **The extra count is per commit, not per unit of time.** A frame of N refresh periods reads N + 1. **A frame of 1
  period reads 2** (inferred, §4; not measured).
- **`flip_seq_diff` must not be read as periods on this board, at 1 period or at any other.** Use the flip timestamps.
  `flip_seq_diff - 1` gives the same number under the conditions of §5.
- The driver is NXP's `imx/lcdifv3`, **not** mainline's `mxsfb/lcdif_*`. Mainline's driver does not do this (§6).
- Of the other boards of this plan, none has it: their drivers call `drm_crtc_vblank_on` only when the output is
  enabled (§7).

## 2. Sources, and which driver the board runs

Downloaded on 2027-01-02 to the dependency cache, outside this repository. The short name stands for tree and version
in every citation. Paths are under `drivers/gpu/drm/` unless they start with `drivers/` or `arch/`.

| Short name | Tree, ref, commit | Use |
|---|---|---|
| `at-6.12.105` | `atmark-techno/linux-6.12-at`, tag `6.12.105-r0`, `c81457c34d65b452e985ff129784ba7b6ccc7d66` | the board's vendor kernel: public, and read. The board runs `6.12.105-0-at` ([page](observed/presented-compose-armadillo-x2-2027-01-01.md)); that its package was built from this tag is inferred |
| `v6.12` | `torvalds/linux`, tag `v6.12`, `adc218676eef25575469234709c2d87185ca223a` | mainline |
| `v6.12.105` | `gregkh/linux`, tag `v6.12.105`, `14c37ff05f22da2fa7076d10f6a07c7ede330c83` | stable |
| `nxp-6.6.52` | `nxp-imx/linux-imx`, tag `lf-6.6.52-2.2.2`, `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc` | NXP's BSP kernel |

The trees of the other boards are in §7.

`drm_vblank.c`, `mxsfb/lcdif_kms.c` and `mxsfb/lcdif_drv.c` are byte-identical in `at-6.12.105`, `v6.12` and
`v6.12.105` (sha256 compared), so the DRM core lines below hold for all three.

**Two drivers for the same controller are in the vendor tree.** The board runs `imx/lcdifv3`:

| Evidence | Where | Tag |
|---|---|---|
| The DRM driver is named `imx-drm`, and the display interrupt `imx-lcdifv3-crtc.1` | `driver=` in the logs, and `conditions.txt`, of the [X2 page](observed/presented-compose-armadillo-x2-2027-01-01.md) | observed 2027-01-01 |
| `imx-lcdifv3-crtc` is the platform driver of `lcdifv3-crtc.c`, which requests its interrupt under the device's name; `imx-drm` is the name in `imx-drm-core.c` | `at-6.12.105` `imx/lcdifv3/lcdifv3-crtc.c:290-292` (`lcdifv3_crtc_init`), `:371-377` (`lcdifv3_crtc_driver`); `imx/imx-drm-core.c:95` | read from source |
| Mainline's driver is named `imx-lcdif` and binds `fsl,imx8mp-lcdif`; the vendor device tree has `fsl,imx8mp-lcdif1` and `-lcdif2`, which NXP's core driver binds | `at-6.12.105` `mxsfb/lcdif_drv.c:247` (`lcdif_driver`), `:254-258` (`lcdif_dt_ids`); `arch/arm64/boot/dts/freescale/imx8mp.dtsi:1653`, `:1679`, `:1827`; `drivers/gpu/imx/lcdifv3/lcdifv3-common.c:77-82` (`imx_lcdifv3_dt_ids`) | read from source |

## 3. Where the count is added

There are two places per frame (all `at-6.12.105`):

| Step | Where | Tag |
|---|---|---|
| The commit tail runs `drm_atomic_helper_commit_planes`, which calls the CRTC's `atomic_begin` once for each active CRTC in the commit | `imx/lcdifv3/lcdifv3-kms.c:20` (`lcdifv3_drm_atomic_commit_tail`); `drm_atomic_helper.c:2774-2786` (`drm_atomic_helper_commit_planes`) | read from source |
| `atomic_begin` starts with `drm_crtc_vblank_on(crtc)`, with no test for a modeset | `imx/lcdifv3/lcdifv3-crtc.c:127` (`lcdifv3_crtc_atomic_begin`) | read from source |
| That always runs `drm_reset_vblank_timestamp`, also when vblank is already on | `drm_vblank.c:1527-1535` (`drm_crtc_vblank_on`), `:1503` (`drm_crtc_vblank_on_config`) | read from source |
| **The extra count:** it stores an increment of 1 | `drm_vblank.c:265-269` (`drm_reset_vblank_timestamp`), `:194` (`store_vblank`) | read from source |
| `atomic_begin` then takes a vblank reference and arms the event for the current count plus 1 | `imx/lcdifv3/lcdifv3-crtc.c:129-135` (`lcdifv3_crtc_atomic_begin`); `drm_vblank.c:1107` (`drm_crtc_arm_vblank_event`) | read from source |
| **The normal count:** each vblank interrupt calls `drm_crtc_handle_vblank`. The driver has no timestamp hook and no hardware counter, so the core adds exactly 1 per interrupt | `imx/lcdifv3/lcdifv3-crtc.c:250` (`lcdifv3_crtc_vblank_irq_handler`), `:234-243` (`lcdifv3_crtc_funcs`); `drm_vblank.c:335-338` (`drm_update_vblank_count`) | read from source |
| The event carries the count at the moment it is sent | `drm_vblank.c:1885`, `:1898` (`drm_handle_vblank_events`), `:1034` (`send_vblank_event`) | read from source |

So between two flip events the sequence grows by the vblank interrupts handled plus the commits begun (inferred).

**Other paths, excluded:**

- *Switching the interrupt on or off.* `drm_vblank_enable` and `drm_vblank_disable_and_save` update the count outside an
  interrupt. Without a precise time or a counter that adds 0 (`drm_vblank.c:1181`, `:480`, `:337`, `:361-364`; read from
  source).
- *Correction from timestamps.* It needs a precise time, which this driver does not give (`drm_vblank.c:317`,
  `drm_update_vblank_count`; `:877-888`, `drm_crtc_get_last_vbltimestamp`; read from source).
- *The disable timer.* With the default delay of 5000 ms the interrupt stays on between frames (`drm_vblank.c:162`;
  `:1251-1258`, `drm_vblank_put`; read from source). The 60.0 display interrupts per second agree (observed
  2027-01-01).

## 4. Does it depend on the time between flips?

No, as long as flips are less than 5 s apart (inferred):

- One frame is one commit with one event. A second commit on the CRTC waits until the earlier flip is done:
  `drm_atomic_helper_wait_for_dependencies` (`at-6.12.105` `drm_atomic_helper.c:2437-2443`) calls `drm_crtc_commit_wait`
  (`drm_atomic.c:86`), before the commit tail (`drm_atomic_helper.c:1849`, `commit_tail`; read from source). So exactly
  one `atomic_begin` falls between two consecutive flip events.
- The increment is the constant 1. No time enters it.

| Periods a frame takes | `flip_seq_diff` | Tag |
|---|---|---|
| 1 | 2 | inferred, not measured |
| 8 | 9 | observed 2027-01-01 |
| 9 | 10 | observed 2027-01-01 |
| N | N + 1 | inferred |

**Check against the raw logs.** In all 11 composed runs of the X2 page, `flip_sequence` grows by the rounded number of
1/60 s periods between the two `flip_ns` values, plus 1, in 3439 of 3439 pairs of consecutive frames: 3438 times 9 for
8 periods and once 10 for 9 (inferred from logs observed 2027-01-01). The logs hold only frames of 8 and 9 periods.

**The 1-period case rests on source alone.** Source settles the arithmetic; the run has not been made. The smallest
observation that would confirm it: one full-screen layer, flipped every refresh on this board, printing sequence and
time of each event. Three consecutive flips 16.67 ms apart are enough: 2, 2 confirms it, 1, 1 refutes it.

## 5. Which number to use

1. **Periods: `round((flip_ns - previous flip_ns) / R)`**, with R from the mode
   ([`drm-refresh-period-source.md`](drm-refresh-period-source.md)). It does not use the count, so it is right on every
   board here.
2. **`flip_seq_diff - 1` is a cross-check for this driver only.** It holds if each commit on the CRTC asked for an event
   and no modeset lies between the two. Each further commit without an event adds 1 more, because `atomic_begin` runs for
   it too (inferred from §3). After more than 5 s without a flip the interrupt is off and the missing periods are not
   counted at all, so the sequence is then too small (inferred from §3).
3. **Do not subtract 1 for other drivers** (§7). On this board, reading `flip_seq_diff` as periods would call a frame
   late that made the very next refresh (inferred).

What `flip_ns` is here: with no timestamp hook, `ktime_get()` while the vblank interrupt is handled
(`at-6.12.105` `drm_vblank.c:885-886`, `drm_crtc_get_last_vbltimestamp`; read from source). It includes interrupt latency,
like VOP2 in [`presented-frame-flip-time-source.md`](presented-frame-flip-time-source.md) §6 (inferred).
`drm_reset_vblank_timestamp` also sets the stored time to 0 in every commit (`:262-269`; read from source), but the event
is sent after the interrupt has stored a new time (`:1944`, `:1959`, `drm_handle_vblank`), so a flip event does not carry
the 0 (inferred).

**A limit of both numbers.** The event is armed in `atomic_begin`, before the plane is written and before
`lcdifv3_crtc_atomic_flush` sets the shadow-load bit (`imx/lcdifv3/lcdifv3-crtc.c:132`, `:145`), and the interrupt handler
does not test that bit (`:245-255`; read from source). A vblank that falls in between sends the event although the new
picture is loaded only at a later one (inferred; how often that happens is not measured).

## 6. Other i.MX 8M Plus kernels

| Kernel and driver | Where `drm_crtc_vblank_on` is called | Extra count per flip |
|---|---|---|
| NXP BSP, `nxp-6.6.52` `imx/lcdifv3/lcdifv3-crtc.c:127` | `lcdifv3_crtc_atomic_begin`, every commit (read from source) | **yes**: the core adds 1 there too, `drm_vblank.c:261`, `drm_reset_vblank_timestamp` (inferred) |
| Mainline, `v6.12` `mxsfb/lcdif_kms.c:556` | `lcdif_crtc_atomic_enable`, only when the output is enabled (read from source) | no (inferred) |

So it depends on the driver, not on the chip: an i.MX 8M Plus board with an NXP-based kernel and `driver=imx-drm` shows
it, one with mainline's `imx-lcdif` does not (inferred).

Mainline has a different quirk. `lcdif_irq_handler` skips the count when the shadow-load bit is still set at a vblank
(`v6.12` `mxsfb/lcdif_drv.c:121-125`; read from source), so a vblank just after the flush could be missing from the count
(inferred). Timestamps are the safer number there too.

In the same vendor tree, `lcdif_crtc_atomic_begin` (`at-6.12.105` `imx/lcdif/lcdif-crtc.c:151`), `dcss_crtc_atomic_begin`
(`imx/dcss/dcss-crtc.c:117`) and `ipu_crtc_atomic_begin` (`imx/ipuv3/ipuv3-crtc.c:245`) also call it in every commit (read
from source). Other i.MX chips that use these drivers may therefore show it too; what their count does besides was not
read.

## 7. The other boards of this plan

Every call of `drm_crtc_vblank_on` in each driver's directory was searched for. The trees are those of
[`presented-frame-flip-time-source.md`](presented-frame-flip-time-source.md) §2, which says how near each is to its board's
kernel.

| Board | Tree and commit | Call for the board's CRTC | Extra count per flip |
|---|---|---|---|
| Raspberry Pi 5 | `raspberrypi/linux`, tag `stable_20260911`, `cff533aec2fa` | `vc4/vc4_crtc.c:680`, `vc4_crtc_atomic_enable` | no |
| reTerminal CM4 | `raspberrypi/linux`, tag `stable_20250916`, `359f37f0faef` | `vc4/vc4_crtc.c:679`, `vc4_crtc_atomic_enable` | no |
| Raspberry Pi 4 | as the reTerminal (6.12.47); the board runs `6.12.62+rpt-rpi-v8` ([page](observed/presented-compose-rpi4-2027-01-01.md)), whose source was not read | as the reTerminal | no |
| NanoPC-T6 | `gregkh/linux`, tag `v6.18.55`, `725bd2f3c81d` | `rockchip/rockchip_drm_vop2.c:1787`, `vop2_crtc_atomic_enable` | no |
| OK3572-C | `armbian/linux-rockchip`, tag `linux-6.12-stan-rkb0`, `f34ce119daa3` | `rockchip/rockchip_drm_vop2.c:12660`, `vop2_crtc_atomic_enable`; also `:9548`, `vop2_crtc_loader_protect`, whose callers were not read | no |
| STM32MP257F-DK | `STMicroelectronics/linux`, tag `v6.6-stm32mp-r3.1`, `548f960c059b` | `stm/ltdc.c:1272`, `ltdc_crtc_atomic_enable` | no |
| Luna SL1680 | `synaptics-astra/linux_6_12-drivers-synaptics`, branch `scarthgap_6.12_v2.1.0`, `a7bbf8dfa787` | `soc/berlin/modules/drm/drm_syna_crtc.c:97`, `syna_crtc_set_enabled`, called with `true` only at `:219`, `syna_crtc_helper_atomic_enable` | no |

The call sites are read from source; the last column is inferred. The raw logs agree: in the `presented-compose-*` pages
of these seven boards, `flip_sequence` grows by exactly the rounded number of periods between consecutive frames, with no
extra count. That includes the uncomposed controls at 1 period, 598 pairs per board, on all of them but the SL1680, whose
page has no frame of 1 period (inferred from logs observed 2026-12-31 and 2027-01-01).

`flip_seq_diff` can therefore stand for periods on these boards, within the limits that
[`presented-frame-flip-time-source.md`](presented-frame-flip-time-source.md) gives for each driver (inferred).

## 8. Not done, not read

- No board run. That a frame of 1 period reads 2 on the Armadillo-X2 is not measured.
- Not checked: that the board's kernel package was built from tag `6.12.105-r0` without further patches.
- Not read: the i.MX 8M Plus reference manual, so when in the frame `VS_BLANK` is raised and when the shadow load happens
  stay open; NXP kernels newer than `lf-6.6.52-2.2.2`.
- The vblank section (§5) of [`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md) describes mainline's driver. It does not
  hold for the Armadillo-X2's interrupt handler and event arming.
