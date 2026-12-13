# Android drm_hwcomposer: plane planner read from source

Written 2026-11-29. Evidence for the SoW §4.1 "why not reuse an existing planner" argument (`docs/wp5-proposal.md`). It reads one planner and compares it with this project's. It claims nothing about speed or about which planner is better.

Tags: **read from source (2026-11-29)** (a file and function of the pinned checkout, or of this repository), **inferred** (reasoning from what was read), **not measured** (a performance or quality aspect nobody has run). No board was used, nothing was built or run, no timing is claimed.

## 1. What was read

| Item | Value |
| --- | --- |
| Repository | `https://gitlab.freedesktop.org/drm-hwcomposer/drm-hwcomposer` |
| Pinned commit | `5743961e86137202f4a54172ac3bd4cdf340ed1e`, branch `main`, committed 2026-11-25 |
| How | read from source (2026-11-29): `git clone` of `main` into a scratch directory, commit id and date taken from `git log -1`; the clone was deleted afterwards |
| Read in full | `compositor/GenericCompositionPlanner.cpp`, `compositor/GenericLayerMapperCompositionPlanner.cpp`, `compositor/LayerToPlaneJoiningPlan.cpp`, `compositor/mapper/{Underlay,LeftoverLayer,LayerCaching}Mapper.cpp`, `compositor/mapper/MapperUtils.cpp`, `compositor/IntelMappingValidator.cpp`, `compositor/MtkMappingValidator.cpp`, `backend/BackendManager.cpp`, `backend/GenericBackend.cpp` |
| Read in part | `drm/DrmPlane.cpp` (`IsValidForLayer`, `AtomicSetState` start), `drm/DrmAtomicCommitSink.cpp` (`CommitFrame`, `TestAtomicCommit`), `drm/DrmDisplayPipeline.cpp` (`GetUsablePlanes`), `hwc/HwcDisplay.cpp` (`TestComposition`, `GetNumAvailablePlanes`), `utils/properties.cpp` |
| Not read | `backend/SdmBackend.cpp` and `backend/sdm/` (Qualcomm SDM backend, 910 lines plus helpers; only its registration for `msm_drm` was seen), the unit tests, `FlatteningController`, `ShortCircuitor`, `HdcpController`, `hwc3/` |

drm_hwcomposer is the Android HWC implementation on top of DRM/KMS. Its inputs are SurfaceFlinger layers, so it is a planner for Android's HWC contract, not a general library. That framing is **inferred** from the file layout (`hwc/HwcDisplay.cpp`, `hwc3/`) and from `README.md`, which calls it "the universal HW composer implementation for Android and similar platforms".

## 2. Licence

| Source | Statement |
| --- | --- |
| `NOTICE` | the full text of the Apache License 2.0, version 2.0, January 2004. read from source (2026-11-29) |
| `MODULE_LICENSE_APACHE2` | empty marker file, Android convention. read from source (2026-11-29) |
| `README.md` | "drm\_hwcomposer is Apache 2.0 Licensed and we require contributions to follow this". read from source (2026-11-29) |
| Headers | the planner files read carry "Copyright (C) 2026 The Android Open Source Project" and "Licensed under the Apache License, Version 2.0". One file (`tests/uevent_print.cpp`) has `SPDX-License-Identifier: Apache-2.0`. Counted by `grep` over `*.cpp` and `*.h`: the long Apache header occurs in the great majority of files. read from source (2026-11-29) |
| `LICENSE` file | **there is none**; the licence text is in `NOTICE`. read from source (2026-11-29) |

Fit with this project (**inferred**, not legal advice): the licence is Apache-2.0, the same as this repository's offered code, so reading it is unproblematic. Copying any of its code would carry Apache-2.0 obligations (notice, state changes). This document copies none; every behaviour below is described in words.

## 3. How the planner works

There are two planners behind one interface, `CompositionPlanner::ValidateDisplay(const ICompositorDisplay*)` (called from `hwc/HwcDisplay.cpp`, `pipeline_->planner->ValidateDisplay(this)` near line 581). All statements read from source (2026-11-29).

### 3.1 Choice of planner and backend

- `backend/BackendManager.cpp: BackendManager::CreateBackendForDevice` picks a backend by DRM driver name (or the property override). Registered by name: `"generic"`, `"xe"` and `"i915"` (`backend/IntelBackend.cpp`), `"mediatek"` (`backend/MtkBackend.cpp`), the SDM backend for `msm_drm` (`backend/SdmBackend.cpp`), `"client"` (`backend/ClientBackend.cpp`).
- Unknown driver names fall to `"generic"`, except `kirin`, `mediatek-drm` and `pl111`, which go to `"client"` (`BackendManager.cpp`, `kClientDevices`). The client backend is the "always client composition" backend (**inferred** from its name and `ClientBackend.cpp` being 52 lines; the file was not read in full).
- `backend/GenericBackend.cpp: GenericBackend::CreateCompositionPlanner` returns `GenericLayerMapperCompositionPlanner` if the property `ro.surface_flinger.force_hole_punch` is set (`utils/properties.cpp: Properties::ForcedHolePunchingEnabled`, default 0), otherwise `GenericCompositionPlanner`. So the default is the simpler one.
- `IntelBackend` and `MtkBackend` return `GenericLayerMapperCompositionPlanner` with a driver-specific validator (`IntelValidateMapping`, `MtkValidateMapping`) as constructor argument.

### 3.2 `GenericCompositionPlanner` (default)

`compositor/GenericCompositionPlanner.cpp: GenericCompositionPlanner::ValidateDisplay`:

1. Layers are taken in z-order (`display->GetOrderLayersByZPos()`).
2. Early whole-frame composition by the GPU (a "flattened" composition, every layer client): if the flattening controller says the scene is static (`kStaticScene`), if a colour transform must be done by the GPU (`display->CtmByGpu()`, `kCtmWithOffset`), or if layers use different colour gamuts and there is no colour pipeline (`kNoPerPlaneColorspaceSupport`).
3. Cursor: if a cursor layer exists, a cursor plane exists, the layer is not forced to client, `DrmPlane::IsValidForLayer` accepts it and no colour pipeline is needed, a **TEST_ONLY** composition with only the cursor on the cursor plane and every other layer client is tested. Its success decides `use_cursor_plane`.
4. `GetClientLayers` finds the lowest-to-highest range of layers that must be client-composed (those for which `IsClientLayer` holds: type not supported by hardware, layer not usable as device, GPU colour transform, or scaling the display cannot do), as one contiguous range `[client_start, client_size)`.
5. `GetExtraClientRange` widens that range until the remaining layers fit the available planes (`display->GetNumAvailablePlanes()`), reserving one plane for the client-composed result when there are more layers than planes and one for a cursor not on the cursor plane. If it has to widen a range it slides a window of the needed size over the stack and picks the position with the **fewest GPU pixel operations** (`CalcPixOps`, `HwcLayer::GetPixOps`). So the cost it minimises is a pixel count; whether that predicts real GPU cost is not measured.
6. The resulting composition (client range, the rest on planes) is tested with `display->TestComposition` (`validate_and_test`). The test is skipped if every layer is already client or none is.
7. If the test fails and a cursor layer exists, the cursor fallback converts everything but the cursor to client and tests again.
8. If that fails too, `GetFlattenedComposition` makes every layer client composition with `kValidateFailed`, carrying the commit's error code.

The model is therefore the same as `composition_core::advise`'s in one respect: **one contiguous run is composed and the rest is offered to planes** (**inferred** from step 4; drm_hwcomposer's run starts from layers forced to client, advise's from a search).

### 3.3 `GenericLayerMapperCompositionPlanner` (hole-punching mode)

`compositor/GenericLayerMapperCompositionPlanner.cpp: ValidateDisplay` is a pipeline of "mappers" over a list of `LayerMapping { layer, composition_type }`, each of which may only change layers still `kInvalid`:

1. The same three early flatten exits and a `ShortCircuitor` that reuses the previously presented composition (`ShortCircuitor::Get`, `short_circuited`).
2. `MapAllClientCompositionRequiredLayers` marks layers that must be client (`MapperUtils.cpp: MustBeClientComposited`).
3. A `MappingValidator` lambda is built from three checks: `CountRemainingPlanes(display, layers) >= 0` (one plane per device layer plus one for all client layers together, against `GetNumAvailablePlanes`), `ValidateAgainstSfTypes` (a layer SurfaceFlinger asked to be client may not become device), and the backend's validator if any.
4. `CursorLayerMapper` (cursor type found by `GetCursorCompositionType`, which does a TEST_ONLY with the cursor alone, as in 3.2 step 3), then `LayerCachingMapper` (layers with alpha 0.0 are set `kDeviceOccluded`, "do not consume actual hardware resources"; this is a SurfaceFlinger layer-caching convention, `MapperUtils.cpp: IsLayerCached`).
5. `UnderlayMapper::AssignLayers` considers only the **bottom** layer: it becomes device composition if its format is NV12 or P010 (`IsVideoBufferFormat`) or if it looks like an active video underlay (above 12 fps while all other layers are below 1 fps, `IsUnderlayHotspot`, thresholds hard-coded with a TODO to make them tunable; read from source). Then one TEST_ONLY (`TestLayerMappings`).
6. `LeftoverLayerMapper::AssignLayers`: if exactly one layer is still undecided and no layer is client, make it device composition when the validator allows it ("only attempt ... if the number of planes used is going to be unchanged"). Then one more TEST_ONLY if the mapping changed.
7. If no test succeeded, all undecided layers become client and that is tested. Then the cursor fallback (everything but the cursor to client, test) and finally the all-client composition (`kValidateFailed`).

So in this mode at most the cursor, the bottom layer and one leftover layer are ever promoted by the mappers; everything else is client composed (**inferred** from steps 5 to 7: no mapper assigns any other layer to a plane). This is a deliberate, narrow policy for Android's layer-caching and hole-punching flow, not a search.

## 4. How it uses TEST_ONLY

- `hwc/HwcDisplay.cpp: HwcDisplay::TestComposition` builds the frame's atomic commit arguments (`CreateFrameUpdateCommit`) and calls `DrmAtomicCommitSink::TestAtomicCommit`, which is `CommitFrame(args, /*test_only=*/true, ...)` in `drm/DrmAtomicCommitSink.cpp`. There, `flags |= DRM_MODE_ATOMIC_TEST_ONLY`; `NONBLOCK` is dropped for test commits and `ALLOW_MODESET` is set unless the commit is seamless. A success or errno becomes a `CommitStatus` (`drm/CommitStatus.h`).
- On success, the composition plan built for the test is stored in the validated composition and reused for the real commit (`composition.composition_plan = a_args->composition`).
- If the display is headless or commits are deferred until power-on, `TestComposition` returns success without asking the kernel.
- Counting TEST_ONLY calls per frame (read from source): the default planner calls it for the cursor probe (at most once), the first composition (at most once, skipped when nothing or everything is client), the cursor fallback (at most once). So at most three in the default planner. The hole-punching planner adds the underlay and leftover tests: at most about six. These are upper bounds read from the code paths; **how many occur in practice and what they cost is not measured**.
- There is no cap parameter like `SearchLimits::backend_checks`; the number of tests is fixed by the structure of the code (**inferred**).

## 5. Fallback to client composition

- Whole frame to client: `GetFlattenedComposition` / `CreateFlattenedComposition`, reasons `FlattenReason::{kStaticScene, kCtmWithOffset, kNoPerPlaneColorspaceSupport, kValidateFailed}`. The reason is returned with the composition, the kernel's error code only for `kValidateFailed`.
- Partial: a contiguous client range in the default planner; per-layer `kClient` entries in the mapper planner.
- Per-layer reasons for "why this layer is client" are available only as the code path taken, not as a returned value per layer (**inferred**: `ValidatedComposition` carries `composition_types` and one `flatten_reason`; the reason enum is whole-frame).
- The Android contract constrains the answer: a layer SurfaceFlinger marked client may not be changed by the HWC (`ValidateAgainstSfTypes`; comment "As per Composition.aidl, if Composition is CLIENT, HWC is not allowed to request a change" in `MapperUtils.cpp`).

## 6. Per-driver knowledge

read from source (2026-11-29).

| Where | What it knows |
| --- | --- |
| `compositor/IntelMappingValidator.cpp: IntelValidateMapping` | no 90/270 degree rotation on any non-client layer; at most 2 hardware scalers; minimum source height 1; NV12 source width at least 16 and XRGB8888 at least 4; for scaled layers minimum source 8 wide and 16 (YUV) or 8 (RGB) high, upscale at most 2^15, first scaler downscale at most 3x, a second scaler only RGB and no downscale, even source x and width, source at most 6144 (RGB) or 4096 (YUV) wide and 8192 high, destination at most 8192 by 8192. These are numeric constants in code; whether they match any given Intel hardware is not verified here |
| `compositor/MtkMappingValidator.cpp: MtkValidateMapping` | no non-client layer may need scaling or phasing |
| `backend/BackendManager.cpp: kClientDevices` | `kirin`, `mediatek-drm`, `pl111` are routed to client composition |
| `backend/SdmBackend.cpp` | a separate backend for Qualcomm's SDM stack, registered for `msm_drm`; not read beyond its registration |
| `drm/DrmPlane.cpp: DrmPlane::IsValidForLayer` | generic, from KMS properties: rotation mask (`transform_enum_mask_`), plane alpha property, blend-mode enum map, format list (`IsFormatSupported`). No scaling limit, size limit or modifier check is in this function |
| `drm/DrmDisplayPipeline.cpp: GetUsablePlanes` | the primary plane, overlay planes that support the CRTC (only if the property `ro.vendor.hwc.use_overlay_planes` is 1, default 1), and one cursor plane |

Shared resources between planes (such as this project's `ResourceGroup`) are not modelled: `CountRemainingPlanes` counts planes only, with a `TODO: account for platform-specific layer costing` (`GenericLayerMapperCompositionPlanner.cpp`). The kernel's TEST_ONLY has the last word (**inferred**).

Plane assignment itself, for a composition that has been chosen, is `compositor/LayerToPlaneJoiningPlan.cpp: CreateLayerToPlaneJoiningPlan`: planes are walked once in the order `GetUsablePlanes` returned them and each layer takes the first later plane for which `IsValidForLayer` holds; if one layer finds none, no plan is made (empty return). There is no backtracking: a layer that takes a plane early can leave a later layer without one (**inferred** from the single forward `find_if` pass with `first_avail_plane = suitable_plane + 1`).

## 7. Comparison with `composition_core::advise` and `DriverProfile`

This repository, read from source (2026-11-29): `crates/composition-core/src/advise.rs` (`advise`, `Advice`, `Blocker`, `MAX_CANDIDATES`), `crates/composition-core/src/caps.rs` (`PlaneCaps`, `ResourceGroup`, `Capabilities`), `crates/composition-core/src/planner.rs` (`SearchLimits`), `crates/composition-drm/src/profile.rs` (`DriverProfile`: `Generic`, `Imx95Dpu`, `Stm32Ltdc`, `Rk3588Vop2`, `Vc4Hvs5`, `Vc4Hvs6`), `docs/advisory-planner-design.md`.

| Aspect | drm_hwcomposer (5743961) | `advise` / `DriverProfile` |
| --- | --- | --- |
| Form | C++ inside an Android HWC service; input is SurfaceFlinger layers (`HwcLayer`, `ICompositorDisplay`); read from source (2026-11-29) | Rust `no_std` function over `Frame` and `Capabilities`, C entry `ce_advise`; no dependency, no allocation (`advise.rs` header, `docs/advisory-planner-design.md`) |
| Licence | Apache-2.0 (`NOTICE`, headers) | Apache-2.0 (this repository's offered code, `NOTICE`) |
| Layer-to-plane step | forward single pass, first fitting plane, no backtracking (`LayerToPlaneJoiningPlan.cpp`), after the composition is chosen | backtracking search with per-plane static rejection reasons (`planner.rs`); `advise` runs it per candidate |
| Which layers get composed | default: one contiguous range, widened by a sliding window over pixel operations; mapper mode: all but cursor, bottom and one leftover | one contiguous run, shortest first, lower first, first accepted wins; does not rank by cost (`advise.rs` header) |
| Cost model | GPU pixel operations (`CalcPixOps`) for the default planner's window choice; not measured as a predictor | none; explicitly not ranked by cost or power |
| TEST_ONLY | called inside the planner through `ICompositorDisplay::TestComposition`; at most about three (default) or six (mapper) per frame by code path; fixed by structure | optional caller closure (`plan_with` accept, `DisplayBackend::check`); capped by `SearchLimits { steps: 20 000, backend_checks: 32 }`; `advise` is stateless and does not commit |
| Fallback | whole-frame client with a reason enum (`FlattenReason`); partial client ranges | `Placement::{Plane, Compose, Hidden}` per layer with `Blocker::{Static, Combination, Backend, Clip, Budget}` and per-layer `RejectReasons` |
| Per-layer reason returned | no, one frame-level reason | yes, per layer (`LayerAdvice`) |
| Shared plane resources | not modelled (plane count only; TODO in source) | `ResourceGroup { consumers, planes, capacity }`, filled by `DriverProfile` for `Imx95Dpu`, `Rk3588Vop2`, `Vc4*` |
| Per-driver data | code: `IntelValidateMapping`, `MtkValidateMapping`, `kClientDevices`, SDM backend; selected by DRM driver name | data: `DriverProfile` variants and `Capabilities` (formats and modifiers, scaling, max source, alpha, blend, transforms, zpos, whole-output flag per plane) |
| Scaling and size limits | in code, Intel only; generic path checks none | in `PlaneCaps` per plane (`scaling`, `max_source`) |
| Formats | `IsFormatSupported` by fourcc; no modifier check in `IsValidForLayer` | format/modifier pairs per plane (`PlaneCaps::formats`) |
| Cursor | special-cased: cursor plane probed by TEST_ONLY, cursor layer kept at top | no cursor special case in `advise` (**inferred** from the `Placement` model; planes have a `kind`) |
| Multiple outputs / leased planes | one pipeline per connector, planes bound to the pipeline (`BindPipeline`); lease is not mentioned in what was read | `Capabilities::planes` "lists only the planes the lease actually grants" (`caps.rs`) |
| State between frames | `ShortCircuitor`, `FlatteningController`, layer-caching and frame-time history | none: stateless by design (`docs/advisory-planner-design.md` §0) |
| Deterministic | not assessed (`IsUnderlayHotspot` reads a clock) | deterministic by construction (`advise.rs` header); property tested in this repository |
| Runtime, memory, GPU saving | **not measured** | **not measured** against it; host timing only exists for `advise` itself in other records |
| Quality of the plane choice | **not measured** | **not measured** against it; no cross-check against drm_hwcomposer exists |

## 8. What this does and does not support

All **inferred** unless a row above says otherwise.

- It supports: drm_hwcomposer is a reuse candidate only for Android, because its input and policy are SurfaceFlinger's (layer types, caching alpha convention, `Composition.aidl` rule). Its planner is not separable as a library from `HwcDisplay`, `HwcLayer` and `ICompositorDisplay` in what was read.
- It supports: per-driver knowledge there is code selected by driver name, with plane count as the only generic resource model; this project keeps it as capability data and models shared resources. Whether the data form is better for upstream use is a judgement, not a measurement.
- It does not support: any claim that `advise` composes fewer layers, runs faster, uses less memory or saves GPU work. Those are **not measured**; there is no common test scene run through both.
- It does not cover: Qualcomm's SDM backend and the unit tests, which were not read.
- Licence is no obstacle to reading or to mutual awareness; both are Apache-2.0.

## 9. Not read, to read before relying on this

1. `backend/SdmBackend.cpp` and `backend/sdm/`.
2. The tests (`GenericLayerMapperCompositionPlannerTest.cpp`, `IntelMappingValidatorTest.cpp`) as possible reusable scene cases for a cross-check.
3. `FlatteningController` and `ShortCircuitor`, which decide the early exits.
4. `hwc/HwcDisplay.cpp` beyond `TestComposition`, to see what `GetOrderLayersByZPos` includes and when `ValidateDisplay` runs per frame.
