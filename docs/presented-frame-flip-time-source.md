# What `flip_ns` and `flip_sequence` mean on the six presented-frame boards, read from source

Written 2026-12-31 for plan #505, item `flip-time-source`. Host only: no board was contacted and no code was run.
**This page has no measured figure of its own.** It says how to read the kernel's flip time in the
`docs/observed/presented-compose-*` pages. It is non-milestone timing evidence: a CPU blend is not hardware
composition, and nothing here counts toward M1, M2 or M3.

Tags: **read from source** (the cited lines say it), **inferred** (a conclusion from them), **not measured**,
**not found** (no public source says it). An observed figure is quoted only from another page, with its date.

## 1. Short answer

(Inferred from §4 to §8.)

- **Two meanings, not one.** On vc4 and LTDC `flip_ns` is a *computed* time: the end of the vertical blank, when the
  first active line is scanned out. On VOP2 and the SL1680 it is a *clock reading*: when the kernel handled the
  interrupt (VOP2) or when a kernel thread ran after it (SL1680).
- **Flip to seen can be negative on vc4 and LTDC only.** There the event is sent up to one vertical blank before the
  time it carries. On VOP2 and the SL1680 the time is taken before the event is sent, so a negative value is an error.
- **No board has a hardware frame counter behind `flip_sequence`.** vc4 and LTDC estimate it from time; VOP2 and the
  SL1680 count handled interrupts.
- **`commit_to_flip_us` is not comparable between the two groups to better than about 0.7 ms** at 1080p60 (§3).
- **No driver source gives the latch window `g` as a duration.** Taken against `flip_ns`, it has a different offset
  per driver (§9).

## 2. Sources, and how near they are to the board kernels

Files were downloaded on 2026-12-31 to the dependency cache, outside this repository. The short name in the first
column stands for tree and version in every citation below. Paths are under `drivers/gpu/drm/` unless they start with
`soc/` or `arch/`, or are `Makefile`. `drm_vblank.c` is always the copy of the tree named.

| Short name | Tree, ref, commit | Board and its kernel | Trust |
|---|---|---|---|
| `rpi-6.18.50` | `raspberrypi/linux`, tag `stable_20260911`, `cff533aec2fa601846766b32ff57204e0a61bed7` | Raspberry Pi 5, `6.18.50+rpt-rpi-2712` ([page](observed/rpi5-precompose-fill-multi-2026-12-27.md)) | same tree and version; that the package was built from this tag is inferred |
| `rpi-6.12.47` | `raspberrypi/linux`, tag `stable_20250916`, `359f37f0faefb712add32a39f98751aea67d5c1f` | reTerminal CM4, `6.12.47+rpt-rpi-v8` ([page](observed/reterminal-cm4-precompose-fill-multi-2026-12-27.md)) | as above |
| `stable-6.18.55` | `gregkh/linux`, tag `v6.18.55`, `725bd2f3c81d54edccb66fead01d4c0c222e2231` | NanoPC-T6, `6.18.55-current-rockchip64` ([page](observed/nanopc-t6-precompose-fill-multi-2026-12-27.md)) | same version; Armbian adds patches, none to the VOP2 driver in the directory read by [`rk3588-armbian-vop2-patches.md`](rk3588-armbian-vop2-patches.md) |
| `rk-6.12.58` | `armbian/linux-rockchip` (mirror of the Rockchip vendor tree), tag `linux-6.12-stan-rkb0`, `f34ce119daa3ba3a525ed42e63667ad3d5bc817f` | OK3572-C, `6.12.58` ([page](observed/ok3572-c-lease-precompose-fill-multi-2026-12-27.md)) | the Forlinx tree itself: **not found**. Same version (`Makefile:2-4`) and it has the RK3572 (`rockchip/rockchip_drm_vop2.c:1384`); Forlinx changes are unknown. The event send is the same in Rockchip's 6.12.69 (`rockchip-linux/kernel` `470f9dccbdc42e7b8a824d0a5c5640a10e9457d2`, `rockchip/rockchip_drm_vop2.c:17249-17261`, called at `:17657-17658` and `:17888-17889`; here `:17022-17034`, `:17336-17337`, `:17566-17567`) |
| `syna-drv-2.1.0` | `synaptics-astra/linux_6_12-drivers-synaptics`, branch `scarthgap_6.12_v2.1.0`, `a7bbf8dfa787cffb797bdeddf90307433a0a57b5` | Luna SL1680, `6.12.11` ([page](observed/sl1680-precompose-fill-multi-2026-12-27.md)) | which release Torizon built: **not found**. In `synaptics-astra/linux_6_12-main` the branches v2.0.0 (`c88e8c92b5abf190803ae3e16bc18bb5b0ed7b8e`) and v2.1.0 are 6.12.11, v2.2.0 (`06254e7dde3746853f4bbcf961ed7c9f31d67572`) is 6.12.62 (`Makefile:2-4` in each). The vblank thread, flip and `vpp_isr.c` code cited here is the same in v2.0.0 (`a2132ba3750b9d1faee3139493ed950b81306d3d`): under `soc/berlin/modules/`, `drm/drm_syna_crtc.c` and `vpp/source/vpp_isr.c` are byte-identical, so the line numbers hold; the thread is at `drm/drm_syna_drv.c:84-88` and its wait at `drm/syna_vpp.c:116-120`. The display firmware is not public |
| `syna-main-2.1.0` | `synaptics-astra/linux_6_12-main`, branch `scarthgap_6.12_v2.1.0`, `66c9adc59f3018aade396ee1e56f53270ae545fd` | Luna SL1680, DRM core | as above; its `drm_vblank.c` is byte-identical to that of `rk-6.12.58` and `rpi-6.12.47` |
| `st-6.6.129` | `STMicroelectronics/linux`, tag `v6.6-stm32mp-r3.1`, `548f960c059bc4b9165cb69895fd67551f6061ca` | STM32MP257F-DK, `6.6.129` ([page](stm32mp257-board-scenarios-2026-12-26.md)) | same version, vendor tree; that the image was built from this tag is inferred |

Torizon's public layer (`torizon/meta-toradex-torizon`, branch `scarthgap-7.x.y`, `10d73de79ccb061bf68925e23728eac71add4137`)
builds the Luna kernel from the Synaptics recipe, and `docs/README-syn.md:118-121` there names v2.1.0 as the example. In
`dynamic-layers/meta-synaptics/recipes-kernel/linux/`, `linux-syna_%.bbappend:24` adds its one DRM patch and `:40-44`
applies it. The patch, `linux-syna/0001-drm-syna-allocate-atomic-state-before-registering.patch:18-30`, adds a
`drm_mode_config_reset` call to `syna_modeset_early_init` and does not touch the flip path (read from source, at the
branch tip, which can be newer than the board's image).

## 3. The table

Times in lines or µs assume the standard 1920x1080@60 timing: 2200 x 1125 at 148.5 MHz, 14.8 µs per line, 45 blank
lines (4 front porch, 5 sync, 36 back porch) = 0.667 ms. The boards' `htotal` and `vtotal` are not in their pages, so
these durations are **inferred**, not observed. "Take" means the hardware switching to the new state.

| Board | Timestamp hook, scanout position | What `flip_ns` stands for | Where the event is sent | When the hardware takes the state, against the event | `flip_sequence` | `commit_to_flip_us` ends at | Flip to seen negative? |
|---|---|---|---|---|---|---|---|
| Raspberry Pi 5 (vc4, HVS gen 6) | both: `rpi-6.18.50` `vc4/vc4_crtc.c:1191`, `:1202` (read from source) | end of the vertical blank, computed as interrupt entry plus the blank length: `vc4/vc4_crtc.c:210-215`, `drm_vblank.c:806` (read from source) | front-porch-start interrupt, only if the HVS already runs the new display list: `vc4/vc4_crtc.c:810`, `:847-857` (read from source) | before the event, close to the start of the blank: `vc4/vc4_crtc.c:189-196`, `:218-222` (inferred, §5) | no hardware counter; estimated from time: `drm_vblank.c:326-339` (read from source) | first active line of the first new frame: `flip_ns` is the end of the blank, `rpi-6.18.50` `vc4/vc4_crtc.c:210-215`, `drm_vblank.c:803-806`, and the event waits for the new display list, `vc4/vc4_crtc.c:853-855` (inferred) | **yes**, down to about -0.667 ms: the event is sent in the interrupt at the start of the blank, `rpi-6.18.50` `vc4/vc4_crtc.c:882-883`, `:855`, with the stored time of its end, `:210-215`, `drm_vblank.c:806`, `:1151-1158` (inferred) |
| reTerminal CM4 (vc4, HVS gen 5) | both: `rpi-6.12.47` `vc4/vc4_crtc.c:1192`, `:1203` (read from source) | as the Pi 5: `vc4/vc4_crtc.c:209-214`, `drm_vblank.c:787` (read from source) | as the Pi 5: `vc4/vc4_crtc.c:808`, `:845-855` (read from source) | as the Pi 5: `vc4/vc4_crtc.c:188-195`, `:217-221` (inferred, §5) | as the Pi 5: `drm_vblank.c:317-330` (read from source) | as the Pi 5: `rpi-6.12.47` `vc4/vc4_crtc.c:209-214`, `drm_vblank.c:784-787`, `vc4/vc4_crtc.c:851-853` (inferred) | **yes**, down to about -0.667 ms, as the Pi 5: `rpi-6.12.47` `vc4/vc4_crtc.c:880-881`, `:853`, `:209-214`, `drm_vblank.c:787`, `:1132-1139` (inferred) |
| NanoPC-T6 (mainline VOP2) | neither: `stable-6.18.55` `rockchip/rockchip_drm_vop2.c:2147-2157` (read from source) | `ktime_get()` while the frame-start interrupt is handled: `drm_vblank.c:899` (read from source) | frame-start interrupt, if the port's config-done bit is clear: `rockchip/rockchip_drm_vop2.c:2234-2243` (read from source) | before the event; at or before that frame start: `stable-6.18.55` `rockchip/rockchip_drm_vop2.c:2234-2243` (inferred, §6). Exact line: not found | no hardware counter; one per handled interrupt: `drm_vblank.c:346` (read from source) | frame start plus interrupt latency, about 41 lines (0.61 ms) before the first active line: clock read from the interrupt handler, `stable-6.18.55` `rockchip/rockchip_drm_vop2.c:2234-2235`, `drm_vblank.c:899`; line count from `rockchip/rockchip_drm_vop2.c:1626`, `:1705-1707`, `:1730` (inferred, §6) | **no**: the clock is read first, `stable-6.18.55` `rockchip/rockchip_drm_vop2.c:2235`, `drm_vblank.c:899`, and the event is sent after it with that time, `rockchip/rockchip_drm_vop2.c:2241`, `drm_vblank.c:1145-1152` (inferred) |
| OK3572-C (vendor VOP2) | neither: `rk-6.12.58` `rockchip/rockchip_drm_vop2.c:16993-17010` (read from source) | as the T6: `drm_vblank.c:886` (read from source) | first frame-start interrupt after the event is stored, **without** a config-done test: `rockchip/rockchip_drm_vop2.c:17548-17567`, `:17022-17033` (read from source) | normally before the event: `rk-6.12.58` `rockchip/rockchip_drm_vop2.c:16465`, `:16479`, `:16487-16494` (inferred, §6). Exact line: not found | as the T6: `drm_vblank.c:337` (read from source) | as the T6: `rk-6.12.58` `rockchip/rockchip_drm_vop2.c:17548`, `:17566`, `drm_vblank.c:886`; line count from `rockchip/rockchip_drm_vop2.c:12197`, `:12521-12523` (inferred, §6) | **no**, as the T6: `rk-6.12.58` `rockchip/rockchip_drm_vop2.c:17566`, `drm_vblank.c:886`, then `rockchip/rockchip_drm_vop2.c:17567`, `:17030`, `drm_vblank.c:1132-1139` (inferred) |
| Luna SL1680 (`synaptics`) | neither: `syna-drv-2.1.0` `soc/berlin/modules/drm/drm_syna_crtc.c:315-323`, `soc/berlin/modules/drm/port/dmabuf/drm_syna_port.h:18-19` (read from source) | `ktime_get()` when the vblank **thread** runs: `syna-main-2.1.0` `drm_vblank.c:886`; `syna-drv-2.1.0` `soc/berlin/modules/drm/drm_syna_drv.c:100-104` (read from source) | first pass of that thread after the flush: `soc/berlin/modules/drm/drm_syna_crtc.c:385-394`, `:299-301` (read from source) | not found. The frame is handed to closed firmware at the interrupt, normally before the event: `soc/berlin/modules/vpp/source/vpp_isr.c:81-86`, `:146-159` (read from source) | no hardware counter; one per thread pass: `syna-main-2.1.0` `drm_vblank.c:337` (read from source) | the vertical blank interrupt plus the wake-up of two threads: `syna-drv-2.1.0` `soc/berlin/modules/vpp/source/vpp_isr.c:67-69`, `:139`, `:156-159`, `soc/berlin/modules/drm/drm_syna_drv.c:101-103`, `soc/berlin/modules/drm/drm_syna_crtc.c:388`; `syna-main-2.1.0` `drm_vblank.c:886` (inferred); its line in the frame: not found | **no**: the clock is read first, `syna-drv-2.1.0` `soc/berlin/modules/drm/drm_syna_crtc.c:388`, `syna-main-2.1.0` `drm_vblank.c:886`, and the event is sent after it with that time, `syna-drv-2.1.0` `soc/berlin/modules/drm/drm_syna_crtc.c:390-393`, `:300`, `syna-main-2.1.0` `drm_vblank.c:1132-1139` (inferred) |
| STM32MP257F-DK (`stm` LTDC) | both: `st-6.6.129` `stm/ltdc.c:1544`, `:1556`, `:1444` (read from source) | end of the vertical blank, computed from the line counter: `stm/ltdc.c:1414-1426`, `drm_vblank.c:785` (read from source) | threaded line interrupt, one line after the active area: `stm/ltdc.c:1209`, `:1012-1014`, armed at `:1364-1365` (read from source) | "at next vblank": `stm/ltdc.c:2012-2015` (read from source); before or after the event: not found | no hardware counter; estimated from time: `drm_vblank.c:309-322` (read from source) | first active line after the event's blank: `st-6.6.129` `stm/ltdc.c:1414-1426`, `drm_vblank.c:782-785` (inferred); that it is the first **new** line is not found | **yes**, down to about -0.65 ms: the interrupt is one line after the active area, `st-6.6.129` `stm/ltdc.c:1209`, its thread sends the event, `:1012-1014`, `drm_vblank.c:1942-1955`, with the time of the end of the blank, `stm/ltdc.c:1414-1426`, `drm_vblank.c:785` (inferred) |

## 4. The DRM core part, common to all six

[`drm-flip-event-timestamp-source.md`](drm-flip-event-timestamp-source.md) covers the core at v6.6. What this page adds:

- **The core is the same where it matters** in the versions above. With a driver hook the time is
  `etime - delta_ns`, "for end of vblank"; without one it is `ktime_get()`: `rk-6.12.58` `drm_vblank.c:784-787`,
  `:877-886`; `st-6.6.129` `:782-785`, `:876-885`; `stable-6.18.55` `:797-800`, `:890-899`; `rpi-6.18.50` `:806`,
  `:905` (read from source).
- **Both send paths carry the same stored time.** `drm_crtc_send_vblank_event` and `drm_handle_vblank_events` each
  read `drm_vblank_count_and_time`: `rk-6.12.58` `drm_vblank.c:1132`, `:1885`, `:1898`; `st-6.6.129` `:1932-1956`
  (read from source). This settles the older page's open point on the arm path.
- **A flip event does not get time 0 from the "invalid timestamp" branch on these boards.** That branch of
  `drm_update_vblank_count` stores zero only when the count changes without a precise time outside an interrupt; with
  no hardware counter the change is then 0 and the function returns first: `rk-6.12.58` `drm_vblank.c:337`,
  `:361-364`, `:372-373` (read from source; the conclusion is inferred). `drm_reset_vblank_timestamp` also stores
  zero, when vblank is switched on without a precise time: `rk-6.12.58` `drm_vblank.c:262-269` (read from source).
- **How the count is made.** None of the four drivers sets `max_vblank_count` or a `get_vblank_counter` hook (search
  of the driver directories in §2, read from source). The core then has two ways: with a precise time, the time since
  the last stored vblank divided by the frame duration and rounded; without one, plus 1 per handled interrupt:
  `rk-6.12.58` `drm_vblank.c:317-338` (read from source).
- **What that means between two composed frames** (inferred). vc4 turns the interrupt off as soon as nobody waits
  (`vblank_disable_immediate`: `rpi-6.18.50` `vc4/vc4_kms.c:1193`, `rpi-6.12.47` `:1162`), so the periods that pass
  during a long blend are *calculated*, not counted. An error of less than half a period is rounded away. The other
  drivers do not set that flag, so by default the interrupt stays on for 5 s (`rk-6.12.58` `drm_vblank.c:162`,
  `:1256-1258`): LTDC still calculates from time, VOP2 and the SL1680 count, and an interrupt that is lost or merged
  is missing from the count.
- The event time is truncated to whole µs: `rk-6.12.58` `drm_vblank.c:1041` (read from source).

## 5. vc4: Raspberry Pi 5 and reTerminal CM4

[`vc4-flip-event-timing-source.md`](vc4-flip-event-timing-source.md) describes the path at 6.6. The interrupt, the
display-list test and the scanout helper are the same in both versions read here (`diff` of `vc4_crtc.c`: only the
async flip callback, the load calculation, a background colour property and a driver callback name differ; read from
source).

- **Timestamp.** The interrupt handler stores `t_vblank = ktime_get()` at entry (`rpi-6.18.50` `vc4/vc4_crtc.c:877`,
  `rpi-6.12.47` `:875`). In the interrupt the helper reports a position of minus the whole blank with that time as
  base (`rpi-6.18.50` `:198-215`), so `flip_ns = t_vblank + (vtotal - vdisplay)` lines (read from source, with the
  core's subtraction). It is an estimate: the interrupt latency at entry stays in it (inferred). The comment says it
  assumes "the irq handler got called close to first line of vblank".
- **Event.** Sent in the same interrupt, right after the count is updated, if the display list the HVS reports as
  active equals the new one; otherwise the next interrupt tries again (`rpi-6.18.50` `:882-883`, `:847-857`; read from
  source).
- **Take.** The driver comments say that in the blank the HVS, "after getting the VSTART restart signal from the PV,
  just started refilling its fifo" from the new framebuffers, and that a FIFO not yet full means "the very beginning
  of vblank" (`rpi-6.18.50` `:189-196`, `:218-222`; read from source). So the new list is taken near the start of the
  blank and the interrupt already sees it (inferred).
- **The older vc4 page said otherwise until it was corrected on 2026-12-31.** Its §2 and §4 inferred that the event
  comes about one active area *after* the new content began to scan out; they now agree with this page. The uncomposed
  control of the [reTerminal page](observed/presented-compose-reterminal-2026-12-31.md) does not fit the earlier
  reading: commits start 1531 µs after the previous `flip_ns`, well inside the active area, and still flip one period
  after it with `flip_seq_diff` 1 (that page's medians, 2026-12-31). A list written then can only be active at the next
  interrupt if it is taken by the end of that same frame (inferred). For the Pi 5 the same reading rests on the same
  code (inferred, not measured).
- **`commit_to_flip_us`:** from the commit call to the first active line of the first frame with the new content. The
  hardware took the state about one blank (0.667 ms) earlier (inferred).
- **Negative flip to seen:** expected, not an error. The event leaves at the start of the blank and carries the time
  of its end. The delay from interrupt entry to the harness is `(seen - flip_ns) + (vtotal - vdisplay)` lines
  (inferred), with the real mode's `htotal`, `vtotal` and clock.

## 6. VOP2: NanoPC-T6 and OK3572-C

[`rk3588-vop2-flip-source.md`](rk3588-vop2-flip-source.md) covers the mainline path; the flip path of v6.18.55 is the
same ([`rk3588-vop2-layer-wait-source.md`](rk3588-vop2-layer-wait-source.md)).

- **Timestamp.** `vop2_crtc_funcs` has no timestamp hook in either tree, so the time is the clock at
  `drm_crtc_handle_vblank`, called directly in the interrupt handler (`stable-6.18.55`
  `rockchip/rockchip_drm_vop2.c:2235`; `rk-6.12.58` `rockchip/rockchip_drm_vop2.c:17566` or, with one merged interrupt line,
  `:17336`; read from source). It includes the interrupt latency (inferred).
- **Which line.** The interrupt is `FS_FIELD`, "frame start" by name; the line is not stated. The timing registers
  count from the start of vertical sync: active start is `vtotal - vsync_start` (`stable-6.18.55` `:1626`, `:1705`,
  `:1730`; `rk-6.12.58` `:12197`, `:12521`; read from source). If frame start is line 0 of that count, it is 4 lines
  after the blank begins and 41 lines before the first active line (inferred).
- **Event, mainline.** Sent only if the config-done bit is clear, so the hardware has taken the state by then
  (`stable-6.18.55` `:2237-2243`; read from source, the meaning inferred as in the older page).
- **Event, vendor.** The handler does not test the bit (`rk-6.12.58` `:17022-17033`). Instead the commit writes
  config-done, waits until a frame-start interrupt that is already pending has been handled, and only then stores the
  event (`:16465`, `:16479`, `:16487-16494`; read from source). The comment in the same file reads the cleared bit as
  "current frame is take effect" (`:1948`).
- **Late by one.** In both trees a frame start that falls between the config-done write and the storing of the event
  can take the state without sending the event; it then goes out one period late (inferred; `stable-6.18.55`
  `:1863-1874`).
- **`commit_to_flip_us`:** from the commit call to the handling of the frame start at which the state is in effect.
  The first new line follows about 0.61 ms later (inferred).
- **Negative flip to seen:** not possible: the clock is read before the event is queued, on the same clock as the
  harness (inferred). A negative value would mean a fault in the record or a different kernel. The value contains the
  time from the clock reading to the harness, but not the interrupt latency before it.

## 7. SL1680: `synaptics`

[`sl1680-display-source.md`](sl1680-display-source.md) §9 describes the software vblank thread at v2.7.0. At the
6.12.11 releases (paths under `soc/berlin/modules/`, tree `syna-drv-2.1.0`):

- **Which path.** The driver has two interrupt paths. The public device tree sets `enable_ampless_boot = <1>`
  (`syna-main-2.1.0` `arch/arm64/boot/dts/synaptics/dolphin.dtsi:1254`), and that forces "recovery" mode
  (`vpp/source/vpp.c:138-142`), whose init installs the handler and thread described here (`vpp/source/vpp_api.c:494-506`;
  read from source). That the board uses this path is inferred; its device tree was not compared.
- **Timestamp.** The hard interrupt only queues a message (`vpp/source/vpp_isr.c:48-73`). A first thread takes it,
  calls the firmware and raises a semaphore (`:138-159`). A second thread waits on that and then calls the DRM core
  (`drm/syna_vpp.c:131-135`, `drm/drm_syna_drv.c:100-104`, `drm/drm_syna_crtc.c:388`; read from source). With no
  hook, `flip_ns` is the clock in the second thread, so it includes the interrupt latency, two thread wake-ups **and**
  the firmware call (inferred).
- **A trap.** The debugfs file `hw_vsync` can replace the wait by a 16 to 17 ms sleep; the default is the real
  interrupt (`drm/syna_vpp.c:131`, `:151-153`, `drm/drm_syna_debugfs.c:19`; read from source). With the sleep, flip
  times would not follow the display at all (inferred).
- **Which line.** The interrupt that signals CRTC 0 is named VBI (`vpp/include/configs/chip-vsxxx/vpp_intrs.h:10-11`,
  `:26`, `:30-33`; read from source). Its position in the frame: **not found**.
- **Event.** Sent on the first pass of the second thread after `atomic_flush` stored it
  (`drm/drm_syna_crtc.c:203-207`, `:385-394`). Nothing asks the hardware whether it took the frame (read from source).
- **Take.** The plane update only queues the frame (`drm/syna_vpp.c:866`, `:895`, `:919`;
  `vpp/source/vpp_api.c:435-436`). At the next interrupt the first thread passes it to the firmware, before it signals the
  second one (`vpp/source/vpp_isr.c:120-129`, `:146-159`; read from source). Whether the firmware shows it in that
  blank or the next is **not found**. The event normally follows the hand-over; a flush that falls between the two
  threads' work can get its event before its frame was handed over, and an interrupt between the plane update and
  the flush makes it one period late (inferred, not measured).
- **`commit_to_flip_us`:** from the commit call to the second thread's handling of a vertical blank after the commit.
  It is an upper bound for that interrupt's time, and **not** proof that the picture changed there (inferred).
- **Negative flip to seen:** not possible, as on VOP2 (inferred). The value leaves out the threads' own delay.
- **Count.** An interrupt that arrives while the first thread still has one of its kind pending is dropped
  (`vpp/source/vpp_isr.c:59-62`, `:161`; read from source), so `flip_seq_diff` can come out too small. If only the
  second thread is late, its passes run one after the other: the count is right and the times are bunched (inferred).

## 8. LTDC: STM32MP257F-DK

[`stm32mp257-ltdc-vblank-source.md`](stm32mp257-ltdc-vblank-source.md) (v6.18) and
[`stm32mp257-ltdc-flip-event-timing-source.md`](stm32mp257-ltdc-flip-event-timing-source.md) (v6.6) describe the path;
the first leaves the timestamp correction unread. In `st-6.6.129`:

- **Timestamp.** The helper reads the current line from `LTDC_CPSR`. After the active area the position is
  `line - vtotal - active start`, which is negative; before it ends it is the line within the active area
  (`stm/ltdc.c:1414-1426`; read from source). Both give the start of the same active area, so the delay of the
  interrupt thread is corrected as long as it runs before that active area ends (inferred). This is a real
  position reading, unlike the assumption vc4 makes.
- **Event.** The flush arms the event for the current count plus 1 (`stm/ltdc.c:1360-1369`, `drm_vblank.c:1107`) and
  the thread of the line interrupt sends it (`stm/ltdc.c:1012-1014`; read from source).
- **Take.** Each plane asks for a reload at vertical blanking (`stm/ltdc.c:2012-2015`; the per-plane path is set for
  hardware 4.1, `:2552-2565`; read from source). The line at which it happens is in the reference manual, not in the
  driver: **not found**. No code waits for it.
- **Near the boundary.** The arm call updates the count from the scanout position first (`drm_vblank.c:416`; read from
  source). A flush that runs after the line interrupt's line but before its thread therefore counts that blank as
  past and gets the next one; the new picture may have been taken already, and `commit_to_flip_us` is then one
  period too long (inferred).
- **`commit_to_flip_us`:** from the commit call to the first active line after the blank in which the event was sent.
  If the reload is done in that blank, this is the first new line (inferred; not measured).
- **Negative flip to seen:** possible and not an error, if thread and client together take less than the rest of the
  blank, about 0.65 ms. Adding the blank length gives an approximate delay from the line interrupt; it is one line too
  long (inferred).

## 9. Reading the three quantities, and the latch window `g`

(All inferred from §4 to §8; durations for the timing of §3.)

| | vc4 (Pi 5, reTerminal), §5 | VOP2 (T6, OK3572-C), §6 | SL1680, §7 | LTDC (STM32MP257F-DK), §8 |
|---|---|---|---|---|
| `commit_to_flip_us` (inferred) | to the first new active line | to the frame-start interrupt; add about 0.61 ms for the first active line | to the vblank thread; offset to the first active line not found | to the first active line after the event |
| Flip to seen, `commit_start + latency - flip_ns` (inferred) | negative is normal; add 0.667 ms for the time since the interrupt | never negative; lacks interrupt latency | never negative; lacks interrupt, thread and firmware delay | negative is normal; add about 0.65 ms for the time since the line interrupt |
| Take, against `flip_ns` (inferred) | about one blank **before** | shortly before | not found | not found; "vertical blanking" |

[`precomposition-latch-budget.md`](precomposition-latch-budget.md) §2 defines `g` as how long before the boundary `L`
the new state must be in the hardware, and `d` as the delay from the latch to the engine learning of it.

- **`g` stays not measured on all six boards.** The sources give where the state is taken (vc4, VOP2) or not even that
  (SL1680, LTDC), and no setup time.
- **If `flip_ns` is used as `L`, the offset belongs to `g`.** On vc4 the last moment for a commit is about 0.667 ms
  *before* `flip_ns`, plus the unknown setup time, so `g` against `flip_ns` is at least about one blank. On VOP2 it is
  the unknown setup time plus or minus little: interrupt latency makes `flip_ns` late, which adds to `g` in the same
  way. On LTDC it is between 0 and about one blank plus setup time, depending on the reload line. On the SL1680 no
  value can be given.
- **A `g` from an experiment** (commits moved closer to the flip until one slips a period) is a `g` against `flip_ns`,
  and includes this offset. It must not be compared between drivers without removing it.
- **`d` must use the same `L`.** Flip to seen is `d` against `flip_ns`. On vc4 and LTDC it can be negative, while the
  budget needs a delay of at least 0. Either use it with a `g` that is also against `flip_ns`, or add the blank to
  `d` and take it out of `g`. The sum `g + d` is then the same; mixing the two miscounts it by one blank.
- **Over many periods the offset cancels:** a difference between two flips on one board (`flip_seq_diff`, flip to
  flip) needs no correction.

## 10. Not done, not found

- No board run: every statement about what a board does is inferred from source. The boards' modes, and that their
  packages were built from the pinned commits, were not checked.
- Not found: the Forlinx kernel source; the Synaptics release in the board's image; when the SL1680 firmware takes a
  frame, and the line of its VBI interrupt; the line of VOP2's frame-start interrupt and of the LTDC reload (both need
  the reference manuals).
- Interlaced modes, the DSI outputs, variable refresh and writeback are not covered.
