# Board regression run: STM32MP257F-DK (STM32MP257, LTDC), no capture, observed 2026-12-15

This is the third X-05 board regression run on the STM32MP257F-DK, a rerun at the
integration tip compared with the second one
([`board-regression-stm32mp257f-dk-2026-12-12.md`](board-regression-stm32mp257f-dk-2026-12-12.md),
baseline
[`stm32mp257f-dk-2026-12-12.baseline`](board-regression/stm32mp257f-dk-2026-12-12.baseline)).
It was made with [`scripts/board-regression.sh`](../scripts/board-regression.sh)
(method and pass rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows
A1-A6 of [`board-scenarios.md`](board-scenarios.md), with
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board; the wrapper
judged the fetched result on the host. The point of the rerun is to check the commits to
`crates/composition-drm` and `crates/composition-fd` since the last baselines.

## Portability evidence only

This run is portability evidence (SoW §5.4: LTDC is a portability target; SoW §10:
hardware integration scenarios and structured traces). It counts toward none of M1,
M2 or M3. M1 is the i.MX95 Linux run, M2 the i.MX95 Zephyr comparison and M3 the AM62P
run. No row of this page satisfies an acceptance condition of those milestones, and
none should be cited as doing so. The runs never count toward M1, M2 or M3.

Tags: **observed 2026-12-15** (seen in this run; times are the host's `date -u`, because
the board clock is not NTP-synchronised), **observed 2026-12-12** (quoted from the
2026-12-12 page or its bundle), **read from source** (file or commit named),
**inferred** (a conclusion, not seen), **not measured**.

## Capture: none, the picture legs are NOT-RUN

The board's KVM is away (not attached for this run). It was not leased, no KVM
rehearsal was made and no picture hook was given, so the run used `--capture none` and
every picture leg is `NOT-RUN`, as on 2026-12-12. The wrapper has no option for a
custom reason, so the `WHY` lines of the summary say `no capture path on this board`.
— observed 2026-12-15.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `3ab08f09cf7f` (the integration tip this item started from) | observed 2026-12-15 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, build 09:22:40-09:24:38 UTC | observed 2026-12-15 |
| Harness on the host | 1941632 bytes, sha256 `35f3620dcd418f7cf6c9bd9d07bbd1e60d8a3b327d816c8dddc23abc3a5dd36e` | observed 2026-12-15 |
| Harness on the board | 1941632 bytes, sha256 `35f3620dcd418f7cf6c9bd9d07bbd1e60d8a3b327d816c8dddc23abc3a5dd36e` (`sha256sum`, `stat` in the work directory after the copy): the same file | observed 2026-12-15 |
| Harness size against 2026-12-12 | 1743624 bytes at `6c22fef`, +198008 bytes now. Cause not measured; the commits listed below add code to the library and the harness builds on it | observed 2026-12-15 (size); inferred (cause) |
| Board | STM32MP257F-DK, ST OpenSTLinux Starter Package image (as in the lease description) | observed 2026-12-15 |
| Kernel | `6.6.129` (`uname -r` on the board), the same as on 2026-12-12 | observed 2026-12-15 |
| DRM device | `/dev/dri/card0`, connector 32 `HDMI-A-1`, CRTC 41; kernel lease primary 34, overlays 42,49, `objects=5`. Every two-planes, rotate, revoke and recovery run used planes 34 (bottom) and 42 (top) | observed 2026-12-15 |
| User | root (the lease's ssh login) | observed 2026-12-15 |
| Capture | none (above) | observed 2026-12-15 |
| Host times (UTC) | build 09:22:40-09:24:38; work directory made and files copied 09:24:46; display stop 09:24:51; runner 09:24:56-09:26:05 (host `date -u` around the runner call); restore 09:26:05; results fetched and work directory removed 09:26:19 | observed 2026-12-15 |
| Board clock | not NTP-synchronised: it printed `Fri Dec 11 21:06:29 UTC 2026` when the host said about 09:24:50 on 2026-12-15, 3 days 12 h 18 min behind. The `host_start=`/`host_end=` values in `result.txt` and `runner.txt` (2026-12-11T21:06:35Z-21:07:44Z) are the board clock's, not the day of the run | observed 2026-12-15 |
| Board files | harness, `board-scenarios.sh` and `display-guard.sh` were copied to one `mktemp -d` directory under `/tmp` and removed at the end. `/tmp` before and after cleanup (Weston back) lists the same 10 entries ([`board-after.txt`](board-regression/stm32mp257f-dk-2026-12-15/board-after.txt)) | observed 2026-12-15 |
| Reset, console | not used; the board did not hang and ssh stayed up | observed 2026-12-15 |

No package was installed and no module was loaded. The board was not rebooted. No DRM,
udev, seat or boot configuration was changed, and vkms was not loaded. — observed
2026-12-15.

## Display state before and after

Weston runs as `weston-graphical-session.service` with `seatd-weston.service`, found
through the alias `display-manager.service`. This time `display-guard.sh detect` listed
all three units (`display-manager.service`, `weston-graphical-session.service`,
`seatd-weston.service`) and `stop` stopped all three; as on 2026-12-12 the two units
were also written to the state file and stopped by hand, so the restore printed the two
twice. Verbatim, observed 2026-12-15
([`display-stop.txt`](board-regression/stm32mp257f-dk-2026-12-15/display-stop.txt),
[`display-restore.txt`](board-regression/stm32mp257f-dk-2026-12-15/display-restore.txt)):

```
detect exit 0
DISPLAY-GUARD stopped display-manager.service
DISPLAY-GUARD stopped weston-graphical-session.service
DISPLAY-GUARD stopped seatd-weston.service
stop exit 0
manual stop weston-graphical-session.service exit 0
manual stop seatd-weston.service exit 0
inactive
inactive
pgrep exit 1
```

```
DISPLAY-GUARD restored seatd-weston.service active
DISPLAY-GUARD restored weston-graphical-session.service active
DISPLAY-GUARD restored seatd-weston.service active
DISPLAY-GUARD restored weston-graphical-session.service active
DISPLAY-GUARD restored display-manager.service active
restore exit 0
after: display-manager active
after: weston-graphical-session active
after: seatd-weston active
harness processes: 0
compositor processes: 3
```

The restore verdict is **`restore exit 0`, every stopped unit `restored ... active`**,
and no `restore-failed` line. `systemctl is-active` printed `active` three times after
cleanup (`board-after.txt`). The display state matches the state as found. — observed
2026-12-15. (`compositor processes: 3` counts `pgrep -c weston`, which also matches
Weston's helper processes; the 2026-12-12 command printed 1. Only the count differs;
the cause is not measured.)

## Method

The commands as on 2026-12-12, with the ssh destination written as `<board>` and the
board work directory as `$W`:

```
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'                      # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/
ssh <board> -- 'sha256sum $W/drm-harness; stat -c %s $W/drm-harness'
ssh <board> -- 'sh $W/display-guard.sh detect; sh $W/display-guard.sh stop $W/display.state;
    systemctl stop weston-graphical-session.service seatd-weston.service (one by one)'
ssh <board> -- 'cd $W && sh ./board-scenarios.sh --rows A1,A2,A3,A4,A5,A6 --hold 30 --trace \
    --out $W/scen ./drm-harness'
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scen RUNDIR/scenarios;  ssh <board> -- 'uname -r' > RUNDIR/kernel
ssh <board> -- 'rm -rf $W; ls -a /tmp; systemctl is-active ...'
sh scripts/board-regression.sh judge RUNDIR --board stm32mp257f-dk --commit 3ab08f09cf7f \
    --date 2026-12-15 --source board --capture none --out summary.txt
BOARD_RUN_BUNDLE_DATE=2026-12-15 sh scripts/board-regression.sh bundle RUNDIR --soc stm32mp257 \
    --name regression-stm32mp257 --out docs/board-regression/stm32mp257f-dk-2026-12-15/
sh scripts/board-regression.sh compare summary.txt docs/board-regression/stm32mp257f-dk-2026-12-12.baseline
```

Holds: A2 `--hold 30` (1800 frames at the assumed 60 fps); every other hold the default
`--seconds 3`. With `--capture none` the wrapper sets every picture leg to `NOT-RUN`; a
row is PASS only if log, picture and trace all pass, so rows A1-A6 are `NOT-RUN`, not
`PASS`, although their log and trace legs pass. — read from source
(`scripts/board-regression-README.md`) and observed 2026-12-15.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/stm32mp257f-dk-2026-12-15/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 34,42 (bottom,top)`, 1 commit / 1 latched, observed 2026-12-15 | NOT-RUN: KVM away (not attached for this run), not measured | PASS: 2 trace files ok, 5 lines each, observed 2026-12-15 | NOT-RUN |
| A2 steady-state | PASS: `VERDICT rotate PASS 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks`, observed 2026-12-15 | NOT-RUN: as A1, not measured | PASS: 1 trace file, 10799 lines, commit 1800 latched 1800 released 3598, observed 2026-12-15 | NOT-RUN |
| A3 stop-restart | PASS: TERM exit 0 (`stopped by SIGTERM or SIGINT during the hold, buffers released`), KILL exit 137, each after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-15 | NOT-RUN: as A1, not measured | PASS: 4 trace files ok, all 5 lines, commit 1 latched 1, observed 2026-12-15 | NOT-RUN |
| A4 lease-loss | PASS: `VERDICT revoke PASS 60 frames on planes 34,42, then revoked: DeviceLost once, buffers 3,6 released`; `before_revoke ... releases=118 on_screen=3,6`, `released=3,6`, first attempt `DeviceLost` after 6783 us, `still_busy=-`, observed 2026-12-15 | NOT-RUN: as A1, not measured | PASS: 1 trace file, 365 lines, commit 60 latched 60 released 120 device_lost 1, observed 2026-12-15 | NOT-RUN |
| A5 modeset | PASS: `1920x1080@60 -> 1920x1080@50: 61 commits latched before, 51 after the switch; 1920x1080@60 restored`, observed 2026-12-15 | NOT-RUN: as A1, not measured | PASS: 1 trace file, 669 lines, commit 112 latched 112 released 220, observed 2026-12-15 | NOT-RUN |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=177`, `crtc_active_end=true`, observed 2026-12-15 | NOT-RUN: as A1, not measured | PASS: 1 trace file, 2150 lines, commit 358 latched 358 released 712, observed 2026-12-15 | NOT-RUN |

Every cell is observed 2026-12-15. These runs never count toward M1, M2 or M3
(portability evidence only).

The wrapper's per-row verdicts, verbatim
([`judge.txt`](board-regression/stm32mp257f-dk-2026-12-15/judge.txt)), observed
2026-12-15:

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
([`runner.txt`](board-regression/stm32mp257f-dk-2026-12-15/runner.txt); board-clock
times), observed 2026-12-15:

```
A1 startup PASS host_start=2026-12-11T21:06:35Z host_end=2026-12-11T21:06:41Z host_seconds=6
A2 steady-state PASS host_start=2026-12-11T21:06:42Z host_end=2026-12-11T21:07:12Z host_seconds=30
A3 stop-restart PASS host_start=2026-12-11T21:07:12Z host_end=2026-12-11T21:07:31Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-11T21:07:31Z host_end=2026-12-11T21:07:35Z host_seconds=4
A5 modeset PASS host_start=2026-12-11T21:07:35Z host_end=2026-12-11T21:07:38Z host_seconds=3
A6 display-recovery PASS host_start=2026-12-11T21:07:38Z host_end=2026-12-11T21:07:44Z host_seconds=6
runner exit status: 0
```

### Compare against the 2026-12-12 baseline

Verbatim ([`compare.txt`](board-regression/stm32mp257f-dk-2026-12-15/compare.txt)),
observed 2026-12-15:

```
$ sh scripts/board-regression.sh compare <summary> docs/board-regression/stm32mp257f-dk-2026-12-12.baseline
SAME: the summary matches the baseline
compare exit 0
```

**No verdict changed.** There is no `CHANGED` line: every leg and row of A1-A6 is the
same as at `6c22fef` (log PASS, picture NOT-RUN, trace PASS, row NOT-RUN). No row
regressed. The new baseline
[`stm32mp257f-dk-2026-12-15.baseline`](board-regression/stm32mp257f-dk-2026-12-15.baseline)
is this run's summary with the known not-PASS legs as `#` lines; `compare` of the
summary against it also prints `SAME`. The 2026-12-12 baseline is not edited.

Differences below the verdicts, against 2026-12-12 (observed 2026-12-15 compared with
observed 2026-12-12): A4 first attempt `DeviceLost` after 6783 us (6610 us then);
A1 trace files are 584 bytes (589 then), the line counts are the same; A2 `rotate.trace`
is 1119906 bytes (1130687 then) with 10799 lines both times; A5 and A4 run one second
shorter or longer in board-clock seconds. All other numbers (releases, latched, relatched
177, `still_busy=5,6`) are the same. The A6 `trace:` line of `result.txt` says `commit=358` while the trace has 359 commits
(ok 358, err 1), as on 2026-12-12; the `recovery.trace-check` counts are identical to
those of 2026-12-12 (observed 2026-12-15).

## Commits checked

`git log --oneline 6c22fef..HEAD -- crates/composition-drm crates/composition-fd`
(this board's last run was at `6c22fef`), verbatim, read from source:

```
cd96fd74 plane_commit: --off PLANE_ID switches a plane off in the request
7c957ab4 afbc_probe: host-only --dump-buffer mode; scripts/afbc-crosscheck.test.sh
94123a25 Usage README for the afbc_probe example (turn 1)
1aa2d452 drm: afbc_probe commits real AFBC buffers (one Cluster, two Clusters, five planes) and reads dmesg
13554502 drm: AFBC CPU encoder for afbc_probe, with the layout read from source
c392a81c drm: plane_commit can drive a cursor plane with --allow-cursor
7f4583e4 drm: read a mutable Boolean-typed zpos as the range 0..=1
ad5a1e3c drm: plane_commit blend mode and per-pixel framebuffer alpha
173313e1 composition-fd: vgem fence module (attach/signal, dma-buf, sync_file)
a7c4246f drm: vkms implicit-sync test in the VM run
6aaea176 fd: read a sync_file's kernel signal timestamp with SYNC_IOC_FILE_INFO
b845ca6f drm: export an engine buffer as a dma-buf for implicit-sync tests
d4f871c3 fd: wrap DMA_BUF_IOCTL_IMPORT_SYNC_FILE and EXPORT_SYNC_FILE
544243a2 drm: hand the OUT_FENCE_PTR release sync_file to the producer through the Released path
```

That is 14 commits (the plan counted 18 since `bc39696` by another path set; the same
`git log` for `bc39696..HEAD` listed these 14 here, observed 2026-12-15 — the
difference from 18 is not explained). The ones the task named:

- `544243a2` (OUT_FENCE_PTR release sync_file on the Released path), `b845ca6f`
  (dma-buf export of an engine buffer), `d4f871c3` (DMA_BUF import/export sync_file
  ioctls), `a7c4246f` (vkms implicit-sync test), `ad5a1e3c`, `c392a81c`, `cd96fd74`
  (plane_commit blend, cursor, `--off`) and `7f4583e4` (a Boolean-typed zpos read as
  0..=1).
- **Effect on A1-A6:** none seen. A1-A6 run `two-planes`, `rotate`, `revoke`,
  `modeset` and `recovery` on the harness. `544243a2` changes the engine's Released
  path, which every A-row exercises (releases are counted in A2, A4, A5, A6): the
  release counts and orders are the same as on 2026-12-12 (A2 3598 releases in order,
  A4 `released=3,6`, A6 712). The LTDC driver's out-fence behaviour was **not
  measured** here: the runs never asked for an out fence from the harness, and the
  fence scenarios (F1-F4) are not part of X-05. The `plane_commit` and `afbc_probe`
  examples, the vgem module and the dma-buf import/export were **not run** on this
  board. The A1 trace `check` event shows two assignments on planes 34 and 42 with the
  same layout as before; whether the zpos reading changed for this driver is **not
  measured** (the plane's zpos property type was not read).
- The harness binary is 198008 bytes larger than on 2026-12-12 (observed); the cause is
  not measured.

## Result directory

[`board-regression/stm32mp257f-dk-2026-12-15/`](board-regression/stm32mp257f-dk-2026-12-15/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and the
  (empty) `*.trace-check.err`;
- `summary.txt`, `judge.txt`, `compare.txt`, `runner.txt`, `display-stop.txt`,
  `display-restore.txt`, `board-after.txt`;
- the bundle `scenarios-2026-12-15-regression-stm32mp257.txt` (every row's
  `result.txt`, kernel `6.6.129`).

Every fetched file was passed through `scripts/redact-board-log.sh` and none changed.
One file is not committed because of its size: `A2/rotate.trace` (1119906 bytes); its
sha256, size and line count are in
[`omitted-files.sha256.txt`](board-regression/stm32mp257f-dk-2026-12-15/omitted-files.sha256.txt).
The `A2/rotate.trace-check` counts are those of the full file. — observed 2026-12-15.

## Defects seen (described, not fixed)

The defects of the 2026-12-12 page that apply are unchanged (observed 2026-12-15): the
wrapper has no way to give the reason of a `NOT-RUN` picture leg; the board clock is
three days behind. `display-guard.sh` now lists all three units itself, so the
2026-12-12 note that it misses two is out of date for this board (observed 2026-12-15).
The picture legs cannot move from `NOT-RUN` until a capture path is attached.
