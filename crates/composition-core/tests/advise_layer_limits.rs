//! `composition_core::advise` at and around the layer-count and plane-count
//! limits (`limits::MAX_LAYERS`, `limits::MAX_PLANES`).
//!
//! Behaviour asserted, as the source documents it (`src/advise.rs`):
//! - more than `MAX_LAYERS` layers is the whole-call error
//!   `AdviceError::TooManyLayers { count }`, never a truncation or a panic;
//! - up to `MAX_LAYERS` layers is advised; layers that no plane can take go
//!   to the composition target (fallback), not to an error.
//!
//! Plane count: `Capabilities::planes` is a fixed vector of `MAX_PLANES`
//! entries and refuses a further push, so "`MAX_PLANES` + 1 planes" cannot be
//! expressed; that is asserted below instead of advised.
//!
//! Scenes are hand-built; no dependencies.

use composition_core::limits::{MAX_LAYERS, MAX_PLANES};
use composition_core::{
    advise, Advice, AdviceError, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup,
    Capabilities, ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Placement, PlaneCaps, PlaneId, Rect, Size, Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);

struct One;

impl BufferLookup for One {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        (buffer == BufferId(1)).then_some(BufferInfo {
            size: SCREEN,
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        })
    }
}

fn caps_with_planes(planes: usize) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for id in 0..planes as u32 {
        let mut plane = PlaneCaps {
            id: PlaneId(id + 1),
            outputs: 1,
            blend_modes: 0b111,
            zpos: Zpos::Range {
                min: 0,
                max: MAX_PLANES as i32 - 1,
            },
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn layers(count: usize) -> Vec<Layer> {
    let full = Rect::new(0, 0, 1920, 1080);
    (0..count as i32)
        .map(|z| Layer::new(BufferId(1), full, full, z))
        .collect()
}

fn run(caps: &Capabilities, layers: &[Layer]) -> Result<Advice, AdviceError> {
    let options = AdviseOptions {
        compose: Some(ComposeTarget {
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    };
    advise(
        &Frame {
            output: OUT,
            layers,
        },
        caps,
        &One,
        &options,
        |_, _| Verdict::Accept,
    )
}

const _: () = assert!(MAX_LAYERS >= 2 && MAX_PLANES >= 2);

#[test]
fn zero_layers_is_empty_direct_advice() {
    let caps = caps_with_planes(MAX_PLANES);
    let advice = run(&caps, &[]).expect("an empty frame is valid");
    assert!(advice.layers().is_empty());
    assert!(advice.is_direct());
    assert_eq!(advice.promoted(), 0);
    assert_eq!(advice.compose_run(), None);
    assert!(advice.compose().is_none());
}

#[test]
fn one_layer_goes_to_a_plane() {
    let caps = caps_with_planes(MAX_PLANES);
    let advice = run(&caps, &layers(1)).unwrap();
    assert_eq!(advice.layers().len(), 1);
    assert!(advice.is_direct());
    assert_eq!(advice.promoted(), 1);
}

#[test]
fn exactly_max_layers_are_advised_in_full() {
    let caps = caps_with_planes(MAX_PLANES);
    let advice = run(&caps, &layers(MAX_LAYERS)).unwrap();
    assert_eq!(advice.layers().len(), MAX_LAYERS);
    assert!(advice.is_direct());
    assert_eq!(advice.promoted(), MAX_LAYERS);
}

#[test]
fn max_plus_one_layers_is_an_error_not_a_panic() {
    let caps = caps_with_planes(MAX_PLANES);
    assert_eq!(
        run(&caps, &layers(MAX_LAYERS + 1)).unwrap_err(),
        AdviceError::TooManyLayers {
            count: MAX_LAYERS + 1
        }
    );
    assert_eq!(
        run(&caps, &layers(MAX_LAYERS * 4)).unwrap_err(),
        AdviceError::TooManyLayers {
            count: MAX_LAYERS * 4
        }
    );
    // With no plane at all the layer count is still checked first.
    assert_eq!(
        run(&caps_with_planes(0), &layers(MAX_LAYERS + 1)).unwrap_err(),
        AdviceError::TooManyLayers {
            count: MAX_LAYERS + 1
        }
    );
}

#[test]
fn max_layers_on_fewer_planes_fall_back_to_composition() {
    // MAX_LAYERS layers, two planes: the surplus is composed, not dropped.
    let caps = caps_with_planes(2);
    let advice = run(&caps, &layers(MAX_LAYERS)).unwrap();
    assert_eq!(advice.layers().len(), MAX_LAYERS);
    assert!(!advice.is_direct());
    assert!(advice.compose_run().is_some());
    assert!(advice.compose().is_some());
    assert!(advice.promoted() < MAX_LAYERS);
    let composed = advice
        .layers()
        .iter()
        .filter(|l| l.placement == Placement::Compose)
        .count();
    assert_eq!(advice.promoted() + composed, MAX_LAYERS);
}

#[test]
fn max_layers_without_planes_or_target_does_not_panic() {
    // No plane: advice or a non-TooManyLayers error, never a panic.
    match run(&caps_with_planes(0), &layers(MAX_LAYERS)) {
        Ok(advice) => assert_eq!(advice.layers().len(), MAX_LAYERS),
        Err(e) => assert!(!matches!(e, AdviceError::TooManyLayers { .. })),
    }
    // No target and fewer planes than layers.
    let caps = caps_with_planes(2);
    let frame_layers = layers(MAX_LAYERS);
    let result = advise(
        &Frame {
            output: OUT,
            layers: &frame_layers,
        },
        &caps,
        &One,
        &AdviseOptions::default(),
        |_, _| Verdict::Accept,
    );
    if let Ok(advice) = result {
        assert_eq!(advice.layers().len(), MAX_LAYERS);
    }
}

#[test]
fn max_plus_one_planes_cannot_be_expressed() {
    // The plane table is a fixed vector of MAX_PLANES entries.
    let mut caps = caps_with_planes(MAX_PLANES);
    let extra = PlaneCaps {
        id: PlaneId(MAX_PLANES as u32 + 1),
        outputs: 1,
        ..PlaneCaps::default()
    };
    assert!(caps.planes.push(extra).is_err());
    assert_eq!(caps.planes.len(), MAX_PLANES);
}
