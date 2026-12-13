# Board regression rerun: reTerminal (CM4, BCM2711, vc4), HDMI-A-1, KVM failed again (no capture), observed 2026-12-12

This is the second X-05 board regression run on the Seeed reTerminal (Raspberry Pi
Compute Module 4, BCM2711). It repeats the first run,
[`board-regression-reterminal-2026-12-11.md`](board-regression-reterminal-2026-12-11.md),
whose picture legs were all NOT-RUN because the KVM's MCP server refused
connections. The purpose of this rerun was to add the KVM pictures of HDMI-A-1.
**The KVM failed again in the same way**, so this page again has no picture: it
quotes the error, reports the log and trace legs, which were run, and names the
rows and legs that stay NOT-RUN.

The run was made with [`scripts/board-regression.sh`](../scripts/board-regression.sh)
(method and pass rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on
rows A1-A6 of [`board-scenarios.md`](board-scenarios.md), with
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board, and
the wrapper judged the fetched result on the host. The layout follows the
2026-12-11 reTerminal page.

## Portability evidence only

This run is portability evidence (SoW §5.4: the HVS backend is a portability
target; SoW §10: hardware integration scenarios, structured traces and camera
verification). It never counts toward M1, M2 or M3. M1 is the i.MX95 Linux run,
M2 the i.MX95 Zephyr comparison and M3 the AM62P run. No row of this page
satisfies an acceptance condition of those milestones, and none should be cited
as doing so.

Tags: **observed 2026-12-12** (seen in this run; board `date -u`), **observed
2026-12-11 / 2026-12-08** (quoted from the named earlier page), **read from
source** (file named), **inferred** (a conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `5d03f66` (`5d03f66c6fa5`, tip of `main` that this item started from; the working tree was clean) | observed 2026-12-12 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 1743624 bytes, sha256 `a73b1687bac11ef36ddbf4730cd4d8e46da2e2134c65fc321b955b62aee474f5` (the same sha256 on the board after the copy). `file(1)` reported "ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped" | observed 2026-12-12 |
| Board | Raspberry Pi Compute Module 4 Rev 1.0 (`/proc/device-tree/model`), in a Seeed reTerminal | observed 2026-12-12 |
| Kernel | `6.12.47+rpt-rpi-v8` (`uname -r` on the board), the same as on 2026-12-11 | observed 2026-12-12 |
| Boot | The board had been booted again since the 2026-12-11 run (by someone else, before this item started): `/proc/uptime` read 20926 s at 05:39:10 UTC, so it booted at about 23:50 UTC on 2026-12-11, and the systemd-private directory names in `/tmp` differ from those of 2026-12-11. This item did not reboot it | observed 2026-12-12; boot time inferred from uptime |
| DRM device | `/dev/dri/card0`, driver `vc4` (harness `session ... driver=vc4`) | observed 2026-12-12 |
| Output | `--connector HDMI-A-1` (connector 33), CRTC 102, 1920x1080, `refresh_mhz=60000`, `clock_khz=148500`; the sink is the NanoKVM (20 modes listed). `DSI-1` was connected too and not selected. HDMI-A-1 is the output the KVM captures | observed 2026-12-12 |
| Planes | The kernel lease holds primary 91 and overlays 127-292 (step 11), 17 planes, `objects=19`. Every two-planes, rotate, revoke, modeset and recovery run used planes 91 (bottom) and 127 (top) | observed 2026-12-12 |
| User | the board's ordinary user through the `video` group; no `sudo` was used (`dmesg` was readable without it) | observed 2026-12-12 |
| Capture | **none, after the KVM failed again.** The KVM that captures HDMI-A-1 was leased for this item, but its MCP server failed to connect for the whole session, with the same text as on 2026-12-11: `kvm_<kvm-host> (502): "Error POSTing to endpoint: { kind : internal , message : NanoKVM <kvm-host> request failed: over HTTPS: error sending request: client error (Connect): tcp connect error: Connection refused (os err…"` (cut there by the tool; the KVM's host name, which appears twice in the text, is written `<kvm-host>` here per [`board-raw-log-hygiene.md`](board-raw-log-hygiene.md); the rest is verbatim). No screenshot tool of that server was available (a tool search found none). Its host name did not resolve from the task machine, checked before (05:32:46 UTC) and after (05:39:43 UTC) the run: `curl: (6) Could not resolve host`, exit 6. So no test picture could be taken, no `--hook` was given and no `pictures.log` was written | observed 2026-12-12 |
| Serial console | not leased, not used: ssh worked throughout | observed 2026-12-12 |
| Board time of the run | 05:33:14 (`/tmp` listed before) / 05:33:22 (guard stop) to 05:39:10 UTC (work directory removed). Every time stamp of this run is `date -u` | observed 2026-12-12 |
| Board files | harness, `board-scenarios.sh` and `display-guard.sh` were copied to one `mktemp -d` directory under `/tmp` and removed at the end. `/tmp` held exactly the same 9 entries (besides `.` and `..`) before and after the run ([`board-before.txt`](board-regression/reterminal-2026-12-12/board-before.txt), [`board-after.txt`](board-regression/reterminal-2026-12-12/board-after.txt); `diff` of the two listings was empty) | observed 2026-12-12 |

No package was installed and no module was loaded. The board was not rebooted.
No DRM, udev, seat or boot configuration was changed, on the board or on any farm
node, and vkms was not loaded. — observed 2026-12-12 (the commands of this run,
listed under "Method").

## KVM picture check

The plan of this item was: take one KVM test picture first, then run the rows
with the KVM picture hook ([`kvm-picture-check.md`](kvm-picture-check.md),
[`kvm-capture-compare.md`](kvm-capture-compare.md)) and judge the pictures with
`camera-check.py --panel full --rotation 0` through the wrapper's `--capture kvm`
path ([`camera-check-boards.md`](camera-check-boards.md)), as on the RPi5 and
NanoPC-T6 pages of 2026-12-11. The first step already failed (error above), so:

| Row | picture-check verdict | Tag |
| --- | --- | --- |
| A1 startup | NOT-RUN: no picture (KVM MCP failed to connect) | observed 2026-12-12 |
| A2 steady-state | NOT-RUN: no picture (KVM MCP failed to connect) | observed 2026-12-12 |
| A3 stop-restart | NOT-RUN: no picture (KVM MCP failed to connect) | observed 2026-12-12 |
| A4 lease-loss | NOT-RUN: no picture (KVM MCP failed to connect) | observed 2026-12-12 |
| A5 modeset | NOT-RUN: no picture (KVM MCP failed to connect) | observed 2026-12-12 |
| A6 display-recovery | NOT-RUN: no picture (KVM MCP failed to connect) | observed 2026-12-12 |

No `camera-check.py` run happened, because there was no picture to judge. No
picture is stored. — observed 2026-12-12.

## Display state before and after

The board runs no display manager or compositor; the Slint launcher unit is
inactive (it is not in `display-guard.sh`'s candidate list, read from source
`scripts/display-guard-README.md`, so it was checked by hand, as on 2026-12-11).
`display-guard.sh detect` printed nothing (exit 0); `stop` found nothing to stop
and `restore` had nothing to restore. Verbatim, observed 2026-12-12
([`display-stop.txt`](board-regression/reterminal-2026-12-12/display-stop.txt),
[`display-restore.txt`](board-regression/reterminal-2026-12-12/display-restore.txt)):

```
Sat 12 Dec 05:33:22 UTC 2026
before: display-manager inactive
before: lightdm inactive
before: gdm inactive
before: sddm inactive
before: greetd inactive
before: weston inactive
before: slint-launcher inactive
pgrep exit 1
HDMI-A-1 connected
DSI-1 connected
dmesg lines: 680
DISPLAY-GUARD none
stop exit 0
state file bytes: 0
```

```
Sat 12 Dec 05:39:05 UTC 2026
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
dmesg lines: 723
```

The display-guard restore verdict is **`DISPLAY-GUARD none`, `restore exit 0`**.
No unit was active, so none was stopped and none had to be restarted. The block
above quotes the file verbatim except that the getty of virtual console 1 is
written `getty<at>tty1` here (the page checker reads name-at-instance as
user-at-host); in `display-restore.txt` it is the plain systemd unit name.
`pgrep exit 1` before the run means no weston, labwc, wayfire, Xorg, sway, cage,
slint or drm-harness process was running. — observed 2026-12-12.

**State as found compared with the state after the run.** Units, processes,
connectors and `/tmp` were the same before and after. dmesg went from 680 to 723
lines: the 43 new lines are the one kernel WARNING at the start of A5 (see
"Defects seen"). — observed 2026-12-12.

## Method

Read from source: `scripts/board-regression-README.md`,
`scripts/board-scenarios.sh`, `scripts/display-guard-README.md`. The commands,
with the ssh destination written as `<board>` and the board work directory as
`$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
# KVM test picture: MCP server failed to connect; curl of the KVM host: exit 6 (see Session)
ssh <board> -- 'date -u; ls -a /tmp' > board-before.txt
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'   # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/
ssh <board> -- 'sh $W/display-guard.sh detect'     # printed nothing, exit 0
ssh <board> -- 'date -u; systemctl is-active ...; pgrep ...; sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- 'sh $W/board-scenarios.sh --device /dev/dri/card0 --connector HDMI-A-1 \
    --rows A1,A2,A3,A4,A5,A6 --hold 30 --seconds 25 --trace --out $W/scen $W/drm-harness'
ssh <board> -- 'date -u; sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scen RUNDIR/scenarios;  ssh <board> -- 'uname -r' > RUNDIR/kernel
ssh <board> -- 'rm -rf $W; date -u; ls -a /tmp'
# host: every fetched file through scripts/redact-board-log.sh (no file changed)
sh scripts/board-regression.sh judge RUNDIR --board reterminal --commit 5d03f66 --date 2026-12-12 \
    --source board --capture none --width 1920 --height 1080 --evidence EV --out summary.txt
mkdir -p docs/board-regression/reterminal-2026-12-12
BOARD_RUN_BUNDLE_DATE=2026-12-12 sh scripts/board-regression.sh bundle RUNDIR --soc bcm2711 \
    --name regression-bcm2711 --hostname <name> --out docs/board-regression/reterminal-2026-12-12
sh scripts/board-regression.sh compare docs/board-regression/reterminal-2026-12-12/summary.txt \
    docs/board-regression/reterminal-2026-12-12.baseline
sh scripts/board-regression.sh compare docs/board-regression/reterminal-2026-12-12/summary.txt \
    docs/board-regression/reterminal-2026-12-11.baseline
```

- **Holds**: A2 `--hold 30` (1800 frames); every other hold `--seconds 25`, the (observed 2026-12-12)
  same as on 2026-12-11. With working KVM capture the method's timing note (two
  shots, judge the second, about 50 s into a hold of 60 s or more;
  [`board-regression.md`](board-regression.md) §3) would have asked for 60 s
  holds. The KVM had failed before the run started, so the holds of the
  2026-12-11 run were kept, which also makes the counts directly comparable.
- **Picture leg.** `--capture none`, so the wrapper sets every picture leg to
  `NOT-RUN` with its fixed reason "no capture path on this board". On this page
  that leg is recorded as **not available (the KVM's MCP server failed to
  connect)**. A row is PASS only if log, picture and trace all pass, and a
  missing leg does not pass, so all six rows are `NOT-RUN` and not `PASS`,
  although their log and trace legs pass. — read from source
  (`scripts/board-regression-README.md`) and observed 2026-12-12.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/reterminal-2026-12-12/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 91,127 (bottom,top)`, 1 commit / 1 latched, observed 2026-12-12 | NOT-RUN: not available (KVM MCP failed to connect), observed 2026-12-12 | PASS: 2 trace files ok, 5 lines each, commit 1 latched 1, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |
| A2 steady-state | PASS: 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-12 | NOT-RUN: not available (KVM MCP failed to connect), observed 2026-12-12 | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |
| A3 stop-restart | PASS: TERM exit 0 (`stopped by SIGTERM or SIGINT during the hold, buffers released`), KILL exit 137, each after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-12 | NOT-RUN: not available (KVM MCP failed to connect), observed 2026-12-12 | PASS: 4 trace files ok, 5 lines each, commit 1 latched 1, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |
| A4 lease-loss | PASS: 60 frames on planes 91,127, then revoked; `first_attempt=Err(Backend(DeviceLost))` after 6883 us, DeviceLost once, buffers 3,6 released, `still_busy=-`, observed 2026-12-12 | NOT-RUN: not available (KVM MCP failed to connect), observed 2026-12-12 | PASS: 1 trace file, 365 lines, commit 60 latched 60 released 120 device_lost 1, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |
| A5 modeset | PASS: 20 modes listed; `1920x1080@60 -> 1920x1080@50`, 61 commits latched before, 1251 after the switch, `1920x1080@60` restored; one kernel WARNING in `__vc4_hvs_stop_channel` at the start of the row (not judged by any leg), observed 2026-12-12 | NOT-RUN: not available (KVM MCP failed to connect), observed 2026-12-12 | PASS: 1 trace file, 7869 lines, commit 1312 latched 1312 released 2620, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=1501`, `crtc_active_end=true`, observed 2026-12-12 | NOT-RUN: not available (KVM MCP failed to connect), observed 2026-12-12 | PASS: 1 trace file, 18014 lines, commit 3003 (ok 3002, err 1), latched 3002, released 6000, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-12:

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
`scripts/board-regression-README.md`). No row FAILed. The `WHY` lines of every
picture leg say `no capture path on this board`, the wrapper's fixed text for
`--capture none`.

The runner summary, verbatim
([`runner.txt`](board-regression/reterminal-2026-12-12/runner.txt)), observed 2026-12-12:

```
A1 startup PASS host_start=2026-12-12T05:33:25Z host_end=2026-12-12T05:34:16Z host_seconds=51
A2 steady-state PASS host_start=2026-12-12T05:34:16Z host_end=2026-12-12T05:34:46Z host_seconds=30
A3 stop-restart PASS host_start=2026-12-12T05:34:46Z host_end=2026-12-12T05:37:17Z host_seconds=151
A4 lease-loss PASS host_start=2026-12-12T05:37:17Z host_end=2026-12-12T05:37:44Z host_seconds=27
A5 modeset PASS host_start=2026-12-12T05:37:44Z host_end=2026-12-12T05:38:10Z host_seconds=26
A6 display-recovery PASS host_start=2026-12-12T05:38:10Z host_end=2026-12-12T05:39:01Z host_seconds=51
runner exit status: 0
```

**Rows and legs that stay NOT-RUN:** the picture leg of every row A1-A6, and
therefore the row verdict of every row A1-A6. All log and trace legs ran and
passed.

### Compare against the baselines

[`reterminal-2026-12-12.baseline`](board-regression/reterminal-2026-12-12.baseline)
is this run's summary with the known not-PASS legs and their reasons as `#`
lines. The summary was also compared with the 2026-12-11 baseline. Verbatim,
observed 2026-12-12:

```
$ sh scripts/board-regression.sh compare docs/board-regression/reterminal-2026-12-12/summary.txt docs/board-regression/reterminal-2026-12-12.baseline
SAME: the summary matches the baseline
compare exit 0
$ sh scripts/board-regression.sh compare docs/board-regression/reterminal-2026-12-12/summary.txt docs/board-regression/reterminal-2026-12-11.baseline
SAME: the summary matches the baseline
compare exit 0
```

Known not-PASS legs and notes in the baseline:

- **Picture NOT-RUN, A1-A6:** not available, because the KVM's MCP server failed
  to connect again (error above). A run with working KVM capture changes these
  legs and needs a new baseline. — observed 2026-12-12.
- **No FAIL** in this run. — observed 2026-12-12.
- **A6 passes the log leg, but `still_busy=5,6`.** The row judges buffer release
  by `not_released` (commit `5c8ccd6`, read from source
  `scripts/board-scenarios.sh`), so it passes; the two on-screen buffers stay
  `Scanning` after the master loss, the behaviour plan #454 is about. —
  observed 2026-12-12.
- **A5 passes with a kernel WARNING** in dmesg (see "Defects seen"). No leg reads
  dmesg, so it is a comment in the baseline. — observed 2026-12-12.

## Comparison with earlier runs

### Against the 2026-12-11 reTerminal run (same board, same holds)

| Row | 2026-12-11 at `73af7b2` (observed 2026-12-11) | This run at `5d03f66` (observed 2026-12-12) | Difference |
| --- | --- | --- | --- |
| row A1 | log/trace PASS, picture NOT-RUN; commit 1 latched 1 per run | the same verdicts and counts | none |
| row A2 | log/trace PASS, picture NOT-RUN; 1800 frames, released 3598, 0 dropped | the same | none |
| row A3 | log/trace PASS, picture NOT-RUN; TERM exit 0, KILL exit 137 | the same | none |
| row A4 | log/trace PASS, picture NOT-RUN; DeviceLost after 6808 us | the same; DeviceLost after 6883 us | 75 us in the DeviceLost time, timing noise (inferred); not judged by any leg |
| row A5 | log/trace PASS, picture NOT-RUN; 61 before / 1251 after; WARNING in `__vc4_hvs_stop_channel` | the same counts and the same WARNING (43 dmesg lines both times) | none |
| row A6 | log/trace PASS, picture NOT-RUN; commit 3003 (err 1), relatched 1501, `still_busy=5,6` | the same | none |

Every verdict and every count is the same; `compare` against the 2026-12-11
baseline printed `SAME`. The picture leg is NOT-RUN in both runs for the same
reason (the KVM's MCP server refused connections), so this rerun did not reach
its purpose. Between the two runs the harness binary changed (1640960 bytes at
`73af7b2`, 1743624 bytes at `5d03f66`) and the board had been rebooted; neither
changed a verdict. — observed 2026-12-12 compared with observed 2026-12-11.

### Against the RPi4 page (same SoC)

| Row | RPi4 2026-12-08 at `5d83f33` (observed 2026-12-08) | reTerminal 2026-12-12 at `5d03f66` (observed 2026-12-12) | Difference |
| --- | --- | --- | --- |
| row A1-A4, A6 | log PASS, trace PASS, picture NOT-RUN | the same verdicts | none; kernel 6.12.62 there, 6.12.47 here |
| row A5 | BLOCKED (single-mode 1080x1080 sink) | log/trace PASS (20 modes) | the sink, not the SoC (inferred), as on 2026-12-11 |

The RPi4 had no capture path; the reTerminal has one that could not be used.
The picture legs are NOT-RUN on both, for different reasons. — observed
2026-12-12 compared with observed 2026-12-08 (quoted from
[`board-regression-rpi4-2026-12-08.md`](board-regression-rpi4-2026-12-08.md)
via the 2026-12-11 reTerminal page).

## Result directory

[`board-regression/reterminal-2026-12-12/`](board-regression/reterminal-2026-12-12/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and
  the (empty) `*.trace-check.err`;
- `A5/dmesg-warning.txt`: the 43 dmesg lines the run added (the WARNING at the
  start of A5);
- `summary.txt` (the wrapper's summary) and `runner.txt` (the runner's stdout
  and exit status);
- `display-stop.txt` and `display-restore.txt`;
- `board-before.txt` and `board-after.txt` (`date -u` and `/tmp` before the run
  and after cleanup);
- the bundle
  [`scenarios-2026-12-12-regression-bcm2711.txt`](board-regression/reterminal-2026-12-12/scenarios-2026-12-12-regression-bcm2711.txt),
  with every row's `result.txt`, kernel `6.12.47+rpt-rpi-v8` and a relative
  command line.

Every file was passed through `scripts/redact-board-log.sh`, which changed none
of them. `sh scripts/check-no-board-secrets.sh -- <every file of the directory>`
printed `check-no-board-secrets: clean (files)`; the bundle step ran its own
secrets check and passed. No picture exists, so none is stored. Four files are
not committed because of their size: `A2/rotate.trace` (1141505 bytes),
`A5/modeset.trace` (828748 bytes), `A6/recovery.trace` (1908964 bytes) and
`A6/recovery.log` (279824 bytes). Their sha256, sizes and line counts are in
[`omitted-files.sha256.txt`](board-regression/reterminal-2026-12-12/omitted-files.sha256.txt).
The first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/reterminal-2026-12-12/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files. The board name
`reterminal` in `summary.txt` (`BOARD reterminal`) is the repository's board
label, used the same way on 2026-12-11. — observed 2026-12-12.

## Defects seen (described, not fixed)

- **The KVM MCP server failed to connect, for the second run in a row** (HTTP
  502, connection refused "over HTTPS"; the resource is described as plain
  http, so the server may be using the wrong scheme — inferred). A farm-side
  fault, not a repository one. Until it is fixed, no reTerminal run can fill the
  picture leg. — observed 2026-12-12 and 2026-12-11.
- **Kernel WARNING at the start of A5, again.** One `WARNING: CPU: 3 PID: ... at
  drivers/gpu/drm/vc4/vc4_hvs.c:1064 __vc4_hvs_stop_channel+0x158/0x180 [vc4]`,
  `Comm: drm-harness`, at uptime 20840.6 s, about 05:37:45 UTC, one second into
  A5 (A5 started 05:37:44). The row passed; no leg reads dmesg. Seen in both
  reTerminal runs, so it is reproducible with this row on this kernel. The
  kernel was already tainted `W` by two boot-time WARNINGs in
  `drm_mode_object.c` (at 5.03 s, before this item started; not examined). —
  observed 2026-12-12; uptime-to-UTC mapping inferred.
- **The picture `WHY` text for `--capture none` is fixed** ("no capture path on
  this board"; already recorded on 2026-12-11). — observed 2026-12-12.
- **The `trace:` line of `result.txt` hides the refused commit** in A6 (already
  recorded on 2026-12-03, 2026-12-08 and 2026-12-11): it says `commit=3002`,
  while the full trace has 3003 commits (`commit_err 1`, in
  `A6/recovery.trace-check`). —
  observed 2026-12-12.
- **A6 passes with the on-screen buffers still busy** (already recorded). The
  rule, not a script bug. — observed 2026-12-12.
- **`display-guard.sh` does not list `slint-launcher.service`** (already
  recorded on 2026-12-11). It is disabled, so nothing was missed. — observed
  2026-12-12.

## Not measured

- Every picture leg (see above): not measured.
- The DSI-1 panel: not used in this run, not measured.
- `--provoke`, `--provoke-replaced`, `--provoke-caps-changed`: not run (not part
  of rows A1-A6 of the wrapper).
