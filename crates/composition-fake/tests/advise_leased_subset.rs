//! `composition_core::advise` when only a leased subset of the planes is there.
//!
//! In the leased-output route (SoW.md §4.2 mode 1, `docs/wp5-proposal.md` O4)
//! the card and most of its planes belong to someone else and the harness
//! gets only the planes one lease lists. Its `Capabilities` then name one
//! connector and the leased planes of it; `AdviseOptions` has no plane
//! filter, so a smaller `Capabilities` is the only way to say "this subset",
//! and a lease client builds exactly that. What a board did with such a
//! subset is recorded in `docs/observed/bcm2711-cm4-coexistence-2026-11-28.md`
//! (WP5-07, observed 2026-11-28): on the `dsi` lease the harness's engine saw
//! output 90 / DSI-1 and only the planes 79, 127 and 138, while the `hdmi`
//! lease held 91, 237 and 248 for its own client.
//!
//! MODEL, not a hardware result. The capabilities are typed in on 2026-11-29
//! from the probe row and the `dlm.toml` of that document: output 0 = HDMI-A-1
//! (CRTC 102, 1920x1080), output 1 = DSI-1 (CRTC 90, 720x1280); primaries 79
//! (DSI) and 91 (HDMI); cursor planes 677 (DSI) and 688 (HDMI); overlays 127
//! … 248 reaching both CRTCs (`possible_crtcs` mask `0b11`). Sixteen planes,
//! the `MAX_PLANES` cut the probe reported, which dropped overlays 259 … 292
//! from the listing. No lease, no kernel and no `TEST_ONLY` are involved: the
//! check closure always accepts, so nothing measured on the board is claimed
//! here. What these host tests show is only what the advisor answers when the
//! plane set it is handed is a leased subset:
//!
//! - (a) it never assigns a plane the subset does not contain
//!   (`advise_never_assigns_a_plane_the_lease_does_not_list`);
//! - (b) a scene the full set would take, with more layers than the subset
//!   has planes, is not an error: with a `ComposeTarget` the advice composes
//!   the shortest contiguous run of layers
//!   (`a_scene_bigger_than_the_lease_composes_the_extra_layers`), and with
//!   `compose: None` every layer on the output is reported as composed
//!   (`a_lease_without_a_composition_target_reports_every_layer_as_composed`);
//! - (c) an empty subset, or one whose planes reach another connector, gives
//!   a defined advice or a defined [`AdviceError`] and never a panic
//!   (`an_empty_lease_answers_with_a_defined_error_or_advice`,
//!   `a_lease_asked_for_a_connector_its_planes_do_not_reach_is_refused`).
//!
//! The other tests: `full_plane_set_takes_the_scenes_a_lease_cannot` bounds
//! the model (14 planes reach either output, 15 layers do not fit),
//! `one_leased_plane_takes_the_composition_and_nothing_else` is the smallest
//! lease, `advice_on_a_lease_is_deterministic` repeats a call, and
//! `the_engine_on_a_lease_sees_only_the_leased_planes` runs the harness side
//! on the fake backend, mirroring the board's `two-planes` row.

#![forbid(unsafe_code)]

use composition_core::limits::{MAX_LAYERS, MAX_PLANES};
use composition_core::planner::plan;
use composition_core::{
    advise, Advice, AdviceError, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo,
    BufferLookup, Capabilities, ComposeTarget, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, Placement, PlanError, PlaneCaps, PlaneId,
    PlaneKind, Rect, RejectReasons, Size, Verdict, Zpos, COMPOSE_LAYER,
};
use composition_fake::FakeBackend;

/// Output 0 of the model: HDMI-A-1 on CRTC 102 (first EDID mode 1920x1080).
const HDMI: OutputId = OutputId(0);
const HDMI_SIZE: Size = Size::new(1920, 1080);
/// Output 1 of the model: DSI-1 on CRTC 90, the reTerminal panel.
const DSI: OutputId = OutputId(1);
const DSI_SIZE: Size = Size::new(720, 1280);
const REFRESH: u32 = 60_000;

const XR24: PixelFormat = PixelFormat::XRGB8888;

/// The primaries the probe put on the two connected CRTCs.
const DSI_PRIMARY: u32 = 79;
const HDMI_PRIMARY: u32 = 91;
/// Cursor planes of those CRTCs; the `dlm.toml` does not lease cursors.
const DSI_CURSOR: u32 = 677;
const HDMI_CURSOR: u32 = 688;
/// The overlays the probe listed as reaching both CRTCs (259 … 292 are cut
/// by `MAX_PLANES`).
const OVERLAYS: [u32; 12] = [127, 138, 149, 160, 171, 182, 193, 204, 215, 226, 237, 248];

/// The `dsi` lease of the recorded `dlm.toml`: `[DSI-1] planes = [79, 127, 138]`.
const DSI_LEASE: [u32; 3] = [DSI_PRIMARY, 127, 138];
/// The `hdmi` lease of the same file: `[HDMI-A-1] planes = [91, 237, 248]`.
const HDMI_LEASE: [u32; 3] = [HDMI_PRIMARY, 237, 248];
/// The same lease shape with more overlays. Modelled: the lease-manager takes
/// an explicit plane list (read from source, recorded in the coexistence
/// document); a wider list was not run on the board.
const DSI_LEASE_WIDE: [u32; 6] = [DSI_PRIMARY, 127, 138, 149, 160, 171];

const WINDOW_SIZE: Size = Size::new(64, 64);
const WINDOW_SRC: Rect = Rect::new(0, 0, 64, 64);
/// Buffer id of the composition target in the frames re-planned below.
const TARGET: BufferId = BufferId(0xc0de);

fn plane(id: u32, kind: PlaneKind, outputs: u32) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs,
        plane_alpha: true,
        blend_modes: BlendMode::Opaque.mask()
            | BlendMode::Premultiplied.mask()
            | BlendMode::Coverage.mask(),
        zpos: match kind {
            PlaneKind::Primary => Zpos::Fixed(0),
            _ => Zpos::Range { min: 1, max: 17 },
        },
        ..PlaneCaps::default()
    };
    for code in [b"XR24", b"AR24", b"NV12"] {
        caps.formats
            .push(FormatModifier::linear(PixelFormat::fourcc(code)))
            .unwrap();
    }
    caps
}

/// The full plane set both connectors offer: 16 planes, 14 reaching either
/// output.
fn full_caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: HDMI,
            size: HDMI_SIZE,
            refresh_mhz: REFRESH,
        })
        .unwrap();
    caps.outputs
        .push(OutputCaps {
            id: DSI,
            size: DSI_SIZE,
            refresh_mhz: REFRESH,
        })
        .unwrap();
    caps.planes
        .push(plane(DSI_PRIMARY, PlaneKind::Primary, 0b10))
        .unwrap();
    caps.planes
        .push(plane(HDMI_PRIMARY, PlaneKind::Primary, 0b01))
        .unwrap();
    caps.planes
        .push(plane(DSI_CURSOR, PlaneKind::Cursor, 0b10))
        .unwrap();
    caps.planes
        .push(plane(HDMI_CURSOR, PlaneKind::Cursor, 0b01))
        .unwrap();
    for id in OVERLAYS {
        caps.planes
            .push(plane(id, PlaneKind::Overlay, 0b11))
            .unwrap();
    }
    caps
}

/// A lease as the harness sees it: the leased connector as its only output,
/// and only the planes the lease lists.
fn lease_caps(output: OutputId, planes: &[u32]) -> Capabilities {
    let size = match output {
        HDMI => HDMI_SIZE,
        _ => DSI_SIZE,
    };
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: output,
            size,
            refresh_mhz: REFRESH,
        })
        .unwrap();
    for id in planes {
        let kind = if *id == DSI_PRIMARY || *id == HDMI_PRIMARY {
            PlaneKind::Primary
        } else {
            PlaneKind::Overlay
        };
        caps.planes.push(plane(*id, kind, 0b1)).unwrap();
    }
    caps
}

/// Both outputs of the card but only plane 79, which reaches DSI. The
/// connector the planes cannot serve is still in the output list; only the
/// leased planes are missing.
fn wrong_connector_caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: HDMI,
            size: HDMI_SIZE,
            refresh_mhz: REFRESH,
        })
        .unwrap();
    caps.outputs
        .push(OutputCaps {
            id: DSI,
            size: DSI_SIZE,
            refresh_mhz: REFRESH,
        })
        .unwrap();
    caps.planes
        .push(plane(DSI_PRIMARY, PlaneKind::Primary, 0b10))
        .unwrap();
    caps
}

struct Buffers(Vec<(BufferId, BufferInfo)>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.iter().find(|(id, _)| *id == buffer).map(|(_, i)| *i)
    }
}

fn info(size: Size, format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size,
        format,
        modifier: Modifier::LINEAR,
    }
}

/// `n` stacked 64x64 window layers, the frame shape the harness runs on a
/// leased connector.
fn layers(n: u32) -> Vec<Layer> {
    (0..n)
        .map(|i| {
            let z = i as i32;
            Layer::new(
                BufferId(100 + i),
                WINDOW_SRC,
                Rect::new(z * 40, z * 40, 64, 64),
                z,
            )
        })
        .collect()
}

fn buffers(n: u32) -> Buffers {
    Buffers(
        (0..n)
            .map(|i| (BufferId(100 + i), info(WINDOW_SIZE, XR24)))
            .collect(),
    )
}

/// Registers a ready buffer of `size` and XR24 in an engine on the fake backend.
fn register(engine: &mut Engine<FakeBackend>, id: BufferId, size: Size) {
    engine.register_buffer(id, info(size, XR24)).unwrap();
    engine.finish_write(id).unwrap();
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

fn run(
    output: OutputId,
    caps: &Capabilities,
    layers: &[Layer],
    buffers: &Buffers,
    options: &AdviseOptions,
) -> Result<Advice, AdviceError> {
    let frame = Frame { output, layers };
    advise(&frame, caps, buffers, options, |_, _| Verdict::Accept)
}

/// Plane ids the advice works with: the ones under [`Placement::Plane`] and
/// the composition target.
fn used_planes(advice: &Advice) -> Vec<u32> {
    let mut ids: Vec<u32> = advice
        .layers()
        .iter()
        .filter_map(|l| match l.placement {
            Placement::Plane(a) => Some(a.plane.0),
            _ => None,
        })
        .collect();
    if let Some(target) = advice.compose() {
        ids.push(target.plane.0);
    }
    ids
}

/// (a) Every plane the advice uses is in the leased subset, is used once, and
/// reaches the output. Planes the subset excludes — the other lease's planes
/// and the cursor planes — are then impossible by construction.
fn assert_only_leased(advice: &Advice, lease: &[u32], caps: &Capabilities, output: OutputId) {
    let bit = 1u32 << caps.output_index(output).expect("output in the lease view");
    let used = used_planes(advice);
    let mut sorted = used.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), used.len(), "a plane is used twice: {used:?}");
    for id in used {
        assert!(
            lease.contains(&id),
            "plane {id} was used but the lease does not list it"
        );
        let reach = caps
            .planes
            .iter()
            .find(|p| p.id.0 == id)
            .expect("plane in the lease view")
            .outputs;
        assert!(reach & bit != 0, "plane {id} does not reach the output");
    }
}

fn composed(advice: &Advice) -> Vec<usize> {
    advice
        .layers()
        .iter()
        .enumerate()
        .filter(|(_, l)| l.placement == Placement::Compose)
        .map(|(i, _)| i)
        .collect()
}

/// The advice is actionable: replacing the composed run by one full-output
/// layer of the composition buffer gives a frame the planner accepts on the
/// same leased plane set.
fn reduced_frame_plans(
    output: OutputId,
    caps: &Capabilities,
    frame_layers: &[Layer],
    advice: &Advice,
    lease: &[u32],
) {
    let size = caps.outputs[caps.output_index(output).expect("output")].size;
    let full = Rect::new(0, 0, size.width, size.height);
    let mut reduced: Vec<Layer> = Vec::new();
    let mut inserted = false;
    for (layer, a) in frame_layers.iter().zip(advice.layers()) {
        if a.placement == Placement::Compose {
            if !inserted {
                reduced.push(Layer::new(TARGET, full, full, layer.z_order));
                inserted = true;
            }
        } else {
            reduced.push(*layer);
        }
    }
    let mut all = buffers(frame_layers.len() as u32).0;
    all.push((TARGET, info(size, XR24)));
    let frame = Frame {
        output,
        layers: &reduced,
    };
    let re_planned =
        plan(&frame, caps, &Buffers(all)).expect("the advice is actionable on the lease");
    let mut ids: Vec<u32> = re_planned.assignments().iter().map(|a| a.plane.0).collect();
    assert_eq!(ids.len(), reduced.len(), "every reduced layer got a plane");
    for id in &ids {
        assert!(lease.contains(id), "plane {id} is not leased");
    }
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), reduced.len(), "a plane is used twice");
}

/// One scene, full set versus lease: the full set takes it as it is, the
/// lease composes `want` layers into one contiguous run and keeps the rest
/// on the other leased planes.
fn check_composes(output: OutputId, lease: &[u32], n: u32, want: usize) {
    let full = full_caps();
    let scene = layers(n);
    let scene_buffers = buffers(n);
    let frame = Frame {
        output,
        layers: &scene,
    };

    // The full set fits the scene: the planner accepts, and advice puts
    // every layer on a plane.
    assert!(
        plan(&frame, &full, &scene_buffers).is_ok(),
        "{n} layers on the full set"
    );
    let full_advice = run(output, &full, &scene, &scene_buffers, &options()).unwrap();
    assert!(
        full_advice.is_direct(),
        "{n} layers: {:?}",
        full_advice.layers()
    );
    assert_eq!(full_advice.promoted(), n as usize);

    let caps = lease_caps(output, lease);
    // The planner alone stops at the first layer past the leased planes.
    match plan(&frame, &caps, &scene_buffers) {
        Err(PlanError::NoPlane { layer, reasons }) => {
            assert_eq!(layer, lease.len());
            assert_eq!(reasons, RejectReasons::IN_USE, "{n} layers");
        }
        other => panic!("expected NoPlane, got {other:?}"),
    }

    // Advice is not an error: it composes the extra layers.
    let advice = run(output, &caps, &scene, &scene_buffers, &options()).unwrap();
    assert_eq!(advice.layers().len(), n as usize);
    assert!(!advice.is_direct());
    assert!(
        advice.candidates() >= 2,
        "it searched past the frame itself"
    );
    let want_indices: Vec<usize> = (0..want).collect();
    assert_eq!(composed(&advice), want_indices, "{n} layers");
    assert_eq!(advice.compose_run(), Some((0, want - 1)), "{n} layers");
    assert_eq!(advice.promoted(), lease.len() - 1, "{n} layers");
    assert_eq!(
        advice.backend_checks(),
        1,
        "the accepted candidate is offered once"
    );
    for i in composed(&advice) {
        let l = advice.layers()[i];
        assert_eq!(l.placement, Placement::Compose, "layer {i}");
        assert_eq!(l.blocker, Blocker::Combination, "layer {i}");
        assert!(l.reasons.is_empty(), "layer {i}: {:?}", l.reasons);
    }
    for i in want..n as usize {
        let l = advice.layers()[i];
        assert!(matches!(l.placement, Placement::Plane(_)), "layer {i}");
        assert_eq!(l.blocker, Blocker::None, "layer {i}");
    }
    let target = advice.compose().expect("a composition target");
    assert_eq!(target.layer, COMPOSE_LAYER);
    assert_only_leased(&advice, lease, &caps, output);
    assert_eq!(
        used_planes(&advice).len(),
        lease.len(),
        "every leased plane works",
    );
    reduced_frame_plans(output, &caps, &scene, &advice, lease);
}

#[test]
fn full_plane_set_takes_the_scenes_a_lease_cannot() {
    let caps = full_caps();
    assert_eq!(
        caps.planes.len(),
        MAX_PLANES,
        "the probe's 16-plane cut view"
    );
    for (output, want_reach) in [(HDMI, 14usize), (DSI, 14usize)] {
        let bit = 1u32 << caps.output_index(output).unwrap();
        let reach = caps.planes.iter().filter(|p| p.outputs & bit != 0).count();
        assert_eq!(reach, want_reach, "{output:?}");
        for n in 1..=reach as u32 {
            let scene = layers(n);
            let scene_buffers = buffers(n);
            let frame = Frame {
                output,
                layers: &scene,
            };
            assert!(plan(&frame, &caps, &scene_buffers).is_ok(), "{n} layers");
            let advice = run(output, &caps, &scene, &scene_buffers, &options()).unwrap();
            assert!(advice.is_direct(), "{n} layers: {:?}", advice.layers());
            assert_eq!(advice.promoted(), n as usize);
        }
        // One layer over the reach is the frame a lease has to compose.
        let n = reach as u32 + 1;
        let scene = layers(n);
        let scene_buffers = buffers(n);
        let frame = Frame {
            output,
            layers: &scene,
        };
        match plan(&frame, &caps, &scene_buffers) {
            Err(PlanError::NoPlane { layer, reasons }) => {
                assert_eq!(layer, reach);
                assert_eq!(reasons, RejectReasons::IN_USE | RejectReasons::OUTPUT);
            }
            other => panic!("expected NoPlane, got {other:?}"),
        }
    }
}

#[test]
fn advise_never_assigns_a_plane_the_lease_does_not_list() {
    let cases = [
        (DSI, DSI_LEASE.as_slice()),
        (HDMI, HDMI_LEASE.as_slice()),
        (DSI, DSI_LEASE_WIDE.as_slice()),
    ];
    for (output, lease) in cases {
        let caps = lease_caps(output, lease);
        for n in 1..=MAX_LAYERS as u32 {
            let scene = layers(n);
            let scene_buffers = buffers(n);
            let advice = run(output, &caps, &scene, &scene_buffers, &options()).unwrap();
            assert_only_leased(&advice, lease, &caps, output);
        }
    }
}

#[test]
fn a_scene_bigger_than_the_lease_composes_the_extra_layers() {
    // Three leased planes take two layers plus the composition target, so a
    // fourth layer starts a run of two and the run grows by one per layer.
    for n in 4..=14u32 {
        check_composes(DSI, &DSI_LEASE, n, n as usize - 2);
        check_composes(HDMI, &HDMI_LEASE, n, n as usize - 2);
    }
    // A wider lease of six planes postpones the same cut to the seventh layer.
    for n in 7..=14u32 {
        check_composes(DSI, &DSI_LEASE_WIDE, n, n as usize - 5);
    }
}

#[test]
fn one_leased_plane_takes_the_composition_and_nothing_else() {
    // A lease of a single plane: one layer fits it as it is; with two layers
    // the composition target needs that plane too, so both are composed.
    let caps = lease_caps(DSI, &[DSI_PRIMARY]);
    let one = run(DSI, &caps, &layers(1), &buffers(1), &options()).unwrap();
    assert!(one.is_direct());
    assert_eq!(used_planes(&one), [DSI_PRIMARY]);

    let scene = layers(2);
    let scene_buffers = buffers(2);
    let advice = run(DSI, &caps, &scene, &scene_buffers, &options()).unwrap();
    assert_eq!(composed(&advice), [0, 1]);
    assert_eq!(advice.compose_run(), Some((0, 1)));
    assert_eq!(advice.promoted(), 0);
    assert_only_leased(&advice, &[DSI_PRIMARY], &caps, DSI);
    reduced_frame_plans(DSI, &caps, &scene, &advice, &[DSI_PRIMARY]);
}

#[test]
fn a_lease_without_a_composition_target_reports_every_layer_as_composed() {
    // `compose: None` forbids composition: the advice names no target and
    // every layer on the output is reported composed, blocked only by the
    // combination (each layer fits a leased plane on its own).
    let caps = lease_caps(DSI, &DSI_LEASE);
    for n in 4..=8u32 {
        let scene = layers(n);
        let scene_buffers = buffers(n);
        let advice = run(
            DSI,
            &caps,
            &scene,
            &scene_buffers,
            &AdviseOptions::default(),
        )
        .unwrap();
        assert!(advice.compose().is_none());
        // The run positions come with a composition target; without one the
        // per-layer placements are the whole answer.
        assert!(advice.compose_run().is_none());
        assert_eq!(advice.promoted(), 0);
        assert_eq!(
            advice.candidates(),
            1,
            "only the frame as it is was planned"
        );
        assert_eq!(advice.backend_checks(), 0);
        for (i, l) in advice.layers().iter().enumerate() {
            assert_eq!(l.placement, Placement::Compose, "layer {i}");
            assert_eq!(l.blocker, Blocker::Combination, "layer {i}");
            assert!(l.reasons.is_empty(), "layer {i}: {:?}", l.reasons);
        }
    }
}

#[test]
fn an_empty_lease_answers_with_a_defined_error_or_advice() {
    // A lease that lists no plane at all: the output is there, no plane is.
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: DSI,
            size: DSI_SIZE,
            refresh_mhz: REFRESH,
        })
        .unwrap();

    let scene = layers(3);
    let scene_buffers = buffers(3);

    // With a composition target the call is a defined error: even the target
    // alone has no plane. The reasons are the planner's for the target
    // alone, and with an empty plane list its fast path reports IN_USE
    // (every listed plane is already in use — none are listed).
    match run(DSI, &caps, &scene, &scene_buffers, &options()) {
        Err(AdviceError::NoComposePlane { reasons }) => {
            assert_eq!(reasons, RejectReasons::IN_USE);
        }
        other => panic!("expected NoComposePlane, got {other:?}"),
    }

    // Without a composition target the call is advice: every layer is
    // composed, each statically, with the OUTPUT reason (no plane reaches).
    let advice = run(
        DSI,
        &caps,
        &scene,
        &scene_buffers,
        &AdviseOptions::default(),
    )
    .unwrap();
    for (i, l) in advice.layers().iter().enumerate() {
        assert_eq!(l.placement, Placement::Compose, "layer {i}");
        assert_eq!(l.blocker, Blocker::Static, "layer {i}");
        assert_eq!(l.reasons, RejectReasons::OUTPUT, "layer {i}");
    }
    assert!(advice.compose().is_none());
    assert_eq!(advice.promoted(), 0);

    // A frame with no layers on an empty plane set is fine: advice with
    // nothing to do, and it still asked the check once.
    let frame = Frame {
        output: DSI,
        layers: &[],
    };
    let advice = advise(&frame, &caps, &scene_buffers, &options(), |_, _| {
        Verdict::Accept
    })
    .unwrap();
    assert!(advice.layers().is_empty());
    assert!(advice.is_direct());
    assert!(advice.compose().is_none());
    assert_eq!(advice.promoted(), 0);
    assert_eq!(advice.backend_checks(), 1);
}

#[test]
fn a_lease_asked_for_a_connector_its_planes_do_not_reach_is_refused() {
    // The DSI primary and an ask for HDMI: the leased planes are real but
    // none reaches the connector the frame is for.
    let caps = wrong_connector_caps();
    let scene = layers(2);
    let scene_buffers = buffers(2);
    match run(HDMI, &caps, &scene, &scene_buffers, &options()) {
        Err(AdviceError::NoComposePlane { reasons }) => {
            assert_eq!(reasons, RejectReasons::IN_USE | RejectReasons::OUTPUT);
        }
        other => panic!("expected NoComposePlane, got {other:?}"),
    }
    let advice = run(
        HDMI,
        &caps,
        &scene,
        &scene_buffers,
        &AdviseOptions::default(),
    )
    .unwrap();
    for (i, l) in advice.layers().iter().enumerate() {
        assert_eq!(l.placement, Placement::Compose, "layer {i}");
        assert_eq!(l.blocker, Blocker::Static, "layer {i}");
        assert_eq!(l.reasons, RejectReasons::OUTPUT, "layer {i}");
    }
    // The same plane on the connector it does reach still works.
    let advice = run(DSI, &caps, &scene[..1], &scene_buffers, &options()).unwrap();
    assert!(advice.is_direct());
    assert_only_leased(&advice, &[DSI_PRIMARY], &caps, DSI);
    assert_eq!(used_planes(&advice), [DSI_PRIMARY]);
}

#[test]
fn advice_on_a_lease_is_deterministic() {
    let caps = lease_caps(DSI, &DSI_LEASE);
    let scene = layers(9);
    let scene_buffers = buffers(9);
    let first = run(DSI, &caps, &scene, &scene_buffers, &options()).unwrap();
    for _ in 0..4 {
        assert_eq!(
            run(DSI, &caps, &scene, &scene_buffers, &options()),
            Ok(first)
        );
    }
    // Rebuilding the lease view from the plane list gives the same advice.
    assert_eq!(
        run(
            DSI,
            &lease_caps(DSI, &DSI_LEASE),
            &scene,
            &scene_buffers,
            &options()
        ),
        Ok(first)
    );
}

#[test]
fn the_engine_on_a_lease_sees_only_the_leased_planes() {
    let caps = lease_caps(DSI, &DSI_LEASE);
    let mut engine = Engine::new(FakeBackend::new(caps));
    for i in 0..4u32 {
        register(&mut engine, BufferId(100 + i), WINDOW_SIZE);
    }
    register(&mut engine, TARGET, DSI_SIZE);

    // Two window layers fit the three leased planes: bottom plane 79, top
    // plane 127, as the board's `two-planes` run on the `dsi` lease showed.
    let two = layers(2);
    let plan_two = engine
        .validate(&Frame {
            output: DSI,
            layers: &two,
        })
        .unwrap();
    let ids: Vec<u32> = plan_two.assignments().iter().map(|a| a.plane.0).collect();
    assert_eq!(ids, [DSI_PRIMARY, 127]);

    // Four window layers stop at the fourth: three leased planes.
    let four = layers(4);
    match engine.validate(&Frame {
        output: DSI,
        layers: &four,
    }) {
        Err(Error::Plan(PlanError::NoPlane { layer, reasons })) => {
            assert_eq!(layer, 3);
            assert_eq!(reasons, RejectReasons::IN_USE);
        }
        other => panic!("expected NoPlane, got {other:?}"),
    }

    // The frame the advice builds for that scene plans on the lease: the
    // composition target plus the two layers it could not take, and all
    // three leased planes working.
    let advice = run(DSI, &caps, &four, &buffers(4), &options()).unwrap();
    assert_eq!(composed(&advice), [0, 1]);
    let full = Rect::new(0, 0, DSI_SIZE.width, DSI_SIZE.height);
    let reduced = [Layer::new(TARGET, full, full, 0), four[2], four[3]];
    let plan_reduced = engine
        .validate(&Frame {
            output: DSI,
            layers: &reduced,
        })
        .unwrap();
    let ids: Vec<u32> = plan_reduced
        .assignments()
        .iter()
        .map(|a| a.plane.0)
        .collect();
    assert_eq!(ids, [DSI_PRIMARY, 127, 138]);

    // The connector the harness does not lease is not in its view at all.
    match engine.validate(&Frame {
        output: HDMI,
        layers: &two,
    }) {
        Err(Error::Plan(PlanError::UnknownOutput(HDMI))) => {}
        other => panic!("expected UnknownOutput, got {other:?}"),
    }
}
