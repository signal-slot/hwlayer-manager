# Board regression rerun: Raspberry Pi 4 (BCM2711, vc4), no capture, observed 2026-12-21

This is the third X-05 board regression run on the Raspberry Pi 4. It repeats
[`board-regression-rpi4-2026-12-12.md`](board-regression-rpi4-2026-12-12.md) at the
current tip of `main` and compares the result with that run's baseline,
[`rpi4-2026-12-12.baseline`](board-regression/rpi4-2026-12-12.baseline). It was made
with [`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and pass
rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows
A1-A6 of [`board-scenarios.md`](board-scenarios.md), with
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board. The
wrapper judged the fetched result on the host. The layout follows the 2026-12-12 page.

## Portability evidence only

This run is portability evidence (SoW §5.4: the HVS backend is a portability
target; SoW §10: hardware integration scenarios, structured traces and camera
verification), a non-milestone result. It never counts toward M1, M2 or M3. M1 is the i.MX95 Linux run,
M2 the i.MX95 Zephyr comparison and M3 the AM62P run. No row of this page
satisfies an acceptance condition of those milestones, and none should be cited
as doing so.

Tags: **observed 2026-12-21** (seen in this run; board `date -u`, which showed
2026-12-21 throughout), **observed 2026-12-12** (quoted from the 2026-12-12 page or
its files), **read from source** (file or commit named), **inferred** (a
conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `148ef229e5f7` (tip of `main` that this item started from; the working tree was clean) | observed 2026-12-21 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit (the image had the toolchain; the build took 9 s), static `aarch64-unknown-linux-musl`, 2184216 bytes, sha256 `7bd7fd3cd85d5e75f386ec145652881414867c46c9e71fbb8a35bc1d5bd4ff45`. The same sha256 was printed by `sha256sum` on the board after the copy. `file(1)` reported "ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped" | observed 2026-12-21 |
| Harness against 2026-12-12 | 1743624 bytes, sha256 `a73b1687...` at `4d102c6` (observed 2026-12-12). This is a different binary: 39 commits touched the harness, the DRM crates, `composition-fd` or the three scripts since (read from source, `git rev-list --count 4d102c6..HEAD -- <those paths>`) | observed 2026-12-21 |
| Board | Raspberry Pi 4 Model B Rev 1.4 (`/proc/device-tree/model`) | observed 2026-12-21 |
| Kernel | `6.12.62+rpt-rpi-v8` (`uname -r` on the board), the same as on 2026-12-12 | observed 2026-12-21 |
| Boot | `uptime` read 15 min at 06:34:43 UTC and 22 min at 06:41:13 UTC, so the board booted at about 06:19 UTC, before this item. It has therefore been booted again since 2026-12-12; the systemd-private directory names in `/tmp` are new. This item did not reboot it | observed 2026-12-21; boot time inferred from uptime |
| DRM device | `/dev/dri/card1`, driver `vc4` (harness `session ... driver=vc4`); `card0` and `renderD128` are also present | observed 2026-12-21 |
| Output | connector 33 `HDMI-A-1`, CRTC 100, 1080x1080, `refresh_mhz=60069`, one mode (`1080x1080`), as on 2026-12-12 | observed 2026-12-21 |
| Planes | The kernel lease holds primary 89 and overlays 125-290 (step 11), `objects=19`. Every two-planes, rotate, revoke and recovery run used planes 89 (bottom) and 125 (top) | observed 2026-12-21 |
| User | an ordinary user; no `sudo` was used | observed 2026-12-21 |
| Capture | none. No camera or KVM is attached to the Pi 4, so no picture was taken and no `--hook` was given. **Picture leg: not observed** | observed 2026-12-21 |
| Serial console | leased, not used | observed 2026-12-21 |
| Board time of the run | `/tmp` listed 06:34:43; guard stop 06:35:17; rows 06:35:18 to 06:40:27; restore 06:40:31; work directory removed 06:40:41 UTC | observed 2026-12-21 |
| Board files | harness, `board-scenarios.sh` and `display-guard.sh` were copied to one `mktemp -d` directory under `/tmp`, and `chmod +x` was run on the three (scp drops the execute bit). The directory was removed at the end. `/tmp` held the same 8 entries before and after ([`board-before.txt`](board-regression/rpi4-2026-12-21/board-before.txt), [`board-after.txt`](board-regression/rpi4-2026-12-21/board-after.txt); the lists are identical apart from the `date -u` line) | observed 2026-12-21 |

No package was installed and no module was loaded. The board was not rebooted.
No DRM, udev, seat or boot configuration was changed, and vkms was not loaded. —
observed 2026-12-21 (the commands under "Method").

## Display state before and after

The board runs no display manager or compositor. `display-guard.sh detect` printed
nothing (exit 0). The state file was given as an absolute path under the work
directory in `/tmp` (`display-guard.sh` needs an absolute `/tmp` path, read from
source). `stop` found nothing to stop and `restore` had nothing to restore.
Verbatim ([`display-stop.txt`](board-regression/rpi4-2026-12-21/display-stop.txt),
[`display-restore.txt`](board-regression/rpi4-2026-12-21/display-restore.txt)),
observed 2026-12-21:

```
before: display-manager inactive
before: lightdm inactive
before: gdm inactive
before: sddm inactive
before: greetd inactive
before: weston inactive
pgrep exit 1
DISPLAY-GUARD none
stop exit 0
(state file bytes: 0)
```

```
DISPLAY-GUARD none
restore exit 0
after: display-manager inactive
after: lightdm inactive
after: gdm inactive
after: sddm inactive
after: greetd inactive
after: weston inactive
getty tty1 active
(dmesg lines: 513)
```

The display-guard restore verdict is **`DISPLAY-GUARD none`, `restore exit 0`**.
No unit was active, so none was stopped and none had to be restarted. `pgrep exit
1` before the run means no weston, labwc, wayfire, Xorg, sway, cage or drm-harness
process was running. The dmesg line count was taken after the run only (513), so
whether the run added a kernel message is **not measured** this time (on
2026-12-12 it was 522 before and after, observed 2026-12-12; the count now differs
because the board was rebooted, inferred). — observed 2026-12-21.

## End state, confirmed over ssh

At 06:41:13 UTC, after the work directory was removed, an ssh check printed:
kernel `6.12.62+rpt-rpi-v8`, uptime 22 min (no reboot), `/tmp` with the same 8
entries as before the run (10 lines of `ls -a` including `.` and `..`), the getty
of virtual console 1 `active`, and no weston, labwc, Xorg or drm-harness process
(`pgrep` exit 1). The board is as found. — observed 2026-12-21.

## Method

Read from source: `scripts/board-regression-README.md`,
`scripts/board-scenarios.sh`, `scripts/display-guard.sh`. The options are those of
the 2026-12-12 run. The commands, with the ssh destination written as `<board>` and
the board work directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'date -u; ls -a /tmp' > board-before.txt
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'   # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/
ssh <board> -- 'chmod +x $W/drm-harness $W/board-scenarios.sh $W/display-guard.sh; sha256sum $W/drm-harness; sh $W/display-guard.sh detect'
ssh <board> -- 'date -u; systemctl is-active ...; pgrep -x ...; sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- 'sh $W/board-scenarios.sh --device /dev/dri/card1 --rows A1,A2,A3,A4,A5,A6 \
    --hold 30 --seconds 25 --trace --out $W/scen $W/drm-harness'
ssh <board> -- 'date -u; ls -a $W; sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scen/. RUNDIR/scenarios/
ssh <board> -- 'cd $W/scen; sha256sum ./*/*'      # compared with the fetched copy: the same 46 sums
ssh <board> -- 'rm -rf $W; date -u; ls -a /tmp' > board-after.txt
# host: every committed file through scripts/redact-board-log.sh (no file changed)
sh scripts/board-regression.sh judge RUNDIR --board rpi4 --commit 148ef229e5f7 --date 2026-12-21 \
    --source board --capture none --width 1080 --height 1080 --evidence EV --out summary.txt
sh scripts/board-regression.sh compare summary.txt docs/board-regression/rpi4-2026-12-12.baseline
BOARD_RUN_BUNDLE_DATE=2026-12-21 sh scripts/board-regression.sh bundle RUNDIR --soc bcm2711 \
    --name regression-bcm2711 --hostname <name> --out docs/board-regression/rpi4-2026-12-21
```

- **Judge on the full tree.** `judge` ran on the full fetched run tree before the
  three large files were left out of the committed folder. — observed 2026-12-21.
- **Fetch check.** `sha256sum` of the 46 files of the run tree on the board and of
  the fetched copy gave the same list. — observed 2026-12-21.
- **Palette.** This tip's `board-scenarios.sh` writes a `palette` file (`harness`);
  the summary now carries a `PALETTE harness` line, which the 2026-12-12 summary
  did not have. `compare` ignores it (it printed SAME). — observed 2026-12-21.
- **Picture leg.** `--capture none`, so the wrapper sets every picture leg to
  `NOT-RUN` ("no capture path on this board"). Recorded here as **not observed**.
  A row is PASS only if log, picture and trace all pass, so rows A1-A4 and A6 are
  `NOT-RUN` although their log and trace legs pass. — read from source
  (`scripts/board-regression-README.md`) and observed 2026-12-21.
- **No connection drops** this time; ssh and scp worked throughout (the
  2026-12-12 run lost the link for ten minutes). — observed 2026-12-21.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/rpi4-2026-12-21/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 89,125 (bottom,top)`, 1 commit / 1 latched; lease record `lessee=1 connector=33 ... crtc=100 primary=89 ... objects=19`, observed 2026-12-21 | not observed (NOT-RUN: no camera or KVM attached), observed 2026-12-21 | PASS: 2 trace files, 5 lines each, commit 1 latched 1, observed 2026-12-21 | NOT-RUN (observed 2026-12-21) |
| A2 steady-state | PASS: 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-21 | not observed (NOT-RUN), observed 2026-12-21 | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-21 | NOT-RUN (observed 2026-12-21) |
| A3 stop-restart | PASS: TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`, KILL exit 137, each after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-21 | not observed (NOT-RUN), observed 2026-12-21 | PASS: 4 trace files, all 5 lines, commit 1 latched 1, observed 2026-12-21 | NOT-RUN (observed 2026-12-21) |
| A4 lease-loss | PASS: 60 frames on planes 89,125, then revoked; `first_attempt=Err(Backend(DeviceLost))`, DeviceLost once, buffers 3,6 released, `still_busy=-`, observed 2026-12-21 | not observed (NOT-RUN), observed 2026-12-21 | PASS: 1 trace file, 365 lines, commit 60 latched 60 released 120 device_lost 1, observed 2026-12-21 | NOT-RUN (observed 2026-12-21) |
| A5 modeset | BLOCKED: the connector offers only one mode (1080x1080@60); harness exit 3, observed 2026-12-21 | BLOCKED (row BLOCKED), observed 2026-12-21 | BLOCKED (row BLOCKED), observed 2026-12-21 | BLOCKED (observed 2026-12-21) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=1503`, `crtc_active_end=true`, observed 2026-12-21 | not observed (NOT-RUN), observed 2026-12-21 | PASS: 1 trace file, 18038 lines, commit 3007 (ok 3006, err 1), observed 2026-12-21 | NOT-RUN (observed 2026-12-21) |

The wrapper's per-row verdicts, verbatim
([`judge.txt`](board-regression/rpi4-2026-12-21/judge.txt)), observed 2026-12-21:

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
`scripts/board-regression-README.md`). No row FAILed.

The runner summary, verbatim
([`runner.txt`](board-regression/rpi4-2026-12-21/runner.txt)), observed 2026-12-21:

```
A1 startup PASS host_start=2026-12-21T06:35:18Z host_end=2026-12-21T06:36:09Z host_seconds=51
A2 steady-state PASS host_start=2026-12-21T06:36:09Z host_end=2026-12-21T06:36:39Z host_seconds=30
A3 stop-restart PASS host_start=2026-12-21T06:36:39Z host_end=2026-12-21T06:39:10Z host_seconds=151
A4 lease-loss PASS host_start=2026-12-21T06:39:10Z host_end=2026-12-21T06:39:36Z host_seconds=26
A5 modeset BLOCKED host_start=2026-12-21T06:39:36Z host_end=2026-12-21T06:39:36Z host_seconds=0
A6 display-recovery PASS host_start=2026-12-21T06:39:36Z host_end=2026-12-21T06:40:27Z host_seconds=51
runner exit status: 3
```

### Compare against the 2026-12-12 baseline

Verbatim ([`compare.txt`](board-regression/rpi4-2026-12-21/compare.txt)), observed
2026-12-21:

```
$ sh scripts/board-regression.sh compare docs/board-regression/rpi4-2026-12-21/summary.txt docs/board-regression/rpi4-2026-12-12.baseline
SAME: the summary matches the baseline
compare exit 0
```

**There was no change**: no `CHANGED` line. The new baseline
[`rpi4-2026-12-21.baseline`](board-regression/rpi4-2026-12-21.baseline) is this
run's summary with the known not-PASS legs as `#` lines; it holds the same verdicts
as the 2026-12-12 baseline, which is not edited. `compare` of the summary against
the new baseline also printed SAME (exit 0). — observed 2026-12-21.

Known not-PASS legs (unchanged since 2026-12-08):

- **Picture NOT-RUN, A1-A4 and A6:** not observed, no camera or KVM attached. —
  observed 2026-12-21.
- **A5 BLOCKED, all three legs:** the HDMI sink offers a single mode,
  1080x1080@60. The limit comes from the sink, not the driver (inferred, as on
  2026-12-03, 2026-12-08 and 2026-12-12).
- **A6 passes the log leg, but `still_busy=5,6`.** The row judges buffer release by
  `not_released`, so it passes (read from source, `scripts/board-scenarios.sh`).
  The two on-screen buffers stay `Scanning` after the master loss, the behaviour
  plan #454 is about. — observed 2026-12-21.

## Comparison with the 2026-12-12 Pi 4 run

Row by row. `result.txt` of each row was diffed against the 2026-12-12 one after
removing times and the work-directory name. — observed 2026-12-21 against observed
2026-12-12.

| Row | 2026-12-12 at `4d102c6` | 2026-12-21 at `148ef229e5f7` | Difference |
| --- | --- | --- | --- |
| row A1 | log/trace PASS, picture NOT-RUN; 1/1 per source, trace 5 lines each, lease line `objects=19` | the same | none except `host_seconds` 50 against 51 |
| row A2 | PASS/PASS, 1800 frames, 3598 releases, 0 dropped, trace 10799 lines | the same | none |
| row A3 | PASS/PASS; TERM exit 0, KILL exit 137; trace 5 lines each | the same | none |
| row A4 | PASS/PASS; DeviceLost, buffers 3,6 released, trace 365 lines | the same | none except `host_seconds` 27 against 26. The `result.txt` of this row does not carry the DeviceLost latency on this tip, so the 8909 us of 2026-12-12 is not compared (not measured) |
| row A5 | BLOCKED, one mode | BLOCKED, the same | none |
| row A6 | PASS/PASS; `still_busy=5,6`; relatched 1502; trace 18032 lines, commit 3006 (ok 3005, err 1) | the same verdicts and engine state; relatched 1503; trace 18038 lines, commit 3007 (ok 3006, err 1) | one frame more in the second run (the run is time-bounded, 25 s); 2026-12-12 saw one fewer than 2026-12-08 (inferred: timing, not a behaviour change) |

No log, trace or row verdict changed, and the picture leg was not taken in either
run. — observed 2026-12-21 compared with observed 2026-12-12.

### Commits since the 2026-12-12 run

39 commits touched `crates/composition-drm`, `crates/composition-fd`,
`tools/drm-harness`, `scripts/board-scenarios.sh`, `scripts/board-regression.sh` or
`scripts/display-guard.sh` since `4d102c6` (read from source: `git log`). Their
subjects are fence producers and sources (vgem, panthor, v3d), the F2 judge fix
`2048e55a`, AFBC and plane_commit probes, a `--palette` option (`d6722b7e`,
`13978c5a`), and `display-guard` and `board-regression.sh` changes
(`board-scenarios.sh` +13 lines, `board-regression.sh` +431, `display-guard.sh`
+178 in the diffstat). No A1-A6 verdict changed on the board (observed
2026-12-21). Which commit has what effect on the A1-A6 evidence lines was not walked
commit by commit this time (not measured); the only visible evidence-level change is
the `PALETTE harness` summary line and the `palette` file.

## Result directory

[`board-regression/rpi4-2026-12-21/`](board-regression/rpi4-2026-12-21/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and the
  (empty) `*.trace-check.err`;
- `summary.txt`, `judge.txt`, `compare.txt` and `runner.txt`;
- `display-stop.txt` and `display-restore.txt`;
- `board-before.txt` and `board-after.txt`;
- the bundle
  [`scenarios-2026-12-21-regression-bcm2711.txt`](board-regression/rpi4-2026-12-21/scenarios-2026-12-21-regression-bcm2711.txt),
  made by `board-regression.sh bundle --soc bcm2711` (exit 0).

Every file was passed through `scripts/redact-board-log.sh`, which changed none of
them. `sh scripts/check-no-board-secrets.sh` printed
`check-no-board-secrets: clean (files)` for the directory and the baseline. Three
files are not committed because of their size: `A2/rotate.trace` (1130688 bytes),
`A6/recovery.trace` (1893503 bytes) and `A6/recovery.log` (278842 bytes). Their
sha256, sizes and line counts are in
[`omitted-files.sha256.txt`](board-regression/rpi4-2026-12-21/omitted-files.sha256.txt);
the first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/rpi4-2026-12-21/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files; judging the committed
folder alone would fail the A2 and A6 trace legs for the missing traces (inferred,
not run). — observed 2026-12-21.

## Defects seen (described, not fixed)

- **The `trace:` line of `result.txt` hides the refused commit** (recorded on
  2026-12-03, 08 and 12). In A6 it says `commit=3006`, but the trace has 3007
  commits (`commit_err 1`). — observed 2026-12-21.
- **A6 passes with the on-screen buffers still busy** (already recorded). The rule,
  not a script bug. — observed 2026-12-21.
- **The summary has a new `PALETTE` line** that the 2026-12-12 baseline lacks;
  `compare` does not mind, but a future strict diff of the two files would show it.
  — observed 2026-12-21.

## Not measured

- Every picture leg: no capture path, not observed.
- A5 on a sink with more than one mode.
- dmesg growth during the run (counted after the run only).
- `--provoke*` runs and the in-fence scenarios F1-F4: not part of rows A1-A6, not
  run here.
