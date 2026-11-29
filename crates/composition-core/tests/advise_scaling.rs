//! Tests that `composition_core::advise` respects the scaling and size
//! constraints of the capability model (`docs/advisory-planner-design.md`).
//!
//! The model constrains a layer per plane (`crates/composition-core/src/caps.rs`):
//!
//! - `PlaneCaps::scaling == None`: the source and destination sizes must
//!   match; a layer that needs scaling cannot go there.
//! - `PlaneCaps::scaling == Some(ScaleLimits)`: each axis is checked against
//!   `max_upscale` or `max_downscale` as 16.16 fixed-point factors.
//! - `PlaneCaps::max_source`: the largest accepted source region; a taller
//!   or wider source cannot go there.
//! - Destinations are bounded by the output: entirely off the output, a layer
//!   is hidden and takes no plane; partly off, it is clipped to the visible
//!   part; a partly off destination whose visible part has no exact source
//!   region (a rotation, or a cut needing fractional source pixels) cannot
//!   be planned at all and is composed with `Blocker::Clip`.
//! - `PlaneCaps::full_output_only`: the visible destination must cover the
//!   whole output.
//!
//! The model has no per-plane maximum *destination* size: destinations are
//! bounded by the output through clipping, and nothing here claims more than
//! that. `tests/advise.rs` covers the general behaviour of `advise`; this
//! file checks only the constraints above, with hand-built scenes whose
//! expected answers are spelled out, and one seeded random pass (no
//! dependency) that re-checks the same constraints from an independent
//! reference.

#![forbid(unsafe_code)]

use composition_core::limits::MAX_PLANES;
use composition_core::planner::{plan, Plan, PlanError};
use composition_core::{
    advise, explain_layer, Advice, AdviceError, AdviseOptions, Assignment, BlendMode, Blocker,
    BufferId, BufferInfo, BufferLookup, Capabilities, ComposeTarget, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, ScaleLimits, Size, Transform, Verdict, Zpos, COMPOSE_LAYER,
};

const OUT: OutputId = OutputId(0);
const OUT_SIZE: Size = Size::new(1920, 1080);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);
const XR24: PixelFormat = PixelFormat::XRGB8888;

/// The composition target used when composition is allowed: an opaque
/// full-output XR24 buffer, which every fixture plane accepts.
const TARGET: ComposeTarget = ComposeTarget {
    format: XR24,
    modifier: Modifier::LINEAR,
    blend: BlendMode::Opaque,
};

const NO_SCALE: Option<ScaleLimits> = None;
const ANY_SCALE: Option<ScaleLimits> = Some(ScaleLimits {
    max_upscale: 8 << 16,
    max_downscale: 8 << 16,
});
/// Up to 2x enlargement and 4x reduction.
const UP2_DOWN4: Option<ScaleLimits> = Some(ScaleLimits {
    max_upscale: 2 << 16,
    max_downscale: 4 << 16,
});
const UP4_DOWN4: Option<ScaleLimits> = Some(ScaleLimits {
    max_upscale: 4 << 16,
    max_downscale: 4 << 16,
});

// ------------------------------------------------------------------ fixtures

fn plane(id: u32, scaling: Option<ScaleLimits>, max_source: Option<Size>) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: PlaneKind::Overlay,
        outputs: 1,
        scaling,
        max_source,
        plane_alpha: true,
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Range { min: 0, max: 7 },
        ..PlaneCaps::default()
    };
    p.formats.push(FormatModifier::linear(XR24)).unwrap();
    p
}

fn caps_with(planes: &[PlaneCaps]) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: OUT_SIZE,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in planes {
        caps.planes.push(*p).unwrap();
    }
    caps
}

/// A scene: one 1920x1080 output, XR24 buffers and the layers shown on it.
struct Scene {
    caps: Capabilities,
    buffers: Vec<(BufferId, BufferInfo)>,
    layers: Vec<Layer>,
}

impl BufferLookup for Scene {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.buffers
            .iter()
            .find(|(id, _)| *id == buffer)
            .map(|(_, info)| *info)
    }
}

fn scene(planes: &[PlaneCaps], buffers: &[(u32, Size)], layers: &[Layer]) -> Scene {
    Scene {
        caps: caps_with(planes),
        buffers: buffers
            .iter()
            .map(|(id, size)| {
                (
                    BufferId(*id),
                    BufferInfo {
                        size: *size,
                        format: XR24,
                        modifier: Modifier::LINEAR,
                    },
                )
            })
            .collect(),
        layers: layers.to_vec(),
    }
}

impl Scene {
    fn frame(&self) -> Frame<'_> {
        Frame {
            output: OUT,
            layers: &self.layers,
        }
    }

    /// `advise` with the composition target allowed.
    fn advise(&self) -> Result<Advice, AdviceError> {
        let options = AdviseOptions {
            compose: Some(TARGET),
            ..AdviseOptions::default()
        };
        self.advise_with(&options)
    }

    fn advise_with(&self, options: &AdviseOptions) -> Result<Advice, AdviceError> {
        advise(&self.frame(), &self.caps, self, options, |_, _| {
            Verdict::Accept
        })
    }

    fn plan_result(&self) -> Result<Plan, PlanError> {
        plan(&self.frame(), &self.caps, self)
    }

    /// `explain_layer` rows of one layer, per plane index.
    fn rows(&self, layer: usize) -> [RejectReasons; MAX_PLANES] {
        let mut rows = [RejectReasons::NONE; MAX_PLANES];
        let layer = &self.layers[layer];
        let info = self.buffer_info(layer.buffer).unwrap();
        explain_layer(layer, &info, &self.caps, OUT, &mut rows).unwrap();
        rows
    }
}

/// The plane assignment of a layer that `advise` put on a plane.
fn placed(advice: &Advice, layer: usize) -> Assignment {
    match advice.layers()[layer].placement {
        Placement::Plane(a) => a,
        other => panic!("layer {layer}: expected a plane, got {other:?}"),
    }
}

/// The same 16.16 axis check the planner makes, restated with wide
/// arithmetic so the expected factors are obvious.
fn axis_ok(from: u32, to: u32, limits: ScaleLimits) -> bool {
    let (from, to) = (from as u128, to as u128);
    if to > from {
        to << 16 <= from * limits.max_upscale as u128
    } else {
        from << 16 <= to * limits.max_downscale as u128
    }
}

/// What stops `layer` on `plane`, judging only the scaling and source-size
/// constraints (the constraints this file is about).
fn scaling_and_source_reasons(layer: &Layer, plane: &PlaneCaps) -> RejectReasons {
    let mut r = RejectReasons::NONE;
    let (sw, sh) = (layer.source.width, layer.source.height);
    let (dw, dh) = (layer.destination.width, layer.destination.height);
    if (sw, sh) != (dw, dh)
        && !plane
            .scaling
            .is_some_and(|s| axis_ok(sw, dw, s) && axis_ok(sh, dh, s))
    {
        r |= RejectReasons::SCALING;
    }
    if plane
        .max_source
        .is_some_and(|m| sw > m.width || sh > m.height)
    {
        r |= RejectReasons::SOURCE_SIZE;
    }
    r
}

/// The intersection of per-plane reason sets, rebuilt from bits. In the
/// scenes below only SCALING and SOURCE_SIZE can ever be set, so this is
/// exact; any other bit that appeared would make an assertion fail.
fn intersect(rows: &[RejectReasons]) -> RejectReasons {
    let bits = rows.iter().fold(u32::MAX, |acc, r| acc & r.bits());
    let mut out = RejectReasons::NONE;
    for reason in [RejectReasons::SCALING, RejectReasons::SOURCE_SIZE] {
        if bits & reason.bits() != 0 {
            out |= reason;
        }
    }
    out
}

// --------------------------------------------------------------------- tests

/// A layer needing scaling is not put on a plane that cannot scale; the
/// scaler plane is chosen instead, and `explain_layer` says why the other
/// plane cannot take it.
#[test]
fn scaled_layer_lands_on_the_scaler_plane() {
    let s = scene(
        &[plane(1, NO_SCALE, None), plane(2, ANY_SCALE, None)],
        &[(1, Size::new(640, 480))],
        &[Layer::new(
            BufferId(1),
            Rect::new(0, 0, 640, 480),
            Rect::new(320, 60, 1280, 960), // 2x enlargement
            0,
        )],
    );
    let advice = s.advise().unwrap();
    assert!(advice.is_direct());
    let a = placed(&advice, 0);
    assert_eq!((a.plane, a.plane_index), (PlaneId(2), 1));
    assert!(s.caps.planes[a.plane_index].scaling.is_some());
    assert_eq!(advice.layers()[0].blocker, Blocker::None);
    assert_eq!(advice.candidates(), 1);

    let rows = s.rows(0);
    assert_eq!(
        (rows[0], rows[1]),
        (RejectReasons::SCALING, RejectReasons::NONE)
    );
}

/// With one unscaled and one scaled layer and two planes, the scaled layer
/// goes to the scaler plane and the unscaled one may use the plane that
/// cannot scale: the constraint does not force composition when a scaler is
/// free.
#[test]
fn unscaled_and_scaled_layers_split_over_the_planes() {
    let s = scene(
        &[plane(1, NO_SCALE, None), plane(2, ANY_SCALE, None)],
        &[(1, Size::new(640, 480)), (2, Size::new(1920, 1080))],
        &[
            Layer::new(BufferId(2), FULL, FULL, 0),
            Layer::new(
                BufferId(1),
                Rect::new(0, 0, 640, 480),
                Rect::new(0, 0, 1280, 960),
                1,
            ),
        ],
    );
    let advice = s.advise().unwrap();
    assert!(advice.is_direct());
    assert_eq!(advice.promoted(), 2);
    assert_eq!(placed(&advice, 0).plane, PlaneId(1));
    assert!(s.caps.planes[placed(&advice, 0).plane_index]
        .scaling
        .is_none());
    assert_eq!(placed(&advice, 1).plane, PlaneId(2));
    assert!(s.caps.planes[placed(&advice, 1).plane_index]
        .scaling
        .is_some());
}

/// When no plane can take the scaling on its own, the layer is composed and
/// its advice names `Blocker::Static` with `RejectReasons::SCALING`; the
/// same reasons come out of `explain_layer` for every plane.
#[test]
fn scaled_layer_is_composed_when_no_plane_can_scale_it() {
    let s = scene(
        &[plane(1, NO_SCALE, None), plane(2, UP2_DOWN4, None)],
        &[(1, Size::new(480, 270))],
        &[Layer::new(
            BufferId(1),
            Rect::new(0, 0, 480, 270),
            FULL, // 4x enlargement, beyond every plane
            0,
        )],
    );
    let rows = s.rows(0);
    assert_eq!(rows[0], RejectReasons::SCALING);
    assert_eq!(rows[1], RejectReasons::SCALING);
    assert_eq!(
        s.plan_result(),
        Err(PlanError::NoPlane {
            layer: 0,
            reasons: RejectReasons::SCALING,
        })
    );

    let advice = s.advise().unwrap();
    let l = advice.layers()[0];
    assert_eq!(l.placement, Placement::Compose);
    assert_eq!(l.blocker, Blocker::Static);
    assert_eq!(l.reasons, RejectReasons::SCALING);
    assert_eq!(advice.compose_run(), Some((0, 0)));
    assert_eq!(advice.candidates(), 1);
    let compose = advice.compose().unwrap();
    assert_eq!(compose.layer, COMPOSE_LAYER);
    assert_eq!(compose.plane, PlaneId(1)); // the target is unscaled, so any plane takes it
    assert_eq!(compose.source, FULL);
    assert_eq!(compose.destination, FULL);

    // Without a composition target the layer is still named, with no target.
    let no_compose = s.advise_with(&AdviseOptions::default()).unwrap();
    let l = no_compose.layers()[0];
    assert_eq!(l.placement, Placement::Compose);
    assert_eq!(l.blocker, Blocker::Static);
    assert_eq!(l.reasons, RejectReasons::SCALING);
    assert!(no_compose.compose().is_none());
    assert!(!no_compose.is_direct());
}

/// The per-axis 16.16 factors of `ScaleLimits` decide which plane takes a
/// layer: exactly-at-limit is accepted, beyond it is not, and a plane whose
/// `max_downscale` is 1.0 may still enlarge along the other axis.
#[test]
fn scale_factors_beyond_the_plane_limit_are_respected() {
    let planes = [plane(1, UP2_DOWN4, None), plane(2, UP4_DOWN4, None)];

    // Enlarge 640x360 to exactly 2x: within plane 1's max_upscale.
    let s = scene(
        &planes,
        &[(1, Size::new(640, 360))],
        &[Layer::new(
            BufferId(1),
            Rect::new(0, 0, 640, 360),
            Rect::new(0, 0, 1280, 720),
            0,
        )],
    );
    assert_eq!(placed(&s.advise().unwrap(), 0).plane_index, 0);

    // Enlarge 3x: beyond plane 1 (2x), so the 4x plane takes it.
    let s = scene(
        &planes,
        &[(1, Size::new(640, 360))],
        &[Layer::new(BufferId(1), Rect::new(0, 0, 640, 360), FULL, 0)],
    );
    let rows = s.rows(0);
    assert_eq!(rows[0], RejectReasons::SCALING);
    let a = placed(&s.advise().unwrap(), 0);
    assert_eq!((a.plane, a.plane_index), (PlaneId(2), 1));

    // Reduce 1920x1080 to exactly 4x: within plane 1's max_downscale.
    let s = scene(
        &planes,
        &[(1, Size::new(1920, 1080))],
        &[Layer::new(BufferId(1), FULL, Rect::new(0, 0, 480, 270), 0)],
    );
    assert_eq!(placed(&s.advise().unwrap(), 0).plane_index, 0);

    // Reduce to 479x269: the width axis needs 4.008x, beyond both planes'
    // 4x, so the layer is composed with the scaling reason.
    let s = scene(
        &planes,
        &[(1, Size::new(1920, 1080))],
        &[Layer::new(BufferId(1), FULL, Rect::new(0, 0, 479, 269), 0)],
    );
    let rows = s.rows(0);
    assert_eq!(rows[0], RejectReasons::SCALING);
    assert_eq!(rows[1], RejectReasons::SCALING);
    let advice = s.advise().unwrap();
    assert_eq!(advice.layers()[0].blocker, Blocker::Static);
    assert_eq!(advice.layers()[0].reasons, RejectReasons::SCALING);
    assert_eq!(advice.compose_run(), Some((0, 0)));

    // Enlarging only the width: plane 1 (up 2x, down exactly 1x) takes it,
    // because the height axis stays at 1.0; the plane without a scaler
    // still cannot.
    let s = scene(
        &[
            plane(
                1,
                Some(ScaleLimits {
                    max_upscale: 2 << 16,
                    max_downscale: 1 << 16,
                }),
                None,
            ),
            plane(2, NO_SCALE, None),
        ],
        &[(1, Size::new(640, 480))],
        &[Layer::new(
            BufferId(1),
            Rect::new(0, 0, 640, 480),
            Rect::new(0, 0, 1280, 480),
            0,
        )],
    );
    let rows = s.rows(0);
    assert_eq!(rows[0], RejectReasons::NONE);
    assert_eq!(rows[1], RejectReasons::SCALING);
    assert_eq!(placed(&s.advise().unwrap(), 0).plane_index, 0);
}

/// `max_source` rejects a source region wider or taller than the plane
/// allows; a plane without the cap takes it. With the cap on every plane,
/// even the full-output composition target is rejected.
#[test]
fn source_size_limits_are_respected() {
    // Width cap: 1024 > 800.
    let s = scene(
        &[
            plane(1, NO_SCALE, Some(Size::new(800, 600))),
            plane(2, NO_SCALE, None),
        ],
        &[(1, Size::new(1024, 768))],
        &[Layer::new(
            BufferId(1),
            Rect::new(0, 0, 1024, 768),
            Rect::new(0, 0, 1024, 768),
            0,
        )],
    );
    let rows = s.rows(0);
    assert_eq!(rows[0], RejectReasons::SOURCE_SIZE);
    let a = placed(&s.advise().unwrap(), 0);
    assert_eq!((a.plane, a.plane_index), (PlaneId(2), 1));

    // Height cap: 768 > 400, while the width would fit.
    let s = scene(
        &[
            plane(1, NO_SCALE, Some(Size::new(2048, 400))),
            plane(2, NO_SCALE, None),
        ],
        &[(1, Size::new(1024, 768))],
        &[Layer::new(
            BufferId(1),
            Rect::new(0, 0, 1024, 768),
            Rect::new(0, 0, 1024, 768),
            0,
        )],
    );
    assert_eq!(s.rows(0)[0], RejectReasons::SOURCE_SIZE);
    assert_eq!(placed(&s.advise().unwrap(), 0).plane_index, 1);

    // Every plane capped, and the composition target (full output) is too
    // large as well, so there is nothing to compose onto.
    let capped = scene(
        &[
            plane(1, NO_SCALE, Some(Size::new(800, 600))),
            plane(2, NO_SCALE, Some(Size::new(800, 600))),
        ],
        &[(1, Size::new(1024, 768))],
        &[Layer::new(
            BufferId(1),
            Rect::new(0, 0, 1024, 768),
            Rect::new(0, 0, 1024, 768),
            0,
        )],
    );
    let rows = capped.rows(0);
    assert_eq!(rows[0], RejectReasons::SOURCE_SIZE);
    assert_eq!(rows[1], RejectReasons::SOURCE_SIZE);
    assert_eq!(
        capped.advise(),
        Err(AdviceError::NoComposePlane {
            reasons: RejectReasons::SOURCE_SIZE,
        })
    );
    // With composition forbidden the call is Ok and names the layer.
    let advice = capped.advise_with(&AdviseOptions::default()).unwrap();
    let l = advice.layers()[0];
    assert_eq!(l.placement, Placement::Compose);
    assert_eq!(l.blocker, Blocker::Static);
    assert_eq!(l.reasons, RejectReasons::SOURCE_SIZE);
    assert!(advice.compose().is_none());
}

/// A layer entirely off the output is hidden, takes no plane and no
/// composition, and frees a plane: three layers with two planes still plan
/// directly when one layer is not on the output at all.
#[test]
fn layer_off_the_output_takes_no_plane() {
    let s = scene(
        &[plane(1, NO_SCALE, None), plane(2, ANY_SCALE, None)],
        &[(1, Size::new(640, 480)), (2, Size::new(1920, 1080))],
        &[
            Layer::new(BufferId(2), FULL, FULL, 0),
            Layer::new(
                BufferId(1),
                Rect::new(0, 0, 640, 480),
                Rect::new(1920, 0, 640, 480), // starts exactly at the right edge: off the output
                1,
            ),
            Layer::new(
                BufferId(1),
                Rect::new(0, 0, 640, 480),
                Rect::new(0, 0, 1280, 960),
                2,
            ),
        ],
    );
    let advice = s.advise().unwrap();
    assert!(advice.is_direct());
    assert_eq!(advice.promoted(), 2);
    assert_eq!(placed(&advice, 0).plane, PlaneId(1));
    assert_eq!(
        advice.layers()[1].placement,
        Placement::Hidden,
        "the off-output layer must take no plane"
    );
    assert_eq!(advice.layers()[1].blocker, Blocker::None);
    assert!(advice.layers()[1].reasons.is_empty());
    assert_eq!(placed(&advice, 2).plane, PlaneId(2));
    assert!(advice.compose().is_none());
    assert_eq!(s.plan_result().unwrap().assignments().len(), 2);
}

/// Destinations partly off the output are clipped: the advised assignment
/// carries the visible destination and the matching source region, and the
/// destination fits inside the output.
#[test]
fn partly_off_output_destinations_are_clipped() {
    let source = Rect::new(0, 0, 400, 300);

    // 100 off the left, 50 off the top.
    let s = scene(
        &[plane(1, NO_SCALE, None)],
        &[(1, Size::new(400, 300))],
        &[Layer::new(
            BufferId(1),
            source,
            Rect::new(-100, -50, 400, 300),
            0,
        )],
    );
    let a = placed(&s.advise().unwrap(), 0);
    assert_eq!(a.source, Rect::new(100, 50, 300, 250));
    assert_eq!(a.destination, Rect::new(0, 0, 300, 250));
    assert!(a.destination.fits_within(OUT_SIZE));

    // Off the right and bottom: the source keeps its origin.
    let s = scene(
        &[plane(1, NO_SCALE, None)],
        &[(1, Size::new(400, 300))],
        &[Layer::new(
            BufferId(1),
            source,
            Rect::new(1720, 980, 400, 300),
            0,
        )],
    );
    let a = placed(&s.advise().unwrap(), 0);
    assert_eq!(a.source, Rect::new(0, 0, 200, 100));
    assert_eq!(a.destination, Rect::new(1720, 980, 200, 100));
    assert!(a.destination.fits_within(OUT_SIZE));

    // A scaled layer cut on whole source pixels still goes on a plane.
    let s = scene(
        &[plane(1, ANY_SCALE, None)],
        &[(1, Size::new(400, 300))],
        &[Layer::new(
            BufferId(1),
            source,
            Rect::new(-100, 0, 800, 600), // 2x, 100 cut => 50 source pixels
            0,
        )],
    );
    let a = placed(&s.advise().unwrap(), 0);
    assert_eq!(a.source, Rect::new(50, 0, 350, 300));
    assert_eq!(a.destination, Rect::new(0, 0, 700, 600));
    assert!(a.destination.fits_within(OUT_SIZE));
    assert_eq!(s.rows(0)[0], RejectReasons::NONE);
}

/// A partly off destination whose visible part has no exact source region —
/// a scaled cut needing a fractional source pixel, or a rotation — cannot be
/// planned at all; `advise` composes it with `Blocker::Clip` instead of
/// putting it on a plane.
#[test]
fn destinations_that_cannot_be_clipped_exactly_are_composed() {
    // 2x enlargement, 101 cut: 50.5 source pixels.
    let s = scene(
        &[plane(1, ANY_SCALE, None)],
        &[(1, Size::new(400, 300))],
        &[Layer::new(
            BufferId(1),
            Rect::new(0, 0, 400, 300),
            Rect::new(-101, 0, 800, 600),
            0,
        )],
    );
    assert_eq!(s.plan_result(), Err(PlanError::CannotClip { layer: 0 }));
    let advice = s.advise().unwrap();
    let l = advice.layers()[0];
    assert_eq!(l.placement, Placement::Compose);
    assert_eq!(l.blocker, Blocker::Clip);
    assert!(l.reasons.is_empty());
    assert_eq!(advice.compose_run(), Some((0, 0)));
    assert!(advice.compose().is_some());

    // A rotated layer partly off the output: the planner refuses it whatever
    // the planes, so `advise` composes it.
    let mut rotated = Layer::new(
        BufferId(1),
        Rect::new(0, 0, 400, 300),
        Rect::new(-10, 0, 300, 400),
        0,
    );
    rotated.transform = Transform::Rotate90;
    let s = scene(
        &[plane(1, ANY_SCALE, None)],
        &[(1, Size::new(400, 300))],
        &[rotated],
    );
    assert_eq!(s.plan_result(), Err(PlanError::CannotClip { layer: 0 }));
    let advice = s.advise().unwrap();
    let l = advice.layers()[0];
    assert_eq!(l.placement, Placement::Compose);
    assert_eq!(l.blocker, Blocker::Clip);
    assert_eq!(advice.compose_run(), Some((0, 0)));
}

/// `full_output_only` applies to the visible destination: a window cannot
/// go on such a plane, an exact full-output destination can, and a layer
/// clipped to exactly the output can too.
#[test]
fn full_output_only_planes_take_only_a_full_output_visible_destination() {
    let full_only = PlaneCaps {
        full_output_only: true,
        ..plane(1, NO_SCALE, None)
    };
    let planes = [full_only, plane(2, NO_SCALE, None)];

    // A window: rejected by plane 1, taken by plane 2.
    let s = scene(
        &planes,
        &[(1, Size::new(640, 480))],
        &[Layer::new(
            BufferId(1),
            Rect::new(0, 0, 640, 480),
            Rect::new(200, 200, 640, 480),
            0,
        )],
    );
    let rows = s.rows(0);
    assert_eq!(rows[0], RejectReasons::FULL_OUTPUT);
    assert_eq!(rows[1], RejectReasons::NONE);
    assert_eq!(placed(&s.advise().unwrap(), 0).plane_index, 1);

    // Exactly the output: plane 1 takes it.
    let s = scene(
        &planes,
        &[(1, Size::new(1920, 1080))],
        &[Layer::new(BufferId(1), FULL, FULL, 0)],
    );
    let advice = s.advise().unwrap();
    assert_eq!(placed(&advice, 0).plane, PlaneId(1));
    assert!(s.rows(0)[0].is_empty());

    // Clipped to exactly the output: the cap is judged on the visible part.
    // Destination (-120, 0, 2040, 1080) of an unscaled 2040x1080 source
    // clips to source (120, 0, 1920, 1080) at (0, 0, 1920, 1080).
    let s = scene(
        &planes,
        &[(1, Size::new(2040, 1080))],
        &[Layer::new(
            BufferId(1),
            Rect::new(0, 0, 2040, 1080),
            Rect::new(-120, 0, 2040, 1080),
            0,
        )],
    );
    let a = placed(&s.advise().unwrap(), 0);
    assert_eq!(a.plane, PlaneId(1));
    assert_eq!(a.source, Rect::new(120, 0, 1920, 1080));
    assert_eq!(a.destination, FULL);
}

// ------------------------------------------------- seeded random constraint

/// SplitMix64, the seeded generator style used by the other tests here.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x9e37_79b9_7f4a_7c15)
    }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
}

const RANDOM_CASES: u64 = 1000;

/// The constraints above hold on seeded random scenes too: every layer put
/// on a plane satisfies that plane's scaling and `max_source` constraints,
/// every `Static` composed layer names exactly the intersection of the
/// per-plane scaling and source-size reasons, and no scaled layer ever
/// lands on a plane without a scaler. All destinations are inside the
/// output, so nothing here tests clipping; `tests/advise.rs` does that.
#[test]
fn random_placements_never_break_scaling_or_source_limits() {
    let mut direct = 0u64;
    let mut placed_scaled = 0u64;
    let mut composed = 0u64;
    let mut static_scaling = 0u64;
    let mut static_source_size = 0u64;
    let mut target_source_size = 0u64;
    let mut no_compose_plane = 0u64;

    for seed in 0..RANDOM_CASES {
        let mut rng = Rng::new(seed);
        let fail =
            |msg: String| -> ! { panic!("seed {seed}: {msg} (rerun this case with seed {seed})") };

        // Hardware: 1..4 planes on the output, each scaling or not, each
        // maybe capped in source size. Everything else (formats, alpha,
        // blend, transforms, stacking) is open, so only the constraints
        // under test can reject a layer.
        let plane_count = 1 + rng.below(4);
        let mut planes = Vec::new();
        for i in 0..plane_count {
            let scaling = if rng.chance(40) {
                NO_SCALE
            } else {
                let up = [1u32, 2, 4, 8][rng.below(4) as usize];
                let down = [1u32, 2, 4, 8][rng.below(4) as usize];
                Some(ScaleLimits {
                    max_upscale: up << 16,
                    max_downscale: down << 16,
                })
            };
            let max_source = if rng.chance(30) {
                None
            } else {
                let w = [256u32, 1024, 1920, 2048][rng.below(4) as usize];
                let h = [192u32, 720, 1080, 2048][rng.below(4) as usize];
                Some(Size::new(w, h))
            };
            planes.push(plane(100 + i as u32, scaling, max_source));
        }

        // Frames: 0..3 layers, buffer sizes and destinations chosen so some
        // are scaled, some are not, and some sources are over the caps.
        // Buffer sizes include some larger than the output, so a source
        // can exceed a cap that still fits the full-output target.
        let buffer_sizes = [
            (16u32, 12u32),
            (64, 48),
            (320, 200),
            (640, 360),
            (1280, 720),
            (1920, 1080),
            (2048, 1152),
            (2048, 2048),
        ];
        let dest_sizes = [
            (16u32, 12u32),
            (320, 200),
            (640, 360),
            (1280, 720),
            (1920, 1080),
        ];
        let layer_count = rng.below(4);
        let mut s = Scene {
            caps: caps_with(&planes),
            buffers: Vec::new(),
            layers: Vec::new(),
        };
        for k in 0..layer_count {
            let (bw, bh) = buffer_sizes[rng.below(8) as usize];
            // Destinations stay inside the output: a buffer larger than
            // the output is shown scaled.
            let (dw, dh) = match rng.below(3) {
                0 if bw <= 1920 && bh <= 1080 => (bw, bh), // shown 1:1
                1 => (1920, 1080),
                _ => dest_sizes[rng.below(5) as usize],
            };
            let x = rng.below((1920 - dw + 1) as u64) as i32;
            let y = rng.below((1080 - dh + 1) as u64) as i32;
            s.buffers.push((
                BufferId(k as u32 + 1),
                BufferInfo {
                    size: Size::new(bw, bh),
                    format: XR24,
                    modifier: Modifier::LINEAR,
                },
            ));
            s.layers.push(Layer::new(
                BufferId(k as u32 + 1),
                Rect::new(0, 0, bw, bh),
                Rect::new(x, y, dw, dh),
                rng.below(4) as i32,
            ));
        }

        let advice = match s.advise() {
            Ok(a) => a,
            Err(AdviceError::NoComposePlane { reasons }) => {
                // Only the constraints under test can stop the target.
                let allowed = RejectReasons::SCALING.bits() | RejectReasons::SOURCE_SIZE.bits();
                if reasons.bits() & !allowed != 0 {
                    fail(format!("target refused with {reasons:?}"));
                }
                if reasons.contains(RejectReasons::SOURCE_SIZE) {
                    target_source_size += 1;
                }
                no_compose_plane += 1;
                continue;
            }
            Err(e) => fail(format!("advise failed with {e:?}")),
        };

        for (index, layer) in s.layers.iter().enumerate() {
            let reference: Vec<RejectReasons> = s
                .caps
                .planes
                .iter()
                .map(|p| scaling_and_source_reasons(layer, p))
                .collect();
            let advice_layer = advice.layers()[index];
            let needs_scaling = (layer.source.width, layer.source.height)
                != (layer.destination.width, layer.destination.height);
            match advice_layer.placement {
                Placement::Plane(a) => {
                    let p = &s.caps.planes[a.plane_index];
                    if !reference[a.plane_index].is_empty() {
                        fail(format!(
                            "layer {index} on plane {} despite {:?}",
                            a.plane.0, reference[a.plane_index]
                        ));
                    }
                    if needs_scaling {
                        if p.scaling.is_none() {
                            fail(format!(
                                "scaled layer {index} placed on plane {} without a scaler",
                                a.plane.0
                            ));
                        }
                        placed_scaled += 1;
                    }
                    if advice_layer.blocker != Blocker::None {
                        fail(format!(
                            "layer {index} on a plane with blocker {:?}",
                            advice_layer.blocker
                        ));
                    }
                }
                Placement::Compose => {
                    composed += 1;
                    if advice_layer.blocker == Blocker::Static {
                        let want = intersect(&reference);
                        if advice_layer.reasons != want {
                            fail(format!(
                                "layer {index}: static reasons {:?}, want {want:?}",
                                advice_layer.reasons
                            ));
                        }
                        if want.contains(RejectReasons::SCALING) {
                            static_scaling += 1;
                        }
                        if want.contains(RejectReasons::SOURCE_SIZE) {
                            static_source_size += 1;
                        }
                    }
                }
                Placement::Hidden => fail(format!("layer {index} is inside the output but hidden")),
            }
        }
        if advice.is_direct() {
            direct += 1;
        }
    }

    // The generator must actually exercise the constraints it checks; a
    // sudden drop in one of these counts means the generator stopped
    // producing that kind of case.
    assert!(direct > 200, "direct {direct}");
    assert!(placed_scaled > 100, "placed_scaled {placed_scaled}");
    assert!(composed > 200, "composed {composed}");
    assert!(static_scaling > 100, "static_scaling {static_scaling}");
    assert!(
        static_source_size > 40,
        "static_source_size {static_source_size}"
    );
    assert!(
        target_source_size > 100,
        "target_source_size {target_source_size}"
    );
    assert!(
        no_compose_plane > 100,
        "no_compose_plane {no_compose_plane}"
    );
}
