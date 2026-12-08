# Linux board scenarios: A1-A6 re-runs on three DRM boards (2026-11-28 page, runs dated 2026-12-01 to 2026-12-04)

Written 2026-12-04. It holds the dated results of rows A1-A6 of [`board-scenarios.md`](board-scenarios.md) on a NanoPC-T6 (RK3588), a Raspberry Pi 5 (BCM2712, `vc4`) and a reTerminal (CM4), run with `scripts/board-scenarios.sh` over `tools/drm-harness` with trace emission checked by trace-check. The method is in [`linux-board-scenarios.md`](linux-board-scenarios.md) and is not repeated here. These re-runs replace the earlier 2026-11-28 runs of this page, which are not used.

## Portability evidence only

These runs are portability evidence on Linux DRM boards. **They never count toward M1, M2 or M3**: M1 is the i.MX95 Linux run, M2 the i.MX95 Zephyr comparison, and M3 the AM62P run (issue #12). A PASS here does not satisfy any acceptance condition of those milestones and is not to be cited as such.

Tags: **observed** (a board run, dated as in 2026-12-04), **read from source** (a repository file, named), **inferred** (a conclusion from the above).

This page was written from the handoff notes of the per-row re-run items (NanoPC-T6 run 2026-12-07, reTerminal and RPi5 runs 2026-12-08), not from the raw logs. For those two boards the Host time column holds each row's start-end UTC time from the run's own host-time record, and the Detail column holds the per-row trace counts as parsed by trace-check (hdr/commit/latched/released/dropped, then any other event types). For the RPi5 the table is the 2026-12-08 post-fix run's per-row record (host start-end times and trace counts from the run report). The provoked `latch_timeout` and `dropped(device_lost)` rows were not run on any board (not run, not missing).

## Board: NanoPC-T6

observed 2026-12-07: connector HDMI-A-1 on card0, 1920x1080@60, planes 57 (bottom) and 63 (top), repository commit `77e04e8f`, options `--trace --seconds 30 --hold 30 --pause 30 --modeset-compare drawing`. A5 switched to 1920x1080@50 and restored 1920x1080@60. No display manager was active before or after; nothing was stopped. Pictures were taken by hand from the KVM 21-22 s into each hold and judged with `camera-check.py --panel full`, because the picture hook could not run on the board; the picture timing is therefore not the script's own.

| Row | Verdict | Host time | Tag | Detail |
|---|---|---|---|---|
| A1 | PASS | 2026-12-07T15:06:23Z | observed | observed 2026-12-07: run 15:06:23Z-15:07:24Z UTC (start is Host time); trace hdr 2, commit 2, latched 2, released 0, dropped 0, check 2, validate 2, commit_ok 2; pictures: master FAIL (kernel console shown), kernel-lease PASS |
| A2 | PASS | 2026-12-07T15:07:24Z | observed | observed 2026-12-07: run 15:07:24Z-15:07:54Z UTC (start is Host time); trace hdr 1, commit 1800, latched 1800, released 3598, dropped 0, check 1800, validate 1800, commit_ok 1800; picture PASS |
| A3 | PASS | 2026-12-07T15:07:54Z | observed | observed 2026-12-07: run 15:07:54Z-15:10:55Z UTC (start is Host time); trace hdr 4, commit 3, latched 3, released 0, dropped 0, check 3, validate 3, commit_ok 3 (the KILL run left only its hdr line); pictures: hold PASS, post-stop PASS, restart FAIL (console shown, TERM and KILL) |
| A4 | FAIL | 2026-12-07T15:10:55Z | observed | observed 2026-12-07: run 15:10:55Z-15:11:27Z UTC (start is Host time); trace hdr 1, commit 60, latched 60, released 120, dropped 0, check 61, validate 62, commit_ok 60, device_lost 1; picture PASS; harness says buffer 2 was released after the revocation but was not on screen |
| A4 re-run | PASS | 2026-12-08T10:40:08Z | observed | observed 2026-12-08: run 10:40:08Z-10:40:49Z UTC (start is Host time), 41 s; commit `70eb9fd8` (read from git: an ancestor of `a500ebca`, merged on main), `--trace --rows A4 --seconds 40`, connector HDMI-A-1; trace lines 365, hdr 1, commit 60, latched 60, released 120, dropped 0, check 61, validate 62, commit_ok 60, commit_err 0, device_lost 1; revoke record: 60 frames, buffers 3 and 6 released, DeviceLost once; the earlier A4 FAIL on this board was the harness regression from `eec36c9f`, fixed by draining pending events before the revoke (commit `70eb9fd8`); read from source, and the cure is inferred from the same row passing on the same setup, since the unfixed binary was not re-run; no picture verdict: the KVM shot was taken after the revoke and shows the kernel console, and `camera-check.py` exited 2 because Pillow is missing |
| A5 | PASS | 2026-12-07T15:11:27Z | observed | observed 2026-12-07: run 15:11:27Z-15:11:58Z UTC (start is Host time); trace hdr 1, commit 1562, latched 1562, released 3120, dropped 0, check 1562, validate 1562, commit_ok 1562; 61 commits latched before and 1501 after the switch; picture PASS |
| A6 | PASS | 2026-12-07T15:11:58Z | observed | observed 2026-12-07: run 15:11:58Z-15:12:59Z UTC (start is Host time); trace hdr 1, commit 3603, latched 3602, released 7200, dropped 0, check 3604, validate 3604, commit_ok 3602, commit_err 1; master loss reported after 0 ms, a new run latched 1801 commits; picture before PASS, after FAIL (old picture still shown) |

- observed 2026-12-07: no `dropped`, `latch_timeout` or `caps_changed` event appeared, as expected without `--provoke`.
- observed 2026-12-07: A4 FAILs again on the revoke release check, with `device_lost` 1 and `dropped` 0. The earlier run (2026-12-04, commit `c0749ba3`) was inferred to be a harness fault; the root cause is still not established, so this page does not call it an engine fault. It stays an open finding.
- observed 2026-12-07: the A6 after-picture still showed the old picture although the new run reported 1801 latched commits; the A1 master and both A3 restart pictures showed the kernel console. These are open findings, not explained here.
- inferred: the picture hook was not run as designed, so these picture verdicts show what the screen displayed, not that the hook works.

## Board: RPi5

observed 2026-12-08: connector HDMI-A-1 on card1 (20 modes), kernel 6.18.50, harness built locally as commit `10799612` (the report names it; it is not in this repository, so the build cannot be checked against history; inferred to carry the revoke-drain fix `70eb9fd8`, which the run report calls "the revoke drain fix"), options `--trace --seconds 45 --hold 45 --pause 45 --modeset-compare drawing`, no `--provoke`, run as the board user through the `video` group. Whole-run window 10:25:21Z-10:35:12Z UTC (host time; the board clock agreed to about 1 s). No display unit was active before or after (`display-guard.sh detect` printed nothing); nothing was stopped. The picture hook cannot reach the KVM from the board, so pictures were taken by hand from the host 24-26 s into each hold, two shots each, and judged by eye; `camera-check.py` was not run (Pillow missing), so every picture verdict is inferred. The earlier 2026-12-03 run (commit `c266044`, window 18:37:23Z-18:44:30Z, all rows PASS, no per-row times or counts recorded) is summarised below the table.

| Row | Verdict | Host time | Tag | Detail |
|---|---|---|---|---|
| A1 | PASS | 2026-12-08T10:25:22Z | observed | observed 2026-12-08: run 10:25:22Z-10:26:52Z UTC (90 s; start is Host time); trace master hdr 1, commit 1, latched 1, released 0, dropped 0, check 1, validate 1, commit_ok 1; kernel-lease identical; picture (by eye, inferred; no camera-check verdict): master shows the console from a single shot, possibly stale, kernel-lease shows the scene |
| A2 | PASS | 2026-12-08T10:26:52Z | observed | observed 2026-12-08: run 10:26:52Z-10:27:37Z UTC (45 s; start is Host time); trace hdr 1, commit 2700, latched 2700, released 5398, dropped 0, check 2700, validate 2700, commit_ok 2700; picture (by eye, inferred): scene shown |
| A3 | PASS | 2026-12-08T10:27:37Z | observed | observed 2026-12-08: run 10:27:37Z-10:32:08Z UTC (271 s; start is Host time); trace TERM run hdr 1, commit 1, latched 1, released 0, dropped 0; restart after TERM identical; KILL run hdr 1 and no other line (hdr only); restart after KILL identical; pictures (by eye, inferred): TERM hold and post-stop shown, restart after TERM shows the console in both shots, KILL hold shown, KILL post-stop and restart not taken |
| A4 re-run | PASS | 2026-12-08T10:32:08Z | observed | observed 2026-12-08: run 10:32:08Z-10:32:54Z UTC (46 s; start is Host time); trace hdr 1, commit 60, latched 60, released 120, dropped 0, check 61, validate 62, commit_ok 60, device_lost 1; revoke record: 60 frames, buffers 3 and 6 released, DeviceLost once; picture (by eye, inferred): scene shown |
| A5 | PASS | 2026-12-08T10:32:54Z | observed | observed 2026-12-08: run 10:32:54Z-10:33:40Z UTC (46 s; start is Host time); trace hdr 1, commit 2312, latched 2312, released 4620, dropped 0, check 2312, validate 2312, commit_ok 2312; 61 commits latched before and 2251 after the switch (1920x1080@60 to @50, restored); picture (by eye, inferred): scene shown after the switch |
| A6 | PASS | 2026-12-08T10:33:40Z | observed | observed 2026-12-08: run 10:33:40Z-10:35:10Z UTC (90 s; start is Host time); trace hdr 1, commit 5403, latched 5402, released 10800, dropped 0, check 5404, validate 5404, commit_ok 5402, commit_err 1; master loss reported after 0 ms, a new run latched 2701 commits; pictures (by eye, inferred): scene shown before and after |

- observed 2026-12-08: all six rows PASS on the post-fix build, including A4. The VERDICT lines read two-planes PASS (A1, A3), rotate PASS 2700 frames (A2), revoke PASS (A4), modeset PASS (A5) and recovery PASS (A6).
- observed 2026-12-08: no `dropped`, `latch_timeout` or `caps_changed` event appeared, as expected without `--provoke`.
- inferred: the A1 master picture is unreliable, since a first KVM shot can be stale (at A1 kernel-lease the first shot showed the console and the second the scene) and the master picture is a single shot. The A3 restart-after-TERM console picture showed in both shots, so it probably reflects the screen.
- observed 2026-12-08: an earlier RPi5 re-run the same morning (trace on, nothing stopped) ended at 08:06:03Z UTC with exit 1: A1, A2, A3, A5, A6 PASS and A4 FAIL; its per-row times and counts were not recorded. inferred: that A4 FAIL is the same harness regression as on the T6 and reTerminal, as it shows the same verdict pattern.
- observed 2026-12-03: the first RPi5 run passed A1-A6 with every picture PASS except the A1 master picture (tty console, inferred as a capture artefact); no per-row times or counts were recorded.
- read from source: the A4 FAIL on the T6 and reTerminal is a harness regression, not an engine behaviour. In `tools/drm-harness/src/session.rs` (`wait_presented`, `drain`), commit `eec36c9f` puts the events after the awaited one into the `pending` queue that `drain()` returns first; `revoke` in `tools/drm-harness/src/scenarios.rs` had no drain between the last `present()` and the revoke, so the previous pair's Released events failed the "not on screen" release check. The fix `70eb9fd8` drains first. The fix and the re-runs are the A4 re-run rows; the observed A4 FAIL rows stay as they are.

## Board: reTerminal

observed 2026-12-08: repository commit `77cb017d`, card0. Rows A1-A4 and A6 ran on DSI-1 (720x1280@60, planes 79 and 127). Row A5 ran in a separate invocation on HDMI-A-1 (1920x1080@60 to 1920x1080@50, then restored; planes 91 and 127). `--trace` was on everywhere. Holds were 5 s. No camera or KVM was used, so there are no pictures. No display stack was active before or after; nothing was stopped.

| Row | Verdict | Host time | Tag | Detail |
|---|---|---|---|---|
| A1 | PASS | 2026-12-08T05:45:20Z | observed | observed 2026-12-08: run 05:45:20Z-05:45:31Z UTC (start is Host time); trace hdr 2, commit 2, latched 2, released 0, dropped 0, check 2, validate 2, commit_ok 2; no picture |
| A2 | PASS | 2026-12-08T05:45:31Z | observed | observed 2026-12-08: run 05:45:31Z-05:45:36Z UTC (start is Host time); trace hdr 1, commit 300, latched 300, released 598, dropped 0, check 300, validate 300, commit_ok 300; no picture |
| A3 | PASS | 2026-12-08T05:45:36Z | observed | observed 2026-12-08: run 05:45:36Z-05:46:07Z UTC (start is Host time); trace hdr 4, commit 3, latched 3, released 0, dropped 0, check 3, validate 3, commit_ok 3 (the KILL run flushed 1 line); no picture |
| A4 | FAIL | 2026-12-08T05:46:07Z | observed | observed 2026-12-08: run 05:46:07Z-05:46:13Z UTC (start is Host time); trace hdr 1, commit 60, latched 60, released 120, dropped 0, check 61, validate 62, commit_ok 60, device_lost 1; no picture; FAIL in 3 of 3 attempts on both connectors (retry 05:47:37Z-05:47:43Z, HDMI-A-1 diagnostic 05:49:10Z-05:49:16Z, same counts) |
| A4 re-run | PASS | 2026-12-08T10:34:16Z | observed | observed 2026-12-08: two runs, 10:34:16Z-10:34:27Z and 10:34:28Z-10:34:39Z UTC (first start is Host time), 11 s each; commit `a500ebca` (read from git: on main, contains `70eb9fd8`), `--trace --rows A4 --seconds 10`, DSI-1; trace lines 365, hdr 1, commit 60, latched 60, released 120, dropped 0, check 61, validate 62, commit_ok 60, commit_err 0, device_lost 1, same in both runs (trace-check was run on the first only); the earlier A4 FAIL on this board was the harness regression from `eec36c9f`, fixed by draining pending events before the revoke (commit `70eb9fd8`); read from source, and the cure is inferred from the same row passing on the same setup, since the unfixed binary was not re-run; no picture |
| A5 | PASS | 2026-12-08T05:48:04Z | observed | observed 2026-12-08: run 05:48:04Z-05:48:11Z UTC (start is Host time); trace hdr 1, commit 312, latched 312, released 620, dropped 0, check 312, validate 312, commit_ok 312; 61 commits latched before and 251 after the switch; no picture |
| A6 | PASS | 2026-12-08T05:46:13Z | observed | observed 2026-12-08: run 05:46:13Z-05:46:24Z UTC (start is Host time); trace hdr 1, commit 601, latched 600, released 1196, dropped 0, check 602, validate 602, commit_ok 600, commit_err 1; master loss reported after 0 ms, a new run latched 300 commits; no picture |

- observed 2026-12-08: the A4 FAIL is the revoke release check (buffer 2 released after the revocation but not on screen). The engine released 4 buffers after the revoke, the on-screen pair 3,6 plus the previous pair 2,5. read from source: the harness check in `tools/drm-harness/src/scenarios.rs` allows only released ⊆ on screen ∪ pending. The root cause is not established; the same FAIL is on the T6, so it is not board-specific (inferred).
- observed 2026-12-08: no `dropped`, `latch_timeout` or `caps_changed` event appeared, as expected without `--provoke`.
- observed 2026-12-08: the A5 mode list of HDMI-A-1 had 20 modes and the connector was connected.

## Not run

- not run: provoked `latch_timeout` and `dropped(device_lost)` rows, on all three boards.

## What is left

- observed 2026-12-08: the A4 re-runs after the revoke-drain fix are in the tables (T6, reTerminal, RPi5), all PASS.
- read from git: the fix `70eb9fd8` (committed 10:22:56Z) is an ancestor of `a500ebca` (committed 10:27:58Z), which is on main; the reTerminal re-run (10:34Z) and T6 re-run (10:40Z) were built from commits that contain it. The RPi5 run built the local commit `10799612`, which is not in this repository.
- inferred: A5 and A6 were not re-run on the T6 and reTerminal and may share the queued-event problem; this was not audited.
- inferred: folding these results into `board-scenarios.md` and `platform-capabilities.md` and updating X-02 and X-03 in `open-issues.md` is left to the owner of those files.
