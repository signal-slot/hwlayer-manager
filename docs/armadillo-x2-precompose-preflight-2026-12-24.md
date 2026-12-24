# Armadillo-X2: read-only preflight for the pre-composition run, observed 2026-12-24

A read-only check, made before rows A1-A6 of
[`board-regression-armadillo-x2-2026-12-20.md`](board-regression-armadillo-x2-2026-12-20.md)
run with CPU pre-composition ([`precomposition-design.md`](precomposition-design.md))
and before the first §9 blend timing. It records what that timing needs to know.
Portability evidence only (SoW §5.3): no M1, M2 or M3 claim. No address, host
name or credential is written here.

Tags: **observed 2026-12-24** = printed in this session (board `date -u`
07:53 UTC on 2026-12-24); **inferred** = reasoned from observed values;
**not measured** = not read in this session.

## Cross build (task machine image)

| Item | Value | Tag |
| --- | --- | --- |
| `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` | exit 0 in 13 s (warm cache), output `target/aarch64-unknown-linux-musl/release/drm-harness`: `ELF 64-bit LSB executable, ARM aarch64, statically linked` | observed 2026-12-24 |
| Meaning | the image has the musl target and linker; the cross build works, no lack of the image | inferred |

## Board, read-only

| Item | Value | Tag |
| --- | --- | --- |
| Model, kernel | `Atmark-Techno Armadillo-X2 Board`, `6.12.105-0-at` | observed 2026-12-24 |
| Boot id, uptime | `3be1b9c2-77ad-4ca9-8589-a6244c435a6a`, 1301 s (boot about 07:31 UTC); load average 0.21 0.09 0.02 | observed 2026-12-24 |
| CPU | 4 cores, online `0-3`, all ARM implementer 0x41 part 0xd03 (Cortex-A53), BogoMIPS 16.00, features `fp asimd evtstrm aes pmull sha1 sha2 crc32 cpuid` | observed 2026-12-24 |
| cpufreq | one policy (`policy0`, cpus 0-3), driver `cpufreq-dt`, governor **`ondemand`** (available: ondemand powersave performance schedutil), available frequencies 1200000 and 1600000 kHz, current 1600000 (scaling and cpuinfo), min 1200000, max 1600000 | observed 2026-12-24 |
| Thermal | `soc-thermal` 51 C, `cpu-thermal` 53 C | observed 2026-12-24 |
| Memory | MemTotal 1473992 kB, MemFree 1248936 kB, MemAvailable 1278316 kB | observed 2026-12-24 |
| `/tmp` | tmpfs, 736996 kB, 72 kB used (a RAM file system); `/var/tmp` on eMMC, 7893192 kB free | observed 2026-12-24 |
| `card1-HDMI-A-1` | `connected`, `enabled`, dpms `On`; modes list starts 1920x1080 (4 entries), 1280x1024, 1280x720; EDID 256 bytes | observed 2026-12-24 |
| `card1-LVDS-1` | `disconnected`, `disabled`, dpms `On` | observed 2026-12-24 |
| DRM nodes | `card0`, `card1`, `renderD128`, `by-path/` | observed 2026-12-24 |
| Planes of `card1` | not re-read: sysfs does not list planes, there is no `modetest`/`drm_info` and no debugfs here, and reading them would need a DRM client (forbidden). Earlier record: two planes, one primary per CRTC, no overlay, no cursor, seven formats ([`imx8mp-x2-board.md`](imx8mp-x2-board.md)) | not measured; earlier record observed 2026-11-28 |
| `/dev/dri` holders | none: the `/proc/*/fd` scan found no process holding a `/dev/dri` node, and `x2-display-state.sh` recorded no `dri` line | observed 2026-12-24 |
| Other users | `x2-display-state.sh` records no display unit (`systemctl` unavailable) and no container line (no `podman` line printed); `/tmp/yakogl-kexec` existed before this session and was left alone | observed 2026-12-24 |
| `x2-display-state.sh compare` | `SAME` (snapshot taken at the start against one at the end; boot id, kernel and holders unchanged) | observed 2026-12-24 |
| Board left as found | only reads; one `mktemp -d` under `/tmp`, removed | observed 2026-12-24 |

## What it means for the §9 timing

- The governor is `ondemand` with two steps, 1.2 and 1.6 GHz. The CPU was at
  1.6 GHz when read, idle. A blend benchmark short enough to start at 1.2 GHz,
  or to be sampled while the clock ramps, could vary by up to 1.33x (the
  frequency ratio). The timing run should log the frequency before and after
  each measurement, or warm up first; pinning the governor is a board
  configuration change and is not made here (inferred).
- Only one clock policy covers all four cores, so a core moved by the scheduler
  does not change the frequency (inferred).
- Temperatures of 51-53 C on an idle board leave room below the throttling trip
  points, but those trip points were not read: thermal throttling during a long
  run is not excluded (inferred; trip points not measured).
- `/tmp` is RAM (about 0.7 GB free), 1.2 GB of memory is free: 1920x1080
  ARGB buffers (8.3 MB each) fit many times over. Frame logs should go to
  `/var/tmp` (inferred).
- The sink is now connected at 1920x1080 (the 2026-12-14 preflight saw none),
  so the A1-A6 rows can commit. The board devicetree expectation of 1920x1200
  noted for crash-route jumps does not apply to ssh runs (inferred; not tested).
- With one primary plane per CRTC the rows stop at NoPlane today; pre-composition
  must produce a single plane buffer. Plane state was not re-read (not measured).
- Cache-maintenance cost, DMA-BUF caching attributes and the blend time itself
  are not measured here.
