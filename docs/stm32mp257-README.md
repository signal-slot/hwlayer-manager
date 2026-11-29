# STM32MP257F-DK portability docs: index by evidence type

Index of the STM32MP257F-DK (ST LTDC) portability files on the current tip, as of 2026-11-29. It lists files and what each answers. It states no hardware result of its own; open a linked file for the result.

This is **portability evidence only**. It counts toward neither M1, M2 nor M3.

Tags, as in [`platform-capabilities.md`](platform-capabilities.md): **observed** (seen on the board, dated as in 2026-11-28), **read from source** (a source file is named in the linked note), **inferred** (reasoned from other rows, or a model on the fake backend). The index of observed records is [`observed/stm32mp257.md`](observed/stm32mp257.md).

## Board sessions and runs

Each row is an observed record with its date.

| File | Date | Answers |
| --- | --- | --- |
| [`observed/stm32mp257.md`](observed/stm32mp257.md) | observed 2026-11-27, re-run 2026-11-28 | What the two-plane harness did on the board; the index of observed records. |
| [`observed/stm32mp257-topology.md`](observed/stm32mp257-topology.md) | observed 2026-11-28 | Planes, CRTC, connector, formats and raw properties read from the live board. |
| [`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md) | observed 2026-11-28 | Whether the NanoKVM capture worked, and how it failed. |
| [`stm32mp257-ltdc-board.md`](stm32mp257-ltdc-board.md) | observed 2026-11-27 | Z-order and alpha through the KVM, and scaling bounds (status recorded there). |
| [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) | observed 2026-11-28 | Sessions A and B: pixel colours, alpha, scaling, underrun, NV12, zpos writes, transforms. |
| [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md) | observed 2026-11-28 | Session C picture items; the "not run" rows live here. |
| [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) | observed 2026-11-28 | Session C Q8 (other outputs) and Q4 (scaler layers per variant). |
| [`stm32mp257-board-scenarios.md`](stm32mp257-board-scenarios.md) | observed 2026-11-28 | Scenario rows A1-A5 on the board. |
| [`stm32mp257-board-scenarios-2026-11-28-trace.md`](stm32mp257-board-scenarios-2026-11-28-trace.md) | observed 2026-11-28 | Scenario rows A1-A6 with `--trace`, second run. |
| [`stm32mp257-a6-recovery-analysis.md`](stm32mp257-a6-recovery-analysis.md) | read from source and inferred, 2026-11-28 | Host-only analysis of the recorded A6 FAIL (the FAIL itself is observed 2026-11-28 in the linked record). |
| [`stm32mp257-kvm-404-analysis.md`](stm32mp257-kvm-404-analysis.md) | inferred, 2026-11-29 | Host-only analysis of why the KVM capture failed (HTTP 404) and the options left. |

## Read-from-source notes

| File | Date | Answers |
| --- | --- | --- |
| [`observed/stm32mp257-source.md`](observed/stm32mp257-source.md) | read from source 2026-11-28 | Topology of the LTDC driver from ST's `ltdc.c`. |
| [`stm32mp257-ltdc-source-full.md`](stm32mp257-ltdc-source-full.md) | read from source 2026-11-28 | The rest of the driver files, device tree, binding and mainline. |
| [`stm32mp257-ltdc-source-diff-6.6.md`](stm32mp257-ltdc-source-diff-6.6.md) | read from source 2026-11-28 | Whether ST's v6.18 rows hold against ST's 6.6 kernel. |
| [`stm32mp257-ltdc-sync-source.md`](stm32mp257-ltdc-sync-source.md) | read from source 2026-11-28 | Sync semantics of the driver, ST against mainline. |
| [`stm32mp257-ltdc-transform-source.md`](stm32mp257-ltdc-transform-source.md) | read from source 2026-11-28 | How reflect and rotate are programmed, with predicted pictures (inferred). |
| [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md) | read from source 2026-11-28 | YCbCr-to-RGB conversion in the driver. |
| [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md) | read from source 2026-11-28 | Whether the CRC readout can serve as a picture-free pixel check. |
| [`stm32mp257-two-output-source.md`](stm32mp257-two-output-source.md) | read from source 2026-11-28 | Whether DSI and LVDS can run at once (WP5-07). |
| [`stm32mp257-ltdc-blend-source.md`](stm32mp257-ltdc-blend-source.md) | read from source 2026-11-28 | Zpos, plane alpha and blending; the Q1 baseline (predicted colours are inferred). |
| [`stm32mp257-ltdc-modifier-source.md`](stm32mp257-ltdc-modifier-source.md) | read from source 2026-11-29 | Framebuffer modifiers, IN_FORMATS and dma-buf import. |
| [`stm32mp257-ltdc-recovery-source.md`](stm32mp257-ltdc-recovery-source.md) | read from source 2026-11-28 | Underrun, transfer-error and recovery paths; the A5, A6 and trace-check baseline. |
| [`stm32mp257-ltdc-vblank-source.md`](stm32mp257-ltdc-vblank-source.md) | read from source 2026-11-29 | Vblank, page-flip event and shadow-register reload; no timing measured. |

## Host tests (inferred)

Models typed in from the observed topology on the fake backend. They show what the shared engine does; they are never a hardware result.

| File | Answers |
| --- | --- |
| [`crates/composition-fake/tests/topology_stm32mp257.rs`](../crates/composition-fake/tests/topology_stm32mp257.rs) | What the planner and fake engine accept or refuse on the modelled planes 34, 42 and 49. |
| [`crates/composition-fake/tests/stm32mp257_advise.rs`](../crates/composition-fake/tests/stm32mp257_advise.rs) | What `advise()` returns on that topology. |
| [`crates/composition-fake/tests/stm32mp257_scenarios.rs`](../crates/composition-fake/tests/stm32mp257_scenarios.rs) | A5 modeset and A6 recovery on that topology. |
| [`crates/composition-fake/tests/stm32mp257_clipping.rs`](../crates/composition-fake/tests/stm32mp257_clipping.rs) | Placement, clipping and off-screen layers on that topology. |
| [`crates/composition-fake/tests/stm32mp257_formats.rs`](../crates/composition-fake/tests/stm32mp257_formats.rs) | NV12 and RGB placement on the modelled planes. |
| [`crates/composition-fake/tests/stm32mp257_trace.rs`](../crates/composition-fake/tests/stm32mp257_trace.rs) | Engine trace events on that topology (X-03 host baseline). |
| [`crates/composition-drm/tests/stm32_ltdc_profile.rs`](../crates/composition-drm/tests/stm32_ltdc_profile.rs) | Pins the claims `DriverProfile::Stm32Ltdc` makes about the three planes (host test, no board). |

## Runbooks and scripts

| File | Answers |
| --- | --- |
| [`stm32mp257-session-c-runbook.md`](stm32mp257-session-c-runbook.md) | The commands for the session C picture runs (Q1, Q6, NV12, plane-34 scaling). |
| [`../scripts/board-scenarios-README.md`](../scripts/board-scenarios-README.md) | How `scripts/board-scenarios.sh` runs the A1-A6 rows and its picture hooks. |
| [`../scripts/check-trace-log-README.md`](../scripts/check-trace-log-README.md) | What `check-trace-log.sh` counts in a `--trace` log. |
| [`../scripts/camera-check-README.md`](../scripts/camera-check-README.md) | How `camera-check.py` reads a captured frame. |
| [`../scripts/ltdc-picture-expect-README.md`](../scripts/ltdc-picture-expect-README.md) | The EXPECT files for LTDC transforms, NV12 and plane-34 scaling. |

## Design and evidence ledgers

| File | Answers |
| --- | --- |
| [`design/stm32mp257-backend.md`](design/stm32mp257-backend.md) | The design of the LTDC backend and its open questions (§7). |
| [`stm32mp257-profile-evidence.md`](stm32mp257-profile-evidence.md) | The evidence and test behind each `Stm32Ltdc` profile claim. |

## Open

- [`open-issues.md`](open-issues.md), row X-07.
- The "not run" rows of [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md).
