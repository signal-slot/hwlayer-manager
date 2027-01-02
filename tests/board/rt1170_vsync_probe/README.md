# Frame interval of the default eLCDIF path on the i.MX RT1170 (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170. It measures
the frame interval of the display path Zephyr already has for the RK055 MIPI
panel (eLCDIF, MIPI DSI, panel shield) with the DWT cycle counter.

[`docs/rt1170-rk055-frame-period-source.md`](../../../docs/rt1170-rk055-frame-period-source.md)
derives two candidates from source and leaves the choice to a board:

| Candidate | Pixel clock | Period, `rk055hdmipi4ma0` | Period, `rk055hdmipi4m` |
|---|---|---|---|
| a | devicetree `clock-frequency`, 62.346 MHz | 16.035 ms | 16.667 ms |
| b | 528 MHz / 9, what `soc.c` programs, 58.667 MHz | 17.041 ms | 17.712 ms |

[`docs/precomposition-latch-budget.md`](../../../docs/precomposition-latch-budget.md)
needs that period (`T`). The app computes both candidates from the devicetree
of the build, so they follow the shield.

**Status: host build only, not run on a board** (2027-01-01). No figure here
is a measurement.

**Timing evidence only.** It never counts toward M1 to M3 and does not choose
the M3-06 third target; that stays the owner's decision. It uses the
unmodified upstream drivers and shield. There is no LCDIFv2 code and no
backend for the composition engine here.

## Build

Needs a Zephyr v4.5.0 workspace with `hal_nxp` and `cmsis_6`
(`scripts/prepare-zephyr.sh`) and the Zephyr SDK with `arm-zephyr-eabi`. From
the workspace (`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 --shield rk055hdmipi4ma0 -d <build>/vsync_B <repo>/tests/board/rt1170_vsync_probe
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 --shield rk055hdmipi4ma0 -d <build>/vsync_A <repo>/tests/board/rt1170_vsync_probe
```

For the older panel, replace the shield with `rk055hdmipi4m`:

```sh
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 --shield rk055hdmipi4m -d <build>/vsync_B_4m <repo>/tests/board/rt1170_vsync_probe
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 --shield rk055hdmipi4m -d <build>/vsync_A_4m <repo>/tests/board/rt1170_vsync_probe
```

The shields for this panel in the workspace (`zephyr/boards/shields/`):

| Shield | Panel controller | Upstream support for the RT1170 cm7 |
|---|---|---|
| `rk055hdmipi4ma0` | HX8394 (`himax,hx8394`) | Has its own cm7 overlay (`rk055hdmipi4ma0/boards/mimxrt1170_evk_mimxrt1176_cm7.overlay`); upstream lists revisions A and B with it (`tests/drivers/display/display_check/tests.yaml:87-88`) |
| `rk055hdmipi4m` | RM68200 (`raydium,rm68200`) | No RT1170 board file; its page names `mimxrt1170_evk//cm7` as a target (`rk055hdmipi4m/doc/index.rst:61`) and calls the panel "not recommended for new designs" (`:9`) |

**Use the shield that matches the label on the panel.** The drivers only write
to the panel (reads are not implemented, `drivers/mipi_dsi/dsi_mcux_2l.c:679-681`),
so a wrong shield, or no panel, still reports ready. The build without a
`--shield` stops with an `#error`.

`prj.conf` sets `CONFIG_BOOT_DELAY=45000`, so that the console can be attached
again after a power cycle. Zephyr's own wait for that option
(`lib/os/boot_banner.c` of Zephyr v4.5.0, before `main`) is one `k_busy_wait`
counted in 32-bit cycles, which wraps at 996 MHz and lasts only about 1.9 s
(inferred from source, not measured). So `main` first calls `wait_boot_delay()`,
which busy-waits until **45 s of uptime**.
`VSYNC-BOOT` and anything the display drivers print while they start come
before `main`, so they still print before this wait and can be lost.

Options (`-- -DCONFIG_...=...`):

| Option | Default | Meaning |
|---|---|---|
| `CONFIG_VSYNC_PROBE_INTERVALS` | 600 (300 to 3000) | Intervals recorded; 600 take about 10 s |
| `CONFIG_REGULATOR=y` | off, as upstream | Drives the panel's power enable (connector pin 32) from the shield's `regulator-fixed` node. Without it, only the pin's pull-up holds that line high (`boards/nxp/mimxrt1170_evk/mimxrt1170_evk-pinctrl.dtsi:204-209`). Try it if the panel stays dark. |

### Host build 2027-01-01 (task image)

Zephyr v4.5.0, Zephyr SDK 1.0.1. The four commands above exited 0 without a
compiler warning. So did revision B with `rk055hdmipi4ma0` and
`-- -DCONFIG_REGULATOR=y` on 2026-12-30, before the `VSYNC-PARITY` line was added. With `rk055hdmipi4ma0`, Kconfig prints one upstream warning about
`LV_Z_VDB_SIZE`: the shield's `.conf` sets an LVGL option and LVGL is off.

| Shield | Revision | FLASH | RAM (SDRAM) |
|---|---|---|---|
| `rk055hdmipi4ma0` | A | 58324 B of 16 MB | 9231296 B of 64 MB |
| `rk055hdmipi4ma0` | B | 58520 B of 64 MB | 9231296 B of 64 MB |
| `rk055hdmipi4m` | A | 62576 B of 16 MB | 9231296 B of 64 MB |
| `rk055hdmipi4m` | B | 62772 B of 64 MB | 9231296 B of 64 MB |

## What the camera should see

A static pattern, 720x1280 portrait, RGB565, with a 40-pixel white border:

```
+-----------------+
|  red   | green  |
|--------+--------|
|  blue  | yellow |
+-----------------+
```

The four colours differ, so rotation, mirroring and a red/blue swap are
visible. The picture stays after `VSYNC-DONE`.

## How a frame is timestamped

Paths are relative to `$ZEPHYR_WORKSPACE/zephyr`; `fsl_elcdif` is in
`modules/hal/nxp/mcux/mcux-sdk-ng/drivers/elcdif/`. All read from source at
v4.5.0 unless marked inferred.

**The timestamp is `DWT->CYCCNT`, read first thing in the driver's
`DISPLAY_EVENT_FRAME_DONE` callback.** One interval is the difference of two
consecutive timestamps.

1. The app registers the callback with `display_register_event_cb`
   (`include/zephyr/drivers/display.h:890-913`). The eLCDIF driver offers
   frame-done, vsync and underflow events
   (`drivers/display/display_mcux_elcdif.c:346-347`), in interrupt context
   only (`:368-372`).
2. A thread calls `display_write` in a loop with the same full-size buffer.
   The driver then scans that buffer directly, without a copy (`:104-109`).
3. Each `display_write` enables the frame-done interrupt and waits
   (`:242-246`). The enable is needed every time: the interrupt handler turns
   it off again (`:420-427`).
4. The handler reads and clears the status (`:418-419`), then calls the
   callback (`:435-441`). The HAL describes this interrupt as "when hardware
   enters vertical blanking state" (`fsl_elcdif.h:104-105`), so it comes once
   per frame at the same point of the frame (inferred).

The frame is `VDCTRL1` lines of `VDCTRL2` pixel clocks, both set from the
shield's timings (`fsl_elcdif.c:137-142`): 1312 x 762 for `rk055hdmipi4ma0`.
The pixel clock's divider is set in `soc/nxp/imxrt/imxrt11xx/soc.c:593-603`.

### Why not the other ways

- **Time between returns of `display_write`:** the same event, plus the
  semaphore wake-up and a thread switch. The callback is closer to the
  interrupt.
- **The vsync event:** the handler also turns this interrupt off after each
  event (`display_mcux_elcdif.c:431-433`), and the next `display_write` cleans
  the whole frame from the D-cache (`:151-153`) before it enables it again.
  Vsync comes only 16 lines, about 0.21 ms, after blanking starts (inferred).
  If the clean takes longer, the event is late. Frame-done has nearly a whole
  frame of margin. The app only counts vsync events.
- **Polling the eLCDIF status:** the handler clears the same bits
  (`:418-419`), so a poll would race with it.

### What could make it wrong

| Risk | What the app does, or what to check |
|---|---|
| `CYCCNT` may stop while the core sleeps in WFI (`arch/arm/core/cortex_m/cpu_idle.c:99`; [`cortex-m7-dwt-timing-source.md`](../../../docs/cortex-m7-dwt-timing-source.md) §4). Intervals would be too short. | `main` spins while the writer thread waits, so the idle thread never runs during the measurement. |
| Wrong core clock: every microsecond figure scales with it. | It is read from the CCM (`core_hz`), not assumed. That is still a register reading. For an independent check, compare the host's arrival times of `VSYNC-START` and `VSYNC-STOP` with `span_us`: the candidates are 6 % apart, 0.6 s in 10 s. |
| A missed event gives a double interval. | It shows in `us_max` and `off_median_1pct` (intervals more than 1 % from the median). The median is unaffected by a few; each one moves the mean by 1/600 of a frame (0.17 %), while the candidates are 6 % apart. |
| The interval alternates between two lengths. The median is then one of the two, not the period. | The period is the **mean**, which `VSYNC-NEAREST` uses. `VSYNC-PARITY` gives the mean of the even and of the odd intervals. If they differ, either the frame length changes or the callback is delayed on every second frame: this log cannot tell which. A pattern over three or more frames does not show. |
| Interrupt latency moves single timestamps. | It affects min and max. A constant delay cancels out in the difference. |
| Old status bits: the eLCDIF starts at init (`display_mcux_elcdif.c:501-503`), long before the first write, so the first event can be stale. | The first 8 frames are dropped. |
| FIFO underflow. | Counted in `underflow_events`; at most one per `display_write` (`:428-430`). Whether it changes the frame length is not known from source: distrust a run with a high count. |
| It is the eLCDIF's output frame, not the glass. | The panel's own refresh is not measured. A camera confirms only that a picture is there. |

`period_from_root_ns` is computed from the CCM divider register. It is a
prediction, not a measurement; the `VSYNC` line is the measurement.

## Console output

```
VSYNC-BOOT app=rt1170_vsync_probe starting display drivers
VSYNC-PROBE v1 board=<target> panel=<compatible> output=<WxH> intervals=<n>
VSYNC-INFO display=<name> ready=<0|1> panel=<name> ready=<0|1>
VSYNC-INFO core_hz=<n> sys_clock_hw_cycles_per_sec=<n>
VSYNC-INFO lcdif_root_hz=<n> mux=<n> div=<n> frame_clocks=<n> period_from_root_ns=<n>
VSYNC-INFO candidate_a_ns=<n> (devicetree clock) candidate_b_ns=<n> (divider <n>)
VSYNC-INFO dwt_cycles_in_1ms_busy_wait=<n>
VSYNC-INFO pattern border=white top_left=red ...
VSYNC-START warmup=8
VSYNC-STOP frames=<n> span_us=<n>
VSYNC-INFO writes=<n> vsync_events=<n> underflow_events=<n>
VSYNC-CYCLES min=<n> median=<n> max=<n> core_hz=<n> off_median_1pct=<n>
VSYNC intervals=<n> us_min=<n> us_median=<n> us_max=<n>
VSYNC-PARITY even_ns=<n> odd_ns=<n> mean_ns=<n>
VSYNC-NEAREST candidate=<a|b> candidate_ns=<n> mean_ns=<n> distance_ppm=<n>
VSYNC-DONE status=<ok|nopanel|fail>
```

`VSYNC-PARITY` counts the measured intervals from 0, after the warm-up;
`mean_ns` is the mean of all of them.

`VSYNC-NEAREST` names the candidate nearest to `mean_ns`, always one of the two. Read `distance_ppm` with it: a
large distance means neither candidate fits.

| Status | Meaning |
|---|---|
| `ok` | All intervals recorded. It does not judge the values. |
| `nopanel` | The eLCDIF or the panel controller device is not ready; nothing measured. A missing panel may not cause this, because the drivers never read from it. |
| `fail` | A `VSYNC-ERROR` line says why, for example no frame for 1 s. |

If the log stops after `VSYNC-BOOT`, a display driver hung during its init:
the DSI transfer polls without a time limit
(`modules/hal/nxp/mcux/mcux-sdk-ng/drivers/mipi_dsi_split/fsl_mipi_dsi.c:1080-1099`).
The app cannot report a status then.

Flash path and console are facts of the board session and are not recorded
here.

Save the console output of one run to a file and, from the repository root,
with the date of the run:

```sh
python3 -I scripts/rt1170-vsync-report.py --date YYYY-MM-DD console.log
```

It checks the log and prints the intervals, the refresh rate, the nearest
candidate and whether the interval alternates as Markdown, or refuses the log
([`scripts/rt1170-vsync-report-README.md`](../../../scripts/rt1170-vsync-report-README.md)).
