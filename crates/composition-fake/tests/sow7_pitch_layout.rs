//! SoW §7.6 (pitch and memory layout validation) against the fake backend,
//! behaviour as found.
//!
//! Known gap (recorded, not fixed, no API added): the fake models none of
//! pitch, stride alignment, plane offsets, per-plane count or byte length.
//! `BufferInfo` is `{ size, format, modifier }` and `FakeBackend` only checks
//! plane capabilities and the source rectangle. So a pitch below
//! `width * bpp`, an unaligned pitch, a zero pitch, a buffer shorter than
//! `height * pitch` and a wrong plane count for a multi-planar format cannot
//! even be expressed, let alone rejected. The fake documents no layout
//! contract, so this is not a contract defect and no validation is added.
//! Real validation belongs to the backend that owns the memory (DRM import,
//! MCU framebuffer backend) and needs hardware or a layout-aware model.
//!
//! What the tests pin, for the layout-adjacent inputs that can be expressed:
//! * the only "buffer too small" check is the source rectangle fit
//!   (`InvalidSource`), whatever the format;
//! * multi-planar formats are one buffer to the fake: any size is accepted;
//! * absurd dimensions whose byte size would overflow `u32`/`u64` neither
//!   panic nor get rejected.

use composition_core::{
    BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer, Modifier,
    OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const BUF: BufferId = BufferId(1);
const OPAQUE: u8 = 1 << 0;

fn caps(formats: &[PixelFormat]) -> Capabilities {
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: OPAQUE,
        ..PlaneCaps::default()
    };
    for f in formats {
        plane.formats.push(FormatModifier::linear(*f)).unwrap();
    }
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(64, 64),
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

fn engine(format: PixelFormat, size: Size) -> Engine<FakeBackend> {
    let mut e = Engine::new(FakeBackend::new(caps(&[format])));
    e.register_buffer(
        BUF,
        BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        },
    )
    .unwrap();
    e.finish_write(BUF).unwrap();
    e
}

fn layer(source: Rect) -> Layer {
    // Destination matches the source size: the plane cannot scale.
    Layer::new(BUF, source, Rect::new(0, 0, source.width, source.height), 0)
}

fn validate(e: &mut Engine<FakeBackend>, l: Layer) -> Result<(), Error> {
    e.validate(&Frame {
        output: OUT,
        layers: &[l],
    })
    .map(|_| ())
}

const INVALID_SOURCE: Result<(), Error> = Err(Error::Plan(PlanError::InvalidSource { layer: 0 }));

// "Buffer too small for height*pitch" is only seen through the declared
// pixel size: a source needing more rows or columns than the buffer has is
// InvalidSource, for packed and multi-planar formats alike.
#[test]
fn undersized_buffer_is_only_caught_as_invalid_source() {
    for format in [PixelFormat::XRGB8888, PixelFormat::NV12, PixelFormat::YUYV] {
        let mut e = engine(format, Size::new(64, 32));
        assert_eq!(
            validate(&mut e, layer(Rect::new(0, 0, 64, 64))),
            INVALID_SOURCE
        );
        assert_eq!(
            validate(&mut e, layer(Rect::new(0, 0, 128, 32))),
            INVALID_SOURCE
        );
        // The declared size is the whole check: a fitting source passes.
        assert!(validate(&mut e, layer(Rect::new(0, 0, 64, 32))).is_ok());
    }
}

// Zero pitch / pitch < width*bpp / unaligned pitch / plane count: not
// expressible. Buffers of the same format and modifier differ only in size,
// and every size that fits the source is accepted, including widths whose
// natural pitch is odd or chroma-misaligned.
#[test]
fn layout_is_not_modelled_any_width_is_accepted() {
    for format in [PixelFormat::XRGB8888, PixelFormat::NV12] {
        for w in [1u32, 3, 7, 63, 65, 1023] {
            let mut e = engine(format, Size::new(w, 8));
            assert!(
                validate(&mut e, layer(Rect::new(0, 0, w, 8))).is_ok(),
                "{format:?} width {w}"
            );
        }
    }
}

// Plane count of a multi-planar format is not part of the descriptor: NV12
// (two planes) takes the same path as a packed format, and a format the
// plane does not list is rejected as NoPlane, not as a layout error.
#[test]
fn plane_count_is_not_checked_for_multiplanar_formats() {
    let mut e = engine(PixelFormat::NV12, Size::new(64, 64));
    assert!(validate(&mut e, layer(Rect::new(0, 0, 64, 64))).is_ok());

    let mut e = Engine::new(FakeBackend::new(caps(&[PixelFormat::XRGB8888])));
    e.register_buffer(
        BUF,
        BufferInfo {
            size: Size::new(64, 64),
            format: PixelFormat::NV12,
            modifier: Modifier::LINEAR,
        },
    )
    .unwrap();
    e.finish_write(BUF).unwrap();
    assert!(matches!(
        validate(&mut e, layer(Rect::new(0, 0, 64, 64))),
        Err(Error::Plan(PlanError::NoPlane { layer: 0, .. }))
    ));
}

// Dimensions whose byte size overflows 32 or 64 bits: whatever happens must
// not panic; pinned as found. A backend that owns memory must reject these.
#[test]
fn overflowing_dimensions_do_not_panic() {
    let size = Size::new(u32::MAX, u32::MAX);
    let mut e = engine(PixelFormat::XRGB8888, size);
    let l = layer(Rect::new(0, 0, u32::MAX, u32::MAX));
    let r = validate(&mut e, l);
    // Found: accepted. No byte-size computation exists to overflow.
    assert_eq!(r, Ok(()));
}
