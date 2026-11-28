//! SoW §6 item 7 ("preserve protected or priority layers when requested,
//! otherwise reject the frame rather than silently weakening the priority
//! policy") and item 4 ("prefer a fully hardware-composed frame").
//!
//! # What exists to test (as found)
//!
//! There is no API for requesting priority or protection: `Layer` has no
//! such flag and nothing in `Engine`, the planner or the backend trait takes
//! one. Preservation is implied by the planner's all-or-nothing rule: a plan
//! assigns every visible layer of the frame to its own plane, in the frame's
//! stacking order, or there is no plan. So every layer is treated as
//! protected, and the topmost ("priority") layer can never be dropped or
//! pushed below another to make the rest fit. These tests pin that rule:
//!
//! 1. a frame with more layers than planes is refused and nothing is
//!    committed: the frame on screen and the commit count stay as they were;
//! 2. over a seeded sweep of models of the RK3588, BCM2712 and STM32MP257
//!    topologies (builders simplified from `topology_*.rs`), every accepted
//!    plan places each layer exactly once, on distinct planes, with zpos
//!    increasing in stacking order, and the scan-out shows exactly that;
//! 3. when the backend check refuses the assignment that keeps the top layer
//!    on its plane, the engine finds another full assignment or refuses the
//!    frame; it never commits a plan that drops or reorders the top layer;
//! 4. the advisory API (`advise`) can suggest composing layers, but that
//!    advice is never applied on its own: `validate` and `commit` behave the
//!    same before and after it, and a plan for the reduced frame cannot be
//!    committed for the original one. `advise_vs_plan.rs` covers the relation
//!    between advice and the planner; it is not repeated here.
//!
//! Not testable on the host: SoW §7's safety paragraph (a safety-relevant
//! layer protected by ownership enforced on the SoC, such as a plane or
//! memory firewall, rather than by a requested priority) needs the hardware
//! and its firmware. Nothing here claims it.
//!
//! MODELS, not hardware results.

use composition_core::{
    advise, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities,
    ComposeTarget, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Placement, Plan, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Verdict,
    Zpos,
};
use composition_fake::{FakeBackend, PlaneState};
use std::cell::Cell;
use std::rc::Rc;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);
const XR24: PixelFormat = PixelFormat::XRGB8888;
/// Buffers registered in every engine: 1..=BUFFERS.
const BUFFERS: u32 = 32;

// ---------------------------------------------------------------- models

fn plane(id: u32, kind: PlaneKind, outputs: u32, zpos: Zpos, blends: u8) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs,
        zpos,
        plane_alpha: true,
        blend_modes: blends,
        ..PlaneCaps::default()
    };
    caps.formats.push(FormatModifier::linear(XR24)).unwrap();
    caps
}

fn caps_of(planes: &[PlaneCaps]) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in planes {
        caps.planes.push(*p).unwrap();
    }
    caps
}

fn all_blends() -> u8 {
    BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask() | BlendMode::Coverage.mask()
}

/// RK3588 video port 0 as in `topology_rk3588.rs`: eight planes with zpos
/// 0..=7, plane 39 not reaching the output.
fn rk3588() -> Capabilities {
    let range = Zpos::Range { min: 0, max: 7 };
    let b = all_blends();
    caps_of(&[
        plane(33, PlaneKind::Primary, 1, range, b),
        plane(39, PlaneKind::Primary, 0, range, b),
        plane(45, PlaneKind::Overlay, 1, range, b),
        plane(51, PlaneKind::Overlay, 1, range, b),
        plane(57, PlaneKind::Overlay, 1, range, b),
        plane(63, PlaneKind::Overlay, 1, range, b),
        plane(69, PlaneKind::Overlay, 1, range, b),
        plane(75, PlaneKind::Overlay, 1, range, b),
    ])
}

/// BCM2712 CRTC as in `topology_bcm2712.rs`: primary at fixed zpos 0 plus
/// `overlays` overlays with zpos 1..=17.
fn bcm2712(overlays: u32) -> Capabilities {
    let b = all_blends();
    let mut planes = vec![plane(83, PlaneKind::Primary, 1, Zpos::Fixed(0), b)];
    for n in 0..overlays {
        planes.push(plane(
            107 + 11 * n,
            PlaneKind::Overlay,
            1,
            Zpos::Range { min: 1, max: 17 },
            b,
        ));
    }
    caps_of(&planes)
}

/// STM32MP257 CRTC as in `topology_stm32mp257.rs`: three planes with zpos
/// 0..=2, premultiplied blending only.
fn stm32mp257() -> Capabilities {
    let range = Zpos::Range { min: 0, max: 2 };
    let b = BlendMode::Premultiplied.mask();
    caps_of(&[
        plane(34, PlaneKind::Primary, 1, range, b),
        plane(42, PlaneKind::Overlay, 1, range, b),
        plane(49, PlaneKind::Overlay, 1, range, b),
    ])
}

/// Two planes with fixed, distinct positions: exactly one legal assignment
/// for two layers.
fn fixed_pair() -> Capabilities {
    let b = all_blends();
    caps_of(&[
        plane(10, PlaneKind::Primary, 1, Zpos::Fixed(0), b),
        plane(11, PlaneKind::Overlay, 1, Zpos::Fixed(1), b),
    ])
}

/// (name, capabilities, planes reaching the output).
fn topologies() -> Vec<(&'static str, Capabilities, usize)> {
    vec![
        ("rk3588", rk3588(), 7),
        ("bcm2712-3", bcm2712(3), 4),
        // 13 planes, as many as the engine can use on the observed output;
        // 16 would make one-more-layer frames hit MAX_LAYERS instead.
        ("bcm2712-12", bcm2712(12), 13),
        ("stm32mp257", stm32mp257(), 3),
    ]
}

fn info() -> BufferInfo {
    BufferInfo {
        size: SCREEN,
        format: XR24,
        modifier: Modifier::LINEAR,
    }
}

/// An engine with ready buffers 1..=BUFFERS.
fn engine(caps: Capabilities) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps));
    for id in 1..=BUFFERS {
        engine.register_buffer(BufferId(id), info()).unwrap();
        engine.finish_write(BufferId(id)).unwrap();
    }
    engine
}

/// A full-screen premultiplied layer (every model can blend it).
fn layer(buffer: u32, z_order: i32) -> Layer {
    Layer {
        blend: BlendMode::Premultiplied,
        ..Layer::new(BufferId(buffer), FULL, FULL, z_order)
    }
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

/// Frame indices from bottom to top: by `z_order`, equal values in frame
/// order (the documented rule of `Layer::z_order`).
fn stacking(layers: &[Layer]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..layers.len()).collect();
    order.sort_by_key(|&i| (layers[i].z_order, i));
    order
}

/// Asserts that `plan` keeps every layer of `layers` (all on the output)
/// exactly once, on distinct planes, in stacking order with increasing zpos.
fn assert_full_and_ordered(context: &str, layers: &[Layer], plan: &Plan) {
    let assignments = plan.assignments();
    assert_eq!(
        assignments.len(),
        layers.len(),
        "{context}: a layer was left out"
    );
    let placed: Vec<usize> = assignments.iter().map(|a| a.layer).collect();
    assert_eq!(placed, stacking(layers), "{context}: layers reordered");
    for pair in assignments.windows(2) {
        assert!(
            pair[0].zpos < pair[1].zpos,
            "{context}: zpos not increasing: {assignments:?}"
        );
    }
    let mut planes: Vec<PlaneId> = assignments.iter().map(|a| a.plane).collect();
    planes.sort();
    planes.dedup();
    assert_eq!(planes.len(), layers.len(), "{context}: a plane used twice");
}

/// The buffers the plan shows, bottom to top, as the fake should scan out.
fn expected_scanout(layers: &[Layer], plan: &Plan) -> Vec<PlaneState> {
    plan.assignments()
        .iter()
        .map(|a| PlaneState {
            plane: a.plane,
            buffer: layers[a.layer].buffer,
            zpos: a.zpos,
        })
        .collect()
}

/// Shows `layers` and latches them; returns the plan used.
fn show(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Plan {
    let plan = engine.validate(&frame(layers)).unwrap();
    engine.commit(&frame(layers), &plan).unwrap();
    engine.backend_mut().vsync();
    while engine.poll_event().unwrap().is_some() {}
    plan
}

fn scanout(engine: &Engine<FakeBackend>) -> Option<Vec<PlaneState>> {
    engine.backend().scanout(OUT).map(<[PlaneState]>::to_vec)
}

/// A small linear congruential generator, so the sweep is seeded and
/// reproducible without a dependency.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as u32
    }

    fn below(&mut self, n: u32) -> u32 {
        self.next() % n
    }
}

// ------------------------------------------- (1) too many layers: refused

#[test]
fn more_layers_than_planes_is_refused_and_the_shown_frame_stays() {
    for (name, caps, usable) in topologies() {
        let mut engine = engine(caps);
        // A frame that fits is on screen first.
        let shown: Vec<Layer> = (0..usable as u32).map(|i| layer(i + 1, i as i32)).collect();
        let plan = show(&mut engine, &shown);
        let before = scanout(&engine);
        assert_eq!(before, Some(expected_scanout(&shown, &plan)), "{name}");
        let commits = engine.backend().commit_count();

        // One layer more than planes, with fresh buffers.
        let base = usable as u32 + 1;
        let too_many: Vec<Layer> = (0..=usable as u32)
            .map(|i| layer(base + i, i as i32))
            .collect();
        let refused = engine.validate(&frame(&too_many)).map(|_| ());
        assert!(
            matches!(refused, Err(Error::Plan(PlanError::NoPlane { .. }))),
            "{name}: {refused:?}"
        );
        assert_eq!(
            engine.present(&frame(&too_many)).map(|_| ()),
            refused,
            "{name}"
        );

        assert_eq!(engine.backend().commit_count(), commits, "{name}");
        assert_eq!(engine.backend().pending(OUT), None, "{name}");
        engine.backend_mut().vsync();
        assert_eq!(scanout(&engine), before, "{name}: screen changed");
        assert_eq!(engine.poll_event(), Ok(None), "{name}");
    }
}

#[test]
fn more_layers_than_the_engine_holds_is_too_many_layers() {
    let mut engine = engine(bcm2712(15));
    let shown = [layer(1, 0), layer(2, 1)];
    show(&mut engine, &shown);
    let before = scanout(&engine);
    let commits = engine.backend().commit_count();

    let too_many: Vec<Layer> = (0..17).map(|i| layer(3 + i, i as i32)).collect();
    let expected = Err(Error::Plan(PlanError::TooManyLayers { count: 17 }));
    assert_eq!(engine.validate(&frame(&too_many)).map(|_| ()), expected);
    assert_eq!(engine.present(&frame(&too_many)).map(|_| ()), expected);
    assert_eq!(engine.backend().commit_count(), commits);
    assert_eq!(engine.backend().check_count(), 1, "only the shown frame");
    assert_eq!(scanout(&engine), before);
}

// ------------------------------- (2) seeded sweep: every layer, in order

#[test]
fn seeded_sweep_every_accepted_plan_keeps_every_layer_in_order() {
    let mut rng = Lcg(0x5eed_0607);
    let mut accepted = 0;
    let mut refused = 0;
    for round in 0..400 {
        let topologies = topologies();
        let (name, caps, usable) = topologies[rng.below(topologies.len() as u32) as usize];
        let count = 1 + rng.below(usable as u32 + 2) as usize;
        // Small z range so that ties (stacked in frame order) are common.
        let layers: Vec<Layer> = (0..count as u32)
            .map(|i| layer(i + 1, rng.below(5) as i32 - 2))
            .collect();
        let context = format!("round {round} {name} {count} layers");
        let mut engine = engine(caps);
        match engine.validate(&frame(&layers)) {
            Ok(plan) => {
                assert!(count <= usable, "{context}: more layers than planes");
                assert_full_and_ordered(&context, &layers, &plan);
                let submission = engine.commit(&frame(&layers), &plan);
                assert!(submission.is_ok(), "{context}: {submission:?}");
                engine.backend_mut().vsync();
                assert_eq!(
                    scanout(&engine),
                    Some(expected_scanout(&layers, &plan)),
                    "{context}"
                );
                // Scanned out in stacking order.
                let buffers: Vec<BufferId> =
                    scanout(&engine).unwrap().iter().map(|p| p.buffer).collect();
                let expected: Vec<BufferId> = stacking(&layers)
                    .iter()
                    .map(|&i| layers[i].buffer)
                    .collect();
                assert_eq!(buffers, expected, "{context}");
                accepted += 1;
            }
            Err(error) => {
                // Full hardware composition is the only outcome offered;
                // with no plan nothing is committed.
                assert!(
                    count > usable,
                    "{context}: refused a fitting frame: {error:?}"
                );
                assert!(
                    matches!(error, Error::Plan(PlanError::NoPlane { .. })),
                    "{context}: {error:?}"
                );
                assert_eq!(engine.backend().commit_count(), 0, "{context}");
                assert_eq!(scanout(&engine), None, "{context}");
                refused += 1;
            }
        }
    }
    // The sweep exercised both sides.
    assert!(accepted > 100 && refused > 20, "{accepted} / {refused}");
}

// ------------------------- (3) backend refuses the top layer's placement

/// The frame index of the top layer.
fn top(layers: &[Layer]) -> usize {
    *stacking(layers).last().unwrap()
}

#[test]
fn refusing_the_top_layers_plane_gives_another_full_plan_never_a_weaker_one() {
    let mut outcomes = Vec::new();
    for (name, caps, usable) in topologies() {
        for count in 2..=usable.min(5) {
            let layers: Vec<Layer> = (0..count as u32)
                .map(|i| layer(i + 1, (count as i32 - i as i32) % 3))
                .collect();
            let context = format!("{name} {count} layers");
            let first = engine(caps).validate(&frame(&layers)).unwrap();
            let top_index = top(&layers);
            let top_plane = first
                .assignments()
                .iter()
                .find(|a| a.layer == top_index)
                .unwrap()
                .plane;

            let mut engine = engine(caps);
            engine.backend_mut().set_check_hook(move |frame, plan| {
                let top = *stacking(frame.layers).last().unwrap();
                !plan
                    .assignments()
                    .iter()
                    .any(|a| a.layer == top && a.plane == top_plane)
            });
            match engine.validate(&frame(&layers)) {
                Ok(plan) => {
                    assert_full_and_ordered(&context, &layers, &plan);
                    let on = plan
                        .assignments()
                        .iter()
                        .find(|a| a.layer == top_index)
                        .unwrap();
                    assert_ne!(on.plane, top_plane, "{context}");
                    engine.commit(&frame(&layers), &plan).unwrap();
                    engine.backend_mut().vsync();
                    assert_eq!(
                        scanout(&engine),
                        Some(expected_scanout(&layers, &plan)),
                        "{context}"
                    );
                }
                Err(error) => {
                    assert!(
                        matches!(
                            error,
                            Error::Plan(
                                PlanError::BackendRejected { .. } | PlanError::LimitExceeded
                            )
                        ),
                        "{context}: {error:?}"
                    );
                    assert_eq!(engine.backend().commit_count(), 0, "{context}");
                    outcomes.push((context, false));
                    continue;
                }
            }
            outcomes.push((context, true));
        }
    }
    // As found: with free zpos ranges another full assignment is found
    // every time.
    let refused: Vec<_> = outcomes.iter().filter(|(_, found)| !found).collect();
    assert!(refused.is_empty(), "refused: {refused:?}");
    assert!(outcomes.len() >= 10);
}

#[test]
fn a_backend_that_refuses_the_top_layer_anywhere_gets_the_frame_refused() {
    // The hook accepts only plans without the top layer: the planner never
    // offers one, so every candidate is refused and so is the frame.
    for (name, caps, usable) in topologies() {
        let mut engine = engine(caps);
        let shown = [layer(20, 0)];
        show(&mut engine, &shown);
        let before = scanout(&engine);
        let commits = engine.backend().commit_count();

        let offered_without_top = Rc::new(Cell::new(0u32));
        let seen = Rc::clone(&offered_without_top);
        engine.backend_mut().set_check_hook(move |frame, plan| {
            let top = *stacking(frame.layers).last().unwrap();
            let has_top = plan.assignments().iter().any(|a| a.layer == top);
            if !has_top {
                seen.set(seen.get() + 1);
            }
            !has_top
        });
        let count = usable.min(4) as u32;
        let layers: Vec<Layer> = (0..count).map(|i| layer(i + 1, i as i32)).collect();
        let result = engine.present(&frame(&layers));
        assert!(
            matches!(
                result,
                Err(Error::Plan(
                    PlanError::BackendRejected { .. } | PlanError::LimitExceeded
                ))
            ),
            "{name}: {result:?}"
        );
        assert_eq!(
            offered_without_top.get(),
            0,
            "{name}: a weaker plan was offered"
        );
        assert_eq!(engine.backend().commit_count(), commits, "{name}");
        assert_eq!(scanout(&engine), before, "{name}");
    }
}

#[test]
fn a_backend_that_wants_the_top_layer_lower_gets_the_frame_refused() {
    // The hook refuses every plan in which the top layer has the highest
    // zpos, which is every plan that keeps the stacking order. A plan that
    // swaps the top layer below another would pass; none is offered.
    for (name, caps, _) in topologies() {
        let mut engine = engine(caps);
        let reordered = Rc::new(Cell::new(false));
        let seen = Rc::clone(&reordered);
        engine.backend_mut().set_check_hook(move |frame, plan| {
            let top = *stacking(frame.layers).last().unwrap();
            let highest = plan.assignments().iter().max_by_key(|a| a.zpos).unwrap();
            if highest.layer != top {
                seen.set(true);
            }
            highest.layer != top
        });
        let layers = [layer(1, 3), layer(2, 0), layer(3, 1)];
        let result = engine.validate(&frame(&layers));
        assert!(
            matches!(
                result,
                Err(Error::Plan(
                    PlanError::BackendRejected { .. } | PlanError::LimitExceeded
                ))
            ),
            "{name}: {result:?}"
        );
        assert!(!reordered.get(), "{name}: a reordered plan was offered");
        assert_eq!(engine.backend().commit_count(), 0, "{name}");
    }
}

#[test]
fn with_one_legal_assignment_a_refusal_rejects_the_frame() {
    let mut engine = engine(fixed_pair());
    let shown = [layer(5, 0), layer(6, 1)];
    show(&mut engine, &shown);
    let before = scanout(&engine);

    engine
        .backend_mut()
        .set_check_hook(|frame, plan| plan.assignments().len() < frame.layers.len());
    let layers = [layer(1, 0), layer(2, 1)];
    assert_eq!(
        engine.present(&frame(&layers)),
        Err(Error::Plan(PlanError::BackendRejected { candidates: 1 }))
    );
    assert_eq!(engine.backend().commit_count(), 1);
    assert_eq!(scanout(&engine), before);
}

// -------------------------- (4) advice is never applied on its own

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        (1..=BUFFERS).contains(&buffer.0).then(info)
    }
}

fn compose_options() -> AdviseOptions {
    AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Premultiplied,
        }),
        ..AdviseOptions::default()
    }
}

#[test]
fn advice_to_compose_does_not_change_validate_or_commit() {
    for (name, caps, usable) in topologies() {
        let mut engine = engine(caps);
        let shown = [layer(20, 0)];
        show(&mut engine, &shown);
        let before = scanout(&engine);
        let commits = engine.backend().commit_count();

        let layers: Vec<Layer> = (0..=usable as u32)
            .map(|i| layer(i + 1, i as i32))
            .collect();
        let first = engine.validate(&frame(&layers)).map(|_| ());
        assert!(
            matches!(first, Err(Error::Plan(PlanError::NoPlane { .. }))),
            "{name}: {first:?}"
        );
        let checks = engine.backend().check_count();

        let advice = advise(
            &frame(&layers),
            engine.capabilities(),
            &Buffers,
            &compose_options(),
            |_, _| Verdict::Accept,
        )
        .unwrap();
        assert!(!advice.is_direct(), "{name}: advice suggests composing");
        let composed: Vec<usize> = advice
            .layers()
            .iter()
            .enumerate()
            .filter(|(_, l)| matches!(l.placement, Placement::Compose))
            .map(|(i, _)| i)
            .collect();
        assert!(!composed.is_empty(), "{name}");

        // The engine still refuses the frame the same way, and advise
        // touched neither the backend nor the screen.
        assert_eq!(engine.backend().check_count(), checks, "{name}");
        assert_eq!(
            engine.validate(&frame(&layers)).map(|_| ()),
            first,
            "{name}"
        );
        assert_eq!(engine.present(&frame(&layers)).map(|_| ()), first, "{name}");
        assert_eq!(engine.backend().commit_count(), commits, "{name}");
        assert_eq!(scanout(&engine), before, "{name}");

        // Following the advice is the caller's act: a plan for the frame
        // without the composed layers is valid for that frame only and
        // cannot be used to commit the original one.
        let reduced: Vec<Layer> = layers
            .iter()
            .enumerate()
            .filter(|(i, _)| !composed.contains(i))
            .map(|(_, l)| *l)
            .collect();
        let plan = engine.validate(&frame(&reduced)).unwrap();
        assert_eq!(
            engine.commit(&frame(&layers), &plan),
            Err(Error::PlanMismatch),
            "{name}"
        );
        assert_eq!(engine.backend().commit_count(), commits, "{name}");
        assert_eq!(scanout(&engine), before, "{name}");
    }
}

#[test]
fn direct_advice_matches_a_full_plan_and_changes_nothing() {
    // Item 4: when every layer fits, advice is direct (nothing composed) and
    // the engine's plan is fully hardware-composed with or without asking.
    for (name, caps, usable) in topologies() {
        let mut engine = engine(caps);
        let layers: Vec<Layer> = (0..usable.min(3) as u32)
            .map(|i| layer(i + 1, i as i32))
            .collect();
        let before = engine.validate(&frame(&layers)).unwrap();
        let advice = advise(
            &frame(&layers),
            engine.capabilities(),
            &Buffers,
            &compose_options(),
            |_, _| Verdict::Accept,
        )
        .unwrap();
        assert!(advice.is_direct(), "{name}");
        assert_eq!(advice.promoted(), layers.len(), "{name}");
        let after = engine.validate(&frame(&layers)).unwrap();
        assert_eq!(after, before, "{name}");
        assert_full_and_ordered(name, &layers, &after);
        assert_eq!(engine.backend().commit_count(), 0, "{name}");
    }
}
