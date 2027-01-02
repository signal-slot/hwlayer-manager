# The RT1170 blend with the panel's scanout off and on (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170. It times the
same `ce_blend` call (`crates/composition-ffi`, the C entry point to
`composition-blend`) with the DWT cycle counter while the eLCDIF is stopped and
while it reads its frame buffer from the same SDRAM. The difference is what
scanout costs the blend. The budget needs it, because a blend has to fit while
the panel is being refreshed
([`docs/precomposition-latch-budget.md`](../../../docs/precomposition-latch-budget.md)).
One more case only reads SDRAM, for comparison.

**Status: host build only, not run on a board** (2027-01-02). **Nothing is
measured yet**; no number in this file is a board figure.

**Portability and timing evidence only.** It never counts toward M1 to M3 and
does not choose the M3-06 third target; that stays the owner's decision. It is
not a display backend: the buffer on screen is never blended into.

## Build

Needs a Zephyr v4.5.0 workspace with `hal_nxp` and `cmsis_6`
(`scripts/prepare-zephyr.sh`), the Zephyr SDK with `arm-zephyr-eabi`, and cargo
with the `thumbv7em-none-eabihf` target. From the workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 --shield rk055hdmipi4ma0 -d <build>/scanout_A <repo>/tests/board/rt1170_scanout_bench
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 --shield rk055hdmipi4ma0 -d <build>/scanout_B <repo>/tests/board/rt1170_scanout_bench
```

Without `--shield`, `CMakeLists.txt` selects `rk055hdmipi4ma0`.

| Option (`-- -DCONFIG_...=...`) | Default | Meaning |
|---|---|---|
| `CONFIG_SCANOUT_BENCH_SAMPLES` | 16 | Timed calls per block |
| `CONFIG_SCANOUT_BENCH_ROUNDS` | 2 | Rounds of four blocks (off, on, on, off) per case |
| `CONFIG_SCANOUT_BENCH_SCAN_XRGB8888` | y | The screen buffer has 4 bytes per pixel, as a blended destination would |
| `CONFIG_SCANOUT_BENCH_SCAN_RGB565` | n | 2 bytes per pixel instead, the shield's default and that of the other eLCDIF probes: half the bytes per frame |
| `CONFIG_BOOT_DELAY` | 45000 | ms of uptime before the header, to attach the console again after a power cycle. `main` waits for it itself, as in [`../rt1170_blend_bench`](../rt1170_blend_bench/README.md) ("Boot delay"). `SCANOUT-BOOT` and driver messages come before it |

After the boot delay expect about half a minute to two and a half minutes
(inferred). The app makes 1152 timed calls. Waiting for their start points and
for starts and stops takes about 20 s. The calls themselves take about 12 s at the
floors of [`docs/rt1170-blend-expectation.md`](../../../docs/rt1170-blend-expectation.md),
and about 100 s at its "question above" times if scanout also makes the `on`
calls 1.96 times as long (the 128-byte row of section 6.3 of
[`docs/rt1170-scanout-contention-source.md`](../../../docs/rt1170-scanout-contention-source.md)).
The pixel checks add a few seconds. Nothing in the app limits the total.

### Host build 2027-01-02 (task image)

Zephyr v4.5.0, Zephyr SDK 1.0.1, shield `rk055hdmipi4ma0`. All builds exited 0
with no compiler warning. Kconfig prints the upstream warning about
`LV_Z_VDB_SIZE` that [`../rt1170_vsync_probe`](../rt1170_vsync_probe/README.md)
describes.

| Revision | Scan format | FLASH | RAM (SDRAM) | DTCM |
|---|---|---|---|---|
| A | XRGB8888 | 71388 B of 16 MB | 11082752 B of 64 MB | 33024 B of 256 KB |
| B | XRGB8888 | 71588 B of 64 MB | 11082752 B of 64 MB | 33024 B of 256 KB |
| B | RGB565 | 71572 B of 64 MB | 9239552 B of 64 MB | 33024 B of 256 KB |

The app's source also ran on the host against a small model of the controller,
outside this repository, linked with the blend library built for the host: a
normal run with each scan format, underflows, a controller that does not stop,
frames that go on after the stop, no frames, and a cycle counter that stops. The
last four ended in `status=fail`. So did two copies of the source with a planted
error, in the sum of the read loop and in the pixels expected under the
transparent rows. That checks the app's logic and says nothing about the RT1170.

The unchanged source also runs under QEMU, with a simulated controller that is
in this repository:
[`../mps2_an500_scanout_bench`](../mps2_an500_scanout_bench/README.md).

## Cases

| Case | Source, blend | Buffers |
|---|---|---|
| `720x1280-opaque` | full frame, opaque XRGB8888 | SDRAM |
| `720x1280-premul` | full frame, premultiplied, alpha 0x80 | SDRAM |
| `360x640-opaque` | the A1-A6 overlay, `0xFFFF0000` everywhere, at (180, 320) on a 720 x 1280 destination | SDRAM |
| `360x640-premul100` | the same place, premultiplied `0x80804020` everywhere | SDRAM |
| `360x640-premul25` | the same place, `0x80804020` in the top quarter (160 rows), the rest fully transparent (0). 57600 pixels are covered | SDRAM |
| `64x64-premul` | 64 x 64, centred on a 720 x 1280 destination | SDRAM |
| `64x64-premul.dtcm` | the same source, 64 x 64 destination | DTCM: the control, which scanout should hardly affect |
| `720x1280-read` | no blend: loads one word of every 32-byte line of a 720 x 1280 source | SDRAM |

The screen buffer, `scan_buf`, is a fourth SDRAM buffer that only the eLCDIF
reads. Each case's name carries the size of its source. The `360x640` cases have
the size (half the width by half the height), place and pixels of the cases of the
same names in [`../rt1170_blend_bench`](../rt1170_blend_bench/README.md), over its
destination `0xFF002080`. The pixels of the other cases depend on their position.
`720x1280-read` writes no pixel, so the core does little but wait for SDRAM.
Premultiplied cases build the coverage map inside the timed call, as the
blend bench does.

## How scanout is stopped and started

Read from source: **D** = Zephyr `drivers/display/display_mcux_elcdif.c`, **H** =
hal_nxp `mcux/mcux-sdk-ng/drivers/elcdif/fsl_elcdif.c` and `.h`.

- **The driver has no stop.** It only calls `ELCDIF_RgbModeStart` (D:236, D:502).
  `display_blanking_on` switches the backlight and leaves the controller running.
- **Start** (`fsl_elcdif.h:386`) sets `RUN` and `DOTCLK_MODE` in `CTRL`.
- **Stop** (`ELCDIF_RgbModeStop`, `fsl_elcdif.c:257`) clears `DOTCLK_MODE` and
  waits until `RUN` reads 0 too: "Wait for data transfer finished". The hardware
  clears `RUN`, so the frame in progress should end first (inferred). That loop
  has no time limit, so the app does the same steps with one of 200 ms.
- **Before the first start:** `CONFIG_MCUX_ELCDIF_FB_NUM=0` makes the driver leave
  the controller stopped at init. The app sets the format and both buffer
  registers, then starts it. It never calls `display_write`, which would wait for
  ever while scanout is stopped.

The HAL offers the stop for this mode, so the blocks alternate after the start.
**That the restart works on this board is not measured.** Therefore one block per
case (`scan=pre`) runs before the first start, as a reference that depends on no
stop.

Interrupts: the eLCDIF interrupt is off in the NVIC for the whole run and the app
polls the flags in `CTRL1`, so no handler runs inside a timed call. The flags'
enable bits are set, because the source does not say whether a flag sets without.

After a stop the app waits three frame periods and fails if a frame-done flag
sets in the last two.

## Method

1. Each case fills its buffers, makes its call once and compares every pixel of
   the destination with values worked out without the crate. In `720x1280-read` the
   destination must be unchanged, and in every call the words read must add up to
   the sum worked out while filling.
2. `pre` block of every case; then start, frame period, stop.
3. Per case the blocks run off, on, on, off, and again. A steady drift adds the
   same to both sides.
4. Every timed call starts with an **empty D-cache** (clean and invalidate,
   untimed), so that the small case reads SDRAM too.
5. The calls of a block start at evenly spread points of a frame: (i + 1/2) / 16
   of a period after a frame-done flag, or after any moment when nothing runs.
   Otherwise every short blend would fall into the blanking, where nothing is read.

## Console output

Angle brackets are placeholders; `<case>` is a name from "Cases".

```
SCANOUT-BOOT app=rt1170_scanout_bench starting display drivers
SCANOUT-BENCH v1 app=rt1170_scanout_bench board=<target> soc=<name> panel=<compatible> output=<WxH> scan_format=<XRGB8888|RGB565> samples=<n> blocks=<n>
SCANOUT-INFO display=<name> ready=<0|1> panel=<name> ready=<0|1>
SCANOUT-CLOCK core_hz=<n> sys_clock_hw_cycles_per_sec=<n> lcdif_root_hz=<n> semc_root_hz=<n>
SCANOUT-CACHE dcache=<on|off> icache=<on|off> ccr=<hex>
SCANOUT-DWT lsr=<hex> unlocked=<0|1> ctrl=<hex> count_check_cycles=<n>
SCANOUT-INFO scan_buf=<hex> ce_blend=<hex> main_stack=<hex>
SCANOUT-INFO at=<start|end> uptime_ms=<n>
SCANOUT-INFO display_blanking_off returned <n>
SCANOUT-STATE when=<never_started|started|stopped> ctrl=<hex> run=<0|1> dotclk=<0|1> ctrl1=<hex> cur_buf=<hex> next_buf=<hex> vdctrl4=<hex> stat=<hex>
SCANOUT-BUS semc_bmcr0=<hex> semc_bmcr1=<hex> semc_sdramcr0=<hex> semc_sdramcr1=<hex> semc_sdramcr2=<hex> semc_sdramcr3=<hex> lcdif_ctrl2=<hex>
SCANOUT-MEM case=<case> mem=<SDRAM|DTCM> dst=<hex> dst_surface=<WxH> at=<x>,<y> src=<hex> map=<hex> map_words=<n>
SCANOUT-CHECK case=<case> phase=<1|2> <ok|fail> covered=<n> pixels=<n> bad=<n>
SCANOUT-FRAME frames=<n> period_ns=<n> nominal_ns=<n> scan_bytes=<n>
SCANOUT-BLOCK case=<case> block=<n> scan=<pre|off|on> state_ok=<0|1> ctrl_before=<hex> ctrl_after=<hex> frame_done=<0|1> vsync=<0|1> bus_error=<0|1> crc=<hex> n=<n> mean_cycles=<n> underflow_calls=<n> underflow_gaps=<n>
SCANOUT-CASE case=<case> covered=<n> scan=<pre|off|on> n=<n> min=<n> median=<n> max=<n> ns_min=<n> ns_median=<n> ns_max=<n>
SCANOUT-DIFF case=<case> of=<on_minus_off|off_minus_pre> median_cycles=<n> median_ns=<n> permille=<n>
SCANOUT-ERROR <text>
SCANOUT-DONE status=<ok|fail> errors=<n>
```

| Line | Meaning |
|---|---|
| `SCANOUT-BOOT` | Printed before the display drivers start, before the boot delay. If the log stops here, a driver hung in its init |
| `SCANOUT-BENCH` | The header: build target, SoC, panel controller, panel size, format on screen, calls per block, blocks per case without the `pre` one |
| `SCANOUT-INFO display=` | Whether the two display devices are ready |
| `SCANOUT-CLOCK` | Clock roots read at run time. ns figures use `core_hz`. `semc_root_hz` is the clock root of the SDRAM controller (SEMC) |
| `SCANOUT-CACHE`, `SCANOUT-DWT` | The cache bits of `SCB->CCR`; cycle counter set-up and the check that it counts |
| `SCANOUT-INFO scan_buf=` | Addresses of the screen buffer, the blend's code and main's stack |
| `SCANOUT-INFO at=` | Uptime at both ends; a host that timestamps the lines can check the clock with them |
| `SCANOUT-INFO display_blanking_off` | Only if that call did not return 0 |
| `SCANOUT-STATE` | Controller registers before the first start, after it, and after the first stop. `run` and `dotclk` are the two bits of `ctrl` |
| `SCANOUT-BUS` | Registers as read once before the first start, after the driver has set its format; the app never writes them. SEMC `BMCR0` and `BMCR1` are the weights by which the SDRAM controller orders requests, `SDRAMCR0` to `SDRAMCR3` its SDRAM set-up and timing. LCDIF `CTRL2` has the burst length (`BURST_LEN_8`, bit 20) and the number of outstanding requests (bits 21 to 23) |
| `SCANOUT-MEM` | Where a case's buffers are; `map=0x00000000` is no map. `720x1280-read` uses only `src` in its timed calls |
| `SCANOUT-CHECK` | The pixel check, before the `pre` block (1) and before the others (2). `bad` counts wrong pixels. `covered` is what the call returned: the pixels blended, for `premul25` those of the top quarter, for `720x1280-read` the pixels of the lines read, or -1 if their sum was wrong |
| `SCANOUT-FRAME` | Mean frame period, the one computed from the timings and the LCDIF root, and the bytes scanned per frame |
| `SCANOUT-BLOCK` | One block. `block=0` is `pre`. `ctrl_before` and `ctrl_after` are `CTRL` around its calls. `frame_done`, `vsync` and `bus_error` say whether that flag was seen. `state_ok=1`: `RUN` and `DOTCLK_MODE` are both set (on) or both clear (pre, off) at both ends, frames ended only when on, and the controller is on `scan_buf`. `crc` is the register's CRC of the last frame sent |
| `underflow_calls`, `underflow_gaps` | Timed calls, and waits before them, in which the TX FIFO underflow flag was set |
| `SCANOUT-CASE` | Min, median and max in cycles, then in ns, over all calls of that kind. `covered` as in `SCANOUT-CHECK` |
| `SCANOUT-DIFF` | Difference of the medians, and in thousandths of the second one |
| `SCANOUT-ERROR` | Why a run failed: a device, clock, counter, cache or pixel check, a wait that timed out, or a controller that was not in the state asked for |
| `SCANOUT-DONE` | Always the last line. `ok`: every block ran in its state, every check passed. **Underflows do not make it `fail`** |

### Example

**Made up, to show the format. Not a measurement, and not an expectation.** One
case, shortened:

```
SCANOUT-FRAME frames=120 period_ns=17000000 nominal_ns=17000000 scan_bytes=3686400
SCANOUT-BLOCK case=720x1280-opaque block=1 scan=off state_ok=1 ctrl_before=0x00080320 ctrl_after=0x00080320 frame_done=0 vsync=0 bus_error=0 crc=0x11111111 n=16 mean_cycles=100000000 underflow_calls=0 underflow_gaps=0
SCANOUT-BLOCK case=720x1280-opaque block=2 scan=on state_ok=1 ctrl_before=0x000a0321 ctrl_after=0x000a0321 frame_done=1 vsync=1 bus_error=0 crc=0x11111111 n=16 mean_cycles=110000000 underflow_calls=0 underflow_gaps=0
SCANOUT-CASE case=720x1280-opaque covered=921600 scan=pre n=16 min=99000000 median=100000000 max=101000000 ns_min=99397590 ns_median=100401606 ns_max=101405622
SCANOUT-CASE case=720x1280-opaque covered=921600 scan=off n=64 min=99000000 median=100000000 max=101000000 ns_min=99397590 ns_median=100401606 ns_max=101405622
SCANOUT-CASE case=720x1280-opaque covered=921600 scan=on n=64 min=109000000 median=110000000 max=111000000 ns_min=109437751 ns_median=110441767 ns_max=111445783
SCANOUT-DIFF case=720x1280-opaque of=on_minus_off median_cycles=10000000 median_ns=10040161 permille=100
SCANOUT-DIFF case=720x1280-opaque of=off_minus_pre median_cycles=0 median_ns=0 permille=0
SCANOUT-DONE status=ok errors=0
```

## How to read a result

[`scripts/rt1170-scanout-report.py`](../../../scripts/rt1170-scanout-report-README.md)
checks a log, prints the tables and applies points 1 to 7.

1. `status=ok`, and the `period_ns` close to `nominal_ns`. Otherwise stop.
2. **`off_minus_pre` near 0** in every case: a stopped controller costs the same
   as one never started. If not, the stop does not end all bus traffic, or
   something drifted; then compare `on` with `pre`.
3. **The control near 0** in `on_minus_off`. If `64x64-premul.dtcm` moves too, the
   effect is not only the shared SDRAM.
4. **Then `on_minus_off` of the SDRAM cases** is the cost of scanout. Compare it
   with the spread from min to max, and the `mean_cycles` of the off blocks with
   each other: a difference no larger than those is not an effect.
5. **`720x1280-read`** shows the effect on code that only waits for SDRAM. From it,
   1 - off / on is a lower limit for the share of time that scanout occupies the
   bus, with the assumptions of section 6.3 of
   [`docs/rt1170-scanout-contention-source.md`](../../../docs/rt1170-scanout-contention-source.md).
   It is not a blend time.
6. **Underflows** in the on blocks mean that the panel lost data while the blend
   ran. The time is then that of a blend that starved the display, not one that
   fits. The flag is sticky: a count is the number of calls with at least one
   underflow, not of underflows.
7. `crc` should be the same in all on blocks without underflows, because the
   picture never changes. The app does not check it.

If the controller never stops, the run fails before any `on` block. The `pre`
blocks, in the log by then, are the off figures; on figures need another build.

## Limits

- **Not the blend bench's figures.** The empty D-cache makes the off times differ
  from `../rt1170_blend_bench`, most of all in the small case. Compare off with on
  here, not across apps.
- **No cache clean is timed.** Lines still dirty when the call returns are written
  back after it, untimed.
- **The control is not fully on the chip.** Main's stack is in SDRAM and the code
  in flash; with an empty D-cache it loads a few lines of stack from SDRAM.
- **One place in SDRAM.** The addresses are fixed at link time; other banks or rows
  could give another cost.
- **One reader.** Nothing else uses the bus, and the eLCDIF keeps the driver's
  default bus settings.
- **The bus priorities are not printed.** The read-QoS registers of the bus switch
  (NIC-301) are left alone, because it is not known whether reading them is safe.
- **`720x1280-read` is one access pattern:** ascending, one line at a time, no
  writes. It is not the SDRAM's best rate; `../rt1170_mem_bench` times other reads,
  without scanout.
- **The panel is not observed.** While scanout is stopped it gets no video, so
  expect it to go blank, flicker or keep a wrong picture, also after a restart.
  The app needs no panel as far as the source shows (inferred).
- **`CONFIG_MCUX_ELCDIF_FB_NUM=0`** has no upstream configuration that uses it
  ([`../rt1170_elcdif_underflow_probe`](../rt1170_elcdif_underflow_probe/README.md)).
  This app does not build with another value.
- **SysTick** runs inside the timed calls, in all blocks alike.

Flash path and console are facts of the board session and are not recorded here.
