# A6 display recovery across the farm's boards (X-03, written 2026-11-29, refreshed 2026-12-08)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Host-only comparison of every recorded A6 (display recovery) result of [`board-scenarios.md`](board-scenarios.md). No board was touched. Portability evidence only: it never counts toward M1, M2 or M3. Tags: **observed YYYY-MM-DD** (a board run, dated), **read from source** (a repository file or commit, named), **inferred**, **not run** (no result is recorded). Written 2026-11-29; refreshed 2026-12-08 with the STM32MP257 re-run on current main (A6 PASS, from [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md)). Still open: the A6 re-runs of the NanoPC-T6, the Raspberry Pi 5 and the reTerminal on current main (not run), and the Q-07 decision.

The STM32MP257 analysis is in `stm32mp257-a6-recovery-analysis.md`. [`linux-board-scenarios.md`](linux-board-scenarios.md) (held by another plan, only read here) says "A6 is not covered"; that page predates the A6 row. The A6 results of the other boards are in [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md).

## Table

| Board | Date | Verdict | Buffer states after recovery | trace-check counts | Source doc |
| --- | --- | --- | --- | --- | --- |
| STM32MP257F-DK (LTDC) | observed 2026-11-28 | FAIL, in `--loss master` and in `--loss disable` | buffers 5 and 6 (the two on-screen buffers) still `Scanning` after the loss was reported; relatched 177 of 177, CRTC active at the end | 2150 lines; 360 check, 360 validate, 359 commit (358 ok, 1 error), 358 latched, 712 released, 0 dropped, 0 device_lost | `stm32mp257-board-scenarios-2026-11-28-trace.md` |
| STM32MP257F-DK (LTDC), re-run | observed 2026-11-29 (board clock; host UTC 2026-11-30 00:40-00:42), harness built from `52dbfb7` (contains `21cd12a`) | script row FAIL (`failed: buffers still held after the loss: 5,6`); harness `VERDICT recovery PASS` | buffers 5 and 6 `Scanning` after the loss (`still_busy=5,6`, `last_shown=5,6`); loss reported, relatched 177, CRTC active at the end | 2150 lines; 360 check, 360 validate, 359 commit (358 ok, 1 error), 358 latched, 712 released, 0 dropped, 0 device_lost | [`stm32mp257-board-scenarios-2026-11-29-a6.md`](stm32mp257-board-scenarios-2026-11-29-a6.md) |
| STM32MP257F-DK (LTDC), re-run on main `eee299cb` | observed 2026-12-08 (host UTC 09:47:55-09:49:05; board clock 2026-12-05) | script row `A6 display-recovery PASS`; harness `VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (7,8); a new run latched 177 commits`. A5 modeset `SCENARIO modeset PASS`, connector `HDMI-A-1` (the `HDMIA-1` mismatch did not occur) | `still_busy=7,8 last_shown=7,8 not_released=-`; reported=true, relatched=177, `crtc_active_end=true`; buffers 7 and 8 stay `Scanning` | A6: 2144 lines; 359 check, 359 validate, 358 commit (357 ok, 1 error), 357 latched, 710 released, 0 dropped, 0 device_lost. A5: 663 lines; 111 check, 111 validate, 111 commit (111 ok, 0 error), 111 latched, 218 released, 0 dropped, 0 device_lost | [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md) |
| NanoPC-T6 (RK3588) | observed 2026-11-28 | FAIL | the buffers that were on screen when the CRTC was lost were not released; ids and states not recorded | not run (not in the report) | [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md) |
| Raspberry Pi 5 (BCM2712, `vc4`) | observed 2026-11-28 | FAIL | the two buffers that were on screen after the loss never released; states not recorded | not run (not in the report) | [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md) |
| reTerminal (CM4) | not run | not run; the report only predicts FAIL (inferred) | not run | not run | [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md) |

Run details:

- observed 2026-11-28: STM32MP257, host UTC 10:45-10:47, harness built from `e4fc84a`. With `--loss master` the first frame after the loss failed at `validate` (errno 13), the second at `commit` (`Rejected`); with `--loss disable` the first failed at `commit`.
- observed 2026-11-28: T6 and RPi5 harness built from `a49d6ae`; RPi5 result of record at host UTC 07:51:18-08:05:27. Per-row times, counts and buffer states of the T6 and RPi5 are not in the source report.
- read from source (`git merge-base --is-ancestor`, 2026-11-29): `a49d6ae` is an ancestor of `e4fc84a`, and both are ancestors of `21cd12a` ("drm-harness: recovery: hold only the last latched frame against the engine"). All three FAIL runs therefore predate that harness change.

## STM32MP257 re-runs (observed 2026-11-30 and 2026-12-08 host UTC)

Two re-runs exist after the 2026-11-28 FAIL, which stays as dated history above. Current A6 result for the STM32MP257: **script row PASS, observed 2026-12-08** (main `eee299cb`).

[`stm32mp257-board-scenarios-2026-11-29-a6.md`](stm32mp257-board-scenarios-2026-11-29-a6.md) re-ran A1-A6 with `--trace` on the STM32MP257F-DK: A5 modeset PASS, A6 display-recovery FAIL. Its trace counts for A6 are identical to the 2026-11-28 row above; only A5 differs (112 commits, not 111).
- observed 2026-11-30 (host UTC): the harness itself printed `VERDICT recovery PASS` (buffers 5,6 are the last latched frame); the script row failed with the `board-scenarios.sh` of `52dbfb7`, whose A6 row check required `still_busy` to be `-`.
- read from source (`scripts/board-scenarios.sh`, commit `5c8ccd6`, 2026-11-30 00:30 UTC, an ancestor of current main): the A6 row now judges buffer release by `not_released`, as `recovery.rs` does.

[`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md) re-ran A1-A6 with `--trace` on main `eee299cb`:
- observed 2026-12-08 (host UTC 09:47:55-09:49:05): `A6 display-recovery PASS` in the script row, harness `VERDICT recovery PASS`, `not_released=-`, buffers 7,8 still `Scanning` (the last latched frame). The earlier inference that the changed row check would pass is therefore observed for the STM32MP257. A5 modeset PASS with connector `HDMI-A-1`.
- observed 2026-12-08: A4 lease-loss FAILed in the same run. That is a separate defect, owned by the harness/scenario work; it is not analysed here.
- Cross-board picture, inferred: the FAIL of 2026-11-28 and 2026-11-29 came from the scenario check (`21cd12a` for the harness, `5c8ccd6` for the script), not from the engine. The engine side is unchanged across all three runs (validate refused with `NotMaster`, commit refused after `master_back`, no `DeviceLost`). T6 and RPi5 have still not been re-run on current main, so nothing is confirmed for them.

## Boards with no A6 record

- not run: i.MX95 (the board `board-scenarios.md` was designed for). The scenario is designed there; no A6 result is recorded in the docs searched (`docs/*board-scenarios*.md`, `docs/platform-capabilities.md`, `docs/platform-capabilities.md`, `docs/open-issues.md`).
- not run: AM62P. No A6 result is recorded in the same files.
- not run: the STM32MP257 first run (`stm32mp257-board-scenarios.md`, A1-A5) had no A6 row; the second run above is the record.

## Inferred: is the STM32MP257 FAIL unique to the board?

Status after the re-runs of 2026-11-29 and 2026-12-08 (see the re-run section above): the STM32MP257 FAIL of 2026-11-28 is history; its current A6 result is script row PASS (observed 2026-12-08). The points below were written for the FAIL and are kept with that status.

- inferred: the same verdict, FAIL because buffers that were on screen are not released after the loss, was recorded on the T6 (RK3588, 2026-11-28) and the RPi5 (BCM2712, 2026-11-28), besides the STM32MP257 (2026-11-28, 2026-11-29 script row). Three different display drivers and two SoC families gave the same FAIL, so the cause is not LTDC-specific.
- inferred: the shared cause is more likely in the scenario check than in a board driver. This is now supported for the STM32MP257: with `21cd12a` the harness verdict was PASS (2026-11-29), and with the script change `5c8ccd6` the script row PASSed (2026-12-08) with the same engine behaviour. For the T6 and RPi5 it is not proven: none of their runs contained those changes, and a re-run on current main is needed on each board.
- inferred: the buffer states are comparable only in part. The STM32MP257 records give the buffer ids and the `Scanning` state; the T6 and RPi5 records state the cause in words only. Whether buffers left `Scanning` after a refused commit are the contract or a defect is not decided here; this file states it as above (Q-07 in [`stm32mp257-open-questions.md`](stm32mp257-open-questions.md)).
- inferred: trace-check counts exist for the STM32MP257 only, so the A6 trace shape (one refused commit, 0 `device_lost`) cannot be compared with other hardware.
- inferred: the CM4 and i.MX95 give no evidence either way.

## What would settle it

Updated 2026-12-08, host only; nothing was run on a board for this edit. State of the question:

- observed 2026-11-30 (host UTC): the STM32MP257 re-run shows the harness passing (`VERDICT recovery PASS`, `not_released=-`) while the row failed with `failed: buffers still held after the loss: 5,6`. The re-run record names the row check at `scripts/board-scenarios.sh` line 577 (the `52dbfb7` script), which failed the row whenever `still_busy` was not `-`.
- read from source (`scripts/board-scenarios.sh` on the tip of 2026-12-08): the A6 row now sets `busy` from `not_released` and fails with `buffers still held after the loss: $busy` (near line 618); the line number of the re-run record no longer matches. That script has not been run against the 2026-11-29 output, so it is inferred that the row would pass, not observed.
- read from source (`crates/composition-drm/tests/a6_refused_commit_state.rs`, tip of 2026-12-08): a host test drives the real `Engine` over a small local backend that refuses like the board's kernel (validate errno 13, commit `Rejected`). It pins that the last latched buffer pair stays `Scanning` after a refused commit and no `Released` or `DeviceLost` appears (the documented `Engine::commit` contract). It cannot pin the buffer state of the real DRM backend: the crate has no mock DRM card, and `tests/lost_master.rs` needs root and vkms. Whether the DRM backend can leave buffers in another state is therefore still open.

- observed 2026-12-08 (host UTC): the STM32MP257 re-run on main `eee299cb` ([`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md)) passes the A6 script row with the changed `not_released` check (`not_released=-`, buffers 7,8 `Scanning`). The inference above that the row would pass is therefore observed for the STM32MP257, and the "line 577" wording of the 2026-11-29 record is superseded. The T6 and RPi5 are still not re-run, and whether `Scanning` buffers after a refused commit are the contract or a defect (Q-07) is still open.

Remaining steps to settle it, in order:

1. Owner decision on the `scripts/board-scenarios.sh` A6 row check (the `still_busy` / `not_released` test; plan 461 holds the file) and on whether `Scanning` buffers after a refused commit are a defect or the contract. This is Q-07 in [`stm32mp257-open-questions.md`](stm32mp257-open-questions.md). Not decided here, and the script is not edited by this page.
2. Optional: a test seam in `crates/composition-drm/src` (or an `#[ignore]` vkms test run by `scripts/vkms-vm-test.sh`) so a host test can reach the DRM backend's buffer state after a refused commit. Without one the host reproduction stays limited to the engine contract above.
3. Done for the STM32MP257 on 2026-12-08 (row above). Still to do: re-run A6 with `--trace` on current main on the NanoPC-T6 and the Raspberry Pi 5 (and the reTerminal, if available), then record buffer ids, states and `trace-check` counts in the table above with their dates. Until then the T6 and RPi5 rows stay observed 2026-11-28 on pre-`21cd12a` harnesses, and nothing is confirmed for them.
