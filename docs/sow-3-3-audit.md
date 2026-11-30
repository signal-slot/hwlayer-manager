# SoW §3.3 backend-contract audit

Written 2026-11-29 from the repository at the integration tip (`df5cedb`); evidence refreshed 2026-11-30 at `35b7b40` from the merged `sow3_*` host tests (section "Evidence from merged host tests", below). Every test result there is *host, read from source*: I opened each test file, I did not run it in this item, and none is milestone or hardware evidence. It audits SoW §3.3 "Backend contract (illustrative, not final API)" (`SoW.md` lines 108-133): the illustrative `Layer`, `Frame` and `DisplayBackend` (Part A) and the closing paragraph's eight things the final API must additionally define (Part B).

Not audited here: §3.1 and §3.2 (the other audit item of plan #483, `docs/sow-3-audit.md`), the fence and sync detail of item (3) (reworked by plan #474 in `docs/sync-fences.md`) and §7 (plan #476). Rows that depend on them say so.

## Method and evidence rules

- Status is exactly one of: **covered**, **partly**, **not covered**, **out of reach of this farm**.
- Tag: **observed** (a dated record on hardware already in `docs/`), **read from source** (I read the code or header and cite file:line), **inferred** (reasoned from the code, not run and not seen on a board). A test row is a host result: it is tagged *read from source* (I read the test, I did not run it in this item) and **never counts as milestone evidence**. Host, CI and vkms results are not hardware evidence.
- Only hardware claim used: `docs/m1-imx95/lease-run.md` lines 47-48 (2026-11-27) and `docs/m1-imx95-report.md` Condition 5/Errors (2026-11-27): "Kernel-lease revocation: `DeviceLost` once, buffers released once" on the i.MX95 Linux DRM route. Nothing else in this file is a hardware claim.
- Paths are relative to the repository root. `composition-drm` and `composition-ffi` sources were read, not edited.

## Part A: the illustrative contract against the real API

The SoW marks the code as "illustrative, not final API", so a difference is a finding only where it loses something the SoW text asks for; each row says which.

### A.1 `Layer`

| SoW field | Actual | Difference | Tag |
|---|---|---|---|
| `buffer: BufferId` | `Layer::buffer: BufferId`, `crates/composition-core/src/types.rs:217`; `BufferId(pub u32)` `:16` | Same. Opaque, never interpreted (doc `:11-14`). | read from source |
| `source: Rect` | `Layer::source: Rect` `:219`; `Rect` has `i32` origin, `u32` size `:40-49` | Same. Source is in buffer pixels, whole pixels only (no fractional source). | read from source |
| `destination: Rect` | `Layer::destination` `:221` | Same. | read from source |
| `z_order: i32` | `Layer::z_order` `:224`, equal values stack in frame order (doc `:222-223`) | Same, with a documented tie-break. | read from source |
| `alpha: u16` | `Layer::alpha: u16` `:226`, `ALPHA_OPAQUE = 0xFFFF` `:211` | Same type. Constant plane alpha. | read from source |
| `transform: Transform` | `Layer::transform` `:230`; `Transform` has Normal, Rotate90/180/270, FlipH, FlipV `:163-177` | Same type; the SoW does not list the variants. | read from source |
| (none) | `Layer::blend: BlendMode` `:228`; `BlendMode` Opaque / Premultiplied / Coverage `:193-201` | **Extra field.** Needed so pixel-alpha handling is part of the validated frame (the fingerprint includes it, `planner.rs:296`). Not a loss. | read from source |
| (none) | `Layer::new` `:236` | Convenience constructor; defaults alpha opaque, `Normal`. | read from source |

### A.2 `Frame`

| SoW field | Actual | Difference | Tag |
|---|---|---|---|
| `output: OutputId` | `Frame::output` `types.rs:255`; `OutputId(pub u32)` `:5` | Same. | read from source |
| `layers: &'a [Layer]` | `Frame::layers` `:257`, `#[derive(Clone, Copy)]` `:252` | Same. Length bound `MAX_LAYERS = 16` (`limits.rs:13`), checked by the planner. A frame with no layers blanks the output (doc `:249-251`). | read from source |

### A.3 `DisplayBackend`

The real split is: the **engine** (`Engine`, `crates/composition-core/src/engine.rs`) owns `validate`, `commit` and `poll_event` toward the client; the **backend trait** (`backend.rs`) is the narrower contract the engine drives. The SoW's single trait is two layers in the code.

| SoW method | Actual | Difference | Tag |
|---|---|---|---|
| `fn capabilities(&self) -> Capabilities` | `DisplayBackend::capabilities(&mut self, caps: &mut Capabilities)` `backend.rs:60`; client reads `Engine::capabilities(&self) -> &Capabilities` `engine.rs:156` | Out-parameter and `&mut self`, so the ~9 KiB `Capabilities` is written in place and not returned by value (doc `backend.rs:57-59`; an MCU stack is a few KiB). The engine caches the result (`refresh_capabilities`, `engine.rs:678`). | read from source |
| `fn validate(&mut self, &Frame) -> Result<Plan, Error>` | `Engine::validate(&mut self, &Frame) -> Result<Plan, Error>` `engine.rs:332`; the planner is `planner::plan_into`/`plan_with` (`planner.rs:302-374`); the backend contributes `DisplayBackend::check(&mut self, &Frame, &Plan) -> Result<(), BackendError>` `backend.rs:66` | **Planning is in the core, not the backend.** The backend only vetoes a candidate assignment (`TEST_ONLY` on Linux); `BackendError::Rejected` makes the planner try the next candidate (`engine.rs:371-373`). Error type is `engine::Error` (`:18`: Plan, Present, Backend, StalePlan, PlanMismatch). This is a deliberate, documented difference: `docs/architecture.md`. | read from source |
| `fn commit(&mut self, plan: &Plan) -> Result<SubmissionId, Error>` | `Engine::commit(&mut self, frame: &Frame, plan: &Plan) -> Result<SubmissionId, Error>` `engine.rs:411`; `DisplayBackend::commit(&mut self, submission: SubmissionId, frame, plan) -> Result<(), BackendError>` `backend.rs:83-88` | Takes the **frame as well as the plan** (the plan alone cannot say which buffers; `Plan::matches` `planner.rs:270` rejects a different frame with `Error::PlanMismatch`). The **engine allocates the `SubmissionId`** and passes it to the backend; the backend does not return one. Success means accepted by hardware, not on screen (`backend.rs:68-72`). Also `Engine::present` `engine.rs:530` = validate + commit. | read from source |
| `fn poll_event(&mut self) -> Option<DisplayEvent>` | `Engine::poll_event(&mut self) -> Result<Option<DisplayEvent>, Error>` `engine.rs:548`; `DisplayBackend::poll_event(&mut self) -> Option<BackendEvent>` `backend.rs:91` | Two event types. `BackendEvent` (`backend.rs:33`: Latched, DeviceLost, CapabilitiesChanged) is what hardware reports; `DisplayEvent` (`presentation.rs:66`: Presented, Dropped, Released, DeviceLost, CapabilitiesChanged, LatchTimeout) is what the client sees, derived by the engine's bookkeeping. The engine variant returns `Err` for an inconsistent backend report (`PresentError::UnexpectedLatch`, `presentation.rs:127`). | read from source |
| (none) | `waits_for_readiness`, `set_readiness`, `clear_readiness`, `readiness_failed` `backend.rs:106-150` | Extra, default-implemented methods for item (3). | read from source |
| (none) | `Engine::register_buffer`, `unregister_buffer`, `begin_write`, `finish_write`, `finish_write_pending`, `set_latch_timeout`, `set_readiness_timeout`, `advance_time` `engine.rs:207-229, 168-202` | Extra client-side surface the SoW paragraph says the final API must add (Part B). | read from source |

**C ABI.** The header `crates/composition-ffi/include/composition_engine.h` exposes `ce_backend_ops` with exactly `capabilities`, `check`, `commit`, `poll_event` (`:231-251`), the four mandatory trait methods. `waits_for_readiness` and the readiness hooks are **not** in `ce_backend_ops`, so a C backend always takes the default (`false`: pending-readiness frames are refused). The client side has `ce_present` (`:328`), no separate validate or commit call, so a `Plan` never crosses the C ABI (`Error::StalePlan | PlanMismatch` map to `CE_ERR_INVALID_ARGUMENT` and "cannot occur", `crates/composition-ffi/src/lib.rs:696-697`).

**Verdict on Part A:** every SoW field and method has a counterpart; the differences are additions or a documented shift of planning into the core. The one SoW signature that cannot be mapped one-to-one is `commit(&Plan)` (needs the frame too). Nothing in Part A is a gap against the SoW's text. Whether the final API should keep the frame parameter is an owner decision only if the owner wants the SoW signature literally.

## Part B: the eight things the final API must additionally define

Columns: SoW text, defined by, C ABI, tests (host, not milestone evidence), backends, status, tag. Sub-rows where an item splits.

### (1) Buffer registration / import

SoW: "buffer registration/import".

| Sub-row | Defined by | C ABI | Tests (host) | Backends | Status | Tag |
|---|---|---|---|---|---|---|
| 1a. Registration of an opaque id with metadata | `Engine::register_buffer(BufferId, BufferInfo) -> Result<(), Error>` `engine.rs:207` → `Presentation::register` `presentation.rs:237` (`DuplicateBuffer`, `BufferTableFull` at `MAX_BUFFERS = 64`, `limits.rs:17`); `Engine::unregister_buffer` `engine.rs:212` / `Presentation::unregister` `presentation.rs:251` (`BufferInUse` while submitted or scanning) | `ce_register_buffer` (header `:313`, impl `lib.rs:795`), `ce_unregister_buffer` (`:315`, `lib.rs:820`) | `crates/composition-fake/tests/lifecycle.rs`, `engine.rs`, `event_order.rs` register buffers in every scenario; unit tests in `presentation.rs:746+`; `crates/composition-ffi/tests/null_args.rs`, `random_sequences.rs`; C: `crates/composition-ffi-staticlib/tests/c/smoke.c` | all (the lifecycle is engine-side, backend-independent) | covered | read from source |
| 1b. Import of platform buffers (dma-buf fd, physical address) | **Deliberately outside the core**: `backend.rs:7-9` ("each backend offers its own import function and associates the result with a `BufferId`"), consistent with SoW §3.2. Backend-side: `composition-drm` imports dma-buf and associates ids (see `crates/composition-drm/src/lib.rs`, import path read only); two-plane backend takes `ce_twoplane_buf` with `pa` (`backends/twoplane/ce_twoplane.h`) | none for import; the C client calls the backend's own function. Unknown buffer on commit: `CE_ERR_BACKEND_UNKNOWN_BUFFER` (`lib.rs:86`, header `:225-229`) | `BackendError::UnknownBuffer` is in the enum `backend.rs:24`; no test in `crates/composition-fake/tests` forces a backend `UnknownBuffer` (fake has no import) | `composition-drm` imports on Linux (observed on the i.MX95 board, 2026-11-27, external-producer runs with DMA-BUF: `docs/m1-imx95-report.md` Condition 5); two-plane backend: host tests only (`backends/twoplane/tests/`); Zephyr/M7 import (M7 buffers): `docs/imx95-m7-backend-contract.md`, nothing observed | partly | Linux DRM import: **observed** (2026-11-27, report cited); core contract: read from source; MCU import: inferred |

Gap: no trait method, so the *shape* of an import API is per backend by design; the SoW says the "final API must define" it. That the answer is "outside the trait" is recorded, not decided. **Needs owner decision** if the owner wants a common import trait; otherwise the doc comment at `backend.rs:7-9` is the definition.

### (2) Immutable buffer metadata

SoW: "immutable buffer metadata".

| Sub-row | Defined by | C ABI | Tests (host) | Status | Tag |
|---|---|---|---|---|---|
| 2a. Metadata type | `BufferInfo { size, format, modifier }` `types.rs:152-159` (doc "Immutable metadata of a registered buffer", `:150`); `Copy`, fields are plain data | `ce_buffer_info` (header `:119-124`) | as 1a | covered | read from source |
| 2b. Immutability after registration | `Entry.info` is set once in `register` (`presentation.rs:237-247`) and only read by `BufferLookup::buffer_info` (`presentation.rs:741`). **No setter exists**; the only way to change metadata is `unregister_buffer` then `register_buffer` with the same id | `ce_register_buffer` only | now pinned: `crates/composition-fake/tests/sow3_buffer_metadata.rs:97` (duplicate id refused, original metadata kept), `:129` (no change while submitted or scanning out), `:170` (unregister of an in-flight buffer refused, not deferred); C ABI `crates/composition-ffi/tests/sow3_buffer_registration.rs:410,423,449` | covered | host, read from source (absence of a mutator also read in `presentation.rs`). Caveat: the ABI cannot read metadata back, so through C it is shown only indirectly |
| 2c. A `Plan` is not tied to the metadata it was made from | `Plan` stores output, assignments, a fingerprint and the generation only (`planner.rs:234-239`). The fingerprint covers buffer **id**, rects, z, alpha, blend, transform (`:289-296`) and **not** `BufferInfo`. `unregister_buffer` + `register_buffer` of the same id with a different format after `validate` leaves `plan.generation` unchanged (no bump, `engine.rs:212-218`) and `commit` (`:411-`) re-checks buffer *state* (`check_submit_with`) but not format or size | none: `ce_present` replans every call | none (a test would show the plan committing against new metadata, or being refused) | not covered | inferred (read the code path; not run) |

2c is the one place the SoW's "invalidated when backend resources ... change" (item 8) meets item 2: a re-registered buffer is a changed resource the plan does not notice. Host-closable as a test of the current behaviour (`crates/composition-fake/tests/sow3_buffer_metadata.rs`, naming per plan #483 item `test-buffer-metadata`); whether the *right* behaviour is to refuse the commit (bump generation on unregister, or add metadata to the fingerprint) is an **owner decision** (API/semantics).

### (3) Input readiness synchronization

SoW: "input readiness synchronization". Fence and sync detail is plan #474's (`docs/sync-fences.md`); §7 is plan #476's. This row only maps the contract.

| Sub-row | Defined by | C ABI | Tests (host) | Backends | Status | Tag |
|---|---|---|---|---|---|---|
| 3a. Engine-side readiness state | `ReadyToken(pub u64)` `readiness.rs:41`, `ReadinessState` `:45`; `Engine::finish_write_pending(buffer, token)` `engine.rs:242`, `readiness` `:257`, `readiness_signalled` `:269`, `readiness_failed` `:295`; refusal `PresentError::BufferNotReady` `presentation.rs:114` | **not exposed**: no `ce_finish_write_pending`, `ce_readiness_*` in the header; only `ce_finish_write` (`:315-320` region) | `crates/composition-fake/tests/readiness.rs` (e.g. `readiness_pending_refuses_submit_on_a_non_waiting_backend` `:111`, `readiness_signalled_allows_submit` `:130`, `readiness_never_releases_twice` `:342`) | engine-side | covered for Rust clients; not exposed to C | read from source |
| 3b. Backend waits for the token | `DisplayBackend::waits_for_readiness` `backend.rs:106`, `set_readiness` `:123`, `clear_readiness` `:134`, `readiness_failed` `:148`; the engine gives tokens before check and before each commit (`engine.rs` `give_readiness` `engine.rs:522`, called `:359`, `:460`) | **not exposed**: `ce_backend_ops` lacks the hooks (`:231-251`), so `CBackend` is a non-waiting backend | `readiness.rs:145` (`readiness_waiting_backend_receives_the_token_and_latches_after_signal`), `:205`, `:246` | `composition-fake` implements all four (`crates/composition-fake/src/lib.rs:329-355`); `composition-drm` implements none (default `false`): `DisplayBackend for DrmBackend` `crates/composition-drm/src/lib.rs:1289-` has no readiness methods; fences there are plan #474's subject | partly | read from source |
| 3c. Hardware observation of waiting | none in `docs/` | | | | out of reach of this farm | n/a (no observed record; the Linux fence route is plan #474, vkms is not milestone evidence) |

### (4) Timeout / cancellation

SoW: "timeout/cancellation".

| Sub-row | Defined by | C ABI | Tests (host) | Backends | Status | Tag |
|---|---|---|---|---|---|---|
| 4a. Readiness timeout | `Engine::set_readiness_timeout(Option<u64>)` `engine.rs:202`; expiry in `advance_time` `engine.rs:177-196` → `fail_readiness(token, true)` → `ReadinessState::TimedOut` (`readiness.rs:50`); off by default | **not exposed** (no `ce_set_readiness_timeout`) | `readiness.rs:246` (waiting backend), `:279` (non-waiting), `:293` (off by default) | engine-side; fake `readiness_failed` `composition-fake/src/lib.rs:355` | covered for Rust; absent in C | read from source |
| 4b. Latch timeout | `Engine::set_latch_timeout` `engine.rs:168`; `advance_time` → `report_overdue`; `DisplayEvent::LatchTimeout` `presentation.rs:90-96` ("reported once; nothing else changes", recovery is the client's) | `ce_set_latch_timeout` (header `:343`, `lib.rs:999`), `ce_advance_time` (`:344`, `lib.rs:1016`), `CE_EVENT_LATCH_TIMEOUT` (`:272`) | `crates/composition-fake/tests/engine.rs:642` (`missing_vsync_is_reported_as_a_latch_timeout`); C: `smoke.c:241`, `event_order.c:342` | `composition-drm` has its own deadline (`next_latch_deadline`, `crates/composition-drm/src/lib.rs:972-`); the **observed** rotate runs recorded "latch timeouts 0" (`docs/m1-imx95-report.md`, Condition 7 "Frame loss", 2026-11-27), i.e. the timeout never fired on hardware. Whether it fires correctly on hardware is not observed. | covered | host behaviour: read from source; hardware firing: not observed |
| 4c. Cancellation of a pending submission | **No cancel API.** What exists: a pending submission is *replaced* by a newer commit on backends with `replace_pending` (`caps.replace_pending`, `engine.rs:440`), reported `Dropped` (`DisplayEvent::Dropped` `presentation.rs:75`; backend contract `backend.rs:74-82`); a pending one with a failed readiness token is dropped (`backend.rs:138-149`); a device loss drops all (`engine.rs:665`). `unregister_buffer` of an in-use buffer is refused (`BufferInUse`). A client cannot say "forget submission N" | none | replace: `crates/composition-fake/tests/engine.rs:246`, `pending_busy.rs:227`; readiness-drop: `readiness.rs:205`; busy: `pending_busy.rs:147,186` | fake and DRM implement replace per `replace_pending` | partly | read from source |

4c is an API-shape question (explicit cancel vs replace-only), **needs owner decision**. Host-closable beside it: a test that the deadline survives replacement or that `LatchTimeout` is not reported twice across a replacement (`crates/composition-fake/tests/sow3_timeout_cancel.rs`, plan #483 item `test-timeout-cancel`).

### (5) Event ordering

SoW: "event ordering".

| Sub-row | Defined by | C ABI | Tests (host) | Backends | Status | Tag |
|---|---|---|---|---|---|---|
| 5a. Order of Presented / Dropped / Released | `backend.rs:74-82` (a replaced pending submission is never reported latched, except a latch that really happened first; that latch is queued by the time `commit` returns; the engine records it before the new one); `presentation.rs:1-8` (Presented and Released are separate); `Engine::poll_event` `engine.rs:548` drains the display queue first, then the unexpected-latch list, then the backend | `ce_poll_event` (header `:336`, `lib.rs:951`), `ce_event` kinds `:262-272` | `crates/composition-fake/tests/event_order.rs` (randomised `:1050`, `:1175`, `:1229`, `:1264`, `:1307`, `:1343`), `engine.rs:278-397`, `lifecycle.rs:199`; C: `crates/composition-ffi-staticlib/tests/event_order.c`, `tests/event_order.rs`; `crates/composition-ffi/tests/events.rs` | fake; DRM: **observed** on i.MX95 2026-11-27: `rotate` 3000 frames, "order violations 0, 5998 releases" and "no buffer was released while latched" (`docs/m1-imx95-report.md` Condition 5); two-plane: `backends/twoplane/tests/latch_props.rs`, `release_props.rs` (host) | covered | Linux DRM single output: **observed** (2026-11-27); other backends and MCU: read from source |
| 5b. Event queue bound | `MAX_EVENTS = MAX_OUTPUTS * (2 * MAX_LAYERS + 1) + 16` `limits.rs:24`; `PresentError::EventQueueFull` `presentation.rs:126`; `collect_backend_events` stops while room ≤ `MAX_LAYERS + 1` `engine.rs:573` so none is taken and lost | `CE_ERR_EVENT_QUEUE_FULL` (`lib.rs:76`, header) | `event_order.rs:1175` (`a_flood_of_events_is_neither_lost_nor_reordered`) | engine-side | covered | read from source |
| 5c. Order across outputs | per-output slots (`OutputSlot`, `presentation.rs:155`) share one FIFO queue; the contract (events of one output in submission order; outputs may interleave) is now stated and pinned by a deterministic test | none | `crates/composition-fake/tests/sow3_event_order.rs:137` (several outputs, interleaved commits), `:197` (submitted is not released), `:253` (loss: one terminal event per submission and buffer, `DeviceLost` last); earlier `event_order.rs:1343` | fake only | covered (fake and engine queue) | host, read from source |

### (6) Device loss

SoW: "device loss".

| Sub-row | Defined by | C ABI | Tests (host) | Backends | Status | Tag |
|---|---|---|---|---|---|---|
| 6a. Report | `BackendEvent::DeviceLost` `backend.rs:43`, `BackendError::DeviceLost` `:26`, `DisplayEvent::DeviceLost` `presentation.rs:83` | `CE_EVENT_DEVICE_LOST` (`:265`), `CE_ERR_DEVICE_LOST` (`lib.rs:82`), `CE_BACKEND_DEVICE_LOST` | `crates/composition-fake/tests/lifecycle.rs:331,376,397,415,584`, `engine.rs:517`, `event_order.rs:1133`; `crates/composition-ffi/tests/advise.rs:218,834`; C `event_order.c:581,620,644` | DRM: `mark_lost` queues it `crates/composition-drm/src/lib.rs:960-969`; **observed** on the i.MX95 board 2026-11-27: kernel-lease revoke gives "`DeviceLost` once, buffers 3,6 released" (`docs/m1-imx95/lease-run.md:47-48`, `docs/m1-imx95-report.md` Errors); two-plane C backend: `CE_BACKEND_DEVICE_LOST` is never produced by `backends/twoplane/ce_twoplane.c` (grep) | covered | Linux DRM lease loss: **observed** (2026-11-27); MCU: read from source |
| 6b. Effect on engine state | `Engine::device_lost` `engine.rs:665`: `Presentation::reset`, refresh caps, bump generation, push `DeviceLost`; every pending submission dropped and every buffer released (`presentation.rs:75-83`); later commits fail `DeviceLost` (`engine.rs:444`) | `ce_present` returns `CE_ERR_DEVICE_LOST` | `lifecycle.rs:331`, `:415` (loss between validate and commit), `:584` (repeated loss and recovery leaks nothing), `engine.rs:517` | fake `lose_device`/`restore` (`composition-fake/src/lib.rs:196-203`); DRM: lease revoke observed as above | covered | read from source; revoke observed |
| 6c. Recovery | `CapabilitiesChanged` after the backend recovers (`restore`); plans from before are stale | `CE_EVENT_CAPABILITIES_CHANGED` | `lifecycle.rs:507,560` | fake only; the DRM backend never re-acquires (no `CapabilitiesChanged` is produced anywhere in `crates/composition-drm/src`, grep) | partly | read from source |

### (7) Reconfiguration

SoW: "reconfiguration".

| Sub-row | Defined by | C ABI | Tests (host) | Backends | Status | Tag |
|---|---|---|---|---|---|---|
| 7a. Backend announces a changed output/plane set (mode, size, refresh, planes) | `BackendEvent::CapabilitiesChanged` `backend.rs:45` → `refresh_capabilities` `engine.rs:678` (clear, re-describe, `generation += 1`) → `DisplayEvent::CapabilitiesChanged` | `CE_EVENT_CAPABILITIES_CHANGED` (`:266`); `ce_backend_ops.capabilities` is re-called | `lifecycle.rs:433` (refresh and size change: replan), `:478` (pending frame stays pending), `:491` (a plane lost makes the old frame unplannable); `engine.rs:494`; `event_order.rs:1390,1432` | fake `set_capabilities`; **DRM and two-plane never emit it** (grep), so no real backend reconfigures at run time | partly | read from source |
| 7b. Client-initiated reconfiguration (set mode, change the output set) | **missing**: `Engine` has no `set_mode`/`reconfigure`; `DisplayBackend` has no such method. `Engine::probe` `engine.rs:141` re-reads capabilities (and stales plans, `engine.rs` test at `tests/engine.rs:469`) | none (header has no reconfigure call; two-plane has `reinit`-style tests only: `backends/twoplane/tests/reinit.rs`) | `tests/engine.rs:469` | none | not covered | read from source |
| 7c. Hardware | no dated observed record of a run-time mode change or `CapabilitiesChanged` on a board in `docs/` | | | | out of reach of this farm | n/a |

7b is an API-shape gap: **needs owner decision** (does the core drive reconfiguration, or only observe it?).

### (8) Plan bound to the validated output configuration and invalidated on change

SoW: "`Plan` must bind resource assignment to the validated output configuration and be invalidated when backend resources or capabilities change."

| Sub-row | Defined by | C ABI | Tests (host) | Status | Tag |
|---|---|---|---|---|---|
| 8a. Plan carries a resource assignment | `Plan { output, assignments, fingerprint, generation }` `planner.rs:234-239`; `Assignment` `:212` (layer, plane, plane_index, zpos, source, destination) | none: `ce_present` plans and commits in one call, `Plan` is not exposed (see Part A) | `crates/composition-core/tests/*.rs`, `crates/composition-fake/tests/planner.rs` | covered (Rust) | read from source |
| 8b. Bound to the frame | `Plan::matches` `planner.rs:270`: output equal and FNV fingerprint of output, layer count and per layer buffer, rects, z, alpha, blend, transform (`:275-299`); commit checks it `engine.rs:429`; `Error::PlanMismatch` `:28` | n/a | `crates/composition-fake/tests/engine.rs:440` (`plan_is_bound_to_its_frame_and_to_the_capabilities`), `malformed_frames.rs` | covered | read from source |
| 8c. Generation counter | `Engine::generation: u32` `engine.rs:56`, stamped on a plan in `plan_frame` (`:398`), compared at commit twice: before the backend events are collected (`:426`) and after (`:449`, catches a change queued in the backend). Bumped **only** by `refresh_capabilities` (`:678`, `wrapping_add(1)`), which runs on `BackendEvent::CapabilitiesChanged` (`:587`), on `device_lost` (`:665-670`), on `Engine::probe` (`:141`) | n/a | `engine.rs:440,469`; `event_order.rs:1390` (a queued capability change stales the plan), `:1432`; `lifecycle.rs:433` | covered for capabilities and device loss | read from source |
| 8d. Bound to the "validated output configuration (mode)" | `Plan` has no mode or output-size field; the mode lives in `Capabilities.outputs[].size/refresh_mhz` (`caps.rs`), so a mode change is only seen **through** a `CapabilitiesChanged` bump. Indirect binding: complete if the backend always reports a mode change as `CapabilitiesChanged`; the DRM backend never does (7a) | n/a | `lifecycle.rs:433` (fake emits it) | partly | inferred |
| 8e. Invalidated by resource change | Buffer registration, unregistration and re-registration do **not** bump the generation (`engine.rs:207-218` touch only `presentation`). Unregister after validate: commit fails with `UnknownBuffer` through `check_submit_with` (a different path, not `StalePlan`). Re-register with different `BufferInfo`: no failure (see 2c). Plane/output resources change only through capabilities, covered in 8c. A backend-internal resource loss that does not emit an event is not seen | n/a | none for unregister-after-validate; `lifecycle.rs:491` covers plane loss | partly | inferred |
| 8f. Wrap-around | `wrapping_add` on `u32`; a plan held across 2^32 capability changes would match again. Practically unreachable; recorded for completeness | n/a | none | partly | inferred |

The plan #483 item `test-plan-invalidation` adds the missing angle for 8e as host tests; it is not present at `df5cedb`. The *policy* (should a buffer change bump the generation) is an **owner decision**.

## Summary

Counts: **Part A**: 17 rows (8 Layer, 2 Frame, 7 DisplayBackend), all mapped; differences are additions or the documented shift of planning into the core, none a gap. **Part B**: 26 sub-rows: **covered 14** (2b and 5c moved from partly by the merged tests), **partly 8**, **not covered 2** (2c, 7b), **out of reach of this farm 2** (3c, 7c).
The item-level status is the weakest sub-row, so all eight items are **partly** (none is fully covered): the core engine behaviour of (5) and (6) is covered, with 5c and 6c partly. The C ABI exposes (1), (2), (4b), (5) and (6) but not the readiness parts of (3) and (4a) nor any Plan.

Hardware-observed (the only ones): Linux DRM device loss by lease revoke, once, buffers released once (6a, 2026-11-27); in-order release over 3000 rotate frames on one output (5a, 2026-11-27); dma-buf import by external producers (1b, 2026-11-27). Everything else is host evidence only.

### Gaps

| Gap | Where | Closure |
|---|---|---|
| Metadata immutability not pinned by a test | 2b | **closed** by `sow3_buffer_metadata.rs` and the ffi `sow3_buffer_registration.rs` (host) |
| Plan survives unregister and re-register with other `BufferInfo` | 2c, 8e | test of current behaviour is **host-closable** (`sow3_plan_invalidation.rs`, plan #483 `test-plan-invalidation`); changing the behaviour **needs owner decision** (bump the generation, or fingerprint `BufferInfo`) |
| Cross-output and across-loss event order not stated as a contract | 5c | **closed** by `sow3_event_order.rs` (host, fake) |
| Latch deadline across replacement, double timeout report | 4b/4c | **closed** by `sow3_timeout_cancel.rs` (host) |
| No explicit cancel of a pending submission | 4c | **needs owner decision** (API shape) |
| No client-initiated reconfiguration | 7b | **needs owner decision** (API shape) |
| No common buffer-import trait | 1b | **needs owner decision** (API shape; today per backend by design) |
| `Plan` has no explicit mode/configuration field | 8d | **needs owner decision** |
| Readiness token, readiness timeout and the backend readiness hooks are not in the C ABI | 3a, 3b, 4a | **needs owner decision** (header change; belongs with plan #474) |
| DRM and two-plane backends never emit `CapabilitiesChanged`; two-plane never emits `DeviceLost` | 6c, 7a | **needs owner decision** (backend scope; `composition-drm` is changed by other plans) |
| No hardware record for readiness waiting, run-time reconfiguration or a latch timeout firing | 3c, 7c, 4b | out of reach of this farm (needs board time; none leased here) |

## Evidence from merged host tests

All rows: **host, read from source**; none is milestone or hardware evidence. Paths relative to `crates/`; line numbers are the `#[test]` function lines at `35b7b40`. "Ignored" means an `#[ignore = "gap: ..."]` test that records a gap and does not run.

| Item | Test file | What it pins | Effect on this audit |
|---|---|---|---|
| (1) registration / import | `composition-fake/tests/sow3_buffer_metadata.rs:97,217,292`; `composition-ffi/tests/sow3_buffer_registration.rs:391,410,449,461,476,489,513` | duplicate id refused; unknown and unregistered ids refused at validate / present; 65th buffer gets `CE_ERR_BUFFER_TABLE_FULL`; ids carry no address meaning; null arguments refused | 1a stays covered, now with C ABI tests; 1b stays partly (no import in the core) |
| (2) immutable metadata | same two files, `:129,:170,:246` and ffi `:423` | no metadata change while in flight; unregister of an in-flight buffer refused; source rect checked against the registered size | 2b covered. 2c unchanged: re-register with other `BufferInfo` after validate is not tested anywhere (`sow3_plan_binding.rs` header says so) |
| (3) readiness sync | `composition-fake/tests/sow3_readiness_sync.rs:143,158,176,201` | unready input not latched and the previous frame stays; a signal after commit lets the latch go ahead; two layers latch on the last token; readiness on one output does not block another | 3a, 3b unchanged (partly; not in C). Form of readiness: see owner decision 2 |
| (4) timeout / cancellation | `composition-fake/tests/sow3_timeout_cancel.rs:116-295` (readiness timeout at the limit, counted from the write finish, zero, disabled, near `u64::MAX`; latch timeout once, not for an in-time latch; shared token; replaced waiting frame; late signal after timeout); `composition-ffi/tests/sow3_timeout.rs:387,408,422,437,457,473`; ignored `:489` (no readiness timeout in the ABI), `:494` (no cancel in the ABI) | 4a and 4b boundary behaviour; time going backwards is accepted with zero elapsed (current behaviour) | 4a covered for Rust, absent in C; 4b covered; 4c stays partly |
| (5) event ordering | `composition-fake/tests/sow3_event_order.rs:137,197,253` | per-output submission order, released only after the replacing `Presented`, one terminal event per submission on loss | 5c moves to covered (fake) |
| (6) device loss | `composition-fake/tests/sow3_device_loss.rs:127-351` (header names the file `sow3_device_loss`, not `_api`); `composition-ffi/tests/sow3_stale_plan.rs:464,486,508` | every engine call after loss fails cleanly or works; buffers reusable; nothing pending or on screen; repeated loss; `probe()` alone does not recover but the backend `restore` does; old plans stay stale after recovery; loss before and during `ce_present` through the ABI | 6a, 6b covered; 6c partly (fake only). Owner-decision gaps listed in the file header (see below) |
| (7) reconfiguration | `composition-fake/tests/sow3_reconfiguration.rs:104,169,198,248,283,313,351,374` | removed output rejects frames, the other stays usable; a submission pending on a removed output is **not** dropped by the engine; added output usable and old plans stale; plane removed seen by validation; mode change seen; `probe()` before the event; a `CapabilitiesChanged` with no change still stales plans | 7a partly (fake only); 7b not covered |
| (8) plan binding / invalidation | `composition-fake/tests/sow3_plan_invalidation.rs:97,123,160,200`; `sow3_plan_binding.rs:168-218,251,275,289,316,339`; `composition-ffi/tests/sow3_stale_plan.rs:405,435` | stale after loss and recovery, after a plane or format disappears; bound to output, layer count and geometry; plan of another buffer or attributes refused; unregister after validate does not commit; same plan twice judged by buffer state; a refused commit leaves state alone; C: stale plan refused, then revalidation commits | 8b, 8c covered; 8e stays partly (re-register untested). Two ignored gap tests, see owner decisions 4 and 5 |
| contract shape (Part A) | `composition-core/tests/sow3_contract_shape.rs:1-45` (table), generic driver over the real `DisplayBackend` | SoW sketch mapped to the real trait; drift fails to compile | Part A confirmed; three decisions at its head: owner decision 9 |
| DRM on recorded profiles | `composition-drm/tests/sow3_drm_contract.rs:82,108,125,131,139,159` | from a recorded RK3588 probe (2026-11-27, observed then; the test itself is host): capabilities loader output and the core planner accept a supported frame and reject an unlisted format, unsupported scaling, out-of-range zpos; validation has no side effects | no row changes. `DrmBackend` cannot be built without a DRM fd, so its own `capabilities()`, commit, events and loss are not run: owner decision 8 |

## Proposed edits

Not applied: `docs/sow-traceability.md` and `docs/open-issues.md` are being changed by other plans (#474, #461, #465, #455, #470). Plans #481 (§2), #482 (§4, §10), #476 (§6, §7) and #477 (§11, §13) own their sections; rows below that touch them say so.

### (a) Edits to `docs/sow-traceability.md`

1. In the "Initial API proposal" row (WP0, cites `SoW.md` §3.3, line 29): add `docs/sow-3-3-audit.md` and the host tests `crates/composition-core/tests/sow3_contract_shape.rs`, `crates/composition-fake/tests/sow3_{buffer_metadata,readiness_sync,timeout_cancel,event_order,device_loss,reconfiguration,plan_invalidation,plan_binding}.rs`, `crates/composition-ffi/tests/sow3_{buffer_registration,timeout,stale_plan}.rs`, `crates/composition-drm/tests/sow3_drm_contract.rs`, each tagged "host, read from source; not milestone evidence".
2. Add a status note to that row: the eight "final API must additionally define" items are all **partly** (this audit, Part B): (5) and (6) are covered engine-side; (3) readiness and (4a) readiness timeout are not in the C ABI; (7b) client-initiated reconfiguration and (2c) plan versus re-registered metadata are **not covered**.
3. Hardware: record only the three dated 2026-11-27 observations already used here (kernel-lease revoke gives `DeviceLost` once; in-order release over 3000 rotate frames; DMA-BUF import by external producers). Rows for readiness waiting, run-time reconfiguration and a latch timeout firing on hardware stay **out of reach of this farm**.
4. In the Architecture-note row (line 26), link the §3.3 audit next to `docs/sow-3-audit.md` (plan #483 part 1); do not restate §3.1 and §3.2.
5. Where a row depends on fences, point to `docs/sync-fences.md` (plan #474) and on §7 to plan #476, and not to this audit.

### (b) Items for `docs/open-issues.md`

Under a new "SoW §3.3 backend contract" heading (one line each, all open, all host findings):

- No explicit cancel of a pending submission (4c); only replace, readiness-failure drop and device loss exist.
- The readiness token and the readiness timeout (3a, 3b, 4a) are not in the C ABI; `CBackend` is a non-waiting backend. Link plan #474.
- No client-initiated reconfiguration (7b); `CapabilitiesChanged` is the only path.
- DRM and two-plane backends never emit `CapabilitiesChanged`; two-plane never emits `DeviceLost` (6c, 7a).
- A plan is not invalidated by re-registering a buffer with other metadata (2c, 8e).
- No hardware record for readiness waiting, run-time reconfiguration or a latch timeout firing (3c, 7c, 4b).
- `StalePlan` maps to `CE_ERR_INVALID_ARGUMENT` in the C ABI, a code shared with null pointers and malformed frames (`sow3_stale_plan.rs` header).
- After device loss the engine keeps planning against the old capabilities; buffers are `Ready`, not `Writable`; a repeated `DeviceLost` is reported again (`sow3_device_loss.rs` header).

### (c) Gaps that need an owner decision (recorded, not decided)

1. **No explicit cancel of a pending submission.** Replace-only versus a `cancel(SubmissionId)` call (Rust and C). Ignored test `sow3_timeout.rs:494`; behaviour pinned in `sow3_timeout_cancel.rs`.
2. **Readiness form: `ReadyToken` versus a file descriptor.** The SoW does not name the form; the DRM `IN_FENCE_FD` mapping is not host-tested. Belongs with plan #474 (fences, `docs/sync-fences.md`); decide there. Also whether the token and timeout enter the C ABI (ignored `sow3_timeout.rs:489`).
3. **No metadata-change API.** Immutability holds by absence; a resize or reformat means unregister and register while idle (`sow3_buffer_metadata.rs` header). Decide whether that is the definition, and whether a re-registration should invalidate plans (2c, 8e).
4. **No engine identity in `Plan`.** A same-generation plan from another engine is accepted (observed in `sow3_plan_binding.rs:275`; ignored test `:265`). API shape.
5. **`commit` does not check the plan's output against the engine's own capabilities.** An engine with one output accepted a plan for output 1 (ignored test `sow3_plan_binding.rs:234`). API shape.
6. **`CapabilitiesChanged` carries no detail** (which output, plane or mode), and the engine does not drop a submission pending on a removed output (`sow3_reconfiguration.rs:169`). Decide whether the engine drops it, and whether a reconfiguration event is needed.
7. **Plan has no explicit mode field** (8d) and **no common buffer-import trait** (1b); both listed in Gaps above.
8. **`DrmBackend` capabilities are not reachable from a recorded profile.** The backend needs a DRM fd, so only the loader and the planner run on recorded data (`sow3_drm_contract.rs` header). Options: a constructor from a profile, or a test double for the fd. Touches `composition-drm`, which other plans change, so it is not done here.
9. **The three contract-shape decisions** at the head of `sow3_contract_shape.rs`: (i) whether the SoW sketch or the code is the reference for names and signatures; (ii) `Layer::blend` has no counterpart in the sketch: keep it and update the SoW text, or not; (iii) the engine, not the backend trait, carries `validate -> Plan`: whether the SoW text should show the engine/backend split.
10. **Device-loss behaviour** from `sow3_device_loss.rs`: report an empty capability set after loss; an engine-level reopen; buffers handed back as `Writable`; coalescing a repeated `DeviceLost`.

### Not changed here

`docs/open-issues.md`, `docs/sow-traceability.md`, `README.md` and all code. Fixed-priority layers (§3 diagram) are not part of this audit; see `docs/sow-3-audit.md`.
