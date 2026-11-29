# wlroots and libliftoff: how a compositor library uses libliftoff (source read, WP5)

Source for [`wp5-proposal.md`](wp5-proposal.md), SoW §4.1 "why not reuse
libliftoff": what a real libliftoff user does with it, set against this
repository's `composition_core::advise` and `plan`.

Tags used: **read from source (2026-11-29)** for facts read in the wlroots
tree at the pin below or in this repository's tree at the integration tip
`fe238a7`; **inferred** for conclusions drawn from those reads; **not
measured** for anything about time, memory or frame rate. No board, no
compositor run and no build were involved.

## 0. Pin and scope

**read from source (2026-11-29)**

| Item | Value |
|---|---|
| Repository | `https://gitlab.freedesktop.org/wlroots/wlroots.git` |
| Tag | `0.20.2` (newest release tag in `git ls-remote --tags` on 2026-11-29; `meson.build` says `version: '0.20.2'`, `license: 'MIT'`) |
| Tag object | `7621df59d572696a09979cff03615fa51c893f24` |
| Commit | `d783533489e1f75d6886c2ab5c5960090ef268f8` (`git rev-parse HEAD` after checking out the tag) |
| Fetch | shallow fetch of the tag into the project's dependency cache, outside the working tree |
| Files read in full | `backend/drm/libliftoff.c`, `include/backend/drm/iface.h`, `include/wlr/types/wlr_output_layer.h` |
| Files read in part | `backend/drm/drm.c` (interface choice, layer create/destroy, `drm_connector_set_pending_layer_fbs`, `drm_connector_prepare`, `drm_connector_commit_state`, `drm_commit`), `backend/drm/meson.build`, `meson.options`, `subprojects/libliftoff.wrap`, `examples/output-layers.c` (grep), `types/output/output.c` (layer check), `types/scene/wlr_scene.c` (grep) |
| This repository | `crates/composition-core/src/advise.rs`, `crates/composition-core/src/planner.rs` (public items and doc comments), [`advisory-planner-design.md`](advisory-planner-design.md) §6 |

Not read: libliftoff's own sources. Statements about what libliftoff does
inside `liftoff_output_apply` come from [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md)
(libliftoff `c4226a7`) and are marked as such. Which libliftoff version a
wlroots 0.20.2 build links is not fixed by wlroots (section 1).

## 1. Build-time integration

**read from source (2026-11-29, wlroots 0.20.2)**

- `meson.options`: `option('libliftoff', type: 'feature', value: 'auto')`.
  `meson.build` lists `'libliftoff': false` in its default feature table.
- `backend/drm/meson.build`: `dependency('libliftoff', version: '>=0.4.0',
  fallback: 'libliftoff', required: get_option('libliftoff'))`. If found,
  `libliftoff.c` is compiled and `HAVE_LIBLIFTOFF_0_5` is set when the
  version is `>= 0.5.0`.
- `subprojects/libliftoff.wrap`: `wrap-git` with `revision = HEAD`, so the
  fallback build takes libliftoff's current default branch, not a pinned
  commit.
- `include/backend/drm/iface.h`: the DRM backend has three implementations of
  `struct wlr_drm_interface { init, finish, commit }`: `atomic_iface`,
  `legacy_iface` and `liftoff_iface`.

## 2. When libliftoff is used at all

**read from source (2026-11-29, wlroots 0.20.2)**

`backend/drm/drm.c:check_drm_features` picks the interface:

1. `WLR_DRM_FORCE_LIBLIFTOFF` set: with `HAVE_LIBLIFTOFF`, set
   `DRM_CLIENT_CAP_ATOMIC` and use `liftoff_iface`; without it, log
   "libliftoff interface not available" and fail.
2. else `WLR_DRM_NO_ATOMIC`: `legacy_iface`.
3. else atomic cap refused: `legacy_iface`.
4. else `atomic_iface`.

So libliftoff is **opt-in by environment variable**; the default on an atomic
driver is `atomic_iface`. `backend/drm/atomic.c` contains no reference to
output layers (grep for `layer`), and `drm_connector_set_pending_layer_fbs`
returns `true` without doing anything when `crtc->liftoff` is NULL
("libliftoff is disabled").

**inferred:** on the default interface every output layer stays
`accepted == false` (`types/output/output.c` resets `accepted` to `false`
before the backend runs), so the compositor composites them all. Plane
offload of extra layers in wlroots 0.20.2 exists only through libliftoff.

`types/scene/wlr_scene.c` (grep for `wlr_output_layer`: no hit) does not use
output layers; its offload path is single-buffer direct scan-out of the top
entry onto the primary plane (`scene_entry_try_direct_scanout`). The only
in-tree user of the output-layer API found by grep is
`examples/output-layers.c`. **inferred:** a compositor built on the scene
graph gets no multi-plane offload from wlroots 0.20.2 even with libliftoff
forced, unless it drives `wlr_output_layer` itself.

## 3. Liftoff devices, planes, outputs and layers

**read from source (2026-11-29, wlroots 0.20.2)**

| What | Where | How |
|---|---|---|
| Device | `backend/drm/libliftoff.c:init` | `liftoff_device_create(fcntl(drm->fd, F_DUPFD_CLOEXEC, 0))`: libliftoff gets its own duplicate of the DRM fd. Log level set to `LIFTOFF_DEBUG` with a `TODO: lower log level`, routed to `wlr_log` by `log_handler` |
| Planes | `libliftoff.c:init`, `libliftoff.c:register_planes_for_crtc` | `liftoff_plane_create(drm->liftoff, plane->id)` per plane, one by one (not `liftoff_device_register_all_planes`). Planes with `initial_crtc_id != 0` (in use by another CRTC at start) are skipped in `init` and registered only at the first modeset of that CRTC, from `commit` when `state->modeset` |
| Outputs | `libliftoff.c:init` | `liftoff_output_create(drm->liftoff, crtc->id)` per CRTC (not per connector) |
| Composition layer | `libliftoff.c:init` | one `liftoff_layer_create` per CRTC, passed to `liftoff_output_set_composition_layer` |
| Primary layer | `libliftoff.c:init` | a separate `liftoff_layer_create` for `crtc->primary` |
| Cursor layer | `libliftoff.c:init` | a separate `liftoff_layer_create` for `crtc->cursor`, if the CRTC has one |
| Compositor layers | `backend/drm/drm.c:get_or_create_layer`, called from `drm_connector_set_pending_layer_fbs` | one `liftoff_layer_create(crtc->liftoff)` per `wlr_output_layer`, created lazily on the first commit that names it, kept as an addon of the `wlr_output_layer`, destroyed in `layer_handle_addon_destroy` |
| Teardown | `libliftoff.c:finish` | destroys primary, cursor and composition layers and the output per CRTC, then every plane, then the device |

The primary buffer is given to libliftoff **twice**: `add_connector` calls
`set_plane_props` with the same `primary_fb` and viewport for both
`crtc->primary->liftoff_layer` and `crtc->liftoff_composition_layer`, and sets
the same `FB_DAMAGE_CLIPS` and `IN_FENCE_FD` on both.

## 4. How the layers of an output are built per commit

**read from source (2026-11-29, wlroots 0.20.2)**

`libliftoff.c:add_connector` (per connector of the commit, when active):

- Connector and CRTC properties (`CRTC_ID`, `link-status` on modeset,
  `content type`, `MODE_ID`, `ACTIVE`, `GAMMA_LUT`, `VRR_ENABLED`) are added
  straight to the `drmModeAtomicReq`, not through libliftoff.
- Primary and composition layers: `zpos` 0, `SRC_*` in 16.16 fixed point,
  `CRTC_*`, `FB_ID` (`set_plane_props`).
- Compositor layers (only if the commit has `WLR_OUTPUT_STATE_LAYERS`):
  `set_layer_props(drm, layer_state, i + 1, ...)`, so the **z position is the
  index in the compositor's array plus one**. Properties set: `FB_ID` (0 for a
  layer with no buffer), `zpos`, `CRTC_X/Y/W/H`, `SRC_X/Y/W/H` (whole buffer
  if the source box is empty), `FB_DAMAGE_CLIPS` (a blob per layer, destroyed
  after the commit). If the buffer exists but could not be imported as a DRM
  FB (`pending_fb == NULL`), `liftoff_layer_set_fb_composited` marks it as
  needing composition without trying planes.
- Cursor: if visible, `zpos = wl_list_length(&crtc->layers) + 1` (above all
  compositor layers), else `FB_ID` 0.
- Inactive connector: `FB_ID` 0 on primary and cursor.

The `zpos` values are libliftoff layer properties; whether and how
libliftoff programs a plane's `zpos` is libliftoff's business. Per
[`libliftoff-api-mapping.md`](libliftoff-api-mapping.md) (libliftoff
`c4226a7`, partly second hand) libliftoff reads a layer's `zpos` to order
layers but does not program the plane `zpos` itself.

## 5. When `liftoff_output_apply` is called, TEST_ONLY and fallback

**read from source (2026-11-29, wlroots 0.20.2)**

`libliftoff.c:commit(drm, state, page_flip, flags, test_only)` is the only
caller:

1. Adds `DRM_MODE_ATOMIC_TEST_ONLY` if `test_only`, `ALLOW_MODESET` on
   modeset, `NONBLOCK` if requested.
2. Per connector: `register_planes_for_crtc` on modeset, then
   `drm_atomic_connector_prepare`.
3. `drmModeAtomicAlloc`, then `add_connector` per connector.
4. Per connector: `liftoff_output_apply(crtc->liftoff, req, flags, NULL)`
   (four arguments with libliftoff ≥ 0.5, three before). A non-zero return
   ends the commit (`goto out`), logged at debug level for a test and error
   level otherwise.
5. If the cursor layer `liftoff_layer_needs_composition`, the commit fails
   ("Failed to scan-out cursor plane"). The cursor is never composited.
6. One `drmModeAtomicCommit(drm->fd, req, flags, page_flip)` with the
   caller's flags: a real test-only commit when `test_only`, the page flip
   otherwise.
7. Only when the commit succeeded and was not a test:
   `drm_atomic_connector_apply_commit` and `connector_update_layers_feedback`,
   which sets each compositor layer's `accepted =
   !liftoff_layer_needs_composition(...)` and, for a layer not accepted,
   `update_layer_feedback` (section 6). Otherwise
   `drm_atomic_connector_rollback_commit`.

So `liftoff_output_apply` runs on **every** commit and every
`wlr_output_test_state`, test or not, with the same request built from
scratch each time (`drm.c:drm_connector_commit_state` → `drm_commit` →
`iface->commit`). wlroots itself has **no retry loop**: the search over plane
combinations (each tried with a TEST_ONLY commit) is inside
`liftoff_output_apply` (per [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md),
`c4226a7`), and wlroots passes `NULL` options, so libliftoff's default
deadline applies.

Fallback to composition is split between three parties:

- **libliftoff** decides which layers did not get a plane
  (`needs_composition`) and puts the composition layer (the primary buffer)
  on a plane;
- **the wlroots backend** reports it through `accepted` after a real commit,
  and refuses the whole commit if the cursor did not fit;
- **the compositor** (pattern of `examples/output-layers.c` and the contract
  in `wlr_output_layer.h`) builds the layers, calls `wlr_output_test_state`,
  renders the layers whose `accepted` is false into the primary buffer, then
  calls `wlr_output_commit_state`.

**inferred:** in 0.20.2 the `accepted` flags are only written after a
successful non-test commit (step 7), while `wlr_output_layer.h` says they are
populated after `wlr_output_test_state` too. A caller that reads `accepted`
right after a test with `liftoff_iface` sees the `false` that
`types/output/output.c` wrote before the backend ran. Whether this is a bug
or intended was not checked against wlroots' issue tracker. Also inferred:
the primary buffer that the compositor renders must already contain the
composited layers at the time of the commit, because the same request is
both the test and the commit; there is no second round in which wlroots asks
libliftoff again after the compositor has re-rendered.

## 6. Priorities and feedback

**read from source (2026-11-29, wlroots 0.20.2)**

- wlroots sets **no layer priority**. The only `priority` in
  `backend/drm/libliftoff.c` is the log priority (`liftoff_log_set_priority`,
  `log_handler`). Per [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md)
  the libliftoff header at `c4226a7` has no public priority setter; its
  internal priority follows how often a layer's `FB_ID` changes. wlroots
  feeds it only through the `FB_ID` it sets each commit.
- The ordering input wlroots gives is the `zpos` per layer (section 4).
- Feedback for layers that were not accepted
  (`libliftoff.c:update_layer_feedback`): for every plane,
  `liftoff_layer_is_candidate_plane(layer, plane)`; if the candidate set
  changed since last time, the union of the formats and modifiers of the
  candidate planes is emitted as a `wlr_output_layer_feedback_event` with the
  DRM device's `dev_t`, so a client can reallocate its buffer in a format a
  plane takes. No reason is given for why the layer did not fit.

## 7. Comparison with `composition_core::advise` and `plan`

**read from source (2026-11-29)** for both columns (wlroots 0.20.2 at
`d783533`; this repository at `fe238a7`: `advise.rs`, `planner.rs` doc
comments and signatures, [`advisory-planner-design.md`](advisory-planner-design.md)
§6). The last column is **inferred** unless it says otherwise.

| Point | wlroots 0.20.2 + libliftoff | `advise` / `plan` (this repository) | Difference (inferred) |
|---|---|---|---|
| Who owns the DRM fd and the atomic request | libliftoff has a dup of the fd (`libliftoff.c:init`); wlroots builds the `drmModeAtomicReq`, libliftoff adds plane properties to it in `liftoff_output_apply`, wlroots commits | Neither owns an fd or builds a request. `advise(frame, caps, buffers, options, accept)` and `plan_with(frame, caps, buffers, limits, accept)` take a capability snapshot; the caller's `accept` closure does the TEST_ONLY commit if it wants one | advise is a pure function over data; libliftoff is a stateful object bound to a device. advise can run without a device (host tests); libliftoff cannot plan without its test commits |
| Objects | device, plane per KMS plane, output per CRTC, layer per compositor layer plus primary, cursor and composition layers (section 3) | No objects: one `Frame` of up to `MAX_LAYERS` layers, one `Capabilities`, one `BufferLookup` per call; `Advice` and `Plan` are `Copy` values in fixed arrays | Lifetimes to manage in libliftoff (create, register planes late, destroy); none in advise |
| When planning runs | On every test and every commit, inside `liftoff_output_apply` (section 5) | When the caller calls `advise` (before rendering) or `plan` (before presenting) | Same "per frame" moment; advise is meant to be asked before rendering, wlroots asks libliftoff with the already rendered primary |
| TEST_ONLY retries | Inside libliftoff, once per tried combination, under a default deadline (`NULL` options); wlroots adds one more test or real commit of the whole request | `accept` is called for each legal assignment; `Verdict::TryNext` continues, `GiveUp` stops; bounded by `SearchLimits { steps, backend_checks }` (defaults 20 000 / 32) and `max_candidates`; counts reported in `Advice::candidates()` and `backend_checks()` | Bound by count in advise, by wall-clock in libliftoff (per the mapping doc). How many test commits either makes on a real driver: **not measured** |
| Fallback to composition | Any subset of layers may be "needs composition"; the compositor renders them into the primary; the composition layer stays on a plane | One contiguous run of layers in stacking order is composed into one buffer of `ComposeTarget`, which `advise` plans as a full-output layer (`Advice::compose`, `compose_run`); "a promoted layer between two composed ones cannot be expressed" (`advise.rs` module doc; design §6.1) | libliftoff's model is more general; advise's is narrower and deterministic. Whether that costs planes on real scenes: **not measured** (WP5-04/06) |
| Frame refused entirely | With `NULL`/failed apply the commit fails; with the cursor not on a plane the commit fails | `compose: None` → every shown layer `Placement::Compose`, no target (design §6.13); with a target that fits nowhere → `AdviceError::NoComposePlane`; `plan` → `PlanError` | advise reports it as data; wlroots as a failed commit |
| Cursor | Must be on a plane or the commit fails | No cursor concept; a cursor is a layer like any other | — |
| Reasons for refusal | None to the compositor; `wlr_output_layer_feedback_event` gives candidate-plane formats only | `LayerAdvice { placement, blocker, reasons }`: `Blocker::{Static, Combination, Backend, Clip, Budget}` and `RejectReasons` bits | advise says why; wlroots says which formats might help. These are complementary, not substitutes |
| Priority | None set by wlroots; libliftoff's internal priority follows `FB_ID` update rate (per the mapping doc) | None: "minimal composed-layer count; ties go to the lowest stacking run; no per-layer priority" (design §6.3) | Neither has a caller-weighted priority; libliftoff adapts to update rate, advise is fixed by position |
| State across frames | libliftoff keeps the previous allocation per output (reuse, per the mapping doc); wlroots keeps the candidate-plane set per layer for feedback | Stateless; "the same input always gives the same advice" (`advise.rs`, design §6.8) | Reuse across frames exists only on the libliftoff side; its benefit is **not measured** here |
| z-order input | `zpos` = array index + 1, cursor on top, primary/composition at 0 | `Layer::z_order`, ties in frame order; `Assignment::zpos` is a planned value the backend programs | advise plans plane `zpos`; libliftoff (per mapping doc) does not program it |
| Geometry | `SRC_*`, `CRTC_*` passed through; clipping left to the kernel test | Layers clipped to the output first; unclippable → `Blocker::Clip`; off-output → `Placement::Hidden` (`planner.rs` module doc) | advise checks geometry before any test commit |
| Capability knowledge | KMS properties and formats only; scaling and size limits left to the test commit (per mapping doc) | `Capabilities` (formats, modifiers, scaling, size, zpos ranges) per `DriverProfile` data | advise can refuse without a test commit; it is only as right as the profile data |
| Licence | wlroots MIT (`meson.build`); libliftoff MIT (per the mapping doc) | Apache-2.0 | Offering code to either needs the licence decision recorded in [`wp5-proposal.md`](wp5-proposal.md) |
| Default enablement | Off unless `WLR_DRM_FORCE_LIBLIFTOFF` (section 2) | Not in any compositor | — |

## 8. What this means for SoW §4.1

**inferred** from sections 2 to 7 (2026-11-29):

- A wlroots compositor that wants multi-plane offload today must force
  libliftoff with an environment variable and drive `wlr_output_layer`
  itself; the scene graph does not. So "reuse libliftoff" in a wlroots
  context means a path that wlroots ships switched off.
- The wlroots integration uses libliftoff as a black box with no reasons and
  no priorities, and it cannot ask "what should I render?" before rendering:
  it learns the answer after the commit. `advise` answers that question
  before rendering, with reasons. This is a difference of contract, not a
  measured advantage.
- Every performance aspect (number of TEST_ONLY commits, planning time,
  planes used on real scenes, power) is **not measured** for either side in
  this read. The comparison that would measure it is WP5-04/06 on board data.

## 9. Limits of this read

**read from source (2026-11-29)** for what was and was not read:

- libliftoff's `.c` files were not read here; every libliftoff-internal fact
  is second hand via [`libliftoff-api-mapping.md`](libliftoff-api-mapping.md).
- The libliftoff version a wlroots 0.20.2 build uses is not fixed by wlroots
  (`>= 0.4.0`, fallback wrap at `HEAD`).
- Downstream compositors (sway, labwc, others) were not read; whether any of
  them drives `wlr_output_layer` is open.
- wlroots' issue tracker was not read; the `accepted`-after-test point in
  section 5 is an inference from the source only.
- Nothing was built or run; nothing about time, memory or frame rate is
  claimed (**not measured**).
