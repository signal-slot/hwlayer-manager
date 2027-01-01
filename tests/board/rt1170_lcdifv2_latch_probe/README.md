# Does display_write return before the RT1170's LCDIFv2 latches the frame? (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170. It moves the
display path of the RK055 MIPI panel from the eLCDIF to the LCDIFv2, calls the
**unmodified upstream driver** at chosen times and records when each
`display_write` returned and when the controller's shadow-load bit cleared.
The question, its cases A to D and the test design are in §4.1 of
[`docs/rt1170-lcdifv2-source.md`](../../../docs/rt1170-lcdifv2-source.md)
("the page").

**Status: host build only, not run on a board** (2027-01-01). **Nothing is
measured**; no number in this file is a board figure.

**Portability and timing evidence only.** It never counts toward M1 to M3 and
does not choose the M3-06 third target; that stays the owner's decision. This
is a probe: no display backend, no link to the composition engine, layer 0
only.

## Build

Needs a Zephyr v4.5.0 workspace with `hal_nxp` and `cmsis_6`
(`scripts/prepare-zephyr.sh`) and the Zephyr SDK with `arm-zephyr-eabi`. From
the workspace (`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 --shield rk055hdmipi4ma0 -d <build>/lcdifv2_B <repo>/tests/board/rt1170_lcdifv2_latch_probe
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 --shield rk055hdmipi4ma0 -d <build>/lcdifv2_A <repo>/tests/board/rt1170_lcdifv2_latch_probe
```

Without `--shield`, `CMakeLists.txt` selects the same shield. No other shield
builds: `app.overlay` holds this panel's timings.

| Option (`-- -DCONFIG_...=...`) | Default | Meaning |
|---|---|---|
| `CONFIG_LCDIFV2_PROBE_DELAY_REPEATS` | 20 | Calls per point of the delay sweep (18 points) |
| `CONFIG_LCDIFV2_PROBE_PHASE_REPEATS` | 20 | Calls per point of the phase sweep (87 points) |
| `CONFIG_LCDIFV2_PROBE_PHASE_STEP_NS` | 500 | Step of the fine part of the phase sweep |
| `CONFIG_LCDIFV2_PROBE_PHASE_STEPS` | 40 | Fine steps on each side of the centre |
| `CONFIG_LCDIFV2_PROBE_PHASE_CENTER_NS` | 0 | Moves the whole phase sweep |
| `CONFIG_LCDIFV2_PROBE_PRINT_CALLS` | y | One `LCDIFV2-CALL` line per call |
| `CONFIG_BOOT_DELAY` | 45000 | ms of uptime before the header, to attach the console again after a power cycle; `main` waits for it itself, as [`../rt1170_latch_probe`](../rt1170_latch_probe/README.md) does. `LCDIFV2-BOOT` and driver messages come before it. |

With the defaults expect 6 to 7 minutes from reset to `LCDIFV2-DONE` and
about 0.6 MB of log (inferred: 2100 trials of 8 to 9 frames on average, 115200 baud).
Give the capture script `--done LCDIFV2-DONE --timeout 900`
([runbook](../../../docs/rt1170-session-runbook.md), step 6).

### Host build 2027-01-01 (task image)

Zephyr v4.5.0, Zephyr SDK 1.0.1. Both commands exited 0 with no compiler
warning. Kconfig prints the upstream warning about `LV_Z_VDB_SIZE` that
[`../rt1170_vsync_probe`](../rt1170_vsync_probe/README.md) describes.

| Revision | FLASH | RAM (SDRAM) |
|---|---|---|
| A | 58104 B of 16 MB | 3700544 B of 64 MB |
| B | 58304 B of 64 MB | 3700544 B of 64 MB |

On 2026-12-31 two builds that must fail, revision B, exited 1 with the app's own message:
with an empty `-DDTC_OVERLAY_FILE`, so that the display stays on the eLCDIF
(`zephyr,display is not the LCDIFv2; app.overlay must move it`), and with
`--shield rk055hdmipi4m`.

The same day an earlier `src/main.c` ran under QEMU against a fake controller, outside
this repository, to check the threads, the sweeps and the watcher. That says
nothing about the LCDIFv2. The current source runs against a simulated LCDIFv2 in
[`../mps2_an500_lcdifv2_latch_probe`](../mps2_an500_lcdifv2_latch_probe/README.md).

## Moving the display to the LCDIFv2

Zephyr v4.5.0 (`41d10b59730`), all read from source. Paths are relative to
`zephyr/`; **shield** = `boards/shields/rk055hdmipi4ma0/rk055hdmipi4ma0.overlay`,
**cm7** = `boards/nxp/mimxrt1170_evk/mimxrt1170_evk_mimxrt1176_cm7.dts`,
**soc.c** = `soc/nxp/imxrt/imxrt11xx/soc.c`.

The board puts the label `zephyr_lcdif` on `&lcdif` (cm7:91-92) and the shield
writes to that label, so its settings land on the eLCDIF. An application
overlay is applied after the shield and cannot move the label. It repeats the
settings on `&lcdifv2`; `src/main.c` asserts that both nodes hold the same
values.

| What | Upstream | In `app.overlay` |
|---|---|---|
| `zephyr,display` | shield:11 | `&lcdifv2` |
| Node status | shield:35; both `disabled` in `dts/arm/nxp/imxrt/imxrt11xx/nxp_rt11xx.dtsi:403`, `:411` | `lcdifv2` okay, `lcdif` disabled. With both enabled, soc.c:740-744 would pick the eLCDIF |
| Panel size | shield:36-37 | 720 x 1280 |
| Pixel format | shield:59 | RGB565 |
| Timings, pixel clock | shield:39-57 | the same values; the driver reads them at `drivers/display/display_mcux_lcdifv2.c:311-332` |
| Backlight GPIO | shield:60 | the same pin |
| Pinctrl | `boards/nxp/mimxrt1170_evk/mimxrt1170_evk.dtsi:228-231` | nothing to do: the board gives the LCDIFv2 the same group |
| The DSI link's input | `nxp,lcdif`, shield:65; the DSI driver takes size, porches and polarities from that node (`drivers/mipi_dsi/dsi_mcux.c:315-340`) | `<&lcdifv2>` |
| `data-bus-width` | the shield's `boards/mimxrt1170_evk_mimxrt1176_cm7.overlay:13` | left out: only the eLCDIF binding has it |

**Two settings outside the devicetree:**

- **The video mux needs nothing.** Upstream sets it for both controllers:
  soc.c:742-743 selects the LCDIFv2 when its driver is built.
- **The DSI host's pixel clock figure does need something.** The driver works
  out its horizontal porches from the clock root of the *eLCDIF*
  (`dsi_mcux.c:182`, `:210-212`), and soc.c sets that root only when the eLCDIF
  driver is built (soc.c:593-604; the LCDIFv2's own root is set at :606-617).
  Before the display drivers start, `before_display()` therefore calls
  `CLOCK_SetRootClock` to give the eLCDIF root the source and divider of the
  LCDIFv2 root, as soc.c does in an eLCDIF build. The eLCDIF is disabled, so
  nothing else uses that root. The log shows the rate before and after.

**Open risks (not tried on a board):**

- Whether the panel shows a picture on this path. No upstream board file or
  sample uses the LCDIFv2 with this shield (searched `boards`, `samples`,
  `tests`). The probe does not need a picture: the LCDIFv2 makes its own
  timing, and the panel is only written to (inferred).
- The LCDIFv2 driver starts before the DSI host driver, which is what powers
  the display domain (soc.c:746-748). An eLCDIF build has the same order (both
  read from the built images).

## Method

- **Buffers:** `buf_a` and `buf_b`, 720 x 1280 RGB565, 64-byte aligned, both in
  the board's **external SDRAM** (`zephyr,sram`). They are written once, before
  the first call, and used in turn. `CONFIG_MCUX_LCDIFV2_FB_NUM=0`: the driver
  scans them directly. They differ only in the 64 x 64 block at the top left,
  which flickers on an attached panel.
- **Reads only.** The app never writes an LCDIFv2 register. Clearing the status
  would change what is measured. Only the driver clears it.
- **Three threads.** `main` has the highest priority and is the watcher. The
  probe thread calls `display_write`. A background thread runs while the probe
  thread is blocked: it keeps the core out of WFI, which could stop `CYCCNT`,
  and reads `CTRLDESCL5` during the wait.
- **Clean time:** `display_write` cleans the whole buffer from the D-cache
  before it enables the interrupt (`display_mcux_lcdifv2.c:112`, `:125`). So the
  enable comes later than the entry. The app times the same clean on its own.
- **Period `T`:** from the intervals of 120 back-to-back calls. After each
  return the flag has just been cleared, so such a call has to wait for a new
  blanking start in both readings of case B. `T` is half the median of the 119
  sums of two neighbouring intervals. If two frame lengths alternate, that is
  their mean; the median interval would be one of the two, and the predicted
  boundaries would drift.
- **Trial:** four back-to-back calls, five in odd repeats; if the last interval
  is `T`, the last return is the **anchor**, else four more, up to four times.
  Then the measured call at the chosen time, then `CTRLDESCL5` is read for two
  periods.
- **Frame parity:** the fifth call makes every second repeat one frame longer.
  The measured calls of a point then meet odd and even frames equally often,
  whatever the length of a repeat (one exception: Limits). With four calls always, a point whose
  repeats last an even number of frames would meet one kind only and read 0 or
  `n` where the truth is half. A retry adds an even number of calls, so it
  leaves the parity as it is. Use a multiple of 4 as the number of repeats.
- **Delay sweep (case B):** entry 0, 1, ... 10, 12, 14, 16, 20, 24, 28 and 32
  eighths of `T` after the anchor.
- **Phase sweep (case A):** entry at `T - clean time + at_ns` after the anchor,
  so that the driver's interrupt enable falls near the first blanking start.
  `at_ns` goes from -20 us to 20 us in steps of 0.5 us, plus 0.1, 0.3 and 1 ms
  on each side.
- **Wrap-around:** `CYCCNT` differences are unsigned 32-bit. Each trial is
  compared with the uptime and may last 4 s at most, less than one wrap at
  996 MHz.
- **Hangs:** 2 s without progress, inside or outside `display_write`, end the
  run with `LCDIFV2-ERROR` and `LCDIFV2-DONE status=fail`.

## Console output

One line each; angle brackets are placeholders.

```
LCDIFV2-BOOT app=rt1170_lcdifv2_latch_probe starting display drivers
LCDIFV2-PROBE v1 board=<target> core_hz=<n> panel=720x1280 period_ns_computed=<n> (devicetree clock, not measured) delay=<points>x<repeats> phase=<points>x<repeats>
LCDIFV2-INFO display=<name> ready=<0|1> panel=<name> ready=<0|1> fb_num=0
LCDIFV2-INFO lcdifv2_root_hz=<n> period_ns_from_root=<n> (computed, not measured) htotal=<n> vtotal=<n>
LCDIFV2-INFO dsi_dpi_root_hz=<n> dsi_dpi_root_hz_before=<n>
LCDIFV2-INFO dwt lsr=<hex> unlocked=<0|1> ctrl=<hex> count_check_cycles=<n>
LCDIFV2-INFO buffers a=<hex> b=<hex> bytes=<n>
LCDIFV2-INFO at=start uptime_ms=<n>
LCDIFV2-CAL clean_ns_min=<n> clean_ns_median=<n> clean_ns_max=<n>
LCDIFV2-CAL calls=120 t_ns_min=<n> t_ns_median=<n> t_ns_max=<n> irregular=<n> tol_ns=5000
LCDIFV2-CALL sweep=<delay|phase> at_ns=<n> rep=<n> buf=<a|b> entry_cyc=<n> ret_cyc=<n> entry_ns=<n> dur_ns=<n> boundary=<n> phase_ns=<n> pos=<at|off> int_before=<hex> l5_wait=<hex|none> l5_ret=<hex> l5_frame=<hex> set_last_ns=<n|end|none> clear_first_ns=<n|none>
LCDIFV2-POINT sweep=<delay|phase> at_ns=<n> n=<n> at=<n> off=<n> vs_blank_before=<n> sle_ret=<n> sle_frame=<n> sle_cleared=<n> dur_ns_min=<n> dur_ns_max=<n> phase_ns_min=<n> phase_ns_max=<n> clear_first_ns_min=<n|none> clear_first_ns_max=<n|none>
LCDIFV2-ERROR <what went wrong>
LCDIFV2-INFO calls=<n> off_returns=<n> (off_returns=0 does not exclude case A)
LCDIFV2-INFO at=end uptime_ms=<n>
LCDIFV2-DONE status=<ok|fail> cases=<n> errors=<0|1>
```

Header, information and calibration lines:

| Field | Meaning |
|---|---|
| `board`, `core_hz`, `panel` | Build target; core clock read from the CCM; panel size |
| `period_ns_computed` | Frame period from the devicetree's `clock-frequency`. Computed, not measured |
| `delay`, `phase` | Points and repeats of the two sweeps |
| `display`, `panel`, `ready`, `fb_num` | Device names, whether each is ready, `CONFIG_MCUX_LCDIFV2_FB_NUM` |
| `lcdifv2_root_hz`, `period_ns_from_root` | Pixel clock root from the CCM, and the period computed from it |
| `htotal`, `vtotal` | Pixel clocks per line and lines per frame, from the devicetree |
| `dsi_dpi_root_hz`, `..._before` | The clock root the DSI driver reads, now and before the app set it |
| `lsr`, `unlocked`, `ctrl`, `count_check_cycles` | State of the cycle counter; cycles counted over a short loop |
| `a`, `b`, `bytes` | Buffer addresses and size |
| `uptime_ms` | For a check of the clock against the host's arrival times |
| `clean_ns_*` | D-cache clean of one buffer, 9 runs |
| `calls`, `t_ns_min`, `t_ns_max` | Back-to-back calls; the shortest and the longest interval between their returns |
| `t_ns_median` | `T`: half the median sum of two neighbouring intervals (Method), not the median interval |
| `irregular`, `tol_ns` | Intervals more than `tol_ns` away from `T`; more than 12 end the run |

`LCDIFV2-CALL`, one per measured call:

| Field | Meaning |
|---|---|
| `sweep`, `at_ns`, `rep` | The point and the repeat. `at_ns`: for `delay`, entry after the anchor; for `phase`, planned interrupt enable after the predicted blanking start |
| `buf` | The buffer shown by this call |
| `entry_cyc`, `ret_cyc` | `CYCCNT` just before and just after `display_write`, raw 32 bits |
| `entry_ns`, `dur_ns` | Entry after the anchor; length of the call |
| `boundary` | Number of the predicted blanking start nearest to the return; the anchor is 0 |
| `phase_ns` | Return minus that blanking start, signed |
| `pos` | `at`: `phase_ns` is within 5 us; `off`: it is not |
| `int_before` | `INT_STATUS` of domain 0 just before entry. Bit 0 VSYNC, bit 1 underrun, **bit 2 VS_BLANK** |
| `l5_wait` | Last `CTRLDESCL5` of layer 0 read while the call was blocked; `none` if it never blocked long enough for a read |
| `l5_ret` | `CTRLDESCL5` just after the return. **Bit 30 is `SHADOW_LOAD_EN`**, bit 31 the layer enable |
| `l5_frame` | The first `CTRLDESCL5` read one `T` or more after the return |
| `set_last_ns`, `clear_first_ns` | Last read with bit 30 set and first read with it clear after that, from the return. The bit cleared between them. `end`/`none`: still set after two periods. `none`/`none`: never seen set after the return |

`LCDIFV2-POINT` sums up a point: `n` calls, `at` and `off` as in `pos`,
`vs_blank_before` calls with bit 2 in `int_before`, `sle_ret` and `sle_frame`
calls with bit 30 in `l5_ret` and `l5_frame`, `sle_cleared` calls in which it
was seen to clear, and the ranges of `dur_ns`, `phase_ns` and
`clear_first_ns`.

`LCDIFV2-DONE`: `cases` is the number of finished points, 105 with the default
options. `errors` is 1 if the run stopped early; the `LCDIFV2-ERROR` lines
before it say why. `status=ok` means only that every point was run.
`off_returns` counts the `off` calls of both sweeps. If the log stops after
`LCDIFV2-BOOT`, a display driver hung in its init.

## Reading the cases

The app prints no verdict. A return `off` a boundary did not wait for a new
blanking start. A return `at` one is no proof of a correct wait.

**Case B, a flag already pending** (delay sweep, points of one period and
more):

- `vs_blank_before` > 0: the flag sets while its interrupt is disabled.
- `off` returns with `dur_ns` close to the clean time: `display_write` returned
  without waiting. With `sle_ret` = `n` the load was still pending then, and
  `clear_first_ns` says for how long.
- `vs_blank_before=0` and `off=0` at every point: B did not occur in this run.
- `off` returns with `vs_blank_before=0` do not fit B. Look at them singly.

**Case A, blanking between the enable and the trigger** (phase sweep):

- First check that the sweep crosses the blanking start. Across it, `dur_ns`
  grows by about `T`, or, if the flag sets while disabled, `phase_ns` starts to
  follow `at_ns`. If that happens outside the fine part, build again with
  another `CONFIG_LCDIFV2_PROBE_PHASE_CENTER_NS`.
- An A return comes *at* a boundary, so `pos` does not show it. It can show
  only in `clear_first_ns`: near `T` where the neighbouring calls have a much
  smaller value. That needs the load point to be at the blanking start. If the
  load happens later, at VSYNC, the late trigger still makes the same VSYNC, and
  A looks like C (inferred).
- If the flag sets while disabled, every call enabled just after the blanking
  start also returns at once (that is B), and A cannot be told from it there.
- **A run without such a call does not exclude case A.** The window is two
  register updates long, probably shorter than the step (inferred).

**Case C, the return before the load without a race** (`at` returns of the
delay sweep):

- `l5_wait` and `l5_ret` with bit 30 set, then clear: the call returned before
  the bit cleared, by `clear_first_ns` at most and `set_last_ns` at least.
- Bit 30 set in `l5_wait` and clear in `l5_ret`: it cleared before the return.
- Bit 30 set to the `end`: the hardware does not clear it within two periods,
  so it does not show the load.
- Never set, not even in `l5_wait`: it may not read back. No conclusion.

That the bit clears *when the load happens* is an assumption: the sources do
not say so. Case D is excluded by reading the driver (the page).

## Limits

- **The blanking start is not observed**, only the returns that follow it. The
  anchor and all `at` returns contain the interrupt and thread-switch time, and
  `phase_ns` leaves it out. So `at_ns=0` is that much after the real start.
- **A behaviour that repeats every three frames can be missed at some points.**
  From one measured call to the next pass `F` + 1 and `F` frames by turns, with
  `F` the length of a repeat with four lock calls. If `F` leaves the remainder 1
  when divided by 3, the point meets only two of the three frames (derived, not
  tried). `F` is not printed; it follows from `ret_cyc` of two `LCDIFV2-CALL`
  lines and `T`.
- **Buffer or parity:** a repeat makes five or six calls by turns, so the buffer
  changes before every even repeat and stays before every odd one. Where `F` is
  odd, the frame parity does exactly the same, and an effect of the buffer
  cannot be told from one of the parity. Where `F` is even, four repeats in a
  row meet all four combinations, and `buf` tells the two apart (derived).
- **On the blanking start itself** the parity can still lock: if the two kinds
  of frame move the returns by a fraction of a microsecond, the measured calls
  of one point can wait one and two boundaries by turns, which cancels the fifth
  call. `boundary` then alternates with `rep`. The emulator showed it at one
  point of 105 (simulated).
- **Two alternating frame lengths** pass the calibration if they differ by up to
  about 10 us, as each may be `tol_ns` away from their mean; when `T` was the
  median interval the limit was 5 us. Near that end a correct return can lie
  just outside 5 us of its predicted boundary and read `off` (34 of 195 with
  +-5 us, simulated). `t_ns_min` and `t_ns_max` show such a difference.
- **Within 5 us of a boundary** an early return counts as `at`. Read `phase_ns`
  in the fine part of the phase sweep, not `pos`.
- **The enable time is an estimate:** entry plus the median clean time.
- **The system timer interrupts at least every 17 ms** (24-bit SysTick at
  996 MHz, inferred) and can delay a single call or stretch the window of A.
- **Reading `CTRLDESCL5` in a loop** is taken to have no side effect
  (inferred).
- **One idle system:** no blend or other bus load runs beside it.
- **Registers, not glass.** Which buffer the controller fetches after the
  return is not observed.
- **No debugger until `LCDIFV2-DONE`:** disconnecting one can stop `CYCCNT`; the
  app then ends with `status=fail`.

Flash path and console are facts of the board session and are not recorded
here.
