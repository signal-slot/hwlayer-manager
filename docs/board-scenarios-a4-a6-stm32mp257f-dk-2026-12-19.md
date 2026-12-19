# Board scenarios A6 and A4 with `--trace` on the STM32MP257F-DK (LTDC) at `48b25535`: observed 2026-12-19

Rerun of rows A6 (display recovery) and A4 (lease loss) of
[`board-scenarios.md`](board-scenarios.md) on the STM32MP257F-DK (ST LTDC, `stm`
DRM driver, HDMI sink at 1920x1080), at the integration tip that carries the
Q-07 decision
([`stm32mp257-q07-refused-commit-decision.md`](stm32mp257-q07-refused-commit-decision.md))
and its host tests. Purpose (plan #470): repeat on the board the Q-07 record of
2026-12-08 ([`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md)).
After a master loss, do the last latched buffers stay `Scanning` through the
refused validate (`Platform(13)`) and the refused commit (`Rejected`)? Are they
released at the first latch after master is back? And does A4 still show the
Q-18 FAIL (`VERDICT revoke FAIL buffer 2 released after the revocation but was
not on screen`)?

The runs used [`scripts/board-scenarios.sh`](../scripts/board-scenarios.sh)
`--trace` over `tools/drm-harness` on the board, and
[`scripts/board-regression.sh`](../scripts/board-regression.sh) `judge` on the
host. The method (build, copy, display-guard stop and restore) follows
[`board-regression-stm32mp257f-dk-2026-12-15.md`](board-regression-stm32mp257f-dk-2026-12-15.md).
The way the two rows were split follows the reTerminal page of the same day
([`board-scenarios-a4-a6-reterminal-2026-12-19.md`](board-scenarios-a4-a6-reterminal-2026-12-19.md)).

## Portability evidence only (SoW §5.3/§10), never counts toward M1, M2 or M3

This run is portability evidence (SoW §5.3 and §5.4: LTDC is a portability
target; SoW §10: hardware integration scenarios and structured traces). It
never counts toward M1, M2 or M3, and it says nothing about them. M1 is the
i.MX95 Linux run, M2 the i.MX95 Zephyr comparison and M3 the AM62P run. No row
of this page meets an acceptance condition of those milestones, and none
should be cited as doing so.

Tags: **observed 2026-12-19** (seen in this run; times are the host's `date -u`
because the board clock is not NTP-synchronised, see Session), **observed
2026-12-08 / 2026-12-12 / 2026-12-15** (quoted from the named earlier page),
**read from source** (file named, at `48b25535`), **inferred** (a conclusion,
not seen), **not measured**.

## Picture leg: NOT-RUN

The board's KVM is away, so no test picture was tried and no `--hook` was
given. Both rows ran with `--capture none`, so the picture leg of A6 and of A4
is **NOT-RUN** (wrapper text `no capture path on this board`). Each row verdict
is therefore NOT-RUN too, although the log and trace legs ran and passed.
— observed 2026-12-19.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `48b25535` (`48b25535b40f7d74ae2a86b6b67e4744bfedbd57`). This is the tip of `main` the item started from, which is also the integration tip of plan #470: it carries the Q-07 decision page, `q07_*` host tests in `composition-core` and `composition-fake`, and the `a6_refused_commit_state.rs` wording. Working tree clean | observed 2026-12-19 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit (`toolchain: active, target: aarch64-unknown-linux-musl, rustc 1.100.1`). Static, 2181880 bytes, sha256 `72b32e7aa2685f5e3f755fe2f5c265beb4bddaab2b0d7a3827c4acb3697fffb6`; `sha256sum` and `stat` on the board after the copy gave the same values. `file(1)`: "ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped". Host build 17:04:53-17:07:12 UTC | observed 2026-12-19 |
| Harness size against 2026-12-15 | 1941632 bytes at `3ab08f09`, 2181880 now (+240248). Cause not measured | observed 2026-12-19 (size); not measured (cause) |
| Board | `STMicroelectronics STM32MP257F-DK Discovery Board` (`/proc/device-tree/model`), ST OpenSTLinux Starter Package image (as in the lease description) | observed 2026-12-19 |
| Kernel | `6.6.129` (`uname -r` on the board), the same as on 2026-12-08, 12 and 15 | observed 2026-12-19 |
| DRM device | `/dev/dri/card0`, driver `stm`, connector 32 `HDMI-A-1` (sysfs `connected`), CRTC 41, 1920x1080, `refresh_mhz=60000`, `clock_khz=148500`. A4 kernel lease: primary 34, overlays 42,49, `objects=5`. Both rows drew on planes 34 (bottom) and 42 (top) | observed 2026-12-19 |
| User | root (the lease's ssh login) | observed 2026-12-19 |
| Capture | none (KVM away; picture leg NOT-RUN, see above) | observed 2026-12-19 |
| Serial console, reset | leased, **not used**: ssh worked the whole time and the board did not hang | observed 2026-12-19 |
| Host times (UTC) | board checked 17:07:23; work directory made and files copied 17:07:29; display stop 17:07:37-17:07:40; A6 17:07:44-17:07:50; A4 17:07:53-17:07:58; restore 17:08:02; results fetched 17:08:17; work directory removed 17:08:22 | observed 2026-12-19 |
| Board clock | not NTP-synchronised. It printed `Wed Dec 16 04:41:44 UTC 2026` when the host said 17:07:23 on 2026-12-19, about 3 days 12 h 26 min behind. The `host_start=`/`host_end=` values in `result.txt` and `runner.txt` (2026-12-16T04:42Z) come from the board clock, not the day of the run | observed 2026-12-19 |

### State the board was found in

At 17:07:23 UTC, before anything was copied
([`board-before.txt`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/board-before.txt)),
observed 2026-12-19:

- `/proc/uptime` 20160.09 s. The board was booted about 11:31 UTC on
  2026-12-19 (inferred from the uptime), and not by this item. The Weston unit
  says `active (running) since Tue 2026-12-15 23:06:06 UTC` on the board clock;
- `display-manager`, `weston-graphical-session` and `seatd-weston` all `active`
  (`weston-graphical-session` and `seatd-weston` `enabled`, `display-manager`
  an `alias`);
- `weston` running with `weston-keyboard`, `weston-desktop-shell` and ST's demo
  launcher (`start_up_demo_l` → `launch-demo-gtk` → `demo_launcher.p`) as its
  children. No `drm-harness` process;
- `/tmp` held `demo_launcher.lock`, `net_alias`, `netdata-ipc`, six
  `systemd-private-*` directories and `tee-supplicant.env`;
- dmesg had 1227 lines.

Weston held DRM master, so it had to be stopped. `display-guard.sh detect`
listed the three units and `stop` stopped them. As on 2026-12-12 and
2026-12-15, the two Weston units were then also stopped by hand. Verbatim
([`display-stop.txt`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/display-stop.txt)),
observed 2026-12-19:

```
display-manager.service
weston-graphical-session.service
seatd-weston.service
detect exit 0
DISPLAY-GUARD stopped display-manager.service
DISPLAY-GUARD stopped weston-graphical-session.service
DISPLAY-GUARD stopped seatd-weston.service
stop exit 0
manual stop weston-graphical-session.service exit 0
manual stop seatd-weston.service exit 0
inactive
inactive
inactive
pgrep exit 1
display-manager.service
weston-graphical-session.service
seatd-weston.service
1229
```

(The last four lines are the state file and the dmesg line count. The two
lines added between 17:07:23 and 17:07:40 are network messages from the
kernel, not display messages. They are not committed because they carry
addresses. After the stop no demo-launcher process was left: `ps | grep`
exit 1.)

### State the board was left in

Verbatim
([`display-restore.txt`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/display-restore.txt)),
observed 2026-12-19:

```
DISPLAY-GUARD restored seatd-weston.service active
DISPLAY-GUARD restored weston-graphical-session.service active
DISPLAY-GUARD restored display-manager.service active
restore exit 0
after: display-manager active
after: weston-graphical-session active
after: seatd-weston active
harness processes: 0
compositor processes: 3
1229
```

The dmesg line count was 1229 before and after the runs, so the runs added no
kernel message. After the work directory was removed (17:08:22 UTC),
`/tmp` listed the same entries as at 17:07:23. `weston`, `weston-keyboard`,
`weston-desktop-shell` and the demo-launcher chain were running again under
new PIDs
([`board-after.txt`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/board-after.txt)).
No package was installed and no module was loaded. No unit was enabled or
disabled; the only units started or stopped are the three above, and they
are back as found. No DRM, udev, seat, boot-chain or device-tree setting was
changed, no debugfs file was written, and the board was not rebooted. The
final ssh check after the page was written is in the handoff of this item.
— observed 2026-12-19.

## Method

Read from source: `scripts/board-scenarios-README.md`,
`scripts/board-regression-README.md`, `scripts/board-scenarios.sh`. The ssh
destination is written `<board>` and the board work directory `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'                      # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/
ssh <board> -- 'sha256sum $W/drm-harness; stat -c %s $W/drm-harness'
ssh <board> -- 'sh $W/display-guard.sh detect; sh $W/display-guard.sh stop $W/display.state;
    systemctl stop weston-graphical-session.service; systemctl stop seatd-weston.service'
ssh <board> -- 'cd $W && sh ./board-scenarios.sh --rows A6 --trace --out $W/scenA6 $W/drm-harness'
ssh <board> -- 'cd $W && sh ./board-scenarios.sh --rows A4 --trace --out $W/scenA4 $W/drm-harness'
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scenA6 <board>:$W/scenA4 fetch/
ssh <board> -- 'rm -rf $W; date -u; ls -a /tmp; ps ...'
# host: every fetched file through scripts/redact-board-log.sh (no file changed)
# RUNDIR/scenarios = A6 from scenA6, A4 from scenA4, A1-A3/A5 (NOT-RUN) and palette from scenA6
echo 6.6.129 > RUNDIR/kernel
sh scripts/board-regression.sh judge RUNDIR --board stm32mp257f-dk --commit 48b25535 \
    --date 2026-12-19 --source board --capture none --out summary.txt
```

- **A6 first.** `board-scenarios.sh` runs the selected rows in the fixed order
  A1..A6, whatever the order given to `--rows` (read from source: the
  `for r in A1 A2 A3 A4 A5 A6` loop of `scripts/board-scenarios.sh`). So
  `--rows A6,A4` would have run A4 first. To run A6 first, the rows were run
  as two invocations, A6 then A4, with the same options. Each marks the other
  rows `NOT-RUN`, and both printed `runner exit status: 0`.
- **Loss mode.** A6 used the harness's default loss, `master`. That is the
  mode of the 2026-12-08 run, which gave no `--loss` (read from that page's
  command line and from `scripts/board-scenarios-README.md`: default
  `master`). `disable` was not run.
- **Holds.** The default `--seconds 3` for both rows, as on 2026-12-08 and
  2026-12-15. A4 frames 60 (the harness default the script passes). Palette
  `harness` (the default; `OUT/palette`).
- **No `--hook`** (the KVM is away) and **no `--provoke`**.

## Results

### Runner lines, verbatim (board-clock times), observed 2026-12-19

From [`runner.txt`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/runner.txt):

```
A6 display-recovery PASS host_start=2026-12-16T04:42:05Z host_end=2026-12-16T04:42:11Z host_seconds=6
runner exit status: 0
A4 lease-loss PASS host_start=2026-12-16T04:42:15Z host_end=2026-12-16T04:42:19Z host_seconds=4
runner exit status: 0
```

(Each invocation also printed `NOT-RUN` lines for the five rows it did not
select; they are in `runner.txt`.)

### A6 display-recovery, verbatim, observed 2026-12-19

[`A6/result.txt`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/A6/result.txt):

```
SCENARIO display-recovery PASS
host_start=2026-12-16T04:42:05Z
host_end=2026-12-16T04:42:11Z
host_seconds=6
exit=0
VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5,6); a new run latched 177 commits
trace: commit=354 latched=354 released=704 dropped=0 device_lost=0 lines=2126
loss=master made=ok crtc_active_after_loss=false
first=error:validate:Backend(Platform(13)) first_ms=0 second=error:commit:Backend(Rejected) master_back=ok
reported=true still_busy=5,6 last_shown=5,6 not_released=- relatched=177 crtc_active_end=true
recovery-before: commits=177 latched=177
recovery-after: commits=177 latched=177
```

The harness records around the loss
([`A6/recovery.log`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/A6/recovery.log)):

```
before_loss commits=177 latched=177 on_screen=5,6
loss method=master crtc=41 result=ok crtc_active=false
loss_attempt step=after-loss report=error:validate:Backend(Platform(13)) after_ms=0 backend_failures=NotMaster{operation:Check,errno:13} device_lost=false pending_latch=false events=-
master_back other_closed=true result=ok
loss_attempt step=master-back report=error:commit:Backend(Rejected) after_ms=0 backend_failures=Refused{operation:Commit,errno:22,primary_unused:false} device_lost=false pending_latch=false events=-
buffers_after_loss states=1:Ready,2:Ready,3:Ready,4:Ready,5:Scanning,6:Scanning,7:Ready,8:Ready busy=5,6
recovery_result loss=master made=ok first=error:validate:Backend(Platform(13)) first_ms=0 reported=true second=error:commit:Backend(Rejected) still_busy=5,6 last_shown=5,6 not_released=- master_back=ok relatched=177 pending_at_loss=- crtc_active_end=true
```

The A6 values the plan asked for (observed 2026-12-19):

| Value | This run |
| --- | --- |
| `still_busy` | `5,6` |
| `last_shown` | `5,6` |
| `not_released` | `-` |
| error at validate after the loss | `error:validate:Backend(Platform(13))`, `NotMaster{operation:Check,errno:13}`, after 0 ms; trace `ev=validate ... result=backend.platform errno=13` |
| error at commit after `master_back` | `error:commit:Backend(Rejected)`, `Refused{operation:Commit,errno:22,primary_unused:false}`; trace `ev=commit ... result=backend.rejected` |
| `device_lost` | none: `device_lost=false` in both attempts, trace `device_lost 0`, no `dropped` |
| buffer states after the refusals | 5 and 6 `Scanning`; 1-4 and 7-8 `Ready` |
| new run | `relatched=177`, `crtc_active_end=true` |

### A4 lease-loss, verbatim, observed 2026-12-19

[`A4/result.txt`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/A4/result.txt):

```
SCENARIO lease-loss PASS
host_start=2026-12-16T04:42:15Z
host_end=2026-12-16T04:42:19Z
host_seconds=4
exit=0
VERDICT revoke PASS 60 frames on planes 34,42, then revoked: DeviceLost once, buffers 3,6 released
trace: commit=60 latched=60 released=120 dropped=0 device_lost=1 lines=365
lease_revoked=1 first_attempt=Err(Backend(DeviceLost)) device_lost_events=1 still_busy=- outputs_after=0 planes_after=0
commit-like records after before_revoke=0
```

From [`A4/revoke.log`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/A4/revoke.log):

```
before_revoke frames=60 releases=118 on_screen=3,6
lease_revoked lessee=1
revoke_result first_attempt=Err(Backend(DeviceLost)) first_attempt_us=7812 second_attempt=Err(Plan(UnknownOutput(OutputId(41)))) device_lost_events=1 released=3,6 still_busy=- outputs_after=0 planes_after=0 events=Released{buffer:BufferId(3)},Released{buffer:BufferId(6)},DeviceLost
VERDICT revoke PASS 60 frames on planes 34,42, then revoked: DeviceLost once, buffers 3,6 released
```

**The Q-18 FAIL did not occur.** `released=3,6` equals `on_screen=3,6`, so no
buffer that was off the screen was released after the revocation.
`before_revoke ... releases=118` again, where it was 116 on 2026-12-08, when
`released=2,5,3,6`. — observed 2026-12-19, compared with observed 2026-12-08.

### Judge (host), verbatim, observed 2026-12-19

Stdout of `board-regression.sh judge`
([`judge.txt`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/judge.txt)):

```
ROW A1 log=NOT-RUN picture=NOT-RUN trace=NOT-RUN row=NOT-RUN
ROW A2 log=NOT-RUN picture=NOT-RUN trace=NOT-RUN row=NOT-RUN
ROW A3 log=NOT-RUN picture=NOT-RUN trace=NOT-RUN row=NOT-RUN
ROW A4 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A5 log=NOT-RUN picture=NOT-RUN trace=NOT-RUN row=NOT-RUN
ROW A6 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
judge exit 3
```

Exit 3 means "no FAIL, but a row BLOCKED or NOT-RUN" (read from source,
`scripts/board-regression-README.md`). A1-A3 and A5 were not selected. The
`WHY` lines of the two rows that ran, from
[`summary.txt`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/summary.txt):

```
WHY A4 log scenario PASS
WHY A4 picture no capture path on this board
WHY A4 trace 1 trace files ok, required events seen
WHY A6 log scenario PASS
WHY A6 picture no capture path on this board
WHY A6 trace 1 trace files ok, required events seen
```

`compare` against the last baseline of this board
([`stm32mp257f-dk-2026-12-15.baseline`](board-regression/stm32mp257f-dk-2026-12-15.baseline),
which covers A1-A6) was run for completeness. It reports only the four rows
this run did not select; A4 and A6 are unchanged (log PASS, trace PASS).
Verbatim, observed 2026-12-19:

```
CHANGED A1 log: baseline=PASS run=NOT-RUN
CHANGED A1 trace: baseline=PASS run=NOT-RUN
CHANGED A2 log: baseline=PASS run=NOT-RUN
CHANGED A2 trace: baseline=PASS run=NOT-RUN
CHANGED A3 log: baseline=PASS run=NOT-RUN
CHANGED A3 trace: baseline=PASS run=NOT-RUN
CHANGED A5 log: baseline=PASS run=NOT-RUN
CHANGED A5 trace: baseline=PASS run=NOT-RUN
DIFFERENT: 8 change(s) against the baseline
compare exit 1
```

No new baseline was written: a two-row run is not a baseline for A1-A6.

### trace-check counts, from the `TRACE` lines, observed 2026-12-19

| Run | lines | check | validate | commit (ok / err) | latched | released | dropped | device_lost | dropped_replaced / dropped_device_lost / latch_timeout / caps_changed |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A6 recovery | 2126 | 356 | 356 | 355 (354 / 1) | 354 | 704 | 0 | 0 | 0 / 0 / 0 / 0 |
| A4 revoke | 365 | 61 | 62 | 60 (60 / 0) | 60 | 120 | 0 | 1 | 0 / 0 / 0 / 0 |

Both traces parsed strictly (`trace lines=2126 failed=0`,
`trace lines=365 failed=0`), and both `*.trace-check.err` files are empty. As
on earlier pages, the `trace:` line of A6's `result.txt` says `commit=354`
while the trace has 355 commits (`commit_err 1`, the refused commit). This is
a known reporting detail, not a new defect.

## Q-07 on the board compared with 2026-12-08

| Question | 2026-12-08 at `eee299cb` (observed 2026-12-08, [page](stm32mp257-board-scenarios-2026-12-08.md)) | 2026-12-19 at `48b25535` (observed 2026-12-19, this page) | Same? |
| --- | --- | --- | --- |
| Refusal at validate after the master loss | `error:validate:Backend(Platform(13))` after 0 ms | the same, `NotMaster{operation:Check,errno:13}` | yes |
| Refusal at the commit after `master_back` | `Rejected` | `error:commit:Backend(Rejected)`, `Refused{operation:Commit,errno:22}` | yes |
| `DeviceLost` on this path | none | none | yes |
| Last latched buffers after the refusals | 7,8 `Scanning` (`still_busy=7,8 last_shown=7,8 not_released=-`) | 5,6 `Scanning` (`still_busy=5,6 last_shown=5,6 not_released=-`) | yes: other buffer ids, same rule (the last latched frame stays `Scanning`) |
| Released at the first latch after master back | not shown | **not shown** (see below) | not measured on either date |
| A6 counts | 358 commits (357 / 1), latched 357, released 710, 2144 lines, `relatched=177` | 355 commits (354 / 1), latched 354, released 704, 2126 lines, `relatched=177` | first run 177 commits both times; the totals differ by run timing (inferred) |
| A4 row | FAIL (Q-18): `released=2,5,3,6`, `on_screen=3,6`, `releases=116` | PASS: `released=3,6`, `on_screen=3,6`, `releases=118` | **no** |

**The KEEP rule of the Q-07 decision is what the board does at `48b25535`.**
Both refusals arrive as backend errors without a `DeviceLost`, and the engine
keeps exactly the last latched frame (buffers 5 and 6) `Scanning`; every other
buffer is `Ready`. — observed 2026-12-19. The match with the decision page is
inferred from comparing the two.

On 2026-12-08 the held buffers were 7,8; this time, and on 2026-12-15
(observed 2026-12-15), they were 5,6. The first run's last frame used other
buffer slots of the same rotation. Why is not measured.

**This run does not show the release at the first latch after master back.**
In the harness's A6, the first engine never latches after `master_back`. Its
only commit after `master_back` is the refused one (`Rejected`, errno 22). The
"new run" that latches is a new session with its own engine. The trace shows
this
([`A6/recovery.trace.excerpt.txt`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/A6/recovery.trace.excerpt.txt)):

- the first run's last latch is `sub=177` (`seq=1058`); it releases buffers 7
  and 8 of `sub=176`, so 5 and 6 are on screen;
- then come the refused validate (`seq=1062`, `backend.platform errno=13`) and
  the refused commit (`seq=1065`, `backend.rejected`);
- after that the submission ids restart at `sub=1`, the `at=` times restart
  near 0 (`at=25`), and the new run's assignments name buffers 1 and 2
  (`assign step=recovery-after`);
- no `ev=released` line names `sub=177`: `grep -E "ev=released" | grep -c " sub=177 "`
  gives 0.

The released count agrees: 704 = 2 x 352 = 2 x (177 - 1), so neither run's
last frame was released through a latch. — observed 2026-12-19.

That the commit after `master_back` is refused because the loss left the CRTC
off (`crtc_active_after_loss=false`) and the harness's commit does not turn it
back on is inferred, not checked. The release at the next latch therefore
stays **read from source** and host-tested only:
`crates/composition-core/tests/q07_refused_commit_after_loss.rs`,
`crates/composition-core/tests/q07_refused_commit_edges.rs`,
`crates/composition-fake/tests/q07_master_back_release.rs` and
`crates/composition-fake/tests/q07_master_back_release_bcm2711.rs` are present
at `48b25535` and were not run by this item. A board check of it would need a
harness step that keeps the first engine and commits again with the CRTC
re-enabled. No such step exists at `48b25535` (inferred from the records above;
`tools/drm-harness` was not changed here). The reTerminal (vc4) run of the same
day reports the same limit and the same KEEP values
([page](board-scenarios-a4-a6-reterminal-2026-12-19.md), observed 2026-12-19).

## A4 and Q-18 over the dated runs of this board

| Date, commit | A4 result | Source |
| --- | --- | --- |
| 2026-12-08, `eee299cb` | FAIL 4 of 4 (`released=2,5,3,6`, `on_screen=3,6`) | observed 2026-12-08 ([page](stm32mp257-board-scenarios-2026-12-08.md)) |
| 2026-12-11, `73af7b2` | PASS, 1 run | observed 2026-12-11 ([page](board-regression-stm32mp257f-dk-2026-12-11.md)) |
| 2026-12-12, `355baf17` | PASS in each of 25 repeats (`released=3,6`) | observed 2026-12-12 ([page](stm32mp257-a4-lease-loss-repeat-2026-12-12.md)) |
| 2026-12-15, `3ab08f09` | PASS, `DeviceLost` after 6783 us, `released=3,6` | observed 2026-12-15 ([page](board-regression-stm32mp257f-dk-2026-12-15.md)) |
| 2026-12-19, `48b25535` | PASS, `DeviceLost` after 7812 us, `released=3,6` | observed 2026-12-19 (this page) |

The Q-18 FAIL has not recurred on this board since 2026-12-08. This run adds
one more PASS; it does not explain the 2026-12-08 FAIL. — observed (each date
as tagged); "not explained" is inferred from the pages listed.

## Comparison with the 2026-12-15 run of this board (same holds)

| Row | 2026-12-15 at `3ab08f09` (observed 2026-12-15) | This run at `48b25535` (observed 2026-12-19) | Difference |
| --- | --- | --- | --- |
| A6 | Platform(13) then Rejected; `still_busy=5,6 last_shown=5,6 not_released=-`; 359 commits (358 / 1), latched 358, released 712, 2150 lines; `relatched=177` | the same verdict and refusals; 355 commits (354 / 1), latched 354, released 704, 2126 lines; `relatched=177` | 4 fewer commits in total (run timing, inferred) |
| A4 | PASS; `DeviceLost` after 6783 us; `released=3,6`; 365 lines, commit 60, latched 60, released 120, device_lost 1 | the same; `DeviceLost` after 7812 us | 1029 us in the `DeviceLost` time; within the 6351-8242 us spread of the 2026-12-12 repeats (observed 2026-12-12); not judged by any leg |

## Result directory

[`board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/)
holds:

- `A4/`: every file of the row (`result.txt`, `revoke.log`, `revoke.trace`,
  `revoke.trace-check`, and the empty `revoke.trace-check.err`);
- `A6/`: `result.txt`, `recovery.log`, `recovery.trace-check`, the empty
  `recovery.trace-check.err`, and `recovery.trace.excerpt.txt` (the header
  line and lines 1054-1074 of the trace, unchanged);
- `summary.txt` and `judge.txt` (judge), `runner.txt`, `display-stop.txt`,
  `display-restore.txt`, `board-before.txt` and `board-after.txt`.

`A6/recovery.trace` (218442 bytes) is not committed because of its size. Its
sha256, size and line count are in
[`omitted-files.sha256.txt`](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19/omitted-files.sha256.txt),
and the `A6/recovery.trace-check` counts are those of the full file. Every
fetched file went through `scripts/redact-board-log.sh` and none changed. The
`/tmp/rg.*` path in the logs is the board's temporary work directory, which
was removed at the end. `BOARD stm32mp257f-dk` in `summary.txt` is the
repository's board label. — observed 2026-12-19.

## Not measured

- The picture leg of A6 and A4 (KVM away): NOT-RUN.
- The release of the last latched buffers at a latch after master back, in the
  same engine (see the Q-07 section).
- A6 with `--loss disable`.
- Rows A1, A2, A3, A5; `--provoke`, `--provoke-replaced`,
  `--provoke-caps-changed`.
- The cause of the 2026-12-08 A4 FAIL (Q-18): this page only shows that it did
  not recur at `48b25535`.
