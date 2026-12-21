# STM32MP257F-DK board scenarios A1-A6 with `--trace`: re-run on current main, observed 2026-11-29 (board clock) / 2026-11-30 (host UTC)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Third board session on the STM32MP257F-DK over ssh only, [`scripts/board-scenarios.sh`](../scripts/board-scenarios.sh) over a fresh `tools/drm-harness` build. It re-checks the A6 display-recovery FAIL of `stm32mp257-board-scenarios-2026-11-28-trace.md` against `stm32mp257-a6-recovery-analysis.md`. Portability evidence only: it never counts toward M1, M2 or M3. No picture, KVM or serial console was used.

> **Note, 2026-12-08 (host UTC):** the description of the `scripts/board-scenarios.sh` row check at "line 577" below is superseded. Commit `52dbfb7` changed that check on main; see [What would settle it](a6-recovery-compare.md#what-would-settle-it) in [`a6-recovery-compare.md`](a6-recovery-compare.md). The observations below are kept unchanged as recorded.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Harness commit | built from `52dbfb7` (main tip); `git merge-base --is-ancestor 21cd12a HEAD` succeeded, so the recovery fix `21cd12a` is in the binary | observed 2026-11-30 |
| Build | `scripts/cross-aarch64.sh -p composition-drm-harness --bin drm-harness` (static aarch64 musl) | observed 2026-11-30 |
| Host UTC times | build 00:39:58-00:40:37; copy 00:40:48-00:40:50; units stopped and run started 00:40:55; units started and checked by 00:42:14; cleanup check 00:42:30 | observed 2026-11-30 |
| Board clock | the script's own `host_start`/`host_end` on the board read 2026-11-29T14:14:43Z to 14:15:51Z, i.e. the board clock is behind the host; not NTP-synchronised | observed 2026-11-30 |
| Kernel | `uname -r` printed `6.6.129` | observed 2026-11-30 |
| Weston before | `systemctl is-active weston-graphical-session seatd-weston` printed `active` and `active`; both stopped (`inactive`, `inactive`) | observed 2026-11-30 |
| Weston after | both units started; `is-active` printed `active` and `active`; the same two lines again at the cleanup check | observed 2026-11-30 |
| `/tmp` | the scratch directory (binary, script, results) was removed; `/tmp` holds only `demo_launcher.lock`, `net_alias`, `netdata-ipc`, `tee-supplicant.env` and `systemd-private-*` entries, as before | observed 2026-11-30 |
| Configuration | no reboot, flashing, boot-media, U-Boot, DRM, udev or seat change, no module load | observed 2026-11-30 |

Command on the board: `sh ./board-scenarios.sh --out OUT --hold 30 --trace ./drm-harness` (A2 hold 30 s). Exit status 1. Summary lines:

```
A1 startup PASS
A2 steady-state PASS
A3 stop-restart PASS
A4 lease-loss PASS
A5 modeset PASS
A6 display-recovery FAIL
```

## Results (observed 2026-11-30)

| Row | Result line | Notes |
| --- | --- | --- |
| A1 startup | `SCENARIO startup PASS` | master and kernel-lease runs, 1 commit each |
| A2 steady state | `SCENARIO steady-state PASS` | 1800 commits latched, 0 dropped |
| A3 stop/restart | `SCENARIO stop-restart PASS` | TERM and KILL each followed by a good restart |
| A4 lease loss | `SCENARIO lease-loss PASS` | 60 latched, `device_lost` 1 |
| A5 modeset | `SCENARIO modeset PASS` | `VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 61 commits latched before, 51 after the switch; 1920x1080@60 restored` |
| A6 display recovery | `SCENARIO display-recovery FAIL` | harness `VERDICT recovery PASS`, script check failed (below) |

### Connector name (connector-name bug)

The connector name is `HDMI-A-1` (`connector=HDMI-A-1 current=1920x1080@60 modes listed=10`; lease record `connector_name=HDMI-A-1`). The old `HDMIA-1` mismatch did not occur and A5 ran (observed 2026-11-30).

### A6 display recovery: still FAIL

Script result lines (verbatim):

```
SCENARIO display-recovery FAIL
failed: buffers still held after the loss: 5,6
```

Harness output for the same run (verbatim, shortened to the decisive records):

```
loss method=master crtc=41 result=ok crtc_active=false
loss_attempt step=after-loss report=error:validate:Backend(Platform(13)) after_ms=0 backend_failures=NotMaster{operation:Check,errno:13} device_lost=false ...
master_back other_closed=true result=ok
loss_attempt step=master-back report=error:commit:Backend(Rejected) after_ms=0 backend_failures=Refused{operation:Commit,errno:22,primary_unused:false} device_lost=false ...
buffers_after_loss states=1:Ready,2:Ready,3:Ready,4:Ready,5:Scanning,6:Scanning,7:Ready,8:Ready busy=5,6
recovery_result loss=master made=ok first=error:validate:Backend(Platform(13)) first_ms=0 reported=true second=error:commit:Backend(Rejected) still_busy=5,6 last_shown=5,6 not_released=- master_back=ok relatched=177 pending_at_loss=- crtc_active_end=true
VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5,6); a new run latched 177 commits
```

Observed: the harness (with `21cd12a`) judges PASS because buffers 5 and 6 are the last latched frame (`last_shown=5,6`); `board-scenarios.sh` (line 577) still fails the row whenever `still_busy` is not `-`. The loss was reported (`reported=true`), the new run latched 177 commits and the CRTC was on at the end.

Inferred: the harness verdict is fixed by `21cd12a`, and the script's row check is the remaining mismatch with it, so the 2026-11-28 FAIL was at least partly a stale check. The engine side is unchanged: after the loss the validate is refused with `NotMaster` (errno 13), the commit after `master_back` is refused with `Refused` (errno 22), no `DeviceLost` is raised and buffers 5 and 6 stay `Scanning`. The next suspect, as the analysis doc says, is the engine's NotMaster/Refused handling; it was not fixed here. `scripts/board-scenarios.sh` is held by plan 461, so the line-577 mismatch is reported, not edited.

### trace-check TRACE counts per run (X-03 on non-NXP hardware)

Every trace file parsed strictly (`trace lines=N failed=0` in each log, `trace-check` exit 0 in the script). The script's cross-check against the harness records raised no mismatch in any row; A6 failed for the reason above (observed 2026-11-30). The counts were read from the script's `*.trace-check` output on the board; `scripts/check-trace-log.sh` was not run separately on the host.

| Run | lines | check | validate | commit (ok / err) | latched | released | dropped | device_lost |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A1 master | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 |
| A1 kernel-lease | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 |
| A2 rotate | 10799 | 1800 | 1800 | 1800 (1800 / 0) | 1800 | 3598 | 0 | 0 |
| A3 TERM | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 |
| A3 restart after TERM | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 |
| A3 KILL | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| A3 restart after KILL | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 |
| A4 revoke | 365 | 61 | 62 | 60 (60 / 0) | 60 | 120 | 0 | 1 |
| A5 modeset | 669 | 112 | 112 | 112 (112 / 0) | 112 | 220 | 0 | 0 |
| A6 recovery | 2150 | 360 | 360 | 359 (358 / 1) | 358 | 712 | 0 | 0 |

`dropped_replaced`, `dropped_device_lost`, `latch_timeout` and `caps_changed` were 0 in every run (observed 2026-11-30). Against 2026-11-28 only A5 differs (112 commits instead of 111, 669 lines instead of 663), and the count agrees with the harness records (observed). The A3 KILL file holds the header line only, as before. No comparison with NXP counts is made here.
