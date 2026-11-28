//! SoW §7 bullet 6 (validation of format, modifier, alpha premultiplication,
//! pitch and memory layout) at the `composition-core` level.
//!
//! Everything is driven through the public API: `plan` with a small buffer
//! table, and `Presentation::register` for buffer registration. No backend
//! is involved; the fake-level counterpart is
//! `composition-fake/tests/sow7_buffer_validation.rs`.
//!
//! Where validation lives, as found:
//!
//! | property          | validated by              | reason reported                           |
//! |-------------------|---------------------------|-------------------------------------------|
//! | format            | core planner, per plane   | `RejectReasons::FORMAT`                   |
//! | modifier          | core planner, with format | `RejectReasons::FORMAT` (no separate bit) |
//! | premultiplication | core planner, per plane   | `RejectReasons::BLEND`                    |
//! | size vs. source   | core planner              | `PlanError::InvalidSource`                |
//! | pitch             | nowhere in core           | none: `BufferInfo` has no pitch           |
//! | memory layout     | nowhere in core           | none: no offset, plane count or length    |
//! | descriptor sanity | nowhere in core           | registration accepts any descriptor       |
//!
//! Pitch, offsets, plane layout and buffer length are not modelled by
//! `BufferInfo` (`size`, `format`, `modifier` only), so they can only be
//! checked by a backend that sees the real memory (DRM import, or the MCU
//! framebuffer owner). The last tests pin that behaviour; no validation is
//! added.

use composition_core::planner::plan;
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind,
    PresentError, Presentation, Rect, RejectReasons, Size, Zpos,
};

const OUT: OutputId = OutputId(0);
const OUT_SIZE: Size = Size::new(64, 64);
const BUF: BufferId = BufferId(1);
const FULL: Rect = Rect::new(0, 0, 64, 64);
const TILED: Modifier = Modifier(0x0100_0000_0000_0001);
const OPAQUE: u8 = 1 << 0;

struct One(BufferInfo);

impl BufferLookup for One {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        (buffer == BUF).then_some(self.0)
    }
}

fn caps(formats: &[FormatModifier], blend: u8) -> Capabilities {
    caps_sized(formats, blend, OUT_SIZE)
}

fn caps_sized(formats: &[FormatModifier], blend: u8, size: Size) -> Capabilities {
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: blend,
        ..PlaneCaps::default()
    };
    for f in formats {
        plane.formats.push(*f).unwrap();
    }
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size,
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

fn info(format: PixelFormat, modifier: Modifier) -> BufferInfo {
    BufferInfo {
        size: OUT_SIZE,
        format,
        modifier,
    }
}

fn run(caps: &Capabilities, info: BufferInfo, layer: Layer) -> Result<(), PlanError> {
    plan(
        &Frame {
            output: OUT,
            layers: &[layer],
        },
        caps,
        &One(info),
    )
    .map(|_| ())
}

fn layer() -> Layer {
    Layer::new(BUF, FULL, FULL, 0)
}

fn reasons(result: Result<(), PlanError>) -> RejectReasons {
    match result {
        Err(PlanError::NoPlane { layer: 0, reasons }) => reasons,
        other => panic!("expected NoPlane for layer 0, got {other:?}"),
    }
}

#[test]
fn format_accepted_and_rejected_with_format_reason() {
    let c = caps(&[FormatModifier::linear(PixelFormat::XRGB8888)], OPAQUE);
    assert_eq!(
        run(&c, info(PixelFormat::XRGB8888, Modifier::LINEAR), layer()),
        Ok(())
    );
    for format in [PixelFormat::NV12, PixelFormat(0xDEAD_BEEF)] {
        let r = reasons(run(&c, info(format, Modifier::LINEAR), layer()));
        assert_eq!(r, RejectReasons::FORMAT, "{format:?}");
    }
}

#[test]
fn modifier_accepted_and_rejected_reported_as_format() {
    let c = caps(
        &[FormatModifier {
            format: PixelFormat::XRGB8888,
            modifier: TILED,
        }],
        OPAQUE,
    );
    assert_eq!(run(&c, info(PixelFormat::XRGB8888, TILED), layer()), Ok(()));
    // Recorded as found: there is no MODIFIER bit, the pair is matched as one.
    for m in [Modifier::LINEAR, Modifier(7)] {
        let r = reasons(run(&c, info(PixelFormat::XRGB8888, m), layer()));
        assert_eq!(r, RejectReasons::FORMAT, "{m:?}");
    }
}

#[test]
fn premultiplication_accepted_and_rejected_with_blend_reason() {
    let c = caps(
        &[FormatModifier::linear(PixelFormat::ARGB8888)],
        BlendMode::Premultiplied.mask(),
    );
    let b = info(PixelFormat::ARGB8888, Modifier::LINEAR);
    let mut l = layer();
    l.blend = BlendMode::Premultiplied;
    assert_eq!(run(&c, b, l), Ok(()));
    l.blend = BlendMode::Coverage;
    assert_eq!(reasons(run(&c, b, l)), RejectReasons::BLEND);
    // Opaque on an alpha-capable format also needs plane support.
    l.blend = BlendMode::Opaque;
    assert_eq!(reasons(run(&c, b, l)), RejectReasons::BLEND);
    // A known-opaque format needs no blend support.
    let c = caps(&[FormatModifier::linear(PixelFormat::XRGB8888)], 0);
    let b = info(PixelFormat::XRGB8888, Modifier::LINEAR);
    assert_eq!(run(&c, b, layer()), Ok(()));
}

#[test]
fn size_is_checked_only_against_the_source_rectangle() {
    let c = caps(&[FormatModifier::linear(PixelFormat::XRGB8888)], OPAQUE);
    let b = info(PixelFormat::XRGB8888, Modifier::LINEAR);
    assert_eq!(run(&c, b, layer()), Ok(()));
    let mut l = layer();
    l.source = Rect::new(0, 0, 65, 64);
    assert_eq!(run(&c, b, l), Err(PlanError::InvalidSource { layer: 0 }));
}

#[test]
fn unknown_buffer_is_reported() {
    let c = caps(&[FormatModifier::linear(PixelFormat::XRGB8888)], OPAQUE);
    let mut l = layer();
    l.buffer = BufferId(99);
    let b = info(PixelFormat::XRGB8888, Modifier::LINEAR);
    assert_eq!(
        run(&c, b, l),
        Err(PlanError::UnknownBuffer {
            layer: 0,
            buffer: BufferId(99)
        })
    );
}

// Pinned as found: registration does not validate the descriptor. Zero size,
// an arbitrary format code and an arbitrary modifier are all accepted; only a
// duplicate id is refused.
#[test]
fn registration_accepts_any_descriptor_but_not_a_duplicate_id() {
    let mut p = Presentation::new();
    let weird = [
        BufferInfo {
            size: Size::new(0, 0),
            format: PixelFormat(0),
            modifier: Modifier(u64::MAX),
        },
        BufferInfo {
            size: Size::new(u32::MAX, u32::MAX),
            format: PixelFormat(0xFFFF_FFFF),
            modifier: Modifier::LINEAR,
        },
    ];
    for (i, w) in weird.into_iter().enumerate() {
        assert_eq!(p.register(BufferId(i as u32), w), Ok(()), "{w:?}");
    }
    assert_eq!(
        p.register(BufferId(0), weird[0]),
        Err(PresentError::DuplicateBuffer(BufferId(0)))
    );
}

// Pinned as found: pitch and memory layout are not modelled. No field exists
// from which the core could derive a minimum pitch, alignment or length, so a
// huge size (whose byte length would overflow 32 bits at 4 bytes per pixel)
// is accepted when the source rectangle fits, and chroma alignment of a
// subsampled format is not checked.
#[test]
fn pitch_and_memory_layout_are_not_validated_by_core() {
    let big = Size::new(1 << 20, 1 << 20);
    let c = caps_sized(
        &[FormatModifier::linear(PixelFormat::XRGB8888)],
        OPAQUE,
        big,
    );
    let b = BufferInfo {
        size: big,
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    };
    let full = Rect::new(0, 0, 1 << 20, 1 << 20);
    assert_eq!(run(&c, b, Layer::new(BUF, full, full, 0)), Ok(()));

    let c = caps(&[FormatModifier::linear(PixelFormat::NV12)], OPAQUE);
    let b = BufferInfo {
        size: Size::new(63, 63),
        format: PixelFormat::NV12,
        modifier: Modifier::LINEAR,
    };
    let l = Layer::new(BUF, Rect::new(1, 1, 61, 61), Rect::new(0, 0, 61, 61), 0);
    assert_eq!(run(&c, b, l), Ok(()));
}
