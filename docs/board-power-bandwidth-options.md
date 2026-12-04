# Board power and bandwidth: what a future figure would need

Status: options only, written 2026-11-29. No bandwidth figure and no power
figure exists. Nothing on this page is measured on a board; every row is tagged
**read from source** (a committed doc or a public vendor page) or **inferred**.
This page says nothing about M1, M2 or M3: the board figures of plan #475 sit
outside the milestones.

`docs/board-metrics.md` (h) reports bandwidth and power as "not available" on
every board because the farm has no power meter and no bus monitor
(**read from source**: `docs/board-metrics.md`, `docs/open-issues.md` X-04).
This page only lists what would have to change for that to stop being true.

## Options per board

| Board | Power option | Bandwidth option | Missing on the farm |
|---|---|---|---|
| Raspberry Pi 5 (BCM2712) | External USB-C meter or inline meter in the supply path (**inferred**). On-board PMIC telemetry: `vcgencmd pmic_read_adc` (**read from source**: [Raspberry Pi OS documentation](https://www.raspberrypi.com/documentation/computers/os.html), fetched 2026-11-29: it resolves and its vcgencmd section lists `pmic_read_adc` for the Pi 5; the `#vcgencmd` anchor was not confirmed, so none is given); not verified on this board. | DDR perf PMU: not verified on this board (**inferred**). Scanout estimate, formula below, **inferred**, from the 1920x1080 @ 60 Hz mode (**read from source**: `docs/platform-capabilities.md` (BCM2712 section)). | A USB-C meter, or a check that the PMIC read works on the farm's firmware; a check of `perf list` for a memory PMU. |
| reTerminal (CM4, BCM2711) | External meter on the supply of the carrier board (**inferred**). The CM4 has no PMIC ADC read that this repository cites; not verified on this board. | DDR perf PMU: not verified on this board (**inferred**). Scanout estimate from the 720x1280 @ 60 Hz portrait panel (**read from source**: `docs/platform-capabilities.md` (BCM2711 section)), **inferred**. | A meter in the carrier's supply; the carrier also powers the panel and backlight, so a meter reads the whole unit, not the SoC (**inferred**). |
| Raspberry Pi 4 (BCM2711) | External USB-C meter (**inferred**). No on-board power telemetry is cited; not verified on this board. | Same BCM2711 as the CM4: DDR perf PMU not verified (**inferred**). Mode of this board: not read yet; no committed page names it. | A USB-C meter; the mode and refresh from a board session. |
| STM32MP257F-DK | Inline meter on the DK supply (**inferred**). Telemetry of the on-board STPMIC25 ([ST STPMIC25 page](https://www.st.com/en/power-management/stpmic25.html), fetched 2026-11-29: it resolves and is the product page of a PMIC for the STM32MP2x family; it does not say whether Linux exposes telemetry) is not verified on this board, nor whether Linux exposes it. | DDR performance counters of the STM32MP25 DDR controller: not verified on this board (**inferred**). Scanout estimate from the 1920x1080 @ 60 Hz mode (**read from source**: `docs/stm32mp257-ltdc-board.md`), **inferred**. | A meter on the DK supply; a check of what the kernel exposes for the PMIC and the DDR controller. |

## Scanout bandwidth: formula (inferred)

Scanout read traffic of the display engine, per second, for one output:

    bytes/s = sum over planes (width x height x bytes per pixel) x refresh

- width, height and bytes per pixel come from each plane's source
  rectangle and format. m2scene's scene uses XR24 for the background and AR24
  for the overlay, 4 bytes per pixel each
  (**read from source**: `docs/platform-capabilities.md` (BCM2711 section), `docs/platform-capabilities.md` (BCM2712 section)).
- refresh is the mode's refresh in Hz (the `MODE` line of the log).
- The scene has two planes, so the sum has two terms.
- This is the data the display engine must read, **inferred** from the
  geometry. It is not a measurement: it ignores compression, FIFO behaviour,
  cache, scaling and any traffic from the CPU, the GPU or the writeback of the
  scene. It is also not the "estimate" that `docs/board-metrics.md` (h) rules
  out for reports: it would be a labelled method note, never a METRIC line.
- No number is computed here on purpose, so that none is mistaken for a figure.

## What a measured figure would also need

- **Power:** a meter with a log or readable output on the host, a known idle
  baseline of the same board, and the same scene run three times, as the CPU
  and memory figures use (`docs/board-metrics.md`). A USB-C meter reads the
  whole board including the HDMI sink or panel, which must be stated
  (**inferred**).
- **Bandwidth:** either a kernel perf PMU for the memory controller or a bus
  monitor. Without one, only the inferred estimate is possible (**inferred**).
  Perf background: [perf wiki](https://perfwiki.github.io/) (the old perf.wiki.kernel.org address redirects there; checked 2026-11-29 for the redirect and an HTTP 200 only, the content was not read).
- A future figure would be recorded after a dated board session,
  with the instrument, its resolution and sample rate on the page.

## Open points

- Whether `vcgencmd pmic_read_adc` works on the farm's Pi 5 firmware: not read
  from a board, not read yet from the vendor doc beyond the command's name.
- Whether the STPMIC25 is reachable from the DK's Linux: not read yet.
- Whether any of the four kernels exposes a DDR perf PMU: not read yet.
