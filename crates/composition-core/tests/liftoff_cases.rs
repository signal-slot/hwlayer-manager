//! Six libliftoff test cases, ported as scenes and run through
//! `composition_core::advise`.
//!
//! **This is a scene port, not a run of libliftoff.** libliftoff is not
//! built, linked or called here, and nothing in this file measures it. Each
//! test restates what the libliftoff test case sets up and expects, as read
//! from source in `docs/libliftoff-tests-source.md` (libliftoff commit
//! `c4226a79b7a52f59bb51789b1eda112658609125`, files `test/test_alloc.c`
//! and `test/test_prop.c`), and asserts what `advise` returns for the
//! equivalent `Capabilities` and `Frame`. The expected libliftoff outcomes
//! are taken from that document, not re-derived from libliftoff.
//!
//! Translation (inferred, section 9 of that document):
//!
//! * libliftoff's per-layer "compatible planes" list comes from its mock
//!   DRM device. Core has no such list, so layer `n` gets a buffer of its
//!   own pixel format `fmt(n)`, and a plane lists exactly the formats of the
//!   layers that may sit on it.
//! * libliftoff's four-plane setup is: primary (zpos 0), cursor (zpos 2),
//!   overlay A (zpos 1), overlay B (zpos 1). Those values are the guesses
//!   its test comments state; here they are `Zpos::Fixed`.
//! * libliftoff's results are "placed on plane X" or "not placed, the frame
//!   needs composition"; here `Placement::Plane` and `Advice::is_direct`.
//!
//! Where `advise` and libliftoff differ, the test asserts what `advise`
//! returns and a comment says why. A difference is not a defect claim: the
//! two planners answer slightly different questions.
//!
//! Not expressed (see the commit body): the composition-layer cases, the
//! forced-composition case, the `FB_ID` 0 cases, all `test_dynamic.c` and
//! `test_priority.c` cases (they need state across frames), arbitrary layer
//! properties, and the API-contract cases.

use composition_core::{
    advise, Advice, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities,
    ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat,
    Placement, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Transform, Verdict, Zpos, ALPHA_OPAQUE,
};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);

// Plane ids, named as in libliftoff's test_alloc.c.
const P: PlaneId = PlaneId(1);
const C: PlaneId = PlaneId(2);
const A: PlaneId = PlaneId(3);
const B: PlaneId = PlaneId(4);

/// The format that stands for "layer `n`" in a plane's compatibility list.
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
        // Buffers of the composition target are not looked up by `advise`
        // for the caller's layers; only plane compatibility matters, and
        // plane `P` lists `fmt(9)` for it (see `alloc_caps`).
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

/// The four planes of `test_alloc.c`. `p`, `c`, `a`, `b` list the layers
/// (by number) each plane is compatible with. The primary also takes the
/// composition target (`fmt(9)`), as libliftoff's primary takes its
/// composition layer.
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

/// libliftoff `test_alloc.c` `simple-3x` (commit c4226a7): a big layer on
/// the primary, a small one on the cursor plane, a small one on overlay A,
/// each with exactly one compatible plane; expected P, C, A, no composition.
///
/// Same outcome. The layer zpos values give the plane order of the setup
/// (primary 0, overlay 1, cursor 2).
#[test]
fn simple_3x_matches() {
    let mut s = Scene::new(alloc_caps(&[1], &[3], &[2], &[]));
    s.layer(0, (0, 0), (1920, 1080));
    s.layer(1, (0, 0), (100, 100));
    s.layer(2, (0, 0), (100, 100));
    let a = s.advise();
    assert!(a.is_direct());
    assert_eq!(on(&a, 0), Some(P));
    assert_eq!(on(&a, 1), Some(A));
    assert_eq!(on(&a, 2), Some(C));
}

/// libliftoff `test_alloc.c` `zpos-2x-fail` (commit c4226a7): the lower
/// layer (zpos 1, small) is compatible only with the cursor plane, the upper
/// layer (zpos 2, big) only with the primary. The cursor plane sits above
/// the primary, so the lower layer cannot be placed there; libliftoff leaves
/// it unplaced, the upper layer is on P, and composition is needed.
///
/// Documented difference: `advise` also needs composition, but its model is
/// one composed run drawn into a buffer that takes a plane. The run must
/// contain the lower layer, and the composition target then needs the
/// primary, so the upper layer cannot also stay on the primary. `advise`
/// therefore composes both layers, where libliftoff leaves the upper one on
/// P. Asserted: not direct, nothing on the cursor plane, both composed.
#[test]
fn zpos_2x_fail_differs_in_what_stays_on_a_plane() {
    let mut s = Scene::new(alloc_caps(&[2], &[1], &[], &[]));
    s.layer(1, (0, 0), (100, 100));
    s.layer(2, (0, 0), (1920, 1080));
    let a = s.advise();
    assert!(!a.is_direct());
    assert_eq!(on(&a, 0), None);
    assert_eq!(on(&a, 1), None);
    assert_eq!(a.layers()[0].placement, Placement::Compose);
    assert_eq!(a.layers()[1].placement, Placement::Compose);
}

/// libliftoff `test_alloc.c` `zpos-3x-disjoint` (commit c4226a7): a big
/// layer on P (zpos 1), a small one on the cursor plane (zpos 2) and a
/// small one at 100,100 on overlay A (zpos 3). The plane order (C above A)
/// contradicts the layer order, but the layers do not intersect, so
/// libliftoff places all three and needs no composition.
///
/// Documented difference: `advise` (through `plan`) keeps plane zpos
/// strictly increasing with the stacking order and has no intersection test
/// (`docs/libliftoff-tests-source.md` section 3, "S7"), so it does not
/// report this scene as direct. Only that is asserted.
#[test]
fn zpos_3x_disjoint_differs_no_intersection_rule() {
    let mut s = Scene::new(alloc_caps(&[1], &[2], &[3], &[]));
    s.layer(1, (0, 0), (1920, 1080));
    s.layer(2, (0, 0), (100, 100));
    s.layer(3, (100, 100), (100, 100));
    let a = s.advise();
    // libliftoff: direct, P / C / A. advise: not direct.
    assert!(!a.is_direct());
}

/// libliftoff `test_alloc.c` `zpos-2x-reverse` (commit c4226a7): the small
/// layer (zpos 2) is listed first and may use P or A, the big layer
/// (zpos 1) is listed second and may use P or A. Frame order does not
/// matter, zpos does: big on P, small on A, no composition.
///
/// Same outcome.
#[test]
fn zpos_2x_reverse_matches() {
    let mut s = Scene::new(alloc_caps(&[1, 2], &[], &[1, 2], &[]));
    s.layer(2, (0, 0), (100, 100));
    s.layer(1, (0, 0), (1920, 1080));
    let a = s.advise();
    assert!(a.is_direct());
    assert_eq!(on(&a, 0), Some(A));
    assert_eq!(on(&a, 1), Some(P));
}

/// libliftoff `test_prop.c` `default-alpha` (commit c4226a7): of two
/// overlays only one has an `alpha` property. A layer with alpha 0.5 is
/// refused by the plane without it and accepted by the one with it; an
/// opaque layer (0xFFFF, the default) is accepted by both.
///
/// Same outcome, expressed with `PlaneCaps::plane_alpha` and `Layer::alpha`.
#[test]
fn default_alpha_matches() {
    let no_alpha = plane(A, PlaneKind::Overlay, 1, &[1, 9]);
    let mut with_alpha = plane(B, PlaneKind::Overlay, 1, &[1, 9]);
    with_alpha.plane_alpha = true;

    // Half transparent, only the plane without alpha: not placed.
    let mut s = Scene::new(caps(&[no_alpha]));
    s.layer(1, (0, 0), (256, 256)).alpha = 0x8000;
    let a = s.advise();
    assert!(!a.is_direct());
    assert_eq!(on(&a, 0), None);

    // Half transparent, both planes: the one with alpha.
    let mut s = Scene::new(caps(&[no_alpha, with_alpha]));
    s.layer(1, (0, 0), (256, 256)).alpha = 0x8000;
    let a = s.advise();
    assert!(a.is_direct());
    assert_eq!(on(&a, 0), Some(B));

    // Opaque, only the plane without alpha: placed.
    let mut s = Scene::new(caps(&[no_alpha]));
    s.layer(1, (0, 0), (256, 256));
    assert_eq!(s.layers[0].alpha, ALPHA_OPAQUE);
    let a = s.advise();
    assert!(a.is_direct());
    assert_eq!(on(&a, 0), Some(A));
}

/// libliftoff `test_prop.c` `immutable-zpos` (commit c4226a7): two overlays
/// with immutable zpos 1 and 2; layers with zpos 42 and 43 land on them in
/// plane order, and swapping the layers' zpos swaps the planes.
///
/// Same outcome, with `Zpos::Fixed(1)` and `Zpos::Fixed(2)`.
#[test]
fn immutable_zpos_matches() {
    let two = caps(&[
        plane(A, PlaneKind::Overlay, 1, &[1, 2]),
        plane(B, PlaneKind::Overlay, 2, &[1, 2]),
    ]);
    let mut s = Scene::new(two);
    s.layer(42, (0, 0), (256, 256));
    s.layer(43, (128, 128), (256, 256));
    let a = s.advise();
    assert!(a.is_direct());
    assert_eq!(on(&a, 0), Some(A));
    assert_eq!(on(&a, 1), Some(B));

    s.layers[0].z_order = 43;
    s.layers[1].z_order = 42;
    let a = s.advise();
    assert!(a.is_direct());
    assert_eq!(on(&a, 0), Some(B));
    assert_eq!(on(&a, 1), Some(A));
}
