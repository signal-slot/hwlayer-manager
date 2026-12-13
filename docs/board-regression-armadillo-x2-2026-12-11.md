# Board regression run: Armadillo-X2 (i.MX8M Plus, LCDIFv3), no HDMI sink detected, observed 2026-12-11

This is the first X-05 board regression run on the Atmark Techno Armadillo-X2. It was
made with [`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and
pass rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows
A1-A6 of [`board-scenarios.md`](board-scenarios.md). The run used
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board, and the
wrapper judged the fetched result on the host.

**Every row FAILs, for one reason: the board had no connected output.** HDMI-A-1 was
`disconnected` with an empty EDID and no modes, and LVDS-1 is forced off on the kernel
command line, so the harness stopped every run before its first commit. The KVM gave no
frame. This is the state the 2026-12-08 X2 scenario session found, not a driver or engine
result. The baseline records these FAILs with this reason; they are not edited away.

## Portability evidence only

This run is SoW §5.3 contrasting-design and portability evidence (SoW §10: hardware
integration scenarios, structured traces and camera verification).
These runs never count toward M1, M2 or M3. M1 is the i.MX95 Linux run, M2 the i.MX95 Zephyr comparison and M3
the AM62P run. No row of this page satisfies an acceptance condition of those milestones,
and none should be cited as doing so.

Tags: **observed 2026-12-11** (seen in this run; board `date -u`), **observed
2026-12-08 / 2026-11-28** (quoted from the named earlier page), **read from source**
(file named), **inferred** (a conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `4961506` (`4961506a92ae`, tip of `main` that this item started from; `board-regression.sh bundle` accepts `--soc imx8mp` there) | observed 2026-12-11 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 1640960 bytes; `file` printed "ELF 64-bit LSB executable, ARM aarch64 ... statically linked". The copy on the board had the same sha256 | observed 2026-12-11 |
| Board | `Atmark-Techno Armadillo-X2 Board` (`/proc/device-tree/model`), Armadillo Base OS (Alpine, OpenRC, busybox) | observed 2026-12-11 |
| Kernel | `6.12.105-0-at` (`uname -r` on the board), the same as on 2026-12-08 | observed 2026-12-11 |
| DRM device | `/dev/dri/card1`, chosen through the by-path link `platform-display-subsystem-card`, driver `imx-drm` (harness `session ... driver=imx-drm profile=imx8mp`); `card0` is the GPU (`vivante`) | observed 2026-12-11 |
| Output | none connected. `card1-HDMI-A-1` `disconnected disabled`, EDID 0 bytes, no modes; `card1-LVDS-1` `disconnected disabled` (`video=LVDS-1:d` on the command line). The boot log had `[drm] Cannot find any crtc or sizes` three times. The connector was not forced on: that is a DRM state change outside this item | observed 2026-12-11 |
| Planes | not measured in this run (the harness stopped before planning). Recorded on 2026-11-28: one primary per CRTC, plane 35 on CRTC 37, no overlay, no scaling, primary only full-screen at (0,0) ([`imx8mp-x2-board.md`](imx8mp-x2-board.md)) | observed 2026-11-28 |
| User | root over ssh (the board has no sudo) | observed 2026-12-11 |
| Capture | the leased NanoKVM on HDMI. All three screenshot calls (before the run, during the run, after the restore) returned the error `failed to capture screenshot`. The run was judged with `--capture none` | observed 2026-12-11 |
| Board time of the run | 21:27:23 (guard stop) to 21:28:51 UTC (work directory removed); the board had been up 18 minutes, same boot id before and after | observed 2026-12-11 |
| Board files | harness, `board-scenarios.sh` and `display-guard.sh` were copied to one `mktemp -d` directory under `/tmp`. `scripts/x2-board-cleanup.sh` removed its 46 files (`removed 46, missing 0`), then the directories were removed with `rmdir`. Afterwards `/tmp` held exactly the entries listed before the run, including the kept `yakogl-kexec` directory, which was not touched ([`board-after.txt`](board-regression/armadillo-x2-2026-12-11/board-after.txt)) | observed 2026-12-11 |

No package was installed and no module was loaded. The board was not rebooted, and no
boot-chain, U-Boot environment or kernel command-line change was made. No DRM, udev or
seat configuration was changed, on the board or on any farm node, and vkms was not
loaded. — observed 2026-12-11 (the commands of this run, listed under "Method").

## Display state before and after

The board runs OpenRC and has no `systemctl`, no display manager and no compositor
(the default runlevel lists no display service). `display-guard.sh` detects units with
`systemctl is-active`, so it found nothing to stop and had nothing to restore. Verbatim,
observed 2026-12-11
([`display-stop.txt`](board-regression/armadillo-x2-2026-12-11/display-stop.txt),
[`display-restore.txt`](board-regression/armadillo-x2-2026-12-11/display-restore.txt)):

```
DISPLAY-GUARD none
stop exit 0
state file bytes: 0
```

```
DISPLAY-GUARD none
restore exit 0
after: display-manager sh: systemctl: not found
...
openrc display services: none listed
card1-HDMI-A-1 disconnected disabled
card1-LVDS-1 disconnected disabled
dri holders: 0
dmesg lines: 426
```

The display-guard restore verdict is **`DISPLAY-GUARD none`, `restore exit 0`**: no unit
was stopped, so there is no `DISPLAY-GUARD restored <unit> active` line, and
`systemctl is-active` cannot be asked on this board (`systemctl: not found`). The
confirmation that the display state is back is the state comparison below. — observed
2026-12-11.

**State as found compared with the state after the run.** Before and after: no display
service in OpenRC, both connectors `disconnected disabled`, no process holding
`/dev/dri/*`, no `drm-harness` process after the run (a separate `pgrep drm-harness |
wc -l` printed 0; the `pgrep -c` in `display-restore.txt` failed with busybox's usage
text, kept as recorded), 426 dmesg lines, the same boot id,
and `/tmp` with the same entries. The display state after the run matches the state as
found. — observed 2026-12-11.

## Method

Read from source: `scripts/board-regression-README.md`, `scripts/board-scenarios.sh`,
`scripts/display-guard-README.md`, [`imx8mp-x2-scenarios-runbook.md`](imx8mp-x2-scenarios-runbook.md).
The commands, with the ssh destination written as `<board>` and the board work directory
as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'ls -a /tmp'                         # before
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'           # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/
ssh <board> -- 'systemctl is-active ...; sh $W/display-guard.sh detect; sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- 'DEV=$(readlink -f /dev/dri/by-path/platform-display-subsystem-card);
    sh $W/board-scenarios.sh --device $DEV --profile imx8mp --rows A1,A2,A3,A4,A5,A6 \
    --hold 30 --seconds 25 --trace --out $W/scen $W/drm-harness'
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scen RUNDIR/scenarios
X2_SSH='ssh <board> --' scripts/x2-board-cleanup.sh -f MANIFEST   # every file under $W
ssh <board> -- 'rmdir <the directories of $W>; ls -a /tmp'
# host: every fetched file through scripts/redact-board-log.sh (no line changed)
sh scripts/board-regression.sh judge RUNDIR --board armadillo-x2 --commit 4961506 --date 2026-12-11 \
    --source board --capture none --evidence EV --out summary.txt
BOARD_RUN_BUNDLE_DATE=2026-12-11 sh scripts/board-regression.sh bundle RUNDIR --soc imx8mp \
    --name regression-imx8mp --hostname <name> --out docs/board-regression/armadillo-x2-2026-12-11/
sh scripts/board-regression.sh compare summary.txt docs/board-regression/armadillo-x2-2026-12-11.baseline
```

- **Holds:** A2 `--hold 30` (1800 frames asked); every other hold `--seconds 25`. No (observed 2026-12-11)
  hold started: every run ended before its first commit. — observed 2026-12-11.
- **Pictures.** The plan was to take the pictures through the KVM from the host at the
  board's markers, with the KVM timing of [`board-regression.md`](board-regression.md)
  §3. No marker came (no `hold-start`), and the KVM had no frame, so no picture was taken
  and no `pictures.log` was written. `--width`/`--height` were not given: no mode was
  used. — observed 2026-12-11.
- **Picture leg.** `--capture none`, so the wrapper sets every picture leg to `NOT-RUN`
  with its fixed reason "no capture path on this board". On this board the KVM is
  attached; the accurate reason is **KVM attached, no frame (`failed to capture
  screenshot`)**. — read from source (`scripts/board-regression-README.md`) and observed
  2026-12-11.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/armadillo-x2-2026-12-11/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | FAIL: master `VERDICT two-planes FAIL no connected output`; kernel-lease `VERDICT two-planes FAIL open /dev/dri/card1: no connected connector`; no commit, no lease record, observed 2026-12-11 | NOT-RUN: KVM attached, no frame (`failed to capture screenshot`), judged with `--capture none`, observed 2026-12-11 | FAIL: both traces hold only the header line (no validate/commit/latched), observed 2026-12-11 | FAIL (observed 2026-12-11) |
| A2 steady-state | FAIL: `VERDICT rotate FAIL no connected output`, no `rotate_result`, observed 2026-12-11 | NOT-RUN: KVM attached, no frame, observed 2026-12-11 | FAIL: the runner's count comparison has no harness record to match (`latched=0 but the harness's records say` with an empty value); trace 1 line, observed 2026-12-11 | FAIL (observed 2026-12-11) |
| A3 stop-restart | FAIL: `TERM: no commit before the signal (polled 10s)`, the same for KILL; both restarts `VERDICT two-planes FAIL no connected output`, observed 2026-12-11 | NOT-RUN: KVM attached, no frame, observed 2026-12-11 | FAIL: TERM.trace has only the header; no trace-check was run on TERM and KILL (the runner skips it without a commit), observed 2026-12-11 | FAIL (observed 2026-12-11) |
| A4 lease-loss | FAIL: `VERDICT revoke FAIL open /dev/dri/card1: no connected connector`, no lease made, no `revoke_result`, observed 2026-12-11 | NOT-RUN: KVM attached, no frame, observed 2026-12-11 | FAIL: `device_lost=0 but the harness's records say` (empty), trace 1 line, observed 2026-12-11 | FAIL (observed 2026-12-11) |
| A5 modeset | FAIL: `VERDICT modeset FAIL no connected output`, no connector or mode list read, observed 2026-12-11 | NOT-RUN: KVM attached, no frame, observed 2026-12-11 | FAIL: trace has only the header, observed 2026-12-11 | FAIL (observed 2026-12-11) |
| A6 display-recovery | FAIL: `VERDICT recovery FAIL no connected output`, no loss induced, no `recovery_result`, observed 2026-12-11 | NOT-RUN: KVM attached, no frame, observed 2026-12-11 | FAIL: trace has only the header, observed 2026-12-11 | FAIL (observed 2026-12-11) |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-11:

```
ROW A1 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A2 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A3 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A4 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A5 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
ROW A6 log=FAIL picture=NOT-RUN trace=FAIL row=FAIL
judge exit 1
```

The runner summary, verbatim
([`runner.txt`](board-regression/armadillo-x2-2026-12-11/runner.txt)), observed 2026-12-11:

```
A1 startup FAIL host_start=2026-12-11T21:27:28Z host_end=2026-12-11T21:27:28Z host_seconds=0
A2 steady-state FAIL host_start=2026-12-11T21:27:28Z host_end=2026-12-11T21:27:28Z host_seconds=0
A3 stop-restart FAIL host_start=2026-12-11T21:27:28Z host_end=2026-12-11T21:27:28Z host_seconds=0
A4 lease-loss FAIL host_start=2026-12-11T21:27:28Z host_end=2026-12-11T21:27:28Z host_seconds=0
A5 modeset FAIL host_start=2026-12-11T21:27:28Z host_end=2026-12-11T21:27:28Z host_seconds=0
A6 display-recovery FAIL host_start=2026-12-11T21:27:28Z host_end=2026-12-11T21:27:28Z host_seconds=0
runner exit status: 1
```

### What the LCDIF limits would do (not measured here)

With a sink, the one-primary LCDIF CRTC cannot hold the harness's two-plane scenes as
two planes (one primary per CRTC, no overlay, no scaling, primary only full-screen at
(0,0): observed 2026-11-28 in [`imx8mp-x2-board.md`](imx8mp-x2-board.md); the code path
in [`imx8mp-lcdif-source.md`](imx8mp-lcdif-source.md), read from source). Rows A1-A4 and
A6 might then end BLOCKED or FAIL on that limit, and A5 might run (15 HDMI modes on
2026-11-28). This run stopped earlier, at "no connected output", so no row is BLOCKED for
a plane limit in this baseline. — inferred; not measured.

### Compare against the baseline

[`armadillo-x2-2026-12-11.baseline`](board-regression/armadillo-x2-2026-12-11.baseline)
is the first X2 baseline. It is this run's summary, with the known not-PASS legs and
their reasons as `#` lines. Verbatim, observed 2026-12-11:

```
$ sh scripts/board-regression.sh compare docs/board-regression/armadillo-x2-2026-12-11/summary.txt docs/board-regression/armadillo-x2-2026-12-11.baseline
SAME: the summary matches the baseline
compare exit 0
```

Known not-PASS legs in the baseline:

- **Log FAIL and trace FAIL, A1-A6:** no connected output (HDMI-A-1 disconnected, empty
  EDID; LVDS-1 forced off), so no run committed. — observed 2026-12-11.
- **Picture NOT-RUN, A1-A6:** the KVM returned `failed to capture screenshot`; judged
  with `--capture none`. — observed 2026-12-11. With no HDMI signal there is no frame to
  capture. — inferred.

A run with an HDMI sink detected will differ in every row and needs a new dated baseline;
this one stays as the record of this run.

## Comparison with the earlier X2 scenario page

The earlier page is [`imx8mp-x2-board-scenarios.md`](imx8mp-x2-board-scenarios.md)
(session of 2026-12-08, `--profile imx8mp --hold 1 --seconds 1`, without `--trace` and
without the wrapper).

| Row | 2026-12-08 (observed 2026-12-08) | 2026-12-11 at `4961506` (observed 2026-12-11) | Difference |
| --- | --- | --- | --- |
| row A1 | not runnable: master `FAIL no connected output`, kernel-lease `FAIL open /dev/dri/card1: no connected connector` | FAIL, the same two VERDICT lines | none; this run adds the trace leg (header only) |
| row A2 | not runnable: `VERDICT rotate FAIL no connected output` | FAIL, the same | none |
| row A3 | not runnable: no commit before either signal (polled 5 s), both restarts `FAIL no connected output` | FAIL, the same (polled 10 s, the default `--stop-wait`) | poll time only |
| row A4 | not runnable: `VERDICT revoke FAIL open /dev/dri/card1: no connected connector` | FAIL, the same | none |
| row A5 | not runnable: `VERDICT modeset FAIL no connected output` | FAIL, the same | none |
| row A6 | not runnable: `VERDICT recovery FAIL no connected output` | FAIL, the same | none |

The connector state (HDMI-A-1 disconnected, empty EDID, `Cannot find any crtc or sizes`
at boot), the KVM error (`failed to capture screenshot`) and the kernel
(`6.12.105-0-at`) are the same on both dates. — observed 2026-12-08 and 2026-12-11. That
page calls the rows "not runnable"; under the pass rule of this wrapper a row that ran
and stopped is `FAIL`, which is what the baseline records. Neither date is a driver
result.

## Result directory

[`board-regression/armadillo-x2-2026-12-11/`](board-regression/armadillo-x2-2026-12-11/) holds:

- for each row, `result.txt`, the harness logs, the traces, and the `*.trace-check` and
  `*.trace-check.err` files the runner wrote;
- `summary.txt` (the wrapper's summary);
- `runner.txt` (the runner's stdout and exit status);
- `display-stop.txt` and `display-restore.txt`;
- `board-after.txt` (`/tmp` after cleanup);
- the bundle
  [`scenarios-2026-12-11-regression-imx8mp.txt`](board-regression/armadillo-x2-2026-12-11/scenarios-2026-12-11-regression-imx8mp.txt),
  made by `board-regression.sh bundle --soc imx8mp`, with every row's `result.txt`,
  kernel `6.12.105-0-at` and a relative command line.

Every file was passed through `scripts/redact-board-log.sh`, which changed no line.
`sh scripts/check-no-board-secrets.sh -- <every file of the directory>` printed
`check-no-board-secrets: clean (files)`. The bundle step ran its own secrets check and
passed. All files are small (the run committed nothing), so none was omitted.
— observed 2026-12-11.

## Defects and gaps seen (described, not fixed)

- **No HDMI sink detected on the X2, for the second session running.** The lease notes
  say Linux drove 1920x1080 on the NanoKVM after 2026-11-06, but on 2026-12-08 and
  2026-12-11 HDMI-A-1 was disconnected at boot with an empty EDID. Whether the cable,
  the KVM's HDMI input or the hotplug/DDC path is at fault is not measured. Until a
  person checks the HDMI link, every X2 regression run gives this baseline.
  — observed 2026-12-11.
- **`display-guard.sh` needs `systemctl`; the X2 runs OpenRC.** On this board it prints
  `DISPLAY-GUARD none` because `systemctl is-active` fails, not because it checked
  OpenRC. Harmless here (no display service exists), but the guard cannot see an OpenRC
  display service. — observed 2026-12-11; read from source (`scripts/display-guard.sh`).
- **The wrapper's `--capture none` reason is fixed text** ("no capture path on this
  board"), which is wrong for a board whose KVM is attached but gave no frame.
  — observed 2026-12-11.
- **Trace-leg reasons with an empty value.** For rows that never reached a harness
  record, the runner writes `failed: trace: latched=0 but the harness's records say `
  with nothing after it, and the wrapper quotes it. The row is FAIL either way.
  — observed 2026-12-11.
