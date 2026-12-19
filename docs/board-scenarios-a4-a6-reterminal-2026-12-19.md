# Board scenarios A6 and A4 with `--trace` on the reTerminal (CM4, BCM2711, vc4) at `9db962f`: observed 2026-12-19

Rerun of rows A6 (display recovery) and A4 (lease loss) of
[`board-scenarios.md`](board-scenarios.md) on the Seeed reTerminal (Raspberry Pi
Compute Module 4, BCM2711, `vc4`), at the tip that carries the Q-07 decision
([`stm32mp257-q07-refused-commit-decision.md`](stm32mp257-q07-refused-commit-decision.md))
and its host tests. Purpose (plan #470): check on a second, non-ST display
controller what the STM32MP257 record of 2026-12-08 showed for Q-07: does `vc4`
also refuse with `Platform(13)` / `Rejected` after a master loss, do the last
latched buffers stay `Scanning`, and are they released at the first latch after
master is back? And is A4 PASS here or the Q-18 FAIL of the STM32MP257?

The runs used [`scripts/board-scenarios.sh`](../scripts/board-scenarios.sh)
`--trace` over `tools/drm-harness` on the board, and
[`scripts/board-regression.sh`](../scripts/board-regression.sh) `judge` on the
host, with the method of
[`board-regression-reterminal-2026-12-12.md`](board-regression-reterminal-2026-12-12.md)
(how the harness was built, copied and run; display-guard stop/restore).

## Portability evidence only (SoW §5.3/§10), never counts toward M1, M2 or M3

This run is portability evidence (SoW §5.3, §10: hardware integration
scenarios and structured traces on a non-NXP board). It never counts toward M1,
M2 or M3, and it says nothing about M1, M2 or M3: no row of this page satisfies
an acceptance condition of those milestones, and none should be cited as doing
so.

Tags: **observed 2026-12-19** (seen in this run; board `date -u`, which agreed
with the host UTC clock to the second), **observed 2026-12-08 / 2026-12-12**
(quoted from the named earlier page), **read from source** (file named, at
`9db962f`), **inferred** (a conclusion, not seen), **not measured**.

## Picture leg: NOT-RUN

The KVM of this board is away, so no test picture was attempted and no `--hook`
was given. Both rows ran with `--capture none`: the picture leg of A6 and A4 is
**NOT-RUN** (wrapper text `no capture path on this board`), and so is each row
verdict, although the log and trace legs ran and passed. — observed 2026-12-19.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `9db962f` (`9db962fd7d830445f60a45534107fada2b4a39e7`, tip of `main` this item started from, the integration tip of plan #470 with the Q-07 decision, `q07_*` host tests and the drm test wording merged; working tree clean) | observed 2026-12-19 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit (`toolchain: active, target: aarch64-unknown-linux-musl, rustc 1.100.1`), static, 2157928 bytes, sha256 `01cd6ccae51ac28334063883acbc0d77a1a3d95efa05ee1a5a15f7762e212b95`; the same sha256 on the board after the copy. `file(1)`: "ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped". Host build 12:31:31-12:31:44 UTC | observed 2026-12-19 |
| Board | Raspberry Pi Compute Module 4 Rev 1.0 (`/proc/device-tree/model`), in a Seeed reTerminal | observed 2026-12-19 |
| Kernel | `6.12.47+rpt-rpi-v8` (`uname -r`), the same as on 2026-12-11/12 | observed 2026-12-19 |
| DRM device | `/dev/dri/card0`, driver `vc4` (harness `session ... driver=vc4`) | observed 2026-12-19 |
| Output | `--connector HDMI-A-1` (connector 33, CRTC 102), 1920x1080, `refresh_mhz=60000`, `clock_khz=148500`, the output of the 2026-12-11/12 runs, chosen so the counts compare directly. `DSI-1` (720x1280) was connected and not selected. `HDMI-A-1` read `connected` in sysfs before and after; what the sink is (the KVM is away) was not checked | observed 2026-12-19 |
| Planes | primary 91 (bottom) and overlay 127 (top) in both rows; the A4 kernel lease held primary 91 and overlays 127-292, `objects=19` | observed 2026-12-19 |
| User | the board's ordinary user through the `video` group; no `sudo` was used | observed 2026-12-19 |
| Capture | none (KVM away; picture leg NOT-RUN, see above) | observed 2026-12-19 |
| Serial console | leased, not used: ssh worked throughout | observed 2026-12-19 |
| Board time | `/tmp` and units checked 12:31:25; work directory made, files copied, guard stop 12:32:11; A6 12:32:15-12:33:05; A4 12:33:05-12:33:31; guard restore 12:33:38; work directory removed 12:33:53 (all `date -u`) | observed 2026-12-19 |

### State the board was found in

At 12:31:25 UTC, before anything was copied (observed 2026-12-19):

- `/proc/uptime` 20585.97 s (booted about 06:48 UTC the same day, inferred from
  the uptime; not by this item);
- `display-manager`, `lightdm`, `gdm`, `sddm`, `greetd`, `weston`,
  `slint-launcher`: all `inactive`; `slint-launcher` `disabled`; no compositor
  or `drm-harness` process (the only `pgrep` match was the checking shell);
- connectors `DSI-1 connected`, `HDMI-A-1 connected`, `HDMI-A-2 disconnected`,
  `Writeback-1 unknown`;
- `/tmp` held `.font-unix`, `.ICE-unix`, five `systemd-private-*` directories,
  `.X11-unix`, `.XIM-unix`; dmesg 673 lines.

Nobody held DRM master, so nothing had to be stopped.
`display-guard.sh detect` printed nothing (exit 0); `stop` printed
`DISPLAY-GUARD none`, `stop exit 0`, and wrote an empty state file. — observed
2026-12-19 ([`display-stop.txt`](board-scenarios-a4-a6-reterminal-2026-12-19/display-stop.txt),
written from the stdout of that ssh call).

### State the board was left in

Verbatim
([`display-restore.txt`](board-scenarios-a4-a6-reterminal-2026-12-19/display-restore.txt)),
observed 2026-12-19:

```
Sat 19 Dec 12:33:38 UTC 2026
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
harness processes: 0
716
```

(716 is the dmesg line count; 43 lines were added by the run, see "Kernel
WARNING".) After the work directory was removed, `/tmp` listed exactly the same 11 lines
(with `.` and `..`) as at 12:31:25 again
([`board-after.txt`](board-scenarios-a4-a6-reterminal-2026-12-19/board-after.txt);
[`board-before.txt`](board-scenarios-a4-a6-reterminal-2026-12-19/board-before.txt)
was taken just after `mktemp -d`, so it lists the work directory as the only
extra entry). No package was installed, no module loaded, no unit enabled,
disabled, started or stopped, no DRM, udev, seat or boot configuration changed,
and the board was not rebooted. A final ssh check after the page was written is
in the handoff of this item. — observed 2026-12-19.

## Method

Read from source: `scripts/board-scenarios-README.md`,
`scripts/board-regression-README.md`, `scripts/board-scenarios.sh`. With the ssh
destination written `<board>` and the board work directory `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'                     # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh <board>:$W/
ssh <board> -- 'sh $W/display-guard.sh detect; sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- 'cd $W
  sh ./board-scenarios.sh --device /dev/dri/card0 --connector HDMI-A-1 --rows A6 \
     --seconds 25 --trace --out $W/scenA6 $W/drm-harness
  sh ./board-scenarios.sh --device /dev/dri/card0 --connector HDMI-A-1 --rows A4 \
     --seconds 25 --trace --out $W/scenA4 $W/drm-harness'
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scenA6 <board>:$W/scenA4 fetch/
ssh <board> -- 'rm -rf $W; date -u; ls -a /tmp'
# host: RUNDIR/scenarios = A6 from scenA6, A4 from scenA4, A1-A3/A5 (NOT-RUN) from scenA6
echo 6.12.47+rpt-rpi-v8 > RUNDIR/kernel
# every fetched file through scripts/redact-board-log.sh: exit 0, no file changed
sh scripts/board-regression.sh judge RUNDIR --board reterminal --commit 9db962f --date 2026-12-19 \
    --source board --capture none --width 1920 --height 1080 --out summary.txt
```

- **A6 first.** `board-scenarios.sh` runs the selected rows in the fixed order
  A1..A6 whatever the order of `--rows` (read from source, the `for r in A1 A2
  A3 A4 A5 A6` loop of `scripts/board-scenarios.sh`), so `--rows A6,A4` would
  have run A4 first. To run A6 first, the rows were two invocations, A6 then
  A4, with the same options; each marks the other rows `NOT-RUN`. Both
  printed `runner exit status: 0`.
- **Holds.** `--seconds 25`, as on 2026-12-11/12, so the counts compare
  directly; A4 frames 60 (the harness default the script passes).
- **No `--provoke`.** Not part of this item.

## Results

### Runner lines, verbatim (board-clock = host UTC), observed 2026-12-19

From [`runner.txt`](board-scenarios-a4-a6-reterminal-2026-12-19/runner.txt):

```
A6 display-recovery PASS host_start=2026-12-19T12:32:15Z host_end=2026-12-19T12:33:05Z host_seconds=50
runner exit status: 0
A4 lease-loss PASS host_start=2026-12-19T12:33:05Z host_end=2026-12-19T12:33:31Z host_seconds=26
runner exit status: 0
```

(Each invocation also printed `NOT-RUN` lines for the five rows it did not
select; they are in `runner.txt`.)

### A6 display-recovery, verbatim, observed 2026-12-19

[`A6/result.txt`](board-scenarios-a4-a6-reterminal-2026-12-19/A6/result.txt):

```
SCENARIO display-recovery PASS
host_start=2026-12-19T12:32:15Z
host_end=2026-12-19T12:33:05Z
host_seconds=50
exit=0
VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5,6); a new run latched 1501 commits
trace: commit=3002 latched=3002 released=6000 dropped=0 device_lost=0 lines=18014
loss=master made=ok crtc_active_after_loss=false
first=error:validate:Backend(Platform(13)) first_ms=0 second=error:commit:Backend(Rejected) master_back=ok
reported=true still_busy=5,6 last_shown=5,6 not_released=- relatched=1501 crtc_active_end=true
recovery-before: commits=1501 latched=1501
recovery-after: commits=1501 latched=1501
```

The harness records around the loss
([`A6/recovery.log.excerpt.txt`](board-scenarios-a4-a6-reterminal-2026-12-19/A6/recovery.log.excerpt.txt)):

```
before_loss commits=1501 latched=1501 on_screen=5,6
loss method=master crtc=102 result=ok crtc_active=false
loss_attempt step=after-loss report=error:validate:Backend(Platform(13)) after_ms=0 backend_failures=NotMaster{operation:Check,errno:13} device_lost=false pending_latch=false events=-
master_back other_closed=true result=ok
loss_attempt step=master-back report=error:commit:Backend(Rejected) after_ms=0 backend_failures=Refused{operation:Commit,errno:22,primary_unused:false} device_lost=false pending_latch=false events=-
buffers_after_loss states=1:Ready,2:Ready,3:Ready,4:Ready,5:Scanning,6:Scanning,7:Ready,8:Ready busy=5,6
recovery_result loss=master made=ok first=error:validate:Backend(Platform(13)) first_ms=0 reported=true second=error:commit:Backend(Rejected) still_busy=5,6 last_shown=5,6 not_released=- master_back=ok relatched=1501 pending_at_loss=- crtc_active_end=true
```

Summary of the A6 values the plan asked for (observed 2026-12-19):

| Value | This run |
| --- | --- |
| `still_busy` | `5,6` |
| `last_shown` | `5,6` |
| `not_released` | `-` |
| error at validate after the loss | `error:validate:Backend(Platform(13))`, `NotMaster{operation:Check,errno:13}`, after 0 ms; trace `ev=validate ... result=backend.platform errno=13` |
| error at commit after `master_back` | `error:commit:Backend(Rejected)`, `Refused{operation:Commit,errno:22,primary_unused:false}`; trace `ev=commit ... result=backend.rejected` |
| `device_lost` | none: `device_lost=false` in both attempts, trace `device_lost 0`, no `dropped` |
| buffer states after the refusals | 5 and 6 `Scanning`, 1-4 and 7-8 `Ready` |
| new run | `relatched=1501`, `crtc_active_end=true` |

### A4 lease-loss, verbatim, observed 2026-12-19

[`A4/result.txt`](board-scenarios-a4-a6-reterminal-2026-12-19/A4/result.txt):

```
SCENARIO lease-loss PASS
host_start=2026-12-19T12:33:05Z
host_end=2026-12-19T12:33:31Z
host_seconds=26
exit=0
VERDICT revoke PASS 60 frames on planes 91,127, then revoked: DeviceLost once, buffers 3,6 released
trace: commit=60 latched=60 released=120 dropped=0 device_lost=1 lines=365
lease_revoked=1 first_attempt=Err(Backend(DeviceLost)) device_lost_events=1 still_busy=- outputs_after=0 planes_after=0
commit-like records after before_revoke=0
```

From [`A4/revoke.log`](board-scenarios-a4-a6-reterminal-2026-12-19/A4/revoke.log):

```
before_revoke frames=60 releases=118 on_screen=3,6
revoke_result first_attempt=Err(Backend(DeviceLost)) first_attempt_us=6615 second_attempt=Err(Plan(UnknownOutput(OutputId(102)))) device_lost_events=1 released=3,6 still_busy=- outputs_after=0 planes_after=0 events=Released{buffer:BufferId(3)},Released{buffer:BufferId(6)},DeviceLost
VERDICT revoke PASS 60 frames on planes 91,127, then revoked: DeviceLost once, buffers 3,6 released
```

**A4 is PASS here, not the Q-18 FAIL.** `released=3,6` equals `on_screen=3,6`:
no buffer outside the screen was released after the revocation, unlike the
STM32MP257's `released=2,5,3,6` against `on_screen=3,6` (observed 2026-12-08).
— observed 2026-12-19.

### Judge (host), verbatim, observed 2026-12-19

Stdout of `board-regression.sh judge`:

```
ROW A1 log=NOT-RUN picture=NOT-RUN trace=NOT-RUN row=NOT-RUN
ROW A2 log=NOT-RUN picture=NOT-RUN trace=NOT-RUN row=NOT-RUN
ROW A3 log=NOT-RUN picture=NOT-RUN trace=NOT-RUN row=NOT-RUN
ROW A4 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
ROW A5 log=NOT-RUN picture=NOT-RUN trace=NOT-RUN row=NOT-RUN
ROW A6 log=PASS picture=NOT-RUN trace=PASS row=NOT-RUN
judge exit 3
```

Exit 3 is "no FAIL, but a row BLOCKED or NOT-RUN" (read from source,
`scripts/board-regression-README.md`). A1-A3 and A5 were not selected. The
`WHY` lines of the two rows run, from
[`summary.txt`](board-scenarios-a4-a6-reterminal-2026-12-19/summary.txt):

```
WHY A4 log scenario PASS
WHY A4 picture no capture path on this board
WHY A4 trace 1 trace files ok, required events seen
WHY A6 log scenario PASS
WHY A6 picture no capture path on this board
WHY A6 trace 1 trace files ok, required events seen
```

### trace-check counts, verbatim `TRACE` lines, observed 2026-12-19

| Run | lines | check | validate | commit (ok / err) | latched | released | dropped | device_lost | dropped_replaced / dropped_device_lost / latch_timeout / caps_changed |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A6 recovery | 18014 | 3004 | 3004 | 3003 (3002 / 1) | 3002 | 6000 | 0 | 0 | 0 / 0 / 0 / 0 |
| A4 revoke | 365 | 61 | 62 | 60 (60 / 0) | 60 | 120 | 0 | 1 | 0 / 0 / 0 / 0 |

Both traces parsed strictly (`trace lines=18014 failed=0` and the A4 log's
`trace` record; empty `*.trace-check.err`). As on earlier pages, the `trace:`
line of A6's `result.txt` says `commit=3002` while the trace has 3003 commits
(`commit_err 1`, the refused commit): a known reporting detail, not a new
defect.

## Q-07 on vc4 compared with the STM32MP257 record of 2026-12-08

| Question | STM32MP257F-DK, LTDC (observed 2026-12-08, [page](stm32mp257-board-scenarios-2026-12-08.md)) | reTerminal, vc4 (observed 2026-12-19, this page) | Same? |
| --- | --- | --- | --- |
| Refusal at validate after the master loss | `error:validate:Backend(Platform(13))` after 0 ms | `error:validate:Backend(Platform(13))` after 0 ms, `NotMaster{operation:Check,errno:13}` | yes |
| Refusal at the commit after `master_back` | `Rejected` | `error:commit:Backend(Rejected)`, `Refused{operation:Commit,errno:22}` | yes |
| `DeviceLost` on this path | none | none (`device_lost=false`, trace `device_lost 0`) | yes |
| Last latched buffers after the refusals | 7,8 `Scanning` (`still_busy=7,8 last_shown=7,8 not_released=-`) | 5,6 `Scanning` (`still_busy=5,6 last_shown=5,6 not_released=-`) | yes (other buffer ids, same rule: the last frame) |
| Released at the first latch after master back | not shown | **not shown** (see below) | both not measured |
| A6 row | PASS (`relatched=177`) | log/trace PASS (`relatched=1501`), picture NOT-RUN | yes for log/trace |
| A4 row | FAIL (Q-18: `released=2,5,3,6`, `on_screen=3,6`) | log/trace PASS (`released=3,6`, `on_screen=3,6`) | **no** |

**The KEEP behaviour of the Q-07 decision is what vc4 does too:** both
refusals arrive as backend errors without a `DeviceLost`, and the engine keeps
exactly the last latched frame `Scanning`. — observed 2026-12-19; the match with
the decision page is inferred from comparing the two.

**The release at the first latch after master back is not shown by this run.**
In the harness's A6, the first engine never latches after master back: its only
commit after `master_back` is the refused one (`Rejected`, errno 22), and the
"new run" that latches is a new session with its own engine. The trace shows
this: after the refused commit (`seq=9009`) the submission ids restart at
`sub=1` and the `at=` times restart near 0, the new run latches buffers 1 and 2,
and no `ev=released` line names submission 1501 (buffers 5 and 6 of the first
run's last frame): `grep -c "ev=released.* sub=1501"` gives 0
([`A6/recovery.trace.excerpt.txt`](board-scenarios-a4-a6-reterminal-2026-12-19/A6/recovery.trace.excerpt.txt)).
The released count agrees: 6000 = 2 x 1500 per run, so neither run's last
frame was released through a latch. — observed 2026-12-19. That the commit
after `master_back` is refused because the loss left the CRTC off
(`crtc_active_after_loss=false`) and the harness's commit does not turn it back
on is inferred, not checked. The release at the next latch therefore stays
**read from source** and host-tested only:
`crates/composition-core/tests/q07_refused_commit_after_loss.rs`,
`crates/composition-core/tests/q07_refused_commit_edges.rs`,
`crates/composition-fake/tests/q07_master_back_release.rs` and
`crates/composition-fake/tests/q07_master_back_release_bcm2711.rs` (present at
`9db962f`, not run by this item). A board check of it would need a harness step
that keeps the first engine and commits again with the CRTC re-enabled; no such
step exists at `9db962f` (inferred from the records above; `tools/drm-harness`
was not changed here).

## Comparison with the reTerminal run of 2026-12-12 (same board, same holds)

| Row | 2026-12-12 at `5d03f66` (observed 2026-12-12, [page](board-regression-reterminal-2026-12-12.md)) | This run at `9db962f` (observed 2026-12-19) | Difference |
| --- | --- | --- | --- |
| A6 | log/trace PASS; Platform(13) then Rejected; `still_busy=5,6 last_shown=5,6 not_released=-`; commit 3003 (err 1), latched 3002, released 6000, 18014 lines; `relatched=1501` | the same values and counts | none |
| A4 | log/trace PASS; DeviceLost after 6883 us; buffers 3,6 released; 365 lines, commit 60, latched 60, released 120, device_lost 1 | the same; DeviceLost after 6615 us | 268 us in the DeviceLost time, timing noise (inferred), not judged by any leg |

The harness binary grew from 1743624 to 2157928 bytes between the two commits
and the board had been rebooted; neither changed a verdict or a count. —
observed 2026-12-19 compared with observed 2026-12-12.

## Kernel WARNING during A6

The run added 43 dmesg lines
([`dmesg-new.txt`](board-scenarios-a4-a6-reterminal-2026-12-19/dmesg-new.txt)):
one `WARNING: CPU: 3 PID: 2433 at drivers/gpu/drm/vc4/vc4_hvs.c:1064
__vc4_hvs_stop_channel+0x158/0x180 [vc4]`, `Comm: drm-harness`, at uptime
20660.88 s. — observed 2026-12-19. That is about 12:32:40 UTC, inside A6
(inferred from the uptime read at 12:31:25), about 0.2 s after the refused
validate of the trace (`t=20660662...` ns) and just after the new run's first
latches (inferred, assuming the trace clock and the dmesg clock are the same
monotonic clock). It is the same WARNING the 2026-12-11/12 runs saw at the start
of A5; on 2026-12-12 A6 ran after A5 and added no dmesg line. Whether it fires
once per boot or on a particular HVS channel stop is not measured. No leg reads
dmesg; the row passed.

## Result directory

[`board-scenarios-a4-a6-reterminal-2026-12-19/`](board-scenarios-a4-a6-reterminal-2026-12-19/)
holds: `A4/` (all files of the row: `result.txt`, `revoke.log`, `revoke.trace`,
`revoke.trace-check`, empty `revoke.trace-check.err`); `A6/` (`result.txt`,
`recovery.trace-check`, empty `recovery.trace-check.err`, and excerpts of the
log and trace); `summary.txt` (judge); `runner.txt`; `display-stop.txt`,
`display-restore.txt`; `board-before.txt`, `board-after.txt`; `dmesg-new.txt`.
`A6/recovery.log` (280844 bytes) and `A6/recovery.trace` (1908964 bytes) are
not committed because of their size; their sha256, sizes and line counts are
in [`omitted-files.sha256.txt`](board-scenarios-a4-a6-reterminal-2026-12-19/omitted-files.sha256.txt).
Every fetched file went through `scripts/redact-board-log.sh` (no file changed);
`sh scripts/check-no-board-secrets.sh -- <every file of the directory>` printed
`check-no-board-secrets: clean (files)` and `scripts/check-no-farm-ids.sh`
printed `check-no-farm-ids: clean`. The work-directory path `/tmp/rg.*` in the
logs is the board's temporary directory, removed at the end. `BOARD reterminal`
in `summary.txt` is the repository's board label. — observed 2026-12-19.

## Not measured

- The picture leg of A6 and A4 (KVM away): NOT-RUN.
- The release of the last latched buffers at a latch after master back, in the
  same engine (see the Q-07 section).
- Rows A1, A2, A3, A5; `--provoke`, `--provoke-replaced`,
  `--provoke-caps-changed`.
- The DSI-1 panel.
- The cause of the A4 difference against the STM32MP257 (Q-18): this page only
  shows that vc4 at `9db962f` does not reproduce it.
