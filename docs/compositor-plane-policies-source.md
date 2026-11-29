# KWin and Mutter plane policies: source read

Status (2026-11-29): both compositors were cloned at their release tags and the plane-assignment and TEST_ONLY paths were read. The read is a targeted one (the files named below), not a line-by-line audit of either project. Neither project uses libliftoff.

Tags: **read from source (2026-11-29)** (file and function read at the pinned commit), **inferred** (reasoning from what was read), **observed** (a command run on this host on the date given), **not measured**. File paths are relative to each repository root. No performance claim is made anywhere: every such statement is **not measured**.

## 1. Pinned versions

**Observed (2026-11-29)** with `git ls-remote --tags` and `git clone --depth 1 --branch <tag>` on this host.

| Project | Repository | Release tag | Commit | Note |
| --- | --- | --- | --- | --- |
| KWin | `https://invent.kde.org/plasma/kwin` | `v6.8.3` | `3e528155d822d41285a509d09751a88fa956267f` | Annotated tag (tag object `495f813641e48438ff75224376959d94dcf99163`). `git rev-parse HEAD` of the clone gave the commit shown. Newest `v6.8.x` tag on 2026-11-29. |
| Mutter | `https://gitlab.gnome.org/GNOME/mutter` | `51.1` | `9134e3a5869ce232bf95b77519005865747ba603` | Annotated tag (tag object `d5ebd031dd4387455a4a7bdc0ae3d7bb9d7a8f4b`; an earlier version of this file wrongly listed that tag object as the commit). `git rev-parse HEAD` of the clone gave the commit shown (checked 2026-11-29). Newest `51.x` release tag on 2026-11-29. |

## 2. KWin v6.8.3

All **read from source (2026-11-29)** unless marked inferred.

**Own logic, no libliftoff.** `grep -i liftoff` over the whole KWin tree at the tag finds no file.

**Plane kinds as layers.** `src/backends/drm/drm_layer.cpp:planeToLayerType` maps a DRM overlay plane to `OutputLayerType::GenericLayer`, the primary plane to `Primary`, and the cursor plane to `CursorOnly` in a virtual machine and to `EfficientOverlay` otherwise. So KWin does use overlay planes, as a list of layers sorted by `maxZpos`.

**Which surfaces become candidates.** `src/scene/workspacescene.cpp:WorkspaceScene::layerCandidates(maxTotalCount)` returns the items to try on their own layers. Its comment lists the cases: composited scene only, fullscreen direct scanout, overlay direct scanout (scene plus overlays above), underlay direct scanout, mixed. It returns just the scene container if `effects->blocksDirectScanout()`. The cursor is always the highest-priority overlay candidate (the `fallback` lambda of that function).

**Assigning candidates to planes.** `src/compositor.cpp:assignLayers` walks candidate items and layers top to bottom, skipping a layer whose zpos range does not fit, a `CursorOnly` layer for a non-cursor item, and a layer whose `recommendedSizes()` does not fit the item size. It then forces the primary plane into use by swapping a layer out for it. It is a greedy walk, not a search over combinations (**inferred** from the code shape).

**Per-item scanout eligibility.** `src/compositor.cpp:prepareDirectScanout` rejects an item with no dmabuf, a buffer from a GPU other than the scanout (or compatible render) device, failing `layer->earlyScanoutChecks()`, or a format and modifier missing from `supportedDrmFormats()` (the async list when tearing), or a failed `importScanoutBuffer`. `src/scene/scene.cpp:ItemTreeView::scanoutCandidate` refuses a surface item with visible child items.

**Overlays are gated per driver.** `src/compositor.cpp:Compositor::composite` sets `overlaysAllowed` from `DrmOutput::recommendsOverlayUse` (`src/backends/drm/drm_output.cpp`), which on a release version returns true only for i915 and Intel Xe, and for any non-Nvidia GPU on a development version (patch version 80 or more). The code comment names slow atomic tests with overlays on some amdgpu hardware and "more severe issues" on Nvidia. An environment variable (`m_allowOverlaysEnv`) overrides it.

**Testing a configuration.** `src/compositor.cpp:Compositor::setupLayers` ends with `backendOutput->testPresentation(frame)`. `src/backends/drm/drm_output.cpp:DrmOutput::testPresentation` calls `DrmPipeline::testPresent` (`src/backends/drm/drm_pipeline.cpp`), which runs `commitPipelinesAtomic` in `CommitMode::Test` over the full state with all planes. `src/backends/drm/drm_commit.cpp:DrmAtomicCommit::test` issues the commit with `DRM_MODE_ATOMIC_TEST_ONLY | DRM_MODE_ATOMIC_NONBLOCK` (`testAllowModeset` adds `ALLOW_MODESET` when a modeset is pending). Presentation mode is also downgraded on failure (adaptive async, then adaptive sync, then vsync).

**Fallback when the test fails.** `Compositor::composite` first tries the ideal assignment, then "fallback 1" (composited scene plus hardware cursor), then "fallback 2" (primary plane only, with a comment "this must always work", enforced by `Q_ASSERT`). It retests after each step. The retry is a fixed three-step ladder, not a search for which layer to drop (**inferred**).

**Legacy (non-atomic) path.** `DrmPipeline::testPresent` returns success without a test when atomic modesetting is unavailable ("we can do nothing but hope for the best").

## 3. Mutter 51.1

All **read from source (2026-11-29)** unless marked inferred.

**Own logic, no libliftoff.** `grep -i liftoff` over the whole Mutter tree at the tag finds no file.

**Planes used: primary and cursor only.** `src/backends/native/meta-crtc-kms.c` has `META_KMS_PLANE_TYPE_OVERLAY` cases in the plane-assignment helpers that end in `g_assert_not_reached ()` (the function checking whether a plane is assigned and `crtc_assigned_plane`). Only primary and cursor planes are assigned per CRTC. The overlay type exists in the KMS layer (`meta-kms-plane.c`, `meta-kms-impl-device.c`) but no overlay assignment is made by this code (**inferred** from those assertions; a full search for every overlay use was not done).

**Direct scanout is whole-view, on the primary plane.** `src/compositor/meta-compositor-view-native.c:meta_compositor_view_native_maybe_assign_scanout` calls `find_scanout_candidate` and then `try_assign_next_scanout`. `find_candidate` (same file) takes the top window actor only and rejects: unredirect inhibited, no top window actor, window-actor effects or transitions in progress, no paint box, and a paint box that does not equal the view rectangle. `find_scanout_candidate` then rejects: the debug flag `META_DEBUG_PAINT_DISABLE_DIRECT_SCANOUT`, overlapping software cursors, a non-KMS CRTC, no onscreen framebuffer, `meta_onscreen_native_supports_direct_scanout` false (a secondary GPU), a stage view with shadow framebuffer, a surface colour state needing mapping to the output's, and an unsupported YUV colour model.

**Surface and buffer checks.** `src/wayland/meta-wayland-surface.c:meta_wayland_surface_try_acquire_scanout` rejects a missing buffer or buffer with zero use count, and a buffer transform that differs from the view transform; it computes source and destination rectangles and passes them on. `src/wayland/meta-wayland-dma-buf.c:meta_wayland_dma_buf_try_acquire_scanout` checks that the CRTC supports the format and modifier (via `crtc_supports_modifier`, preferring the opaque substitute format), imports a GBM buffer object, and wraps it as a `CoglScanout`.

**Testing a configuration.** `src/backends/native/meta-onscreen-native.c:meta_onscreen_native_is_buffer_scanout_compatible` builds a `MetaKmsUpdate`, assigns the primary plane with `assign_primary_plane`, and posts it synchronously with `meta_kms_device_process_update_sync (..., META_KMS_UPDATE_FLAG_TEST_ONLY)`; it returns true only for `META_KMS_FEEDBACK_PASSED`. `meta-kms-impl-device-atomic.c` turns that flag into `DRM_MODE_ATOMIC_TEST_ONLY` (around line 1280). The dma-buf and generic buffer paths (`meta-wayland-dma-buf.c`, `meta-wayland-buffer.c`) call this check before returning a scanout.

**Failure handling.** If the test fails, no scanout is acquired ("Could not acquire scanout" in `try_assign_next_scanout`) and the view is composited as usual. If a real direct-scanout page flip later fails, `scanout_result_feedback` in `meta-onscreen-native.c` logs a warning, calls `cogl_scanout_notify_failed`, and schedules a full redraw.

**Cursor plane.** `src/backends/native/meta-kms-cursor-manager.c` (`maybe_update_cursor_plane`) assigns the cursor buffer to the CRTC's cursor plane in a separate update; its update filter skips `META_KMS_UPDATE_FLAG_TEST_ONLY` updates (`update_filter_cb`). `meta-cursor-renderer-native.c` uses the assigned cursor plane (`meta_crtc_kms_get_assigned_cursor_plane`).

## 4. `composition_core::advise` for comparison

All **read from source (2026-11-29)** in this tree (`crates/composition-core/src/advise.rs`, `docs/advisory-planner-design.md`):

* `advise` (`advise.rs:273`) takes a `Frame`, `Capabilities`, a `BufferLookup`, `AdviseOptions` and a caller closure `accept(&Plan, Option<usize>) -> Verdict`. It never commits and keeps no state between calls; the same input gives the same advice.
* The model of composition is one contiguous run of layers in stacking order that the caller draws into one buffer of its `ComposeTarget`. The search tries the frame as it is, then every contiguous run in order of increasing length, lower runs first, and stops at the first the planner and the closure accept (module comment, `advise.rs` lines 9 to 17).
* Per layer it answers `Placement` (plane, compose, hidden) and a `Blocker` (`Static`, `Combination`, `Backend`, `Clip`, `Budget`; `advise.rs:63`).
* The closure is where a caller puts a TEST_ONLY commit; with `|_, _| Verdict::Accept` the answer is the pure planner answer.
* Work is bounded by `AdviseOptions` (`max_candidates`, `SearchLimits.steps`, `SearchLimits.backend_checks`; `advise.rs:206`).
* It does not rank by cost or power; a promoted layer between two composed layers cannot be expressed.

## 5. Comparison table

KWin and Mutter columns are **read from source (2026-11-29)** as in sections 2 and 3; the `advise` column as in section 4. The last row and every performance or quality statement are **not measured**.

| Aspect | KWin v6.8.3 | Mutter 51.1 | `composition_core::advise` |
| --- | --- | --- | --- |
| Uses libliftoff | No | No | No (own search, no dependencies) |
| Planes used | Primary, overlay (gated per driver), cursor | Primary (direct scanout of one surface) and cursor; no overlay assignment found | Any plane in `Capabilities`, with zpos |
| Candidate selection | `layerCandidates` picks items (overlay, underlay, fullscreen, cursor); `assignLayers` assigns greedily by zpos and size | One candidate only: the top window, if it covers the whole view | Whole frame first, then contiguous composed runs, shortest first |
| Rejection reasons | Early return in `prepareDirectScanout`; no per-layer reason report | Debug topic messages ("No direct scanout candidate: ...") | Per-layer `Blocker` and `reasons` in the result |
| Configuration test | Atomic `TEST_ONLY` of the full pipeline state (`DrmAtomicCommit::test`) | Atomic `TEST_ONLY` of a primary-plane-only update (`meta_onscreen_native_is_buffer_scanout_compatible`) | Caller closure `accept`, meant for `TEST_ONLY`, bounded by `backend_checks` |
| Fallback on test failure | Fixed ladder: scene plus cursor, then primary only | Composite the view (no scanout) | Next candidate run, up to `max_candidates` |
| State between frames | Keeps overlay views and cursor timers per output (read in `Compositor::setupLayers`) | Per-frame scanout assignment on the stage view | None (stateless) |
| Offers a standalone advisory call | No (inside the compositor loop) | No (inside the compositor loop) | Yes (`advise`, `ce_advise`) |
| Speed, plane utilisation, power | not measured | not measured | not measured |

**Inferred** reading for the WP5 argument about where an advisory planner could sit: both compositors embed their plane policy and TEST_ONLY retry in the render loop, so the natural insertion point is the candidate-to-plane assignment step (`assignLayers` in KWin; the single-candidate check in Mutter), with the compositor's own TEST_ONLY test supplied as the `accept` closure. This is an inference from the read code, not something either project has said or accepted. No upstream acceptance is promised or implied.

## 6. What this file does not show

* Anything about KWin or Mutter at other versions, or about their GPU-vendor-specific handling beyond what is quoted above.
* Whether Mutter has overlay-plane work elsewhere in its tree (only the native backend files named here were read).
* Any performance, power or quality comparison with `advise`: **not measured**.
