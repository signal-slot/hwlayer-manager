# libliftoff's test suite, read for a WP5-04 cross-check

Written 2026-11-29. **This is a reading, not a result.** No test was built or run, no cross-check code was written, and nothing here was measured. It lists libliftoff's test cases and says which of them a WP5-04 cross-check could reuse as frames. It changes neither `docs/wp5-04-crosscheck-plan.md` nor `docs/liftoff-crosscheck-report.md`.

Tags: **read from source (2026-11-29)** (a file at the pinned commit, read in this item), **inferred** (a conclusion from that reading or from this repository's documents), **not measured**. Dates are YYYY-MM-DD.

## 0. Pin, and what was and was not read

| Item | Value | Tag |
| --- | --- | --- |
| Repository | `https://gitlab.freedesktop.org/emersion/libliftoff` (MIT, per `docs/libliftoff-crosscheck.md`) | read from source (2026-11-29), `refs/remotes/origin/*` and `refs/tags/*` of the local clone |
| Latest release tag | `v0.5.0`; annotated tag object `b48e8e68b04ce692a87198c526e624487174c502`, **commit `8b08dc1c14fd019cc90ddabe34ad16596b0691f4`** | read from source (2026-11-29), `packed-refs` of the clone (the tags are `v0.1.0`, `v0.2.0`, `v0.3.0`, `v0.4.0`, `v0.4.1`, `v0.5.0`; `v0.5.0` is the highest) |
| Commit the test files were read at | `c4226a79b7a52f59bb51789b1eda112658609125` (`c4226a7`), the `master` of the clone; its `meson.build` says version `0.6.0-dev` | read from source (2026-11-29), `HEAD` and `refs/remotes/origin/master` of the clone |
| Same commit as the cross-check pin | yes: `docs/libliftoff-crosscheck.md` and `tools/liftoff-crosscheck/build-liftoff.sh` pin `c4226a7` | read from source (2026-11-29) |

**How the first reading was done, stated plainly.** The item asked for a clone at the latest release tag into `$TMPDIR`. On 2026-11-29 `git clone` and every `git` command on the existing clone in the dependency cache were refused, so the tests were read without switching to `v0.5.0`; the tag comparison was made on 2026-11-30 (below). The first reading was: the tag and its commit id were read from `packed-refs` of the existing clone (`<dependency cache>/hwlayer-manager/libliftoff`), and the test files were read from that clone's working tree, which is at `c4226a7` (`master`, version `0.6.0-dev`). Consequences:

- The tag and commit ids above are exact (read from the clone's refs). They were not re-fetched from the remote.
- **Checked 2026-11-30, read from source, in a fresh clone** (`git diff --stat v0.5.0 c4226a7 -- test`, `git rev-parse v0.5.0^{commit}`, `git merge-base --is-ancestor`): `v0.5.0` resolves to `8b08dc1c14fd019cc90ddabe34ad16596b0691f4` (confirms the id above) and is an **ancestor** of `c4226a7`. `test/meson.build` is **identical** at both, so the 57 case names and the file list are the same at the tag. Six files differ (58 insertions, 15 deletions): `bench.c`, `test_alloc.c`, `test_candidate.c`, `test_dynamic.c`, `test_priority.c`, `test_prop.c`. Read from the diff: (a) at the tag every `liftoff_output_apply` passes `NULL` options, at `c4226a7` it passes `timeout_ns = INT64_MAX`, so at the tag the library's default allocation timeout applies and a long search can differ from run to run; (b) **`composition-3x` expects `needs_composition = true` at the tag and `false` at `c4226a7`**; section 3 gives the `c4226a7` value, and a statement to upstream about this case must name the pin; (c) `bench.c` at the tag has no `-c` or `-d` option (section 8 describes `c4226a7`). Nothing else in the case tables differs.
- This is the commit the existing cross-check already runs against, so for a reuse in this repository `c4226a7` is the right pin; the release tag matters only if an upstream conversation wants to cite a release.

Files read in full on 2026-11-29: every file in `test/` (listed in section 1). Not read in this item: libliftoff's library sources (`alloc.c`, `plane.c`, `layer.c`, `output.c`, `device.c`); statements about library behaviour below come from the test comments, or from `tools/liftoff-crosscheck/notes/libliftoff-c4226a7.md` and `docs/libliftoff-crosscheck.md`, and say so. Also read first, as asked: `docs/wp5-04-crosscheck-plan.md`, `docs/libliftoff-crosscheck.md`, `docs/liftoff-crosscheck-report.md`.

## 1. Files in `test/` (all ten)

| File | Lines | What it is | Tag |
| --- | --- | --- | --- |
| `meson.build` | 108 | Builds the mock as a shared library named `drm` that replaces libdrm, builds one executable per `test_*.c`, and registers 57 `test()` entries as `<file>@<case>` (below); also `check_ndebug` and the `bench` executable (not registered as a test) | read from source (2026-11-29) |
| `libdrm_mock.c` | 703 | The mock DRM device (section 2) | read from source (2026-11-29) |
| `libdrm_mock.h` | 53 | Mock API: `liftoff_mock_drm_open`, `_create_plane(type)`, `_create_fb(layer)`, `_set_fb_info`, `liftoff_mock_plane_add_compatible_layer`, `_get_layer`, `_get_id`, `_add_property`, `_add_in_formats`; globals `liftoff_mock_commit_count`, `liftoff_mock_verbose`, `liftoff_mock_require_primary_plane`, `liftoff_mock_drm_crtc_id` | read from source (2026-11-29) |
| `test_alloc.c` | 1015 | 26 allocation cases (section 3) | read from source (2026-11-29) |
| `test_dynamic.c` | 450 | 17 cases on re-use of the previous allocation (section 4) | read from source (2026-11-29) |
| `test_priority.c` | 96 | 1 case, layer priority (section 5) | read from source (2026-11-29) |
| `test_prop.c` | 548 | 12 cases on layer/plane properties (section 6) | read from source (2026-11-29) |
| `test_candidate.c` | 100 | 1 case, candidate planes (section 7) | read from source (2026-11-29) |
| `check_ndebug.c` | 12 | Fails (`return 1`) if `NDEBUG` is defined, so the tests, which use `assert`, cannot be built silently without checks. Registered as `check_ndebug`; not a scene | read from source (2026-11-29) |
| `bench.c` | 153 | Not a test: a benchmark (section 8) | read from source (2026-11-29) |

`meson.build` registers 57 case entries (alloc 26 + dynamic 17 + priority 1 + prop 12 + candidate 1) and, separately, `check_ndebug`, so 58 `test()` calls in all.

## 2. The mock DRM device (`libdrm_mock.c`)

All of it **read from source (2026-11-29)**.

- **Replaces libdrm** at link time (a shared library named `drm`); libliftoff is linked against it. There is **one device per process** with global state: up to 64 planes (`MAX_PLANES`), 512 layers/framebuffers (`MAX_LAYERS`), 64 plane properties, 1024 request properties. A test is therefore one process per case.
- **One CRTC only**: `drmModeGetResources` returns a single CRTC id (`liftoff_mock_drm_crtc_id`), and `drmModeGetPlane` sets `possible_crtcs = 1 << 0` for every plane. No multi-output test exists.
- **Planes**: `liftoff_mock_drm_create_plane(type)` assigns ids in creation order. A new plane carries only the eleven basic properties (`type`, `FB_ID`, `CRTC_ID`, `CRTC_X/Y/W/H`, `SRC_X/Y/W/H`), registered with no flags/values (`/* TODO: fill flags */`). **No `zpos`, `alpha`, `rotation` or `IN_FORMATS`** unless a test adds them with `liftoff_mock_plane_add_property` / `_add_in_formats`.
- **The test commit** (`drmModeAtomicCommit`, `TEST_ONLY` or not) checks only:
  1. for every plane, `FB_ID` and `CRTC_ID` are both set or both unset (else `-EINVAL`);
  2. a set `CRTC_ID` is the mock CRTC id;
  3. a set `FB_ID` resolves to a layer, and **that layer is in the plane's `compatible_layers` list** (a list filled by the test with `liftoff_mock_plane_add_compatible_layer`);
  4. optionally (`liftoff_mock_require_primary_plane`): if any plane is enabled, a primary plane must be enabled.
  Nothing else is checked: no format, size, scaling, zpos, alpha or rotation rule. Format and value checks that appear in tests are done by libliftoff itself before it commits (`test_prop.c`). Duplicate (object, property) pairs in a request are resolved by scanning from the cursor backwards.
- **Framebuffers**: `liftoff_mock_drm_create_fb(layer)` returns an id bound to a layer; `drmModeGetFB2` returns the info set by `liftoff_mock_drm_set_fb_info` (width, height, pixel format, modifier, flags) or fails with `EINVAL` if none was set. Most tests set none.
- **Counting**: `liftoff_mock_commit_count` counts every `drmModeAtomicCommit` call, which `test_dynamic.c` uses to tell re-use from a full search.
- **Applying**: a non-`TEST_ONLY` commit writes the request's values into the plane's property table; `liftoff_mock_plane_get_layer(plane)` reads the plane's `FB_ID` back to the layer.

**Inferred** consequence for a cross-check: a libliftoff test case *is* a layer-to-plane compatibility matrix plus a handful of plane types and property values. The mock has no capability data (formats, scaling, limits, resource groups) in the sense of `PlaneCaps`. A case becomes a scene only by a translation (section 9). This agrees with `docs/libliftoff-crosscheck.md` section 2 ("the mock is small and not sufficient for the cross-check as it stands").

## 3. `test_alloc.c`: 26 cases

Shared setup for the 23 table-driven cases (**read from source**): one CRTC, four planes created in the order **primary** (comment: zpos 0), **cursor** (zpos 2), **overlay A** (zpos 1), **overlay B** (zpos 1). The comment gives these zpos values; the mock has no `zpos` property, so they are libliftoff's guessed values for a plane without `zpos` (from `docs/libliftoff-crosscheck.md` section 2 and `notes/libliftoff-c4226a7.md`, not re-read in `plane.c`). Overlays A and B "have undefined ordering between themselves". `liftoff_mock_require_primary_plane = true` for all table cases. Each layer has a rectangle, a layer `zpos` property (unless noted), a `compat` list (planes it may sit on; this fills the mock's compatibility lists), an optional composition-layer flag (`liftoff_output_set_composition_layer`), an optional forced-composition flag (`liftoff_layer_set_fb_composited`) and an expected plane (`result`, or none). The run applies once with `timeout_ns = INT64_MAX`, commits, compares each layer's plane with `result`, and compares `liftoff_output_needs_composition` with `needs_composition`.

Layer sizes: "big" is 1920x1080 at 0,0; "small" is 100x100 at 0,0 unless an offset is given. Plane names: P primary, C cursor, A overlay A (`OVERLAY_PLANE`), B overlay B (`test_setup[3]`). "Sec" means the secondary planes C, A (`FIRST_2_SECONDARY_PLANES`) or C, A, B (`FIRST_3_SECONDARY_PLANES`).

| Case | What it checks | Layers (zpos; size; compat -> expected) | needs composition | Mapping (section 9 classes) |
| --- | --- | --- | --- | --- |
| `empty` | No layers: nothing is placed, no composition | none | no | **M-scene**: empty frame |
| `simple-1x-fail` | A layer compatible with no plane is not placed and forces composition | 1 big; compat none -> none | yes | **M-scene** (`advise`: one composed layer) |
| `simple-1x` | One big layer on the primary | 1 big; P -> P | no | **M-scene** |
| `simple-3x` | Three layers, each with one compatible plane | big P -> P; small C -> C; small A -> A | no | **M-scene** (cursor plane, see 9.3) |
| `zero-fb-id-fail` | A layer with `FB_ID` 0 is not placed; no composition | 1 big, `FB_ID` 0; P -> none | no | **M-scene**: no `core` concept of an unbound layer; closest is a frame without that layer (**inferred**) |
| `zpos-2x-fail` | Upper layer only compatible with the cursor plane (above the primary's layer) cannot be placed | z1 small, C -> none; z2 big, P -> P | yes | **M-scene**; a likely `S7` difference (libliftoff's zpos rules, `liftoff-only` / contract class) |
| `zpos-3x` | Three layers placed in zpos order | z1 big P -> P; z2 small Sec2 -> A; z3 small Sec2 -> C | no | **M-scene** |
| `zpos-3x-intersect-fail` | A layer with no plane forces the intersecting lower layer to composition | z1 big P -> P; z3 small none -> none; z2 small Sec2 -> none | yes | **M-scene**; tests libliftoff's intersect rule, which has no counterpart in `plan` (S7-2) |
| `zpos-3x-intersect-partial` | Plane order contradicts layer order for intersecting layers: only one of two layers is placed | z1 big P -> P; z2 small C -> none; z3 small A -> A | yes | **M-scene**; same |
| `zpos-3x-disjoint-partial` | As above but the failing layer does not intersect: the other is placed | z1 big P -> P; z3 small none -> none; z2 small at 100,100 C -> C | yes | **M-scene** |
| `zpos-3x-disjoint` | A plane-order conflict is harmless when layers do not intersect | z1 big P -> P; z2 small C -> C; z3 small at 100,100 A -> A | no | **M-scene**; matches `calibration/zpos-disjoint-inverted` in spirit |
| `zpos-4x-intersect-partial` | Four intersecting layers, four planes, but A and B have equal zpos with undefined order: only three planes used | z1 big P -> P; z4 small Sec3 -> C; z2 small Sec3 -> none; z3 small Sec3 -> B | yes | **M-scene**; tests the equal-zpos rule, close to `calibration/zpos-tie` |
| `zpos-4x-disjoint` | Equal-zpos planes usable by two non-intersecting layers | z1 big P -> P; z4 small Sec3 -> C; z2 small B only -> B; z3 small at 100,100 A only -> A | no | **M-scene** |
| `zpos-4x-disjoint-alt` | Same with the last two layers' planes swapped | z1 big P -> P; z4 small Sec3 -> C; z2 small A only -> A; z3 small at 100,100 B only -> B | no | **M-scene** |
| `zpos-4x-domino-fail` | A top layer without a plane forces the layers it intersects to composition, even one that is itself disjoint from the others | z1 big P -> P; z4 small none -> none; z2 small at 100,100 Sec3 -> none; z3 small at 50,50 Sec3 -> none | yes | **M-scene** |
| `zpos-4x-domino-partial` | Domino with a middle layer still placeable | z1 big P -> P; z4 small none -> none; z3 small at 100,100 Sec3 -> C; z2 small at 50,50 Sec3 -> none | yes | **M-scene** |
| `zpos-2x-reverse` | Frame order does not matter, layer zpos does | z2 small P,A -> A; z1 big P,A -> P | no | **M-scene** |
| `zpos-3x-zero-fb-id` | An invisible third layer (`FB_ID` 0) is ignored | z1 big P -> P; z2 200x200 A -> A; z3 small, `FB_ID` 0 -> none | no | **M-partial**: the invisible layer has no scene form except omission (**inferred**) |
| `zpos-3x-zero-alpha` | Same with alpha 0 | z1 big P -> P; z2 200x200 A -> A; z3 small, alpha 0 -> none | no | **M-scene**: `Layer::alpha` 0 exists in core (`calibration/alpha-zero` covers the idea) |
| `composition-3x` | With a composition layer set, nothing is composed when everything fits; the composition layer stays off the primary | z1 big composition-layer, P -> none; z1 big P -> P; z2 small Sec2 -> A; z3 small Sec2 -> C | no | **M-partial**: needs a composition-layer notion, see 9.4 |
| `composition-3x-fail` | When a layer does not fit, the composition layer takes the primary and the rest is composed | z1 big composition-layer P -> P; z1 big P -> none; z2 small Sec2 -> none; z3 small none -> none | yes | **M-partial** (9.4) |
| `composition-3x-partial` | As above with one layer still placed above | z1 big composition-layer P -> P; z1 big P -> none; z2 small none -> none; z3 small C -> C | yes | **M-partial** (9.4) |
| `composition-3x-force` | Forced composition on one layer; only the layer above it is placed | z1 big composition-layer P -> P; z1 big P -> none; z2 small, forced composited, Sec2 -> none; z3 small C -> C | yes | **M-partial** (9.4); a forced-composition flag has no field in core (**inferred** from `crates/composition-core`'s `Layer`, not re-read here) |
| `basic` | Smoke test: one primary plane, one big layer, compatible; the plane carries the layer after commit | 1 big; P | n/a | **N-api**: API contract, same as the plan of `notes/libliftoff-c4226a7.md` §11.1 |
| `no-props-fail` | A layer with no properties at all is not placed | 1 layer, no props | n/a | **N-api** |
| `composition-no-props` | A composition layer and a layer without framebuffer: the layer with a framebuffer is the one placed | composition layer big, layer big, layer without props; one primary plane; all compatible | n/a | **N-api** |

Counts: 23 table cases (the first 23 rows), 3 hand-coded (`basic`, `no-props-fail`, `composition-no-props`) = 26, matching the 26 names under `alloc` in `meson.build`.

The mapping classes (M-scene, M-partial, N-api, N-prop, N-state) are defined in section 9.1.

## 4. `test_dynamic.c`: 17 cases (all about re-use of the previous allocation)

Shared setup (**read from source**): a primary plane compatible only with `layer` (1920x1080), a cursor plane compatible with nothing, and two more layers (`other_layer`, a third, both 256x256 and compatible with no plane). The plane has `alpha`, `IN_FENCE_FD` and `FB_DAMAGE_CLIPS` properties without flags. Every case calls `first_commit`, which **asserts the first apply took more than one test commit**, then changes something, then `second_commit`, which asserts either **exactly one more test commit** (re-use of the previous allocation) or **more than one** (a new search). Expected results are placement of `layer` plus that commit count.

| Case | What it checks | Expect second apply |
| --- | --- | --- |
| `same` | Nothing changed | re-use (1 commit) |
| `change-fb` | New `FB_ID` with identical FB info (size, format, modifier) | re-use |
| `change-fb-modifier` | Same `FB_ID` but a different modifier (Y-tiled to X-tiled) | new search |
| `unset-fb` | `FB_ID` set to 0 | new search; layer unplaced |
| `set-fb` | `FB_ID` from 0 to a value | new search; layer placed |
| `add-layer` | A new layer added | new search |
| `remove-layer` | A layer destroyed | new search |
| `change-composition-layer` | The composition layer changed to `layer` | new search |
| `change-alpha` | Alpha 42 to 43 | re-use |
| `set-alpha-from-opaque` | Alpha 0xFFFF to 42 | new search |
| `set-alpha-from-transparent` | Alpha 0 to 42 | new search; layer unplaced then placed |
| `unset-alpha-to-opaque` | Alpha 42 to 0xFFFF | new search |
| `unset-alpha-to-transparent` | Alpha 42 to 0 | new search; layer unplaced |
| `change-position-same-intersection` | Another layer moved by 1 px; intersections unchanged | re-use |
| `change-position-different-intersection` | Another layer moved off the visible region; intersections change | new search |
| `change-in-fence-fd` | `IN_FENCE_FD` value changed | re-use |
| `change-fb-damage-clips` | `FB_DAMAGE_CLIPS` value changed | re-use |

**Mapping: N-state for all 17 (not expressible).** They assert libliftoff's *internal* state machine: whether a second apply re-uses the previous allocation, observed through the number of test commits. A composition-core scene is stateless and `composition_core::advise` has no previous allocation (`docs/advisory-planner-design.md`; stateful `Engine::advise` is a roadmap item with its own design note). So none of these cases has an `advise` counterpart today. **Inferred:** they become relevant only if a stateful `advise` is built; then a cross-check would compare how often each planner re-searches between two frames, which is **not measured**.

## 5. `test_priority.c`: 1 case

Read from source (2026-11-29): one primary plane, one cursor plane compatible with no layer, two big layers both compatible with the primary only. For each of the two layers in turn, the test updates only that layer's `FB_ID` (alternating between two framebuffers) on **600 consecutive** apply-and-commit rounds (`STABILIZE_PAGEFLIP_COUNT`, "10 s at 60 FPS") and asserts that layer ends up on the primary. It checks libliftoff's **priority**: a layer updated every frame gains priority for a plane over one that is static. **Mapping: N-state.** Needs history across frames and a notion of per-layer update frequency; a core scene has neither (**inferred**).

## 6. `test_prop.c`: 12 cases

Read from source (2026-11-29). One CRTC; planes as stated; each layer is 1920x1080 or small and compatible with the planes named. All applies use `INT64_MAX`.

| Case | What it checks | Setup | Mapping |
| --- | --- | --- | --- |
| `default-alpha` | A layer with non-opaque alpha (0.5) is refused by a plane without an `alpha` property; with opaque alpha (0xFFFF, the default) it is accepted there; with alpha 0.5 it is accepted on a plane that has `alpha` | two overlays, one has `alpha` | **M-scene**: `PlaneCaps::plane_alpha` true/false and `Layer::alpha` (matches the rules in `docs/libliftoff-crosscheck.md` §4 and the existing `value-checks-before-test-commit` frames) |
| `default-rotation` | Same for `rotation`: 180 degrees needs the property, rotate-0 does not | two overlays, one has `rotation` | **M-scene**: `PlaneCaps::transforms` and `Layer::transform` |
| `ignore-alpha` | A fully transparent layer is ignored, not placed, no composition | one primary with `alpha` | **M-scene**: as `zpos-3x-zero-alpha`; the existing `calibration/alpha-zero` covers it |
| `immutable-zpos` | Two overlays with immutable zpos 1 and 2; layers with zpos 42 and 43 land in plane order; swapping the layers' zpos swaps the planes; the immutable flag is irrelevant | two overlays; layers 256x256 at 0,0 and 128,128 | **M-scene**: `ZposCaps::Fixed(1)`, `Fixed(2)` and layer `z_order` 42/43; the case that shows libliftoff orders planes by their zpos value (see `docs/libliftoff-crosscheck.md` §2) |
| `unmatched` | A layer property no plane has (`asdf`) prevents placement | one primary; layer property `asdf` 0 | **N-prop**: arbitrary properties do not exist in the xcheck format or in core (`notes/libliftoff-c4226a7.md` §11.2 reaches the same conclusion) |
| `unset` | After `liftoff_layer_unset_property`, the same layer is placed | as above | **N-prop** |
| `in-formats` | `IN_FORMATS` with one format+modifier (ARGB8888, linear): an FB with X-tiled is not placed, a linear one is | one primary; FB info set with `DRM_MODE_FB_MODIFIERS` | **M-scene**: plane `formats` and `Layer::buffer` format/modifier; the existing `format-absent` / `modifier-absent` calibration frames cover it |
| `fb-damage-clips` | A layer property `FB_DAMAGE_CLIPS` unknown to the plane is ignored | one primary | **N-prop** |
| `range` | A range property (`alpha`, 0..0xFFFF): a value in range is placed, an out-of-range one is refused by libliftoff itself before any test commit | one primary with that property | **N-prop** (value validity is a property-definition check; core's alpha is a `u16` clamped by type, **inferred**) |
| `signed-range` | Same with a signed range (`IN_FENCE_FD`, -1..INT64_MAX) | as above | **N-prop** |
| `enum` | A bitmask-flagged property named `rotation` with three enum entries: 90 degrees valid, a reflection invalid | as above | **N-prop** (per `notes/libliftoff-c4226a7.md` §11.2 the flag/label naming of `enum` and `bitmask` is swapped, **read from source**; this reading found the same: `enum` uses `DRM_MODE_PROP_BITMASK`, `bitmask` uses `DRM_MODE_PROP_ENUM`) |
| `bitmask` | An enum-flagged property `COLOR_RANGE` with values 0 and 1: 1 valid, 2 invalid | as above | **N-prop** |

## 7. `test_candidate.c`: 1 case

Read from source (2026-11-29): `basic`. Two overlay planes registered by hand (`liftoff_plane_create`, not `register_all_planes`); only one of them has a `COLOR_RANGE` property. A layer with `COLOR_RANGE` 0 is applied. The test asserts that no plane carries the layer (no compatible layer is declared in the mock), **and** that `liftoff_layer_is_candidate_plane` is true for the plane with the property and false for the other. It tests libliftoff's candidate-plane bookkeeping (a public query function). **Mapping: N-prop**; `advise` has no candidate-plane query in its API (**inferred** from `docs/advisory-planner-design.md`; the API was not re-read here).

## 8. `bench.c`: not a test, but relevant to WP5-06

Read from source (2026-11-29). A benchmark, built by `meson.build` as `bench` but not registered with `test()`. Options `-p` planes (default 5), `-l` layers (default 10), `-c` add a composition layer, `-d` debug log. Plane 0 is primary, the rest overlays. Layer `i` is a 100x100 rectangle at (100i, 100i), so **no two layers intersect**. Every layer is compatible with every plane **except plane index 1**, which is incompatible with all layers; the comment says a solution using all planes then cannot be reached, so the library "will keep trying more combinations". It times one `liftoff_output_apply` with `CLOCK_MONOTONIC`, prints the duration and `liftoff_mock_commit_count`, and also prints a projected time "with 20 µs per atomic test commit" (`dur_ms + commits * 0.02`). A TODO in the file says the mock's own time is not accounted for.

**Inferred use:** this is the one libliftoff-owned scene shaped for cost (a worst-case unsatisfiable plane with no layer intersections). It is expressible as a scene (N planes, all but one compatible with every layer, disjoint layers) and is the natural libliftoff-side counterpart of the host timing in `docs/host-metrics.md` and the search-effort row of `docs/wp5-04-crosscheck-plan.md` §4. Any figure from it is **not measured** here. Its 20 µs figure is a constant chosen in libliftoff's source, not a measurement of a board; this repository's `Engine::validate` board median is 135-142 µs (`docs/wp5-04-crosscheck-plan.md` §1, observed 2026-11-27 per that plan). The two must not be compared as if they were the same quantity.

## 9. Mapping to scenes in this repository

### 9.1 Classes

| Class | Meaning | Count |
| --- | --- | --- |
| **M-scene** | A composition-core scene (planes with `PlaneCaps`, output, layers, buffers) plus DriverProfile-like capability data can express the setup, **by a translation** (9.2) | `alloc` 18 + `prop` 5 = 23 |
| **M-partial** | Expressible only partly: needs a feature the scene has no field for (composition layer, forced composition, an invisible bound layer), or only by omission | `alloc` 5 (`zpos-3x-zero-fb-id`, the four `composition-3x*`) |
| **N-api** | Tests the C API contract, not allocation | `alloc` 3 |
| **N-prop** | Tests handling of arbitrary KMS properties by name or value definitions | `prop` 7 (`unmatched`, `unset`, `fb-damage-clips`, `range`, `signed-range`, `enum`, `bitmask`) + `candidate` 1 = 8 |
| **N-state** | Tests state kept between applies | `dynamic` 17 + `priority` 1 = 18 |

Check: 23 + 5 + 3 + 8 + 18 = 57, the 57 cases of `meson.build`; `check_ndebug` (a build check) and the unregistered `bench` (section 8) are outside the classes. By row: the 23 table rows of `test_alloc.c` are 18 M-scene and 5 M-partial (`zpos-3x-zero-fb-id` and the four `composition-3x*`); the three hand-coded `alloc` cases are N-api; of the 12 `prop` cases, `default-alpha`, `default-rotation`, `ignore-alpha`, `immutable-zpos` and `in-formats` are M-scene. The classification of each row is **inferred**, from the tables above and the types of `crates/composition-core/src/caps.rs` as described in `docs/libliftoff-crosscheck.md` §4; core's source was not re-read here.

### 9.2 Translation of an `alloc` case into a scene (**inferred**; nothing was run)

- **Planes.** Four planes in registration order primary, cursor, overlay A, overlay B (ids ascending in that order), with `zpos` `Fixed(0)`, `Fixed(2)`, `Fixed(1)`, `Fixed(1)`. The libliftoff side needs the same zpos as the *current value* of a `zpos` property so that its plane order is the one the comment states (`docs/libliftoff-crosscheck.md` §5: `zpos_now`; `notes/libliftoff-c4226a7.md` §11.1 gives the same setup note). One output.
- **Compatibility lists.** A layer's `compat` set becomes a **format class**: give each distinct compat set its own fourcc, and list on each plane the fourccs of the sets that contain it. Then the layer's buffer is accepted by exactly the planes in its `compat`. This is the encoding suggested in `notes/libliftoff-c4226a7.md` §11.1; it does not need new fields. **Limit:** it only works if compat sets are expressible as "plane accepts buffer"; the mock's test commit is a per-layer list, which is a superset of what formats can say but every table case here fits.
- **Geometry.** Rectangles map to `Layer::destination` and `source` (whole pixels). The cases use rectangles inside 1920x1080; the output size must be 1920x1080 or larger. Intersection of two layers is plain rectangle overlap in both planners.
- **Layer order.** libliftoff's layer `zpos` property maps to core `Layer::z_order`. Ties in layer zpos do not occur in the alloc table except the two composition cases (`composition-3x*`), where the composition layer and the first layer share zpos 1 (M-partial anyway).
- **Expected result.** libliftoff's `result` column is libliftoff's expectation and is **not** an expectation for `plan` or `advise`. A reuse as a frame gives *an input*; the output comparison is the existing classes (`both-accept`, `both-reject`, `core-only`, `liftoff-only`, `docs/libliftoff-crosscheck.md` §6) or, for `advise`, the planned split classes of `docs/wp5-04-crosscheck-plan.md` §3.4. A "partial" case (`needs composition = yes`, some layers placed) is where `advise` is the like-for-like side, because libliftoff's contract is partial allocation plus composition; `plan` answers all-or-error.
- **The primary-plane rule.** All table cases set `liftoff_mock_require_primary_plane`. Core has no such rule that was checked here; if the model must reproduce it, it is a model rule, not a scene field (**inferred**).
- **Cursor plane.** `docs/libliftoff-crosscheck.md` §4 keeps cursor planes out of the first version ("core's handling of cursor planes was not compared"). The alloc setup *has* a cursor plane, so a faithful reuse of `simple-3x`, `zpos-3x`, `zpos-4x-*`, `composition-*` needs that decision made first. Mapping the cursor plane to an overlay with `zpos` fixed at 2 is possible, but then libliftoff's `type`-dependent handling would no longer be exercised (**inferred**; whether such a rule exists in libliftoff was not read in this item).

### 9.3 Which cases the existing cross-check already covers

Basis: `docs/wp5-04-crosscheck-plan.md` §1-§2 and `docs/liftoff-crosscheck-report.md` (frame families and calibration files listed there), plus a search of the repository for libliftoff's case names. **Read from source (2026-11-29):** none of libliftoff's test case names (`zpos-3x`, `zpos-4x`, `simple-3x`, `domino`, `composition-3x`) occurs in `tools/liftoff-crosscheck/{calibration,frames,fixtures,topologies,src,c,tests}`; the only mentions are in `tools/liftoff-crosscheck/notes/libliftoff-c4226a7.md` §11 and `docs/libliftoff-crosscheck.md`, which name them as calibration candidates. The existing harness runs frames written for it, not the library's own cases.

**Inferred** (by matching concept, not by running): the following *ideas* of libliftoff's tests have a hand-made frame in the cross-check, so the matching library case would repeat them rather than add them:

| libliftoff case(s) | Existing cross-check frames (concept) | Tag |
| --- | --- | --- |
| `zpos-3x-zero-alpha`, `ignore-alpha` | `calibration/alpha-zero` (`alpha0-one-of-three`, `alpha0-all-but-one`, `alpha0-removed-control`), `frames/section7/invisible-layers` | inferred |
| `zpos-3x-disjoint`, `zpos-3x-disjoint-partial`, `zpos-4x-disjoint*` | `calibration/zpos-disjoint-inverted`, `calibration/more-layers` (`four-disjoint`), `frames/section7/zpos-and-intersection` | inferred |
| `zpos-3x-intersect-*`, `zpos-4x-intersect-partial`, `zpos-4x-domino-*` | `calibration/more-layers` (`four-overlapping`), `frames/section7/zpos-and-intersection`; the report (§ triage) cites `zpos-4x-intersect-partial` as the library's equal-zpos case | inferred |
| `zpos-4x-intersect-partial` (equal zpos) | `calibration/zpos-tie`, `frames/section7/zpos-tie-rule`; the `tie` family | inferred |
| `simple-1x`, `simple-3x`, `zpos-3x`, `zpos-2x-reverse` | `calibration/all-planes`, the `fill`/`zperm` families | inferred |
| `in-formats` | `calibration/format-absent` (`format-absent`, `modifier-absent`, `modifier-present-control`), `frames/section7/format-modifier-absent`, `format-check-skipped` | inferred |
| `default-alpha`, `default-rotation` | `frames/section7/value-checks-before-test-commit`; the `alpha0` and `scale` families | inferred |
| `immutable-zpos` | `calibration/zpos-programmable` and the plane-zpos-value rule (S7-3) | inferred |
| `bench.c` | none; no libliftoff timing exists (`docs/wp5-04-crosscheck-plan.md` §2 item 6) | read from source (2026-11-29), `docs/wp5-04-crosscheck-plan.md` |

Not covered by any existing frame, **inferred**: the four `composition-3x*` cases (the harness does not set a composition layer, `docs/libliftoff-crosscheck.md` §4); the cursor-plane setup; `zero-fb-id-fail` and `zpos-3x-zero-fb-id` (an unbound layer); and everything in N-state, N-prop and N-api. The existing cross-check also never ran `composition_core::advise` (`docs/wp5-04-crosscheck-plan.md` §2 item 1), so the "needs composition" outcome of the partial cases has no counterpart yet.

### 9.4 What reuse would give, and what it would not (all **inferred**)

- The 23 M-scene cases are a **small, library-authored, hand-picked set** with known libliftoff expectations. As frames they would add an independent check that the harness's libliftoff side behaves as libliftoff's own tests say it does (calibrating the fake against `test_alloc.c`), which the existing calibration only does by prediction written without running the cases.
- They add no scene with real capability data: every case has four planes, no formats beyond the encoding trick, no scaling, no groups. They say nothing about `DriverProfile::Imx95Dpu` or any board.
- The partial cases (`needs composition = yes`) are where `advise` and libliftoff answer the same question. That is the most useful part for WP5-04 once the `advise` side of the harness exists (`docs/wp5-04-crosscheck-plan.md` §3.4), and the only part that touches libliftoff's central concept (composition).
- The five composition cases need either a composition-layer field in the harness (a harness change, not a scene change) or to be left out; deciding that is outside this item.
- `bench.c` is the only libliftoff-owned input for effort/time. A comparison with `advise` is **not measured** and would need the fairness rules of `docs/wp5-04-crosscheck-plan.md` §4.

## 10. What this document does not claim

- No test was run; no libliftoff build was made; no frame was written; no cross-check code was written or changed.
- The case lists are those of `c4226a7`; against `v0.5.0` the case names are identical and the differences are listed in section 0 (checked 2026-11-30).
- All mapping statements are **inferred** from the test sources and from this repository's documents; core's sources were not re-read, so a scene feature named here may differ in detail.
- Reusing a libliftoff test case would repeat MIT-licensed test *ideas* in this Apache-2.0 repository; copying code is a separate decision (`docs/libliftoff-crosscheck.md` §8 keeps libliftoff source out of the repository; the existing calibration says "no libliftoff test code was copied"). Nothing here offers or promises anything to libliftoff.
