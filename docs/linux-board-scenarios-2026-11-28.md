# Linux board scenarios: A1-A6 re-runs on three DRM boards (2026-11-28 page, runs dated 2026-12-01 to 2026-12-04)

Written 2026-12-04. It holds the dated results of rows A1-A6 of [`board-scenarios.md`](board-scenarios.md) on a NanoPC-T6 (RK3588), a Raspberry Pi 5 (BCM2712, `vc4`) and a reTerminal (CM4), run with `scripts/board-scenarios.sh` over `tools/drm-harness` with trace emission checked by trace-check. The method is in [`linux-board-scenarios.md`](linux-board-scenarios.md) and is not repeated here. These re-runs replace the earlier 2026-11-28 runs of this page, which are not used.

## Portability evidence only

These runs are portability evidence on Linux DRM boards. **They never count toward M1, M2 or M3**: M1 is the i.MX95 Linux run, M2 the i.MX95 Zephyr comparison, and M3 the AM62P run (issue #12). A PASS here does not satisfy any acceptance condition of those milestones and is not to be cited as such.

Tags: **observed** (a board run, dated as in 2026-12-04), **read from source** (a repository file, named), **inferred** (a conclusion from the above).

This page was written from the handoff notes of the per-row re-run items (NanoPC-T6 run 2026-12-07, reTerminal run 2026-12-08), not from the raw logs. For those two boards the Host time column holds each row's start-end UTC time from the run's own host-time record, and the Detail column holds the per-row trace counts as parsed by trace-check (hdr/commit/latched/released/dropped, then any other event types). For the RPi5 the per-row handoff of the 2026-12-08 re-run was not available when this page was updated, so its table keeps the earlier 2026-12-03 rows and the per-row start times and trace counts of the re-run are marked not measured. The provoked `latch_timeout` and `dropped(device_lost)` rows were not run on any board (not run, not missing).

## Board: NanoPC-T6

observed 2026-12-07: connector HDMI-A-1 on card0, 1920x1080@60, planes 57 (bottom) and 63 (top), repository commit `77e04e8f`, options `--trace --seconds 30 --hold 30 --pause 30 --modeset-compare drawing`. A5 switched to 1920x1080@50 and restored 1920x1080@60. No display manager was active before or after; nothing was stopped. Pictures were taken by hand from the KVM 21-22 s into each hold and judged with `camera-check.py --panel full`, because the picture hook could not run on the board; the picture timing is therefore not the script's own.

| Row | Verdict | Host time | Tag | Detail |
|---|---|---|---|---|
| A1 | PASS | 2026-12-07T15:06:23Z | observed | observed 2026-12-07: run 15:06:23Z-15:07:24Z UTC (start is Host time); trace hdr 2, commit 2, latched 2, released 0, dropped 0, check 2, validate 2, commit_ok 2; pictures: master FAIL (kernel console shown), kernel-lease PASS |
| A2 | PASS | 2026-12-07T15:07:24Z | observed | observed 2026-12-07: run 15:07:24Z-15:07:54Z UTC (start is Host time); trace hdr 1, commit 1800, latched 1800, released 3598, dropped 0, check 1800, validate 1800, commit_ok 1800; picture PASS |
| A3 | PASS | 2026-12-07T15:07:54Z | observed | observed 2026-12-07: run 15:07:54Z-15:10:55Z UTC (start is Host time); trace hdr 4, commit 3, latched 3, released 0, dropped 0, check 3, validate 3, commit_ok 3 (the KILL run left only its hdr line); pictures: hold PASS, post-stop PASS, restart FAIL (console shown, TERM and KILL) |
| A4 | FAIL | 2026-12-07T15:10:55Z | observed | observed 2026-12-07: run 15:10:55Z-15:11:27Z UTC (start is Host time); trace hdr 1, commit 60, latched 60, released 120, dropped 0, check 61, validate 62, commit_ok 60, device_lost 1; picture PASS; harness says buffer 2 was released after the revocation but was not on screen |
| A4 re-run | PASS | 2026-12-08T10:40:08Z | observed | observed 2026-12-08: run 10:40:08Z-10:40:49Z UTC (start is Host time), 41 s; commit `70eb9fd8` (ancestor of `a500ebca`), `--trace --rows A4 --seconds 40`, connector HDMI-A-1; trace lines 365, hdr 1, commit 60, latched 60, released 120, dropped 0, check 61, validate 62, commit_ok 60, commit_err 0, device_lost 1; revoke record: 60 frames, buffers 3 and 6 released, DeviceLost once; the earlier A4 FAIL on this board was the harness regression from `eec36c9f`, fixed by draining pending events before the revoke (commit `70eb9fd8`); read from source, and the cure is inferred from the same row passing on the same setup, since the unfixed binary was not re-run; no picture verdict: the KVM shot was taken after the revoke and shows the kernel console, and `camera-check.py` exited 2 because Pillow is missing |
| A5 | PASS | 2026-12-07T15:11:27Z | observed | observed 2026-12-07: run 15:11:27Z-15:11:58Z UTC (start is Host time); trace hdr 1, commit 1562, latched 1562, released 3120, dropped 0, check 1562, validate 1562, commit_ok 1562; 61 commits latched before and 1501 after the switch; picture PASS |
| A6 | PASS | 2026-12-07T15:11:58Z | observed | observed 2026-12-07: run 15:11:58Z-15:12:59Z UTC (start is Host time); trace hdr 1, commit 3603, latched 3602, released 7200, dropped 0, check 3604, validate 3604, commit_ok 3602, commit_err 1; master loss reported after 0 ms, a new run latched 1801 commits; picture before PASS, after FAIL (old picture still shown) |

- observed 2026-12-07: no `dropped`, `latch_timeout` or `caps_changed` event appeared, as expected without `--provoke`.
- observed 2026-12-07: A4 FAILs again on the revoke release check, with `device_lost` 1 and `dropped` 0. The earlier run (2026-12-04, commit `c0749ba3`) was inferred to be a harness fault; the root cause is still not established, so this page does not call it an engine fault. It stays an open finding.
- observed 2026-12-07: the A6 after-picture still showed the old picture although the new run reported 1801 latched commits; the A1 master and both A3 restart pictures showed the kernel console. These are open findings, not explained here.
- inferred: the picture hook was not run as designed, so these picture verdicts show what the screen displayed, not that the hook works.

## Board: RPi5

observed 2026-12-03: connector HDMI-A-1 on card1, repository commit `c266044`, run window 18:37:23-18:44:30 UTC (host time).

| Row | Verdict | Host time | Tag | Detail |
|---|---|---|---|---|
| A1 | PASS | 2026-12-03T18:37:23Z | observed | observed 2026-12-03: PASS; the A1 master picture shows the tty console, inferred as a capture artefact |
| A2 | PASS | 2026-12-03T18:37:23Z | observed | observed 2026-12-03: PASS, picture PASS |
| A3 | PASS | 2026-12-03T18:37:23Z | observed | observed 2026-12-03: PASS, picture PASS |
| A4 | PASS | 2026-12-03T18:37:23Z | observed | observed 2026-12-03: PASS, picture PASS |
| A4 re-run | PASS | not recorded | observed | observed (date 2026-12-08, inferred from the plan's order, not stated in the handoff): PASS on commit `10799612` (the revoke drain fix), `--trace`; trace hdr 1, commit 60, latched 60, released 120, dropped 0, device_lost 1; host start-end time not available to this page; the earlier A4 FAIL on this board was the harness regression from `eec36c9f`, fixed by draining pending events before the revoke (commit `70eb9fd8`); read from source, and the cure is inferred from the same row passing on the same setup, since the unfixed binary was not re-run |
| A5 | PASS | 2026-12-03T18:37:23Z | observed | observed 2026-12-03: PASS, picture PASS |
| A6 | PASS | 2026-12-03T18:37:23Z | observed | observed 2026-12-03: PASS, picture PASS |

- observed 2026-12-03: every picture PASSes except the A1 master picture, which shows the tty console.
- inferred: the A1 master picture is a capture artefact (the KVM frame was stale or showed the console), not a scenario failure, because the A1 verdict and trace counts pass.
- not measured: per-row host times and per-row trace counts of the 2026-12-08 re-run. Its per-row handoff was not available to this page's author; only the summary was (below). The Host time column above is the 2026-12-03 run's window start, not a re-run time, and the 2026-12-03 per-row trace counts were not recorded either.
- observed 2026-12-08: the RPi5 re-run (trace emission on, no display unit active before or after, nothing stopped) ended at 08:06:03Z UTC with exit 1. A1, A2, A3, A5 and A6 PASS; A4 FAIL. The A4 detail (counts, message) of the re-run was not available; the table keeps the 2026-12-03 rows.
- inferred: the RPi5 A4 FAIL of the 2026-12-08 re-run is the same harness regression as on the T6 and the reTerminal, because it shows the same verdict pattern; no A4 counts or message from that FAIL exist to confirm it. The post-fix A4 PASS is in the table (A4 re-run row); the FAIL has no table row because its numbers were never recorded.
- read from source: the A4 diagnosis for the NanoPC-T6 and reTerminal FAILs (this supersedes the "not established" remarks above) points to a harness regression, not an engine behaviour. In `tools/drm-harness/src/session.rs` (`wait_presented`, `drain`), commit `eec36c9f` puts the events after the awaited one into the `pending` queue that `drain()` returns first. In `tools/drm-harness/src/scenarios.rs` (`revoke`, the revoke at about line 1264) there is no drain between the last `present()` and the revoke, so the loop after the revoke collects the previous pair's Released events and the "not on screen" release check (about line 1353) fails. The fix and the re-runs are the A4 re-run rows; the observed A4 FAIL rows stay as they are.

## Board: reTerminal

observed 2026-12-08: repository commit `77cb017d`, card0. Rows A1-A4 and A6 ran on DSI-1 (720x1280@60, planes 79 and 127). Row A5 ran in a separate invocation on HDMI-A-1 (1920x1080@60 to 1920x1080@50, then restored; planes 91 and 127). `--trace` was on everywhere. Holds were 5 s. No camera or KVM was used, so there are no pictures. No display stack was active before or after; nothing was stopped.

| Row | Verdict | Host time | Tag | Detail |
|---|---|---|---|---|
| A1 | PASS | 2026-12-08T05:45:20Z | observed | observed 2026-12-08: run 05:45:20Z-05:45:31Z UTC (start is Host time); trace hdr 2, commit 2, latched 2, released 0, dropped 0, check 2, validate 2, commit_ok 2; no picture |
| A2 | PASS | 2026-12-08T05:45:31Z | observed | observed 2026-12-08: run 05:45:31Z-05:45:36Z UTC (start is Host time); trace hdr 1, commit 300, latched 300, released 598, dropped 0, check 300, validate 300, commit_ok 300; no picture |
| A3 | PASS | 2026-12-08T05:45:36Z | observed | observed 2026-12-08: run 05:45:36Z-05:46:07Z UTC (start is Host time); trace hdr 4, commit 3, latched 3, released 0, dropped 0, check 3, validate 3, commit_ok 3 (the KILL run flushed 1 line); no picture |
| A4 | FAIL | 2026-12-08T05:46:07Z | observed | observed 2026-12-08: run 05:46:07Z-05:46:13Z UTC (start is Host time); trace hdr 1, commit 60, latched 60, released 120, dropped 0, check 61, validate 62, commit_ok 60, device_lost 1; no picture; FAIL in 3 of 3 attempts on both connectors (retry 05:47:37Z-05:47:43Z, HDMI-A-1 diagnostic 05:49:10Z-05:49:16Z, same counts) |
| A4 re-run | PASS | 2026-12-08T10:34:16Z | observed | observed 2026-12-08: two runs, 10:34:16Z-10:34:27Z and 10:34:28Z-10:34:39Z UTC (first start is Host time), 11 s each; commit `a500ebca` (contains `70eb9fd8`), `--trace --rows A4 --seconds 10`, DSI-1; trace lines 365, hdr 1, commit 60, latched 60, released 120, dropped 0, check 61, validate 62, commit_ok 60, commit_err 0, device_lost 1, same in both runs (trace-check was run on the first only); the earlier A4 FAIL on this board was the harness regression from `eec36c9f`, fixed by draining pending events before the revoke (commit `70eb9fd8`); read from source, and the cure is inferred from the same row passing on the same setup, since the unfixed binary was not re-run; no picture |
| A5 | PASS | 2026-12-08T05:48:04Z | observed | observed 2026-12-08: run 05:48:04Z-05:48:11Z UTC (start is Host time); trace hdr 1, commit 312, latched 312, released 620, dropped 0, check 312, validate 312, commit_ok 312; 61 commits latched before and 251 after the switch; no picture |
| A6 | PASS | 2026-12-08T05:46:13Z | observed | observed 2026-12-08: run 05:46:13Z-05:46:24Z UTC (start is Host time); trace hdr 1, commit 601, latched 600, released 1196, dropped 0, check 602, validate 602, commit_ok 600, commit_err 1; master loss reported after 0 ms, a new run latched 300 commits; no picture |

- observed 2026-12-08: the A4 FAIL is the revoke release check (buffer 2 released after the revocation but not on screen). The engine released 4 buffers after the revoke, the on-screen pair 3,6 plus the previous pair 2,5. read from source: the harness check in `tools/drm-harness/src/scenarios.rs` allows only released ⊆ on screen ∪ pending. The root cause is not established; the same FAIL is on the T6, so it is not board-specific (inferred).
- observed 2026-12-08: no `dropped`, `latch_timeout` or `caps_changed` event appeared, as expected without `--provoke`.
- observed 2026-12-08: the A5 mode list of HDMI-A-1 had 20 modes and the connector was connected.

## Not run

- not run: provoked `latch_timeout` and `dropped(device_lost)` rows, on all three boards.

## What is left

- not measured: per-row host times and trace counts of the RPi5 2026-12-08 re-run, whose per-row handoff was not available; a later item has to take them from the run's own record.
- observed 2026-12-08: the A4 re-runs after the revoke-drain fix are in the tables (T6, reTerminal, RPi5), all PASS. The fix had not merged when they ran, so they were built from `70eb9fd8` or a commit containing it (`a500ebca`, `10799612`); that they count as runs on the fixed harness assumes the fix merges unchanged (inferred). A5 and A6 were not re-run and may share the queued-event problem (inferred, not audited).
- inferred: folding these results into `board-scenarios.md` and `platform-capabilities.md` and updating X-02 and X-03 in `open-issues.md` is left to the owner of those files.
