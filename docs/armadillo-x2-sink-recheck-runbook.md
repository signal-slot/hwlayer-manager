# Armadillo-X2 HDMI sink recheck: runbook and decision rule

This is a **step list and decision rule for a later board session** that rechecks whether
`HDMI-A-1` of the Armadillo-X2 (i.MX8M Plus, LCDIFv3, `imx-drm` on `card1`) has a sink:
read-only over ssh and the serial console, with the leased NanoKVM as an optional picture
check. Written 2026-12-20 on the host, for the Armadillo-X2 sink-recheck item of plan 473.
**Nothing in it was run for this page**: no board was accessed, and every step below is
**not observed** until a dated record says otherwise.

**State at writing.** The recheck has already run once. On 2026-12-20 `card1-HDMI-A-1`
read `connected` (15 modes, EDID 256 bytes, the HDMI TX interrupt counted 772 at 280 s of
uptime), the NanoKVM showed a 1920x1080 frame of the board's console, and the board
regression rows A1-A6 were run: every row FAILed because the LCDIFv3 CRTC has one primary
plane (observed 2026-12-20,
[`board-regression-armadillo-x2-2026-12-20.md`](board-regression-armadillo-x2-2026-12-20.md)).
The "sink present" branch of section 6 has therefore been consumed once. This page is the
standing procedure for the **next** recheck: when HDMI-A-1 drops again, or when a
regression rerun needs a fresh sink check first.

## Portability evidence only

This page is portability evidence only (SoW §5.3). It makes no M1, M2 or M3 claim,
satisfies no acceptance condition of those milestones, and its findings are
non-milestone: they say nothing about M1, M2 or M3.

Tags: **observed YYYY-MM-DD** (quoted from a dated page or raw record, the record named),
**read from source** (a file named), **inferred** (reasoned, not seen), **not observed**
(not run yet), **proposal**. Statements about board state are copies of dated records and
may be stale; the session re-reads them in section 3.

Placeholders: `<board>` is the ssh destination the farm lease gives for the run; `$W` is a
fresh board directory under `/tmp` (`mktemp -d`); `<date>` is the UTC date of the session;
`<hostname>` is whatever the board calls itself. No address, host name, user, serial path
or credential goes into any file, log or commit; every fetched file passes through
[`scripts/redact-board-log.sh`](../scripts/redact-board-log.sh) before it is kept.

## 0. Known state going in

| Fact | Tag | Source |
| --- | --- | --- |
| On 2026-11-28 HDMI-A-1 (connector 41) was `connected`, enabled, DPMS On, link Good, 15 modes, 1920x1080@60 active on CRTC 37, EDID 256 bytes; the sink is the NanoKVM (the mode list comes from its EDID: inferred from the farm wiring) | observed 2026-11-28 | [`imx8mp-x2-board.md`](imx8mp-x2-board.md) |
| From 2026-12-08 on, every session read HDMI-A-1 `disconnected`, `disabled`, 0 modes, EDID 0 bytes | observed 2026-12-11, 2026-12-13, 2026-12-14 | [`board-regression-armadillo-x2-2026-12-11.md`](board-regression-armadillo-x2-2026-12-11.md), [`armadillo-x2-hdmi-no-sink-2026-12-13.md`](armadillo-x2-hdmi-no-sink-2026-12-13.md), [`armadillo-x2-crtc-preflight-2026-12-14.md`](armadillo-x2-crtc-preflight-2026-12-14.md) |
| The HDMI TX interrupt counted 0 for the whole boot, and a reversible `detect` re-probe left every value unchanged | observed 2026-12-13 | no-sink page, [`recheck-2026-12-13.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/recheck-2026-12-13.txt) |
| The 2026-12-14 recheck (a newer boot) read the same values | observed 2026-12-14 | [`recheck-2026-12-14.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/recheck-2026-12-14.txt) |
| The 2026-12-20 recheck read HDMI-A-1 `connected` again and ran A1-A6 (every row FAIL on the one-plane CRTC); why HPD came back is unknown | observed 2026-12-20 | [`board-regression-armadillo-x2-2026-12-20.md`](board-regression-armadillo-x2-2026-12-20.md) |
| `card1` is the `imx-drm` card (`display-subsystem`); `card0` is the GPU (`vivante`, no connector) | observed 2026-12-13 | no-sink page |
| LVDS-1 is forced off by `video=LVDS-1:d` on the kernel command line and can never read `connected`; the recorded command lines carry no `video=HDMI-A-1:d` | observed 2026-12-13, 2026-12-14; read from source [`imx8mp-hdmi-hpd-source.md`](imx8mp-hdmi-hpd-source.md) §5 | no-sink page, recheck records |
| A `status` read returns the cached status and never re-detects; a `detect` write re-probes live and is reversible; the EDID property is NULL (0 bytes) after a `disconnected` probe | read from source | [`imx8mp-hdmi-hpd-source.md`](imx8mp-hdmi-hpd-source.md) §3 |
| The connector is `DRM_CONNECTOR_POLL_HPD`: no periodic poll, so the cached status changes only on an HPD interrupt, a client probe or the first probe | read from source | [`imx8mp-hdmi-hpd-source.md`](imx8mp-hdmi-hpd-source.md) §2 |
| `connected` with a failed EDID read shows the failsafe 1024x768 modes, not 0 modes | read from source | [`imx8mp-hdmi-hpd-source.md`](imx8mp-hdmi-hpd-source.md) §4 |
| The kernel logs no HPD edge lines: the 2026-12-13 boot log, and the 90 boots of its syslog, held no HDMI, EDID or HPD line beyond the TX bind lines | observed 2026-12-13 | no-sink page |
| The board has no `modetest`, `kmsprint` or `drm_info` on its `PATH`, and no `devmem`; sysfs is the read path | observed 2026-12-14 (preflight table); observed 2026-12-13 (no `devmem`) | preflight page, no-sink page |
| KVM capture lag on other boards: 0-56 s behind on the RPi5 and minutes on the OK3572-C | observed 2026-11-28 and 2026-12-19 (quoted there) | [`board-regression.md`](board-regression.md) §3-§4 |

## 1. Board rules for the recheck session

- Read-only over ssh. The only board-side writes allowed are files under one `mktemp -d`
  directory `$W` in `/tmp`, and the optional reversible `detect` of section 3.6.
- **No forcing.** Never write `on`, `on-digital` or `off` to a connector `status`, and no
  `video=` change. A forced `on` would make the DRM fbdev client create `/dev/fb0` and
  light the output with the console, and that framebuffer cannot be removed again without
  a reboot, so the board would not be left as found (inferred from the fbdev emulation's
  hotplug behaviour, as recorded in the no-sink page's "Not tried" list, observed
  2026-12-13). The forced-mode check of
  [`imx8mp-hdmi-hpd-source.md`](imx8mp-hdmi-hpd-source.md) §8.8 belongs to a diagnosis
  session, is marked **forced**, and is not this recheck.
- No rebind of `dwhdmi-imx` (a component of the `imx-drm` master; unbinding tears down
  `card1` — no-sink page), no module loaded, nothing mounted (`debugfs` is not mounted and
  `CONFIG_DEBUG_FS` is not set, observed 2026-12-13), no reboot, no U-Boot, boot-chain or
  command-line change, no `/etc` edit, no DRM, udev or seat configuration change.
- The serial console resource is read-only: read the buffer, type nothing. The 2026-12-13
  marker echo wrote to the board's own console device; that is a board-side write and is
  skipped here.
- Abort at any time and go to section 7.

## 2. What the values looked like on 2026-12-13 and 2026-12-14

All rows observed on the dates given, quoted from the no-sink page, its raw records
([`armadillo-x2-hdmi-no-sink-2026-12-13/`](armadillo-x2-hdmi-no-sink-2026-12-13/)) and the
preflight page. Kernel `6.12.105-0-at` on both days; board model
`Atmark-Techno Armadillo-X2 Board`.

| Item | 2026-12-13 (session, then second read) | 2026-12-14 |
| --- | --- | --- |
| Boot | session 04:16-04:20 UTC, uptime 40656 s at start; second read 16:43 UTC, uptime 10 min (a reboot between, not by the session) | 18:37 UTC, uptime 12323 s (boot about 15:12 UTC); a different boot again |
| `card1-HDMI-A-1` | `status: disconnected`, `enabled: disabled`, `dpms: On`, 0 modes, `edid` 0 bytes | the same five values |
| `card1-LVDS-1` | `disconnected`, `disabled`, `On`, 0 modes, 0 bytes (forced off by `video=LVDS-1:d`) | the same |
| HDMI TX interrupt (`32fd8000.hdmi, dw-hdmi-cec` behind irqsteer; number 209 in both records) | 0 on every CPU, after about 11 h and again after 10 min of uptime | 0 on all four CPUs after 12323 s |
| LCDIF CRTC interrupts (`imx-lcdifv3-crtc.0/.1`; numbers 18, 210) | 0 | 0 |
| `dmesg` | 425 lines; `Detected HDMI TX controller v2.13a with HDCP (samsung_dw_hdmi_phy2)` present; three `Cannot find any crtc or sizes`; no forcing line | the same pattern: three `Cannot find any crtc or sizes` |
| `detect` re-probe | done at 04:17:48 UTC: 2 s later still `disconnected disabled`, EDID 0 bytes, 0 modes, interrupt 209 still 0, dmesg still 425 lines | not run (read-only session) |
| KVM | two `cube_screenshot` calls (15 s and 30 s timeouts), both `failed to capture screenshot` | not tried (no KVM, no console in that session) |
| Serial console | buffer empty at lease start (the boot log was not kept); a marker line printed on it proved the console path | not used |
| Display holders | `x2-display-state.sh` before record: boot id, uptime, kernel, `unit systemctl unavailable`; no `container` line, no `dri` line; after record compared `SAME` (rc 0) | no process had a `/dev/dri` node open (proc fd scan); `podman ps` listed no container; `rc-status` listed no display service |
| fbdev | no `/dev/fb*`, `/proc/fb` empty | no `/dev/fb*`, no `/sys/class/graphics/fb*` |
| `/tmp` | `.`, `..`, `.ICE-unix`, `.X11-unix` | the same plus `yakogl-kexec` (another project's, named in the cleanup README; left untouched) |
| Cleanup | 11 files removed (`removed 11, missing 0`), `rmdir`, `/tmp` as found | nothing deployed (read-only) |

The two ends of the decision rule (section 4), for comparison:

- **Working reference**, observed 2026-11-28
  ([`imx8mp-x2-board.md`](imx8mp-x2-board.md)): HDMI-A-1 `connected`, enabled, DPMS On,
  link Good, 15 modes, 1920x1080@60 active, EDID 256 bytes.
- **Sink-present reference**, observed 2026-12-20
  ([`board-regression-armadillo-x2-2026-12-20.md`](board-regression-armadillo-x2-2026-12-20.md)):
  `connected` / `enabled`, 15 modes, EDID 256 bytes, HDMI TX interrupt 772 at 280 s
  uptime, dmesg 424 lines with no `Cannot find any crtc or sizes`, `/dev/fb0` present,
  and a 1920x1080 KVM frame of the board's console before and after the run.

## 3. The read-only commands

The commands below are a **proposal**; the value shapes they produced are the observed
records cited in section 2. Every output is kept in one host directory and redacted before
it is committed. The board login is root over ssh; the board has no `sudo` (observed
2026-12-13, 2026-12-14).

### 3.1 Identity and boot

```sh
ssh <board> -- 'date -u; uname -r; cat /proc/device-tree/model; cat /proc/cmdline'
ssh <board> -- 'cut -d" " -f1 /proc/uptime; cat /proc/sys/kernel/random/boot_id'
```

- The board's busybox `uptime` rejects `-p` (noted in the 2026-12-14 raw record); read
  `/proc/uptime` instead. `boot_id` plus uptime says whether this is the boot the records
  saw: the 2026-12-13 and 2026-12-14 sessions were different boots (observed
  2026-12-14).
- Check `/proc/cmdline` for `video=HDMI-A-1:d`: a forced-off connector reads
  `disconnected` without any detect (read from source:
  [`imx8mp-hdmi-hpd-source.md`](imx8mp-hdmi-hpd-source.md) §5, §7 cause F). The recorded
  command lines carry only `video=LVDS-1:d` (observed 2026-12-13, 2026-12-14).

### 3.2 Display-state snapshot

```sh
W=$(ssh <board> -- 'mktemp -d /tmp/x2rc.XXXXXX')
scp scripts/x2-display-state.sh <board>:"$W"/
ssh <board> -- "sh $W/x2-display-state.sh snapshot $W/before.txt"
```

- The record lines and their meaning are in
  [`scripts/x2-display-state-README.md`](../scripts/x2-display-state-README.md) (read from
  source). On this board expect `unit systemctl unavailable` (OpenRC, no `systemctl`;
  observed 2026-12-13); no `container` line means `podman ps` listed nothing running, and
  no `dri` line means no process held a `/dev/dri` node (read from source: the script and
  its README; observed 2026-12-13).
- The script only reads, writes only the given file, and never records the host name
  (read from source: the script header).

### 3.3 Connectors (sysfs: status, enabled, dpms, modes, edid size)

```sh
ssh <board> -- 'ls /sys/class/drm/; ls -l /dev/dri/by-path/'
ssh <board> -- 'for c in /sys/class/drm/card1-*; do
    echo "== $c"; cat "$c/status" "$c/enabled" "$c/dpms" 2>/dev/null
    echo "modes: $(wc -l < "$c/modes")"; echo "edid bytes: $(wc -c < "$c/edid")"; done'
```

- First confirm which card is the display: `card1` (`imx-drm`, by-path
  `platform-display-subsystem-card`) in every record, `card0` the GPU (observed
  2026-12-13). Match the by-path link; do not assume the number.
- The output shape is the 2026-12-13
  [`connectors.txt`](armadillo-x2-hdmi-no-sink-2026-12-13/connectors.txt) record: one
  `status`, `enabled`, `dpms`, mode count and EDID byte count per connector.
- A `status` read is the **cached** status; it never re-detects (read from source:
  [`imx8mp-hdmi-hpd-source.md`](imx8mp-hdmi-hpd-source.md) §3). Treat a `disconnected`
  read here as "as of the last probe or interrupt", and use 3.6 to make it live.
- 0 EDID bytes is what a `disconnected` probe leaves (the helper NULLs the EDID property;
  read from source: hpd-source §3). 256 bytes is what the NanoKVM presented on
  2026-11-28 and 2026-12-20 (observed, cited in section 0).

### 3.4 Interrupts (the dw-hdmi HPD line)

```sh
ssh <board> -- 'grep -E "hdmi|lcdifv3" /proc/interrupts'
```

- Match by the device name (`32fd8000.hdmi`, `imx-lcdifv3-crtc.0`, `imx-lcdifv3-crtc.1`),
  not by the number: the numbers were 209, 18 and 210 in every record (observed
  2026-12-11 to 2026-12-20), but a number can move across boots (inferred).
- An HDMI TX count of 0 for the whole boot means the HPD input never fired: with the
  dw-hdmi setup (polarity HPD-high, interrupt unmuted at bind), an HPD that was high at
  bind or rose later would have interrupted at least once (read from source: hpd-source
  §2; the inference is the no-sink page's, observed 2026-12-13).
- LCDIF CRTC counts of 0 mean no CRTC scanned out during this boot (inferred from the
  counts, as on 2026-12-14).
- Read the count again after any cable or KVM change to see whether a replug raises HPD
  (hpd-source §8.4); that change needs a person, not this session.

### 3.5 Kernel log and the console filter

```sh
ssh <board> -- 'dmesg | wc -l'
ssh <board> -- 'dmesg | grep -c "Cannot find any crtc or sizes"'
ssh <board> -- 'dmesg | grep -E "dwhdmi|hdmi|imx-drm|lcdif|\[drm\]"'
ssh <board> -- 'dmesg | grep -E "forcing .* connector"'
```

What each line means (read from source: [`imx8mp-hdmi-hpd-source.md`](imx8mp-hdmi-hpd-source.md)
§5-§7; the observed patterns are in section 2):

- `Detected HDMI TX controller v2.13a with HDCP (samsung_dw_hdmi_phy2)` — the TX probed
  and its product ID read OK; a bad ID fails the probe with `-ENODEV` and leaves no
  connector at all (hpd-source §6).
- `Cannot find any crtc or sizes` ×3 — the fbdev emulation found no connected connector
  at setup; present on every no-sink boot recorded (observed 2026-12-11, 2026-12-13,
  2026-12-14), absent on 2026-12-20 (observed 2026-12-20).
- `forcing HDMI-A-1 connector off` — a forced-off command line (hpd-source §5, §7 cause
  F); never seen in the records.
- There is **no HPD-specific dmesg line to grep**: the kernel logs no HPD edge (observed
  2026-12-13: no other HDMI, EDID or HPD line in the boot log or in 90 boots of syslog).
  The HPD evidence is the interrupt count (3.4) and the connector status (3.3, 3.6).

For a kept console or dmesg log **file**, filter it on the host with
[`scripts/x2-console-filter.py`](../scripts/x2-console-filter.py):
`python3 -I scripts/x2-console-filter.py LOG` keeps the `imx-lcdifv3` / `imx-drm` / `drm` /
`dwhdmi` / `hdmi` lines, prints `messages N errors M`, and exits 0 (no errors), 1 (errors)
or 2 (usage) (read from source:
[`scripts/x2-console-filter-README.md`](../scripts/x2-console-filter-README.md)). It reads
a file only and claims nothing about a board; `--since`/`--until` markers and
`--case-markers` are for session logs with echoed markers (read from source: the README).

Serial console (the console resource): read the buffer from offset 0 and change nothing.
The buffer was empty at lease start on 2026-12-13 and 2026-12-20 (the boot logs were not
kept; observed), so an empty buffer says nothing about the sink. Do not type.

### 3.6 Optional live re-probe (the one allowed board-side write, reversible)

```sh
ssh <board> -- 'cat /sys/class/drm/card1-HDMI-A-1/status'           # cached, before
ssh <board> -- 'echo detect > /sys/class/drm/card1-HDMI-A-1/status'
ssh <board> -- 'cat /sys/class/drm/card1-HDMI-A-1/status
    wc -c < /sys/class/drm/card1-HDMI-A-1/edid
    grep hdmi /proc/interrupts
    dmesg | wc -l'
```

- `detect` sets the connector's force state to unspecified and re-runs detect: it re-reads
  the `PHY_STAT0` HPD bit live and refreshes the EDID if connected. It is a no-op on the
  hardware beyond a register read, and there is nothing to restore (read from source:
  hpd-source §3, §8.1; observed 2026-12-13, where the re-probe changed no value: still
  `disconnected`, EDID 0 bytes, interrupt 209 still 0, dmesg line count unchanged).
- The 2026-12-13 session ran exactly this and recorded before and after (observed
  2026-12-13). A session whose lease rules forbid even this write skips it and records
  "stale cache not ruled out (no re-probe)": with `POLL_HPD` and no periodic poll, a
  cached `disconnected` can be stale (hpd-source §2, §7 cause E).
- Never write `on`, `on-digital` or `off` (section 1).

### 3.7 After snapshot

```sh
ssh <board> -- "sh $W/x2-display-state.sh snapshot $W/after.txt"
ssh <board> -- "sh $W/x2-display-state.sh compare $W/before.txt $W/after.txt"
```

Expect `SAME` with exit 0; the only line that may differ is the informational
`info uptime-seconds`, which `compare` ignores (read from source: the script; observed
2026-12-13).

## 4. The decision rule

The rule follows what the kernel code does between the HDMI pad and sysfs (read from
source: [`imx8mp-hdmi-hpd-source.md`](imx8mp-hdmi-hpd-source.md), especially its
[§8 on-board checks](imx8mp-hdmi-hpd-source.md#8-on-board-checks-that-tell-the-causes-apart)):

**Sink present** ⟺ `card1-HDMI-A-1/status` reads `connected` **and** the `edid` size is
greater than 0.

Why these two (read from source, hpd-source §2-§4):

- The only HPD source is the TX core's `PHY_STAT0.HPD` bit; `detect` does not look at RX
  sense, EDID or DDC. A sink that presents HPD flips the status at the next probe or
  interrupt.
- The `status` read returns the cache, so a `connected` value came from a real detect at
  some probe or interrupt.
- A `disconnected` probe NULLs the EDID property, so 0 bytes goes with it; a `connected`
  probe whose EDID read failed leaves the failsafe 1024x768 modes instead (hpd-source
  §4) — "connected with 0 bytes" is an EDID read problem, not a missing sink.
- LVDS-1 is forced off by the command line and can never read `connected`; judge
  HDMI-A-1 only (observed 2026-12-13; read from source: hpd-source §5).

Corroboration — each strengthens the verdict, none overrides it (values from section 2):

| Signal | Absent (observed 2026-12-13, 2026-12-14) | Present (observed 2026-12-20) |
| --- | --- | --- |
| HDMI TX interrupt count this boot | 0 on every CPU | 772 at 280 s uptime |
| `Cannot find any crtc or sizes` at boot | 3 | none (dmesg 424 lines) |
| `/dev/fb*` | absent | `/dev/fb0` present |
| KVM screenshot | `failed to capture screenshot` | a 1920x1080 console frame |

Cases:

| Evidence in this session | Verdict | Next |
| --- | --- | --- |
| `connected`, EDID > 0 | sink present | branch 6A |
| `connected`, EDID 0, failsafe 1024x768 modes | sink present (HPD high) with an EDID read failure (hpd-source §4, §7 cause I) | branch 6A; record both facts; the KVM check (section 5) is the tiebreaker for a real picture |
| `disconnected`, re-probe (3.6) run, still `disconnected` | sink absent: the pad reads low (hpd-source §7 causes A-D, F) | branch 6B |
| `disconnected`, re-probe flips to `connected` | sink present; the cached value was stale or the HPD interrupt was missed (cause E) | branch 6A; record the flip and the interrupt counts before and after |
| `disconnected`, re-probe skipped | sink absent per the cached status; stale cache not ruled out | branch 6B, with that caveat on the page |
| interrupt count > 0 but the status stays `disconnected` after the re-probe | not a missing sink: read the polarity or an IRQ-path race (hpd-source §8.4) | stop; escalate to a diagnosis session against hpd-source §7-§8; do not guess a branch |

## 5. The KVM picture check

- The leased NanoKVM sits on the board's HDMI output. Its USB is not connected to the
  board, so the board sees nothing of it but the HDMI cable (inferred from the resource
  description, recorded in the no-sink page).
- Capture is the NanoKVM MCP's `cube_screenshot`; the MCP offers no HDMI input state,
  timing or EDID (observed 2026-12-13). Nothing on the KVM side can be read from the
  board.
- **Picture exists** ⟺ the call returns a non-empty JPEG. Record the frame size (1920x1080
  on 2026-12-20; observed). The recheck needs no scene: a frame of the board's console is
  the evidence (as on 2026-12-20).
- `failed to capture screenshot` is a KVM-side "no usable video input" report: the message
  comes from the leased KVM's screenshot tool and occurs in no script of this repository
  (read from source:
  [`armadillo-x2-kvm-capture-audit-2026-12-13.md`](armadillo-x2-kvm-capture-audit-2026-12-13.md);
  the same text was recorded for other boards when a mode was not capturable,
  [`kvm-capture-compare.md`](kvm-capture-compare.md)). On 2026-12-13 it did not tell a
  dead KVM from a pulled cable, because without HPD the board drives no TMDS signal,
  which alone explains a capture failure (observed 2026-12-13; inferred there). A capture
  failure therefore corroborates "absent" but is never proof by itself; the sysfs and
  interrupt evidence is primary (section 4).
- A capture success corroborates "present" only if the frame is **live**. Capture lag was
  observed on other boards: 0-56 s behind on the RPi5 (observed 2026-11-28) and minutes
  on the OK3572-C (observed 2026-12-19)
  ([`board-regression.md`](board-regression.md) §3-§4). Confirm liveness before trusting a
  frame: the shot must show the board's current screen (for example the console text that
  is on screen now), or take a second shot after the screen changes. Record the capture
  size, or the lack of a frame, in the session page (read from source:
  [`kvm-picture-check.md`](kvm-picture-check.md)).
- For the regression picture leg (branch 6A), scene pictures are judged on the host with
  [`scripts/camera-check.py`](../scripts/camera-check.py) `--panel full --rotation 0`
  against an EXPECT from [`scripts/scenario-expect.py`](../scripts/scenario-expect.py)
  (read from source: [`kvm-picture-check.md`](kvm-picture-check.md),
  [`board-regression.md`](board-regression.md) §3). That judging belongs to the
  regression run, not the recheck; the 2026-12-20 run judged with `--capture none`
  because no hold started (observed 2026-12-20).

## 6. The two branches

### 6A. Sink present → board regression A1-A6 with KVM capture

1. Run the regression per [`board-regression.md`](board-regression.md) and
   [`scripts/board-regression-README.md`](../scripts/board-regression-README.md): rows
   A1-A6 of [`board-scenarios.md`](board-scenarios.md), the harness built with
   [`scripts/cross-aarch64.sh`](../scripts/cross-aarch64.sh) (the 2026-12-20 run used
   `--locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl; observed
   2026-12-20), run on the board with `scripts/board-scenarios.sh --trace` over
   `drm-harness` on the display card with `--profile imx8mp`, judged on the host. Take
   pictures through the KVM when holds start; the 2026-12-20 run took none because no
   hold started (`Plan(NoPlane ...)`), and judged with `--capture none` with the reason
   recorded on the page (observed 2026-12-20).
2. Compare with the current baseline
   [`board-regression/armadillo-x2-2026-12-20.baseline`](board-regression/armadillo-x2-2026-12-20.baseline):
   `compare` reads verdict lines and `CAPTURE`; a changed verdict is a regression or a fix
   to explain on the page; a baseline is never edited silently and a new run gets a new
   dated baseline (read from source: [`board-regression.md`](board-regression.md) §4).
3. Expectation going in: every row FAILs on the one-plane LCDIFv3 CRTC
   (`Plan(NoPlane { layer: 1, ... })`) unless the harness or the plane situation changed
   (observed 2026-12-20; the plane limit is read from source in
   [`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md) and observed 2026-11-28 in
   [`imx8mp-x2-board.md`](imx8mp-x2-board.md)). The sink recheck alone does not unblock
   the rows; the open question is a one-plane row set or a plan-level decision that the X2
   stays at "FAIL on the plane limit" (the 2026-12-20 page, "Open for X-02").
4. The dated page: `docs/board-regression-armadillo-x2-<date>.md`, raw records under
   `docs/board-regression/armadillo-x2-<date>/`, a new dated baseline. Required contents
   (the shape of the two X2 pages): the non-milestone statement and tags; a sink-recheck
   table (this session's section 3 values against the 2026-12-13/14 and 2026-12-20
   values); a session table (tested commit, harness build and sha256, board and kernel,
   DRM device, output with connector/CRTC/modes/planes, capture path, run timing, board
   files); the per-row verdicts; the compare output; the state after cleanup; the Files
   list. Every fetched file through
   [`scripts/redact-board-log.sh`](../scripts/redact-board-log.sh); then the four checkers
   of section 8.
5. The X-02 row of [`open-issues.md`](open-issues.md): the session that runs the
   regression updates the Armadillo part of X-02 if the outcome changed (the 2026-12-20
   session did; observed 2026-12-20). This runbook does not.

### 6B. Sink absent → the dated short page

- Page: `docs/armadillo-x2-hdmi-sink-recheck-<date>.md`, short, modelled on the
  "Re-check" sections of
  [`armadillo-x2-hdmi-no-sink-2026-12-13.md`](armadillo-x2-hdmi-no-sink-2026-12-13.md)
  and on the whole of
  [`armadillo-x2-crtc-preflight-2026-12-14.md`](armadillo-x2-crtc-preflight-2026-12-14.md).
- Required contents:
  1. The non-milestone statement and the tag definitions.
  2. Session identity: board `date -u`, kernel, `/proc/device-tree/model`, uptime and
     boot id, and the `/proc/cmdline` check (no `video=HDMI-A-1:d`).
  3. The connector table: `status`, `enabled`, `dpms`, mode count and EDID bytes for both
     `card1` connectors, this session against the 2026-12-13/14 values.
  4. The interrupt counts for this boot, matched by device name (HDMI TX and both LCDIF
     CRTCs).
  5. The dmesg evidence: the `Detected HDMI TX controller` line (TX bound), the
     `Cannot find any crtc or sizes` count, and the absence of any forcing line.
  6. Whether the `detect` re-probe of 3.6 ran, and its result; if skipped, the page says
     "stale cache not ruled out (no re-probe)".
  7. The KVM result (`failed to capture screenshot`, a frame, or not tried) and the
     console read result.
  8. The verdict line, in the no-sink page's wording: still blocked — no sink presents HPD
     on HDMI-A-1; fixing it needs a person at the HDMI cable or the NanoKVM; the cause is
     not re-diagnosed here (cite the no-sink page's "Cause" and hpd-source §7).
  9. The state after: `x2-display-state.sh compare` `SAME`, the `/tmp` entries as before,
     and the list of changes made (none, or the single reversible `detect` write of 3.6).
  10. The raw-record links, every file redacted; then the four checkers of section 8.
- No regression run, no baseline, no forcing, no fbdev, nothing mounted: the 2026-12-13
  recheck made no run for want of a connected output, and the 2026-12-14 page made no
  libliftoff run for the same reason (observed 2026-12-13, 2026-12-14).

## 7. Cleanup and the state after

- The recheck deploys nothing but `$W` (the `x2-display-state.sh` copy and its records).
  Remove every file of `$W` with
  [`scripts/x2-board-cleanup.sh`](../scripts/x2-board-cleanup.sh):

  ```sh
  # MANIFEST: one path under $W per line
  X2_SSH='ssh <board> --' scripts/x2-board-cleanup.sh -f MANIFEST
  ssh <board> -- 'rmdir <the directories of $W>; ls -a /tmp'
  ```

- The cleanup script removes only regular files strictly below `/tmp`, refuses globs,
  directories, `..` components and symlink escapes, and treats missing files as not an
  error (read from source:
  [`scripts/x2-board-cleanup-README.md`](../scripts/x2-board-cleanup-README.md)). The
  2026-12-13 session removed 11 files this way (`removed 11, missing 0`) and the
  2026-12-20 session 53 (`removed 53, missing 0`; observed 2026-12-13, 2026-12-20).
- `/tmp/yakogl-kexec` belongs to another project and is never touched unless named in the
  manifest (read from source: the cleanup README; observed present since 2026-12-14).
- Expected `/tmp` after: the entries listed before the session (`.`, `..`, `.ICE-unix`,
  `.X11-unix`, and `yakogl-kexec` on the boots that have it; observed 2026-12-13,
  2026-12-14, 2026-12-20).
- The `detect` write of 3.6 leaves nothing to restore (read from source: hpd-source §3;
  observed 2026-12-13).
- There is no display service to restore: the board runs OpenRC with no `systemctl`, and
  `display-guard.sh` prints `DISPLAY-GUARD none` (observed 2026-12-11) — that line is not
  evidence that a display came back (read from source:
  [`board-regression.md`](board-regression.md) §5). The confirmation is instead: no
  process holds a `/dev/dri` node (the `dri` lines of the after snapshot; busybox
  `pgrep -c` fails with its usage text, so count with `pgrep drm-harness | wc -l` —
  observed 2026-12-11), the connector values are unchanged, the dmesg line count is
  unchanged, and `x2-display-state.sh compare` prints `SAME`.
- Branch 6A additionally removes the harness and every file under `$W` the same way; the
  KVM screenshots stay on the host, never on the board.
- Abort (ssh or console loss, a kernel oops, a hung process, the lease ending): nothing
  should be running in a recheck; remove `$W`, run the confirmation above, and record
  "not restored" on the page if the state does not match.

## 8. Verdict lines to print

```text
HDMI-A-1 status (cached): <value>; after detect re-probe: <value | not tried>
EDID bytes: <n>; modes: <n>; enabled: <value>; dpms: <value>
HDMI TX interrupt count this boot (32fd8000.hdmi): <n>
'Cannot find any crtc or sizes' at boot: <n>
'forcing HDMI-A-1 connector off' in the boot log: yes|no
KVM screenshot: frame <WxH> (live | stale | failed to capture screenshot | not tried)
sink present: yes|no (evidence: <which rows of section 4>)
branch: A1-A6 regression | short page (still blocked)
x2-display-state compare: SAME|DIFFERENT
board restored: yes|no (/tmp as before, no /dev/dri holder, dmesg unchanged)
```

The dated page passes, from the repository root:

```sh
sh scripts/check-md-links.sh <page>
sh scripts/check-no-board-secrets.sh -- <page>
sh scripts/check-no-farm-ids.sh <page>
sh scripts/check-non-milestone.sh <page>
```

## 9. Not measured

- Why the HPD came back on 2026-12-20 is unknown: a person may have reseated the cable or
  power-cycled the NanoKVM (inferred on the 2026-12-20 page, not measured).
- Whether the sink survives reboots is not measured beyond the cited records (the
  2026-12-13 and 2026-12-14 sessions were different boots; observed).
- The board-side HPD and +5 V wiring is in no source read here (no schematic;
  [`imx8mp-hdmi-hpd-source.md`](imx8mp-hdmi-hpd-source.md) "Not claimed").
- Every step of sections 3 to 7 is **not observed** until a dated record says otherwise;
  the numbers quoted in this page are copies of dated records and may be stale.