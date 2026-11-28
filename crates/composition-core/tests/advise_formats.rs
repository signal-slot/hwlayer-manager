//! Tests of `composition_core::advise` against per-plane pixel-format
//! constraints. They add to `advise.rs` and `advise_props.rs` and do not
//! repeat them: the planes here differ only in the formats they list.
//!
//! * (a) a layer is never placed on a plane that does not list its format;
//! * (b) a layer whose format no plane lists is composed, with
//!   `Blocker::Static` and `RejectReasons::FORMAT`;
//! * (c) plane order. The API does not document that the result is
//!   independent of the order of `Capabilities::planes`. What it documents is
//!   that `Assignment::plane_index` is the index in that list and that
//!   `Assignment::plane` is the plane's id; `plane_index_and_id_are_those_of_the_list`
//!   pins that mapping. Whether the same layers are promoted when the list is
//!   permuted is only *observed* on the matrix below and is tested as such
//!   (`observed_promotion_does_not_depend_on_plane_order`); a failure of that
//!   test is a change of behaviour, not necessarily a bug.
//!
//! The pseudo-random cases use a small LCG written here (no dependency).
//! A failure prints the seed.

use composition_core::{
    advise, Advice, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo, BufferLookup,
    Capabilities, ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons, Size, Transform,
    Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;
const RG16: PixelFormat = PixelFormat::RGB565;
const NV12: PixelFormat = PixelFormat::NV12;
const YUYV: PixelFormat = PixelFormat::YUYV;
/// A fourcc no plane lists.
const HWL0: PixelFormat = PixelFormat::fourcc(b"HWL0");
const ALL_FORMATS: [PixelFormat; 6] = [XR24, AR24, RG16, NV12, YUYV, HWL0];
const SCREEN: Size = Size::new(640, 480);

struct Lookup(Vec<BufferInfo>);

impl BufferLookup for Lookup {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.get(buffer.0 as usize).copied()
    }
}

fn plane(id: u32, formats: &[PixelFormat]) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        plane_alpha: true,
        blend_modes: 0b111,
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Range { min: 0, max: 3 },
        ..PlaneCaps::default()
    };
    for f in formats {
        p.formats.push(FormatModifier::linear(*f)).unwrap();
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

/// One small, opaque layer per format, side by side, stacked in list order.
fn scene(formats: &[PixelFormat]) -> (Vec<Layer>, Lookup) {
    let mut layers = Vec::new();
    let mut buffers = Vec::new();
    for (i, f) in formats.iter().enumerate() {
        buffers.push(BufferInfo {
            size: Size::new(64, 64),
            format: *f,
            modifier: Modifier::LINEAR,
        });
        layers.push(Layer::new(
            BufferId(i as u32),
            Rect::new(0, 0, 64, 64),
            Rect::new(70 * i as i32, 0, 64, 64),
            i as i32,
        ));
    }
    (layers, Lookup(buffers))
}

fn options() -> AdviseOptions {
    AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    }
}

fn run(c: &Capabilities, layers: &[Layer], lookup: &Lookup) -> Advice {
    let frame = Frame {
        output: OUT,
        layers,
    };
    advise(&frame, c, lookup, &options(), |_, _| Verdict::Accept).expect("advice")
}

fn lists(c: &Capabilities, plane_index: usize, f: PixelFormat) -> bool {
    c.planes[plane_index].formats.iter().any(|m| m.format == f)
}

fn promoted_mask(advice: &Advice) -> Vec<bool> {
    advice
        .layers()
        .iter()
        .map(|l| matches!(l.placement, Placement::Plane(_)))
        .collect()
}

/// Checks (a), (b) and the plane-index mapping of (c) for one case.
fn check(c: &Capabilities, formats: &[PixelFormat], context: &str) -> Advice {
    let (layers, lookup) = scene(formats);
    let advice = run(c, &layers, &lookup);
    assert_eq!(advice.layers().len(), formats.len(), "{context}");
    let anywhere = |f: PixelFormat| (0..c.planes.len()).any(|i| lists(c, i, f));
    for (i, la) in advice.layers().iter().enumerate() {
        match la.placement {
            Placement::Plane(a) => {
                // (a) and the documented index/id mapping.
                assert_eq!(a.layer, i, "{context}");
                assert_eq!(c.planes[a.plane_index].id, a.plane, "{context}");
                assert!(
                    lists(c, a.plane_index, formats[i]),
                    "{context}: layer {i} ({:?}) on plane {:?} that does not list it",
                    formats[i],
                    a.plane
                );
                assert_eq!(la.blocker, Blocker::None, "{context}");
            }
            Placement::Compose => {
                if !anywhere(formats[i]) {
                    // (b)
                    assert_eq!(la.blocker, Blocker::Static, "{context}: layer {i}");
                    assert!(la.reasons.contains(RejectReasons::FORMAT), "{context}");
                }
            }
            Placement::Hidden => panic!("{context}: layer {i} is on screen, not hidden"),
        }
        if !anywhere(formats[i]) {
            assert_eq!(la.placement, Placement::Compose, "{context}: layer {i}");
        }
    }
    // The composition target is on a plane that lists its format.
    if let Some(t) = advice.compose() {
        assert!(lists(c, t.plane_index, XR24), "{context}: target plane");
    }
    // A plane is used at most once.
    let mut used: Vec<usize> = advice
        .layers()
        .iter()
        .filter_map(|l| match l.placement {
            Placement::Plane(a) => Some(a.plane_index),
            _ => None,
        })
        .chain(advice.compose().map(|a| a.plane_index))
        .collect();
    let n = used.len();
    used.sort_unstable();
    used.dedup();
    assert_eq!(used.len(), n, "{context}: a plane is used twice");
    advice
}

/// Hand-written matrix: three planes with differing format sets.
fn matrix() -> Vec<PlaneCaps> {
    vec![
        plane(10, &[XR24, RG16]),
        plane(11, &[AR24, NV12]),
        plane(12, &[XR24, AR24, YUYV]),
    ]
}

fn plane_of(advice: &Advice, layer: usize) -> PlaneId {
    match advice.layers()[layer].placement {
        Placement::Plane(a) => a.plane,
        other => panic!("layer {layer} is {other:?}, not on a plane"),
    }
}

#[test]
fn each_layer_lands_only_where_its_format_is_listed() {
    let c = caps(&matrix());
    for formats in [
        vec![RG16],
        vec![NV12],
        vec![YUYV],
        vec![RG16, NV12],
        vec![XR24, AR24, YUYV],
        vec![RG16, NV12, YUYV],
    ] {
        let advice = check(&c, &formats, &format!("{formats:?}"));
        assert!(advice.is_direct(), "{formats:?} should need no composing");
        assert_eq!(advice.promoted(), formats.len());
    }
}

#[test]
fn format_listed_on_one_plane_goes_to_that_plane() {
    let c = caps(&matrix());
    assert_eq!(plane_of(&check(&c, &[RG16], "RG16"), 0), PlaneId(10));
    assert_eq!(plane_of(&check(&c, &[NV12], "NV12"), 0), PlaneId(11));
    assert_eq!(plane_of(&check(&c, &[YUYV], "YUYV"), 0), PlaneId(12));
}

#[test]
fn format_no_plane_lists_is_composed() {
    let c = caps(&matrix());
    let advice = check(&c, &[HWL0], "HWL0 alone");
    let la = advice.layers()[0];
    assert_eq!(la.placement, Placement::Compose);
    assert_eq!(la.blocker, Blocker::Static);
    assert!(la.reasons.contains(RejectReasons::FORMAT));
    assert!(advice.compose().is_some());
    assert_eq!(advice.promoted(), 0);
}

#[test]
fn unsupported_layer_is_composed_while_others_may_stay_on_planes() {
    let c = caps(&matrix());
    // Top layer unsupported: the lower two can stay on planes.
    let advice = check(&c, &[RG16, NV12, HWL0], "top unsupported");
    assert_eq!(advice.layers()[2].placement, Placement::Compose);
    assert!(matches!(advice.layers()[0].placement, Placement::Plane(_)));
    assert!(matches!(advice.layers()[1].placement, Placement::Plane(_)));
    // In the middle the composed run is contiguous and may take neighbours,
    // but the unsupported layer is always in it.
    let advice = check(&c, &[RG16, HWL0, NV12], "middle unsupported");
    assert_eq!(advice.layers()[1].placement, Placement::Compose);
}

#[test]
fn format_on_a_plane_that_cannot_reach_the_output_does_not_count() {
    let mut off = plane(20, &[HWL0]);
    off.outputs = 0;
    let mut planes = matrix();
    planes.push(off);
    let c = caps(&planes);
    let advice = check(&c, &[HWL0], "plane without the output");
    assert_eq!(advice.layers()[0].placement, Placement::Compose);
}

#[test]
fn plane_index_and_id_are_those_of_the_list() {
    let mut planes = matrix();
    planes.reverse();
    let c = caps(&planes);
    let advice = check(&c, &[RG16, NV12, YUYV], "reversed list");
    for l in advice.layers() {
        let Placement::Plane(a) = l.placement else {
            panic!("expected planes")
        };
        assert_eq!(c.planes[a.plane_index].id, a.plane);
    }
    assert_eq!(plane_of(&advice, 0), PlaneId(10));
}

fn permutations(n: usize) -> Vec<Vec<usize>> {
    fn rec(cur: &mut Vec<usize>, rest: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if rest.is_empty() {
            out.push(cur.clone());
            return;
        }
        for i in 0..rest.len() {
            let v = rest.remove(i);
            cur.push(v);
            rec(cur, rest, out);
            cur.pop();
            rest.insert(i, v);
        }
    }
    let mut out = Vec::new();
    rec(&mut Vec::new(), &mut (0..n).collect(), &mut out);
    out
}

/// Observed, not documented: which layers are promoted does not depend on
/// the order of the plane list for this matrix. Which plane takes a layer
/// when several list its format is not compared.
#[test]
fn observed_promotion_does_not_depend_on_plane_order() {
    let base = matrix();
    for formats in [
        vec![RG16, NV12, YUYV],
        vec![XR24, AR24, XR24],
        vec![RG16, HWL0, NV12],
        vec![HWL0, YUYV, AR24, RG16],
    ] {
        let (layers, lookup) = scene(&formats);
        let reference = promoted_mask(&run(&caps(&base), &layers, &lookup));
        for perm in permutations(base.len()) {
            let planes: Vec<PlaneCaps> = perm.iter().map(|&i| base[i]).collect();
            let context = format!("{formats:?} order {perm:?}");
            let advice = check(&caps(&planes), &formats, &context);
            assert_eq!(promoted_mask(&advice), reference, "{context}");
        }
    }
}

/// Tiny LCG (Numerical Recipes constants), enough for case selection.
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

#[test]
fn random_format_matrices_never_break_a_plane_constraint() {
    const SEED: u64 = 0x5eed_f0a7;
    let mut rng = Lcg(SEED);
    for case in 0..400 {
        let plane_count = 1 + rng.below(4) as usize;
        let mut planes = Vec::new();
        for p in 0..plane_count {
            let mut set: Vec<PixelFormat> = Vec::new();
            for f in &ALL_FORMATS[..5] {
                if rng.below(2) == 0 {
                    set.push(*f);
                }
            }
            // Plane 0 always takes the composition target's format.
            if p == 0 && !set.contains(&XR24) {
                set.push(XR24);
            }
            planes.push(plane(30 + p as u32, &set));
        }
        let c = caps(&planes);
        let layer_count = 1 + rng.below(5) as usize;
        let formats: Vec<PixelFormat> = (0..layer_count)
            .map(|_| ALL_FORMATS[rng.below(ALL_FORMATS.len() as u32) as usize])
            .collect();
        let context = format!("seed {SEED:#x} case {case} {formats:?}");
        check(&c, &formats, &context);
    }
}
