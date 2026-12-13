# Board regression run: STM32MP257F-DK (STM32MP257, LTDC), no capture, observed 2026-12-11

This is the first X-05 board regression run on the STM32MP257F-DK. It was made with
[`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and pass
rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on
rows A1-A6 of [`board-scenarios.md`](board-scenarios.md). The run used
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board, and the
wrapper judged the fetched result on the host.

## Portability evidence only

This run is portability evidence (SoW §5.4: LTDC is a portability target; SoW §10:
hardware integration scenarios, structured traces and camera verification).
It never counts toward M1, M2 or M3.
M1 is the i.MX95 Linux run (plan #453), M2 the i.MX95
Zephyr comparison and M3 the AM62P run. No row of this page satisfies an acceptance
condition of those milestones, and none should be cited as doing so.

Tags: **observed 2026-12-11** (seen in this run; host `date -u`, because the board
clock is not NTP-synchronised, see "Session"), **observed 2026-12-08** (quoted from
the named earlier page), **read from source** (file named), **inferred** (a
conclusion, not seen), **not measured**.

## KVM attempt (eighth failure)

The task allowed one KVM capture attempt before the run. Observed 2026-12-11:

- **Date and time:** 2026-12-11, about 20:48 UTC (host `date -u` 20:48:11 just
  before, 20:48:23 just after).
- **Path:** the NanoKVM's MCP server leased for this item
  (`target:stm32mp257f-dk-display`).
- **Error text, verbatim** (the server failed to connect when the session started):
  `Dynamic Client Registration rejected (HTTP 404): not an MCP server of this turn's leases`.
- **The one attempt:** a tool search for the KVM's screenshot tool returned "No
  matching deferred tools found" and named the same connection failure. No KVM tool
  was registered, so no frame could be requested; no screenshot exists and
  `scripts/camera-check.py` was not run.
- **Count:** this is the **eighth** failure of the KVM path on this board. The
  seventh, on 2026-12-08 08:43 UTC, was an HTTP 404 from the MCP relay
  ([`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md), newest "KVM
  rehearsal" section). That file is not edited here.
- **Consequence:** the run used `--capture none`. Every picture leg is `NOT-RUN`.
  The reason on this page is **KVM capture failed (HTTP 404), see page**. The
  wrapper has no option for a custom reason, so the `WHY` lines of the summary say
  `no capture path on this board`. The baseline header carries the real reason.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `73af7b2` (`73af7b213c66`, tip of `main` that this item started from; `board-regression.sh bundle` there accepts `--soc stm32mp257`) | observed 2026-12-11 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 1640960 bytes, build 20:48:33-20:48:45 UTC | observed 2026-12-11 |
| Board | STM32MP257F-DK, ST OpenSTLinux Starter Package image (as in the lease description) | observed 2026-12-11 |
| Kernel | `6.6.129` (`uname -r` on the board), the same as on 2026-12-08 | observed 2026-12-11 |
| DRM device | `/dev/dri/card0` (the only card), driver `stm` | observed 2026-12-11 |
| Output | connector 32 `HDMI-A-1`, CRTC 41, current `1920x1080@60`, 10 modes listed | observed 2026-12-11 |
| Planes | kernel lease: primary 34, overlays 42,49, `objects=5`. Every two-planes, rotate, revoke and recovery run used planes 34 (bottom) and 42 (top) | observed 2026-12-11 |
| User | root (the lease's ssh login) | observed 2026-12-11 |
| Capture | none: the KVM attempt failed (see above), so no `--hook` was given | observed 2026-12-11 |
| Host times (UTC) | files copied 20:48:52; display stop about 20:48:55; runner 20:49:03-20:50:12; restore about 20:50:15; work directory removed about 20:50:25 | observed 2026-12-11 |
| Board clock | not NTP-synchronised: it printed `Tue Dec 8 16:20:11 UTC 2026` when the host said 2026-12-11 20:48:11, 3 days 4 h 28 min behind. The `host_start=`/`host_end=` values in `result.txt` and `runner.txt` (2026-12-08T16:20:57Z-16:22:06Z) are the board clock's, not the day of the run | observed 2026-12-11 |
| Board files | harness, `board-scenarios.sh` and `display-guard.sh` were copied to one `mktemp -d` directory under `/tmp` and removed at the end. `/tmp` was listed before the run (10 entries besides `.` and `..`). Right after cleanup it held the same entries except `demo_launcher.lock`, which the ST demo launcher removes when Weston stops; at 16:23:01 board time, with Weston back, the lock was there again and `/tmp` matched the list from before ([`board-after.txt`](board-regression/stm32mp257f-dk-2026-12-11/board-after.txt) is the list right after cleanup) | observed 2026-12-11 |

No package was installed and no module was loaded. The board was not rebooted.
No DRM, udev, seat or boot configuration was changed, on the board or on any farm
node, and vkms was not loaded. No console or reset was used. — observed 2026-12-11
(the commands of this run, listed under "Method").

## Display state before and after

Weston runs as `weston-graphical-session.service` (with `seatd-weston.service`).
`display-manager.service` is an alias of it (`systemctl show` printed
`Names=weston-graphical-session.service display-manager.service`), so
`display-guard.sh` found it through `display-manager.service` and stopping it stopped
Weston. `weston-graphical-session` and `seatd-weston` are not in the guard's
candidate list, so they were recorded in the same STATEFILE by hand (unit written
first, then `systemctl stop`), so that `display-guard.sh restore` starts and checks
them as well. Verbatim, observed 2026-12-11
([`display-stop.txt`](board-regression/stm32mp257f-dk-2026-12-11/display-stop.txt),
[`display-restore.txt`](board-regression/stm32mp257f-dk-2026-12-11/display-restore.txt);
board-clock times):

```
Tue Dec  8 16:20:52 UTC 2026
before: display-manager active
before: weston inactive
before: weston-graphical-session active
before: seatd-weston active
display-manager.service
detect exit 0
DISPLAY-GUARD stopped display-manager.service
stop exit 0
state file bytes: 24
manual stop weston-graphical-session.service exit 0
manual stop seatd-weston.service exit 0
after stop: weston-graphical-session inactive
after stop: seatd-weston inactive
display-manager.service
weston-graphical-session.service
seatd-weston.service
pgrep exit 1
```

```
Tue Dec  8 16:22:09 UTC 2026
DISPLAY-GUARD restored display-manager.service active
DISPLAY-GUARD restored weston-graphical-session.service active
DISPLAY-GUARD restored seatd-weston.service active
restore exit 0
after: display-manager active
after: weston-graphical-session active
after: seatd-weston active
HDMI-A-1 connected
harness processes: 0
compositor processes: 1
```

The display-guard restore verdict is **`restore exit 0`, all three stopped units
`restored ... active`**. `systemctl is-active display-manager
weston-graphical-session seatd-weston` printed `active` three times after cleanup
(`board-after.txt`) and again at 16:23:01 board time, when the demo launcher was
running again. Unlike 2026-12-08, `weston-graphical-session` was `active`, not
`failed`, before the run. The display state after the run matches the state as
found. — observed 2026-12-11.

## Method

Read from source: `scripts/board-regression-README.md`,
`scripts/board-scenarios-README.md`, `scripts/display-guard-README.md`. The runner
options are those of the 2026-12-08 STM32 run without the hook
([`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md)).
The commands, with the ssh destination written as `<board>` and the board work
directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'ls -a /tmp; mktemp -d /tmp/rg.XXXXXX'          # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/
ssh <board> -- 'sh $W/display-guard.sh detect; sh $W/display-guard.sh stop $W/display.state;
    for u in weston-graphical-session.service seatd-weston.service; do
      echo $u >> $W/display.state; systemctl stop $u; done'
ssh <board> -- 'cd $W && sh ./board-scenarios.sh --rows A1,A2,A3,A4,A5,A6 --hold 30 --trace \
    --out $W/scen ./drm-harness'
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scen RUNDIR/scenarios;  ssh <board> -- 'uname -r' > RUNDIR/kernel
ssh <board> -- 'rm -rf $W; ls -a /tmp; systemctl is-active ...'
# host: every fetched file through scripts/redact-board-log.sh (no file changed)
sh scripts/board-regression.sh judge RUNDIR --board stm32mp257f-dk --commit 73af7b2 \
    --date 2026-12-11 --source board --capture none --evidence EV --out summary.txt
BOARD_RUN_BUNDLE_DATE=2026-12-11 sh scripts/board-regression.sh bundle RUNDIR --soc stm32mp257 \
    --name regression-stm32mp257 --hostname <name> --out docs/board-regression/stm32mp257f-dk-2026-12-11/
sh scripts/board-regression.sh compare summary.txt docs/board-regression/stm32mp257f-dk-2026-12-11.baseline
```

- **Holds** (from the runner's output, observed 2026-12-11): A2 `--hold 30` (1800
  frames at the assumed 60 fps); every other hold the default `--seconds 3`. (observed 2026-12-11)
- **Picture leg.** `--capture none`, so the wrapper sets every picture leg to
  `NOT-RUN`. On this page that leg is recorded as **KVM capture failed (HTTP 404),
  see page**. Under the pass rule of [`board-regression.md`](board-regression.md), a
  row is PASS only if log, picture and trace all pass, and a missing leg does not
  pass. Rows A1-A6 are therefore `NOT-RUN` and not `PASS`, although their log and
  trace legs pass. — read from source (`scripts/board-regression-README.md`) and
  observed 2026-12-11.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/stm32mp257f-dk-2026-12-11/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 34,42 (bottom,top)`, 1 commit / 1 latched, observed 2026-12-11 | NOT-RUN: KVM capture failed (HTTP 404), see page, observed 2026-12-11 | PASS: 2 trace files ok, validate/commit/latched seen (5 lines each), observed 2026-12-11 | NOT-RUN (observed 2026-12-11) |
| A2 steady-state | PASS: 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-11 | NOT-RUN: KVM capture failed (HTTP 404), see page, observed 2026-12-11 | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-11 | NOT-RUN (observed 2026-12-11) |
| A3 stop-restart | PASS: TERM exit 0 (`stopped by SIGTERM or SIGINT during the hold, buffers released`), KILL exit 137, each after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-11 | NOT-RUN: KVM capture failed (HTTP 404), see page, observed 2026-12-11 | PASS: 4 trace files ok (KILL's needs shape only); all four have 5 lines, commit 1 latched 1, observed 2026-12-11 | NOT-RUN (observed 2026-12-11) |
| A4 lease-loss | PASS: `VERDICT revoke PASS 60 frames on planes 34,42, then revoked: DeviceLost once, buffers 3,6 released`; `on_screen=3,6`, `released=3,6`, first attempt `DeviceLost` after 6700 us, `still_busy=-`, observed 2026-12-11 | NOT-RUN: KVM capture failed (HTTP 404), see page, observed 2026-12-11 | PASS: 1 trace file, 365 lines, commit 60 latched 60 released 120 device_lost 1, observed 2026-12-11 | NOT-RUN (observed 2026-12-11) |
| A5 modeset | PASS: `1920x1080@60 -> 1920x1080@50: 61 commits latched before, 51 after the switch; 1920x1080@60 restored`, observed 2026-12-11 | NOT-RUN: KVM capture failed (HTTP 404), see page, observed 2026-12-11 | PASS: 1 trace file, 669 lines, commit 112 latched 112 released 220, observed 2026-12-11 | NOT-RUN (observed 2026-12-11) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=177`, `crtc_active_end=true`, observed 2026-12-11 | NOT-RUN: KVM capture failed (HTTP 404), see page, observed 2026-12-11 | PASS: 1 trace file, 2150 lines, commit 359 (ok 358, err 1), latched 358, released 712, observed 2026-12-11 | NOT-RUN (observed 2026-12-11) |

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
`scripts/board-regression-README.md`).

The runner summary, verbatim
([`runner.txt`](board-regression/stm32mp257f-dk-2026-12-11/runner.txt); board-clock
times), observed 2026-12-11:

```
A1 startup PASS host_start=2026-12-08T16:20:57Z host_end=2026-12-08T16:21:04Z host_seconds=7
A2 steady-state PASS host_start=2026-12-08T16:21:04Z host_end=2026-12-08T16:21:34Z host_seconds=30
A3 stop-restart PASS host_start=2026-12-08T16:21:34Z host_end=2026-12-08T16:21:53Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-08T16:21:53Z host_end=2026-12-08T16:21:57Z host_seconds=4
A5 modeset PASS host_start=2026-12-08T16:21:57Z host_end=2026-12-08T16:22:00Z host_seconds=3
A6 display-recovery PASS host_start=2026-12-08T16:22:00Z host_end=2026-12-08T16:22:06Z host_seconds=6
runner exit status: 0
```

### Compare against the baseline

[`stm32mp257f-dk-2026-12-11.baseline`](board-regression/stm32mp257f-dk-2026-12-11.baseline)
is the first STM32MP257F-DK baseline. It is this run's summary, with the known
not-PASS legs and their reasons as `#` lines. Verbatim, observed 2026-12-11:

```
$ sh scripts/board-regression.sh compare docs/board-regression/stm32mp257f-dk-2026-12-11/summary.txt docs/board-regression/stm32mp257f-dk-2026-12-11.baseline
SAME: the summary matches the baseline
compare exit 0
```

Known not-PASS legs in the baseline:

- **Picture NOT-RUN, A1-A6:** KVM capture failed (HTTP 404), see page (the eighth
  failure, above). A working capture path changes these legs and needs a new
  baseline. — observed 2026-12-11.
- **Known FAILs: none.** The A4 lease-loss FAIL of 2026-12-08 did not recur (next
  section). It is named in the baseline header, so that a recurrence is read
  against it.
- **A6 passes the log leg, but `still_busy=5,6`.** The row judges buffer release by
  `not_released`, so it passes; the last latched frame stays `Scanning` after the
  master loss, as on 2026-12-08 (`7,8` then). — observed 2026-12-11. The baseline
  records it as a comment, not as a FAIL, because the wrapper's verdict is PASS.

## A4 lease-loss: the 2026-12-08 FAIL did not recur

On 2026-12-08 at `eee299cb`, A4 failed four times out of four on this board with
`VERDICT revoke FAIL buffer 2 released after the revocation but was not on screen`
(`on_screen=3,6`, `released=2,5,3,6`): the harness's check that every released
buffer is in `on_screen` or `pending` failed. It was reported to plan 461. —
observed 2026-12-08
([`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md)).

On 2026-12-11 at `73af7b2`, A4 passed once (the only A4 run of this session):

```
before_revoke frames=60 releases=118 on_screen=3,6
revoke_result first_attempt=Err(Backend(DeviceLost)) first_attempt_us=6700 second_attempt=Err(Plan(UnknownOutput(OutputId(41)))) device_lost_events=1 released=3,6 still_busy=- outputs_after=0 planes_after=0 events=Released{buffer:BufferId(3)},Released{buffer:BufferId(6)},DeviceLost
VERDICT revoke PASS 60 frames on planes 34,42, then revoked: DeviceLost once, buffers 3,6 released
```

This is a **change against 2026-12-08**: `releases=118` before the revocation (116
then) and only the on-screen buffers 3,6 released after it (2,5,3,6 then). Kernel and
board image are unchanged, so the difference comes from the repository between
`eee299cb` and `73af7b2`, or from timing (whether a commit was still in flight at the
revocation). — inferred. Which one is **not measured**: no bisect and no repeated A4
runs were made, and `tools/drm-harness` is not read for a cause here. One PASS does
not show the FAIL is gone. Plan 461 should keep its report open until repeated runs
show it. The 2026-12-08 FAIL is a record of that run and is not edited away.

## Comparison with the 2026-12-08 scenario run

The earlier run used the same board, kernel and runner options (with a logger hook),
at `eee299cb`, without the wrapper
([`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md)).

| Row | 2026-12-08 at `eee299cb` (observed 2026-12-08) | 2026-12-11 at `73af7b2` (observed 2026-12-11) | Difference |
| --- | --- | --- | --- |
| row A1 | PASS, planes 34,42, trace 5 lines each | PASS, the same | none |
| row A2 | PASS, 1800 frames, 3598 releases, 0 dropped, trace 10799 lines | PASS, the same numbers | none |
| row A3 | PASS, TERM exit 0, KILL exit 137; KILL trace 1 line (header only) | PASS, the same exits; KILL trace 5 lines (commit 1, latched 1) | the KILL trace now holds the commit and the latch made before the kill, as on the Pi 4 on 2026-12-08. The trace leg needs only the shape of a KILL trace, so no verdict changes. Cause not measured |
| row A4 | FAIL, `released=2,5,3,6` with `on_screen=3,6` (released ⊆ on_screen ∪ pending violated), reported to plan 461 | PASS, `released=3,6` | FAIL to PASS, see the section above; one run, cause not measured |
| row A5 | PASS, 60 latched before / 51 after, trace 663 lines (111 commits) | PASS, 61 before / 51 after, trace 669 lines (112 commits) | one more commit before the switch (run timing, inferred; 2026-11-29 also had 112 and 669) |
| row A6 | PASS by `not_released`; `still_busy=7,8`; relatched 177; trace 2144 lines, commit 358 (ok 357, err 1) | PASS by `not_released`; `still_busy=5,6`; relatched 177; trace 2150 lines, commit 359 (ok 358, err 1) | one more frame before the loss (time-bounded run); the held buffers are again the last latched frame |
| Weston before | `weston-graphical-session` `failed` since 2026-12-04 | `active` | the session was running this time and was stopped and restored |

The picture leg was not judged in either run (the KVM failed both times). —
observed 2026-12-11 compared with observed 2026-12-08.

## Result directory

[`board-regression/stm32mp257f-dk-2026-12-11/`](board-regression/stm32mp257f-dk-2026-12-11/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and the
  (empty) `*.trace-check.err`;
- `summary.txt` (the wrapper's summary);
- `runner.txt` (the runner's stdout and exit status);
- `display-stop.txt` and `display-restore.txt`;
- `board-after.txt` (`/tmp` and the three units' `is-active` after cleanup);
- the bundle
  [`scenarios-2026-12-11-regression-stm32mp257.txt`](board-regression/stm32mp257f-dk-2026-12-11/scenarios-2026-12-11-regression-stm32mp257.txt),
  with every row's `result.txt`, kernel `6.6.129` and a relative command line.

Every file was passed through `scripts/redact-board-log.sh` and none changed.
`sh scripts/check-no-board-secrets.sh -- <every file of the directory>` printed
`check-no-board-secrets: clean (files)`. The bundle step ran its own secrets check
and passed. One file is not committed because of its size: `A2/rotate.trace`
(1119924 bytes); its sha256, size and line count are in
[`omitted-files.sha256.txt`](board-regression/stm32mp257f-dk-2026-12-11/omitted-files.sha256.txt).
The `A2/rotate.trace-check` counts are those of the full file. — observed 2026-12-11.

## Defects seen (described, not fixed)

- **`display-guard.sh` does not list `weston-graphical-session.service` or
  `seatd-weston.service`.** On this ST image it found Weston only through the
  `display-manager.service` alias; `seatd-weston` would be left running. The two
  units were added to the STATEFILE by hand. — observed 2026-12-11; read from source
  (`CANDIDATES` in `scripts/display-guard.sh`).
- **The wrapper has no way to give the reason of a `NOT-RUN` picture leg.** With
  `--capture none` it always writes `no capture path on this board`, which is not
  true here (there is a KVM; its relay fails). — observed 2026-12-11.
- **The `trace:` line of `result.txt` hides the refused commit** (already recorded
  on the Pi 4). In A6 it says `commit=358`, but the trace has 359 commits
  (`commit_err 1`). — observed 2026-12-11.
- **The board clock is three days behind** (no NTP), so every `host_start=` in the
  committed results carries a 2026-12-08 date. — observed 2026-12-11.
