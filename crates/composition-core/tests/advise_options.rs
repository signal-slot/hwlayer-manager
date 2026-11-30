//! `AdviseOptions` limits of `composition_core::advise`, on hand-built scenes
//! (public API only, no dependencies). Read from `src/advise.rs`:
//! - `compose: None` plans only the frame as it is; if it fails every layer on
//!   the output is `Placement::Compose` with its blocker and `compose()` is
//!   `None`;
//! - `max_candidates` bounds the candidates tried, the frame as it is first;
//!   a search that ends with nothing accepted because of it is
//!   `AdviceError::LimitExceeded`;
//! - `limits.backend_checks` bounds the calls of the caller's check over the
//!   whole call.

use composition_core::{
    advise, Advice, AdviceError, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo,
    BufferLookup, Capabilities, ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps,
    OutputId, PixelFormat, Placement, Plan, PlaneCaps, PlaneId, PlaneKind, Rect, SearchLimits,
    Size, Transform, Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(64, 64);

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, _: BufferId) -> Option<BufferInfo> {
        Some(BufferInfo {
            size: SCREEN,
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        })
    }
}

/// One output with `planes` full-output planes at fixed z positions.
fn caps(planes: u32) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for id in 1..=planes {
        let mut plane = PlaneCaps {
            id: PlaneId(id),
            kind: PlaneKind::Primary,
            outputs: 1,
            blend_modes: BlendMode::Opaque.mask(),
            transforms: Transform::Normal.mask(),
            zpos: Zpos::Fixed(id as i32 - 1),
            full_output_only: true,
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

fn layers(count: i32) -> Vec<Layer> {
    let area = Rect::new(0, 0, 64, 64);
    (0..count)
        .map(|z| Layer::new(BufferId(z as u32 + 1), area, area, z))
        .collect()
}

fn target() -> Option<ComposeTarget> {
    Some(ComposeTarget {
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
        blend: BlendMode::Opaque,
    })
}

fn run(
    caps: &Capabilities,
    layers: &[Layer],
    options: &AdviseOptions,
    accept: impl FnMut(&Plan, Option<usize>) -> Verdict,
) -> Result<Advice, AdviceError> {
    let frame = Frame {
        output: OUT,
        layers,
    };
    advise(&frame, caps, &Buffers, options, accept)
}

#[test]
fn compose_none_on_a_frame_that_does_not_fit() {
    // Two layers, one plane: the frame as it is cannot be planned.
    let caps = caps(1);
    let layers = layers(2);
    let options = AdviseOptions {
        compose: None,
        ..AdviseOptions::default()
    };
    let mut calls = 0;
    let advice = run(&caps, &layers, &options, |_, _| {
        calls += 1;
        Verdict::Accept
    })
    .expect("a failed frame is advice, not an error");
    assert_eq!(advice.layers().len(), 2);
    for layer in advice.layers() {
        assert_eq!(layer.placement, Placement::Compose);
        assert_ne!(layer.blocker, Blocker::None);
    }
    assert!(advice.compose().is_none());
    assert_eq!(advice.compose_run(), None);
    assert!(!advice.is_direct());
    assert_eq!(advice.promoted(), 0);
    // Only the frame as it is was tried.
    assert_eq!(advice.candidates(), 1);
    assert_eq!(calls, 0, "no legal plan, so no check");
}

#[test]
fn max_candidates_one_tries_only_the_frame_as_it_is() {
    let caps = caps(2);
    let fitting = layers(2);
    let options = AdviseOptions {
        max_candidates: 1,
        compose: target(),
        ..AdviseOptions::default()
    };
    let advice = run(&caps, &fitting, &options, |_, _| Verdict::Accept).unwrap();
    assert!(advice.is_direct());
    assert_eq!(advice.candidates(), 1);

    // Non-fitting frame: composing would be a second candidate.
    let crowded = layers(3);
    assert_eq!(
        run(&caps, &crowded, &options, |_, _| Verdict::Accept).unwrap_err(),
        AdviceError::LimitExceeded
    );
    // The same frame with room for candidates is advised by composing.
    let roomy = AdviseOptions {
        max_candidates: 64,
        ..options
    };
    let advice = run(&caps, &crowded, &roomy, |_, _| Verdict::Accept).unwrap();
    assert!(advice.candidates() > 1);
    assert!(advice.compose().is_some());

    // Zero candidates cannot accept anything.
    let none = AdviseOptions {
        max_candidates: 0,
        ..options
    };
    assert_eq!(
        run(&caps, &fitting, &none, |_, _| Verdict::Accept).unwrap_err(),
        AdviceError::LimitExceeded
    );
}

#[test]
fn small_backend_check_limit_is_limit_exceeded() {
    let caps = caps(2);
    let layers = layers(2);
    let options = AdviseOptions {
        limits: SearchLimits {
            backend_checks: 1,
            ..SearchLimits::default()
        },
        compose: target(),
        ..AdviseOptions::default()
    };
    // The check refuses everything: the one allowed call is spent and the
    // search ends with nothing accepted.
    let mut calls = 0u32;
    let result = run(&caps, &layers, &options, |_, _| {
        calls += 1;
        Verdict::TryNext
    });
    assert_eq!(result.unwrap_err(), AdviceError::LimitExceeded);
    assert_eq!(calls, 1, "the check is never called past the limit");

    // Zero checks: nothing may be offered.
    let zero = AdviseOptions {
        limits: SearchLimits {
            backend_checks: 0,
            ..SearchLimits::default()
        },
        ..options
    };
    let mut zero_calls = 0u32;
    let result = run(&caps, &layers, &zero, |_, _| {
        zero_calls += 1;
        Verdict::Accept
    });
    assert_eq!(zero_calls, 0);
    assert_eq!(result.unwrap_err(), AdviceError::LimitExceeded);
}

#[test]
fn check_limit_counts_over_the_whole_call() {
    let caps = caps(2);
    let layers = layers(3);
    let options = AdviseOptions {
        limits: SearchLimits {
            backend_checks: 3,
            ..SearchLimits::default()
        },
        compose: target(),
        ..AdviseOptions::default()
    };
    let mut calls = 0u32;
    let result = run(&caps, &layers, &options, |_, _| {
        calls += 1;
        Verdict::TryNext
    });
    assert!(calls <= 3, "{calls} checks against a limit of 3");
    assert!(result.is_err());
}

#[test]
fn aborting_check_is_aborted() {
    let caps = caps(2);
    let layers = layers(2);
    let options = AdviseOptions {
        compose: target(),
        ..AdviseOptions::default()
    };
    assert_eq!(
        run(&caps, &layers, &options, |_, _| Verdict::GiveUp).unwrap_err(),
        AdviceError::Aborted
    );
}

#[test]
fn default_options_on_a_fitting_frame_are_direct() {
    let caps = caps(2);
    let layers = layers(2);
    let advice = run(&caps, &layers, &AdviseOptions::default(), |_, _| {
        Verdict::Accept
    })
    .unwrap();
    assert!(advice.is_direct());
    assert_eq!(advice.promoted(), 2);
    assert!(advice.compose().is_none());
    assert_eq!(advice.candidates(), 1);
    assert_eq!(advice.backend_checks(), 1);
    for layer in advice.layers() {
        assert_eq!(layer.blocker, Blocker::None);
    }
}
