# STM32MP257F-DK board scenarios A1-A6 with `--trace`: observed 2026-12-08

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Third `--trace` run of rows A1-A6 of [`board-scenarios.md`](board-scenarios.md) on the STM32MP257F-DK (ST LTDC, `stm` DRM driver, HDMI sink at 1920x1080), over ssh only, with [`scripts/board-scenarios.sh`](../scripts/board-scenarios.sh) on main `eee299cb` (after the A6 `still_busy` change of `52dbfb7`). It follows `stm32mp257-board-scenarios-2026-11-28-trace.md` and [`stm32mp257-board-scenarios-2026-11-29-a6.md`](stm32mp257-board-scenarios-2026-11-29-a6.md).

Portability evidence only: it never counts toward M1, M2 or M3. Tags: **observed** (this session, 2026-12-08), **inferred**. No picture verdicts: the KVM capture failed in the newest rehearsal ([`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md), 2026-12-08, 'capture fails'), so the hook only marked the holds.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Host UTC times | build 09:46:26-09:47:43; copy 09:47:46-09:47:50; units stopped 09:47:55; run 09:47:55-09:49:05; extra A4 reruns 09:49:16-09:49:29; cleanup and units started about 09:49:35; first `is-active` check 09:49:42, second 09:49:58. The board clock is not NTP-synchronised: the script's `host_start=` lines show 2026-12-05T08:35-08:37Z, three days behind the host | observed 2026-12-08 |
| Kernel | `uname -r` printed `6.6.129` | observed 2026-12-08 |
| Harness | `scripts/cross-aarch64.sh -p composition-drm-harness --bin drm-harness` (static aarch64 musl) from main `eee299cb`; only the binary and `scripts/board-scenarios.sh` were copied, to one directory under `/tmp` on the board | observed 2026-12-08 |
| Weston before | `systemctl is-active weston-graphical-session seatd-weston` printed `failed` and `active`, not `active` twice: `weston-graphical-session` had been in `failed` (exit-code, `weston.service` start failed) since 2026-12-04 15:42 UTC, before this session. Both units were stopped (`failed`, `inactive`) | observed 2026-12-08 |
| Weston after | the directory was removed (`/tmp` holds only what it held before, plus the demo launcher lock file); both units started; `systemctl is-active weston-graphical-session seatd-weston` printed `active` and `active` at 09:49:42, and again `active` and `active` at 09:49:58 | observed 2026-12-08 |
| Configuration | no reboot, flashing, boot-media, U-Boot, DRM, udev or seat change, no module load, no console or reset | observed 2026-12-08 |

Command line on the board (A2 hold 30 s = 1800 frames at the assumed 60 fps): (a chosen value; the 60 fps is assumed, not measured)

```
sh ./board-scenarios.sh --out OUT --hold 30 --trace --hook "logger -t bscen-hook" ./drm-harness
```

Exit status **1** (A4 FAILed). Summary lines printed by the script (verbatim, board-clock times):

```
A1 startup PASS host_start=2026-12-05T08:35:32Z host_end=2026-12-05T08:35:38Z host_seconds=6
A2 steady-state PASS host_start=2026-12-05T08:35:38Z host_end=2026-12-05T08:36:09Z host_seconds=31
A3 stop-restart PASS host_start=2026-12-05T08:36:09Z host_end=2026-12-05T08:36:28Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-05T08:36:28Z host_end=2026-12-05T08:36:32Z host_seconds=4
A5 modeset PASS host_start=2026-12-05T08:36:32Z host_end=2026-12-05T08:36:34Z host_seconds=2
A6 display-recovery PASS host_start=2026-12-05T08:36:34Z host_end=2026-12-05T08:36:41Z host_seconds=7
```

Note on the dates (added 2026-12-08, recorded lines unchanged): the `host_start=` and `host_end=` values above read 2026-12-05T08:35:32Z to 08:36:41Z, while the title and the host UTC times in the first table (build 09:46:26 to second `is-active` check 09:49:58) belong to 2026-12-08. The first table already says these lines come from the board clock, not NTP-synchronised, and three days behind the host. This file records no other source for the difference; the 2026-12-05 date is the board clock's, not the day of the run.

The two `systemctl is-active` outputs after the run (verbatim):

```
active
active
```

## Results per row

Connector name the harness used: **`HDMI-A-1`** (`connector=HDMI-A-1 current=1920x1080@60 modes listed=10`; lease record `connector_name=HDMI-A-1`). The old `HDMIA-1` mismatch did not occur (observed 2026-12-08).

| Row | Result line | Harness verdict line | Picture |
| --- | --- | --- | --- |
| A1 startup | `SCENARIO startup PASS` | `VERDICT two-planes PASS 2 buffers on planes 34,42 (bottom,top)` (master and kernel-lease) | not observed |
| A2 steady state | `SCENARIO steady-state PASS` | `VERDICT rotate PASS 1800 frames, 3 buffers per plane, 3598 releases in order, 0 dropped, 0 missed vblanks` | not observed (observed 2026-12-08) |
| A3 stop/restart | `SCENARIO stop-restart PASS` | TERM exit 0, KILL exit 137, both restarts `VERDICT two-planes PASS` | not observed |
| A4 lease loss | `SCENARIO lease-loss FAIL` | `VERDICT revoke FAIL buffer 2 released after the revocation but was not on screen` | not observed |
| A5 modeset | `SCENARIO modeset PASS` | `VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 60 commits latched before, 51 after the switch; 1920x1080@60 restored` | not observed |
| A6 display recovery | `SCENARIO display-recovery PASS` | `VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (7,8); a new run latched 177 commits` | not observed (observed 2026-12-08) |

All rows observed 2026-12-08.

### A6 display recovery: PASS now

The script row passes: `still_busy=7,8 last_shown=7,8 not_released=-`, `reported=true`, `relatched=177`, `crtc_active_end=true`. The line-577 mismatch of the 2026-11-29 run (script failed the row whenever `still_busy` was not `-`) is gone with the changed check. The engine side is as before: the validate after the loss is refused with errno 13 (`NotMaster`), the commit after `master_back` with `Rejected`, no `DeviceLost`, and buffers 7 and 8 (the last latched frame) stay `Scanning` (`buffers_after_loss`), observed 2026-12-08. The script now accepts that; whether the engine should release them stays open (see the analysis in the 2026-11-29 file).

### A4 lease loss: new FAIL

```
before_revoke frames=60 releases=116 on_screen=3,6
revoke_result first_attempt=Err(Backend(DeviceLost)) second_attempt=Err(Plan(UnknownOutput(OutputId(41)))) device_lost_events=1 released=2,5,3,6 still_busy=- outputs_after=0 planes_after=0
VERDICT revoke FAIL buffer 2 released after the revocation but was not on screen
```

A4 PASSed on 2026-11-28 and 2026-11-29 (60 commits, `device_lost_events=1`). Three further A4-only runs on the board (`--rows A4 --trace`, 09:49:16-09:49:29 UTC) failed the same way with the same buffers (`on_screen=3,6`, `released=2,5,3,6`), so it is deterministic here, not a race. The rest of the A4 result is as expected: the first frame after the revocation gave `DeviceLost`, the second `UnknownOutput`, one `DeviceLost` event, nothing still busy, no output or plane left, and no commit-like record after `before_revoke`. The failing check is the harness's `released` set against `on_screen` and `pending` in `tools/drm-harness/src/scenarios.rs` (the "was not on screen" branch). Inferred: buffers 2 and 5 were the commit still in flight when the lease was revoked (engine-side pending), which the harness did not list as `pending`; the harness check or the engine's release of in-flight buffers needs a look. Not fixed here (`tools/drm-harness/**` is held by plan 461); reported as a new defect, not specific to LTDC as far as this record shows (no NXP run of the same harness commit is compared here).

## trace-check TRACE counts per run (X-03 on non-NXP hardware)

Every trace file parsed strictly (`trace lines=N failed=0` in each log, `trace-check` exit 0 in the script). The script's cross-check of the counts against the harness records raised no mismatch in any row; A4 failed for the reason above. Counts read from the script's `*.trace-check` output on the board (`TRACE` lines).

| Run | TRACE lines | check | validate | commit (ok / err) | latched | released | dropped | device_lost |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A1 master | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 |
| A1 kernel-lease | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 |
| A2 rotate | 10799 | 1800 | 1800 | 1800 (1800 / 0) | 1800 | 3598 | 0 | 0 |
| A3 TERM | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 |
| A3 restart after TERM | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 |
| A3 KILL | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| A3 restart after KILL | 5 | 1 | 1 | 1 (1 / 0) | 1 | 0 | 0 | 0 |
| A4 revoke | 365 | 61 | 62 | 60 (60 / 0) | 60 | 120 | 0 | 1 |
| A5 modeset | 663 | 111 | 111 | 111 (111 / 0) | 111 | 218 | 0 | 0 |
| A6 recovery | 2144 | 359 | 359 | 358 (357 / 1) | 357 | 710 | 0 | 0 |

`dropped_replaced`, `dropped_device_lost`, `latch_timeout` and `caps_changed` were 0 in every run (observed 2026-12-08). The A3 KILL file holds the header line only, as before.

## Comparison

- Against 2026-11-28: A1, A2, A3 and A4 trace counts are identical, A5 is identical (111 commits, 663 lines; the 2026-11-29 run had 112 and 669), A6 differs in size by run timing only (this run: 358 commits, 357 latched, 2144 lines, as in the table; 2026-11-28: 359 commits, 358 latched, 2150 lines) and now PASSes in the script. The A5 modeset latched 60 before and 51 after the switch (61 and 50 on 2026-11-28).
- Against [2026-11-29](stm32mp257-board-scenarios-2026-11-29-a6.md): A5 PASS and the `HDMI-A-1` connector are unchanged; A6 moved from script FAIL (`failed: buffers still held after the loss: 5,6`) to PASS with the harness verdict unchanged (`VERDICT recovery PASS`); the `still_busy` buffers are 7,8 this time, the last latched frame as before. A4 moved from PASS to FAIL.
- Kernel (`6.6.129`) and image are unchanged, so the A4 change comes from the repository (harness or engine), not the board. No bisect was done.

## What this run does not show

- No picture judgement (capture fails).
- A2 is a 30-second hold, not the design's long run; no memory bound.
- No `--provoke` runs.
- No comparison with NXP counts.
