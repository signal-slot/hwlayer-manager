# Linux board scenarios: A1-A6 re-runs on three DRM boards (2026-11-28 page, runs dated 2026-12-01 to 2026-12-04)

Written 2026-12-04. It holds the dated results of rows A1-A6 of [`board-scenarios.md`](board-scenarios.md) on a NanoPC-T6 (RK3588), a Raspberry Pi 5 (BCM2712, `vc4`) and a reTerminal (CM4), run with `scripts/board-scenarios.sh` over `tools/drm-harness` with trace emission checked by trace-check. The method is in [`linux-board-scenarios.md`](linux-board-scenarios.md) and is not repeated here. These re-runs replace the earlier 2026-11-28 runs of this page, which are not used.

## Portability evidence only

These runs are portability evidence on Linux DRM boards. **They never count toward M1, M2 or M3**: M1 is the i.MX95 Linux run, M2 the i.MX95 Zephyr comparison, and M3 the AM62P run (issue #12). A PASS here does not satisfy any acceptance condition of those milestones and is not to be cited as such.

Tags: **observed** (a board run, dated as in 2026-12-04), **read from source** (a repository file, named), **inferred** (a conclusion from the above).

This page was written from the handoff notes of the three re-run items, not from the raw logs. The notes give a run window per board, not a time per row. So the Host time column of the T6 and RPi5 tables holds the start of the run window for every row, and the reTerminal column holds the run date with `00:00:00Z` as a placeholder because no time of day is in the note. None of these is a per-row measurement. The provoked `latch_timeout` and `dropped(device_lost)` rows were not run on any board (not run, not missing).

## Board: NanoPC-T6

observed 2026-12-04: connector HDMI-A-1 on card0 (rockchip), 1920x1080@60, planes 57 and 63, repository commit `c0749ba3`, run window 15:58:06-16:06:51 UTC (host time).

| Row | Verdict | Host time | Tag | Detail |
|---|---|---|---|---|
| A1 | PASS | 2026-12-04T15:58:06Z | observed | observed 2026-12-04: PASS, trace counts and pictures pass |
| A2 | PASS | 2026-12-04T15:58:06Z | observed | observed 2026-12-04: PASS, trace counts and pictures pass |
| A3 | PASS | 2026-12-04T15:58:06Z | observed | observed 2026-12-04: PASS, trace counts and pictures pass |
| A4 | FAIL | 2026-12-04T15:58:06Z | inferred | observed 2026-12-04: FAIL, trace counts and pictures pass; inferred: caused by harness bug 1, the engine behaved correctly |
| A5 | PASS | 2026-12-04T15:58:06Z | observed | observed 2026-12-04: PASS, trace counts and pictures pass |
| A6 | PASS | 2026-12-04T15:58:06Z | observed | observed 2026-12-04: PASS, trace counts and pictures pass |

- observed 2026-12-04: all 26 KVM pictures PASS in `scripts/camera-check.py`.
- inferred: the A4 FAIL is a harness fault (bug 1, the revoke release check) and not an engine fault, because the engine behaved correctly, the trace counts pass and the pictures pass. It stays an open finding; this page does not fix it.
- observed 2026-12-04: the per-row commit/latched/released/dropped counts are not in the handoff, only that they passed.

## Board: RPi5

observed 2026-12-03: connector HDMI-A-1 on card1, repository commit `c266044`, run window 18:37:23-18:44:30 UTC (host time).

| Row | Verdict | Host time | Tag | Detail |
|---|---|---|---|---|
| A1 | PASS | 2026-12-03T18:37:23Z | observed | observed 2026-12-03: PASS; the A1 master picture shows the tty console, inferred as a capture artefact |
| A2 | PASS | 2026-12-03T18:37:23Z | observed | observed 2026-12-03: PASS, picture PASS |
| A3 | PASS | 2026-12-03T18:37:23Z | observed | observed 2026-12-03: PASS, picture PASS |
| A4 | FAIL | 2026-12-03T18:37:23Z | observed | observed 2026-12-03: PASS, picture PASS |
| A5 | PASS | 2026-12-03T18:37:23Z | observed | observed 2026-12-03: PASS, picture PASS |
| A6 | PASS | 2026-12-03T18:37:23Z | observed | observed 2026-12-03: PASS, picture PASS |

- observed 2026-12-03: every picture PASSes except the A1 master picture, which shows the tty console.
- inferred: the A1 master picture is a capture artefact (the KVM frame was stale or showed the console), not a scenario failure, because the A1 verdict and trace counts pass.
- observed 2026-12-03: the per-row trace counts are not in the handoff, only that every row passed.

## Board: reTerminal

observed 2026-12-01: rows A1-A4 and A6 ran on DSI-1 (planes 79 and 127). Row A5 ran on HDMI-A-1, from 640x480@75 to 1920x1080@60, then the mode was restored. No camera or KVM was used, so there are no pictures. Board state afterwards: back as found.

| Row | Verdict | Host time | Tag | Detail |
|---|---|---|---|---|
| A1 | PASS | 2026-12-01T00:00:00Z | observed | observed 2026-12-01: PASS on DSI-1 |
| A2 | PASS | 2026-12-01T00:00:00Z | observed | observed 2026-12-01: PASS on DSI-1 |
| A3 | PASS | 2026-12-01T00:00:00Z | observed | observed 2026-12-01: PASS on DSI-1 |
| A4 | FAIL | 2026-12-01T00:00:00Z | observed | observed 2026-12-01: PASS on DSI-1 |
| A5 | PASS | 2026-12-01T00:00:00Z | observed | observed 2026-12-01: PASS on HDMI-A-1, 640x480@75 to 1920x1080@60, restored |
| A6 | PASS | 2026-12-01T00:00:00Z | observed | observed 2026-12-01: PASS on DSI-1 |

- observed 2026-12-01: no pictures were taken; picture verdicts are not applicable.
- observed 2026-12-01: the per-row trace counts are not in the handoff, only that every row passed.

## Not run

- not run: provoked `latch_timeout` and `dropped(device_lost)` rows, on all three boards.

## What is left

- inferred: per-row host times and trace counts are to be taken from the raw logs if a later page needs them.
- inferred: folding these results into `board-scenarios.md` and `platform-capabilities.md` and updating X-02 and X-03 in `open-issues.md` is left to the owner of those files.
