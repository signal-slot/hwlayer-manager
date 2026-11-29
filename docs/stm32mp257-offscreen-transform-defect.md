# Planner accepts off-screen layers with an unsupported transform (defect note)

Date: 2026-11-29. Checkout: commit ac36553eac2a.
Scope: host only. Nothing here is a hardware result, and nothing here counts
toward M1, M2 or M3. The code is not changed by this note.

Tags: `[read from source]` is code read at the commit above. `[observed]` is a
host test run on 2026-11-29. `[inferred]` is reasoning from the code, not
checked by a run.

## Summary

- [read from source] The planner clips every layer to the output before it
  looks at any plane. A layer that lies fully outside the output is dropped
  at that point and never reaches the per-plane support check.
- [observed] 2026-11-29: a layer with `Rotate90`, `FlipH` or `FlipV` (no
  modelled STM32MP257 plane supports any of them) is accepted when it is
  fully off-screen: the plan has no assignment for it and no error. Moved so
  that it overlaps the output, the same layer makes the frame invalid
  (`NoPlane` with `TRANSFORM`, or `CannotClip` for a rotation that crosses an
  edge).
- Effect: an application with an invalid layer sees "valid" until the layer
  is moved on-screen. Validation depends on position.

## Reproduction

Test: `rotated_layer_clip_depends_on_where_it_is` in
`crates/composition-fake/tests/stm32mp257_clipping.rs` (its doc comment names
the possible defect). A second test in the same file,
`flipped_layer_is_refused_on_screen_and_accepted_off_screen`, shows it for
`FlipH` and `FlipV`.

Layer geometry in the first test (output 1920x1080, overlay buffer `WIN`,
`Transform::Rotate90`, destination size 384x540):

| destination (x, y, w, h) | result of `Engine::validate` |
| --- | --- |
| 1700, 300, 384, 540 (crosses the right edge) | `Err(Plan(CannotClip { layer: 0 }))` |
| 100, 100, 384, 540 (inside) | `Err(Plan(NoPlane))`, reasons contain `TRANSFORM` |
| 5000, 0, 384, 540 (fully outside) | `Ok`, `assignments()` is empty |

The second test uses `FlipH` and `FlipV` at (1700, 300, 384, 540), refused
with `TRANSFORM`, and at (9000, 0, 384, 540), accepted with no assignment.

[observed] 2026-11-29 (host test run, not hardware):
`cargo test -p composition-fake --test stm32mp257_clipping` gave
`test result: ok. 19 passed; 0 failed; 0 ignored`. Both tests above are among
the 19. The tests pin the current behaviour, so "passes" means the behaviour
described here is reproduced, not that it is right.

## Where the order is decided

All [read from source] at commit ac36553.

- `crates/composition-core/src/planner.rs`, function `plan_into`. Its first
  loop (comment "Validate each layer on its own, clip it to the output")
  checks buffer, source and destination, then calls `clip_to_output`.
  `Ok(None)` (fully outside) falls through without recording the layer in
  `search.order`. `Err(())` becomes `PlanError::CannotClip`.
- Only layers in `search.order` get `static_reasons(...)` against each
  plane, in the "Constraints that depend on one layer and one plane only"
  loop later in `plan_into`. So a dropped layer is never checked.
- `static_reasons` in the same file is where `RejectReasons::TRANSFORM` is
  set: `layer.transform != Normal && plane.transforms & mask == 0`. The same
  function sets FORMAT, SCALING, SOURCE_SIZE, ALPHA, BLEND and OUTPUT.
- `clip_to_output` in the same file: returns `Ok(None)` when the clipped
  rectangle is empty. It returns `Err(())` for a clip it cannot do exactly
  (a rotation crossing an edge, or a clip needing fractional source pixels).
  Rotations are "not clipped until a backend" defines the convention (its
  comment).
- `crates/composition-core/src/advise.rs`, function `advise`: the same
  order. `clip_to_output` first; `Ok(None)` gives `Visibility::Hidden`, and
  only `Visibility::Shown` layers get `static_blocker`. The single-layer
  helper that fills per-plane reasons (it calls `static_reasons`) returns
  early on `Ok(None)` and leaves all reasons at `NONE`.

## Why it matters

- [inferred] Validation result depends on layer position, not only on layer
  properties. A client that parks a layer off-screen (a hidden window, an
  animation start) gets no error, then gets `NoPlane`/`TRANSFORM` the frame
  it slides in. The failure arrives mid-animation, not at setup.
- [inferred] Layers that the engine skipped are not reported anywhere (no
  plane, no warning), so a client or a test cannot tell "hidden and fine"
  from "hidden and would be refused".
- [read from source] It is not limited to transforms: the support check
  `static_reasons` is skipped for every property it covers (format, scaling,
  source size, plane alpha, blend, output). [inferred] An off-screen layer
  with an unsupported pixel format or blend mode is then also accepted. Only
  the transform case is exercised by a test in this repository.
- [inferred] Possibly intended: a hidden layer costs the hardware nothing,
  so refusing it could be seen as over-strict. This note does not decide
  that; the options below keep both readings open.

## Backend independence

- [read from source] The path is in `composition-core`
  (`planner.rs::plan_into`, `advise.rs::advise`). It takes capabilities as
  data (`caps.planes`, `caps.outputs`) and has no backend- or SoC-specific
  branch before the clip. `Engine::validate` goes through it, and
  `composition-drm` and the fake backend both use this engine.
- [inferred] So every topology is affected, not only STM32MP257: any
  capability set where the planes lack a transform, format, scaler or
  blend mode will accept a fully off-screen layer that needs it. The
  STM32MP257 model only makes it visible because none of its planes
  support any transform in the model. Not run on other topologies.
- [inferred] Backends that implement their own planning outside
  `composition-core` (if any) are not covered by this reading.

## Fix options

1. Check support before clipping. Run `static_reasons` on the unclipped layer
   against all planes; if no plane can take it, return `NoPlane` even when
   fully off-screen.
   - [inferred] Cost: unclipped geometry changes some reasons (for example
     `FULL_OUTPUT`, scaling of a partly visible layer), so only the
     position-independent reasons (TRANSFORM, FORMAT, BLEND, ALPHA, OUTPUT)
     should be checked on hidden layers. Same change in `advise.rs`.
   - Tests that would change: `rotated_layer_clip_depends_on_where_it_is`
     (third case becomes `NoPlane` with `TRANSFORM`),
     `flipped_layer_is_refused_on_screen_and_accepted_off_screen` (rename;
     off-screen refused too), and any test in
     `crates/composition-core/src/planner.rs` or
     `crates/composition-core/tests/advise_props.rs` that assumes hidden
     layers never fail. `fully_off_screen_layers_get_no_plane` uses a
     supported layer, so no change is expected.
2. Accept, but report. Keep off-screen layers out of the plan and add a
   warning (a hidden-layer reason list in the plan or advice, or a trace
   event) naming the layer and the reasons that would apply.
   - [inferred] Cost: a new field or event in the public plan type, which
     touches the FFI and the trace format.
   - Tests that would change: the same two fake-backend tests gain an
     assertion on the warning but still expect `Ok`. New tests in
     `composition-core`, and `crates/composition-ffi` tests if the field is
     exposed there.
3. Document it as intended. State in the API docs that hidden layers are not
   checked, and keep both tests, renamed to say it is a contract.
   - Tests that would change: the doc comments of the two tests only.

[inferred] Recommendation: option 1 for the position-independent reasons. It
makes validation independent of position without a new public type. Option 2
is the choice if the owner wants hidden layers to stay free of errors.

## Proposed owner

The `composition-core` planner (`planner.rs` and `advise.rs`). It would be
its own item, outside this STM32MP257 portability plan, and it needs a
decision on intent (option 1, 2 or 3) first. Files held by other plans
(`tools/drm-harness/**`, `crates/composition-drm/**`) are not involved.
