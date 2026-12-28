# precompose-bench on the Raspberry Pi 4 (BCM2711, Cortex-A72): full 1920x1080 frame, observed 2026-12-28

Plan #501, item `bench-rpi4-fullframe`. Question: does the Pi 4's connector offer a real 1920x1080 mode, so that
`drm-harness precompose-bench` with its defaults can time a full frame? Answer: **no**. No bench was run, and the full
1920x1080 frame stays **not measured**. Earlier page with the 1080x1080 runs (not modified):
[`precompose-bench-rpi4-2026-12-27.md`](precompose-bench-rpi4-2026-12-27.md).

Tags: **observed 2026-12-28** (seen in this session; board `date -u`), **read from source**, **inferred**,
**not measured**. Board identifiers (host name, addresses, serial numbers, EDID serial and product id, UART path, machine
and boot ids) are not written here; the EDID bytes are not written either, only decoded modes.

A CPU blend is not hardware composition. A CPU blend is not hardware composition and never counts toward M1, M2 or M3.
Nothing was blended, committed or shown in this session.

## Connector modes as the running kernel reports them

Board: Raspberry Pi 4 Model B, `Linux 6.12.62+rpt-rpi-v8`, driver `vc4` (`/dev/dri/card1`), not rebooted. Read-only
(`/sys/class/drm`, `modetest -c`, the EDID file in sysfs decoded by a small script on the board).

| Connector | status | modes (observed 2026-12-28) |
| --- | --- | --- |
| HDMI-A-1 | connected | 3 modes: `1080x1080` 60.07 Hz (preferred, pixel clock 85.5 MHz, htotal 1280, vtotal 1112), `1600x900` 60.00 Hz (108 MHz), `1280x1024` 60.02 Hz (108 MHz) |
| HDMI-A-2 | disconnected | none |
| Writeback-1 | unknown | none (writeback, not a display output) |

No connector lists 1920x1080 (or any width above 1600).

## Panel and EDID, decoded

`edid-decode` is not on the board; the 256-byte EDID (base block plus one CTA-861 extension) was decoded by hand-written
parsing of the sysfs file, and only the meaning is recorded (observed 2026-12-28):

- Both detailed timings (base block, and the one in the extension) are the same: 1080x1080 active, 200 horizontal and 32
  vertical blanking pixels, 85.5 MHz, which is the 60.07 Hz mode above. The panel's native size is therefore
  **1080x1080**; it is a square panel.
- No established timing bits are set. The standard timings are 1280 wide (5:4, giving 1280x1024) and 1600 wide (16:9,
  giving 1600x900). The two non-native modes come from these entries and are fallback modes of the same sink, not a 1920
  mode.
- The display descriptors are a name, a range limit (up to 108 MHz maximum pixel clock, which is also the clock of the
  two extra modes) and nothing else. A 1920x1080 mode at 60 Hz needs 148.5 MHz (inferred), over that limit, so the
  kernel would not offer it even if asked (inferred).
- The CTA extension's video data block holds seven entries, all zero (no valid video identification code), so it lists
  no 1080p code either (observed in the decode).

## Boot settings found

- Kernel command line (`/proc/cmdline`) and `cmdline.txt`: no `video=` and no `hdmi` parameter (observed 2026-12-28).
  Only `snd_bcm2835.enable_hdmi` (audio) names HDMI.
- `config.txt`: `display_auto_detect=1`, `dtoverlay=vc4-kms-v3d`, `max_framebuffers=2`, `disable_overscan=1`. No
  `hdmi_group`, `hdmi_mode`, `hdmi_cvt`, `hdmi_timings`, `hdmi_force_hotplug` or `hdmi_edid_file` line (observed
  2026-12-28). Under KMS the legacy `hdmi_*` lines would in any case not set the mode.

## Decision

The output is limited to 1080x1080 because the attached sink is a 1080x1080 panel whose EDID offers only that native
timing plus two lower-clock fallback modes, and the boot settings add no forced mode (observed). Getting a 1920x1080
frame would need a persistent boot change (an EDID override, a `video=` mode or `hdmi_*` setting and a reboot) or
`--output` larger than the connector. Both are outside this item, so **no bench was run**. The full 1920x1080 frame is
**not measured** on this board; the 2026-12-27 clipped 1080x1080 numbers (ns per covered pixel) remain the only Pi 4
figures. Mapping attribute: **not measured**.

## Conditions before and after

Two `precompose-board-conditions.sh snapshot` calls, one at the start and one at the end of the session (about 2 s
apart, no run between them; raw: [`raw/snap-before.txt`](precompose-bench-rpi4-2026-12-28/raw/snap-before.txt),
[`raw/snap-after.txt`](precompose-bench-rpi4-2026-12-28/raw/snap-after.txt)). No `pin` was done, so the governor was
never changed.

| Item | Value | Tag |
| --- | --- | --- |
| cpufreq governor | before `ondemand` (one policy, policy0 = cpu0-3); after `ondemand`: unchanged | observed 2026-12-28 |
| Clock | before 1800000 kHz; after 1800000 kHz (policy0 range 600000-1800000) | observed 2026-12-28 |
| Temperature (`cpu-thermal`) | before 66.2 °C; after 67.2 °C (idle board, no load from this item) | observed 2026-12-28 |
| Cleanup | the script copied to the board's `/tmp` was removed; nothing else was written; no package, module, `config.txt`, display or reboot change | observed 2026-12-28 |

## Results

Table 1: blend times on this board for a full 1920x1080 frame, **not measured** (no 1920x1080 mode; no run, so no
`precompose-bench-runs.py` or `precompose-bench-summary.py` output exists for this page). The only blend times are the
clipped 1080x1080 ones on the 2026-12-27 page.

| case | blend+sync ms | heap ms | shadow ms |
|---|---|---|---|
| 1920x1080 (full, opaque / premul100 / premul25) | not measured | not measured | not measured |

The `shadow` path is likewise not measured at a full frame.

- **Not measured:** the full 1920x1080 frame; the mapping attribute; hardware performance counters; any other core or
  governor.
- **Open if wanted:** a 1920x1080-capable sink or an EDID override with a reboot, each a boot-config change that needs
  its own task.

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.
