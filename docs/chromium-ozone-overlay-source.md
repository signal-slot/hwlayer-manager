# Chromium Ozone/DRM overlay candidate selection, read at a pinned revision (WP5)

Written 2026-11-29. This is desk work for the SoW §4.1 "why not reuse an existing planner" argument of the WP5 upstreaming proposal. It records how Chromium's Ozone DRM backend decides which quads go to hardware planes, and compares that with `composition_core::advise` and the `DriverProfile` data. It offers nothing, promises no upstream acceptance, and nothing in it ran on a board or was timed.

## 0. Pin, provenance, licence

| Item | Value | Tag |
| --- | --- | --- |
| Repository | `chromium/src` (public gitiles mirror, `chromium.googlesource.com/chromium/src`) | read from source (2026-11-29) |
| Revision | `abc070bae8f87981d14685328b4778df8ca71398`, `Cr-Commit-Position: refs/heads/main@{#1757150}`, head of `main` on 2026-11-29 (commit time 2026-11-29, 02:26:29 as printed by gitiles; its subject is an automatic dependency roll, unrelated to Ozone) | read from source (2026-11-29) |
| Revision lookup | `?format=JSON` of `refs/heads/main` on gitiles, fetched with `curl` on 2026-11-29 | observed 2026-11-29 |
| Files | Directory listings of `ui/ozone/platform/drm/gpu/` (93 entries) and `ui/ozone/common/` (25 entries), then the files named in section 2 to 5, all at the revision above | read from source (2026-11-29) |
| Licence | BSD-3-Clause. The `LICENSE` file at the revision is the Chromium BSD 3-clause text (`Copyright 2015 The Chromium Authors`, third condition naming Google LLC); every source file read carries the header "Use of this source code is governed by a BSD-style license that can be found in the LICENSE file" | read from source (2026-11-29) |

**How it was fetched, and what that limits.** A shallow or sparse `git fetch` of Chromium was refused in this run's sandbox (the first attempt failed on approval; the allowed route was `curl` for one URL and the gitiles pages). The files were therefore **not** read from a local checkout: they were read as gitiles HTML pages through a web-fetch helper, one page per file, no truncation reported. Consequences, stated plainly:

- Quoted code lines below are as the helper reported them, whitespace re-flowed. They were not diffed byte-for-byte against a checkout. Treat them as **read from source (2026-11-29)** at page level, second hand through the helper; a later reader who needs exact text should repeat the read with a sparse checkout of `ui/ozone/platform/drm` and `ui/ozone/common` at the same revision.
- The gitiles pages show no line numbers to the helper, so references are `file:function`, as the item asked, without line numbers.
- Not read: `drm_overlay_candidates.cc/.h`, `drm_window.cc`, `drm_thread.cc`, `hardware_display_plane_atomic.cc`, `gbm_overlay_surface.*`, `drm_overlay_plane.cc`, and `ui/ozone/public/overlay_surface_candidate.h`. The GPU-side code that sets `OVERLAY_STATUS_*` for a window and any plane-count cap there are in those files. Statements below about them are **inferred** or marked not read.

Tags: **read from source (2026-11-29)** for Chromium facts at the pin, **read from source (this repo)** for this repository, **inferred** for comparisons and conclusions, **not measured** for any performance statement.

## 1. The pipeline in one paragraph

Chromium's compositor (viz) proposes a list of overlay candidates; the DRM backend answers per candidate whether hardware can show it. **Inferred** from the file layout and the code below: `DrmOverlayManager` (browser/UI side) filters candidates by cheap static rules and a cache and asks `DrmOverlayManagerGpu` for a real answer asynchronously; `DrmOverlayValidator` (GPU side) builds test buffers and calls `HardwareDisplayController::TestPageFlip`, which runs the plane assignment of `HardwareDisplayPlaneManager` and a `DRM_MODE_ATOMIC_TEST_ONLY` commit; the result is cached per candidate configuration. A candidate not marked able is composited by the GPU.

## 2. Selection logic, with file:function references (all read from source (2026-11-29))

Paths are under `ui/ozone/platform/drm/gpu/`.

### 2.1 Static filtering before any kernel call

`drm_overlay_manager.cc: DrmOverlayManager::CheckOverlaySupport` and `CanHandleCandidate`:

- A candidate is refused without asking the kernel if it has an empty `buffer_size`, an invalid or non-`OverlayTransform` transform, a `display_rect` not on a pixel boundary (`gfx::IsNearestRectWithinDistance(display_rect, 0.01f)`), a fractional source crop (same helper, after scaling the crop to buffer size; the comment says drivers "are free to ignore the fractional part" of a sub-pixel crop), or, for `plane_z_order >= 0`, a `clip_rect` that does not contain the display rect. A candidate with `requires_overlay` returns true before the geometry checks.
- `CheckOverlaySupport` also: ignores widgets other than the one in `widgets_with_required_overlays_` when that set is non-empty (comment: some ChromeOS boards support one overlay across all displays); refuses an underlay (`plane_z_order < 0`) that intersects an earlier underlay whose clip rect does not contain its display rect; and requires `IsFormatSupported(candidate.format, widget)`, a lookup in the per-widget format set pushed from the GPU side (`SetSupportedSharedImageFormats`), false when that set is unknown.
- Rejected candidates are replaced by a default-constructed one in the cache key, so all rejections hash alike.

### 2.2 Cache: what is remembered and for how long

`drm_overlay_manager.cc: CheckOverlaySupport`, `ToCacheKey`, `DisplaysConfigured`; `drm_overlay_manager.h`; `drm_overlay_manager_gpu.cc: ReceiveOverlayValidationResponse`, `UpdateCacheForOverlayCandidates`:

- Type: a per-widget `base::LRUCache<std::vector<OverlaySurfaceCandidate>, OverlayValidationCacheValue>` with at most `kMaxCacheSize = 100` entries per widget. The value holds `request_num` and a `std::vector<OverlayStatus>`.
- Key: the whole candidate vector, with each `native_pixmap` pointer cleared so the entry does not keep a buffer alive. So the key is geometry, format, transform, alpha, z-order and so on, not buffer contents.
- Throttle: `kThrottleRequestSize = 3`. A new configuration is stored as `OVERLAY_STATUS_PENDING` (or `NOT` when no candidate was handled by the static filter) and reported not-able for its first three requests; the fourth sends the asynchronous validation request; the stored status is used only after the response has arrived and updated the entry.
- Invalidation: `DisplaysConfigured` clears the whole `widget_cache_map_` and re-queries hardware capabilities. No other invalidation exists in `drm_overlay_manager.cc` (at the pin).
- Bypass: with `allow_sync_and_real_buffer_page_flip_testing_` and `features::IsSynchronousPageFlipTestingEnabled()` the manager calls `SendOverlayValidationRequestSync` and uses the answer directly, without the cache path.

### 2.3 TEST_ONLY commits

`drm_overlay_validator.cc: DrmOverlayValidator::TestPageFlip`, `GetBufferForPageFlipTest`, `MakeOverlayPlane`; `hardware_display_controller.cc: HardwareDisplayController::TestPageFlip` and `ScheduleOrTestPageFlip`; `hardware_display_plane_manager_atomic.cc: HardwareDisplayPlaneManagerAtomic::Commit` and `SetAtomicPropsForCommit`:

- The validator takes the candidates in a list "sorted based on expected power gain, so less impactful planes are dropped first" (comment in `drm_overlay_validator.h`; the primary plane first). It tests the whole list; on failure it marks the last plane `OVERLAY_STATUS_NOT`, removes it and tests again, until a test passes or the list is empty. Planes left in the list are marked `OVERLAY_STATUS_ABLE`. The comment gives the usual failure reason: a plane that needs post-processing (for example scaling) when all the scalers are in use.
- So the search is linear in the list: drop from the tail, retest. It is not a search over assignments of layers to planes.
- Test buffers: the candidate's real framebuffer if it has a pixmap, else a scanout GBM buffer; plane 0 is created with modifiers from `GetSupportedModifiers`, other planes with none; buffers are reused from the last used planes when format, size and modifiers match.
- `HardwareDisplayController::TestPageFlip` returns whether `ScheduleOrTestPageFlip` gives `kSuccess` with a null page-flip request. That path sorts the planes by `z_order`, calls `plane_manager()->BeginFrame`, `AssignOverlayPlanes`, then `plane_manager()->Commit(...)`.
- In `HardwareDisplayPlaneManagerAtomic::Commit`, `test_only = !page_flip_request`; flags are `DRM_MODE_ATOMIC_TEST_ONLY` when testing and `DRM_MODE_ATOMIC_NONBLOCK` otherwise; `drm_->CommitProperties(...)` failure is logged at verbose level 2 when testing; the plane list is reset. With `test_only`, `SetAtomicPropsForCommit` restores the planes' in-use flags so a test leaves no state. A seamless-mode test (`TestSeamlessMode`) also uses `DRM_MODE_ATOMIC_TEST_ONLY`.
- Legacy (non-atomic) path: `Commit` with test flag returns true without a kernel call, overlays are not loaded (comment "Overlays are not supported on the legacy path"), and `SetPlaneData` rejects any transform. So on legacy KMS a test proves nothing (as read).

### 2.4 Plane assignment

`hardware_display_plane_manager.cc: HardwareDisplayPlaneManager::AssignOverlayPlanes`, `IsCompatible`, `Initialize`; `hardware_display_plane.cc: HardwareDisplayPlane::Initialize`, `CanUseForCrtcId`, `IsSupportedFormat`, `ParseSupportedFormatsAndModifiers`:

- Input: an overlay list "sorted bottom-to-top". Planes are held sorted by plane id. The assignment is **one forward scan**: for each overlay in order, take the next plane in id order for which `IsCompatible` holds, then advance past it so the plane is not used twice. If none is left or `SetPlaneData` fails, the plane list is restored and the call returns false.
- `IsCompatible`: the plane is not in use, its owning CRTC is none or this CRTC, it is not a cursor plane, `CanUseForCrtcId` (from `possible_crtcs`), and `IsSupportedFormat` for the blended or opaque framebuffer format. A source comment is a TODO: z-order and transformation support are not checked and the code relies on sorting by plane id because "driver doesn't expose any property to check for z-order".
- Formats and modifiers come from the `IN_FORMATS` blob, with the legacy format list as fallback. `IsCompatible` does **not** check modifiers; `GetFormatModifiers` returns those of the first usable primary plane and the controller intersects them across CRTCs and applies a `drm_modifiers_filter_`.
- `SetPlaneData` (atomic) converts the source crop to 16.16 and sets plane properties; the properties read by name include `CRTC_ID`, `CRTC_X/Y/W/H`, `SRC_X/Y/W/H`, `FB_ID`, `type`, `rotation`, `IN_FORMATS`, `IN_FENCE_FD`, `COLOR_ENCODING`, `COLOR_RANGE`, `SIZE_HINTS`.
- Overlay count: no fixed maximum was found in the files read; `HardwareDisplayPlaneManager::GetHardwareCapabilities` reports `num_overlay_capable_planes` (non-cursor planes usable on the CRTC). **Inferred:** with more candidates than planes, `AssignOverlayPlanes` fails and the validator drops from the tail.

### 2.5 Fallback to GPU composition

`drm_overlay_manager.cc: CheckOverlaySupport`; `drm_overlay_validator.cc: TestPageFlip`; `hardware_display_controller.cc: SchedulePageFlip`:

- Three statuses exist: `OVERLAY_STATUS_PENDING`, `ABLE`, `NOT`. The cached result sets `overlay_handled = (status == OVERLAY_STATUS_ABLE)`; anything else leaves the candidate to GPU composition. A missing controller marks every candidate `NOT`; a candidate already disqualified, or one whose test buffer could not be created, is `NOT`.
- The primary plane is expected to be always accepted by the static filter (`DCHECK(can_handle || candidate.plane_z_order != 0)`).
- At real flip time (not a test): a plane assignment failure sends a NAK (`SWAP_NAK_RECREATE_BUFFERS`) and arms a watchdog (`CrashOnFailedPlaneAssignment`); a failed commit after a modeset is a NAK too, otherwise `SWAP_FAILED` with `ArmForFailedCommit`. **Inferred:** the compositor is expected to have validated first, so a failure at flip time is treated as an error and not as a normal route to GPU composition.
- `ui/ozone/common/stub_overlay_manager.cc: StubOverlayManager::CreateOverlayCandidates` returns `nullptr`, that is, no overlays at all, for backends without the DRM implementation.

### 2.6 Per-driver and per-board knowledge

All **read from source (2026-11-29)**; the code compares driver names or format modifiers, and there is no table of planes:

| Where | What |
| --- | --- |
| `hardware_display_plane_manager.cc: Initialize` | `ctm_negative_values_broken_ = drm_->GetDriverName() == "mediatek"` (comment: negative colour-matrix values give broken results); degamma is kept as identity because "many devices have broken implementations" |
| `hardware_display_plane_manager.cc: GetHardwareCapabilities` | `has_independent_cursor_plane` is false for `amdgpu` and `radeon` (the cursor is a "fake" plane blitted to the top plane); capabilities invalid if the driver name is unavailable |
| `hardware_display_controller.cc: InitSupportedCursorSizes` | dynamic cursor size only when the driver is `i915` |
| `hardware_display_controller.cc: IsRockchipAfbc`, `GetSupportedModifiers` | at modeset, the Rockchip AFBC modifier (16x16, sparse, YTR) is replaced by linear |
| `hardware_display_plane_manager.h` | `DisableConnectedConnectorsToCrtcs`, a workaround for a bug on a named ChromeOS board |
| `hardware_display_plane_manager.cc` | `OUT_FENCE_PTR` must exist on all CRTCs or none |

Not found at the pin, in the files read: any allowlist of drivers for overlays, any scaling or source-size limit, any shared-resource model, and any alpha, scaling, rotation or YUV check in `drm_overlay_manager.cc`, `drm_overlay_validator.cc` or `IsCompatible`. `rotation` is read as a property and a transform is passed to `AssignPlaneProps`, but `hardware_display_plane_atomic.cc` was not read, so whether it filters rotation is unknown. **Inferred:** such limits are discovered only by the real `TEST_ONLY` commit.

## 3. What the repository side does (read from source (this repo), 2026-11-29)

- `composition_core::advise` (`crates/composition-core/src/advise.rs`): takes `Capabilities` (planes, outputs, resource groups), buffer metadata and a `Frame`; returns an `Advice` with per layer `Placement` (plane, compose or hidden), a `Blocker` class and reject reasons, and one composition target. It never commits and keeps no state; the same input gives the same advice. The search tries the frame as it is, then every contiguous run of layers in order of increasing length, lower runs first, and stops at the first the planner and the caller's `accept` check take; it does not rank by cost. Work is bounded by `AdviseOptions` (`limits.steps` per candidate, `limits.backend_checks` over the call, `max_candidates`, at most `MAX_CANDIDATES`). `compose: None` forbids composition. The caller's `accept` stands for something like a `TEST_ONLY` commit.
- `DriverProfile` (`crates/composition-drm/src/profile.rs`, variants `Generic`, `Imx95Dpu`, `Stm32Ltdc`, `Rk3588Vop2`, `Vc4Hvs5`, `Vc4Hvs6`): `apply` adds what KMS does not carry, that is scaling limits, source-size limits and resource groups (shared hardware units by trait). Details and the per-line evidence tags are in `docs/libliftoff-api-mapping.md` section 2.4 and in the profile's doc comments; they are not repeated here.
- Design background: `docs/advisory-planner-design.md`; mapping to libliftoff: `docs/libliftoff-api-mapping.md`.

## 4. Comparison

Chromium column: read from source (2026-11-29, pin above). Repository column: read from source (this repo). Every "Observation" is **inferred**. Nothing here is measured.

| Aspect | Chromium Ozone/DRM | `advise` and `DriverProfile` | Observation (inferred) |
| --- | --- | --- | --- |
| Question answered | Per candidate: able or not able for hardware (`OVERLAY_STATUS_ABLE`/`NOT`) | Per layer: plane, compose or hidden, plus a composition target for a contiguous run | Different output. Chromium's compositor decides what to composite from a boolean per candidate; advise names the composed run |
| Reasons for a refusal | Boolean status; static filters return false; kernel failures are logged only at low verbosity | Reason bit set and blocker class per layer | Chromium gives no typed reason in the files read; value to a compositor: not measured |
| Search | Linear: test everything, drop the last candidate, retest. Plane choice is a single forward scan by plane id | Candidates tried by run length and position, planner searches each within a step budget | Chromium's search is much smaller; it does not look for a better assignment of layers to planes. Quality of results: not measured |
| Use of `TEST_ONLY` | Authoritative: the real atomic test decides; the legacy path always says yes | Injected as the caller's `accept` check; the planner also has its own static model | Both end in a kernel test. Advise can run without one |
| Caching | LRU of 100 configurations per widget, throttled to the fourth request, cleared on display reconfiguration | None; stateless by decision | Chromium amortises tests across frames; advise recomputes. Whether that matters: not measured. Stateful `Engine::advise` is an open design item |
| Latency model | Asynchronous: first three requests are answered not-able, test on the GPU thread, answer used later | Synchronous call, bounded by step and check counts | Chromium accepts a delay of several frames before a new layout gets an overlay; advise has no such delay but has not been run in a compositor. Not measured |
| Planes and CRTCs | Plane must be unused, not cursor, possible on the CRTC, format in `IN_FORMATS`; modifiers not checked per plane in `IsCompatible` | Plane capabilities from `Capabilities` per output, including formats, scaling, alpha, blend, transform, z-order | Advise models more constraints statically, Chromium leaves them to the kernel |
| z-order | Overlay list sorted; plane id order stands in for z-order (TODO in source) | `zpos` ranges and stacking order are part of the plan | Chromium assumes an id-order convention; advise plans `zpos` |
| Shared hardware units | No model; failures such as "all scalers in use" are found by the test and answered by dropping the top candidate | Resource groups with capacity per trait, from `DriverProfile` | Chromium handles the symptom by retry; advise models it ahead of the test. Whether the model matches a board: only partly observed, see the profile doc comments |
| Per-driver knowledge | Driver-name branches for specific bugs (`mediatek`, `amdgpu`/`radeon`, `i915`, Rockchip AFBC, one board workaround) | A data profile per SoC family with plane and resource data | Chromium's knowledge is about workarounds, not about capacities; they are not the same kind of data. Nothing in it could replace `DriverProfile` or the reverse |
| Buffers | Test uses real or scratch GBM buffers, so the test needs allocation | Buffer metadata only; buffers need not exist | Chromium's validation allocates in the GPU process; advise cannot detect a buffer-specific failure by itself |
| Memory and platform | C++ in Chromium's process model with threads and mojo | `no_std` Rust core, bounded storage, C ABI `ce_advise` | Not interchangeable as a library; Chromium's code is a component of its compositor, not a standalone planner. Not tried |
| Licence | BSD-3-Clause (the `LICENSE` file at the pin) | Apache-2.0 (this repository) | Reading it for design ideas needs no licence step; copying code would need the BSD-3-Clause notice kept. No code was copied |

### 4.1 What this adds to "why not reuse an existing planner" (inferred)

- Chromium's strategy is "ask the kernel, cache the answer, drop a candidate and retry". It has no planner of its own to reuse: plane choice is a scan by id and the knowledge of limits lies in the kernel test.
- Where the repository's design differs (typed reasons, a composition run as part of the answer, resource groups before the test, no allocation and no fd), Chromium supplies no counterpart in the files read. That is a statement about the files read at one revision, not about all of Chromium.
- Where Chromium is ahead: caching of test results across frames, and use of real buffers in the test. Both are listed as open in this project (stateful advise; board data).
- **Not measured:** speed, memory, number of layers placed, power or latency of either approach. This document makes no performance claim and the proposal must not draw one from it.

## 5. What this document does not claim

- It does not claim to have read all of Chromium's overlay path; section 0 lists the files not read.
- It does not claim byte-exact quotes (section 0, provenance).
- It does not say Chromium's approach is worse or better; no measurement exists.
- It offers no code to Chromium and expects nothing from its maintainers; nobody was contacted.
