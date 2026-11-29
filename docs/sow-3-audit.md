# SoW §3 audit, part 1: diagram, §3.1 Core, §3.2 Platform boundary

Written 2026-11-29 from the repository at commit `df5cedb`. Part 1 of the §3 audit; §3.3 (backend contract) is audited separately in `docs/sow-3-3-audit.md` and is not covered here. SoW text: `SoW.md` lines 66-106.

Status values: covered, partly, not covered, out of reach of this farm. Tags: observed (a dated hardware record in `docs/`), read from source, inferred. A hardware claim counts only with a dated observed record already in `docs/` (`docs/m1-imx95-report.md`, `docs/m1-imx95/`, `docs/observed/`). Host, CI and vkms results never count as milestone evidence; a row backed only by them is tagged read from source and says "host only".

Related audits (other open plans, not redone here): §2 plan #481; §4 and §10 plan #482; §6 and §7 plan #476 (planning and validation, buffer, sync and failure semantics overlap §3.1 bullets 3-5, whose detail is cited, not re-audited); §11 and §13 plan #477; §3.3 the sibling item of this plan.

## Diagram (SoW §3)

| ID | SoW text (short) | Status | Evidence | Tag |
|---|---|---|---|---|
| D1 | Producers (Slint / Qt / Video / Camera / other) feed a "Buffer + Layer API" | partly | The API exists: `Engine::register_buffer`, `begin_write`, `finish_write`, `validate`, `commit`, `present` (`crates/composition-core/src/engine.rs:207-411,530`) and the C form `ce_engine_init` (`crates/composition-ffi/include/composition_engine.h:310`). No Slint, Qt, video or camera producer is in the repository; the harness and `crates/composition-fake` act as producers | read from source |
| D2 | Core is Rust and `no_std` | covered | `#![no_std]` and `#![forbid(unsafe_code)]` at `crates/composition-core/src/lib.rs:20-21`; no dependencies: `scripts/check-core-no-deps.sh`; `thumbv7em-none-eabihf` build in CI (`docs/ci.md`, host only) | read from source |
| D3 | Core box: output/layer/scene data model | covered | `crates/composition-core/src/types.rs` (`OutputId:5`, `Layer:215`, `Frame:253`); see bullet 1 | read from source |
| D4 | Core box: capability and resource model | covered | `crates/composition-core/src/caps.rs` (`Capabilities:162`, `ResourceGroup:139`); see bullet 2 | read from source |
| D5 | Core box: plane assignment and validation | covered | `crates/composition-core/src/planner.rs` (`plan_with:318`, `Plan:234`); see bullet 3. Two layers on two distinct DPU planes: `docs/m1-imx95-report.md` condition 3, `docs/m1-imx95/logs/two-planes.log` | observed (Linux, Verdin i.MX95, 2026-11-27) |
| D6 | Core box: transaction and buffer state | covered | `crates/composition-core/src/presentation.rs` (`BufferState:53`, `DisplayEvent:66`, `Presentation:168`); release order on the i.MX95: `docs/m1-imx95-report.md` condition 5 | observed (Linux, 2026-11-27) |
| D7 | Core box: constraints, priority, fallback | partly | Constraints and rejection: `RejectReasons` (`planner.rs:34-60`). Fallback to composition is advisory only: `crates/composition-core/src/advise.rs` (`advise`, `Placement::Compose`), host only. Priority: no such concept in the core (see 6.1) | read from source |
| D8 | Arrow: core to the `DisplayBackend` interface | covered | `crates/composition-core/src/backend.rs:56` (`trait DisplayBackend`); C form `ce_backend_ops` (`composition_engine.h:231`). Detail in `docs/sow-3-3-audit.md` | read from source |
| D9 | Backend: Linux DRM/KMS with DRM lease FD | covered | `crates/composition-drm/src/lib.rs:1-13,396` (takes a lease fd; capabilities cover only what the lease grants). Kernel lease and drm-lease-manager runs PASS: `docs/m1-imx95-report.md` condition 6, `docs/m1-imx95/lease-logs/` | observed (Linux, 2026-11-27) |
| D10 | Backend: Linux atomic modeset | covered | Atomic `TEST_ONLY` and commit: `crates/composition-drm/src/lib.rs:88-90`. Every accepted frame passed `TEST_ONLY` on the board: `docs/m1-imx95-report.md` condition 4, `docs/m1-imx95/logs/combos.log`. No kernel-refused `TEST_ONLY` case was obtained (same report) | observed (Linux, 2026-11-27) |
| D11 | Backend: Zephyr / bare metal with the i.MX95 DPU | not covered | Source studies only: `docs/imx95-m7-dpu-driver.md`, `docs/imx95-m7-backend-contract.md`, `docs/imx95-zephyr-feasibility.md`. The M7 run and remoteproc load are recorded as skipped on 2026-11-28 (`docs/imx95-zephyr-feasibility.md:296-302`). No i.MX95 DPU backend exists in `crates/` or `backends/`. Belongs to M2 | read from source |
| D12 | Backend: "other SoC drivers" | partly | `backends/twoplane` (C backend for a two-plane driver: `ce_twoplane.h`, `src/lib.rs`), host tests only (`docs/twoplane-backend.md`). No dated observed AM62P record (`docs/observed/am62p-template.md` is a template) | read from source (host only) |
| D13 | Backend: MMIO / shadow registers / IRQ | partly | Modelled by the fake driver of `backends/twoplane/tests/c/twoplane_test.c` (shadow registers, frame-start interrupt), host only (`docs/twoplane-backend.md`). No MMIO, shadow-register or IRQ access on real hardware has a dated record in `docs/`; the M7 IRQ note `docs/imx95-m7-dpu-irq.md` is a source study | read from source (host only) |
| D14 | Both backends drive the display controller | partly | Linux: observed (D9, D10). MCU: no run (D11-D13) | observed (Linux only) |

## §3.1 Core

### Bullet 1: outputs, layers, rectangles, clipping, z-order, blend, alpha, format/modifier, buffer handles, transactions, events

| ID | SoW text (short) | Status | Evidence | Tag |
|---|---|---|---|---|
| 1.1 | Outputs | covered | `OutputId` (`types.rs:5`), `OutputCaps` (`caps.rs:151`: id, size, refresh) | read from source |
| 1.2 | Layers | covered | `Layer` (`types.rs:215`), at most `MAX_LAYERS` per frame (`limits.rs:14`, `planner.rs:345`) | read from source |
| 1.3 | Source rectangle | covered | `Layer::source`, `Rect` (`types.rs:40,215`); `PlanError::InvalidSource` (`planner.rs:147`) | read from source |
| 1.4 | Destination rectangle | covered | `Layer::destination`; `PlanError::InvalidDestination` (`planner.rs:152`) | read from source |
| 1.5 | Clipping | partly | `clip_to_output` (`planner.rs:482-550`) clips a layer that reaches beyond the output and adjusts the source; it refuses when the clip would need fractional source pixels or a rotated layer (`PlanError::CannotClip`, `planner.rs:156`). One partly off-screen frame was accepted on the i.MX95 (`docs/m1-imx95-report.md` condition 4) | read from source; observed for the one accepted case (2026-11-27) |
| 1.6 | Z-order | covered | `Layer::z_order` (`types.rs:224`), `Zpos` (`caps.rs:55`), `RejectReasons::Z_ORDER` (`planner.rs:56`). Swap of two layers observed (`docs/m1-imx95-report.md` condition 3); swapping `zpos` on fixed planes was not tested there | observed (Linux, 2026-11-27) |
| 1.7 | Blend mode | covered | `BlendMode` (`types.rs:193`: opaque, premultiplied, coverage), `PlaneCaps::blend_modes` (`caps.rs:92`). Three blend modes listed for the DPU planes (condition 2) and per-pixel premultiplied alpha picture (condition 3) in `docs/m1-imx95-report.md` | observed (Linux, 2026-11-27/28) |
| 1.8 | Alpha | covered | `Layer::alpha` (`types.rs:226`), `ALPHA_OPAQUE`, `PlaneCaps::plane_alpha` (`caps.rs:90`). Plane alpha 0x8000 observed (`docs/m1-imx95-report.md` condition 3) | observed (Linux, 2026-11-27) |
| 1.9 | Pixel format | covered | `PixelFormat` (`types.rs:83`) | read from source |
| 1.10 | Modifier | covered | `Modifier` (`types.rs:143`). Only `LINEAR` was seen on the i.MX95 planes (`docs/m1-imx95-report.md` condition 2) | read from source; observed for linear only |
| 1.11 | Buffer handles | covered | `BufferId` (`types.rs:16`), `BufferInfo` (`types.rs:152`), `Engine::register_buffer` (`engine.rs:207`). See P1 for the missing `BufferHandle` name | read from source |
| 1.12 | Frame transactions | covered | `Frame` (`types.rs:253`), `SubmissionId` (`types.rs:20`), `Engine::commit` (`engine.rs:411`) | read from source |
| 1.13 | Display events | covered | `DisplayEvent` (`presentation.rs:66`: Presented, Dropped, Released, DeviceLost, CapabilitiesChanged, LatchTimeout), `Engine::poll_event` (`engine.rs:548`). Event order on the board: `docs/m1-imx95-report.md` condition 5 | observed (Linux, 2026-11-27) |
| 1.14 | Rotation (in the model, not in the SoW bullet) | covered | `Transform` (`types.rs:163`); 90° rotation refused by the planner on the i.MX95 planes (`docs/m1-imx95-report.md` condition 4) | observed (Linux, 2026-11-27) |

### Bullet 2: extensible capability description

| ID | SoW text (short) | Status | Evidence | Tag |
|---|---|---|---|---|
| 2.1 | Per-plane format/modifier support | covered | `PlaneCaps::formats` of `FormatModifier` (`caps.rs:24,75`), `MAX_FORMATS` | read from source |
| 2.2 | Scaling limits | partly | `ScaleLimits` (`caps.rs:46`), `PlaneCaps::scaling`; 2x downscale refused by the planner on the board (`docs/m1-imx95-report.md` condition 4). The DPU's 2048 scaled-source limit is not modelled (same report, condition 2) | read from source; observed for the refusal |
| 2.3 | Alignment limits | not covered | No alignment field in `PlaneCaps` (`caps.rs:75-98`); `max_source` is a size limit only. Even coordinates for subsampled formats are known only from source and left to the kernel `TEST_ONLY`, untested (`docs/m1-imx95-report.md` condition 4) | read from source |
| 2.4 | Alpha capabilities | covered | `plane_alpha`, `blend_modes` (`caps.rs:90-92`) | read from source |
| 2.5 | Rotation | covered | `PlaneCaps::transforms` (`caps.rs:94`) | read from source |
| 2.6 | Z-order restrictions | covered | `Zpos::Fixed` / `Range` (`caps.rs:55`), `full_output_only` (`caps.rs:98`) | read from source |
| 2.7 | Bandwidth / resource conflicts | partly | `ResourceGroup` with `LayerTraits` consumers and a unit capacity (`caps.rs:139`), `RejectReasons::RESOURCE`. Shared scaler and fetch units are modelled; bandwidth (bytes per second) has no field. The doc comment says resources shared with other outputs can be exhausted without the planner knowing (`caps.rs:132-137`) | read from source |
| 2.8 | Available outputs | covered | `Capabilities::outputs` (`caps.rs:164`) | read from source |
| 2.9 | Commit behaviour | partly | `Capabilities::replace_pending` (`caps.rs:172`) only. No field for async flips or commit granularity | read from source |
| 2.10 | "Extensible" | partly | Fixed structs with fixed-size tables: a new dimension is a source change to `PlaneCaps`/`Capabilities` and to the C mirror (`ce_plane_caps`, `composition_engine.h:165-202`). No version field or open key/value form. Whether this meets "extensible" is an owner decision | read from source |

### Bullet 3: candidate plane assignment, rejection, backend-specific final validation

Detail of planning and validation: plan #476 (§6, §7).

| ID | SoW text (short) | Status | Evidence | Tag |
|---|---|---|---|---|
| 3.1 | Generate a candidate plane assignment | covered | `planner::plan_with` and `plan_into` (`planner.rs:318,333`), bounded depth-first search (`SearchLimits`, `planner.rs:194`). Layers on distinct planes 31 and 51: `docs/m1-imx95-report.md` condition 3 | observed (Linux, 2026-11-27) |
| 3.2 | Reject unsupported configurations | covered | `PlanError` (`planner.rs:131`), `RejectReasons` (`planner.rs:34-60`); 4 of 20 combinations refused with named reasons (`docs/m1-imx95-report.md` condition 4) | observed (Linux, 2026-11-27) |
| 3.3 | Backend-specific final validation | covered | `DisplayBackend::check` (`backend.rs`) called per candidate (`engine.rs:365-380`); Linux `TEST_ONLY` (`composition-drm/src/lib.rs:88`); all accepted frames passed it on the board (condition 4) | observed (Linux, 2026-11-27) |

### Bullet 4: writable -> submitted -> queued/latched/scanning -> released

Detail of buffer and sync semantics: plan #476 (§7).

| ID | SoW text (short) | Status | Evidence | Tag |
|---|---|---|---|---|
| 4.1 | State: writable | covered | `BufferState::Writable` (`presentation.rs:55`), `Engine::begin_write` (`engine.rs:221`) | read from source |
| 4.2 | State: submitted | covered | `BufferState::Submitted` (`presentation.rs:59`), set by `Presentation::submit` (`presentation.rs:517`) | read from source |
| 4.3 | State: queued | partly | No separate "queued" state. A submission pending on an output (`OutputSlot::pending`, `presentation.rs:157`) is the queued stage and its buffers show as `Submitted`. The mapping is described in the module comment (`presentation.rs:19-45`) | read from source |
| 4.4 | State: latched | partly | A latch (`Presentation::latched`, `presentation.rs:577`) moves the submission to `current` and emits `Presented`; there is no separate latched buffer state, the buffer becomes `Scanning` | read from source |
| 4.5 | State: scanning | covered | `BufferState::Scanning` (`presentation.rs:61`). Page-flip latch and release as separate records on the board; the "latch" is the page-flip event, no kernel vblank timestamp (`docs/m1-imx95-report.md` condition 5) | observed (Linux, 2026-11-27) |
| 4.6 | State: released | covered | `DisplayEvent::Released` (`presentation.rs:82`); 5998 releases in order, none while latched (`docs/m1-imx95-report.md` condition 5) | observed (Linux, 2026-11-27) |
| 4.7 | Submission is not proof of display | covered | `Engine::commit` doc (`engine.rs:402-405`), `DisplayBackend::commit` doc (`backend.rs:73-77`); `Presented` only follows `BackendEvent::Latched`. Host tests: `crates/composition-core/tests/presentation_model.rs`, `crates/composition-fake/tests/lifecycle.rs` | read from source |
| 4.8 | Submission is not proof old buffers are reusable | covered | Old buffers are released only after the next latch (`Presentation::latched`, `presentation.rs:577-615`); a replaced pending submission emits `Dropped` and releases only unused buffers (`presentation.rs:558-566`). Board: `latched + dropped = submitted` (`docs/m1-imx95-report.md` condition 5) | observed (Linux, 2026-11-27) |

### Bullet 5: desired / submitted / latched / released

| ID | SoW text (short) | Status | Evidence | Tag |
|---|---|---|---|---|
| 5.1 | Desired state kept apart | partly | The engine stores no desired frame: `Frame` is a caller-owned value passed to `validate` and `commit` (`types.rs:253`); the core only checks a `Plan` against it (`Plan::matches`, `planner.rs:270`). The desired state is the caller's | read from source |
| 5.2 | Submitted state | covered | Pending submission per output (`presentation.rs:157`), `Presentation::has_pending` (`presentation.rs:417`) | read from source |
| 5.3 | Hardware-latched state | covered | `OutputSlot::current` and `Presentation::on_screen` (`presentation.rs:424`) | read from source |
| 5.4 | Safely released state | covered | `Released` event and a buffer is writable again only after it (`presentation.rs:82`); see 4.6 | observed (Linux, 2026-11-27) |
| 5.5 | The four are distinguishable by a client | partly | In Rust through `has_pending`, `on_screen` and events. Whether the C header offers the same queries was not checked: `composition_engine.h` was read only for the limits | read from source |

### Bullet 6: fixed / high-priority layers

| ID | SoW text (short) | Status | Evidence | Tag |
|---|---|---|---|---|
| 6.1 | Caller can request fixed/high-priority layers | not covered | No priority or "must keep" field in `Layer` (`types.rs:215-232`) or `Frame`; `docs/open-issues.md` WP5-03 records "no per-layer priority" for `advise`. The nearest thing is the twoplane backend's fixed safety plane (`backends/twoplane/ce_twoplane.h:9,37`), a backend feature, not a core request. The priority-layer scenario is "Later" in `docs/sow-traceability.md` WP0 | read from source |
| 6.2 | Fail clearly if preservation is impossible | partly | A frame that cannot be placed fails with `PlanError::NoPlane` and per-plane `RejectReasons` (`planner.rs:164`), and a rejected frame changes nothing (`engine.rs:402-405`). This is generic: with no way to mark a layer, preservation of a given layer cannot be requested or reported | read from source |
| 6.3 | Safety-layer transitions on a board | out of reach of this farm | Needs an MCU board; `docs/open-issues.md` M3-03 lists it as untested; no dated observed record | inferred |

## §3.2 Platform boundary

| ID | SoW text (short) | Status | Evidence | Tag |
|---|---|---|---|---|
| P1 | Opaque registered `BufferId`/`BufferHandle` | partly | `BufferId(u32)` is opaque and registered with `BufferInfo` (`types.rs:16,152`; `engine.rs:207`). No `BufferHandle` type exists in the core; the platform's handle stays in the backend, associated by id (`backend.rs:8-10`). Whether the SoW name needs a type is an owner decision | read from source |
| P2 | Never assumes file descriptors | covered | No fd type in `crates/composition-core/src`; `backend.rs:8-10` ("Importing platform buffers ... is not part of this trait"). No dependencies (`scripts/check-core-no-deps.sh`) and `forbid(unsafe_code)` (`lib.rs:21`) | read from source |
| P3 | Never assumes physical addresses | covered | `BufferInfo` holds size, format and modifier only (`types.rs:152-160`) | read from source |
| P4 | Never assumes MCU bus addresses | covered | Same as P3; the MCU backend keeps its own address fields (`safety_pa`, `backends/twoplane/ce_twoplane.h:120`) outside the core | read from source |
| P5 | Import delegated to platform code | covered | `backend.rs:8-10`; Linux import is in `crates/composition-drm` | read from source |
| P6 | Allocation delegated | covered | The core never allocates (no heap, `limits.rs:1-4`); buffers are registered, not created | read from source |
| P7 | Mapping delegated | covered | No mapping API in the core | read from source |
| P8 | Cache maintenance delegated | partly | Nothing in the core does it, but no hook tells the platform when to clean or invalidate; `finish_write` (`engine.rs:229`) is the nearest point a platform may use. The M7 cache study `docs/imx95-m7-fb-cache.md` is a source study | read from source |
| P9 | DMA synchronisation delegated | covered | `ReadyToken` (`crates/composition-core/src/readiness.rs`) and `DisplayBackend::set_readiness` (`backend.rs`) leave the wait to the backend; plan #474 owns the detail | read from source |
| P10 | Lifetime reference counting delegated | partly | The core tracks only in-use state per registered buffer (`presentation.rs:221-233`) and refuses `unregister` of a buffer in use (`PresentError::BufferInUse`, `presentation.rs:114`); the platform's own reference count is not modelled and the only signal to drop a reference is the `Released` event | read from source |
| P11 | Access control delegated | covered | Not in the core; ownership is the lease (`crates/composition-drm/src/lib.rs:4-6`) | read from source |
| P12 | Bounded-memory mode | partly | Always on, not a selectable mode: every table is a `FixedVec` or `FixedQueue` sized by constants (`limits.rs:1-3`, `fixed.rs`), no heap. There is no bounded/unbounded switch; the SoW's "mode with explicit maxima" is met by being the only mode. The maxima are compile-time constants, not chosen by the caller at init | read from source |
| P13 | Explicit maximum: outputs | covered | `MAX_OUTPUTS = 4` (`limits.rs:7`), `CE_MAX_OUTPUTS` (`composition_engine.h:26`). A fifth output in presentation fails with `PresentError::TooManyOutputs` (`presentation.rs:492`; model test `crates/composition-core/tests/presentation_model.rs:209`); table overflow test `crates/composition-core/tests/caps_props.rs:213`. Caveat: a C backend that describes more outputs loses the excess silently (`let _ = caps.outputs.push(...)`, `crates/composition-ffi/src/lib.rs:426`) | read from source |
| P14 | Explicit maximum: layers | covered | `MAX_LAYERS = 16` (`limits.rs:14`), `CE_MAX_LAYERS`; `PlanError::TooManyLayers` (`planner.rs:135,345`); tests `crates/composition-fake/tests/malformed_frames.rs:1241`, `crates/composition-fake/tests/bcm2711_hvs5.rs:219`. The seven-layer refusal on the board was a plane limit, not this one (`docs/m1-imx95-report.md` condition 4) | read from source |
| P15 | Explicit maximum: planes | covered | `MAX_PLANES = 16` (`limits.rs:11`), static assert `<= 32` (`limits.rs:26`), `CE_MAX_PLANES`; overflow test `caps_props.rs:213`. Same silent truncation by the C backend adapter as P13 (`crates/composition-ffi/src/lib.rs:440,477`) | read from source |
| P16 | Explicit maximum: in-flight transactions | partly | No constant for it in `limits.rs`. The bound is implicit: one pending submission per output (`OutputSlot::pending: Option<Submission>`, `presentation.rs:157`), so at most `MAX_OUTPUTS` in flight. A second commit on an output fails `PresentError::Busy` (`presentation.rs:488`) or replaces the pending one when `replace_pending` is set (`caps.rs:172`, `presentation.rs:558`). The event queue (`MAX_EVENTS`, `limits.rs:24`) refuses a submit with `EventQueueFull` (`presentation.rs:505`). A depth greater than one per output is impossible and the bound is not configurable. Tests: `crates/composition-fake/tests/pending_busy.rs`, `presentation_model.rs:589` | read from source |
| P17 | Other bounded tables (not named by the SoW) | covered | `MAX_BUFFERS = 64` (`limits.rs:19`; `PresentError::BufferTableFull`, `presentation.rs:247`; test `presentation_model.rs:531`), `MAX_FORMATS`, `MAX_RESOURCE_GROUPS`, `MAX_EVENTS` | read from source |
| P18 | Limits visible to C clients | covered | `CE_MAX_*` and `CE_ENGINE_SIZE` (`composition_engine.h:26-34`); engine size assert (`crates/composition-ffi/src/lib.rs:118`); `ce_abi_check` | read from source |
| P19 | Bounded footprint measured on a target | partly | `scripts/measure-ffi-staticlib-size.sh` and `scripts/measure-ffi-staticlib-size-armv7r.sh` measure the static library on the host; `docs/ci.md` builds for `thumbv7em-none-eabihf`. No on-target memory record exists in `docs/` | read from source (host only) |
| P20 | A C ABI for C/C++/Zephyr | partly | C ABI `crates/composition-ffi/src/lib.rs` and header `crates/composition-ffi/include/composition_engine.h`; static library `crates/composition-ffi-staticlib` (`src/lib.rs:12`, `no_std`); C tests in `crates/composition-ffi-staticlib/tests/c/` and `backends/twoplane/tests/c/` run on the host; Cortex-R5 link check `scripts/check-ffi-r5f-link.sh`. No C++ client is tested and no Zephyr application links and runs it (`docs/imx95-zephyr-feasibility.md`) | read from source (host only) |
| P21 | Rust remains the implementation language | covered | All of `crates/` is Rust; C appears only in the backend `backends/twoplane/ce_twoplane.c`, tests and the header | read from source |

## Summary

78 rows: diagram D1-D14 (14), bullet 1 (14), bullet 2 (10), bullet 3 (3), bullet 4 (8), bullet 5 (5), bullet 6 (3), §3.2 P1-P21 (21).

| Status | Rows |
|---|---|
| covered | 52 |
| partly | 22 |
| not covered | 3 (D11, 2.3, 6.1) |
| out of reach of this farm | 1 (6.3) |

Hardware-backed rows are all Linux/DRM on one Verdin i.MX95 (2026-11-27 and 2026-11-28). No row has an MCU, Zephyr or AM62P observed record.

Gaps (each is host-closable, with the test that would close it, or needs an owner decision):

| Gap | Rows | Kind |
|---|---|---|
| Bounded mode is always on; the in-flight maximum is implicit (one per output), with no named constant and not configurable | P12, P16 | needs owner decision (add a constant, or accept the implicit bound as the SoW's maximum). Host-closable part: `crates/composition-fake/tests/sow3_limits.rs` (item test-limits of plan #483) pins the maxima and the one-pending-per-output bound |
| A C backend describing more than `MAX_OUTPUTS`, `MAX_PLANES` or `MAX_FORMATS` entries is truncated silently | P13, P15 | needs owner decision (error or truncate; `crates/composition-ffi/src/lib.rs` is not edited by plan #483). Host-closable: a characterising test in a new file under `crates/composition-ffi/tests/` |
| No `BufferHandle` type, only `BufferId` | P1 | needs owner decision (naming, API shape) |
| No alignment limits in the capability model | 2.3 | needs owner decision (new `PlaneCaps` field and C mirror) |
| Scaled-source limit, bandwidth, commit behaviour, "extensible" | 2.2, 2.7, 2.9, 2.10 | needs owner decision |
| No separate queued and latched buffer states | 4.3, 4.4 | needs owner decision (the pending/scanning mapping may be accepted) |
| No desired-state store, C-side state queries unchecked | 5.1, 5.5 | needs owner decision (5.1); 5.5 host-closable by reading `composition_engine.h` and a C test |
| No fixed/high-priority layer request | 6.1, 6.2 | needs owner decision (API shape) |
| No cache-maintenance or refcount hook to the platform | P8, P10 | needs owner decision |
| Plan rejected after a capability change, event ordering, buffer metadata immutability | 3.x, 4.x, P1 (cross-cutting with §3.3) | host-closable by items `test-plan-invalidation`, `test-event-order`, `test-buffer-metadata` of plan #483; existing evidence `crates/composition-fake/tests/engine.rs:462,489` and `crates/composition-fake/tests/lifecycle.rs:433` |
| i.MX95 DPU / Zephyr backend; MCU hardware runs; on-target footprint | D11, D12, D13, D14, 6.3, P19, P20 | out of reach of this farm or open under M2/M3; not host-closable |
| Producers (Slint, Qt, video, camera) | D1 | outside the core; not host-closable here |

## Proposed edits

To be filled by the summary item of plan #483.
