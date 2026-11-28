//! SoW §7 ("how colour format, alpha premultiplication, pitch and memory
//! layout are validated") and SoW §6 item 3 (format, modifier, alpha), against
//! the fake backend.
//!
//! Complements `malformed.rs`, `malformed_frames.rs` and `planner.rs`, which
//! cover random malformed frames and generic plan search.
//!
//! Gap (reported, no API added): `BufferInfo` has `size`, `format` and
//! `modifier` only. The core has no pitch/stride, offset or plane-layout
//! field, so pitch and memory-layout validation (stride alignment, minimum
//! pitch for the width, buffer length, import limits) is left to the backend:
//! the DRM import path or an MCU backend. See the last test.

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Zpos, ALPHA_OPAQUE,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const OUT_SIZE: Size = Size::new(64, 64);
const BUF: BufferId = BufferId(1);
const FULL: Rect = Rect::new(0, 0, 64, 64);

/// Hypothetical vendor tiled and compressed modifiers (arbitrary non-zero
/// codes; the core only compares them for equality).
const TILED: Modifier = Modifier(0x0100_0000_0000_0001);
const COMPRESSED: Modifier = Modifier(0x0100_0000_0000_0002);

const OPAQUE: u8 = 1 << 0;

fn caps(formats: &[FormatModifier], blend: u8, plane_alpha: bool) -> Capabilities {
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: blend,
        plane_alpha,
        ..PlaneCaps::default()
    };
    for f in formats {
        plane.formats.push(*f).unwrap();
    }
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: OUT_SIZE,
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

fn engine_with(caps: Capabilities, info: BufferInfo) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps));
    engine.register_buffer(BUF, info).unwrap();
    engine.finish_write(BUF).unwrap();
    engine
}

fn info(format: PixelFormat, modifier: Modifier) -> BufferInfo {
    BufferInfo {
        size: OUT_SIZE,
        format,
        modifier,
    }
}

fn layer() -> Layer {
    Layer::new(BUF, FULL, FULL, 0)
}

fn validate(engine: &mut Engine<FakeBackend>, layer: Layer) -> Result<(), Error> {
    engine
        .validate(&Frame {
            output: OUT,
            layers: &[layer],
        })
        .map(|_| ())
}

fn no_plane_reasons(result: Result<(), Error>) -> RejectReasons {
    match result {
        Err(Error::Plan(PlanError::NoPlane { layer: 0, reasons })) => reasons,
        other => panic!("expected NoPlane for layer 0, got {other:?}"),
    }
}

// §7 / §6.3: unsupported colour format.
#[test]
fn unsupported_format_is_no_plane_with_format_reason() {
    for format in [PixelFormat::NV12, PixelFormat(0xDEAD_BEEF)] {
        let c = caps(
            &[FormatModifier::linear(PixelFormat::XRGB8888)],
            OPAQUE,
            false,
        );
        let mut e = engine_with(c, info(format, Modifier::LINEAR));
        let reasons = no_plane_reasons(validate(&mut e, layer()));
        assert!(reasons.contains(RejectReasons::FORMAT), "{reasons:?}");
        // Only the format is wrong.
        assert_eq!(reasons, RejectReasons::FORMAT);
    }
}

// §7 / §6.3: modifiers. Format and modifier are matched as a pair; there is no
// separate MODIFIER reason bit, so an unlisted modifier is reported with the
// FORMAT bit (recorded as found).
#[test]
fn unlisted_modifier_is_rejected_and_reported_as_format() {
    for modifier in [TILED, COMPRESSED] {
        let c = caps(
            &[FormatModifier::linear(PixelFormat::XRGB8888)],
            OPAQUE,
            false,
        );
        let mut e = engine_with(c, info(PixelFormat::XRGB8888, modifier));
        let reasons = no_plane_reasons(validate(&mut e, layer()));
        assert_eq!(reasons, RejectReasons::FORMAT, "modifier {modifier:?}");
    }
}

#[test]
fn modifier_is_matched_per_format_pair() {
    // The plane lists XRGB8888+TILED and ARGB8888+LINEAR only.
    let formats = [
        FormatModifier {
            format: PixelFormat::XRGB8888,
            modifier: TILED,
        },
        FormatModifier::linear(PixelFormat::ARGB8888),
    ];
    let try_buffer = |format, modifier| {
        let mut e = engine_with(
            caps(&formats, OPAQUE | BlendMode::Premultiplied.mask(), false),
            info(format, modifier),
        );
        let mut l = layer();
        l.blend = BlendMode::Premultiplied;
        validate(&mut e, l)
    };
    assert!(try_buffer(PixelFormat::XRGB8888, TILED).is_ok());
    assert!(try_buffer(PixelFormat::ARGB8888, Modifier::LINEAR).is_ok());
    // Each half of the pair alone is not enough.
    assert!(try_buffer(PixelFormat::XRGB8888, Modifier::LINEAR).is_err());
    assert!(try_buffer(PixelFormat::ARGB8888, TILED).is_err());
    assert!(try_buffer(PixelFormat::XRGB8888, COMPRESSED).is_err());
}

// §7 / §6.3: alpha premultiplication.
#[test]
fn blend_mode_the_plane_lacks_is_rejected_with_blend() {
    let argb = [FormatModifier::linear(PixelFormat::ARGB8888)];
    for (supported, other) in [
        (BlendMode::Premultiplied, BlendMode::Coverage),
        (BlendMode::Coverage, BlendMode::Premultiplied),
    ] {
        let mut e = engine_with(
            caps(&argb, supported.mask(), false),
            info(PixelFormat::ARGB8888, Modifier::LINEAR),
        );
        let mut l = layer();
        l.blend = supported;
        assert!(validate(&mut e, l).is_ok(), "{supported:?}");
        l.blend = other;
        let reasons = no_plane_reasons(validate(&mut e, l));
        assert_eq!(reasons, RejectReasons::BLEND, "{other:?}");
    }
}

#[test]
fn opaque_blend_needs_plane_support_unless_format_is_known_opaque() {
    // Plane with no blend support at all.
    let c = caps(
        &[
            FormatModifier::linear(PixelFormat::ARGB8888),
            FormatModifier::linear(PixelFormat::XRGB8888),
        ],
        0,
        false,
    );
    // Known-opaque format with Opaque blend: no hardware blend needed.
    let mut e = engine_with(c, info(PixelFormat::XRGB8888, Modifier::LINEAR));
    assert!(validate(&mut e, layer()).is_ok());
    // A format that may carry alpha cannot have it ignored without support.
    let mut e = engine_with(c, info(PixelFormat::ARGB8888, Modifier::LINEAR));
    let reasons = no_plane_reasons(validate(&mut e, layer()));
    assert_eq!(reasons, RejectReasons::BLEND);
}

#[test]
fn plane_alpha_on_plane_without_it_is_rejected_with_alpha() {
    let formats = [FormatModifier::linear(PixelFormat::XRGB8888)];
    let mut l = layer();
    l.alpha = ALPHA_OPAQUE / 2;

    let mut e = engine_with(
        caps(&formats, OPAQUE, false),
        info(PixelFormat::XRGB8888, Modifier::LINEAR),
    );
    let reasons = no_plane_reasons(validate(&mut e, l));
    assert_eq!(reasons, RejectReasons::ALPHA);

    // With plane alpha support the same layer is accepted.
    let mut e = engine_with(
        caps(&formats, OPAQUE, true),
        info(PixelFormat::XRGB8888, Modifier::LINEAR),
    );
    assert!(validate(&mut e, l).is_ok());
}

// §6.3: source outside the buffer.
#[test]
fn source_outside_buffer_is_invalid_source() {
    let c = caps(
        &[FormatModifier::linear(PixelFormat::XRGB8888)],
        OPAQUE,
        false,
    );
    let mut e = engine_with(c, info(PixelFormat::XRGB8888, Modifier::LINEAR));
    for source in [
        Rect::new(0, 0, 65, 64),
        Rect::new(0, 0, 64, 65),
        Rect::new(1, 0, 64, 64),
        Rect::new(-1, 0, 32, 32),
        Rect::new(60, 60, 8, 8),
        Rect::new(0, 0, 0, 0),
    ] {
        let mut l = layer();
        l.source = source;
        assert_eq!(
            validate(&mut e, l),
            Err(Error::Plan(PlanError::InvalidSource { layer: 0 })),
            "{source:?}"
        );
    }
    // An interior rectangle is fine.
    let mut l = layer();
    l.source = Rect::new(8, 8, 56, 56);
    l.destination = Rect::new(0, 0, 56, 56);
    assert!(validate(&mut e, l).is_ok());
}

// §7: degenerate buffer metadata. Registration does not validate it (recorded
// as found); the planner rejects any layer using such a buffer, because no
// non-empty source fits in a zero-sized buffer.
#[test]
fn zero_sized_buffer_registers_but_cannot_be_used() {
    let c = caps(
        &[FormatModifier::linear(PixelFormat::XRGB8888)],
        OPAQUE,
        false,
    );
    let mut e = Engine::new(FakeBackend::new(c));
    for size in [Size::new(0, 0), Size::new(0, 64), Size::new(64, 0)] {
        let id = BufferId(9);
        e.register_buffer(
            id,
            BufferInfo {
                size,
                format: PixelFormat::XRGB8888,
                modifier: Modifier::LINEAR,
            },
        )
        .expect("registration does not validate size");
        e.finish_write(id).unwrap();
        let mut l = layer();
        l.buffer = id;
        assert_eq!(
            validate(&mut e, l),
            Err(Error::Plan(PlanError::InvalidSource { layer: 0 })),
            "{size:?}"
        );
        e.unregister_buffer(id).unwrap();
    }
}

// §7: odd dimensions for a subsampled format (NV12/YUYV need even width, NV12
// even height). The core does not check chroma alignment: recorded as found,
// such layers plan on a plane that lists the format. Alignment is left to the
// backend/import, like pitch.
#[test]
fn odd_dimensions_for_subsampled_format_are_not_checked_by_core() {
    assert!(PixelFormat::NV12.is_known_yuv());
    assert!(PixelFormat::YUYV.is_known_yuv());
    let c = caps(
        &[
            FormatModifier::linear(PixelFormat::NV12),
            FormatModifier::linear(PixelFormat::YUYV),
        ],
        OPAQUE,
        false,
    );
    for format in [PixelFormat::NV12, PixelFormat::YUYV] {
        let mut e = engine_with(
            c,
            BufferInfo {
                size: Size::new(63, 63),
                format,
                modifier: Modifier::LINEAR,
            },
        );
        let mut l = layer();
        l.source = Rect::new(0, 0, 63, 63);
        l.destination = Rect::new(0, 0, 63, 63);
        assert!(validate(&mut e, l).is_ok(), "{format:?}");
        // An odd crop origin (chroma-misaligned) is also accepted.
        l.source = Rect::new(1, 1, 61, 61);
        l.destination = Rect::new(0, 0, 61, 61);
        assert!(validate(&mut e, l).is_ok(), "{format:?} odd crop");
    }
}

// §7 gap: pitch and memory layout are not modelled by the core.
//
// `BufferInfo` is { size, format, modifier }. There is no pitch, offset, plane
// count or byte length, so the core cannot reject a zero, too small,
// misaligned or overflowing pitch, nor a buffer too short for its layout.
// Two buffers that differ only in size follow the same validation path: size
// is only used for the source-rect fit check. Pitch/layout validation is
// therefore left to the backend (DRM import, or an MCU backend that owns the
// framebuffer memory). No API is added here.
#[test]
fn pitch_and_layout_are_not_modelled_by_core() {
    let formats = [FormatModifier::linear(PixelFormat::XRGB8888)];
    let small = BufferInfo {
        size: Size::new(64, 64),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    };
    let large = BufferInfo {
        size: Size::new(4096, 4096),
        ..small
    };
    let mut a = engine_with(caps(&formats, OPAQUE, false), small);
    let mut b = engine_with(caps(&formats, OPAQUE, false), large);
    let frame = Frame {
        output: OUT,
        layers: &[layer()],
    };
    let pa = a.validate(&frame).unwrap();
    let pb = b.validate(&frame).unwrap();
    assert_eq!(pa, pb);
}
