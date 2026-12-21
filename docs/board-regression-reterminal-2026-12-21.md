# Board regression rerun: reTerminal (CM4, BCM2711, vc4), HDMI-A-1, log and trace legs PASS on all six rows, picture NOT-RUN (KVM away), observed 2026-12-21

This is the third full A1-A6 board regression run on the Seeed reTerminal
(Raspberry Pi Compute Module 4, BCM2711), after
[`board-regression-reterminal-2026-12-11.md`](board-regression-reterminal-2026-12-11.md)
and [`board-regression-reterminal-2026-12-12.md`](board-regression-reterminal-2026-12-12.md)
(the 2026-12-14 item ran nothing: its KVM refused connections,
[`board-regression-reterminal-2026-12-14.md`](board-regression-reterminal-2026-12-14.md);
the 2026-12-19 item ran rows A4 and A6 only,
[`board-scenarios-a4-a6-reterminal-2026-12-19.md`](board-scenarios-a4-a6-reterminal-2026-12-19.md)).
The purpose of this run was the log and trace legs of rows A1-A6 at the current
integration tip, with `scripts/board-scenarios.sh --trace` over `tools/drm-harness`
on the board and the wrapper judging the fetched result on the host.

**The picture legs are NOT-RUN.** The KVM of this board is away for this item
(as the item's brief records), and nothing else captures the screen:
the built-in DSI panel has no capture path, so there is no remote view of it.
The run therefore used `--capture none`; no screenshot tool was given, no
`pictures.log` was written and no `camera-check.py` ran. The screen is **not
observed** for this run, and no picture of it exists.

The same board session also ran the X-08 `twoplane --swap-z` check on `card0`
before the rows:
[`vc4-x08-swapz-reterminal-2026-12-21.md`](vc4-x08-swapz-reterminal-2026-12-21.md).
The X-08 run and the rows shared one work directory, one display-guard stop and
one restore, and the board times below cover both.

The run was made with [`scripts/board-regression.sh`](../scripts/board-regression.sh)
(method and pass rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on
rows A1-A6 of [`board-scenarios.md`](board-scenarios.md), and the layout follows
the 2026-12-12 reTerminal page.

## Portability evidence only

This run is portability evidence (SoW §5.4: the HVS backend is a portability
target; SoW §10: hardware integration scenarios, structured traces and camera
verification). It never counts toward M1, M2 or M3. M1 is the i.MX95 Linux run,
M2 the i.MX95 Zephyr comparison and M3 the AM62P run. No row of this page
satisfies an acceptance condition of those milestones, and none should be cited
as doing so.

Tags: **observed 2026-12-21** (seen in this run; board `date -u`, which agreed
with the host UTC clock), **observed 2026-12-11 / 2026-12-12 / 2026-12-19**
(quoted from the named earlier pages), **read from source** (file named),
**inferred** (a conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `8d052963` (`8d052963e746ecee2d44fe927ff94955b35cc7cd`, tip of `main` this item started from, the integration tip; the working tree was clean) | observed 2026-12-21 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit (`toolchain: active, target: aarch64-unknown-linux-musl, rustc 1.100.1 (20ddd0171 2026-11-25)`), static, 2184216 bytes, sha256 `7bd7fd3cd85d5e75f386ec145652881414867c46c9e71fbb8a35bc1d5bd4ff45` (the same sha256 on the board after the copy). `file(1)`: "ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped". The binary differs from the 2026-12-12 run (1743624 bytes at `5d03f66`) and the 2026-12-19 session (2157928 bytes at `9db962f`); no verdict or count changed between the runs (inferred from the comparison below) | observed 2026-12-21 |
| Board | Raspberry Pi Compute Module 4 Rev 1.0 (`/proc/device-tree/model`), in a Seeed reTerminal | observed 2026-12-21 |
| Kernel | `6.12.47+rpt-rpi-v8` (`uname -r` on the board), the same as on 2026-12-11/12/19 | observed 2026-12-21 |
| Boot | The board had not been rebooted since the 2026-12-19 A4/A6 session: `/proc/uptime` read 172541.31 s at 06:44:00 UTC on 2026-12-21, so it booted at about 06:48 UTC on 2026-12-19 — the same boot time that session inferred from its own uptime reading. This item did not reboot it. The dmesg buffer starts at boot (`[    0.000000] Booting Linux`), so the line count is comparable before and after without a wrap | observed 2026-12-21; boot time inferred from uptime |
| DRM device | `/dev/dri/card0`, driver `vc4` (harness `session ... driver=vc4`). `card1`/`renderD128` is the v3d GPU and was not touched | observed 2026-12-21 |
| Output | `--connector HDMI-A-1` (connector 33), CRTC 102, 1920x1080, `refresh_mhz=60000`, `clock_khz=148500`, 20 modes listed (harness `output` and A5 `modes=` lines). `DSI-1` was connected too and not selected; `HDMI-A-2` was disconnected. The item's resource lease describes both HDMI connectors as unconnected; today's sysfs reads (`HDMI-A-1 connected`) and the 20 modes the harness listed contradict that, and the run used HDMI-A-1 (the lease text is stale, inferred). What sink is connected today is not measured | observed 2026-12-21 |
| Planes | The kernel lease holds primary 91 and overlays 127-292 (step 11), 17 planes, `objects=19` (A1 `kernel-lease:` line). Every two-planes, rotate, revoke, modeset and recovery run used planes 91 (bottom, `zpos=fixed:0`) and 127 (top, `zpos=1..17`) | observed 2026-12-21 |
| User | the board's ordinary user through the `video` group; no `sudo` was used (`dmesg` was readable without it; the group list re-checked read-only at 07:00:11 UTC, [`end-recheck.txt`](board-regression/reterminal-2026-12-21/end-recheck.txt)) | observed 2026-12-21 |
| Capture | **none.** The KVM of this board is away for this item and nothing else captures the screen (the DSI panel has no capture path), so the run used `--capture none`: no `--hook`, no `pictures.log`, no `camera-check.py`. The screen is not observed | observed 2026-12-21 |
| Serial console | leased, not used: ssh worked throughout | observed 2026-12-21 |
| Board time of the run | found state 06:44:00, guard stop 06:44:09, `probe` 06:44:11, `twoplane --swap-z` 06:44:15 to 06:44:25 (the X-08 part), rows 06:44:32 to 06:50:07, guard restore 06:50:21, work directory removed 06:50:49, final ssh check 06:53:02 (all `date -u`, host UTC; the runner's board clock agreed with it) | observed 2026-12-21 |
| Board files | harness, `probe`, `twoplane`, `board-scenarios.sh` and `display-guard.sh` were copied to one `mktemp -d` directory under `/tmp` and made executable with `chmod +x` after the copy; the directory was removed at the end. `/tmp` held exactly the same 11 entries (the listing includes `.` and `..`) before and after the run ([`board-before.txt`](board-regression/reterminal-2026-12-21/board-before.txt), [`board-after.txt`](board-regression/reterminal-2026-12-21/board-after.txt); `diff` of the two listings was empty) | observed 2026-12-21 |

No package was installed and no module was loaded. The board was not rebooted.
No DRM, udev, seat or boot configuration was changed, on the board or on any
farm node, and vkms was not loaded. — observed 2026-12-21 (the commands of this
run, listed under "Method").

## Display state before and after

The board runs no display manager or compositor; the Slint launcher unit is
inactive and `disabled` (it is not in `display-guard.sh`'s candidate list, read
from source `scripts/display-guard-README.md`, so it was checked by hand, as on
2026-12-11/12). `display-guard.sh detect` printed nothing (`detect exit 0`);
`stop` found nothing to stop and `restore` had nothing to restore. Verbatim,
observed 2026-12-21
([`display-stop.txt`](board-regression/reterminal-2026-12-21/display-stop.txt),
[`display-restore.txt`](board-regression/reterminal-2026-12-21/display-restore.txt)):

```
Mon 21 Dec 06:44:09 UTC 2026
detect exit 0
DISPLAY-GUARD none
stop exit 0
0
```

```
Mon 21 Dec 06:50:21 UTC 2026
DISPLAY-GUARD none
restore exit 0
after: display-manager inactive
after: lightdm inactive
after: gdm inactive
after: sddm inactive
after: greetd inactive
after: weston inactive
after: slint-launcher inactive
slint-launcher enabled: disabled
0
harness processes: 0
DSI-1 connected
HDMI-A-1 connected
HDMI-A-2 disconnected
Writeback-1 connected
722
```

The trailing `0` of the first block is `wc -c < $W/display.state`: the guard's
state file is 0 bytes because nothing was stopped. In the second block the `0`
is `pgrep -c`'s count (zero matching processes) and `harness processes: 0` is
the fallback echo that ran because pgrep exited non-zero; `722` is the dmesg
line count read at restore time. The display-guard restore verdict is
**`DISPLAY-GUARD none`, `restore exit 0`**. No unit was active, so none was
stopped and none had to be restarted. — observed 2026-12-21.

**State as found compared with the state after the run.** Units, processes,
connectors and `/tmp` were the same before and after. dmesg held 722 lines at
found (06:44:00) and 722 at restore (06:50:21): **the session added no kernel
line at all**, unlike the 2026-12-12 run (680 to 723, the A5 WARNING) and the
2026-12-19 session (whose WARNING is still the last one in the buffer). One
connector reading differs from an earlier page: `Writeback-1` reads
`connected` today and `unknown` on the 2026-12-19 page; nothing in this session
explains it and it was not examined (observed 2026-12-21 compared with observed
2026-12-19; not measured).

## Method

Read from source: `scripts/board-regression-README.md`,
`scripts/board-scenarios.sh`, `scripts/display-guard-README.md`. The commands,
with the ssh destination written `<board>` and the board work directory `$W`:

```
# host
bash scripts/cross-aarch64.sh --locked -p composition-drm --example probe --example twoplane
bash scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- '<found-state script: date, model, uname, uptime, connectors,
    ls -a /tmp, units, pgrep, dmesg count>' > board-before.txt
ssh <board> -- sh < scripts/drm-holders.sh >> board-before.txt
    # HOLDER none; no CLIENT row with master y
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'   # -> $W
scp probe twoplane drm-harness board-scenarios.sh display-guard.sh <board>:$W/
ssh <board> -- 'chmod +x $W/probe $W/twoplane $W/drm-harness $W/board-scenarios.sh
    $W/display-guard.sh; sha256sum ...'      # the three sha256 above
# the X-08 part, on its own page:
ssh <board> -- 'date -u; sh $W/display-guard.sh detect; sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- 'date -u; sh $W/probe /dev/dri/card0'
ssh <board> -- 'date -u; sh $W/twoplane /dev/dri/card0 --swap-z; echo "twoplane exit $?"'
# the rows:
ssh <board> -- 'cd $W; date -u; sh ./board-scenarios.sh --device /dev/dri/card0 --connector HDMI-A-1 \
    --rows A1,A2,A3,A4,A5,A6 --hold 30 --seconds 25 --trace --out $W/scen $W/drm-harness; \
    echo "runner exit status: $?"; date -u' > runner.txt
ssh <board> -- 'date -u; sh $W/display-guard.sh restore $W/display.state; <units, pgrep, connectors, dmesg count>' \
    > display-restore.txt
scp -r <board>:$W/scen RUNDIR/scenarios;  ssh <board> -- 'uname -r' > RUNDIR/kernel
ssh <board> -- 'rm -rf $W; date -u; ls -a /tmp; ls $W 2>&1' > board-after.txt
ssh <board> -- '<final check: date, uptime, ls -a /tmp, units, pgrep, connectors, dmesg count, ls /tmp/rg.*>' \
    > final-check.txt
# host: every fetched file through scripts/redact-board-log.sh (none changed)
sh scripts/board-regression.sh judge RUNDIR --board reterminal --commit 8d052963 --date 2026-12-21 \
    --source board --capture none --width 1920 --height 1080 --evidence EV --out summary.txt
BOARD_RUN_BUNDLE_DATE=2026-12-21 sh scripts/board-regression.sh bundle RUNDIR --soc bcm2711 \
    --name regression-bcm2711 --hostname reterminal \
    --out docs/board-regression/reterminal-2026-12-21
sh scripts/board-regression.sh compare summary.txt docs/board-regression/reterminal-2026-12-21.baseline
sh scripts/board-regression.sh compare summary.txt docs/board-regression/reterminal-2026-12-12.baseline
```

- **Holds**: A2 `--hold 30` (1800 frames); every other hold `--seconds 25`, the
  (observed 2026-12-11/12/19) same as the earlier runs, so the counts compare
  directly. With working capture the method's timing note would have asked for
  60 s holds; the KVM was away before the run started, so the earlier holds were
  kept, as on 2026-12-12.
- **Picture leg.** `--capture none`, so the wrapper sets every picture leg to
  `NOT-RUN` with its fixed reason "no capture path on this board". A row is PASS
  only if log, picture and trace all pass, and a missing leg does not pass, so
  all six rows are `NOT-RUN` and not `PASS`, although their log and trace legs
  pass. — read from source (`scripts/board-regression-README.md`) and observed
  2026-12-21.
- **One runner invocation** for all six rows; `board-scenarios.sh` runs the
  selected rows in the fixed order A1..A6 (read from source). It printed
  `runner exit status: 0`.
- The `judge` step was re-run on the host after the session (without
  `--width`, `--height` and `--evidence`, whose defaults are the same values)
  and produced a summary byte-identical to the committed `summary.txt`
  (observed 2026-12-21).

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/reterminal-2026-12-21/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 91,127 (bottom,top)`, 1 commit / 1 latched, kernel lease `objects=19`, observed 2026-12-21 | NOT-RUN: no capture path (KVM away), observed 2026-12-21 | PASS: 2 trace files ok, 5 lines each, commit 1 latched 1, observed 2026-12-21 | NOT-RUN (observed 2026-12-21) |
| A2 steady-state | PASS: 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-21 | NOT-RUN: no capture path (KVM away), observed 2026-12-21 | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-21 | NOT-RUN (observed 2026-12-21) |
| A3 stop-restart | PASS: TERM exit 0 (`stopped by SIGTERM or SIGINT during the hold, buffers released`), KILL exit 137, each after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-21 | NOT-RUN: no capture path (KVM away), observed 2026-12-21 | PASS: 4 trace files ok, 5 lines each, commit 1 latched 1, observed 2026-12-21 | NOT-RUN (observed 2026-12-21) |
| A4 lease-loss | PASS: 60 frames on planes 91,127, then revoked; `first_attempt=Err(Backend(DeviceLost))` after 6668 us, DeviceLost once, `released=3,6` equals `on_screen=3,6`, `still_busy=-`, observed 2026-12-21 | NOT-RUN: no capture path (KVM away), observed 2026-12-21 | PASS: 1 trace file, 365 lines, commit 60 latched 60 released 120 device_lost 1, observed 2026-12-21 | NOT-RUN (observed 2026-12-21) |
| A5 modeset | PASS: 20 modes listed; `1920x1080@60 -> 1920x1080@50`, 61 commits latched before, 1251 after the switch, `1920x1080@60` restored; no kernel WARNING this time (the run added no dmesg line), observed 2026-12-21 | NOT-RUN: no capture path (KVM away), observed 2026-12-21 | PASS: 1 trace file, 7869 lines, commit 1312 latched 1312 released 2620, observed 2026-12-21 | NOT-RUN (observed 2026-12-21) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=1501`, `crtc_active_end=true`, observed 2026-12-21 | NOT-RUN: no capture path (KVM away), observed 2026-12-21 | PASS: 1 trace file, 18014 lines, commit 3003 (ok 3002, err 1), latched 3002, released 6000, observed 2026-12-21 | NOT-RUN (observed 2026-12-21) |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-21:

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
([`runner.txt`](board-regression/reterminal-2026-12-21/runner.txt)), observed 2026-12-21:

```
A1 startup PASS host_start=2026-12-21T06:44:32Z host_end=2026-12-21T06:45:23Z host_seconds=51
A2 steady-state PASS host_start=2026-12-21T06:45:23Z host_end=2026-12-21T06:45:53Z host_seconds=30
A3 stop-restart PASS host_start=2026-12-21T06:45:53Z host_end=2026-12-21T06:48:24Z host_seconds=151
A4 lease-loss PASS host_start=2026-12-21T06:48:24Z host_end=2026-12-21T06:48:50Z host_seconds=26
A5 modeset PASS host_start=2026-12-21T06:48:50Z host_end=2026-12-21T06:49:17Z host_seconds=27
A6 display-recovery PASS host_start=2026-12-21T06:49:17Z host_end=2026-12-21T06:50:07Z host_seconds=50
runner exit status: 0
```

**Rows and legs that stay NOT-RUN:** the picture leg of every row A1-A6, and
therefore the row verdict of every row A1-A6. All log and trace legs ran and
passed.

The `*.trace-check` counts of the committed (full) traces, read from the
evidence directory, observed 2026-12-21:

| Row | trace file(s) | lines | commit ok | commit err | latched | released | device_lost |
| --- | --- | --- | --- | --- | --- | --- | --- |
| row A1 (observed 2026-12-21) | `master`, `kernel-lease` | 5 each | 1 each | 0 | 1 | 0 | 0 |
| row A2 (observed 2026-12-21) | `rotate` | 10799 | 1800 | 0 | 1800 | 3598 | 0 |
| row A3 (observed 2026-12-21) | `TERM`, `KILL`, `restart-after-TERM`, `restart-after-KILL` | 5 each | 1 each | 0 | 1 | 0 | 0 |
| row A4 (observed 2026-12-21) | `revoke` | 365 | 60 | 0 | 60 | 120 | 1 |
| row A5 (observed 2026-12-21) | `modeset` | 7869 | 1312 | 0 | 1312 | 2620 | 0 |
| row A6 (observed 2026-12-21) | `recovery` | 18014 | 3002 | 1 | 3002 | 6000 | 0 |

### Compare against the baselines

[`reterminal-2026-12-21.baseline`](board-regression/reterminal-2026-12-21.baseline)
is this run's summary with the known not-PASS legs and their reasons as `#`
lines. The summary was also compared with the 2026-12-12 baseline. Verbatim
(both `compare` runs re-executed on the host after the session, observed
2026-12-21):

```
$ sh scripts/board-regression.sh compare docs/board-regression/reterminal-2026-12-21/summary.txt docs/board-regression/reterminal-2026-12-21.baseline
SAME: the summary matches the baseline
compare exit 0
$ sh scripts/board-regression.sh compare docs/board-regression/reterminal-2026-12-21/summary.txt docs/board-regression/reterminal-2026-12-12.baseline
SAME: the summary matches the baseline
compare exit 0
```

Known not-PASS legs and notes in the baseline:

- **Picture NOT-RUN, A1-A6:** no capture path — the KVM is away and nothing
  else captures the screen, so the run used `--capture none`. A run with
  working capture changes these legs and needs a new baseline. — observed
  2026-12-21.
- **No FAIL** in this run. — observed 2026-12-21.
- **A6 passes the log leg, but `still_busy=5,6`.** The row judges buffer
  release by `not_released` (commit `5c8ccd6`, read from source
  `scripts/board-scenarios.sh`), so it passes; the two on-screen buffers stay
  `Scanning` after the master loss, the behaviour plan #454 is about. —
  observed 2026-12-21.
- **A5 passes with no kernel WARNING this time:** the session added no dmesg
  line (722 before and after), unlike the 2026-12-12 run, which added 43 (the
  `__vc4_hvs_stop_channel` WARNING). No leg reads dmesg, so it is a comment in
  the baseline. — observed 2026-12-21.

## Comparison with earlier runs

### Against the 2026-12-12 reTerminal run (same board, same holds, same connector)

| Row | 2026-12-12 at `5d03f66` (observed 2026-12-12) | This run at `8d052963` (observed 2026-12-21) | Difference |
| --- | --- | --- | --- |
| row A1 | log/trace PASS, picture NOT-RUN; commit 1 latched 1 per run; `objects=19` | the same verdicts and counts | none |
| row A2 | log/trace PASS, picture NOT-RUN; 1800 frames, released 3598, 0 dropped; trace 10799 lines | the same | none |
| row A3 | log/trace PASS, picture NOT-RUN; TERM exit 0, KILL exit 137 | the same | none |
| row A4 | log/trace PASS, picture NOT-RUN; DeviceLost after 6883 us; trace 365 lines, device_lost 1 | the same; DeviceLost after 6668 us | 215 us in the DeviceLost time, timing noise (inferred); not judged by any leg |
| row A5 | log/trace PASS, picture NOT-RUN; 61 before / 1251 after; one kernel WARNING in `__vc4_hvs_stop_channel` at the start of the row (43 new dmesg lines) | the same counts; no WARNING, and the session added no dmesg line | the WARNING is absent this run; see "Defects seen" |
| row A6 | log/trace PASS, picture NOT-RUN; commit 3003 (err 1), relatched 1501, `still_busy=5,6` | the same | none |

Every verdict and every count is the same; `compare` against the 2026-12-12
baseline printed `SAME`. Between the two runs the harness binary changed
(1743624 bytes at `5d03f66`, 2184216 bytes at `8d052963`); neither the binary
nor the newer kernel-tip commits changed a verdict or a count (inferred from
the identical summaries). — observed 2026-12-21 compared with observed
2026-12-12.

### Against the 2026-12-19 A4/A6 session (same board, same boot)

Row A4 and row A6 ran there at `9db962f` with the same options; this run
repeats them at `8d052963` on the same boot. A4: identical verdicts and counts,
`first_attempt_us` 6615 there and 6668 here (timing noise, inferred). A6:
identical in every recorded value — `Platform(13)` after 0 ms, `Rejected` at
the second attempt, `still_busy=5,6`, `relatched=1501`, `crtc_active_end=true`,
trace 18014 lines with commit 3003 (ok 3002, err 1), released 6000. — observed
2026-12-21 compared with observed 2026-12-19 (quoted from
[`board-scenarios-a4-a6-reterminal-2026-12-19.md`](board-scenarios-a4-a6-reterminal-2026-12-19.md)).

## Result directory

[`board-regression/reterminal-2026-12-21/`](board-regression/reterminal-2026-12-21/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and
  the (empty) `*.trace-check.err`;
- `summary.txt` (the wrapper's summary) and `runner.txt` (the runner's stdout
  and exit status);
- `display-stop.txt` and `display-restore.txt`;
- `board-before.txt` and `board-after.txt` (`date -u`, connectors, `/tmp`,
  units, processes and the dmesg count before the run and after cleanup;
  `board-before.txt` also carries the `drm-holders.sh` output: `HOLDER none`
  and no `CLIENT` row with master `y`);
- `final-check.txt` (the final ssh check at 06:53:02 UTC) and
  `end-recheck.txt` (the read-only re-check at 07:00:11 UTC: user groups, the
  three dmesg WARNING lines, the dmesg count);
- the bundle
  [`scenarios-2026-12-21-regression-bcm2711.txt`](board-regression/reterminal-2026-12-21/scenarios-2026-12-21-regression-bcm2711.txt),
  with every row's `result.txt`, kernel `6.12.47+rpt-rpi-v8` and a relative
  command line.

Every fetched file was passed through `scripts/redact-board-log.sh`, which
changed none of them (sweep over the whole directory, `changed=0`). The bundle
step ran its own secrets check and passed. No picture exists, so none is
stored. Four files are not committed because of their size: `A2/rotate.trace`
(1152304 bytes, 10799 lines), `A5/modeset.trace` (836617 bytes, 7869 lines),
`A6/recovery.log` (279883 bytes, 3061 lines) and `A6/recovery.trace` (1926960
bytes, 18014 lines). Their sha256, sizes and line counts are in
[`omitted-files.sha256.txt`](board-regression/reterminal-2026-12-21/omitted-files.sha256.txt).
The first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/reterminal-2026-12-21/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files. The board name
`reterminal` in `summary.txt` (`BOARD reterminal`) is the repository's board
label, used the same way on 2026-12-11/12. — observed 2026-12-21.

## End state

The display was inactive before and after (display-guard stopped nothing, so
nothing had to be restored): `restore` printed `DISPLAY-GUARD none` and
`restore exit 0`, and all seven units were `inactive` after, as at found
([`display-restore.txt`](board-regression/reterminal-2026-12-21/display-restore.txt)).
`slint-launcher` stayed `disabled`. No `drm-harness`, `twoplane` or `probe`
process was running after (pgrep count 0). The connectors were unchanged
(`DSI-1 connected`, `HDMI-A-1 connected`, `HDMI-A-2 disconnected`,
`Writeback-1 connected`).

The work directory was removed and `/tmp` listed exactly the same 11 entries
(with `.` and `..`) as at found; `diff` of the two listings was empty
([`board-after.txt`](board-regression/reterminal-2026-12-21/board-after.txt);
[`board-before.txt`](board-regression/reterminal-2026-12-21/board-before.txt)).
dmesg held 722 lines at found and 722 after: the session added no kernel line.

A final ssh check at 06:53:02 UTC, after the cleanup, confirmed all of it
again: `/tmp` identical (no `/tmp/rg.*` directory left), the seven units
`inactive`, `slint-launcher` `disabled`, no compositor or harness process, the
four connectors as found, dmesg 722 lines
([`final-check.txt`](board-regression/reterminal-2026-12-21/final-check.txt)).
A read-only re-check at 07:00:11 UTC, after the host-side judging, found the
same state and the same three dmesg WARNING lines, all predating the session
([`end-recheck.txt`](board-regression/reterminal-2026-12-21/end-recheck.txt)).
The board is as it was found (observed 2026-12-21).

No package was installed, no module loaded, no unit enabled, disabled, started
or stopped, no DRM, udev, seat or boot configuration changed, and the board was
not rebooted.

## Defects seen (described, not fixed)

- **The KVM of this board is away**, so the picture leg cannot be filled: a
  farm-side state, not a repository one (the item's brief records it). Until a
  capture path exists, every reTerminal run leaves the picture legs NOT-RUN. —
  observed 2026-12-21.
- **No kernel WARNING at A5 this run**, unlike the 2026-12-12 run (one
  `__vc4_hvs_stop_channel+0x158/0x180 [vc4]` WARNING at the start of A5, 43
  new dmesg lines) and the 2026-12-19 session (the same WARNING during A6, at
  uptime 20660.88 s). The dmesg buffer holds three WARNING lines in total, all
  predating this run: two at boot in `drm_mode_object.c` (uptime 5.25 s) and
  the 2026-12-19 `__vc4_hvs_stop_channel` one (the last in the buffer;
  [`end-recheck.txt`](board-regression/reterminal-2026-12-21/end-recheck.txt)).
  This session added no dmesg line, so the WARNING did not fire for it.
  Whether that WARNING fires once per boot or on a particular HVS channel stop
  is not measured (carried from the 2026-12-19 page). No leg reads dmesg, so
  no verdict depends on it. — observed 2026-12-21.
- **The `trace:` line of `result.txt` hides the refused commit** in A6 (already
  recorded on 2026-12-03, 2026-12-08, 2026-12-11 and 2026-12-12): it says
  `commit=3002`, while the full trace has 3003 commits (`commit_err 1`, in
  `A6/recovery.trace-check`). — observed 2026-12-21.
- **A6 passes with the on-screen buffers still busy** (`still_busy=5,6`,
  `not_released=-`): the `not_released` rule (commit `5c8ccd6`, read from
  source), not a script bug (already recorded). — observed 2026-12-21.
- **`display-guard.sh` does not list `slint-launcher.service`** (already
  recorded on 2026-12-11/12). It is disabled, so nothing was missed. — observed
  2026-12-21.
- **The picture `WHY` text for `--capture none` is fixed** ("no capture path on
  this board"; already recorded on 2026-12-11/12). — observed 2026-12-21.
- **`Writeback-1` reads `connected` today** where the 2026-12-19 page recorded
  `unknown`; not examined (see "Display state before and after"). — observed
  2026-12-21.

## Not measured

- Every picture leg (see above): not measured, no capture path.
- The DSI-1 panel: not used in this run, not measured.
- The sink on HDMI-A-1: what it is, was not measured (only its mode list).
- `--provoke`, `--provoke-replaced`, `--provoke-caps-changed`: not run (not part
  of rows A1-A6 of the wrapper).
- The `Writeback-1` sysfs change: not examined.