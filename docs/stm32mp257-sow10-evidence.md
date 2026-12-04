# STM32MP257F-DK: SoW §10 scenarios and X-03 trace events mapped to evidence, 2026-11-29

A desk map made on 2026-11-29 from files on main. No board was touched. It answers, per SoW §10 hardware scenario (open-issues X-02) and per trace event (X-03), whether the STM32MP257F-DK has an observed result, and where.

**Portability evidence only.** Nothing here counts toward M1, M2 or M3.

Tags: **observed <date>** (a board session, in the file named), **read from source** (a repository file), **inferred** (drawn from other rows), **not measured**. A host-only result is a test on the fake backend of the *modelled* topology (`composition-fake`, `stm32mp257_*`); it is **inferred**, never a hardware result.

## Evidence files

| Short name | File | What it is |
| --- | --- | --- |
| first run | [`stm32mp257-board-scenarios.md`](stm32mp257-board-scenarios.md) | A1-A5 without `--trace`, 2026-11-28; A5 BLOCKED by the connector name |
| trace run | [`stm32mp257-board-scenarios-2026-11-28-trace.md`](stm32mp257-board-scenarios-2026-11-28-trace.md) | newest record: A1-A6 with `--trace`, 2026-11-28, harness from main tip `e4fc84a` |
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
| A4 lease loss | Yes, no picture | PASS, 60 commits before the revoke, `DeviceLost` once, 0 commit-like records after, 120 releases: trace run | `stm32mp257_scenarios.rs` display-loss test (a model, not a lease) | observed 2026-11-28 |
| A5 modeset | Yes, no picture | PASS, 1920x1080@60 to @50 and back, 111 commits latched; first run was BLOCKED by connector name `HDMIA-1`, gone on main (`HDMI-A-1`): trace run. Only a refresh-rate change, not a size change | `stm32mp257_scenarios.rs` mode-change tests (modelled with `set_capabilities`, no real modeset) | observed 2026-11-28 (hardware); inferred (size change) |
| A6 display recovery | Yes, **FAIL** | FAIL in both loss modes (`master`, `disable`): loss made and reported, 177 of 177 commits relatched, CRTC active at the end, but buffers 5,6 stay `Scanning` after the loss. Defect or too strict a check, undecided; no owner yet: trace run | `stm32mp257_scenarios.rs` display-loss and recovery tests PASS on the model, so the fake backend does not show the hardware FAIL | observed 2026-11-28 (FAIL); inferred (model passes) |
| Pictures for any row (KVM) | **No** | Capture fails (four rehearsals, newest 2026-11-28 10:00 UTC, in [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc)); pixel colours Q1, transforms Q6, NV12 on plane 42 and plane-34 scaling are "not run" in session C | none | not measured |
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

## Gaps and owners

- A6 FAIL needs an owner: a `composition-drm` engine question (release on-screen buffers on `NotMaster` / `Refused`?) or a too-strict scenario check. The scenario files are held by plan 461 (inferred; source not read here).
- No picture for any row until the KVM capture works; no CRC session on main.
- A2 is a 30 s hold, not a long run.
- A5 changed the refresh rate only.
- Not edited here, by contract: `docs/open-issues.md`, `docs/platform-capabilities.md`.
