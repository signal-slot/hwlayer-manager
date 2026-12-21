# STM32MP257F-DK: SoW §10 scenarios and X-03 trace events mapped to evidence, 2026-11-29 (refreshed 2026-11-30)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

A desk map made on 2026-11-29, refreshed on 2026-11-30 with the notes and tests merged since (see "Evidence merged since the first map") from files on main. No board was touched. It answers, per SoW §10 hardware scenario (open-issues X-02) and per trace event (X-03), whether the STM32MP257F-DK has an observed result, and where.

**Portability evidence only.** Nothing here counts toward M1, M2 or M3.

Tags: **host test, not measured** (a test in this repository that runs on the host; never hardware evidence), **observed <date>** (a board session, in the file named), **read from source** (a repository file), **inferred** (drawn from other rows), **not measured**. A host-only result is a test on the fake backend of the *modelled* topology (`composition-fake`, `stm32mp257_*`); it is **inferred**, never a hardware result.

## Evidence files

| Short name | File | What it is |
| --- | --- | --- |
| first run | [`stm32mp257-board-scenarios.md`](stm32mp257-board-scenarios.md) | A1-A5 without `--trace`, 2026-11-28; A5 BLOCKED by the connector name |
| trace run | `stm32mp257-board-scenarios-2026-11-28-trace.md` | newest record: A1-A6 with `--trace`, 2026-11-28, harness from main tip `e4fc84a` |
| sessions A, B | [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) | questions Q1-Q3, Q7 etc. from logs and debugfs CRC |
| session C | [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md), [`outputs`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) | no picture run (KVM capture fails); Q8 and Q4 answered |
| CRC session | none on main | `crc-session` is not merged; the CRC readout is only [read from source](stm32mp257-ltdc-crc-source.md) |
| host tests | `crates/composition-fake/tests/stm32mp257_scenarios.rs`, `stm32mp257_advise.rs`, `topology_stm32mp257.rs` | fake backend on the recorded topology |

## SoW §10 scenarios (X-02)

| Row | Observed on the board? | Newest result and where | Host evidence | Tag |
| --- | --- | --- | --- | --- |
| A1 startup | Yes, no picture | PASS, master 1 commit / 1 latched, kernel-lease 1 / 1 (`VERDICT two-planes PASS`, planes 34,42): trace run, rows A1; first run | `topology_stm32mp257.rs` (placement) | observed 2026-11-28 |
| A2 steady state | Yes, 30 s only, no picture | PASS, 1800 commits / 1800 latched / 3598 released, 0 dropped, 1 missed vblank (not judged by the script): trace run. The design's long run and a memory bound were not done | none | observed 2026-11-28 (30 s hold); long run not measured |
| A3 app stop/restart | Yes, no picture | PASS, TERM exit 0 and KILL exit 137, each followed by a clean restart (1 / 1): trace run. The KILL trace holds the header only, by design | none (`stm32mp257-lifecycle` is another item, not on main) | observed 2026-11-28 |
| A4 lease loss | Yes, no picture | PASS 2026-11-28: 60 commits before the revoke, `DeviceLost` once, 0 commit-like records after, 120 releases: trace run. FAIL 2026-12-08: `VERDICT revoke FAIL buffer 2 released after the revocation but was not on screen`, deterministic over four runs, open harness defect ([rerun](stm32mp257-board-scenarios-2026-12-08.md)) | `stm32mp257_scenarios.rs` display-loss test (a model, not a lease) | observed 2026-11-28 (PASS) and 2026-12-08 (FAIL) |
| A5 modeset | Yes, no picture | PASS in both `--trace` runs: 2026-11-28 1920x1080@60 to @50 and back, 111 commits latched (trace run); re-run 2026-11-29 board clock / 2026-11-30 host UTC, 61 commits latched before and 51 after the switch, @60 restored ([re-run](stm32mp257-board-scenarios-2026-11-29-a6.md)). The 2026-12-08 `--trace` rerun on main `eee299cb` ([rerun](stm32mp257-board-scenarios-2026-12-08.md)): `SCENARIO modeset PASS`, `VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 60 commits latched before, 51 after the switch; 1920x1080@60 restored`, connector `HDMI-A-1`. The first run was BLOCKED by connector name `HDMIA-1`; it is gone on main (`HDMI-A-1`). Only a refresh-rate change, not a size change | `stm32mp257_scenarios.rs` mode-change tests (modelled with `set_capabilities`, no real modeset) | observed 2026-11-28, 2026-11-30 and 2026-12-08 (hardware); host test, not measured (size change, modelled) |
| A6 display recovery | Yes, script row **FAIL** twice | 2026-11-28 (trace run): FAIL in both loss modes, buffers 5,6 left `Scanning` after the loss. Re-run 2026-11-29 board clock / 2026-11-30 host UTC ([re-run](stm32mp257-board-scenarios-2026-11-29-a6.md)): the harness printed `VERDICT recovery PASS` but the script row failed on the `52dbfb7` check; trace counts for A6 identical to the first run. Main then changed that row check. The 2026-12-08 `--trace` rerun on main `eee299cb` ([rerun](stm32mp257-board-scenarios-2026-12-08.md)) recorded `SCENARIO display-recovery PASS` and `VERDICT recovery PASS`: master loss reported as `error:validate:Backend(Platform(13))`, buffers 7,8 (the last latched frame) stay `Scanning`, 177 commits latched in the new run. 'What would settle it' in [`a6-recovery-compare.md`](a6-recovery-compare.md#what-would-settle-it): owner decision on the row check (Q-07), optional DRM-backend test seam, re-run on current main. Q-07 decided 2026-12-19 (KEEP `Scanning` after a refused commit, release at the next successful latch; [decision](stm32mp257-q07-refused-commit-decision.md)). Rerun 2026-12-19 on `48b25535` ([page](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19.md)): A6 PASS, `Platform(13)` then `Rejected`, no `DeviceLost`, last frame 5,6 kept (observed 2026-12-19; picture NOT-RUN) | `stm32mp257_scenarios.rs` display-loss and recovery tests PASS on the model; [`a6_refused_commit_state.rs`](../crates/composition-drm/tests/a6_refused_commit_state.rs) and the Q-07 host tests ([`q07_refused_commit_after_loss.rs`](../crates/composition-core/tests/q07_refused_commit_after_loss.rs), [`q07_refused_commit_edges.rs`](../crates/composition-core/tests/q07_refused_commit_edges.rs) (composition-core stub backend), [`q07_master_back_release.rs`](../crates/composition-fake/tests/q07_master_back_release.rs), [`q07_master_back_release_bcm2711.rs`](../crates/composition-fake/tests/q07_master_back_release_bcm2711.rs) (composition-fake, MODELLED)) pin the engine contract. Neither shows the DRM backend's buffer state | observed 2026-11-28 and 2026-11-30 (hardware, FAIL); observed 2026-12-08 and 2026-12-19 (hardware, PASS in the script row); host test, not measured (model passes) |
| Pictures for any row (KVM) | **No** | Capture fails. Session D, 2026-11-30 03:07 UTC ([session D](stm32mp257-ltdc-session-d-2026-11-30.md)): MCP relay HTTP 404, no screenshot tool, no frame. A seventh attempt on 2026-12-08 08:43 UTC fails the same way ([`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md)). Pixel colours Q1, transforms Q6, NV12 on plane 42 and plane-34 scaling stay "not run, no picture" | none | observed 2026-11-30 and 2026-12-08 (capture fails); not measured (pictures) |
| Pixel check without a picture (CRC) | Partly: sessions A and B used the debugfs CRC for some questions | no CRC session for Q1, Q6, NV12 or scaling on main | none | observed 2026-11-28 (sessions A, B only); rest not measured |

## Trace events (X-03)

The harness `--trace` file was parsed strictly in every run (`trace lines=N failed=0`, `trace-check` exit 0, no mismatch against the harness's own records), per the trace run (observed 2026-11-28). Event types are those of `crates/composition-core/src/trace.rs` (read from source). Counts below are from that run's table.

| Event X-03 asks for | Seen in a board trace? | Counts in the trace run | Tag |
| --- | --- | --- | --- |
| validate (`Validate`) | Yes | A1 1; A2 1800; A4 62; A5 111; A6 360 (the A6 `validate:Backend(Platform(13))` error is one of them) | observed 2026-11-28 |
| check (`Check`, TEST_ONLY candidates) | Yes | A1 1; A2 1800; A4 61; A5 111; A6 360 | observed 2026-11-28 |
| commit (`Commit`, ok and error) | Yes | A2 1800 (1800 / 0); A6 359 (358 / 1); A4 60 (60 / 0) | observed 2026-11-28 |
| latched (`Latched`) | Yes | A2 1800; A5 111; A6 358 | observed 2026-11-28 |
| released (`Released`) | Yes | A2 3598 (= 2 x (1800 - 1)); A5 218; A6 712 | observed 2026-11-28 |
| dropped frames (`Dropped`, `DropReason`) | Parsed, **count 0 in every run**: no drop was provoked, so the event with a non-zero count is not shown | `dropped_replaced` 0, `dropped_device_lost` 0 | observed 2026-11-28 (zero); drop path inferred from `stm32mp257_scenarios.rs` |
| device lost (`DeviceLost`) | Yes | A4 1 | observed 2026-11-28 |
| latch timeout, capabilities changed | Parsed, 0 in every run | `latch_timeout` 0, `caps_changed` 0 | observed 2026-11-28 (zero) |
| resource assignments (layer to plane) | Indirect only: the harness result lines name the planes (`planes 34,42 (bottom,top)`, lease check `leased_planes=34,42,49`), but the trace counts above do not show whether the `Validate` lines carry the assignment slice | A1 verdict line; kernel-lease `lease_check` | observed 2026-11-28 (planes in verdicts); assignment payload in the trace file not read here, not measured |
| fixed format and a parser in the test | Yes: `trace-check` is run by the script on each file | exit 0 on all ten runs | observed 2026-11-28 |

X-03 on non-NXP hardware therefore has board evidence for every event type except a non-zero dropped-frame count and the assignment payload. No comparison with NXP counts is made.

## Evidence merged since the first map (2026-11-30 refresh)

Still a desk map: no board, KVM or console was touched for this refresh, and no row below is a new measurement. Every entry names the SoW §10 item it bears on. **None of it counts toward M1, M2 or M3.**

### Read-from-source notes

Tag **read from source** for each; what a note says about the board is only what it quotes from an earlier dated session.

| Note | Bears on §10 | What it adds | Tag |
| --- | --- | --- | --- |
| [`stm32mp257-ltdc-rif-source.md`](stm32mp257-ltdc-rif-source.md) | hardware scenarios (layer ownership; mixed criticality) | RIF and secure-layer ownership of LTDC layers, from ST OP-TEE and TF-A. Its own header says some TF-A files returned HTTP 404 and line numbers are approximate | read from source 2026-11-30 |
| [`stm32mp257-ltdc-debugfs-source.md`](stm32mp257-ltdc-debugfs-source.md) | image/pixel checks; trace and metrics | LTDC debugfs files (CRC, registers, fps); the CRC files may be missing if a layer is RIF-secured | read from source 2026-11-29 |
| [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md) | image comparison without a picture | Whether the CRC readout can serve as a picture-free pixel check. Sessions A and B used the CRC (observed 2026-11-28); no CRC session for Q1, Q6, NV12 or scaling | read from source 2026-11-28 |
| [`stm32mp257-ltdc-crc-runbook.md`](stm32mp257-ltdc-crc-runbook.md) | image comparison without a picture | A CRC-based pixel-check procedure | host-written 2026-11-28, not run |
| [`stm32mp257-dk-dt-display-source.md`](stm32mp257-dk-dt-display-source.md) | startup, modeset | DK device tree display nodes: LTDC, DSI, ADV7535, LVDS | read from source 2026-11-30 |
| [`stm32mp257-ltdc-scale-check-source.md`](stm32mp257-ltdc-scale-check-source.md) | unit tests for scaling limits | Scale-factor bounds in plane `atomic_check` (plane 34 baseline) | read from source 2026-11-29 |
| [`stm32mp257-rm0457-ltdc-scaling.md`](stm32mp257-rm0457-ltdc-scaling.md) | unit tests for scaling limits | **Not-read record**: RM0457 was not read, so it supports no scaling claim | not measured; no source read (2026-11-29) |
| [`stm32mp257-ltdc-async-source.md`](stm32mp257-ltdc-async-source.md) | event order; latch timing | Async plane updates, page flip and nonblocking commit | read from source 2026-11-29 |
| [`stm32mp257-dsi-host-source.md`](stm32mp257-dsi-host-source.md) | startup, modeset (A5), display recovery (A6) | DSI host enable path, lanes, mode handling and hand-off to the ADV7535 | read from source 2026-11-29 |
| [`stm32mp257-ltdc-writeback-source.md`](stm32mp257-ltdc-writeback-source.md) | image comparison | Whether a writeback connector or other in-kernel frame readback exists; its header lists parts not searched | read from source 2026-11-29 |

### Host tests (not hardware evidence)

Each is a test on the host, run by `cargo test` or a shell test. It pins a claim in this repository or a modelled topology. Tag for every row: **host test, not measured**. A passing test says nothing about what the board does.

| Test | Bears on §10 | What it pins |
| --- | --- | --- |
| `crates/composition-drm/tests/stm32_ltdc_blend_claims.rs` | unit tests (z-order, alpha) | blend and plane-alpha claims of `Stm32Ltdc` |
| `crates/composition-drm/tests/stm32_ltdc_format_claims.rs` | unit tests (format mismatch) | per-plane format claims of `Stm32Ltdc` |
| `crates/composition-drm/tests/stm32_ltdc_zpos_claims.rs` | unit tests (z-order) | zpos range and mutability claims |
| `crates/composition-drm/tests/stm32_ltdc_plane_select.rs` | unit tests (planner conflicts, scaling limits) | plane selection with the `Stm32Ltdc` profile (NV12, plane-34 scaling, alpha) |
| `crates/composition-fake/tests/stm32mp257_transform_combos.rs` | unit tests | combined transforms on the modelled planes |
| `crates/composition-ffi/tests/stm32mp257_nv12.rs` | unit tests (format) | an NV12 layer through the C API on the modelled topology |
| `crates/composition-ffi/tests/stm32mp257_plane_alpha.rs` | unit tests (alpha) | layer opacity through the C API on the modelled topology |
| `crates/composition-core/tests/stm32mp257_core_alpha.rs` | unit tests | alpha and opaque layers on a modelled three-plane LTDC (core only) |
| `scripts/picture-hook-stm32.test.sh` | optional image comparison | `picture-hook.sh` on STM32MP257-sized synthetic frames, a stand-in for the KVM capture |
| `scripts/ltdc-picture-q1.test.sh` | optional image comparison | the session C Q1 picture judges on synthetic frames |
| `scripts/drm-crc-parse-ltdc.test.sh` | image comparison without a picture | `drm-crc-parse.py` on LTDC-shaped CRC captures |

The picture and CRC tests use synthetic frames and captures. They show the judges work on a stand-in; they do not show the board produces those pictures or CRCs. The listed stand-in does not change the "Pictures for any row (KVM)" row above: capture is still not shown to work, and the Q1, Q6, NV12 and plane-34 scaling rows stay not measured.

## Gaps and owners

- A6 status: the script row FAILed on 2026-11-28 and 2026-11-29 (observed, hardware) and PASSed on 2026-12-08 on main `eee299cb` (observed, hardware; [rerun](stm32mp257-board-scenarios-2026-12-08.md), [A6 analysis](a6-recovery-compare.md)). The open engine question stays: buffers 7,8 (the last latched frame) stay `Scanning` after the loss, and whether `composition-drm` should release on-screen buffers on `NotMaster` / `Refused` was decided 2026-12-19 as KEEP: buffers stay `Scanning` after a refused commit and are released at the next successful latch ([decision](stm32mp257-q07-refused-commit-decision.md), read from source; host tests [`q07_refused_commit_after_loss.rs`](../crates/composition-core/tests/q07_refused_commit_after_loss.rs), [`q07_refused_commit_edges.rs`](../crates/composition-core/tests/q07_refused_commit_edges.rs) (composition-core stub backend), [`q07_master_back_release.rs`](../crates/composition-fake/tests/q07_master_back_release.rs), [`q07_master_back_release_bcm2711.rs`](../crates/composition-fake/tests/q07_master_back_release_bcm2711.rs) (composition-fake, MODELLED)). Rerun 2026-12-19 on `48b25535`: A6 PASS, same refusals, last frame 5,6 kept ([page](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19.md), observed 2026-12-19; reTerminal: [page](board-scenarios-a4-a6-reterminal-2026-12-19.md)). Not shown: the release at the next latch on any board, and a `DeviceLost` after a master loss on the LTDC.
- A4 lease loss FAIL, observed 2026-12-08 and open (PASSed again on 2026-12-19 at `48b25535`, [page](board-scenarios-a4-a6-stm32mp257f-dk-2026-12-19.md); cause unexplained, observed 2026-12-19): `VERDICT revoke FAIL buffer 2 released after the revocation but was not on screen` (the `released` set is not a subset of `on_screen` plus `pending`). Deterministic over four runs; A4 PASSed on 2026-11-28 and 2026-11-29. The defect belongs to the harness/scenario owner and is not fixed here ([rerun](stm32mp257-board-scenarios-2026-12-08.md)).
- No picture for any row until the KVM capture works; no CRC session on main.
- A2 is a 30 s hold, not a long run.
- A5 changed the refresh rate only.
- Not edited here, by contract: `docs/open-issues.md`, `docs/platform-capabilities.md`.
