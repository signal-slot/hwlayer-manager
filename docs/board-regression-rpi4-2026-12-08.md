# Board regression run: Raspberry Pi 4 (BCM2711, vc4), no capture, observed 2026-12-08

This is the first X-05 board regression run on the Raspberry Pi 4. It was made with
[`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and pass
rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on
rows A1-A6 of [`board-scenarios.md`](board-scenarios.md). The run used
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board, and the
wrapper judged the fetched result on the host.

## Portability evidence only

This run is portability evidence (SoW §5.4: the HVS backend is a portability
target; SoW §10: hardware integration scenarios, structured traces and camera
verification). It never counts toward M1, M2 or M3. M1 is the i.MX95 Linux run
(plan #453), M2 the i.MX95 Zephyr comparison and M3 the AM62P run. No row of this
page satisfies an acceptance condition of those milestones, and none should be
cited as doing so.

Tags: **observed 2026-12-08** (seen in this run; board `date -u`, which agreed
with the host to the second), **observed 2026-12-03 / 2026-11-29** (quoted from
the named earlier page), **read from source** (file named), **inferred** (a
conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `5d83f33` (`5d83f336942c`, tip of `main` that this item started from) | observed 2026-12-08 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 1625416 bytes. The script reported "ARM aarch64 (from the ELF header; file(1) not installed)" | observed 2026-12-08 |
| Board | Raspberry Pi 4 Model B Rev 1.4 (`/proc/device-tree/model`) | observed 2026-12-08 |
| Kernel | `6.12.62+rpt-rpi-v8` (`uname -r` on the board), the same as on 2026-12-03 | observed 2026-12-08 |
| DRM device | `/dev/dri/card1`, driver `vc4` (harness `session ... driver=vc4`); `card0` is `v3d`, as on 2026-12-03 | observed 2026-12-08 |
| Output | connector 33 `HDMI-A-1`, CRTC 100, 1080x1080, `refresh_mhz=60069`, `clock_khz=85500`; the sink offers one mode | observed 2026-12-08 |
| Planes | 17 on CRTC 100: primary 89, overlays 125-290 (step 11). The kernel lease holds 17, the engine uses 16 (`leased_not_seen=290`, `objects=19`). Every two-planes, rotate, revoke and recovery run used planes 89 (bottom) and 125 (top) | observed 2026-12-08 |
| User | an ordinary user in the `video` group; no sudo was used | observed 2026-12-08 |
| Capture | none. No camera or KVM is attached to the Pi 4 (the lease lists ssh and the serial console only), so no picture was taken and no `--hook` was given | observed 2026-12-08 |
| Serial console | leased, not used: ssh worked throughout | observed 2026-12-08 |
| Board time of the run | 19:59:05 (guard stop) to 20:04:43 UTC (work directory removed) | observed 2026-12-08 |
| Board files | harness, `board-scenarios.sh` and `display-guard.sh` were copied to one `mktemp -d` directory under `/tmp` and removed at the end. Afterwards `/tmp` held exactly the entries listed before the run ([`board-after.txt`](board-regression/rpi4-2026-12-08/board-after.txt)) | observed 2026-12-08 |

No package was installed and no module was loaded. The board was not rebooted.
No DRM, udev, seat or boot configuration was changed, on the board or on any farm
node, and vkms was not loaded. — observed 2026-12-08 (the commands of this run,
listed under "Method").

## Display state before and after

The board runs no display manager or compositor. `display-guard.sh` found nothing
to stop and had nothing to restore. Verbatim, observed 2026-12-08
([`display-stop.txt`](board-regression/rpi4-2026-12-08/display-stop.txt),
[`display-restore.txt`](board-regression/rpi4-2026-12-08/display-restore.txt)):

```
Tue  8 Dec 19:59:05 UTC 2026
before: display-manager inactive
before: lightdm inactive
before: gdm inactive
before: sddm inactive
before: greetd inactive
before: weston inactive
DISPLAY-GUARD none
stop exit 0
state file bytes: 0
```

```
Tue  8 Dec 20:04:25 UTC 2026
DISPLAY-GUARD none
restore exit 0
after: display-manager inactive
after: lightdm inactive
after: gdm inactive
after: sddm inactive
after: greetd inactive
after: weston inactive
getty@<host> active
HDMI-A-1 connected
modes: 1080x1080
harness processes: 0
compositor processes: 0
dmesg lines: 509
```

The display-guard restore verdict is **`DISPLAY-GUARD none`, `restore exit 0`**.
Nothing held the DRM device, so nothing was stopped. The line `getty@<host>
active` comes from `redact-board-log.sh`, which took the getty unit name on tty1
for a user-at-host form (see "Defects seen"). The board printed the unit as
active. — observed 2026-12-08.

**State as found compared with the state after the run.** Before the run, the six
units above were `inactive`, `pgrep` matched no weston, labwc, wayfire, Xorg, sway,
cage or drm-harness process, `HDMI-A-1` was `connected` with one mode
(`1080x1080`), dmesg had 509 lines, and `/tmp` held 8 entries besides `.` and `..` (systemd private directories and
the X11/ICE/XIM/font socket directories). After the run all
of these were the same, and the tty1 getty was active. The display state after
the run matches the state as found. — observed 2026-12-08.

## Method

Read from source: `scripts/board-regression-README.md`,
`scripts/board-scenarios.sh`, `scripts/display-guard-README.md`. The options are
those of the 2026-12-03 Pi 4 run
([`linux-board-scenarios-rpi4-2026-12-03.md`](linux-board-scenarios-rpi4-2026-12-03.md)).
The commands, with the ssh destination written as `<board>` and the board work
directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'          # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/
ssh <board> -- 'sh $W/display-guard.sh detect'     # printed nothing, exit 0
ssh <board> -- 'systemctl is-active ...; sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- 'sh $W/board-scenarios.sh --device /dev/dri/card1 --rows A1,A2,A3,A4,A5,A6 \
    --hold 30 --seconds 25 --trace --out $W/scen $W/drm-harness'
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scen ...;  ssh <board> -- 'rm -rf $W; ls -a /tmp'
# host: every fetched file through scripts/redact-board-log.sh (only display-restore.txt changed)
sh scripts/board-regression.sh judge RUNDIR --board rpi4 --commit 5d83f33 --date 2026-12-08 \
    --source board --capture none --width 1080 --height 1080 --evidence EV --out summary.txt
sh scripts/board-regression.sh compare summary.txt docs/board-regression/rpi4-2026-12-08.baseline
# bundle: the wrapper refuses --soc bcm2711 (see "Defects seen"), so the same call it makes
# was run by hand from a scratch directory that links the wrapper and the scenarios:
BOARD_RUN_BUNDLE_DATE=2026-12-08 BOARD_RUN_BUNDLE_UNAME=6.12.62+rpt-rpi-v8 \
    sh scripts/board-run-bundle.sh --soc bcm2711 --kind scenarios --name regression-bcm2711 \
    --hostname <name> --out docs/board-regression/rpi4-2026-12-08 -- sh board-regression.sh results .
```

- **Holds** (from the runner's output, observed 2026-12-08): A2 `--hold 30` (1800
  frames); every other hold `--seconds 25`.
- **Picture leg.** `--capture none`, so the wrapper sets every picture leg to
  `NOT-RUN` with the reason "no capture path on this board". On this page that leg
  is recorded as **not available (no camera or KVM attached)**. Under the pass
  rule of [`board-regression.md`](board-regression.md), a row is PASS only if log,
  picture and trace all pass, and a missing leg does not pass. Rows A1-A4 and A6
  are therefore `NOT-RUN` and not `PASS`, although their log and trace legs pass.
  — read from source (`scripts/board-regression-README.md`) and observed
  2026-12-08.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/rpi4-2026-12-08/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 89,125 (bottom,top)`, 1 commit / 1 latched, observed 2026-12-08 | NOT-RUN: not available (no camera or KVM attached), observed 2026-12-08 | PASS: 2 trace files ok, validate/commit/latched seen (5 lines each), observed 2026-12-08 | NOT-RUN (observed 2026-12-08) |
| A2 steady-state | PASS: 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-08 | NOT-RUN: not available (no camera or KVM attached), observed 2026-12-08 | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-08 | NOT-RUN (observed 2026-12-08) |
| A3 stop-restart | PASS: TERM exit 0, KILL exit 137, each after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-08 | NOT-RUN: not available (no camera or KVM attached), observed 2026-12-08 | PASS: 4 trace files ok (KILL's needs shape only); all four have 5 lines, commit 1 latched 1, observed 2026-12-08 | NOT-RUN (observed 2026-12-08) |
| A4 lease-loss | PASS: 60 frames on planes 89,125, then revoked; `first_attempt=Err(Backend(DeviceLost))` after 8846 us, DeviceLost once, buffers 3,6 released, `still_busy=-`, observed 2026-12-08 | NOT-RUN: not available (no camera or KVM attached), observed 2026-12-08 | PASS: 1 trace file, 365 lines, commit 60 latched 60 released 120 device_lost 1, observed 2026-12-08 | NOT-RUN (observed 2026-12-08) |
| A5 modeset | BLOCKED: the connector offers only one mode (1080x1080@60, 1 listed); harness exit 3, observed 2026-12-08 | BLOCKED (row BLOCKED), observed 2026-12-08 | BLOCKED (row BLOCKED); the trace has 1 line (hdr), observed 2026-12-08 | BLOCKED (observed 2026-12-08) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=1503`, `crtc_active_end=true`, observed 2026-12-08 | NOT-RUN: not available (no camera or KVM attached), observed 2026-12-08 | PASS: 1 trace file, 18038 lines, commit 3007 (ok 3006, err 1), latched 3006, released 6008, observed 2026-12-08 | NOT-RUN (observed 2026-12-08) |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-08:

```
ROW A1 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A2 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A3 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A4 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A5 log=BLOCKED picture=BLOCKED trace=BLOCKED row=BLOCKED
ROW A6 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
judge exit 3
```

Exit 3 means "no FAIL, but a row BLOCKED or NOT-RUN" (read from source,
`scripts/board-regression-README.md`). The `WHY` lines for each picture leg say
`no capture path on this board`.

The runner summary, verbatim
([`runner.txt`](board-regression/rpi4-2026-12-08/runner.txt)), observed 2026-12-08:

```
A1 startup PASS host_start=2026-12-08T19:59:10Z host_end=2026-12-08T20:00:00Z host_seconds=50
A2 steady-state PASS host_start=2026-12-08T20:00:00Z host_end=2026-12-08T20:00:30Z host_seconds=30
A3 stop-restart PASS host_start=2026-12-08T20:00:30Z host_end=2026-12-08T20:03:02Z host_seconds=152
A4 lease-loss PASS host_start=2026-12-08T20:03:02Z host_end=2026-12-08T20:03:28Z host_seconds=26
A5 modeset BLOCKED host_start=2026-12-08T20:03:28Z host_end=2026-12-08T20:03:28Z host_seconds=0
A6 display-recovery PASS host_start=2026-12-08T20:03:28Z host_end=2026-12-08T20:04:19Z host_seconds=51
runner exit status: 3
```

### Compare against the baseline

[`rpi4-2026-12-08.baseline`](board-regression/rpi4-2026-12-08.baseline) is the
first Pi 4 baseline. It is this run's summary, with the known not-PASS legs and
their reasons as `#` lines. Verbatim, observed 2026-12-08:

```
$ sh scripts/board-regression.sh compare docs/board-regression/rpi4-2026-12-08/summary.txt docs/board-regression/rpi4-2026-12-08.baseline
SAME: the summary matches the baseline
compare exit 0
```

Known not-PASS legs in the baseline:

- **Picture NOT-RUN, A1-A4 and A6:** not available (no camera or KVM attached).
  If a capture path is added later, these legs change and a new baseline is
  needed. — observed 2026-12-08.
- **A5 BLOCKED, all three legs:** the HDMI sink offers a single mode,
  1080x1080@60. — observed 2026-12-08. The limit comes from the sink, not from the
  driver. — inferred, as on 2026-12-03.
- **A6 passes the log leg, but `still_busy=5,6`.** The row judges buffer release
  by `not_released` (commit `5c8ccd6`, read from source
  `scripts/board-scenarios.sh`), so it passes. The engine still leaves the two
  on-screen buffers `Scanning` after the master loss. That is the behaviour plan
  #454 is about. — observed 2026-12-08. The baseline records it as a comment,
  not as a FAIL. The wrapper's verdict is PASS, and the baseline does not
  overrule the wrapper.

## Comparison with the 2026-12-03 Pi 4 run

The earlier run used the same board, kernel, options and device, at commit
`92e6c21`, without the wrapper
([`linux-board-scenarios-rpi4-2026-12-03.md`](linux-board-scenarios-rpi4-2026-12-03.md)).

| Row | 2026-12-03 at `92e6c21` (observed 2026-12-03) | 2026-12-08 at `5d83f33` (observed 2026-12-08) | Difference |
| --- | --- | --- | --- |
| row A1 | PASS, 1/1 per source, trace 5 lines each, `leased_not_seen=290` | PASS, the same | none |
| row A2 | PASS, 1800 frames, 3598 releases, 0 dropped, trace 10799 lines | PASS, the same numbers | none |
| row A3 | PASS, TERM exit 0, KILL exit 137; KILL trace 1 line (hdr only) | PASS, the same exits; KILL trace 5 lines (commit 1, latched 1) | the KILL trace now holds the commit and the latch it made before the kill. The trace leg needs only the shape of a KILL trace, so this changes no verdict. Cause not measured: either a timing difference in when the kill landed, or a flush change between the two commits (inferred) |
| row A4 | PASS, first attempt DeviceLost after 8780 us, buffers 3,6 released | PASS, after 8846 us, buffers 3,6 released | +66 us, one run each (inferred: noise, not a verdict difference) |
| row A5 | BLOCKED, one mode (1080x1080@60) | BLOCKED, the same | none |
| row A6 | PASS by `not_released`; `still_busy=5,6`; relatched 1502; trace commit 3006 (ok 3005, err 1) | PASS by `not_released`; `still_busy=5,6`; relatched 1503; trace commit 3007 (ok 3006, err 1) | one more frame in the second run (the run is time-bounded); the engine state after the loss is unchanged |

No log or trace verdict changed. The picture leg was not taken in either run.
— observed 2026-12-08 compared with observed 2026-12-03.

## Comparison with the RPi5 regression page

The RPi5 page is
[`board-regression-rpi5-2026-11-29.md`](board-regression-rpi5-2026-11-29.md),
with baseline
[`rpi5-2026-11-29.baseline`](board-regression/rpi5-2026-11-29.baseline). It
covers BCM2712, kernel `6.18.50+rpt-rpi-2712`, commit `ea7eb76`, and HDMI
captured by a KVM.

| Row | RPi5 2026-11-29 (observed 2026-11-29) | RPi4 2026-12-08 (observed 2026-12-08) | Difference |
| --- | --- | --- | --- |
| row A1 | PASS / PASS / PASS, row PASS | PASS / NOT-RUN / PASS, row NOT-RUN | picture leg only: the Pi 4 has no capture |
| row A2 | PASS / FAIL (moving bar inside the blue sample region) / PASS, row FAIL | PASS / NOT-RUN / PASS, row NOT-RUN | picture leg only. The RPi5 FAIL is on the camera-check side, and this board cannot show it |
| row A3 | PASS / PASS / PASS, row PASS | PASS / NOT-RUN / PASS, row NOT-RUN | picture leg only |
| row A4 | PASS / PASS / PASS, row PASS | PASS / NOT-RUN / PASS, row NOT-RUN | picture leg only |
| row A5 | PASS (the sink lists 20 modes, `1920x1080@60 -> 1920x1080@50`) | BLOCKED (one mode) | the sink, not the SoC (inferred) |
| row A6 | log FAIL `buffers still held after the loss: 5,6` (script before `5c8ccd6`) | log PASS by `not_released`, `still_busy=5,6` | the script's A6 rule changed (read from source, `5c8ccd6`). The engine state is the same on both boards |

On the log and trace legs, the BCM2711 (kernel 6.12.62) and the BCM2712 (kernel
6.18.50) behave the same for rows A1-A4 and A6. — inferred from the two observed
runs. The RPi5 page has no Pi 4 row, and this page does not change the RPi5
baseline.

## Result directory

[`board-regression/rpi4-2026-12-08/`](board-regression/rpi4-2026-12-08/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and
  the (empty) `*.trace-check.err`;
- `summary.txt` (the wrapper's summary);
- `runner.txt` (the runner's stdout and exit status);
- `display-stop.txt` and `display-restore.txt`;
- `board-after.txt` (`/tmp` after cleanup);
- the bundle
  [`scenarios-2026-12-08-regression-bcm2711.txt`](board-regression/rpi4-2026-12-08/scenarios-2026-12-08-regression-bcm2711.txt),
  with every row's `result.txt`, kernel `6.12.62+rpt-rpi-v8` and a relative
  command line.

Every file was passed through `scripts/redact-board-log.sh` and changed in only
one line (the getty line, above).
`sh scripts/check-no-board-secrets.sh -- <every file of the directory>` printed
`check-no-board-secrets: clean (files)`. The bundle step ran its own secrets check
and passed. Three files are not committed because of their size:
`A2/rotate.trace` (1141499 bytes), `A6/recovery.trace` (1911538 bytes) and
`A6/recovery.log` (278838 bytes). Their sha256, sizes and line counts are in
[`omitted-files.sha256.txt`](board-regression/rpi4-2026-12-08/omitted-files.sha256.txt).
The first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/rpi4-2026-12-08/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files. — observed 2026-12-08.

## Defects seen (described, not fixed)

- **`board-regression.sh bundle` refuses `--soc bcm2711`** ("--soc must be bcm2712
  or imx95", exit 2). The script it calls, `board-run-bundle.sh`, accepts
  `rk3588|bcm2711|bcm2712|imx95`. The same call was made by hand (see "Method").
  — observed 2026-12-08; read from source (`scripts/board-regression.sh`
  `cmd_bundle`, `scripts/board-run-bundle.sh` line 34).
- **`redact-board-log.sh` redacts a systemd instance name.** It turned the
  getty-on-tty1 unit name into `getty@<host>`: the user-at-host rule matches any
  unit name with an instance part. A false positive that loses information, not a leak. —
  observed 2026-12-08.
- **`check-no-board-secrets.sh` does not take a directory.** Given
  `docs/board-regression/rpi4-2026-12-08/`, it treats the argument as a base ref
  and exits 2 ("unknown base ref"). The path form needs the files listed after
  `--`. — observed 2026-12-08; read from source (header of the script).
- **The `trace:` line of `result.txt` hides the refused commit** (already
  recorded on 2026-12-03). In A6 it says `commit=3006`, but the trace has 3007
  commits (`commit_err 1`), because the line reads `commit_ok`. — observed
  2026-12-08.
- **A6 passes with the on-screen buffers still busy** (already recorded on
  2026-12-03). This is the rule, not a script bug, but A6 no longer detects the
  plan #454 behaviour. — observed 2026-12-08.

## Draft rows (drafts only; these files are not edited here)

### Draft row for docs/platform-capabilities.md (BCM2711)

```
- BCM2711 (Raspberry Pi 4, vc4 on card1, kernel 6.12.62+rpt-rpi-v8), X-05 regression observed 2026-12-08 at 5d83f33, no capture: log and trace PASS on A1-A4 and A6, A5 BLOCKED (single-mode 1080x1080 sink), picture not available (no camera or KVM attached). Portability evidence only. docs/board-regression-rpi4-2026-12-08.md.
```

### Draft row for docs/open-issues.md (X-05)

```
- observed 2026-12-08: X-05 regression run on the Raspberry Pi 4 (BCM2711, vc4) with scripts/board-regression.sh at 5d83f33, capture none: A1-A4 and A6 log=PASS trace=PASS picture=NOT-RUN (not available, no camera or KVM attached) row=NOT-RUN; A5 BLOCKED (one mode). Matches the new baseline docs/board-regression/rpi4-2026-12-08.baseline (compare SAME). Wrapper defect: bundle refuses --soc bcm2711. Portability evidence; never counts toward M1, M2 or M3. docs/board-regression-rpi4-2026-12-08.md.
```
