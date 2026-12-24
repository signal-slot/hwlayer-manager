# Board regression run: i.MX 8M Nano EVK (imx-drm, LCDIF), rows FAIL on the one-plane card, observed 2026-12-24

This is the first X-05 board regression run on the NXP i.MX 8M Nano EVK (plan #488, item `harness-session`).
It was made with [`scripts/board-scenarios.sh`](../scripts/board-scenarios.sh) `--trace` over `drm-harness` on the
board, judged on the host with [`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and pass rule:
[`board-regression.md`](board-regression.md); rows A1-A6 of [`board-scenarios.md`](board-scenarios.md)). There is no
earlier baseline for this board; this run makes the first one.

**The card has one plane in total (primary 33 on CRTC 35, zpos immutable 0, no overlay, no cursor plane), so the
harness could not plan the second layer of any row (`Plan(NoPlane { layer: 1, reasons: IN_USE })`) and every row
stopped before its first commit. A1-A6 log and trace FAIL, picture NOT-RUN, judge exit 1.** This is the same result,
with the same cause, as the Armadillo-X2 (i.MX 8M Plus LCDIF) page of 2026-12-20
([`board-regression-armadillo-x2-2026-12-20.md`](board-regression-armadillo-x2-2026-12-20.md)).

## Portability evidence only

This run is SoW §5.3 / §10 portability evidence. It never counts toward M1, M2 or M3; no row of this page satisfies an
acceptance condition of those milestones.

Tags: **observed 2026-12-24** (seen in this session; board `date -u`, the host clock agreed within seconds),
**read from source**, **inferred**, **not measured**. Board identifiers (host name, addresses, serial numbers, UART
path) are not written here.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `916a19b6b5ce` (tip of `main` this item started from) | observed 2026-12-24 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`, static aarch64-musl, built with `CARGO_PROFILE_RELEASE_OPT_LEVEL=z`, `_LTO=true`, `_CODEGEN_UNITS=1`, `_STRIP=symbols` in the environment to shorten the console transfer (panic stays `unwind`; no repository file changed); 1203048 bytes, sha256 `e0e26251…c338493`, the same on the board (`binaries.sha256`) | observed 2026-12-24 |
| Board scripts | `board-scenarios.sh` and `display-guard.sh` of the same commit, copied with the harness; sha256 equal on host and board | observed 2026-12-24 |
| Access | serial console only (no ssh registered). Files went to `/tmp` on the board as one xz/base64 stream over the console and the results came back the same way, each checked by sha256 | observed 2026-12-24 |
| Board / kernel | NXP i.MX8MNano EVK, NXP i.MX Distro with Wayland and XWayland `6.18-wrynose`, kernel `6.18.20-2.0.0-gb096ce610e95` ([board facts](observed/imx8mn-board-facts-2026-12-24.md)); uptime about 2 h, not rebooted by this session | observed 2026-12-24 |
| DRM device | `/dev/dri/card1` (`imx-drm`); `card0` is galcore's `vivante` node and was not used | observed 2026-12-24 |
| Output | `HDMI-A-1` connector 37, CRTC 35, 1920x1080@60 (148500 kHz), 14 modes; plane 33 only: primary, zpos fixed 0, no alpha, no scaling, 12 linear formats ([probe page](observed/imx8mn-probe-2026-12-24.md)) | observed 2026-12-24 |
| Profile | `generic` (no `--profile`): no driver profile was needed to run; the rows stop at planning, before any commit | observed 2026-12-24 |
| Capture | NanoKVM on the HDMI output, `cube_screenshot`; judged with `--capture none` (see Results) | observed 2026-12-24 |
| Command | `board-scenarios.sh --out <dir> --trace --seconds 25 --hold 30 --pause 10 --modeset-compare drawing --device /dev/dri/card1 --connector HDMI-A-1 --hook <marker hook> ./drm-harness` (the hook only appended `ROW PHASE time` to `marks.log`) | observed 2026-12-24 |
| Run | board time 14:39:16 to 14:39:19 UTC; the whole run took 3 s; `runner exit status: 1` | observed 2026-12-24 |

No package installed, no module loaded, no reboot, no power cycle (the power switch was not used), no boot-chain,
command-line, DRM, udev or seat configuration changed, no connector forced. — observed 2026-12-24.

## Display service (display-guard)

- Weston runs as `weston.service` and held DRM master on `card1`. `display-guard.sh stop` printed
  `DISPLAY-GUARD stopped weston.service` (exit 0) at 14:38:53 UTC; systemd noted that `weston.socket` stayed active.
  Before the run no process held `/dev/dri/card1` (checked through `/proc/*/fd`). — observed 2026-12-24.
- Restore line, after the run (`guard-restore.txt`):

  ```
  DISPLAY-GUARD restored weston.service active
  restore exit=0
  active
  ```

  at 14:42:48 UTC. Afterwards `weston` and `seatd` hold `card1` again, `weston`, `weston-keyboard` and
  `weston-desktop-shell` run, debugfs shows plane 33 scanning out a Weston framebuffer, and the KVM shows the Weston
  desktop again (`kvm-4-after-restore-144408.jpg`). The board is left with its display service running, as found.
  — observed 2026-12-24.

## Results

Verdicts are from [`summary.txt`](board-regression/imx8m-nano-evk-2026-12-24/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | FAIL: master `VERDICT two-planes FAIL validate: Plan(NoPlane { layer: 1, reasons: IN_USE })`; kernel-lease the same; the lease held connector 37, CRTC 35, primary 33, no overlay (`overlays=- objects=3`), observed 2026-12-24 | NOT-RUN: no commit, so no hold and no picture moment, observed 2026-12-24 | FAIL: both traces hold 2 lines (`hdr`, one `validate`), no commit/latched, observed 2026-12-24 | FAIL (observed 2026-12-24) |
| A2 steady-state | FAIL: `VERDICT rotate FAIL frame 0: validate: Plan(NoPlane ...); 0 of 1800 frames presented`, observed 2026-12-24 | NOT-RUN: no hold, observed 2026-12-24 | FAIL: no commit, latched or released event, observed 2026-12-24 | FAIL (observed 2026-12-24) |
| A3 stop-restart | FAIL: `TERM` and `KILL`: no commit before the signal (polled 10 s); both restarts the same NoPlane failure, observed 2026-12-24 | NOT-RUN: no hold, observed 2026-12-24 | FAIL: no commit, observed 2026-12-24 | FAIL (observed 2026-12-24) |
| A4 lease-loss | FAIL: `VERDICT revoke FAIL validate: Plan(NoPlane ... IN_USE)`, no `revoke_result`, `lease_revoked=0`, observed 2026-12-24 | NOT-RUN: no hold, observed 2026-12-24 | FAIL: `device_lost=0` against an empty harness record, observed 2026-12-24 | FAIL (observed 2026-12-24) |
| A5 modeset | FAIL: `modeset-before: frame 0: validate: Plan(NoPlane ...)`; 14 modes were listed (`modes=14`) but none was switched to, observed 2026-12-24 | NOT-RUN: no hold, observed 2026-12-24 | FAIL: no commit, observed 2026-12-24 | FAIL (observed 2026-12-24) |
| A6 display-recovery | FAIL: `recovery-before: frame 0: validate: Plan(NoPlane ...)`, no loss induced, observed 2026-12-24 | NOT-RUN: no hold, observed 2026-12-24 | FAIL: no commit, observed 2026-12-24 | FAIL (observed 2026-12-24) |


```
$ sh scripts/board-regression.sh judge RUNDIR --board imx8m-nano-evk --commit 916a19b6b5ce --date 2026-12-24 --source board --capture none --out summary.txt
ROW A1 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A2 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A3 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A4 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A5 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A6 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
judge exit 1
```

Observed 2026-12-24 (`judge.txt`). The runner (`runner.txt`) printed one line per row, `A1 startup FAIL` …
`A6 display-recovery FAIL`, and ends `runner exit status: 1`.

- **Why the rows are FAIL, not BLOCKED.** The board cannot support these rows as written: each needs two planes on
  one CRTC, and the card has one. The harness reports the plane shortage as a validate failure, so the runner and the
  judge print FAIL, as they did on the Armadillo-X2; the verdicts are recorded as printed, not rewritten to BLOCKED.
  Nothing was forced (no profile, no smaller scene). The cause is the one-primary-plane LCDIF of this SoC (observed
  2026-12-24 on the [probe page](observed/imx8mn-probe-2026-12-24.md); the driver side is read from source on
  [`observed/imx8mn-mxsfb-source.md`](observed/imx8mn-mxsfb-source.md)).
- **A5 had modes to switch.** Unlike the Verdin AM62P (one mode, A5 BLOCKED), this connector lists 14 modes, so A5
  is not BLOCKED by the runner; it fails on the same two-layer scene before its first commit. Whether a one-layer
  modeset would pass is not measured.
- **Why picture is NOT-RUN, not FAIL.** No row committed, so no hold started and the marker hook fired only around
  failed runs (`marks.log`: each hold-start / hold-end pair is under 15 ms apart). `--capture kvm` without pictures
  gives picture FAIL `no pictures.log` (`judge-capture-kvm.txt`, same verdict lines otherwise, judge exit 1); that
  would blame the display for a picture no hold ever asked for. The recorded run is the `--capture none` one, whose
  fixed reason text says "no capture path on this board", which is wrong for this board: the KVM is attached and was
  live (next section). — observed 2026-12-24.
- **Not a regression of the sink or the engine.** Nothing committed, so no claim about commits, latching, release or
  fences on this board follows. — observed 2026-12-24.

## KVM picture (live check)

The NanoKVM gave 1920x1080 frames throughout. Its picture lagged the board and then caught up (host UTC times of the
captures, Weston's panel clock in the frame):

| Host time (UTC) | Frame | File | Tag |
| --- | --- | --- | --- |
| 14:38:41 | Weston desktop, panel clock "12:09 PM" while the board read 14:38 UTC (time zone `Universal`) | `kvm-1-before-stop-143841.jpg` | observed 2026-12-24 |
| 14:38:57 | Weston desktop, clock "12:21 PM" (not kept) | — | observed 2026-12-24 |
| 14:40:21 | Weston desktop, clock "02:38 PM", although Weston had stopped at 14:38:53 | `kvm-2-after-stop-144021.jpg` | observed 2026-12-24 |
| 14:41:25 | black (Weston stopped, no client on the CRTC) | `kvm-3-weston-stopped-144125.jpg` | observed 2026-12-24 |
| 14:42:50, 14:43:37 | black, after the restore at 14:42:48 (not kept) | — | observed 2026-12-24 |
| 14:44:08 | Weston desktop, clock "02:42 PM" (Weston restarted 14:42:47) | `kvm-4-after-restore-144408.jpg` | observed 2026-12-24 |

- The KVM showed live content: the picture changed from desktop to black after Weston stopped and back to the desktop
  after the restore, with a clock that matches the restart minute. — observed 2026-12-24.
- It also delivered stale frames: two frames 16 s apart show panel clocks 12 minutes apart, both about 2.5 h behind
  the board, and the stop showed up 1.5 to 2.5 min late, the restore 1 to 1.5 min late. This is the KVM capture lag
  noted in [`board-regression.md`](board-regression.md) §4. Its cause is not measured; that it lies in the capture
  path and not the board's output is inferred (debugfs showed the expected framebuffer on plane 33 after the restore).
- No harness scene was ever on screen (no commit), so no picture was judged against an EXPECT. The picture leg is
  NOT-RUN for every row, for the reason above.

## Compare against the baseline

```
$ sh scripts/board-regression.sh compare docs/board-regression/imx8m-nano-evk-2026-12-24/summary.txt docs/board-regression/imx8m-nano-evk-2026-12-24.baseline
SAME: the summary matches the baseline
```

Observed 2026-12-24 (`compare.txt`). This is the board's first baseline
([`imx8m-nano-evk-2026-12-24.baseline`](board-regression/imx8m-nano-evk-2026-12-24.baseline)); it records the known
FAIL and NOT-RUN legs with their reasons.

## State after

`weston.service` active, `card1-HDMI-A-1` `connected` / `enabled`, kernel unchanged, no harness process, no DRM
line in the kernel log after boot (`board-after.txt`; the raw dmesg tail is not kept because it carries a device
identifier). The board's `/tmp` was cleaned of every file this session put there; `ls -a /tmp` afterwards lists only
the system entries. — observed 2026-12-24.

## Files

[`board-regression/imx8m-nano-evk-2026-12-24/`](board-regression/imx8m-nano-evk-2026-12-24/): `summary.txt`,
`judge.txt`, `judge-capture-kvm.txt`, `compare.txt`, `runner.txt`, `marks.log`, `guard-stop.txt`,
`guard-restore.txt`, `board-after.txt`, `binaries.sha256`, the per-row tree `scenarios/A1`…`A6` (`result.txt`,
harness logs, traces, trace-check output) and four KVM pictures. Baseline:
[`imx8m-nano-evk-2026-12-24.baseline`](board-regression/imx8m-nano-evk-2026-12-24.baseline). No `bundle` was made:
`board-regression.sh bundle --soc` has no `imx8mn` value (inferred from its usage line).

## Open

What blocks A1-A6 on this board is the one-plane CRTC, as on the Armadillo-X2. Next steps are a one-plane row set (or
the pre-composition mode of plan #487) or a plan-level decision that the board stays at "FAIL on the plane limit"
(inferred). The fence scenarios F1-F5 and the Q7 kill test were not run (outside this item); fence-caps shows
`IN_FENCE_FD` on plane 33 and `OUT_FENCE_PTR` on CRTC 35 (observed 2026-12-24).
