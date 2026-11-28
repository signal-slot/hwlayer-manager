# stm32mp257-state-snapshot

Read-only display-state snapshot of the STM32MP257F-DK, run on the host over
ssh. Modelled on `am62p-state-snapshot.sh`, but it writes one file per section
into a local directory. POSIX sh.

    STM32MP257_SSH_TARGET=<ssh target> sh scripts/stm32mp257-state-snapshot.sh OUTDIR

`STM32MP257_SSH_TARGET` is required and is never written to a file (ssh stderr
is discarded). `STM32MP257_SSH` replaces the ssh command (default
`ssh -o BatchMode=yes -o ConnectTimeout=10`; the tests use a stub).

Files in OUTDIR:

| File | Source |
|---|---|
| `host-utc.txt` | host `date -u` (the board clock is not NTP-synchronised) |
| `uname.txt` | `uname -r` |
| `drm-debugfs.txt` | `/sys/kernel/debug/dri/*/state`, if readable |
| `modetest-connectors.txt` | `modetest -c`, if installed |
| `modetest-planes.txt` | `modetest -p`, if installed |
| `connectors.txt` | `/sys/class/drm/card*-*/status` |
| `services.txt` | `systemctl is-active weston-graphical-session seatd-weston` |
| `dmesg.txt` | `dmesg` lines matching `ltdc`, `dsi`, `adv75` or `lvds` |

A section whose command fails ends with `# unavailable (rc=N)`; the other
sections are still collected and the script exits 1. `systemctl is-active`
exits 3 when a unit is not active, so `services.txt` carries the marker then;
read the lines above it. Usage errors exit 2.

The script only reads. It does not stop services, write on the board, load
modules or open debugfs `crc/data`. `modetest -c` and `-p` only query
resources, but they open the DRM device; if the board rules forbid that while
Weston runs, remove those two sections before use.

Self-test (offline, ssh stub): `bash scripts/stm32mp257-state-snapshot.test.sh`.
