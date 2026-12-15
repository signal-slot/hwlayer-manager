# libliftoff cross-check, fixed-harness runs side by side: OK3572-C, NanoPC-T6, STM32MP257F-DK (with `liftoff-modeset on`), Raspberry Pi 5 and reTerminal CM4, note of 2026-12-15

Status: **portability evidence only.** No M1, M2 or M3 claim and no hardware milestone is made or implied. The Verdin AM62P is not part of these runs. Nothing here was run for this note: it gathers figures of existing pages. It extends §7 of [`liftoff-board-comparison-2026-12-14.md`](liftoff-board-comparison-2026-12-14.md) (cited as "cmp-12-14"; that note is not edited) with the three runs made after it.

Tags: **observed (board, date)** = copied from that board's page; **host (date)** = a host fake-model replay, no hardware claim; **read from source** = taken from the repository; **inferred** = derived in this note or inferred on the cited page; **not measured**. Every figure carries the page it comes from. Page names used below:

| Short name | Page | Board, date |
| --- | --- | --- |
| OK3572-C-b | [`liftoff-board-ok3572-c-2026-12-14.md`](liftoff-board-ok3572-c-2026-12-14.md) | OK3572-C (RK3572), 2026-12-14 |
| T6-c | [`liftoff-board-nanopc-t6-2026-12-14-b.md`](liftoff-board-nanopc-t6-2026-12-14-b.md) | NanoPC-T6 (RK3588), 2026-12-14 |
| DK-m | [`liftoff-board-stm32mp257f-dk-2026-12-15.md`](liftoff-board-stm32mp257f-dk-2026-12-15.md) | STM32MP257F-DK, 2026-12-15 |
| Pi5-f | [`liftoff-board-rpi5-2026-12-15.md`](liftoff-board-rpi5-2026-12-15.md) | Raspberry Pi 5 (BCM2712), 2026-12-15 |
| RT-f | [`liftoff-board-reterminal-2026-12-15.md`](liftoff-board-reterminal-2026-12-15.md) | reTerminal CM4 (BCM2711), 2026-12-15 |
| replay-12-14 | [`liftoff-fake-replay-edge-rule-2026-12-14.md`](liftoff-fake-replay-edge-rule-2026-12-14.md) | host, 2026-12-14 |
| replay-DK, -AM62P, -iMX95, -RT | [`liftoff-fake-replay-edge-rule-stm32mp257-2026-12-15.md`](liftoff-fake-replay-edge-rule-stm32mp257-2026-12-15.md), [`-verdin-am62p-`](liftoff-fake-replay-edge-rule-verdin-am62p-2026-12-15.md), [`-imx95-`](liftoff-fake-replay-edge-rule-imx95-2026-12-15.md), [`-reterminal-`](liftoff-fake-replay-edge-rule-reterminal-2026-12-15.md) | host, 2026-12-15 |
| baseline | [`liftoff-fixed-harness-baseline-2026-12-15.md`](liftoff-fixed-harness-baseline-2026-12-15.md) | host reference page, 2026-12-15 |

Each board run is `TEST_ONLY` only, on one board, one kernel and one boot, through `scripts/liftoff-board-run.sh`. All figures are single observations of synthetic frame shapes. No picture was checked on any board.

## 1. Harness and build commits per run

All runs are fixed-harness runs: the opt-in composition layer in `driver_real` (L-a), the per-topology edge rule in the fake model (L-b) and per-plane `scaling=` limits in `real` (L-c) are in the build; fix commit `244c36078083` (cmp-12-14 §7). The fourth item, the opt-in `liftoff-modeset on` (lead L-e), is described in `tools/liftoff-crosscheck/c/real/PROTOCOL-real.md`, section "Modeset opt-in" (read from source). It tests a frame whose CRTC has no mode with a `TEST_ONLY` modeset instead of skipping it as `skipped:crtc-inactive`; the default is `off` and nothing is committed. It was added by commit `7f634122` (host, 2026-12-15; `git log` of that file). **Its use closes lead L-e of OK3572-C-b §6 on one board only (the STM32MP257F-DK, §6); on the RK3572, where the lead was raised, it is not yet run (§9).**

| Run | Repository commit of both binaries | Has the fixes (L-a, L-b, L-c) | Has `liftoff-modeset` | Runs (all `TEST_ONLY`, 100 iterations unless stated) |
| --- | --- | --- | --- | --- |
| OK3572-C 2026-12-14 | `244c36078083` (OK3572-C-b, observed (ok3572-c, 2026-12-14)) | yes | no | plain, comp |
| NanoPC-T6 2026-12-14 | `244c36078083` (T6-c, observed (nanopc-t6, 2026-12-14)) | yes | no | plain, comp (T6-c; the earlier page had 21 runner runs) |
| STM32MP257F-DK 2026-12-15 | `cd0ec411a73d` (DK-m §1, observed (stm32mp257f-dk, 2026-12-15)) | yes | yes (`cd0ec411` contains `7f634122`, host, 2026-12-15) | plain, `modeset`, `modeset+comp` |
| Raspberry Pi 5 2026-12-15 | `940ecbfa9ef8` (Pi5-f §1, observed (rpi5, 2026-12-15)) | yes (it contains `244c36078083`, Pi5-f §1) | **no** (Pi5-f §1, §7: not in `PROTOCOL-real.md` of that tip; not needed) | plain, comp |
| reTerminal 2026-12-15 | `e14aa5d1` (RT-f §1, observed (reterminal, 2026-12-15)) | yes (`244c36078083` is an ancestor, RT-f §1) | **no** (RT-f §4: not in `PROTOCOL-real.md` of that tip; not needed) | plain, comp |
| Host replay 2026-12-14 | tip `3dcb3ceb` (replay-12-14 §1) | edge rule only | n/a (the fake driver does not take it) | control, edge-accept |
| Host replays 2026-12-15 (DK, AM62P, iMX95, reTerminal) | `940ecbfa` for DK and AM62P (replay-DK §1; replay-AM62P §1); the iMX95 and reTerminal pages give no commit in the lines read for this note (**not copied**) | edge rule only | n/a | control, edge-accept |

Build method, identical on every board page (observed on each page): `tools/liftoff-crosscheck/build-liftoff-aarch64.sh` (cross mode, static aarch64, libliftoff pin `c4226a7`, libdrm 2.4.123) and `scripts/cross-aarch64.sh` (`aarch64-unknown-linux-musl`, release, static). The comp run of each board is the plain frame file plus one `liftoff-composition-layer on` line; the DK's `modeset` runs add `liftoff-modeset on` (DK-m, "Three runner runs").

## 2. Kernel and driver per board (observed, board and date as in the header)

| Item | OK3572-C (RK3572) | NanoPC-T6 (RK3588) | STM32MP257F-DK | Raspberry Pi 5 | reTerminal CM4 |
| --- | --- | --- | --- | --- | --- |
| Run date | 2026-12-14 | 2026-12-14 | 2026-12-15 | 2026-12-15 | 2026-12-15 |
| Kernel | `6.12.58` (cmp-12-14 §1; Forlinx vendor kernel) | `6.18.55-current-rockchip64` (cmp-12-14 §1) | `6.6.129` (DK-m §1) | `6.18.50+rpt-rpi-2712` (Pi5-f §1) | `6.12.47+rpt-rpi-v8` (RT-f §1) |
| KMS driver, node | `rockchip` 4.0.0, `card0` | `rockchip` 1.0.0, `card0` | `stm` 1.0.0, `card0` | `vc4` 0.0.0, `card1` | `vc4` 0.0.0, `card0` |
| Output used | CRTC 94, HDMI-A-1 (cmp-12-14 §1) | CRTC 81, HDMI-A-1 (cmp-12-14 §1) | CRTC 41, HDMI-A-1 via DSI and ADV7535 (DK-m intro) | CRTC 94, HDMI-A-1 1920x1080 (Pi5-f §1, §3.1) | CRTC 102 HDMI-A-1 (frame file) and CRTC 90 DSI-1, both active (RT-f §1) |
| Frame file | 35 frames, `output=94` | 35 frames, `output=81` | 35 frames, `output=41` | 35 frames, `output=94` | 35 frames, `output=102` |
| Planes the device lists | 8 (cmp-12-14 §1) | 8, 7 reach CRTC 81 (cmp-12-14 §1) | 3: 34, 42, 49 (DK-m §1) | 16 (Pi5-f §1) | 16 (RT-f §1) |
| `real` header `scaling=` | per plane (OK3572-C-b §1) | per plane (T6-c §1) | `34=up:0xffffffff/down:0x10000,42=...,49=none` (DK-m §1) | per plane, all `none` (Pi5-f §1) | per plane, all `none` (RT-f §1) |
| libliftoff pin | `c4226a7` | `c4226a7` | `c4226a7` | `c4226a7` | `c4226a7` |
| Display state at the run | weston stopped by `display-guard.sh` and restored; CRTCs switched off while it was stopped (OK3572-C-b §2, §3) | no compositor, no display unit; CRTC 81 in use (T6-c §1, §3.1) | weston stopped by `display-guard.sh` and restored; connector `enabled=disabled` while stopped (DK-m §1, §3) | no display unit active; CRTC 94 `enable=1 active=1`, so nothing stopped (Pi5-f §3.1) | no display unit active; both CRTCs active after the session; state before not read (RT-f §1, §3.1) |
| Governor | not copied | `ondemand` (cmp-12-14 §1) | `schedutil`, not pinned (DK-m §1) | `ondemand`, not pinned (Pi5-f §1) | `ondemand`, not pinned (RT-f §1) |
| Boot | one boot | one boot | one boot, board clock four days behind the host | up 13 min at the start, not rebooted by the run | up 9 min at the start (a different boot from 2026-12-14), not rebooted by the run |

The Verdin AM62P and iMX95 and Pi 4 ran no fixed-harness board run; their pre-fix figures stay in cmp-12-14 §1-§5, copied unchanged and not repeated here.

## 3. Runner verdict lines

`scripts/liftoff-board-run.sh` printed `restore: ok` and `run: ok` in every run of every page cited (observed): OK3572-C-b §3 (plain, comp); T6-c §3 (plain, comp); DK-m §3 (`plain`, `modeset`, `modeset+comp`, three times); Pi5-f §3.2 (plain, comp); RT-f §3.3 (plain, comp). Each page records exit status 0, and the display left as found or restored: DK `display-guard.sh restore` printed `restore exit 0` with all three units `active` again (DK-m §3); the OK3572-C restore is in OK3572-C-b §3; the other three boards stopped nothing (T6-c §3.1; Pi5-f §3.1; RT-f §3.2).

## 4. Class counts, plain and comp (and modeset)

Classes are those of `liftoff-crosscheck real` (`advise` against libliftoff). All counts are copied from the pages; 35 frames per cell.

| Board (page, date) | Run | `same-split` | `liftoff-more-planes` | `advise-more-planes` | `not-compared` |
| --- | --- | --- | --- | --- | --- |
| OK3572-C (OK3572-C-b, 2026-12-14) | plain | 0 | 0 | 0 | 35 (`liftoff-skipped`: 34 `crtc-inactive`, frame 29 `unsupported-format`) |
| OK3572-C | comp | 0 | 0 | 0 | 35 (same) |
| NanoPC-T6 (T6-c, 2026-12-14) | plain | 28 | 5 (14, 15, 16, 25, 34) | 1 (24) | 1 (29) |
| NanoPC-T6 | comp | 28 | 1 (25) | 5 (14, 15, 16, 24, 34) | 1 (29) |
| STM32MP257F-DK (DK-m §4, 2026-12-15) | plain | 0 | 0 | 0 | 35 (`liftoff-skipped`) |
| STM32MP257F-DK | `modeset` | 0 | 0 | 34 | 1 (29, `liftoff-skipped`) |
| STM32MP257F-DK | `modeset+comp` | 0 | 0 | 34 | 1 (29) |
| Raspberry Pi 5 (Pi5-f §4, 2026-12-15) | plain | 30 | 4 (22, 23, 25, 28) | 0 | 1 (29) |
| Raspberry Pi 5 | comp | 28 | 4 (same) | 2 (16, 24) | 1 (29) |
| reTerminal CM4 (RT-f §4, 2026-12-15) | plain | 29 | 5 (22, 23, 25, 28, 34) | 0 | 1 (29) |
| reTerminal CM4 | comp | 26 | 5 (same) | 3 (15, 16, 24) | 1 (29) |

On the OK3572-C row the `not-compared` cell is a count of frames where libliftoff did not answer, so no libliftoff class exists for that board (OK3572-C-b §2). On the DK, `advise-more-planes=34` in the `modeset` runs is largely an encoding effect, not a planner result: libliftoff placed nothing on 32 of the 34 frames because no plane has the `pixel blend mode` property, so its `opaque` and `coverage` layers fail the blend rule first; it placed 1 of 2 layers on frames 9 and 20 only (DK-m §4, §5, observed (stm32mp257f-dk, 2026-12-15)). The class does not say that libliftoff is weaker on LTDC (DK-m §5, item 1).

Libliftoff verdict counts: Pi 5 and reTerminal `accept` on all 34 answered frames in both runs (Pi5-f §4; RT-f §8, "No frame changed from `accept` to a refusal"); DK `accept` 34 in both `modeset` runs, `skipped:crtc-inactive` 34 in plain (DK-m §4).

## 5. Per-frame changes against each board's pre-fix run

"Pre-fix" is the run named in the table. The reTerminal's earlier run (2026-12-14) is a plain run of binaries that already had the fixes (baseline §0, RT-f §1), so for that board "pre-fix" means "the earlier plain run", and a comp column did not exist before.

| Board | Earlier run compared | plain against earlier | comp (or modeset) against plain | Source |
| --- | --- | --- | --- | --- |
| OK3572-C | 2026-12-13 | libliftoff column lost: 34 `crtc-inactive` skips (the CRTCs were switched off by the weston stop, a state difference, not a fixed-harness effect); Rust fields equal on all 35 | comp equals plain | observed (ok3572-c, 2026-12-14), OK3572-C-b §2, §4 |
| NanoPC-T6 | 2026-12-13 | **same 35 of 35** (`liftoff-real-compare.py`: `same` 35, `changed` 0) | comp changes frames 14, 15, 16, 34 from `liftoff-more-planes` (libliftoff 4 of n) to `advise-more-planes` (0 of n, `comp=-`); frame 24 stays `advise-more-planes`; the Rust fields do not change | observed (nanopc-t6, 2026-12-14), T6-c §4, §5 |
| STM32MP257F-DK | 2026-12-13 | **same 35 of 35** (`compare-1213-vs-plain.md`) | `modeset` against 2026-12-13: `newly-compared` on 34 frames, `same` on frame 29. `modeset+comp` against `modeset`: 35 `same` verdicts; the composition layer sits on plane 34, and the premultiplied layers of frames 9 and 20 move from plane 34 to plane 49 | observed (stm32mp257f-dk, 2026-12-15), DK-m §4, §6 |
| Raspberry Pi 5 | 2026-12-03 (and 2026-11-29) | **same 35 of 35** (`compare-12-03-plain.md`, `compare-11-29-plain.md`) | comp changes frames 16 (`placed=7/7` to `6/7`, layer 0 composed, `comp=83`) and 24 (`placed=1/2` to `0/2`), both `same-split` to `advise-more-planes`; 33 unchanged | observed (rpi5, 2026-12-15), Pi5-f §4 |
| reTerminal CM4 | 2026-12-14 | **same 35 of 35** (`compare-12-14-plain.md`) | comp changes frames 15 (`6/6` to `5/6`), 16 (`7/7` to `6/7`) and 24 (`1/2` to `0/2`), all `same-split` to `advise-more-planes`, composition layer on primary plane 91; 32 unchanged | observed (reterminal, 2026-12-15), RT-f §4, §5.1 |

Reading across boards (**inferred** here from the rows above; each page itself gives its own cause as read from source or inferred):
- The three boards with an answering libliftoff and a composition layer (RK3588, BCM2712, BCM2711) all show the same shape in comp: frames where libliftoff placed layers directly in plain get fewer placed directly, and the class becomes `advise-more-planes`. The set of frames differs per board: RK3588 14, 15, 16, 34 (and 24 in both runs); BCM2712 16, 24; BCM2711 15, 16, 24.
- The Pi 5 and reTerminal pages state that the composition layer was placed on a primary plane (`comp=83`, `comp=91`) and that frame 16 on both boards (and frame 15 on the reTerminal) ran into the driver's 60 s `--timeout-ns` (§7, observed 2026-12-15); that the changed placement on those frames is a timeout result is **inferred** on those pages and not checked with `--verbose` (Pi5-f §6; RT-f §8). For the RK3588 the T6-c cause is **read from source** (libliftoff puts the composition layer only on a primary plane) plus **inferred** (the only primary plane takes no linear XR24 buffer). So the same class change has a different stated cause on the RK3588 and on the two Broadcom boards, and none of the three is checked on a board.
- The plain runs of the three boards that have an earlier run (RK3588, BCM2712, BCM2711) and of the DK are unchanged on all 35 frames. That the fixes change nothing in a plain run is therefore observed on four boards. That the 2026-12-13 per-plane `scaling=` rows stay comparable is **inferred** from identical results (T6-c §5.1; Pi5-f §1; RT-f §4).
- Frames 25 and 26 (edge rule, L-b): the board runs do not read the rule. Libliftoff placed frames 25 and 26 `2/2` in both Pi 5 runs, as on 2026-12-03 (Pi5-f §5).

### 5.1 Host edge-rule replays (host, no hardware claim)

Counts: both-accept / both-reject / core-only (liftoff-only in the BCM structural rows noted). Control is `strict`; the second pair is the same file with `edge=accept`.

| Board file | strict, structural | strict, full | `edge=accept`, structural | `edge=accept`, full | Page, date |
| --- | --- | --- | --- | --- | --- |
| RK3572 | 28 / 5 / 2 | 28 / 5 / 2 | 30 / 5 / 0 | 30 / 5 / 0 | replay-12-14 §2 (host, 2026-12-14) |
| RK3588 | 27 / 6 / 2 | 27 / 6 / 2 | 29 / 6 / 0 | 29 / 6 / 0 | replay-12-14 §2 |
| BCM2712 (Pi 5) | 27 / 3 / 2, 3 liftoff-only | 27 / 6 / 2 | 29 / 3 / 0, 3 liftoff-only | 29 / 6 / 0 | replay-12-14 §2; the Pi 5 page repeats it on its own copy, Pi5-f §5 (host, 2026-12-15) |
| BCM2711 (Pi 4) | 28 / 2 / 2, 3 liftoff-only | 28 / 5 / 2 | 30 / 2 / 0, 3 liftoff-only | 30 / 5 / 0 | replay-12-14 §2 |
| reTerminal (BCM2711 CM4) | 27 / not copied | not copied | 29 / not copied | 29 / not copied | replay-RT §2 (host, 2026-12-15); only the both-accept cells were read for this note |
| STM32MP257F-DK | both-accept 0, both-reject 9, 26 `invalid-assignment(core)` | 0 / 9, 26 `core-error(BackendRejected)` | identical to control | identical to control | replay-DK §2 (host, 2026-12-15) |
| Verdin AM62P | both-reject 12, 23 `invalid-assignment(core)` | both-reject 12, 23 `core-error(BackendRejected)` | identical to control | identical to control | replay-AM62P §2 (host, 2026-12-15) |
| iMX95 | 19 / 3 / 9, 3 liftoff-only | 21 / 4 / 9 | 21 / 3 / 7, 3 liftoff-only | 23 / 4 / 7 | replay-iMX95 §2 (host, 2026-12-15) |

On the four files of replay-12-14, exactly four result lines change (frames 25 and 26, two settings) and 33 frames keep class, core planes and libliftoff planes (replay-12-14 §3). On the DK and AM62P files **no result line changes at all**. The iMX95 page notes that its file would need `edge=clip`, not `accept`, to match its board page on both frames (replay-iMX95 §5, host, 2026-12-15). The eight calibration files keep all verdicts (replay-12-14 §5). The replays use the fake model only: nothing about the C real driver, the composition layer or per-plane scaling (replay-12-14 §6). The committed `frames/board/*.xcheck` files were not edited (every replay page says so).

## 6. The L-e run on the STM32MP257F-DK (observed (stm32mp257f-dk, 2026-12-15), DK-m)

This is the only run with `liftoff-modeset on`.
- Before (2026-12-13 page, quoted by DK-m): libliftoff skipped 34 of 35 frames for `crtc-inactive` and 1 for `unsupported-format`. In the plain run of 2026-12-15 the same 34 are skipped again (DK-m §4).
- With the option: **libliftoff answered 34 of 35 frames**, all `accept`, none `skipped:crtc-inactive`; frame 29 stays `skipped:unsupported-format` (DK-m §4). For each of the 34 frames the driver printed a `TEST_ONLY` modeset of CRTC 41 to the one connector at its first mode, 1920x1080 (DK-m §4, `modeset/driver.err`). The board has one connector, so the option's caveat (moving a connector away from an active CRTC) does not apply there (DK-m §4).
- The kernel accepted all 34 requests, **including the 32 that place no layer on any plane**; the prediction page's R3 (a refusal of an empty request) did not occur, and R1, R2 and R5 were not seen (DK-m §5, triage against `liftoff-board-expect-stm32mp257-modeset-source.md`). The prediction held on 35 of 35 frames in the libliftoff and class columns (DK-m §5).
- This shows, for this board, that the 2026-12-13 `crtc-inactive` skips were the harness gap L-e and not a kernel result (DK-m §5, item 4, observed). It shows that the DSI host and ADV7535 hooks accepted the connector mode inside a libliftoff-made request (DK-m §5, item 3).
- Not shown: libliftoff on more than one plane (it placed at most 1 layer), scaled layers sent by libliftoff, a run with the display up (DK-m §5 "Not settled", §10). A premultiplied variant of the frame file would lift the blend mask and was not run (DK-m §5, item 1).

The OK3572-C, where lead L-e was raised, has no such run yet (§9). The Pi 5 and reTerminal CRTCs were active, so L-e did not arise on them (Pi5-f §3.1; RT-f §4).

## 7. Timings, kept per board, no cross-board speed statement

All timings are single observations on an unpinned governor, one boot (dates in the header). They are listed per board so that each stays with its page; nothing in this section compares one board's speed with another's or supports a claim about the composition layer's cost.

- **OK3572-C (observed (ok3572-c, 2026-12-14), OK3572-C-b §7):** Rust planner times were taken with the CRTC off; no libliftoff time exists.
- **NanoPC-T6 (observed (nanopc-t6, 2026-12-14), T6-c §7):** the libliftoff `apply` times on frames 14-16 lie outside the earlier 21-run range of the same board, cause unchecked; they are not merged into cmp-12-14 §5 and no claim about the composition layer's cost is made from them (cmp-12-14 §7.3).
- **STM32MP257F-DK (observed (stm32mp257f-dk, 2026-12-15), DK-m §7):** libliftoff `apply`, median over 34 asked frames, 51.4 µs in `modeset` (range 37.4-1280.5 µs) and 742.8 µs in `modeset+comp` (range 706.5-2361.3 µs); the last `TEST_ONLY` alone 631.7 µs and 529.3 µs. The two runs ask different questions, so the columns are not a like-for-like repeat; `advise` medians per frame are about the same in `plain` and `modeset` (436.4-2262.7 µs and 436.8-2275.2 µs).
- **Raspberry Pi 5 (observed (rpi5, 2026-12-15), Pi5-f §6):** libliftoff `apply` is a single call per frame. Plain equals the 2026-12-03 figures within a few percent on the frames shown (frame 16: 19.06 s against 19.43 s; frame 0: 134815 ns against 138944 ns). Comp took 13 to 92 times as long on 30 of 34 answered frames (frame 0: 4.67 ms; frame 15: 57.8 s against 1.36 s); frame 16 took 60.000047 s, the driver's default 60 s timeout (read from source), so that figure is a timeout and not a speed result; frame 34 went the other way (0.75 s against 4.0 s plain), not investigated. The Rust planners' medians differ by less than 1.5 % between plain and comp.
- **reTerminal CM4 (observed (reterminal, 2026-12-15), RT-f §7):** plain `apply` 0.23-0.28 ms for 2 layers up to 54.4 s for 7 layers and 11.48 s for 16 (2026-12-14: 55.60 s and 11.71 s). Comp: 8.7-8.9 ms for 2 layers, 14.39 s for 5, **60.000 s for frames 15 and 16**, which is the driver timeout and not a speed result, and 0.30 s for frame 34. The page makes no reading of the difference between runs.
- The ratio between a board's comp and plain `apply` is a within-board figure of one call each; no board's figure is placed beside another's here (**inferred** limit; the cited pages state the same for their own boards).

## 8. What may and may not be compared

May be compared (each pairing is within one board, one kernel):
- **Pre-fix against fixed, plain run, same board.** Done on the RK3588, DK, Pi 5 and reTerminal: 35 of 35 frames the same (§5). That is an observation that the fixes do not move the plain result on those four boards. It is not stated for the OK3572-C, whose libliftoff column was lost to a state difference.
- **Plain against comp, same board and boot.** Valid as two harness settings of one board (T6-c §4; Pi5-f §4; RT-f §4). The comp class change is a statement about libliftoff with its composition layer, not about the kernel (cause inferred, §5), and the Pi 5 and reTerminal frames 16 (and 15) may be timeout results.
- **Host replays against earlier replays of the same file**, where the earlier page kept the lines (replay-12-14 §4).

May not be compared:
- **Pre-fix libliftoff figures against a fixed-harness run in which libliftoff was skipped.** The OK3572-C 2026-12-13 libliftoff column (34 frames) has no counterpart in the 2026-12-14 rerun (OK3572-C-b; cmp-12-14 §7.3).
- **A `modeset` run against a no-modeset run as a placement comparison.** The DK `modeset` run asks libliftoff a question that the plain run could not ask (a request with a modeset on a CRTC that had none); plain and `modeset` differ in whether libliftoff answered at all, so their classes (35 skipped against 34 `advise-more-planes`) are not a before and after of a planner (DK-m §4). Only `modeset` against `modeset+comp` is a like-for-like pair, and that differs in the composition layer only (35 `same`, DK-m §4).
- **The DK or any `modeset` result against a board whose CRTC was active.** On the Pi 5 and reTerminal the plain run already answered, so no `modeset` run exists to compare.
- **One board's comp change against another board's.** The affected frames, the plane that carries the composition layer and the stated causes differ (§5).
- **Host replay classes against board classes** (replay-12-14 §1: the replay compares the planner's plan with libliftoff's all-layers reading on the fake model).
- **Any timing across boards** (2026-12-14 and 2026-12-15 runs), and **any timing where the driver's 60 s timeout was hit** as a measure of speed (§7).

## 9. Open leads

- **L-e on the RK3572.** The OK3572-C has no libliftoff figure from any fixed-harness run (OK3572-C-b §2). The leg with `liftoff-modeset on` waits for that board to be free; its prediction page is [`liftoff-board-expect-rk3572-modeset-source.md`](liftoff-board-expect-rk3572-modeset-source.md) and its runbook [`liftoff-board-ok3572-c-modeset-runbook.md`](liftoff-board-ok3572-c-modeset-runbook.md) (both exist; their contents are not repeated here). The OK3572-C was not used for this note.
- **AFBC composition buffer on `driver_real` for the RK3588 comp comparison** (T6-c §8; cmp-12-14 §7.4). `driver_real` makes linear buffers only, so the RK3588 comp comparison is, by T6-c's own verdict, a harness/model gap. It needs a NanoPC-T6 with a sink free.
- **The owner's decision on `edge=accept` in the committed board frame files** (replay-12-14 §6; replay-iMX95 §5 (host, 2026-12-15) says the iMX95 file would need `edge=clip`). The committed files stay `strict`.
- **A `--verbose` comp run** (not done, 2026-12-15) of the Pi 5 frames 16 and 24 and the reTerminal frames 15, 16 and 24, or a larger `--timeout-ns`, to confirm whether the 60 s limit decides the class change (Pi5-f §6; RT-f §11). Also not done: why Pi 5 frame 34 is faster in comp (Pi5-f §6), and a `--verbose` run of the RK3588 comp file (T6-c).
- **A premultiplied variant of the DK frame file** to let libliftoff place more than one layer on LTDC (DK-m §5, item 1, not done).
- **The `scripts/liftoff-board-run.sh` login handling:** RT-f (intro, 2026-12-15) states that a two-letter ssh user word is replaced inside the data by the runner's scrub, so the login was passed as `-o User=... host`; fixing the runner is not part of any page (RT-f, planner note).

## 10. What this note does not claim

- **Portability evidence only. No M1, M2 or M3 claim and no hardware milestone.** `TEST_ONLY` answers are not the SoW §10 hardware tests. The Verdin AM62P is not part of these runs and the board was not used for this note; its host replay (replay-AM62P) is a fake-model result.
- No board access and no run for this note: every figure is copied from the pages named, and the derived readings are tagged **inferred**.
- No picture was checked on any board; a `TEST_ONLY` accept is not a picture.
- No speed or quality advantage of either planner, no cross-board speed ranking, and no statement about the composition layer's cost.
- No libliftoff figure for the RK3572 from a fixed-harness run, and nothing about the effect of the composition layer or of `liftoff-modeset` there (**not measured**).
- No statement that the `liftoff-modeset` result of the DK holds on another board or kernel, and none that libliftoff cannot use the LTDC planes (the blend-rule effect is encoding, DK-m §5).
- No generalisation beyond the frames run: one board, kernel and boot per column; synthetic frame shapes, not a compositor workload.
- Not copied: the iMX95 and reTerminal replay build commits and the reTerminal replay's reject and core-only counts (not read for this note); the Pi 4 and AM62P have no fixed-harness board run.
- No address, host name, serial number, UART path or credential is in this page.
