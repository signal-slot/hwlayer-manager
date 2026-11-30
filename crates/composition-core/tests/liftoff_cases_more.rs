//! More libliftoff `test_alloc.c` table cases (intersect, domino, 4x), ported
//! as scenes and run through `composition_core::advise`.
//!
//! **This is a scene port, not a run of libliftoff.** Nothing here builds,
//! links or measures libliftoff. Cases and expected outcomes are as read from
//! source in `docs/libliftoff-tests-source.md` section 3 (libliftoff commit
//! `c4226a79b7a52f59bb51789b1eda112658609125`). The translation is that of
//! `liftoff_cases.rs` (one unique pixel format per layer; the helper below is
//! a local copy): "Sec3" means the planes C, A, B; "none" means no plane
//! lists the layer's format. Layer `n` is the layer of libliftoff zpos `n`.
//!
//! Where `advise` differs from libliftoff the test asserts what `advise`
//! returns and says so. A difference is not a defect claim: `advise` has no
//! intersection rule and no priority model, and plans one composed run.
//!
//! Skipped: the `composition-*` cases, which need libliftoff's composition
//! layer (`liftoff_output_set_composition_layer`), a concept `advise` does
//! not have; and the cases already ported in `liftoff_cases.rs`.

use composition_core::{
    advise, Advice, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities,
    ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat,
    Placement, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Transform, Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);

const P: PlaneId = PlaneId(1);
const C: PlaneId = PlaneId(2);
const A: PlaneId = PlaneId(3);
const B: PlaneId = PlaneId(4);

const BIG: (u32, u32) = (1920, 1080);
const SMALL: (u32, u32) = (100, 100);

fn fmt(n: u8) -> PixelFormat {
    PixelFormat::fourcc(&[b'L', b'0', b'0', b'0' + n])
}

fn plane(id: PlaneId, kind: PlaneKind, zpos: i32, compatible: &[u8]) -> PlaneCaps {
    let mut p = PlaneCaps {
        id,
        kind,
        outputs: 1,
        plane_alpha: false,
        blend_modes: BlendMode::Opaque.mask(),
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Fixed(zpos),
        ..PlaneCaps::default()
    };
    for n in compatible {
        p.formats.push(FormatModifier::linear(fmt(*n))).unwrap();
    }
    p
}

fn caps(planes: &[PlaneCaps]) -> Capabilities {
    let mut c = Capabilities::default();
    c.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in planes {
        c.planes.push(*p).unwrap();
    }
    c
}

/// A scene: layer `n` (1-based) has buffer `n` of format `fmt(n)`.
struct Scene {
    caps: Capabilities,
    layers: Vec<Layer>,
    sizes: Vec<Size>,
}

impl BufferLookup for Scene {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let i = buffer.0 as usize;
        (1..=self.sizes.len()).contains(&i).then(|| BufferInfo {
            size: self.sizes[i - 1],
            format: fmt(i as u8),
            modifier: Modifier::LINEAR,
        })
    }
}

impl Scene {
    fn new(caps: Capabilities) -> Self {
        Self {
            caps,
            layers: Vec::new(),
            sizes: Vec::new(),
        }
    }

    /// Adds the next layer, of `size` at `at`, stacking order `z`.
    fn layer(&mut self, z: i32, at: (i32, i32), size: (u32, u32)) -> &mut Layer {
        let n = self.layers.len() as u32 + 1;
        self.sizes.push(Size::new(size.0, size.1));
        self.layers.push(Layer::new(
            BufferId(n),
            Rect::new(0, 0, size.0, size.1),
            Rect::new(at.0, at.1, size.0, size.1),
            z,
        ));
        self.layers.last_mut().unwrap()
    }

    fn advise(&self) -> Advice {
        let options = AdviseOptions {
            compose: Some(ComposeTarget {
                format: fmt(9),
                modifier: Modifier::LINEAR,
                blend: BlendMode::Opaque,
            }),
            ..AdviseOptions::default()
        };
        let frame = Frame {
            output: OUT,
            layers: &self.layers,
        };
        advise(&frame, &self.caps, self, &options, |_, _| Verdict::Accept)
            .expect("advise accepts the scene")
    }
}

/// The plane of input layer `i`, or `None` if it is not on a plane.
fn on(advice: &Advice, i: usize) -> Option<PlaneId> {
    match advice.layers()[i].placement {
        Placement::Plane(a) => Some(a.plane),
        _ => None,
    }
}

/// The four planes of `test_alloc.c`; the primary also takes the composition
/// target (`fmt(9)`).
fn alloc_caps(p: &[u8], c: &[u8], a: &[u8], b: &[u8]) -> Capabilities {
    let mut with_target = p.to_vec();
    with_target.push(9);
    caps(&[
        plane(P, PlaneKind::Primary, 0, &with_target),
        plane(C, PlaneKind::Cursor, 2, c),
        plane(A, PlaneKind::Overlay, 1, a),
        plane(B, PlaneKind::Overlay, 1, b),
    ])
}

/// libliftoff `zpos-3x-intersect-fail` (c4226a7): z1 big P -> P; z3 small
/// (no plane) -> none; z2 small (C, A) -> none; composition needed. The
/// unplaceable top layer forces the intersecting z2 to composition.
///
/// Differs in z1. Both need composition and leave z2 and z3 off the planes;
/// libliftoff keeps z1 on P, `advise` composes it as well (the composed run
/// needs the primary). Asserted: not direct, all three composed.
#[test]
fn zpos_3x_intersect_fail_differs_in_z1() {
    let mut s = Scene::new(alloc_caps(&[1], &[2], &[2], &[]));
    s.layer(1, (0, 0), BIG);
    s.layer(2, (0, 0), SMALL);
    s.layer(3, (0, 0), SMALL);
    let a = s.advise();
    assert!(!a.is_direct());
    for i in 0..3 {
        assert_eq!(on(&a, i), None);
        assert_eq!(a.layers()[i].placement, Placement::Compose);
    }
}

/// libliftoff `zpos-3x-intersect-partial` (c4226a7): z1 big P -> P; z2 small
/// C only -> none (C is above A, z3 takes A); z3 small A only -> A;
/// composition needed. Plane order contradicts layer order for intersecting
/// layers, so only one of the two is placed.
///
/// Differs in z1. libliftoff: z1 on P, z3 on A. `advise`: z3 on A, z1 and z2
/// composed. Asserted: not direct, z3 on A, z1 and z2 composed.
#[test]
fn zpos_3x_intersect_partial_differs_in_z1() {
    let mut s = Scene::new(alloc_caps(&[1], &[2], &[3], &[]));
    s.layer(1, (0, 0), BIG);
    s.layer(2, (0, 0), SMALL);
    s.layer(3, (0, 0), SMALL);
    let a = s.advise();
    assert!(!a.is_direct());
    assert_eq!(on(&a, 2), Some(A));
    assert_eq!(a.layers()[0].placement, Placement::Compose);
    assert_eq!(a.layers()[1].placement, Placement::Compose);
}

/// libliftoff `zpos-3x-disjoint-partial` (c4226a7): z1 big P -> P; z3 small
/// (no plane) -> none; z2 small at 100,100 C only -> C; composition needed.
/// z2 does not intersect z3, so it stays placed.
///
/// Differs. `advise` has no intersection rule and composes everything when a
/// layer has no plane. Asserted: not direct, no layer on a plane.
#[test]
fn zpos_3x_disjoint_partial_differs_no_intersection_rule() {
    let mut s = Scene::new(alloc_caps(&[1], &[2], &[], &[]));
    s.layer(1, (0, 0), BIG);
    s.layer(2, (100, 100), SMALL);
    s.layer(3, (0, 0), SMALL);
    let a = s.advise();
    assert!(!a.is_direct());
    for i in 0..3 {
        assert_eq!(on(&a, i), None);
    }
}

/// libliftoff `zpos-4x-intersect-partial` (c4226a7): four intersecting
/// layers, four planes; A and B share zpos 1 with undefined order. z1 big
/// P -> P; z4 small (C, A, B) -> C; z2 small (C, A, B) -> none; z3 small
/// (C, A, B) -> B; composition needed (only three planes used).
///
/// Differs. `advise` also uses three planes' worth: z3 on A, z4 on C, but
/// z1 and z2 are composed (the composition target takes P), and the choice
/// between the equal-zpos planes A and B is advise's (A), libliftoff's
/// result (B) is one of two valid orders. Asserted: not direct, z3 on an
/// equal-zpos overlay (A or B), z4 on C, z1 and z2 composed.
#[test]
fn zpos_4x_intersect_partial_differs_in_what_is_composed() {
    let mut s = Scene::new(alloc_caps(&[1], &[2, 3, 4], &[2, 3, 4], &[2, 3, 4]));
    s.layer(1, (0, 0), BIG);
    s.layer(2, (0, 0), SMALL);
    s.layer(3, (0, 0), SMALL);
    s.layer(4, (0, 0), SMALL);
    let a = s.advise();
    assert!(!a.is_direct());
    assert!(matches!(on(&a, 2), Some(p) if p == A || p == B));
    assert_eq!(on(&a, 3), Some(C));
    assert_eq!(a.layers()[0].placement, Placement::Compose);
    assert_eq!(a.layers()[1].placement, Placement::Compose);
}

/// libliftoff `zpos-4x-disjoint` (c4226a7): z1 big P -> P; z4 small
/// (C, A, B) -> C; z2 small B only -> B; z3 small at 100,100 A only -> A; no
/// composition. The layers z2 and z3 do not intersect, so the equal zpos of
/// A and B does not matter to libliftoff.
///
/// Differs. `advise` has no intersection rule and wants strictly increasing
/// plane zpos with layer order, so it cannot put z2 on B and z3 on A (equal
/// zpos). Asserted: not direct, z3 on A, z4 on C, z1 and z2 composed.
#[test]
fn zpos_4x_disjoint_differs_no_intersection_rule() {
    let mut s = Scene::new(alloc_caps(&[1], &[4], &[3, 4], &[2, 4]));
    s.layer(1, (0, 0), BIG);
    s.layer(2, (0, 0), SMALL);
    s.layer(3, (100, 100), SMALL);
    s.layer(4, (0, 0), SMALL);
    let a = s.advise();
    assert!(!a.is_direct());
    assert_eq!(on(&a, 2), Some(A));
    assert_eq!(on(&a, 3), Some(C));
    assert_eq!(a.layers()[0].placement, Placement::Compose);
    assert_eq!(a.layers()[1].placement, Placement::Compose);
}

/// libliftoff `zpos-4x-disjoint-alt` (c4226a7): as `zpos-4x-disjoint` with
/// the planes of z2 and z3 swapped: z2 A only -> A; z3 B only -> B; z4
/// (C, A, B) -> C; no composition.
///
/// Differs, for the same reason. Asserted: not direct, z3 on B, z4 on C, z1
/// and z2 composed.
#[test]
fn zpos_4x_disjoint_alt_differs_no_intersection_rule() {
    let mut s = Scene::new(alloc_caps(&[1], &[4], &[2, 4], &[3, 4]));
    s.layer(1, (0, 0), BIG);
    s.layer(2, (0, 0), SMALL);
    s.layer(3, (100, 100), SMALL);
    s.layer(4, (0, 0), SMALL);
    let a = s.advise();
    assert!(!a.is_direct());
    assert_eq!(on(&a, 2), Some(B));
    assert_eq!(on(&a, 3), Some(C));
    assert_eq!(a.layers()[0].placement, Placement::Compose);
    assert_eq!(a.layers()[1].placement, Placement::Compose);
}

/// libliftoff `zpos-4x-domino-fail` (c4226a7): z1 big P -> P; z4 small (no
/// plane) -> none; z2 small at 100,100 (C, A, B) -> none; z3 small at 50,50
/// (C, A, B) -> none; composition needed. The top layer has no plane, so
/// libliftoff drops the layers it intersects, and z2 follows although it is
/// disjoint from z4 itself, because it intersects z3.
///
/// Partly agrees. Layers z2, z3 and z4 are not on a plane in both; the
/// difference is z1: libliftoff keeps it on P, `advise` composes it too (the
/// composed run needs the primary for its target). Asserted: not direct, no
/// layer on a plane, all four composed.
#[test]
fn zpos_4x_domino_fail_differs_in_z1() {
    let mut s = Scene::new(alloc_caps(&[1], &[2, 3], &[2, 3], &[2, 3]));
    s.layer(1, (0, 0), BIG);
    s.layer(2, (100, 100), SMALL);
    s.layer(3, (50, 50), SMALL);
    s.layer(4, (0, 0), SMALL);
    let a = s.advise();
    assert!(!a.is_direct());
    for i in 0..4 {
        assert_eq!(on(&a, i), None);
        assert_eq!(a.layers()[i].placement, Placement::Compose);
    }
}

/// libliftoff `zpos-4x-domino-partial` (c4226a7): z1 big P -> P; z4 small
/// (no plane) -> none; z3 small at 100,100 (C, A, B) -> C; z2 small at 50,50
/// (C, A, B) -> none; composition needed. Here z3 is disjoint from z4 and
/// stays placed in libliftoff.
///
/// Differs. `advise` has no intersection rule: with a layer on no plane it
/// composes everything. Asserted: not direct, no layer on a plane.
#[test]
fn zpos_4x_domino_partial_differs_no_intersection_rule() {
    let mut s = Scene::new(alloc_caps(&[1], &[2, 3], &[2, 3], &[2, 3]));
    s.layer(1, (0, 0), BIG);
    s.layer(2, (50, 50), SMALL);
    s.layer(3, (100, 100), SMALL);
    s.layer(4, (0, 0), SMALL);
    let a = s.advise();
    assert!(!a.is_direct());
    for i in 0..4 {
        assert_eq!(on(&a, i), None);
    }
}
