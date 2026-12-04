# A6 display recovery across the farm's boards (X-03, written 2026-11-29)

Host-only comparison of every recorded A6 (display recovery) result of [`board-scenarios.md`](board-scenarios.md). No board was touched. Portability evidence only: it never counts toward M1, M2 or M3. Tags: **observed YYYY-MM-DD** (a board run, dated), **read from source** (a repository file or commit, named), **inferred**, **not run** (no result is recorded).

The STM32MP257 analysis is in [`stm32mp257-a6-recovery-analysis.md`](stm32mp257-a6-recovery-analysis.md). [`linux-board-scenarios.md`](linux-board-scenarios.md) (held by another plan, only read here) says "A6 is not covered"; that page predates the A6 row. The A6 results of the other boards are in [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md).

## Table

| Board | Date | Verdict | Buffer states after recovery | trace-check counts | Source doc |
| --- | --- | --- | --- | --- | --- |
| STM32MP257F-DK (LTDC) | observed 2026-11-28 | FAIL, in `--loss master` and in `--loss disable` | buffers 5 and 6 (the two on-screen buffers) still `Scanning` after the loss was reported; relatched 177 of 177, CRTC active at the end | 2150 lines; 360 check, 360 validate, 359 commit (358 ok, 1 error), 358 latched, 712 released, 0 dropped, 0 device_lost | [`stm32mp257-board-scenarios-2026-11-28-trace.md`](stm32mp257-board-scenarios-2026-11-28-trace.md) |
| STM32MP257F-DK (LTDC), re-run | observed 2026-11-29 (board clock; host UTC 2026-11-30 00:40-00:42), harness built from `52dbfb7` (contains `21cd12a`) | script row FAIL (`failed: buffers still held after the loss: 5,6`); harness `VERDICT recovery PASS` | buffers 5 and 6 `Scanning` after the loss (`still_busy=5,6`, `last_shown=5,6`); loss reported, relatched 177, CRTC active at the end | 2150 lines; 360 check, 360 validate, 359 commit (358 ok, 1 error), 358 latched, 712 released, 0 dropped, 0 device_lost | [`stm32mp257-board-scenarios-2026-11-29-a6.md`](stm32mp257-board-scenarios-2026-11-29-a6.md) |
| NanoPC-T6 (RK3588) | observed 2026-11-28 | FAIL | the buffers that were on screen when the CRTC was lost were not released; ids and states not recorded | not run (not in the report) | [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md) |
| Raspberry Pi 5 (BCM2712, `vc4`) | observed 2026-11-28 | FAIL | the two buffers that were on screen after the loss never released; states not recorded | not run (not in the report) | [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md) |
| reTerminal (CM4) | not run | not run; the report only predicts FAIL (inferred) | not run | not run | [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md) |

Run details:

- observed 2026-11-28: STM32MP257, host UTC 10:45-10:47, harness built from `e4fc84a`. With `--loss master` the first frame after the loss failed at `validate` (errno 13), the second at `commit` (`Rejected`); with `--loss disable` the first failed at `commit`.
- observed 2026-11-28: T6 and RPi5 harness built from `a49d6ae`; RPi5 result of record at host UTC 07:51:18-08:05:27. Per-row times, counts and buffer states of the T6 and RPi5 are not in the source report.
- read from source (`git merge-base --is-ancestor`, 2026-11-29): `a49d6ae` is an ancestor of `e4fc84a`, and both are ancestors of `21cd12a` ("drm-harness: recovery: hold only the last latched frame against the engine"). All three FAIL runs therefore predate that harness change.

## STM32MP257 re-run (observed 2026-11-30 host UTC; board clock 2026-11-29)

[`stm32mp257-board-scenarios-2026-11-29-a6.md`](stm32mp257-board-scenarios-2026-11-29-a6.md) re-ran A1-A6 with `--trace` on the STM32MP257F-DK: A5 modeset PASS, A6 display-recovery FAIL. Its trace counts for A6 are identical to the 2026-11-28 row above; only A5 differs (112 commits, not 111).
- observed 2026-11-30 (host UTC): the harness itself printed `VERDICT recovery PASS` (buffers 5,6 are the last latched frame); the script row failed with the `board-scenarios.sh` of `52dbfb7`, whose A6 row check required `still_busy` to be `-`.
- read from source (`scripts/board-scenarios.sh`, commit `5c8ccd6`, 2026-11-30 00:30 UTC, an ancestor of current main): the A6 row now judges buffer release by `not_released`, as `recovery.rs` does. `not_released` was `-` in this run, so that script would probably not fail this row on this output (inferred). The row has not been re-run with that script.
- Cross-board picture, inferred: it changes in one respect. The earlier inference that the FAIL is a stale check is confirmed for the harness: with `21cd12a` the harness verdict is PASS. The script FAIL came from the row check of the `52dbfb7` script, which main has since changed (`5c8ccd6`); no re-run exists yet. The engine side is unchanged (validate refused with `NotMaster`, commit refused after `master_back`, no `DeviceLost`). T6 and RPi5 have still not been re-run on current main, so nothing is confirmed for them.

## Boards with no A6 record

- not run: i.MX95 (the board `board-scenarios.md` was designed for). The scenario is designed there; no A6 result is recorded in the docs searched (`docs/*board-scenarios*.md`, `docs/platform-capabilities.md`, `docs/platform-capabilities.md`, `docs/open-issues.md`).
- not run: AM62P. No A6 result is recorded in the same files.
- not run: the STM32MP257 first run (`stm32mp257-board-scenarios.md`, A1-A5) had no A6 row; the second run above is the record.

## Inferred: is the STM32MP257 FAIL unique to the board?

- inferred: No. The same verdict, FAIL because buffers that were on screen are not released after the loss, is recorded on the T6 (RK3588, 2026-11-28) and the RPi5 (BCM2712, 2026-11-28). Three different display drivers and two SoC families give the same FAIL, so the cause is not LTDC-specific.
- inferred: the shared cause is more likely in the scenario check than in a board driver, as the STM32MP257 analysis argues: the harness check that required no busy buffer after the loss was narrowed by `21cd12a`, which none of the three runs contained. That is not proven by a run; a re-run on current main is needed on each board.
- inferred: the buffer states are comparable only in part. The STM32MP257 record gives the buffer ids and the `Scanning` state; the T6 and RPi5 records state the cause in words only. "Left Scanning" is confirmed for the STM32MP257 alone.
- inferred: trace-check counts exist for the STM32MP257 only, so the A6 trace shape (one refused commit, 0 `device_lost`) cannot be compared with other hardware.
- inferred: the CM4 and i.MX95 give no evidence either way.

## What would settle it

- Re-run A6 on current main with `--trace` on the STM32MP257 and on at least one of the T6 and RPi5, and record buffer ids, states and trace counts in the same table. Nothing was run for this page.
