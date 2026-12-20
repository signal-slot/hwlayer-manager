# Board regression run: Armadillo-X2 (i.MX8M Plus, LCDIFv3), HDMI sink back, rows FAIL on the plane limit, observed 2026-12-20

This is the second X-05 board regression run on the Atmark Techno Armadillo-X2, and the sink recheck
that [`armadillo-x2-hdmi-no-sink-2026-12-13.md`](armadillo-x2-hdmi-no-sink-2026-12-13.md) and
[`armadillo-x2-crtc-preflight-2026-12-14.md`](armadillo-x2-crtc-preflight-2026-12-14.md) asked for.
It was made with [`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and pass rule:
[`board-regression.md`](board-regression.md)) on rows A1-A6 of [`board-scenarios.md`](board-scenarios.md),
with `scripts/board-scenarios.sh --trace` over `drm-harness` on the board, judged on the host. It compares
with the 2026-12-11 run ([`board-regression-armadillo-x2-2026-12-11.md`](board-regression-armadillo-x2-2026-12-11.md), not edited).

**HDMI-A-1 is `connected` again (1920x1080, 15 modes, EDID 256 bytes) and the NanoKVM shows the board's console.
Every row still FAILs, now for a different reason: the LCDIFv3 CRTC has one primary plane, so the harness could not
plan its second layer (`Plan(NoPlane { layer: 1, ... })`) and stopped before the first commit.** The compare against the
2026-12-11 baseline prints `SAME` (the verdict lines are equal), but the reasons differ; the new baseline records them.

## Portability evidence only

This run is SoW §5.3 / §10 portability evidence. It never counts toward M1, M2 or M3. M1 is the i.MX95 Linux run, M2 the
i.MX95 Zephyr comparison and M3 the AM62P run; no row of this page satisfies an acceptance condition of those milestones.

Tags: **observed 2026-12-20** (seen in this session, board `date -u`), **observed 2026-12-13 / 2026-12-14 / 2026-12-11**
(quoted from the named page), **read from source**, **inferred**, **not measured**.

## Sink recheck (read-only, before the run)

| Item | 2026-12-13 / 2026-12-14 | 2026-12-20 | Tag |
| --- | --- | --- | --- |
| `card1-HDMI-A-1` status / enabled | `disconnected` / `disabled` | `connected` / `enabled` | observed 2026-12-20 |
| modes / EDID bytes | 0 / 0 | 15 / 256 | observed 2026-12-20 |
| `card1-LVDS-1` | `disconnected`, `disabled` | `disconnected`, `disabled` (forced off on the kernel command line) | observed 2026-12-20 |
| interrupt 209 (`32fd8000.hdmi`), CPU0 | 0 | 772 (uptime 280 s) | observed 2026-12-20 |
| `dmesg` | three `Cannot find any crtc or sizes` | 424 lines, none of those; `dwhdmi-imx` bound | observed 2026-12-20 |
| `/dev/fb0` | absent | present | observed 2026-12-20 |
| NanoKVM screenshot | `failed to capture screenshot` | a 1920x1080 frame of the board's console (OpenRC boot text), before and after the run | observed 2026-12-20 |
| serial console | empty buffer, marker only | empty buffer from offset 0 (the boot log was not kept); nothing typed | observed 2026-12-20 |

- Boot: uptime 280 s at 03:12:44 UTC, so the board booted at about 03:08 UTC on 2026-12-20; this session did not reboot it
  (the board was rebooted by someone else or by the farm). Why HPD is back is not known: a person may have reseated the cable
  or power-cycled the NanoKVM (inferred, not measured).
- The serial console buffer was empty, so `x2-console-filter.py` had no input; the console was read, not written. — observed 2026-12-20.
- Raw reads: [`before.txt`](board-regression/armadillo-x2-2026-12-20/before.txt), [`kvm-before-run.jpg`](board-regression/armadillo-x2-2026-12-20/kvm-before-run.jpg).

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | commit `9d1d51a7e625` (tip of `main` this item started from) | observed 2026-12-20 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl, 2184216 bytes, sha256 `7bd7fd3c...bd4ff45` (the copy on the board had the same sha256) | observed 2026-12-20 |
| Board / kernel | `Atmark-Techno Armadillo-X2 Board`, Armadillo Base OS, kernel `6.12.105-0-at`, as on 2026-12-11 | observed 2026-12-20 |
| DRM device | `/dev/dri/card1` (`imx-drm`, by-path `platform-display-subsystem-card`); `card0` is the GPU | observed 2026-12-20 |
| Output | `HDMI-A-1` connector 41, CRTC 37, 1920x1080@60 (148500 kHz); planes 35 (on the CRTC) and 32 (other CRTC), both primary, fixed zpos 0, no alpha, no scaling | observed 2026-12-20 |
| Capture | NanoKVM, `cube_screenshot`; judged with `--capture none` (see Results) | observed 2026-12-20 |
| Run | board time 03:16:03 to 03:16:05 UTC; the whole run took 2 s | observed 2026-12-20 |
| Command | `board-scenarios.sh --trace --hold 80 --seconds 80 --pause 10 --modeset-compare drawing --device /dev/dri/card1 --profile imx8mp --hook <marker hook>` (the hook only wrote marks) | observed 2026-12-20 |
| Display client | none: no display service in OpenRC, no `/dev/dri` holder before or after; `display-guard.sh` was not needed (no `systemctl`, as on 2026-12-11) and nothing was stopped | observed 2026-12-20 |
| Board files | one `mktemp -d` under `/tmp`; `scripts/x2-board-cleanup.sh` removed its 53 files (`removed 53, missing 0`), then the directories were removed with `rmdir`; `ls -a /tmp` afterwards: `.ICE-unix`, `.X11-unix`, `yakogl-kexec`, as before ([`tmp-after.txt`](board-regression/armadillo-x2-2026-12-20/tmp-after.txt)) | observed 2026-12-20 |

No package installed, no module loaded, no reboot, no U-Boot, boot-chain or command-line change, no connector forced, no DRM,
udev or seat configuration touched. Nothing was typed into the console. — observed 2026-12-20.

## Results

Verdicts are from [`summary.txt`](board-regression/armadillo-x2-2026-12-20/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | FAIL: master `VERDICT two-planes FAIL validate: Plan(NoPlane { layer: 1, reasons: OUTPUT and IN_USE })`; kernel-lease the same with `reasons: IN_USE`; the lease held connector 41, CRTC 37, primary 35, no overlay (`objects=3`), observed 2026-12-20 | NOT-RUN: no commit, so no hold and no picture moment, observed 2026-12-20 | FAIL: both traces hold 2 lines, no commit/latched, observed 2026-12-20 | FAIL (observed 2026-12-20) |
| A2 steady-state | FAIL: `VERDICT rotate FAIL frame 0: validate: Plan(NoPlane ...); 0 of 4800 frames presented`, observed 2026-12-20 | NOT-RUN: no hold, observed 2026-12-20 | FAIL: no commit, latched or released event, observed 2026-12-20 | FAIL (observed 2026-12-20) |
| A3 stop-restart | FAIL: `TERM` and `KILL`: no commit before the signal (polled 10 s); restarts the same NoPlane failure, observed 2026-12-20 | NOT-RUN: no hold, observed 2026-12-20 | FAIL: no commit, observed 2026-12-20 | FAIL (observed 2026-12-20) |
| A4 lease-loss | FAIL: `VERDICT revoke FAIL validate: Plan(NoPlane ... IN_USE)`, no `revoke_result`, observed 2026-12-20 | NOT-RUN: no hold, observed 2026-12-20 | FAIL: `device_lost=0` against an empty harness record, observed 2026-12-20 | FAIL (observed 2026-12-20) |
| A5 modeset | FAIL: `modeset-before: frame 0: validate: Plan(NoPlane ...)`; the 15 modes were not exercised, observed 2026-12-20 | NOT-RUN: no hold, observed 2026-12-20 | FAIL: no commit, observed 2026-12-20 | FAIL (observed 2026-12-20) |
| A6 display-recovery | FAIL: `recovery-before: frame 0: validate: Plan(NoPlane ...)`, no loss induced, observed 2026-12-20 | NOT-RUN: no hold, observed 2026-12-20 | FAIL: no commit, observed 2026-12-20 | FAIL (observed 2026-12-20) |

```
ROW A1 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A2 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A3 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A4 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A5 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A6 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
judge exit 1
```

Observed 2026-12-20. The runner summary ([`runner.txt`](board-regression/armadillo-x2-2026-12-20/runner.txt)) ends `runner exit status: 1`.

- **Why picture is NOT-RUN, not FAIL.** `--capture kvm` with no pictures gives picture FAIL "no picture of this row"; that would
  blame the display for a picture that no hold ever asked for. The judge was run both ways; the page records the `--capture none`
  run, whose fixed reason text says "no capture path on this board", wrong for this board: the KVM is attached and was live. — observed 2026-12-20.
- **Not BLOCKED.** The harness reports the plane shortage as a validate failure, so the rows read FAIL, as they do for any run that
  stops before a commit. The cause is the one the 2026-12-11 page predicted under "What the LCDIF limits would do":
  one primary per CRTC, no overlay (read from source: [`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md); observed 2026-11-28 and 2026-12-20).
  A1, A2, A3, A4 and A6 cannot run as written on this board, and A5 fails because its scene also uses two planes (A5 would otherwise
  have 15 modes to switch; not measured). Whether one-plane variants of the rows are wanted is a decision for the plan owner.
- **Not a regression of the sink or the engine.** Nothing committed, so no claim about commits, latching or release on this board follows. — observed 2026-12-20.

### Compare against the baseline

```
$ sh scripts/board-regression.sh compare docs/board-regression/armadillo-x2-2026-12-20/summary.txt docs/board-regression/armadillo-x2-2026-12-11.baseline
SAME: the summary matches the baseline
```

Observed 2026-12-20. `compare` reads verdict lines only (and `CAPTURE`: `none` on both dates). The reasons changed: 2026-12-11 "no connected output",
2026-12-20 "NoPlane" (the baseline [`armadillo-x2-2026-12-20.baseline`](board-regression/armadillo-x2-2026-12-20.baseline) states this). The new baseline
compares `SAME` with the stored summary.

## State after

`x2-display-state.sh compare before.txt after.txt` printed `SAME` (rc 0; [`before.txt`](board-regression/armadillo-x2-2026-12-20/before.txt),
[`after.txt`](board-regression/armadillo-x2-2026-12-20/after.txt), [`board-after.txt`](board-regression/armadillo-x2-2026-12-20/board-after.txt)); `HDMI-A-1`
`connected enabled`, `LVDS-1` `disconnected disabled`, `dmesg` 424 lines (unchanged), no harness process, same boot id, kernel `6.12.105-0-at`. A KVM
screenshot after the run again shows the console ([`kvm-after-run.jpg`](board-regression/armadillo-x2-2026-12-20/kvm-after-run.jpg)). The board is as found. — observed 2026-12-20.

## Files

[`board-regression/armadillo-x2-2026-12-20/`](board-regression/armadillo-x2-2026-12-20/): per row `result.txt`, harness logs, traces and trace-check files;
`summary.txt`, `runner.txt`, `marks.log`, `before.txt`, `after.txt`, `board-after.txt`, `tmp-after.txt`, two KVM screenshots, and the bundle
`scenarios-2026-12-20-regression-imx8mp.txt` made by `board-regression.sh bundle --soc imx8mp`. Baseline:
[`armadillo-x2-2026-12-20.baseline`](board-regression/armadillo-x2-2026-12-20.baseline).

## Open for X-02

The sink no longer blocks the Armadillo X2. What blocks A1-A6 now is the one-plane CRTC. Next steps are a one-plane row set or a plan-level
decision that the X2 stays at "FAIL on the plane limit" (inferred). A5 with a one-plane scene would be the first row that could run (not measured).
