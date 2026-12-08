# STM32MP257F-DK portability docs: index by evidence type

Index of the STM32MP257F-DK (ST LTDC) portability files on the current tip, as of 2026-12-08. It lists files and what each answers. It states no hardware result of its own; open a linked file for the result.

**Status, as of 2026-12-08.** KVM capture fails (session D, 2026-11-30 03:07 UTC; the 2026-12-08 rehearsal failed the same way). CRC files present, cases not run (O1 approval absent). Plane-34 scaling not observed.

This is **portability evidence only**. It counts toward neither M1, M2 nor M3.

Tags, as in [`platform-capabilities.md`](platform-capabilities.md): **observed** (seen on the board, dated as in 2026-11-28), **read from source** (a source file is named in the linked note), **inferred** (reasoned from other rows, or a model on the fake backend). The index of observed records is [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc).

## Board sessions and runs

Each row is an observed record with its date.

| File | Date | Answers |
| --- | --- | --- |
| [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) | observed 2026-11-27, re-run 2026-11-28 | What the two-plane harness did on the board; the index of observed records. |
| [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) | observed 2026-11-28 | Planes, CRTC, connector, formats and raw properties read from the live board. |
| [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) | observed 2026-11-28 | Whether the NanoKVM capture worked, and how it failed. |
| [`stm32mp257-ltdc-board.md`](stm32mp257-ltdc-board.md) | observed 2026-11-27 | Z-order and alpha through the KVM, and scaling bounds (status recorded there). |
| [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md) | observed 2026-11-28 | Sessions A and B: pixel colours, alpha, scaling, underrun, NV12, zpos writes, transforms. |
| [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md) | observed 2026-11-28 | Session C picture items; the "not run" rows live here. |
| [`stm32mp257-ltdc-session-c-outputs-2026-11-28.md`](stm32mp257-ltdc-session-c-outputs-2026-11-28.md) | observed 2026-11-28 | Session C Q8 (other outputs) and Q4 (scaler layers per variant). |
| [`stm32mp257-ltdc-session-d-2026-11-30.md`](stm32mp257-ltdc-session-d-2026-11-30.md) | observed 2026-11-30 | Picture session D, the retry of the session C pictures: the KVM capture fails. |
| [`stm32mp257-ltdc-crc-session-2026-11-30.md`](stm32mp257-ltdc-crc-session-2026-11-30.md) | observed 2026-11-30 | CRC session: the debugfs CRC files exist on kernel 6.6.129; every case not run because the O1 approval (one write to `crc/control`) is absent. |
| [`stm32mp257-board-scenarios.md`](stm32mp257-board-scenarios.md) | observed 2026-11-28 | Scenario rows A1-A5 on the board. |
| [`stm32mp257-board-scenarios-2026-11-28-trace.md`](stm32mp257-board-scenarios-2026-11-28-trace.md) | observed 2026-11-28 | Scenario rows A1-A6 with `--trace`, second run. |
| [`stm32mp257-board-scenarios-2026-11-29-a6.md`](stm32mp257-board-scenarios-2026-11-29-a6.md) | observed 2026-11-30 (host UTC) | Scenario rows A1-A6 with `--trace`, third run, re-check of the A6 FAIL. |
| [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md) | observed 2026-12-08 | Scenario rows A1-A6 with `--trace`, fourth run: A5 modeset PASS (connector `HDMI-A-1`), A6 recovery PASS in the script row, `trace-check` counts per row (X-03), A4 lease-loss check FAIL reported to plan 461; no picture verdicts. |
| [`observed/stm32mp257-kvm.md`](observed/stm32mp257-kvm.md) | observed 2026-11-28 to 2026-12-08 | The KVM capture rehearsals; every one failed (newest 2026-12-08 08:43 UTC). |
| [`observed/stm32mp257-crc-probe-2026-11-28.md`](observed/stm32mp257-crc-probe-2026-11-28.md) | observed 2026-11-28 | Read-only probe of the debugfs CRC files. |
| [`observed/stm32mp257-metrics-2026-11-30.md`](observed/stm32mp257-metrics-2026-11-30.md) | observed 2026-11-30 | m2scene board figures: not measured, DRM master held by seatd. |
| [`stm32mp257-a6-recovery-analysis.md`](stm32mp257-a6-recovery-analysis.md) | read from source and inferred, 2026-11-28 | Host-only analysis of the recorded A6 FAIL (the FAIL itself is observed 2026-11-28 in the linked record; A6 PASSed in the 2026-12-08 rerun, see [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md)). |
| [`a6-recovery-compare.md`](a6-recovery-compare.md) | observed, read from source and inferred | A6 recovery results across the farm's boards, with the STM32MP257 A5/A6 rerun. |
| [`stm32mp257-kvm-404-analysis.md`](stm32mp257-kvm-404-analysis.md) | inferred, 2026-11-29 | Host-only analysis of why the KVM capture failed (HTTP 404) and the options left. |
| [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) | observed 2026-11-28 | Read-only probe of the debugfs CRC files and the display kernel log. |
| [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) | observed 2026-11-29 | Direct probe of the NanoKVM's own HTTP endpoints, without the MCP relay. |
| [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) | observed 2026-11-29 | Passive display-state snapshot while Weston runs (read-only, no DRM master taken). |

## Read-from-source notes

| File | Date | Answers |
| --- | --- | --- |
| [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) | read from source 2026-11-28 | Topology of the LTDC driver from ST's `ltdc.c`. |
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
| [`stm32mp257-ltdc-plane-limits-source.md`](stm32mp257-ltdc-plane-limits-source.md) | read from source 2026-11-29 | Plane size, position and pitch limits. |
| [`stm32mp257-ltdc-plane-clip-source.md`](stm32mp257-ltdc-plane-clip-source.md) | read from source 2026-11-29 | Clipping and off-screen planes. |
| [`stm32mp257-ltdc-plane-properties-source.md`](stm32mp257-ltdc-plane-properties-source.md) | read from source 2026-11-29 | Plane alpha, zpos and formats. |
| [`stm32mp257-ltdc-formats-source.md`](stm32mp257-ltdc-formats-source.md) | read from source 2026-11-29 | Pixel formats per layer. |
| [`stm32mp257-ltdc-modifier-short.md`](stm32mp257-ltdc-modifier-short.md) | read from source 2026-11-29 | Framebuffer modifiers and IN_FORMATS, one pinned file. |
| [`stm32mp257-ltdc-colorkey-source.md`](stm32mp257-ltdc-colorkey-source.md) | read from source 2026-11-29 | Colour keying and whether KMS exposes it. |
| [`stm32mp257-ltdc-cursor-source.md`](stm32mp257-ltdc-cursor-source.md) | read from source 2026-11-29 | Plane types and the cursor plane. |
| [`stm32mp257-ltdc-memory-source.md`](stm32mp257-ltdc-memory-source.md) | read from source 2026-11-29 | Framebuffer memory constraints (CMA, IOMMU, pitch, alignment). |
| [`stm32mp257-ltdc-crtc-props-source.md`](stm32mp257-ltdc-crtc-props-source.md) | read from source 2026-11-29 | CRTC properties: gamma, CTM, background colour. |
| [`stm32mp257-ltdc-output-format-source.md`](stm32mp257-ltdc-output-format-source.md) | read from source 2026-11-29 | Output bus format, dithering, polarity and background colour. |
| [`stm32mp257-ltdc-output-routes-source.md`](stm32mp257-ltdc-output-routes-source.md) | read from source 2026-11-29 | Output routes (DSI, LVDS, parallel) and two outputs at once (WP5-07). |
| [`stm32mp257-ltdc-rif-source.md`](stm32mp257-ltdc-rif-source.md) | read from source | RIF and secure-layer ownership. |
| [`stm32mp257-ltdc-writeback-source.md`](stm32mp257-ltdc-writeback-source.md) | read from source | Writeback connector or other in-kernel readback. |
| [`stm32mp257-ltdc-mainline-diff-short.md`](stm32mp257-ltdc-mainline-diff-short.md) | read from source | Mainline against the ST tree, `ltdc.c`/`ltdc.h`. |
| [`stm32mp257-ltdc-mode-valid-source.md`](stm32mp257-ltdc-mode-valid-source.md) | read from source 2026-11-28 | mode_valid, pixel clock limits and the mode list (A5 baseline). |
| [`stm32mp257-ltdc-bandwidth-source.md`](stm32mp257-ltdc-bandwidth-source.md) | read from source 2026-11-29 | Pixel clock, memory bandwidth and layer-count limits; nothing measured. |
| [`stm32mp257-ltdc-async-source.md`](stm32mp257-ltdc-async-source.md) | read from source 2026-11-29 | Async plane updates, page flip and nonblocking commit. |
| [`stm32mp257-ltdc-fence-source.md`](stm32mp257-ltdc-fence-source.md) | read from source 2026-11-29 | Explicit sync, implicit fences and the nonblocking commit path. |
| [`stm32mp257-ltdc-flip-event-timing-source.md`](stm32mp257-ltdc-flip-event-timing-source.md) | read from source 2026-11-29 | When the page-flip event is sent. |
| [`stm32mp257-ltdc-underrun-source.md`](stm32mp257-ltdc-underrun-source.md) | read from source 2026-11-29 | FIFO underrun, transfer error and recovery path. |
| [`stm32mp257-ltdc-pm-source.md`](stm32mp257-ltdc-pm-source.md) | read from source 2026-11-28 | Runtime PM, suspend/resume and plane state across them. |
| [`stm32mp257-ltdc-yuv-csc-short.md`](stm32mp257-ltdc-yuv-csc-short.md) | read from source 2026-11-29 | YCbCr-to-RGB coefficients, mainline v6.18, one file. |
| [`stm32mp257-ltdc-q4-manual-short.md`](stm32mp257-ltdc-q4-manual-short.md) | read from source 2026-11-29 | Q4 scaler layers, cross-check against ST's public wiki. |
| [`stm32mp257-rm0457-ltdc-scaling.md`](stm32mp257-rm0457-ltdc-scaling.md) | not-read record 2026-11-29 | RM0457 per-layer scaling: the manual was not read; the file records the attempts. |
| [`stm32mp257-display-clock-source.md`](stm32mp257-display-clock-source.md) | read from source 2026-11-29 | LTDC pixel clock, DSI and LVDS PHY clocks (RCC flexgen). |
| [`stm32mp257-dsi-modeset-source.md`](stm32mp257-dsi-modeset-source.md) | read from source 2026-11-29 | DSI host glue: modeset path. |
| [`stm32mp257-dsi-host-source.md`](stm32mp257-dsi-host-source.md) | read from source 2026-11-29 | DSI host: enable path, lanes and mode handling, hand-off to the ADV7535. |
| [`stm32mp257-adv7535-bridge-source.md`](stm32mp257-adv7535-bridge-source.md) | read from source 2026-11-29 | ADV7535 (adv7511): modeset, hotplug detect and connector naming. |
| [`stm32mp257-adv7535-edid-source.md`](stm32mp257-adv7535-edid-source.md) | read from source 2026-11-29 | ADV7535: EDID read, mode list and mode filtering. |
| [`stm32mp257-lvds-source.md`](stm32mp257-lvds-source.md) | read from source 2026-11-29 | LVDS bridge: enable path, modes and panel binding (WP5-07 baseline). |
| [`stm32mp257-errata-source.md`](stm32mp257-errata-source.md) | read from source 2026-11-29 | Public STM32MP25 errata entries touching the display path. |
| [`stm32mp257-gpu-export-source.md`](stm32mp257-gpu-export-source.md) | read from source 2026-11-29 | GPU (GCNano) dma-buf export formats and modifiers. |
| [`stm32mp257-kernel-config-source.md`](stm32mp257-kernel-config-source.md) | read from source 2026-11-29 | OpenSTLinux display-related kernel config. |
| [`stm32mp257-dk-dt-display-source.md`](stm32mp257-dk-dt-display-source.md) | read from source 2026-11-30 | DK device tree display nodes: LTDC, DSI, ADV7535 and LVDS. |
| [`stm32mp257-ltdc-debugfs-source.md`](stm32mp257-ltdc-debugfs-source.md) | read from source 2026-11-29 | LTDC debugfs files (CRC, registers, fps); the CRC files may be missing if a layer is RIF-secured. |
| [`stm32mp257-ltdc-scale-check-source.md`](stm32mp257-ltdc-scale-check-source.md) | read from source 2026-11-29 | Scale-factor bounds in plane atomic_check (plane 34 baseline). |
| [`stm32mp257-open-questions.md`](stm32mp257-open-questions.md) | inferred 2026-11-29 | Dated list of open questions built from merged docs; no new result. |
| [`stm32mp257-nv12-producers-source.md`](stm32mp257-nv12-producers-source.md) | read from source 2026-11-28 | Which blocks produce NV12 for plane 42. |
| [`stm32mp257-weston-plane-use-source.md`](stm32mp257-weston-plane-use-source.md) | read from source 2026-11-28 | Which LTDC planes ST's Weston would use. |
| [`stm32mp257-m33-display-short.md`](stm32mp257-m33-display-short.md) | public sources 2026-11-29 | Whether the Cortex-M33 can drive an LTDC layer (desk read). |
| [`stm32mp257-ltdc-crc-runbook.md`](stm32mp257-ltdc-crc-runbook.md) | host-written 2026-11-28, not run | CRC-based pixel check for sessions without a picture. |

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
| [`crates/composition-core/tests/stm32h7_ltdc_model.rs`](../crates/composition-core/tests/stm32h7_ltdc_model.rs) | A modelled STM32H7 two-layer LTDC (core only). |
| [`crates/composition-core/tests/stm32mp257_core_model.rs`](../crates/composition-core/tests/stm32mp257_core_model.rs) | A modelled three-plane LTDC (core only). |
| [`crates/composition-core/tests/stm32mp257_core_alpha.rs`](../crates/composition-core/tests/stm32mp257_core_alpha.rs) | Alpha and opaque layers on that three-plane model. |
| [`crates/composition-drm/tests/stm32_ltdc_blend_claims.rs`](../crates/composition-drm/tests/stm32_ltdc_blend_claims.rs) | Pins the blend and plane-alpha claims of `Stm32Ltdc`. |
| [`crates/composition-drm/tests/stm32_ltdc_zpos_claims.rs`](../crates/composition-drm/tests/stm32_ltdc_zpos_claims.rs) | Pins the zpos range and mutability claims of `Stm32Ltdc`. |
| [`crates/composition-drm/tests/stm32_ltdc_rotation_profile.rs`](../crates/composition-drm/tests/stm32_ltdc_rotation_profile.rs) | Plane 34 rotation handling in the profile (see the plane-34 defect note). |
| [`crates/composition-fake/tests/stm32mp257_a6_refused_commit.rs`](../crates/composition-fake/tests/stm32mp257_a6_refused_commit.rs) | A commit refused after DeviceLost keeps buffers Scanning (A6 candidate path). |
| [`crates/composition-fake/tests/stm32mp257_recovery_a6.rs`](../crates/composition-fake/tests/stm32mp257_recovery_a6.rs) | A6 recovery on the modelled topology. |
| [`crates/composition-fake/tests/stm32mp257_app_restart.rs`](../crates/composition-fake/tests/stm32mp257_app_restart.rs) | App stop and restart. |
| [`crates/composition-fake/tests/stm32mp257_blend_mode.rs`](../crates/composition-fake/tests/stm32mp257_blend_mode.rs) | Premultiplied versus coverage layers. |
| [`crates/composition-fake/tests/stm32mp257_buffer_release.rs`](../crates/composition-fake/tests/stm32mp257_buffer_release.rs) | Buffer release order across page flips. |
| [`crates/composition-fake/tests/stm32mp257_cursor.rs`](../crates/composition-fake/tests/stm32mp257_cursor.rs) | Cursor-plane use. |
| [`crates/composition-fake/tests/stm32mp257_damage.rs`](../crates/composition-fake/tests/stm32mp257_damage.rs) | Unchanged frames and damage. |
| [`crates/composition-fake/tests/stm32mp257_fallback.rs`](../crates/composition-fake/tests/stm32mp257_fallback.rs) | Commit rejection and fallback. |
| [`crates/composition-fake/tests/stm32mp257_format_switch.rs`](../crates/composition-fake/tests/stm32mp257_format_switch.rs) | A layer switching XRGB8888 to NV12 and back. |
| [`crates/composition-fake/tests/stm32mp257_hotplug.rs`](../crates/composition-fake/tests/stm32mp257_hotplug.rs) | Connector disconnect and reconnect. |
| [`crates/composition-fake/tests/stm32mp257_modeset.rs`](../crates/composition-fake/tests/stm32mp257_modeset.rs) | Output mode change (A5-like). |
| [`crates/composition-fake/tests/stm32mp257_modifiers.rs`](../crates/composition-fake/tests/stm32mp257_modifiers.rs) | Linear-only modifiers. |
| [`crates/composition-fake/tests/stm32mp257_multi_app.rs`](../crates/composition-fake/tests/stm32mp257_multi_app.rs) | Two apps sharing the three planes. |
| [`crates/composition-fake/tests/stm32mp257_nv12_alignment.rs`](../crates/composition-fake/tests/stm32mp257_nv12_alignment.rs) | NV12 layers at odd positions and sizes. |
| [`crates/composition-fake/tests/stm32mp257_overcommit.rs`](../crates/composition-fake/tests/stm32mp257_overcommit.rs) | More layers than planes. |
| [`crates/composition-fake/tests/stm32mp257_pageflip.rs`](../crates/composition-fake/tests/stm32mp257_pageflip.rs) | Commit pacing while a flip is pending. |
| [`crates/composition-fake/tests/stm32mp257_plane_alpha.rs`](../crates/composition-fake/tests/stm32mp257_plane_alpha.rs) | Plane alpha. |
| [`crates/composition-fake/tests/stm32mp257_q1_model.rs`](../crates/composition-fake/tests/stm32mp257_q1_model.rs) | Expected plane assignment for the session C Q1 cases. |
| [`crates/composition-fake/tests/stm32mp257_reserved_plane.rs`](../crates/composition-fake/tests/stm32mp257_reserved_plane.rs) | One plane held by another domain (RIF-like, inferred). |
| [`crates/composition-fake/tests/stm32mp257_rotation.rs`](../crates/composition-fake/tests/stm32mp257_rotation.rs) | Plane transforms on planes 34, 42 and 49. |
| [`crates/composition-fake/tests/stm32mp257_transform_combos.rs`](../crates/composition-fake/tests/stm32mp257_transform_combos.rs) | Combined transforms. |
| [`crates/composition-fake/tests/stm32mp257_scaling.rs`](../crates/composition-fake/tests/stm32mp257_scaling.rs) | Plane-34 scaling and the no-scaling planes. |
| [`crates/composition-fake/tests/stm32mp257_sequence.rs`](../crates/composition-fake/tests/stm32mp257_sequence.rs) | A long deterministic frame sequence. |
| [`crates/composition-fake/tests/stm32mp257_two_output.rs`](../crates/composition-fake/tests/stm32mp257_two_output.rs) | A modelled second output (WP5-07, inferred). |
| [`crates/composition-fake/tests/stm32mp257_zpos.rs`](../crates/composition-fake/tests/stm32mp257_zpos.rs) | Zpos order and swap-z. |
| [`crates/composition-ffi/tests/stm32mp257_ffi.rs`](../crates/composition-ffi/tests/stm32mp257_ffi.rs) | The C API driven against the modelled topology. |
| [`crates/composition-ffi/tests/stm32mp257_advise.rs`](../crates/composition-ffi/tests/stm32mp257_advise.rs) | `ce_advise` and `ce_explain_layer` through the C API. |
| [`crates/composition-ffi/tests/stm32mp257_nv12.rs`](../crates/composition-ffi/tests/stm32mp257_nv12.rs) | An NV12 layer through the C API. |
| [`crates/composition-ffi/tests/stm32mp257_plane_alpha.rs`](../crates/composition-ffi/tests/stm32mp257_plane_alpha.rs) | Layer opacity through the C API. |
| [`crates/composition-ffi/tests/stm32mp257_two_output.rs`](../crates/composition-ffi/tests/stm32mp257_two_output.rs) | Two outputs (hypothetical DSI plus LVDS) through the C API. |

## Runbooks and scripts

| File | Answers |
| --- | --- |
| [`stm32mp257-session-c-runbook.md`](stm32mp257-session-c-runbook.md) | The commands for the session C picture runs (Q1, Q6, NV12, plane-34 scaling). |
| [`../scripts/board-scenarios-README.md`](../scripts/board-scenarios-README.md) | How `scripts/board-scenarios.sh` runs the A1-A6 rows and its picture hooks. |
| [`../scripts/check-trace-log-README.md`](../scripts/check-trace-log-README.md) | What `check-trace-log.sh` counts in a `--trace` log. |
| [`../scripts/camera-check-README.md`](../scripts/camera-check-README.md) | How `camera-check.py` reads a captured frame. |
| [`../scripts/ltdc-picture-expect-README.md`](../scripts/ltdc-picture-expect-README.md) | The EXPECT files for LTDC transforms, NV12 and plane-34 scaling. |
| [`scripts/ltdc-picture-expect.py`](../scripts/ltdc-picture-expect.py) | EXPECT generator for LTDC transforms and Q1 pictures; test `ltdc-picture-expect.test.sh`. |
| [`scripts/ltdc-picture-quadrants.py`](../scripts/ltdc-picture-quadrants.py) | Judge for the quadrants pattern (Q6); tests `ltdc-picture-quadrants.test.sh`, `ltdc-picture-quadrants-combo.test.sh`. |
| [`scripts/ltdc-nv12-colour-expect.py`](../scripts/ltdc-nv12-colour-expect.py) | Expected RGB of NV12 test colours per COLOR_ENCODING and COLOR_RANGE; test `ltdc-nv12-colour-expect.test.sh`. |
| [`scripts/ltdc-scale-expect.py`](../scripts/ltdc-scale-expect.py) | Plane-34 upscale geometry judge; test `ltdc-scale-expect.test.sh`. |
| [`scripts/ltdc-picture-synthetic.py`](../scripts/ltdc-picture-synthetic.py) | Synthetic LTDC frames for offline picture tests; test `ltdc-picture-synthetic.test.sh`. |
| [`scripts/stm32mp257-session-run-README.md`](../scripts/stm32mp257-session-run-README.md) | How `stm32mp257-session-run.sh` runs a session with Weston restore; tests `stm32mp257-session-run.test.sh`, `stm32mp257-session-run-sessionc.test.sh`. |
| [`scripts/stm32mp257-state-snapshot-README.md`](../scripts/stm32mp257-state-snapshot-README.md) | Read-only display-state snapshot; test `stm32mp257-state-snapshot.test.sh`. |
| [`scripts/picture-hook-stm32.test.sh`](../scripts/picture-hook-stm32.test.sh) | offline test: `picture-hook.sh` on STM32MP257-sized synthetic frames, a stand-in for the KVM capture. |
| [`scripts/ltdc-picture-q1.test.sh`](../scripts/ltdc-picture-q1.test.sh) | offline test: the session C Q1 picture judges on synthetic frames. |
| [`scripts/drm-crc-parse-ltdc.test.sh`](../scripts/drm-crc-parse-ltdc.test.sh) | offline test: `drm-crc-parse.py` on LTDC-shaped CRC captures. |
| [`scripts/camera-check-stm32.test.sh`](../scripts/camera-check-stm32.test.sh) | `camera-check.py` on STM32MP257-sized synthetic frames. |
| [`scripts/check-trace-log-stm32-short.test.sh`](../scripts/check-trace-log-stm32-short.test.sh) | `check-trace-log.sh` on a fixture shaped like the A1-A6 `--trace` output. |
| [`scripts/check-doc-links-stm32.test.sh`](../scripts/check-doc-links-stm32.test.sh) | `check-doc-links.sh` on STM32MP257-shaped docs. |
| [`scripts/check-doc-tags-stm32.test.sh`](../scripts/check-doc-tags-stm32.test.sh) | `check-doc-tags.sh` on STM32MP257-shaped docs. |
| [`scripts/check-no-board-secrets-stm32.test.sh`](../scripts/check-no-board-secrets-stm32.test.sh) | Secret check on NanoKVM- and STM32MP257-shaped leaks. |
| [`scripts/check-no-farm-ids-stm32.test.sh`](../scripts/check-no-farm-ids-stm32.test.sh) | Farm-id check on NanoKVM- and STM32MP257-shaped ids. |

## Design and evidence ledgers

| File | Answers |
| --- | --- |
| [`design/stm32mp257-backend.md`](design/stm32mp257-backend.md) | The design of the LTDC backend and its open questions (§7). |
| [`stm32mp257-profile-evidence.md`](stm32mp257-profile-evidence.md) | The evidence and test behind each `Stm32Ltdc` profile claim. |
| [`stm32mp257-sow54-evidence.md`](stm32mp257-sow54-evidence.md) | SoW §5.4 requirements mapped to the merged evidence, 2026-11-29. |
| [`stm32mp257-sow10-evidence.md`](stm32mp257-sow10-evidence.md) | SoW §10 scenarios and X-03 trace events mapped to evidence, 2026-11-29. |
| [`stm32mp257-a6-fail-analysis.md`](stm32mp257-a6-fail-analysis.md) | Host-only analysis of why the A6 FAIL leaves buffers Scanning (A6 PASSed in the 2026-12-08 rerun, see [`stm32mp257-board-scenarios-2026-12-08.md`](stm32mp257-board-scenarios-2026-12-08.md)). |
| [`stm32mp257-profile-compare.md`](stm32mp257-profile-compare.md) | `Stm32Ltdc` profile claims against the other composition-drm profiles, 2026-11-29 (inferred). |
| [`stm32mp257-nv12-colour-props-gap.md`](stm32mp257-nv12-colour-props-gap.md) | Whether the engine sets COLOR_ENCODING and COLOR_RANGE for NV12 on the LTDC, 2026-11-29 (repository read). |
| [`stm32mp257-offscreen-transform-defect.md`](stm32mp257-offscreen-transform-defect.md) | Defect note: an off-screen layer with an unsupported transform is accepted, 2026-11-29. |
| [`stm32mp257-plane34-rotation-defect.md`](stm32mp257-plane34-rotation-defect.md) | Defect note: plane 34 90/270 rotation is not stripped, 2026-11-29. |
| [`stm32mp257-wp5-07-precheck.md`](stm32mp257-wp5-07-precheck.md) | WP5-07 precheck from session C Q8, 2026-11-29 (repository only). |

## Open

- [`open-issues.md`](open-issues.md), row X-07.
- The "not run" rows of [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md).
- WP5-07 (two outputs), [`stm32mp257-wp5-07-precheck.md`](stm32mp257-wp5-07-precheck.md), 2026-11-29: Q8 shows one connector, one encoder and one CRTC, so there is no second route; a lease next to Weston is blocked by hardware and driver, no-go for a board run.
