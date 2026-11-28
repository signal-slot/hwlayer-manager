//! Tests of `composition_core::advise` on degenerate inputs: what it returns
//! today for an empty scene, a single layer, no usable planes or the smallest
//! plane set, and layers that are hidden, zero-sized or fully transparent.
//! Host tests only; they pin the observed behaviour of the code at the time
//! of writing and make no hardware or timing claim.
//!
//! What the public API can and cannot express:
//! - Zero layers, one layer, no planes, one plane, a plane attached to no
//!   output, and no outputs at all: all expressible and covered.
//! - Hidden layers: `Placement::Hidden` is produced for a layer entirely off
//!   the output; covered. `Layer` has no visibility flag, so "hidden" can
//!   only mean off-output.
//! - Zero-sized layers: a layer with an empty source or destination is not
//!   hidden, it is a whole-call error (`InvalidSource`/`InvalidDestination`);
//!   covered.
//! - Fully transparent layers: `alpha == 0` is expressible. `advise` does not
//!   treat it specially (neither hidden nor refused); covered.
//!
//! Each test says what the call returns today. Surprising results are marked
//! "NOTE" so the handoff can pick them up.

use composition_core::{
    advise, Advice, AdviceError, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo,
    BufferLookup, Capabilities, ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps,
    OutputId, PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Transform,
    Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const W: u32 = 640;
const H: u32 = 480;

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

fn buffers() -> Buffers {
    Buffers(vec![(
        BufferId(1),
        BufferInfo {
            size: Size::new(W, H),
            format: XR24,
            modifier: Modifier::LINEAR,
        },
    )])
}

/// One output of `W`x`H` and no planes.
fn no_planes() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(W, H),
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps
}

/// A plane taking XRGB8888, unscaled, at zpos 0, on the outputs in the mask.
fn plane(id: u32, outputs: u32) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Primary,
        outputs,
        plane_alpha: true,
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Fixed(0),
        ..PlaneCaps::default()
    };
    p.formats.push(FormatModifier::linear(XR24)).unwrap();
    p
}

/// The smallest plane set that takes a full-output layer: one plane.
fn one_plane() -> Capabilities {
    let mut caps = no_planes();
    caps.planes.push(plane(10, 1)).unwrap();
    caps
}

fn layer(z: i32) -> Layer {
    let full = Rect::new(0, 0, W, H);
    Layer::new(BufferId(1), full, full, z)
}

fn options(compose: bool) -> AdviseOptions {
    AdviseOptions {
        compose: compose.then_some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    }
}

fn run(caps: &Capabilities, layers: &[Layer], compose: bool) -> Result<Advice, AdviceError> {
    advise(
        &Frame {
            output: OUT,
            layers,
        },
        caps,
        &buffers(),
        &options(compose),
        |_, _| Verdict::Accept,
    )
}

/// An empty frame is advised even on hardware without planes: no layer
/// entries, nothing promoted, nothing composed, direct.
#[test]
fn zero_layers() {
    for caps in [no_planes(), one_plane()] {
        for compose in [false, true] {
            let a = run(&caps, &[], compose).unwrap();
            assert_eq!(a.output(), OUT);
            assert!(a.layers().is_empty());
            assert_eq!(a.promoted(), 0);
            assert!(a.is_direct());
            assert!(a.compose().is_none());
            assert_eq!(a.compose_run(), None);
            assert_eq!(a.candidates(), 1);
        }
    }
}

/// One full-output layer on the one-plane set goes on the plane, without
/// composition, whether or not a composition target is allowed.
#[test]
fn one_layer_fits_one_plane() {
    for compose in [false, true] {
        let a = run(&one_plane(), &[layer(0)], compose).unwrap();
        assert_eq!(a.layers().len(), 1);
        assert!(matches!(a.layers()[0].placement, Placement::Plane(_)));
        assert_eq!(a.layers()[0].blocker, Blocker::None);
        assert_eq!(a.promoted(), 1);
        assert!(a.is_direct());
        assert!(a.compose().is_none());
        assert_eq!(a.candidates(), 1);
    }
}

/// No planes at all, one layer. With a composition target there is nowhere to
/// put even the target: `NoComposePlane`. Without a target the call succeeds
/// and reports the layer as composed by the caller, with a static blocker.
#[test]
fn no_planes_one_layer() {
    let caps = no_planes();
    let err = run(&caps, &[layer(0)], true).unwrap_err();
    assert!(matches!(err, AdviceError::NoComposePlane { .. }), "{err:?}");

    let a = run(&caps, &[layer(0)], false).unwrap();
    assert_eq!(a.layers().len(), 1);
    assert_eq!(a.layers()[0].placement, Placement::Compose);
    assert_eq!(a.layers()[0].blocker, Blocker::Static);
    assert!(a.compose().is_none());
    assert!(!a.is_direct());
    assert_eq!(a.promoted(), 0);
}

/// A plane that reaches no output is as good as no plane.
#[test]
fn plane_on_no_output() {
    let mut caps = no_planes();
    caps.planes.push(plane(10, 0)).unwrap();
    let err = run(&caps, &[layer(0)], true).unwrap_err();
    assert!(matches!(err, AdviceError::NoComposePlane { .. }), "{err:?}");
    let a = run(&caps, &[layer(0)], false).unwrap();
    assert_eq!(a.layers()[0].placement, Placement::Compose);
    assert_eq!(a.layers()[0].blocker, Blocker::Static);
}

/// No outputs at all: every frame is an `UnknownOutput` error, even an empty
/// one.
#[test]
fn no_outputs() {
    let caps = Capabilities::default();
    assert_eq!(
        run(&caps, &[], false).unwrap_err(),
        AdviceError::UnknownOutput(OUT)
    );
    assert_eq!(
        run(&caps, &[layer(0)], true).unwrap_err(),
        AdviceError::UnknownOutput(OUT)
    );
}

/// The smallest plane set (one plane) with two full-output layers: only one
/// plane exists, so with a target both are composed into it; without a
/// target both are reported as composed.
#[test]
fn one_plane_two_layers() {
    let caps = one_plane();
    let layers = [layer(0), layer(1)];
    let a = run(&caps, &layers, true).unwrap();
    assert_eq!(a.promoted(), 0);
    assert_eq!(a.compose_run(), Some((0, 1)));
    assert!(a.compose().is_some());
    for l in a.layers() {
        assert_eq!(l.placement, Placement::Compose);
    }
    let b = run(&caps, &layers, false).unwrap();
    assert!(b.compose().is_none());
    assert!(!b.is_direct());
    for l in b.layers() {
        assert_eq!(l.placement, Placement::Compose);
    }
}

/// A layer entirely off the output is `Hidden`; a frame of only such layers
/// is direct with nothing promoted, even with no planes at all.
#[test]
fn all_layers_hidden() {
    let mut off = layer(0);
    off.destination = Rect::new(W as i32, 0, W, H);
    for caps in [no_planes(), one_plane()] {
        for compose in [false, true] {
            let a = run(&caps, &[off, off], compose).unwrap();
            assert_eq!(a.layers().len(), 2);
            for l in a.layers() {
                assert_eq!(l.placement, Placement::Hidden);
                assert_eq!(l.blocker, Blocker::None);
            }
            assert_eq!(a.promoted(), 0);
            assert!(a.is_direct());
            assert!(a.compose().is_none());
        }
    }
}

/// Zero-sized layers are not hidden: an empty destination or an empty source
/// is a whole-call error, whatever the planes.
#[test]
fn zero_sized_layers_are_errors() {
    let mut no_dst = layer(0);
    no_dst.destination = Rect::new(0, 0, 0, H);
    let mut no_src = layer(0);
    no_src.source = Rect::new(0, 0, W, 0);
    for caps in [no_planes(), one_plane()] {
        assert_eq!(
            run(&caps, &[no_dst], true).unwrap_err(),
            AdviceError::InvalidDestination { layer: 0 }
        );
        assert_eq!(
            run(&caps, &[layer(0), no_src], false).unwrap_err(),
            AdviceError::InvalidSource { layer: 1 }
        );
    }
}

/// A fully transparent layer (`alpha == 0`) gets no special treatment.
/// NOTE: advise does not hide it, so it still takes a plane or a place in
/// the composed run.
#[test]
fn transparent_layer_is_still_placed() {
    let mut clear = layer(0);
    clear.alpha = 0;
    let a = run(&one_plane(), &[clear], false).unwrap();
    assert!(matches!(a.layers()[0].placement, Placement::Plane(_)));
    assert_eq!(a.promoted(), 1);

    let b = run(&no_planes(), &[clear], false).unwrap();
    assert_eq!(b.layers()[0].placement, Placement::Compose);
    assert_eq!(b.layers()[0].blocker, Blocker::Static);

    let mut clear2 = clear;
    clear2.z_order = 1;
    let c = run(&one_plane(), &[clear, clear2], true).unwrap();
    assert_eq!(c.promoted(), 0);
    assert_eq!(c.compose_run(), Some((0, 1)));
}
