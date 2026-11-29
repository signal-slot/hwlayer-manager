//! Stateless baseline of the scene replay for the stateful advisor
//! (docs/engine-advise-stateful-design.md section 6): recorded driver scenes
//! become frame sequences, `composition_core::advise::advise` runs on every
//! frame, and the plane-set changes between consecutive frames are counted.
//!
//! HOST COUNT, NOT A HARDWARE RESULT, NOT MEASURED ON A BOARD: the scenes are
//! models and nothing here reached a kernel or a compositor.
//!
//! The counting function takes the advisor as a closure, so the later
//! stateful `advise_with_memory` column plugs in without touching the
//! sequences or the counter.
//!
//! The capability and layer builders of the `rk3588` and `bcm2711` modules
//! are copied from `advise_scenes.rs` (itself a copy in minimal form of
//! `rk3588_two_ports.rs` and `bcm2711_hvs5.rs`); that file is unchanged.

use composition_core::planner::plan;
use composition_core::{
    advise, advise_with_memory, Advice, AdviceError, AdviseMemory, AdviseOptions, BlendMode,
    BufferId, BufferInfo, BufferLookup, Capabilities, ComposeTarget, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect,
    Size, StatefulError, StatefulOptions, Verdict, Zpos,
};

const XR24: PixelFormat = PixelFormat::XRGB8888;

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

// ------------------------------------------------------- scenes (copied)
// Source: crates/composition-fake/tests/advise_scenes.rs, modules `rk3588`
// and `bcm2711` (RK3588 two video ports, BCM2711 HVS5 cut view).

mod rk3588 {
    use super::*;

    pub const VP0: OutputId = OutputId(0);
    pub const VP1: OutputId = OutputId(1);
    /// A third output no plane reaches.
    pub const VP2: OutputId = OutputId(2);
    pub const SCREEN: Size = Size::new(1920, 1080);
    pub const FULL: Rect = Rect::new(0, 0, 1920, 1080);

    const PLANES: [(u32, PlaneKind, u32, bool); 8] = [
        (33, PlaneKind::Primary, 0b01, false),
        (39, PlaneKind::Primary, 0b10, false),
        (45, PlaneKind::Overlay, 0b11, false),
        (51, PlaneKind::Overlay, 0b11, false),
        (57, PlaneKind::Overlay, 0b11, true),
        (63, PlaneKind::Overlay, 0b11, true),
        (69, PlaneKind::Overlay, 0b11, true),
        (75, PlaneKind::Overlay, 0b11, true),
    ];

    pub fn caps() -> Capabilities {
        let mut caps = Capabilities::default();
        for id in [VP0, VP1, VP2] {
            caps.outputs
                .push(OutputCaps {
                    id,
                    size: SCREEN,
                    refresh_mhz: 60_000,
                })
                .unwrap();
        }
        for (id, kind, outputs, esmart) in PLANES {
            let mut p = PlaneCaps {
                id: PlaneId(id),
                kind,
                outputs,
                zpos: Zpos::Range { min: 0, max: 7 },
                plane_alpha: true,
                blend_modes: BlendMode::Opaque.mask()
                    | BlendMode::Premultiplied.mask()
                    | BlendMode::Coverage.mask(),
                ..PlaneCaps::default()
            };
            p.formats.push(FormatModifier::linear(XR24)).unwrap();
            p.formats
                .push(FormatModifier::linear(PixelFormat::ARGB8888))
                .unwrap();
            if esmart {
                p.formats
                    .push(FormatModifier::linear(PixelFormat::NV12))
                    .unwrap();
            }
            caps.planes.push(p).unwrap();
        }
        caps
    }

    pub fn buffers(n: u32) -> Buffers {
        Buffers((1..=n).map(|i| (BufferId(i), info(SCREEN, XR24))).collect())
    }

    pub fn layers(n: u32) -> Vec<Layer> {
        (0..n)
            .map(|i| Layer::new(BufferId(1 + i), FULL, FULL, i as i32))
            .collect()
    }
}

/// Planes reaching a video port of the model: seven on either.
const RK_REACH: usize = 7;

mod bcm2711 {
    use super::*;

    pub const OUT: OutputId = OutputId(0);
    pub const SIZE: Size = Size::new(720, 1280);
    pub const PRIMARY_IDS: [u32; 6] = [48, 67, 79, 91, 103, 115];
    pub const DSI_PRIMARY: u32 = 79;
    pub const KEPT_OVERLAYS: [u32; 10] = [127, 138, 149, 160, 171, 182, 193, 204, 215, 226];

    const FORMATS: [&[u8; 4]; 8] = [
        b"XR24", b"AR24", b"AB24", b"XB24", b"RG16", b"BG16", b"NV12", b"NV21",
    ];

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
        for code in FORMATS {
            caps.formats
                .push(FormatModifier::linear(PixelFormat::fourcc(code)))
                .unwrap();
        }
        caps
    }

    /// Probe's cut view: six primaries then ten overlays; eleven planes
    /// reach the DSI output.
    pub fn cut_view() -> Capabilities {
        let mut caps = Capabilities::default();
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: SIZE,
                refresh_mhz: 60_000,
            })
            .unwrap();
        for id in PRIMARY_IDS {
            let outputs = u32::from(id == DSI_PRIMARY);
            caps.planes
                .push(plane(id, PlaneKind::Primary, outputs))
                .unwrap();
        }
        for id in KEPT_OVERLAYS {
            caps.planes.push(plane(id, PlaneKind::Overlay, 1)).unwrap();
        }
        caps
    }

    pub fn layers(n: u32) -> Vec<Layer> {
        (0..n)
            .map(|i| {
                let z = i as i32;
                let mut layer = Layer::new(
                    BufferId(100 + i),
                    Rect::new(0, 0, 64, 64),
                    Rect::new(z * 8, z * 8, 64, 64),
                    z,
                );
                layer.blend = BlendMode::Premultiplied;
                layer
            })
            .collect()
    }

    pub fn buffers(n: u32) -> Buffers {
        Buffers(
            (0..n)
                .map(|i| (BufferId(100 + i), info(Size::new(64, 64), XR24)))
                .collect(),
        )
    }
}

/// Planes reaching the DSI output in the cut view.
const HVS_REACH: usize = 11;

// ------------------------------------------------------------ replay harness

/// One recorded scene as a frame sequence: the layers of each frame.
struct Sequence {
    name: &'static str,
    caps: Capabilities,
    buffers: Buffers,
    output: OutputId,
    frames: Vec<Vec<Layer>>,
}

/// Where each layer of a frame went, keyed by buffer so that a layer which
/// comes and goes does not shift the others: `Some(plane)` or `None` when
/// composed.
#[derive(Debug, PartialEq, Eq)]
struct PlaneSet {
    layers: Vec<(u32, Option<u32>)>,
    compose_plane: Option<u32>,
}

fn plane_set(layers: &[Layer], advice: &Advice) -> PlaneSet {
    let mut set: Vec<(u32, Option<u32>)> = layers
        .iter()
        .zip(advice.layers())
        .filter_map(|(layer, a)| match a.placement {
            Placement::Plane(p) => Some((layer.buffer.0, Some(p.plane.0))),
            Placement::Compose => Some((layer.buffer.0, None)),
            Placement::Hidden => None,
        })
        .collect();
    set.sort_unstable();
    PlaneSet {
        layers: set,
        compose_plane: advice.compose().map(|a| a.plane.0),
    }
}

/// Plane-set change between consecutive frames: the composition plane differs,
/// or a layer present in both frames moved plane or switched between a plane
/// and the composed run. A layer present in one frame only is not a change by
/// itself.
fn changed(a: &PlaneSet, b: &PlaneSet) -> bool {
    a.compose_plane != b.compose_plane
        || a.layers.iter().any(|(buf, state)| {
            b.layers
                .iter()
                .any(|(other, other_state)| other == buf && other_state != state)
        })
}

#[derive(Debug, PartialEq, Eq)]
struct Count {
    frames: usize,
    /// Frames that gave `Ok` advice.
    ok: usize,
    /// Frames with a composed run.
    composed: usize,
    /// Plane-set changes between consecutive frames.
    changes: usize,
}

/// Replays `seq` through `advisor` (stateless today; a stateful closure
/// holding its `AdviseMemory` later) and counts the plane-set changes.
fn replay<F>(seq: &Sequence, options: &AdviseOptions, mut advisor: F) -> Count
where
    F: FnMut(&Frame<'_>, &Capabilities, &Buffers, &AdviseOptions) -> Result<Advice, AdviceError>,
{
    let mut count = Count {
        frames: seq.frames.len(),
        ok: 0,
        composed: 0,
        changes: 0,
    };
    let mut previous: Option<PlaneSet> = None;
    for layers in &seq.frames {
        let frame = Frame {
            output: seq.output,
            layers,
        };
        let Ok(advice) = advisor(&frame, &seq.caps, &seq.buffers, options) else {
            previous = None;
            continue;
        };
        count.ok += 1;
        count.composed += usize::from(!advice.is_direct());
        let set = plane_set(layers, &advice);
        if previous.as_ref().is_some_and(|p| changed(p, &set)) {
            count.changes += 1;
        }
        previous = Some(set);
    }
    count
}

fn stateless(
    frame: &Frame<'_>,
    caps: &Capabilities,
    buffers: &Buffers,
    options: &AdviseOptions,
) -> Result<Advice, AdviceError> {
    advise(frame, caps, buffers, options, |_, _| Verdict::Accept)
}

/// Frame counts growing to `top` and shrinking back, repeated `rounds` times.
fn ramp(top: u32, rounds: usize, layers: fn(u32) -> Vec<Layer>) -> Vec<Vec<Layer>> {
    let mut seq = Vec::new();
    for _ in 0..rounds {
        seq.extend((1..=top).chain((1..top).rev()).map(layers));
    }
    seq
}

/// `n` layers on even frames, `n` without the bottom layer on odd frames: the
/// toggling layer sits below the composed run.
fn toggle_bottom(n: u32, frames: usize, layers: fn(u32) -> Vec<Layer>) -> Vec<Vec<Layer>> {
    (0..frames)
        .map(|i| {
            let mut l = layers(n);
            if i % 2 == 1 {
                l.remove(0);
            }
            l
        })
        .collect()
}

/// `n` and `n + 1` layers alternate around the reach.
fn alternate_at_reach(n: u32, frames: usize, layers: fn(u32) -> Vec<Layer>) -> Vec<Vec<Layer>> {
    (0..frames).map(|i| layers(n + (i as u32 % 2))).collect()
}

fn sequences() -> Vec<Sequence> {
    let rk = |name, frames| Sequence {
        name,
        caps: rk3588::caps(),
        buffers: rk3588::buffers(16),
        output: rk3588::VP0,
        frames,
    };
    let hvs = |name, frames| Sequence {
        name,
        caps: bcm2711::cut_view(),
        buffers: bcm2711::buffers(16),
        output: bcm2711::OUT,
        frames,
    };
    vec![
        rk("rk3588 ramp 1..16..1", ramp(16, 2, rk3588::layers)),
        rk(
            "rk3588 bottom layer toggles (9/8)",
            toggle_bottom(9, 16, rk3588::layers),
        ),
        rk(
            "rk3588 alternates 7/8 at reach",
            alternate_at_reach(RK_REACH as u32, 16, rk3588::layers),
        ),
        hvs("bcm2711 ramp 1..16..1", ramp(16, 2, bcm2711::layers)),
        hvs(
            "bcm2711 bottom layer toggles (13/12)",
            toggle_bottom(13, 16, bcm2711::layers),
        ),
        hvs(
            "bcm2711 alternates 11/12 at reach",
            alternate_at_reach(HVS_REACH as u32, 16, bcm2711::layers),
        ),
    ]
}

/// The planner accepts the frame with the composed run replaced by one
/// full-output layer of the composition buffer (same check as
/// `advise_scenes.rs::reduced_frame_plans`, which stays unchanged).
fn assert_legal(frame: &Frame<'_>, caps: &Capabilities, buffers: &Buffers, advice: &Advice) {
    const TARGET_BUFFER: BufferId = BufferId(0xc0de);
    let size = caps.outputs.as_slice()[caps.output_index(frame.output).unwrap()].size;
    let full = Rect::new(0, 0, size.width, size.height);
    let mut reduced: Vec<Layer> = Vec::new();
    let mut inserted = false;
    for (layer, a) in frame.layers.iter().zip(advice.layers()) {
        if a.placement == Placement::Compose {
            if !inserted {
                reduced.push(Layer::new(TARGET_BUFFER, full, full, layer.z_order));
                inserted = true;
            }
        } else {
            reduced.push(*layer);
        }
    }
    let mut all = Buffers(buffers.0.clone());
    all.0.push((TARGET_BUFFER, info(size, XR24)));
    let reduced = Frame {
        output: frame.output,
        layers: &reduced,
    };
    plan(&reduced, caps, &all).expect("the advised frame is legal");
}

type Advisor = Box<
    dyn FnMut(&Frame<'_>, &Capabilities, &Buffers, &AdviseOptions) -> Result<Advice, AdviceError>,
>;

/// Stateful advisor with its own memory, buffer ids as layer keys. Every
/// advice is checked for legality; with `compare` set it is also compared
/// with the stateless advice of the same frame.
fn stateful(hold_frames: u16, refusal_ttl_frames: u16, compare: bool) -> Advisor {
    let mut memory = AdviseMemory::new();
    Box::new(move |frame, caps, buffers, options| {
        let keys: Vec<u64> = frame.layers.iter().map(|l| u64::from(l.buffer.0)).collect();
        let opts = StatefulOptions {
            advise: *options,
            layer_keys: &keys,
            hold_frames,
            refusal_ttl_frames,
        };
        let advice = advise_with_memory(&mut memory, frame, caps, buffers, &opts, 0, |_, _| {
            Verdict::Accept
        })
        .map_err(|e| match e {
            StatefulError::Advise(e) => e,
            other => panic!("unexpected stateful error {other:?}"),
        })?
        .into_advice();
        assert_legal(frame, caps, buffers, &advice);
        if compare {
            assert_eq!(advice, stateless(frame, caps, buffers, options)?);
        }
        Ok(advice)
    })
}

#[test]
fn stateful_plane_set_changes_over_recorded_scenes() {
    let options = options();
    let settings: [(u16, u16); 6] = [(0, 0), (2, 0), (4, 0), (0, 4), (2, 4), (4, 4)];
    println!("advise_with_memory vs advise (stateless): plane-set changes");
    println!("host count, not a hardware result, not measured on a board");
    print!("{:<40} {:>9}", "sequence", "stateless");
    for (h, t) in settings {
        print!(" {:>8}", format!("h{h}/t{t}"));
    }
    println!();
    for seq in sequences() {
        let base = replay(&seq, &options, stateless);
        print!("{:<40} {:>9}", seq.name, base.changes);
        for (hold, ttl) in settings {
            let compare = hold == 0 && ttl == 0;
            let got = replay(&seq, &options, stateful(hold, ttl, compare));
            print!(" {:>8}", got.changes);
            assert_eq!(got.ok, got.frames, "{} h{hold}/t{ttl}", seq.name);
            if compare {
                assert_eq!(got, base, "{}", seq.name);
            }
            // Section 6 test 3: no more flapping than stateless on the
            // sequences that alternate a layer at the reach.
            if seq.name.contains("alternates") {
                assert!(
                    got.changes <= base.changes,
                    "{} h{hold}/t{ttl}: {} > {}",
                    seq.name,
                    got.changes,
                    base.changes
                );
            }
        }
        println!();
    }
}

#[test]
fn stateless_plane_set_changes_over_recorded_scenes() {
    let options = options();
    println!("advise (stateless): plane-set changes between consecutive frames");
    println!("host count, not a hardware result, not measured on a board");
    println!(
        "{:<40} {:>6} {:>4} {:>9} {:>8}",
        "sequence", "frames", "ok", "composed", "changes"
    );
    for seq in sequences() {
        let first = replay(&seq, &options, stateless);
        println!(
            "{:<40} {:>6} {:>4} {:>9} {:>8}",
            seq.name, first.frames, first.ok, first.composed, first.changes
        );
        // Every advice is Ok.
        assert_eq!(first.ok, first.frames, "{}", seq.name);
        // Deterministic: a second replay counts the same.
        assert_eq!(first, replay(&seq, &options, stateless), "{}", seq.name);
    }
}
