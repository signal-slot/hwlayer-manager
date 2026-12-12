# Board regression run: OK3572-C (RK3572, VOP2), HDMI-A-1, no capture, observed 2026-12-12

This is the first X-05 board regression run on the Forlinx OK3572-C (SoC Rockchip
RK3572, display controller VOP2, DRM driver `rockchip`), plan #415 item
`ok3572-regress-fence`. It was made with
[`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and pass
rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on
rows A1-A6 of [`board-scenarios.md`](board-scenarios.md). The run used
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board, and the
wrapper judged the fetched result on the host. The layout follows
[`board-regression-reterminal-2026-12-11.md`](board-regression-reterminal-2026-12-11.md)
and [`board-regression-stm32mp257f-dk-2026-12-11.md`](board-regression-stm32mp257f-dk-2026-12-11.md)
(both capture none). The first, read-only session on this board is
[`observed/ok3572-c-2026-12-12.md`](observed/ok3572-c-2026-12-12.md); the in-fence
run of the same session is
[`fences/in-fence-ok3572-c-2026-12-12.md`](fences/in-fence-ok3572-c-2026-12-12.md).

## Portability evidence only

This run is portability evidence (SoW §10: hardware integration scenarios,
structured traces and camera verification). It never counts toward M1, M2 or M3.
M1 is the i.MX95 Linux run (plan #453), M2 the i.MX95 Zephyr comparison and M3 the
AM62P run. No row of this page satisfies an acceptance condition of those
milestones, and none should be cited as doing so.

Tags: **observed 2026-12-12** (seen in this run; board `date -u`), **read from
source** (file named), **inferred** (a conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `2764c8a` (`2764c8ae0472`, tip of `main` that this item started from; the working tree was clean) | observed 2026-12-12 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 1743624 bytes, sha256 `a73b1687bac11ef36ddbf4730cd4d8e46da2e2134c65fc321b955b62aee474f5` (the same on the board after the copy). `file(1)`: "ELF 64-bit LSB executable, ARM aarch64, ... statically linked, not stripped" | observed 2026-12-12 |
| Board | Forlinx OK3572-C, factory Buildroot 2025.02.7 image ([`observed/ok3572-c-2026-12-12.md`](observed/ok3572-c-2026-12-12.md)) | observed 2026-12-12 |
| Kernel | `6.12.58` (`uname -r` on the board), the Forlinx vendor kernel, the same as in the first session | observed 2026-12-12 |
| DRM device | `/dev/dri/card0`, driver `rockchip` (harness `session ... driver=rockchip`); no second card | observed 2026-12-12 |
| Output | `--connector HDMI-A-1` (connector 230), CRTC 94, 1920x1080, 20 modes listed. In the first session (earlier the same day) `HDMI-A-1` was `disconnected`; at the start of this session sysfs said `connected` and dmesg showed the HDMI PHY coming up about 2590 s after boot, so a sink was attached in between. What the sink is was not seen (no capture). `DSI-1` (1024x600, one mode, CRTC 141) was connected too and not selected: with one mode A5 would be BLOCKED there | observed 2026-12-12 |
| Planes | Every two-planes, rotate, revoke, modeset and recovery run used planes 59 (primary, bottom) and 149 (overlay, top). The A1 kernel lease held primary 59 and overlays 149, 167, 184 (`objects=6`) | observed 2026-12-12 |
| User | root (the only login of the factory image), over ssh | observed 2026-12-12 |
| Capture | **none.** No KVM or camera is attached to this board; no `--hook` was given and no `pictures.log` was written | observed 2026-12-12 |
| Serial console | leased as a fallback; the adapter was not reachable at the start (connect timed out) and connected after the run with nothing buffered. ssh held throughout, so it was not needed. Kernel messages were taken with `dmesg` over ssh ([`dmesg-new.txt`](board-regression/ok3572-c-2026-12-12/dmesg-new.txt)) | observed 2026-12-12 |
| Board time of the run | 05:09:59 (weston stopped) to 05:15:49 UTC (restore); work directory removed 05:16:48 UTC, after the in-fence run | observed 2026-12-12 |
| Board files | harness, `board-scenarios.sh` and `display-guard.sh` were copied to one `mktemp -d` directory under `/tmp` (shared with the in-fence run) and removed at the end. Afterwards `/tmp` held exactly the 5 entries (besides `.` and `..`) listed before the session ([`board-after.txt`](board-regression/ok3572-c-2026-12-12/board-after.txt)) | observed 2026-12-12 |

No package was installed and no module was loaded (`lsmod`: the same five modules
before and after). Nothing was mounted (debugfs was already mounted). The board was
not rebooted. No DRM, udev, seat or boot configuration was changed, on the board or
on any farm node, and vkms was not loaded. Starting weston again through its init
script rewrites `/var/log/weston.log` (the script pipes weston through `tee`), as
every boot does; no other file outside `/tmp` was written. — observed 2026-12-12.

## Display state before and after

The factory image has no systemd. Its compositor is weston, started at boot by the
init script `/etc/init.d/S49weston` (`start` runs weston in the background,
`stop` is `killall weston`); `weston-keyboard` and `weston-desktop-shell` are its
children. `display-guard.sh` only manages systemd units (read from source,
`scripts/display-guard.sh` header), so on this board it printed
`DISPLAY-GUARD no-systemd: units not managed` and stopped nothing. Weston was
therefore stopped and started by hand with its init script, and its processes were
checked over ssh. Verbatim, observed 2026-12-12
([`display-stop.txt`](board-regression/ok3572-c-2026-12-12/display-stop.txt),
[`display-restore.txt`](board-regression/ok3572-c-2026-12-12/display-restore.txt)):

```
Sat Dec 12 05:09:59 UTC 2026
before: weston processes: 1
before: /usr/bin/weston
before: tee /var/log/weston.log
before: /usr/libexec/weston-keyboard
before: /usr/libexec/weston-desktop-shell
DSI-1 connected
HDMI-A-1 connected
dmesg lines: 1225
detect exit 0
stoping weston... done.
S49weston stop exit 0
DISPLAY-GUARD no-systemd: units not managed
stop exit 0
state file bytes: 0
after stop: weston processes: 2
```

The last line counted the `pgrep -f weston` of the same ssh command line (its own
shell matched); `pgrep -a -f weston` two seconds later printed nothing (exit 1). —
observed 2026-12-12.

```
Sat Dec 12 05:15:49 UTC 2026
DISPLAY-GUARD no-systemd: units not managed
restore exit 0
S49weston start exit 0
after: weston running
after: weston running
after: weston-keyboard running
after: weston-desktop-shell running
DSI-1 connected
HDMI-A-1 connected
harness processes: 0
dmesg lines: 1277
```

(The first "after: weston" line is a duplicate check in the command, not a second
process.) The display-guard restore line is **`DISPLAY-GUARD no-systemd: units not
managed`, `restore exit 0`**: that line is not evidence that a display is active
again ([`board-regression.md`](board-regression.md) §5). The evidence that the
display state is restored is the hand check: weston, weston-keyboard and
weston-desktop-shell running again after `S49weston start`, both connectors
connected, no harness process. — observed 2026-12-12.

**State as found compared with the state after the run.** Before: weston and its two
clients running, `DSI-1` and `HDMI-A-1` connected, dmesg 1225 lines, `/tmp` 5
entries. After: the same processes running, the same connectors, `/tmp` the same.
dmesg had 1277 lines: the 52 new lines are VOP2, HDMI and DSI mode-set messages
(CRTC disable and enable, `1920x1080p60` and `1920x1080p50` on vp0, the DSI
`1024x600p56` on vp1 when weston came back); no WARNING, BUG or error line. —
observed 2026-12-12.

## Method

Read from source: `scripts/board-regression-README.md`,
`scripts/board-scenarios.sh`, `scripts/display-guard.sh`. The holds are those of
the reTerminal run. The commands, with the ssh destination written as `<board>` and
the board work directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'date -u; ls -la /tmp'; ssh <board> -- 'mktemp -d /tmp/fence.XXXXXX'   # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/
ssh <board> -- 'pgrep ...; sh $W/display-guard.sh detect; /etc/init.d/S49weston stop;
    sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- 'sh $W/board-scenarios.sh --device /dev/dri/card0 --connector HDMI-A-1 \
    --rows A1,A2,A3,A4,A5,A6 --hold 30 --seconds 25 --trace --out $W/scen $W/drm-harness'
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state;
    setsid /etc/init.d/S49weston start </dev/null >/dev/null 2>&1; sleep 5; pidof ...'
scp -r <board>:$W/scen RUNDIR/scenarios;  ssh <board> -- 'uname -r' > RUNDIR/kernel
# (the in-fence run of the same session followed here, then:)
ssh <board> -- 'rm -rf $W; date -u; ls -la /tmp'
# host: every fetched file through scripts/redact-board-log.sh (no file changed)
sh scripts/board-regression.sh judge RUNDIR --board ok3572-c --commit 2764c8a --date 2026-12-12 \
    --source board --capture none --width 1920 --height 1080 --evidence EV --out summary.txt
BOARD_RUN_BUNDLE_DATE=2026-12-12 sh scripts/board-regression.sh bundle RUNDIR --soc rk3572 \
    --name regression-rk3572 --hostname <name> --out docs/board-regression/ok3572-c-2026-12-12
sh scripts/board-regression.sh compare docs/board-regression/ok3572-c-2026-12-12/summary.txt \
    docs/board-regression/ok3572-c-2026-12-12.baseline
```

- **Holds** (from the runner's output, observed 2026-12-12): A2 `--hold 30` (1800
  frames at the runner's assumed 60 fps, read from source `scripts/board-scenarios.sh`); every other hold `--seconds 25`.
- **Picture leg.** `--capture none`, so the wrapper sets every picture leg to
  `NOT-RUN` with its fixed reason "no capture path on this board", which is true
  here. Under the pass rule of [`board-regression.md`](board-regression.md), a row
  is PASS only if log, picture and trace all pass, and a missing leg does not pass.
  All six rows are therefore `NOT-RUN` and not `PASS`, although their log and trace
  legs pass. — read from source (`scripts/board-regression-README.md`) and observed
  2026-12-12.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/ok3572-c-2026-12-12/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 59,149 (bottom,top)`, 1 commit / 1 latched; lease connector 230, CRTC 94, `objects=6`, observed 2026-12-12 | NOT-RUN: no capture path on this board, observed 2026-12-12 | PASS: 2 trace files ok, validate/commit/latched seen (5 lines each), observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |
| A2 steady-state | PASS: 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-12 | NOT-RUN: no capture path on this board, observed 2026-12-12 | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |
| A3 stop-restart | PASS: TERM exit 0 (`stopped by SIGTERM or SIGINT during the hold, buffers released`), KILL exit 137, each after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-12 | NOT-RUN: no capture path on this board, observed 2026-12-12 | PASS: 4 trace files ok (KILL's needs shape only); all four have 5 lines, commit 1 latched 1, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |
| A4 lease-loss | PASS: 60 frames on planes 59,149, then revoked; `first_attempt=Err(Backend(DeviceLost))` after 5506 us, DeviceLost once, buffers 3,6 released, `still_busy=-`, observed 2026-12-12 | NOT-RUN: no capture path on this board, observed 2026-12-12 | PASS: 1 trace file, 365 lines, commit 60 latched 60 released 120 device_lost 1, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |
| A5 modeset | PASS: 20 modes listed; `1920x1080@60 -> 1920x1080@50`, 61 commits latched before, 1251 after the switch, `1920x1080@60` restored; no kernel WARNING, observed 2026-12-12 | NOT-RUN: no capture path on this board, observed 2026-12-12 | PASS: 1 trace file, 7869 lines, commit 1312 latched 1312 released 2620, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |
| A6 display-recovery | PASS: master loss reported as `error:commit:Backend(Rejected)` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `crtc_active_after_loss=false`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=1500`, `crtc_active_end=true`, observed 2026-12-12 | NOT-RUN: no capture path on this board, observed 2026-12-12 | PASS: 1 trace file, 18009 lines, commit 3003 (ok 3001, err 2), latched 3001, released 5998, observed 2026-12-12 | NOT-RUN (observed 2026-12-12) |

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
`scripts/board-regression-README.md`). No row FAILed.

The runner summary, verbatim
([`runner.txt`](board-regression/ok3572-c-2026-12-12/runner.txt)), observed
2026-12-12. The `Killed` line is the shell's report of A3's intended SIGKILL run:

```
A1 startup PASS host_start=2026-12-12T05:10:09Z host_end=2026-12-12T05:10:59Z host_seconds=50
A2 steady-state PASS host_start=2026-12-12T05:10:59Z host_end=2026-12-12T05:11:29Z host_seconds=30
/tmp/fence.2DxgaK/board-scenarios.sh: line 538:  3417 Killed                  "$harness" $common --source master --seconds 600 $ta two-planes > "$log" 2>&1
A3 stop-restart PASS host_start=2026-12-12T05:11:29Z host_end=2026-12-12T05:14:00Z host_seconds=151
A4 lease-loss PASS host_start=2026-12-12T05:14:00Z host_end=2026-12-12T05:14:26Z host_seconds=26
A5 modeset PASS host_start=2026-12-12T05:14:26Z host_end=2026-12-12T05:14:53Z host_seconds=27
A6 display-recovery PASS host_start=2026-12-12T05:14:53Z host_end=2026-12-12T05:15:44Z host_seconds=51
runner exit status: 0
```

### Compare against the baseline

[`ok3572-c-2026-12-12.baseline`](board-regression/ok3572-c-2026-12-12.baseline)
is the first OK3572-C baseline. It is this run's summary, with the known not-PASS
legs and their reasons as `#` lines. Verbatim, observed 2026-12-12:

```
$ sh scripts/board-regression.sh compare docs/board-regression/ok3572-c-2026-12-12/summary.txt docs/board-regression/ok3572-c-2026-12-12.baseline
SAME: the summary matches the baseline
compare exit 0
```

Known not-PASS legs and notes in the baseline:

- **Picture NOT-RUN, A1-A6:** no KVM or camera is attached to this board. A run
  with a capture path changes these legs and needs a new baseline. — observed
  2026-12-12.
- **No FAIL** in this run. — observed 2026-12-12.
- **A6 passes the log leg, but `still_busy=5,6`.** The row judges buffer release
  by `not_released` (read from source, `scripts/board-scenarios.sh`), so it
  passes. The engine still leaves the two on-screen buffers `Scanning` after the
  master loss, the behaviour plan #454 is about. — observed 2026-12-12. The
  baseline records it as a comment, not as a FAIL.

## Comparison with other boards

This is the first regression run on the OK3572-C, so there is no earlier run of
this board to compare with. Against the other VOP2 board,
[`board-regression-nanopc-t6-2026-12-11.md`](board-regression-nanopc-t6-2026-12-11.md)
(RK3588, Armbian kernel `6.18.55-current-rockchip64`, kvm capture, observed
2026-12-11), the log and trace legs agree (all PASS); the picture leg was taken
there and not here. One difference in A6 is worth recording: on this kernel the
master loss is first reported at the commit (`error:commit:Backend(Rejected)`,
twice, trace `commit_err 2`). Every other committed A6 `result.txt` under
`docs/board-regression/` that has a `first=` value (the NanoPC-T6 and the
reTerminal among them) reports it at validate first
(`error:validate:Backend(Platform(13))`, then `error:commit:Backend(Rejected)`).
Both forms pass the row.
Why the vendor kernel reports it at the commit is not examined (inferred: the
`TEST_ONLY` check does not need master on this kernel, the real commit does). —
observed 2026-12-12, compared with observed 2026-12-11.

## Result directory

[`board-regression/ok3572-c-2026-12-12/`](board-regression/ok3572-c-2026-12-12/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and
  the (empty) `*.trace-check.err`;
- `summary.txt` (the wrapper's summary);
- `runner.txt` (the runner's stdout and exit status);
- `display-stop.txt` and `display-restore.txt`;
- `dmesg-new.txt` (the 52 dmesg lines added during the run);
- `board-after.txt` (`date -u` and `ls -la /tmp` after cleanup);
- the bundle
  [`scenarios-2026-12-12-regression-rk3572.txt`](board-regression/ok3572-c-2026-12-12/scenarios-2026-12-12-regression-rk3572.txt),
  with every row's `result.txt`, kernel `6.12.58` and a relative command line,
  written by `board-regression.sh bundle --soc rk3572` (item `scripts-rk3572`).

Every file was passed through `scripts/redact-board-log.sh`, which changed none
of them. The bundle step ran its own secrets check and passed. No picture exists,
so none is stored. Four files are not committed because of their size:
`A2/rotate.trace` (1123488 bytes), `A5/modeset.trace` (815637 bytes),
`A6/recovery.trace` (1878420 bytes) and `A6/recovery.log` (276563 bytes). Their
sha256, sizes and line counts are in
[`omitted-files.sha256.txt`](board-regression/ok3572-c-2026-12-12/omitted-files.sha256.txt).
The first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/ok3572-c-2026-12-12/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files. — observed 2026-12-12.

## Defects seen (described, not fixed)

- **`display-guard.sh` cannot manage this board's compositor.** The factory image
  has no systemd; weston is an init script (`S49weston`). The guard printed
  `no-systemd: units not managed` and the stop and restart were done by hand. A
  guard that knows SysV init scripts would make this part of the method. —
  observed 2026-12-12; read from source (`scripts/display-guard.sh`).
- **The `trace:` line of `result.txt` hides the refused commits** (already recorded
  on earlier pages). In A6 it says `commit=3001`, but the trace has 3003 commits
  (`commit_err 2`). — observed 2026-12-12.
- **A6 passes with the on-screen buffers still busy** (already recorded on earlier
  pages). The rule, not a script bug. — observed 2026-12-12.

## Not measured

- Every picture leg (see above): not measured.
- The DSI-1 panel: not used in this run, not measured.
- `--provoke`, `--provoke-replaced`, `--provoke-caps-changed`: not run (not part of
  rows A1-A6 of the wrapper).
