# Board regression run: reTerminal (CM4, BCM2711, vc4), HDMI-A-1, no capture, observed 2026-12-11

This is the first X-05 board regression run on the Seeed reTerminal (Raspberry Pi
Compute Module 4, BCM2711). It was made with
[`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and pass
rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on
rows A1-A6 of [`board-scenarios.md`](board-scenarios.md). The run used
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board, and the
wrapper judged the fetched result on the host. The page follows the layout of the
Raspberry Pi 4 page [`board-regression-rpi4-2026-12-08.md`](board-regression-rpi4-2026-12-08.md)
(same SoC).

## Portability evidence only

This run is portability evidence (SoW §5.4: the HVS backend is a portability
target; SoW §10: hardware integration scenarios, structured traces and camera
verification). It never counts toward M1, M2 or M3. M1 is the i.MX95 Linux run
(plan #453), M2 the i.MX95 Zephyr comparison and M3 the AM62P run. No row of this
page satisfies an acceptance condition of those milestones, and none should be
cited as doing so.

Tags: **observed 2026-12-11** (seen in this run; board `date -u`), **observed
2026-12-08 / 2026-11-28** (quoted from the named earlier page), **read from
source** (file named), **inferred** (a conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `73af7b2` (`73af7b213c66`, tip of `main` that this item started from; the working tree was clean) | observed 2026-12-11 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 1640960 bytes, sha256 `32afad1dd0f45bb3be156da9c8328fe8a51064a0a6ce5fe33105077bd945e4b6`. `file(1)` reported "ELF 64-bit LSB executable, ARM aarch64, ... statically linked, not stripped" | observed 2026-12-11 |
| Board | Raspberry Pi Compute Module 4 Rev 1.0 (`/proc/device-tree/model`), in a Seeed reTerminal | observed 2026-12-11 |
| Kernel | `6.12.47+rpt-rpi-v8` (`uname -r` on the board), the same as on 2026-11-28 ([`platform-capabilities.md`](platform-capabilities.md), BCM2711 section) | observed 2026-12-11 |
| DRM device | `/dev/dri/card0`, driver `vc4` (harness `session ... driver=vc4`); `card1` is `v3d` | observed 2026-12-11 |
| Output | `--connector HDMI-A-1` (connector 33), CRTC 102, 1920x1080, `refresh_mhz=60000`, `clock_khz=148500`; the sink is the NanoKVM (20 modes listed). `DSI-1` (720x1280, CRTC 90) was connected too and not selected. HDMI-A-1 was chosen because it is the output the KVM captures and because DSI-1 offers one mode (A5 would be BLOCKED there, observed 2026-12-08 on the page below) | observed 2026-12-11 |
| Planes | The kernel lease holds primary 91 and overlays 127-292 (step 11), 17 planes; the engine uses 16 (`leased_not_seen=292`, `objects=19`). Every two-planes, rotate, revoke, modeset and recovery run used planes 91 (bottom) and 127 (top) | observed 2026-12-11 |
| User | the board's ordinary user through the `video` group; `sudo` was used only to read `dmesg` | observed 2026-12-11 |
| Capture | **none, after the KVM failed.** The KVM that captures HDMI-A-1 was leased for this run, but its MCP server failed to connect for the whole session: `kvm_kvm-reterminal (502): "Error POSTing to endpoint: { kind : internal , message : NanoKVM kvm-reterminal request failed: over HTTPS: error sending request: client error (Connect): tcp connect error: Connection refused (os err…"` (the text was cut there by the tool). Its host name did not resolve from the task machine (`curl: (6) Could not resolve host`), so no other route was open. No `--hook` was given and no `pictures.log` was written | observed 2026-12-11 |
| Serial console | not leased, not used: ssh worked throughout | observed 2026-12-11 |
| Board time of the run | 21:02:23 (guard stop) to 21:08:24 UTC (work directory removed). `display-stop.txt` prints the board's local time (JST, 06:02:23), because `date` was run without `-u` there | observed 2026-12-11 |
| Board files | harness, `board-scenarios.sh` and `display-guard.sh` were copied to one `mktemp -d` directory under `/tmp` and removed at the end. Afterwards `/tmp` held exactly the 9 entries (besides `.` and `..`) listed before the run ([`board-after.txt`](board-regression/reterminal-2026-12-11/board-after.txt)) | observed 2026-12-11 |

No package was installed and no module was loaded. The board was not rebooted.
No DRM, udev, seat or boot configuration was changed, on the board or on any farm
node, and vkms was not loaded. — observed 2026-12-11 (the commands of this run,
listed under "Method").

## Display state before and after

The board runs no display manager or compositor; the Slint launcher unit is
inactive (and is not in `display-guard.sh`'s candidate list, read from source
`scripts/display-guard-README.md`, so it was checked by hand). `display-guard.sh`
found nothing to stop and had nothing to restore. Verbatim, observed 2026-12-11
([`display-stop.txt`](board-regression/reterminal-2026-12-11/display-stop.txt),
[`display-restore.txt`](board-regression/reterminal-2026-12-11/display-restore.txt)):

```
Sat 12 Dec 06:02:23 JST 2026
before: display-manager inactive
before: lightdm inactive
before: gdm inactive
before: sddm inactive
before: greetd inactive
before: weston inactive
before: slint-launcher inactive
DISPLAY-GUARD none
stop exit 0
state file bytes: 0
```

```
Fri 11 Dec 21:08:07 UTC 2026
DISPLAY-GUARD none
restore exit 0
after: display-manager inactive
after: lightdm inactive
after: gdm inactive
after: sddm inactive
after: greetd inactive
after: weston inactive
after: slint-launcher inactive
getty<at>tty1 active
HDMI-A-1 connected
DSI-1 connected
harness processes: 0
compositor processes: 0
dmesg lines: 695
```

The display-guard restore verdict is **`DISPLAY-GUARD none`, `restore exit 0`**.
No unit was active, so none was stopped and there is no `DISPLAY-GUARD restored
<unit> active` line to show: every stopped unit (none) is active again.
The block above quotes the file verbatim except for one line: the getty of virtual
console 1 is written `getty<at>tty1` here, because the page checker reads any
name-at-instance form as a user-at-host form. In `display-restore.txt` it is the
plain systemd unit name. `redact-board-log.sh` left that line as it is (the
2026-12-08 RPi4 page saw it redacted; the script now keeps virtual-console
instances, read from source, header of `scripts/redact-board-log.sh`). —
observed 2026-12-11.

**State as found compared with the state after the run.** Before the run, the seven
units above were `inactive`, `pgrep` matched no weston, labwc, wayfire, Xorg, sway,
cage, slint or drm-harness process, `HDMI-A-1` and `DSI-1` were `connected`, dmesg had
652 lines, and `/tmp` held 9 entries besides `.` and `..`. After the run the units,
processes, connectors and `/tmp` were the same. dmesg had 695 lines: the 43 new
lines are the one kernel WARNING during A5 (see "Defects seen"). — observed
2026-12-11.

## Method

Read from source: `scripts/board-regression-README.md`,
`scripts/board-scenarios.sh`, `scripts/display-guard-README.md`. The holds are
those of the 2026-12-08 RPi4 run. The commands, with the ssh destination written as
`<board>` and the board work directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'ls -a /tmp; mktemp -d /tmp/rg.XXXXXX'   # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/
ssh <board> -- 'sh $W/display-guard.sh detect'     # printed nothing, exit 0
ssh <board> -- 'systemctl is-active ...; sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- 'sh $W/board-scenarios.sh --device /dev/dri/card0 --connector HDMI-A-1 \
    --rows A1,A2,A3,A4,A5,A6 --hold 30 --seconds 25 --trace --out $W/scen $W/drm-harness'
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scen RUNDIR/scenarios;  ssh <board> -- 'uname -r' > RUNDIR/kernel
ssh <board> -- 'rm -rf $W; date -u; ls -a /tmp'
# host: every fetched file through scripts/redact-board-log.sh (no file changed)
sh scripts/board-regression.sh judge RUNDIR --board reterminal --commit 73af7b2 --date 2026-12-11 \
    --source board --capture none --width 1920 --height 1080 --evidence EV --out summary.txt
mkdir -p docs/board-regression/reterminal-2026-12-11
BOARD_RUN_BUNDLE_DATE=2026-12-11 sh scripts/board-regression.sh bundle RUNDIR --soc bcm2711 \
    --name regression-bcm2711 --hostname <name> --out docs/board-regression/reterminal-2026-12-11
sh scripts/board-regression.sh compare docs/board-regression/reterminal-2026-12-11/summary.txt \
    docs/board-regression/reterminal-2026-12-11.baseline
```

- **Holds** (from the runner's output, observed 2026-12-11): A2 `--hold 30` (1800
  frames); every other hold `--seconds 25`. With working KVM capture the method's
  timing note (two shots, judge the second, about 50 s into a hold of 60 s or more;
  [`board-regression.md`](board-regression.md) §3) would have asked for 60 s holds.
  Once the KVM had failed, the shorter holds of the RPi4 run were used.
- **Picture leg.** `--capture none`, so the wrapper sets every picture leg to
  `NOT-RUN` with its fixed reason "no capture path on this board". On this page that
  leg is recorded as **not available (the KVM's MCP server failed to connect)**:
  the board does have a capture path, but it could not be used in this session.
  Under the pass rule of [`board-regression.md`](board-regression.md), a row is
  PASS only if log, picture and trace all pass, and a missing leg does not pass.
  All six rows are therefore `NOT-RUN` and not `PASS`, although their log and trace
  legs pass. — read from source (`scripts/board-regression-README.md`) and observed
  2026-12-11.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/reterminal-2026-12-11/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 91,127 (bottom,top)`, 1 commit / 1 latched, observed 2026-12-11 | NOT-RUN: not available (KVM MCP failed to connect), observed 2026-12-11 | PASS: 2 trace files ok, validate/commit/latched seen (5 lines each), observed 2026-12-11 | NOT-RUN (observed 2026-12-11) |
| A2 steady-state | PASS: 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-11 | NOT-RUN: not available (KVM MCP failed to connect), observed 2026-12-11 | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-11 | NOT-RUN (observed 2026-12-11) |
| A3 stop-restart | PASS: TERM exit 0 (`stopped by SIGTERM or SIGINT during the hold, buffers released`), KILL exit 137, each after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-11 | NOT-RUN: not available (KVM MCP failed to connect), observed 2026-12-11 | PASS: 4 trace files ok (KILL's needs shape only); all four have 5 lines, commit 1 latched 1, observed 2026-12-11 | NOT-RUN (observed 2026-12-11) |
| A4 lease-loss | PASS: 60 frames on planes 91,127, then revoked; `first_attempt=Err(Backend(DeviceLost))` after 6808 us, DeviceLost once, buffers 3,6 released, `still_busy=-`, observed 2026-12-11 | NOT-RUN: not available (KVM MCP failed to connect), observed 2026-12-11 | PASS: 1 trace file, 365 lines, commit 60 latched 60 released 120 device_lost 1, observed 2026-12-11 | NOT-RUN (observed 2026-12-11) |
| A5 modeset | PASS: 20 modes listed; `1920x1080@60 -> 1920x1080@50`, 61 commits latched before, 1251 after the switch, `1920x1080@60` restored; one kernel WARNING in `__vc4_hvs_stop_channel` during the row (not judged by any leg), observed 2026-12-11 | NOT-RUN: not available (KVM MCP failed to connect), observed 2026-12-11 | PASS: 1 trace file, 7869 lines, commit 1312 latched 1312 released 2620, observed 2026-12-11 | NOT-RUN (observed 2026-12-11) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=1501`, `crtc_active_end=true`, observed 2026-12-11 | NOT-RUN: not available (KVM MCP failed to connect), observed 2026-12-11 | PASS: 1 trace file, 18014 lines, commit 3003 (ok 3002, err 1), latched 3002, released 6000, observed 2026-12-11 | NOT-RUN (observed 2026-12-11) |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-11:

```
ROW A1 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A2 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A3 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A4 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A5 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A6 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
judge exit 3
```

Exit 3 means "no FAIL, but a row BLOCKED or NOT-RUN" (read from source,
`scripts/board-regression-README.md`). No row FAILed. The `WHY` lines for each
picture leg say `no capture path on this board`, the wrapper's fixed text for
`--capture none`.

The runner summary, verbatim
([`runner.txt`](board-regression/reterminal-2026-12-11/runner.txt)), observed 2026-12-11:

```
A1 startup PASS host_start=2026-12-11T21:02:27Z host_end=2026-12-11T21:03:17Z host_seconds=50
A2 steady-state PASS host_start=2026-12-11T21:03:17Z host_end=2026-12-11T21:03:47Z host_seconds=30
A3 stop-restart PASS host_start=2026-12-11T21:03:47Z host_end=2026-12-11T21:06:18Z host_seconds=151
A4 lease-loss PASS host_start=2026-12-11T21:06:18Z host_end=2026-12-11T21:06:45Z host_seconds=27
A5 modeset PASS host_start=2026-12-11T21:06:45Z host_end=2026-12-11T21:07:11Z host_seconds=26
A6 display-recovery PASS host_start=2026-12-11T21:07:11Z host_end=2026-12-11T21:08:02Z host_seconds=51
runner exit status: 0
```

### Compare against the baseline

[`reterminal-2026-12-11.baseline`](board-regression/reterminal-2026-12-11.baseline)
is the first reTerminal baseline. It is this run's summary, with the known
not-PASS legs and their reasons as `#` lines. Verbatim, observed 2026-12-11:

```
$ sh scripts/board-regression.sh compare docs/board-regression/reterminal-2026-12-11/summary.txt docs/board-regression/reterminal-2026-12-11.baseline
SAME: the summary matches the baseline
compare exit 0
```

Known not-PASS legs and notes in the baseline:

- **Picture NOT-RUN, A1-A6:** not available, because the KVM's MCP server failed
  to connect (error above). A run with working KVM capture changes these legs and
  needs a new baseline. — observed 2026-12-11.
- **No FAIL** in this run. — observed 2026-12-11.
- **A6 passes the log leg, but `still_busy=5,6`.** The row judges buffer release
  by `not_released` (commit `5c8ccd6`, read from source
  `scripts/board-scenarios.sh`), so it passes. The engine still leaves the two
  on-screen buffers `Scanning` after the master loss, the behaviour plan #454 is
  about. — observed 2026-12-11. The baseline records it as a comment, not as a
  FAIL; the baseline does not overrule the wrapper.
- **A5 passes with a kernel WARNING** in dmesg (see "Defects seen"). No leg reads
  dmesg, so it is a comment in the baseline. — observed 2026-12-11.

## Comparison with earlier CM4 runs

The earlier scenario runs on this board are on
[`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md),
section "Board: reTerminal" (no wrapper, no capture, written from run reports).
Those ran A1-A4 and A6 on DSI-1 (planes 79 and 127) and A5 on HDMI-A-1; this run
ran every row on HDMI-A-1 (planes 91 and 127).

| Row | Current-tip run at `d89dc3ce`, holds 10 s (observed 2026-12-08) | This run at `73af7b2`, holds 25 s / A2 30 s (observed 2026-12-11) | Difference |
| --- | --- | --- | --- |
| row A1 | PASS, DSI-1, master and kernel-lease commit 1 latched 1 | log/trace PASS, HDMI-A-1, the same counts | connector only |
| row A2 | PASS, 600 frames, released 1198, 0 dropped | log/trace PASS, 1800 frames, released 3598, 0 dropped | frame count follows `--hold` (10 s vs 30 s) (observed 2026-12-08 and 2026-12-11) |
| row A3 | PASS, each run commit 1 latched 1 | log/trace PASS, the same | none |
| row A4 | PASS, commit 60 latched 60 released 120 device_lost 1 | log/trace PASS, the same counts; DeviceLost after 6808 us | none in the counts; the 2026-12-08 page gives no DeviceLost time to compare |
| row A5 | PASS on HDMI-A-1 in a second invocation, 1920x1080@60 to @50, 61 before / 501 after | log/trace PASS in the same invocation, 61 before / 1251 after, restored | after-switch count follows `--seconds`; first run of A5 in the same invocation as the other rows on this board |
| row A6 | PASS, commit 1198 (err 1), a new run latched 599 | log/trace PASS, commit 3003 (err 1), a new run latched 1501, `still_busy=5,6` | counts follow the hold; the engine state after the loss is the same as on the RPi4 (observed 2026-12-08) |

No log or trace verdict differs from the 2026-12-08 current-tip runs. The picture
leg was taken in neither. The earlier A4 FAIL of the 05:46Z run on 2026-12-08 (the
harness regression fixed in `70eb9fd8`, as recorded on that page) did not return.
— observed 2026-12-11 compared with observed 2026-12-08.

The 2026-11-28 BCM2711 records in [`platform-capabilities.md`](platform-capabilities.md)
put the two-plane harness on DSI-1 on planes 79 and 127, and the HDMI CRTC with
primary 91 and 16 overlays 127 to 292 (observed 2026-11-28). This run's HDMI lease
(primary 91, overlays 127-292) matches that. — observed 2026-12-11 compared with
observed 2026-11-28.

### Against the RPi4 page (same SoC)

| Row | RPi4 2026-12-08 at `5d83f33` (observed 2026-12-08) | reTerminal 2026-12-11 at `73af7b2` (observed 2026-12-11) | Difference |
| --- | --- | --- | --- |
| row A1-A4, A6 | log PASS, trace PASS, picture NOT-RUN | the same verdicts | none; kernel 6.12.62 there, 6.12.47 here |
| row A5 | BLOCKED (single-mode 1080x1080 sink) | log/trace PASS (20 modes) | the sink, not the SoC (inferred) |

## Result directory

[`board-regression/reterminal-2026-12-11/`](board-regression/reterminal-2026-12-11/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and
  the (empty) `*.trace-check.err`;
- `A5/dmesg-warning.txt`: the 43 dmesg lines the run added (the WARNING during A5);
- `summary.txt` (the wrapper's summary);
- `runner.txt` (the runner's stdout and exit status);
- `display-stop.txt` and `display-restore.txt`;
- `board-after.txt` (`date -u` and `/tmp` after cleanup);
- the bundle
  [`scenarios-2026-12-11-regression-bcm2711.txt`](board-regression/reterminal-2026-12-11/scenarios-2026-12-11-regression-bcm2711.txt),
  with every row's `result.txt`, kernel `6.12.47+rpt-rpi-v8` and a relative
  command line. This time `board-regression.sh bundle --soc bcm2711` was used
  directly (it accepts bcm2711 at this commit).

Every file was passed through `scripts/redact-board-log.sh`, which changed none
of them. `sh scripts/check-no-board-secrets.sh -- <every file of the directory>`
printed `check-no-board-secrets: clean (files)`. The bundle step ran its own
secrets check and passed. No picture exists, so none is stored. Four files are
not committed because of their size: `A2/rotate.trace` (1119907 bytes),
`A5/modeset.trace` (820897 bytes), `A6/recovery.trace` (1890950 bytes) and
`A6/recovery.log` (280413 bytes). Their sha256, sizes and line counts are in
[`omitted-files.sha256.txt`](board-regression/reterminal-2026-12-11/omitted-files.sha256.txt).
The first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/reterminal-2026-12-11/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files. — observed 2026-12-11.

## Defects seen (described, not fixed)

- **Kernel WARNING during A5.** One `WARNING: CPU: 1 PID: ... at
  drivers/gpu/drm/vc4/vc4_hvs.c:1064 __vc4_hvs_stop_channel+0x158/0x180 [vc4]`,
  `Comm: drm-harness`, call chain `vc4_hvs_stop_channel` <- `vc4_crtc_disable` <-
  `vc4_crtc_atomic_disable` <- `drm_atomic_helper_commit_modeset_disables` <-
  `drm_mode_atomic_ioctl`, at 21:06:46 UTC, one second into A5. The row passed;
  no leg of the wrapper reads dmesg, so the regression run cannot see it. The
  cause (the HVS channel not reporting idle when the CRTC is disabled for the
  mode switch) is not examined. — observed 2026-12-11; reading inferred.
- **The KVM MCP server failed to connect** (HTTP 502, connection refused "over
  HTTPS"; the resource is described as plain http). A farm-side fault, not a
  repository one. — observed 2026-12-11.
- **`board-regression.sh bundle` needs `--out` to exist.** Without it,
  `board-run-bundle: no output directory`, exit 2. — observed 2026-12-11.
- **The picture `WHY` text for `--capture none` is fixed** ("no capture path on
  this board"); it cannot say that a capture path exists but failed. — observed
  2026-12-11; read from source (`scripts/board-regression.sh`, summary).
- **The `trace:` line of `result.txt` hides the refused commit** (already
  recorded on 2026-12-03 and 2026-12-08). In A6 it says `commit=3002`, but the
  trace has 3003 commits (`commit_err 1`). — observed 2026-12-11.
- **A6 passes with the on-screen buffers still busy** (already recorded on
  2026-12-03 and 2026-12-08). The rule, not a script bug. — observed 2026-12-11.
- **`display-guard.sh` does not list `slint-launcher.service`**, the unit that
  used to take this board's display at boot. It is disabled now, so nothing was
  missed in this run. — observed 2026-12-11; read from source
  (`scripts/display-guard-README.md`).

## Not measured

- Every picture leg (see above): not measured.
- The DSI-1 panel: not used in this run, not measured.
- `--provoke`, `--provoke-replaced`, `--provoke-caps-changed`: not run (not part of
  rows A1-A6 of the wrapper).
