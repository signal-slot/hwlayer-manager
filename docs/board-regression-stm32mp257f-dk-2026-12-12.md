# Board regression run: STM32MP257F-DK (STM32MP257, LTDC), no capture, observed 2026-12-12

This is the second X-05 board regression run on the STM32MP257F-DK, a rerun at the tip
of `main` compared with the first one
([`board-regression-stm32mp257f-dk-2026-12-11.md`](board-regression-stm32mp257f-dk-2026-12-11.md),
baseline
[`stm32mp257f-dk-2026-12-11.baseline`](board-regression/stm32mp257f-dk-2026-12-11.baseline)).
It was made with [`scripts/board-regression.sh`](../scripts/board-regression.sh)
(method and pass rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows
A1-A6 of [`board-scenarios.md`](board-scenarios.md). The run used
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board, and the
wrapper judged the fetched result on the host.

## Portability evidence only

This run is portability evidence (SoW §5.4: LTDC is a portability target; SoW §10:
hardware integration scenarios, structured traces and camera verification).
It counts toward none of M1, M2 or M3. M1 is the i.MX95 Linux run, M2 the i.MX95
Zephyr comparison and M3 the AM62P run. No row of this page satisfies an acceptance
condition of those milestones, and none should be cited as doing so.

Tags: **observed 2026-12-12** (seen in this run; the date is the host's `date -u`,
because the board clock is not NTP-synchronised, see "Session"), **observed
2026-12-11** (quoted from the 2026-12-11 page), **read from source** (file or commit
named), **inferred** (a conclusion, not seen), **not measured**.

## KVM rehearsal: failed again, so the picture legs are NOT-RUN

The rehearsal was made first, before Weston was stopped, and is recorded in
[`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md), section "KVM rehearsal
(2026-12-12) 07:55 UTC (tenth overall)". Observed 2026-12-12:

- **Date and time:** 2026-12-12, host `date -u` 07:55:52 just before and 07:55:53
  just after.
- **Path:** the NanoKVM's MCP server leased for this item
  (`target:stm32mp257f-dk-display`).
- **Error text, verbatim** (the server failed to connect when the session started):
  `Dynamic Client Registration rejected (HTTP 404): not an MCP server of this turn's leases`.
- **The attempt:** two tool searches for the KVM's screenshot tool (`screenshot`,
  `+kvm cube_screenshot`) returned "No matching deferred tools found" and named the
  same connection failure. No KVM tool was registered, so no frame could be requested;
  no screenshot exists and `scripts/camera-check.py` was not run.
- **Count:** the **tenth** failed attempt of the KVM path on this board (seven
  rehearsal sections up to 2026-12-08, the 2026-12-11 attempt on the earlier page, the
  2026-12-12 03:44 rehearsal, and this one). The task that asked for this run called
  it the eighth; that count predates the last two attempts.
- **Consequence:** the run used `--capture none`, and no picture hook was given. Every
  picture leg is `NOT-RUN`, as on 2026-12-11. The reason on this page is **KVM
  capture failed (HTTP 404), see page**; the wrapper has no option for a custom
  reason, so the `WHY` lines of the summary say `no capture path on this board`.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `6c22fef` (`6c22fef07889`, the tip of `main` this item started from) | observed 2026-12-12 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, build 07:56:02-07:56:13 UTC | observed 2026-12-12 |
| Harness on the host | 1743624 bytes, sha256 `a73b1687bac11ef36ddbf4730cd4d8e46da2e2134c65fc321b955b62aee474f5` | observed 2026-12-12 |
| Harness on the board | 1743624 bytes, sha256 `a73b1687bac11ef36ddbf4730cd4d8e46da2e2134c65fc321b955b62aee474f5` (`stat`, `sha256sum` in the work directory after the copy): the same file | observed 2026-12-12 |
| Harness size against 2026-12-11 | 1640960 bytes at `73af7b2`, +102664 bytes now. The in-fence code of `e138d6f6`, `476a7b53`, `7829dc43` and `bfe6b44e` is compiled in | observed 2026-12-12 (size); inferred (cause) |
| Board | STM32MP257F-DK, ST OpenSTLinux Starter Package image (as in the lease description) | observed 2026-12-12 |
| Kernel | `6.6.129` (`uname -r` on the board), the same as on 2026-12-11 | observed 2026-12-12 |
| DRM device | `/dev/dri/card0`, connector 32 `HDMI-A-1`, CRTC 41, current `1920x1080@60`, 10 modes listed (A5 `result.txt`) | observed 2026-12-12 |
| Planes | kernel lease: primary 34, overlays 42,49, `objects=5`. Every two-planes, rotate, revoke and recovery run used planes 34 (bottom) and 42 (top) | observed 2026-12-12 |
| User | root (the lease's ssh login) | observed 2026-12-12 |
| Capture | none: the rehearsal failed (above), so no `--hook` was given | observed 2026-12-12 |
| Host times (UTC) | work directory made 07:56:14; files copied 07:56:17; display stop 07:56:23; runner 07:56:28-07:57:37; restore 07:57:41; results fetched and work directory removed 07:57:58 | observed 2026-12-12 |
| Board clock | not NTP-synchronised: it printed `Wed Dec  9 03:28:09 UTC 2026` when the host said 2026-12-12 07:56:14, 3 days 4 h 28 min behind (the same offset as on 2026-12-11). The `host_start=`/`host_end=` values in `result.txt` and `runner.txt` (2026-12-09T03:28:23Z-03:29:32Z) are the board clock's, not the day of the run | observed 2026-12-12 |
| Board files | harness, `board-scenarios.sh` and `display-guard.sh` were copied to one `mktemp -d` directory under `/tmp` and removed at the end. `/tmp` was listed before (10 entries besides `.` and `..`, `demo_launcher.lock` among them) and after cleanup (with Weston back): the same 10 entries ([`board-after.txt`](board-regression/stm32mp257f-dk-2026-12-12/board-after.txt)) | observed 2026-12-12 |
| Reset, console | not used; the board did not hang | observed 2026-12-12 |

No package was installed and no module was loaded. The board was not rebooted.
No DRM, udev, seat or boot configuration was changed, on the board or on any farm
node, and vkms was not loaded. — observed 2026-12-12 (the commands of this run,
listed under "Method").

## Display state before and after

As on 2026-12-11, Weston runs as `weston-graphical-session.service` (with
`seatd-weston.service`); `display-guard.sh` found it through its alias
`display-manager.service`. The two units the guard does not list were recorded in
the STATEFILE by hand (unit written first, then `systemctl stop`), so that
`display-guard.sh restore` starts and checks them too (§5 of
[`board-regression.md`](board-regression.md)). Verbatim, observed 2026-12-12
([`display-stop.txt`](board-regression/stm32mp257f-dk-2026-12-12/display-stop.txt),
[`display-restore.txt`](board-regression/stm32mp257f-dk-2026-12-12/display-restore.txt);
board-clock times):

```
Wed Dec  9 03:28:18 UTC 2026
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
Wed Dec  9 03:29:35 UTC 2026
DISPLAY-GUARD restored display-manager.service active
DISPLAY-GUARD restored weston-graphical-session.service active
DISPLAY-GUARD restored seatd-weston.service active
restore exit 0
after: display-manager active
after: weston-graphical-session active
after: seatd-weston active
card0-HDMI-A-1 connected
harness processes: 0
compositor processes: 1
```

The display-guard restore verdict is **`restore exit 0`, all three stopped units
`restored ... active`**. `systemctl is-active display-manager
weston-graphical-session seatd-weston` printed `active` three times after cleanup
(`board-after.txt`). The display state after the run matches the state as found. —
observed 2026-12-12. (The connector line now prints the sysfs name
`card0-HDMI-A-1`; the 2026-12-11 command printed it without the card prefix. Only
the printing command differs.)

## Method

Read from source: `scripts/board-regression-README.md`,
`scripts/board-scenarios-README.md`, `scripts/display-guard-README.md`. The runner
options are those of the 2026-12-11 run. The commands, with the ssh destination
written as `<board>` and the board work directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'ls -a /tmp; mktemp -d /tmp/rg.XXXXXX'          # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/
ssh <board> -- 'sha256sum $W/drm-harness; stat -c %s $W/drm-harness'
ssh <board> -- 'sh $W/display-guard.sh detect; sh $W/display-guard.sh stop $W/display.state;
    for u in weston-graphical-session.service seatd-weston.service; do
      echo $u >> $W/display.state; systemctl stop $u; done'
ssh <board> -- 'cd $W && sh ./board-scenarios.sh --rows A1,A2,A3,A4,A5,A6 --hold 30 --trace \
    --out $W/scen ./drm-harness'
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scen RUNDIR/scenarios;  ssh <board> -- 'uname -r' > RUNDIR/kernel
ssh <board> -- 'rm -rf $W; ls -a /tmp; systemctl is-active ...'
# host: every fetched file through scripts/redact-board-log.sh (51 files, none changed)
sh scripts/board-regression.sh judge RUNDIR --board stm32mp257f-dk --commit 6c22fef \
    --date 2026-12-12 --source board --capture none --evidence EV --out summary.txt
BOARD_RUN_BUNDLE_DATE=2026-12-12 sh scripts/board-regression.sh bundle RUNDIR --soc stm32mp257 \
    --name regression-stm32mp257 --hostname <name> --out docs/board-regression/stm32mp257f-dk-2026-12-12/
sh scripts/board-regression.sh compare summary.txt docs/board-regression/stm32mp257f-dk-2026-12-11.baseline
```

- **Holds** (from the runner's output, observed 2026-12-12): A2 `--hold 30` (1800
  frames at the assumed 60 fps); every other hold the default `--seconds 3`. (observed 2026-12-12)
- **Picture leg.** `--capture none`, so the wrapper sets every picture leg to
  `NOT-RUN`. A row is PASS only if log, picture and trace all pass, and a missing leg
  does not pass, so rows A1-A6 are `NOT-RUN`, not `PASS`, although their log and
  trace legs pass. — read from source (`scripts/board-regression-README.md`) and
  observed 2026-12-12.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/stm32mp257f-dk-2026-12-12/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 34,42 (bottom,top)`, 1 commit / 1 latched, observed 2026-12-12 | NOT-RUN: KVM capture failed (HTTP 404), see page, not measured | PASS: 2 trace files ok, 5 lines each, observed 2026-12-12 | NOT-RUN |
| A2 steady-state | PASS: 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-12 | NOT-RUN: as A1, not measured | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-12 | NOT-RUN |
| A3 stop-restart | PASS: TERM exit 0 (`stopped by SIGTERM or SIGINT during the hold, buffers released`), KILL exit 137, each after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-12 | NOT-RUN: as A1, not measured | PASS: 4 trace files ok, all 5 lines, commit 1 latched 1 (KILL's too), observed 2026-12-12 | NOT-RUN |
| A4 lease-loss | PASS: `VERDICT revoke PASS 60 frames on planes 34,42, then revoked: DeviceLost once, buffers 3,6 released`; `before_revoke ... releases=118 on_screen=3,6`, `released=3,6`, first attempt `DeviceLost` after 6610 us, `still_busy=-`, observed 2026-12-12 | NOT-RUN: as A1, not measured | PASS: 1 trace file, 365 lines, commit 60 latched 60 released 120 device_lost 1, observed 2026-12-12 | NOT-RUN |
| A5 modeset | PASS: `1920x1080@60 -> 1920x1080@50: 61 commits latched before, 51 after the switch; 1920x1080@60 restored`, observed 2026-12-12 | NOT-RUN: as A1, not measured | PASS: 1 trace file, 669 lines, commit 112 latched 112 released 220, observed 2026-12-12 | NOT-RUN |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=177`, `crtc_active_end=true`, observed 2026-12-12 | NOT-RUN: as A1, not measured | PASS: 1 trace file, 2150 lines, commit 359 (ok 358, err 1), latched 358, released 712, observed 2026-12-12 | NOT-RUN |

Every cell is observed 2026-12-12.

These runs never count toward M1, M2 or M3 (portability evidence only).

The wrapper's per-row verdicts, verbatim (stdout of `judge`,
[`judge.txt`](board-regression/stm32mp257f-dk-2026-12-12/judge.txt)), observed
2026-12-12:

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
([`runner.txt`](board-regression/stm32mp257f-dk-2026-12-12/runner.txt); board-clock
times), observed 2026-12-12:

```
A1 startup PASS host_start=2026-12-09T03:28:23Z host_end=2026-12-09T03:28:29Z host_seconds=6
A2 steady-state PASS host_start=2026-12-09T03:28:29Z host_end=2026-12-09T03:28:59Z host_seconds=30
A3 stop-restart PASS host_start=2026-12-09T03:28:59Z host_end=2026-12-09T03:29:18Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-09T03:29:18Z host_end=2026-12-09T03:29:23Z host_seconds=5
A5 modeset PASS host_start=2026-12-09T03:29:23Z host_end=2026-12-09T03:29:25Z host_seconds=2
A6 display-recovery PASS host_start=2026-12-09T03:29:25Z host_end=2026-12-09T03:29:32Z host_seconds=7
runner exit status: 0
```

### Compare against the 2026-12-11 baseline

Verbatim ([`compare.txt`](board-regression/stm32mp257f-dk-2026-12-12/compare.txt)),
observed 2026-12-12:

```
$ sh scripts/board-regression.sh compare <summary> docs/board-regression/stm32mp257f-dk-2026-12-11.baseline
SAME: the summary matches the baseline
compare exit 0
```

**No verdict changed.** There is no `CHANGED` line: every leg and every row of A1-A6
is the same as at `73af7b2` (log PASS, picture NOT-RUN, trace PASS, row NOT-RUN). The
new baseline
[`stm32mp257f-dk-2026-12-12.baseline`](board-regression/stm32mp257f-dk-2026-12-12.baseline)
is this run's summary with the known not-PASS legs as `#` lines; `compare` of the
summary against it also prints `SAME`. The 2026-12-11 baseline is not edited.

## Commits since 73af7b2 and why no verdict moved

`git log --oneline 73af7b2..HEAD -- crates/composition-drm tools/drm-harness
scripts/board-scenarios.sh scripts/board-regression.sh scripts/display-guard.sh`,
verbatim (read from source, 2026-12-12):

```
fda237d4 scripts: accept --soc rk3572 in board-regression, board-run-bundle, drm-dmesg-scan, fixture-provenance
6fa57650 display-guard: explicit no-systemd record on stop and restore
5ebeee4d drm-harness: fence docs say no board run yet, not no vkms run
e138d6f6 drm-harness: in-fence scenarios F1-F4
ac919e20 composition-drm test: name tests/data sources in downscale_ladder provenance comments
7829dc43 drm-harness: bad in-fence descriptor cases
476a7b53 drm-harness: verdict logic for the in-fence scenarios
bfe6b44e drm-harness: fence-source decision rule
87049bb3 Name tests/data/ in the downscale ladder fixture provenance comments
```

| Commit(s) | What changed (read from source, `git show --stat`) | Effect on rows A1-A6 |
| --- | --- | --- |
| `e138d6f6`, `476a7b53`, `7829dc43`, `bfe6b44e` (X-10 in-fence) | new `tools/drm-harness` modules `fences.rs`, `fence_judge.rs`, `fence_badfd.rs`, `fence_source.rs` and their tests; `main.rs` gains the fence scenarios, the `fences` group and the options `--fence-source`, `--hold-ms`, `--repeats`, `--latch-timeout-ms`; `trace.rs` only makes `now_ns()` `pub(crate)` | none seen. The help text of `main.rs` says the fence group is "not run by all", and `board-scenarios.sh` (unchanged since `73af7b2`) does not call the fence scenarios, so A1-A6 run the same scenarios as before (read from source). The binary grew by 102664 bytes (observed); every A1-A6 number is the same as on 2026-12-11 except the timing noted below. The fence scenarios themselves were **not run** on this board here (not part of X-05) |
| `5ebeee4d` | `tools/drm-harness/README.md` only | none (documentation) |
| `6fa57650` (display-guard) | `display-guard.sh` prints `DISPLAY-GUARD no-systemd: units not managed` when `systemctl` is missing; with systemd the path is unchanged | none: this board has systemd, and the stop and restore output is line for line that of 2026-12-11 (observed 2026-12-12) |
| `fda237d4` | `board-regression.sh` accepts `--soc rk3572` | none: this run used `--soc stm32mp257` |
| `ac919e20`, `87049bb3` | comments in `crates/composition-drm` tests | none (test comments; the harness's library code is unchanged) |

Differences below the verdicts, against 2026-12-11 (observed 2026-12-12 compared with
observed 2026-12-11):

- **A4:** first attempt `DeviceLost` after 6610 us (6700 us then); everything else (observed 2026-12-12)
  is the same, `releases=118`, `released=3,6` = `on_screen=3,6`. This is the second
  A4 PASS in a row at the wrapper's runs; the 2026-12-08 FAIL did not recur. One run
  per session; the cause of the 2026-12-08 FAIL is still **not measured**.
- **Trace byte sizes** are slightly larger (A1 589 bytes per file, 584 then; A2
  1130687, 1119924 then) with the same line counts. The `t0=` and `t=` values are
  larger (board uptime: `t0=41579741344475` now, `t0=1534475565800` then), so each
  timestamp has more digits. — inferred from the first lines of `A1/master.trace` of
  both runs.
- **Run times** of A1, A4, A5, A6 differ by one second (board-clock seconds).
- **A6** `still_busy=5,6`, `relatched=177`, commit 359 (ok 358, err 1): the same as
  on 2026-12-11.

## Result directory

[`board-regression/stm32mp257f-dk-2026-12-12/`](board-regression/stm32mp257f-dk-2026-12-12/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and the
  (empty) `*.trace-check.err`;
- `summary.txt` (the wrapper's summary), `judge.txt` (its stdout and exit status),
  `compare.txt` (compare against the 2026-12-11 baseline and its exit status);
- `runner.txt` (the runner's stdout and exit status);
- `display-stop.txt` and `display-restore.txt`;
- `board-after.txt` (`/tmp` and the three units' `is-active` after cleanup);
- the bundle
  [`scenarios-2026-12-12-regression-stm32mp257.txt`](board-regression/stm32mp257f-dk-2026-12-12/scenarios-2026-12-12-regression-stm32mp257.txt),
  with every row's `result.txt`, kernel `6.6.129` and a relative command line.

Every fetched file was passed through `scripts/redact-board-log.sh` and none
changed. `sh scripts/check-no-board-secrets.sh -- <every file of the directory>`
printed `check-no-board-secrets: clean (files)`. The bundle step ran its own secrets
check and passed. One file is not committed because of its size: `A2/rotate.trace`
(1130687 bytes); its sha256, size and line count are in
[`omitted-files.sha256.txt`](board-regression/stm32mp257f-dk-2026-12-12/omitted-files.sha256.txt).
The `A2/rotate.trace-check` counts are those of the full file. — observed 2026-12-12.

## Defects seen (described, not fixed)

The defects listed on the 2026-12-11 page are still present (observed 2026-12-12):
`display-guard.sh` does not list `weston-graphical-session.service` or
`seatd-weston.service` (read from source, `CANDIDATES`, unchanged by `6fa57650`); the
wrapper has no way to give the reason of a `NOT-RUN` picture leg; the `trace:` line
of A6's `result.txt` says `commit=358` while the trace has 359 commits
(`commit_err 1`); the board clock is three days behind. New:

- **The KVM path of this board has now failed ten times**, the last three with
  `Dynamic Client Registration rejected (HTTP 404): not an MCP server of this turn's
  leases`. The picture legs of this board cannot move from `NOT-RUN` until the KVM's
  MCP server connects in a lease. — observed 2026-12-12.
