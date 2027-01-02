//! Pre-composition against the kernel's virtual KMS driver
//! (`docs/precomposition-design.md`, §8 step 3).
//!
//! A frame of two layers, an opaque base and a 256x256 overlay, is presented
//! with the overlay in the compose mask
//! through a DRM lease that holds only the connector, the CRTC and the
//! primary plane (`docs/vkms-one-plane-compose-source.md`, option B), so the
//! planner must blend the overlay into the base's buffer. The overlay is a
//! translucent premultiplied ARGB8888 one for the in-place blender and for
//! the shadow with both sources (S1, S3), and an opaque XRGB8888 one for the
//! direct path, each over dumb-buffer and DMA-BUF bindings, and
//! `DrmBlender::last_paths` must name the mode. vkms's CRC of
//! that frame must equal the CRC of the same picture rendered flat into one
//! buffer on the same plane. The flat picture is rendered on the host with
//! `composition_blend::blend`, the integer blend every mode of the blender
//! must match byte for byte, so rounding cannot differ; the test checks the blender's mapping, the destination pixels it
//! writes and the commit order, not that the integer blend equals vkms's
//! 16-bit one.
//!
//! The tests need root and a `vkms` device, so they are ignored by default
//! and run inside a throwaway VM:
//!
//! ```sh
//! scripts/vkms-vm-test.sh
//! ```
//!
//! Do not load vkms on a desktop machine to run them. vkms is a virtual
//! device: a pass is never a hardware result.

use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::os::fd::{AsFd, OwnedFd};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use composition_blend as cb;
use composition_core::{
    BlendMode, BufferFlags, BufferId, BufferInfo, DisplayEvent, Engine, Frame, Layer, LayerMask,
    Modifier, OutputId, PixelFormat, Rect, Size, SubmissionId, ALPHA_OPAQUE,
};
use composition_drm::{
    BlendStrategy, BufferLayout, Card, DrmBackend, DrmBlender, DrmOptions, ShadowSource,
};
use drm::control::Device as ControlDevice;

/// The tests share one device and one DRM master role.
static DEVICE: Mutex<()> = Mutex::new(());

struct Vkms {
    _guard: MutexGuard<'static, ()>,
    path: String,
    index: u32,
}

fn vkms() -> Vkms {
    let guard = DEVICE.lock().unwrap_or_else(|e| e.into_inner());
    for index in 0..16 {
        let path = format!("/dev/dri/card{index}");
        let driver = format!("/sys/class/drm/card{index}/device/driver");
        // Decide from sysfs, without opening anything that is not vkms.
        let is_vkms = std::fs::read_link(&driver)
            .is_ok_and(|target| target.file_name().is_some_and(|name| name == "vkms"))
            || std::fs::canonicalize(format!("/sys/class/drm/card{index}/device"))
                .is_ok_and(|p| p.ends_with("vkms"));
        if is_vkms {
            return Vkms {
                _guard: guard,
                path,
                index,
            };
        }
    }
    panic!("no vkms device; run these tests with scripts/vkms-vm-test.sh");
}

impl Vkms {
    /// CRC of what the CRTC is composing right now, once it is steady (the
    /// same reading as `tests/vkms.rs`).
    fn crc(&self) -> String {
        let dir = format!("/sys/kernel/debug/dri/{}/crtc-0/crc", self.index);
        File::options()
            .write(true)
            .open(format!("{dir}/control"))
            .and_then(|mut f| f.write_all(b"auto"))
            .expect("select CRC source");
        let data = File::open(format!("{dir}/data")).expect("open CRC data");
        let mut lines = BufReader::new(data).lines();
        const STEADY: usize = 4;
        let mut run: Vec<String> = Vec::new();
        for line in lines.by_ref().skip(3).take(40) {
            let crc = line
                .expect("read CRC")
                .split_whitespace()
                .last()
                .unwrap()
                .to_string();
            if run.last().is_some_and(|last| *last != crc) {
                run.clear();
            }
            run.push(crc);
            if run.len() == STEADY {
                return run.pop().unwrap();
            }
        }
        panic!("CRC never settled");
    }

    /// An engine on a lease of the first connected connector, the first
    /// CRTC and the primary plane only: one plane, so a second layer can
    /// only be shown by blending it. The lessor is returned so that the
    /// lease lives as long as the test.
    fn one_plane_engine(&self) -> (Card, Engine<DrmBackend>) {
        use drm::Device as _;
        let lessor = Card::from_fd(OwnedFd::from(
            File::options()
                .read(true)
                .write(true)
                .open(&self.path)
                .unwrap(),
        ));
        lessor
            .set_client_capability(drm::ClientCapability::UniversalPlanes, true)
            .unwrap();
        lessor
            .set_client_capability(drm::ClientCapability::Atomic, true)
            .unwrap();
        let resources = lessor.resource_handles().unwrap();
        let crtc = resources.crtcs()[0];
        let connector = *resources
            .connectors()
            .iter()
            .find(|c| {
                lessor
                    .get_connector(**c, false)
                    .is_ok_and(|i| i.state() == drm::control::connector::State::Connected)
            })
            .unwrap();
        let plane_type = |plane| {
            let props = lessor.get_properties(plane).unwrap();
            let (handles, values) = props.as_props_and_values();
            handles
                .iter()
                .zip(values)
                .find(|(h, _)| lessor.get_property(**h).unwrap().name().to_bytes() == b"type")
                .map(|(_, v)| *v as u32)
                .unwrap()
        };
        let primary = *lessor
            .plane_handles()
            .unwrap()
            .iter()
            .find(|p| plane_type(**p) == drm::control::PlaneType::Primary as u32)
            .unwrap();
        let objects = [connector.into(), crtc.into(), primary.into()];
        let (_lessee, lease_fd) = lessor.create_lease(&objects, 0).expect("create lease");
        let backend = DrmBackend::from_fd(lease_fd, DrmOptions::default()).unwrap();
        assert_eq!(backend.driver_name().unwrap(), "vkms");
        let engine = Engine::new(backend);
        let planes: Vec<u32> = engine
            .capabilities()
            .planes
            .iter()
            .map(|p| p.id.0)
            .collect();
        assert_eq!(planes, [u32::from(primary)], "the lease holds one plane");
        (lessor, engine)
    }
}

const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;

/// Size of the overlay and where it goes.
const OVERLAY: Size = Size::new(256, 256);
const AT: (u32, u32) = (100, 60);

fn output(engine: &Engine<DrmBackend>) -> (OutputId, Size) {
    let out = engine.capabilities().outputs[0];
    (out.id, out.size)
}

fn whole(size: Size) -> Rect {
    Rect::new(0, 0, size.width, size.height)
}

/// The base picture: a colour pattern, no pixel black or white, so that a
/// partial alpha over it rounds (`docs/vkms-one-plane-compose-source.md`
/// §3) and a wrong pixel changes the CRC.
fn base_picture(size: Size) -> Vec<u32> {
    let mut px = Vec::with_capacity((size.width * size.height) as usize);
    for y in 0..size.height {
        for x in 0..size.width {
            let r = 0x20 + (x * 3 % 0xC0);
            let g = 0x20 + (y * 5 % 0xC0);
            let b = 0x20 + ((x ^ y) % 0xC0);
            px.push(0xFF00_0000 | r << 16 | g << 8 | b);
        }
    }
    px
}

/// The overlay picture, premultiplied ARGB8888: the left 40 columns fully
/// transparent (colour 0, whole coverage runs to skip), the right 40
/// opaque, and partial alphas in between, every colour channel at most its
/// alpha.
fn overlay_picture() -> Vec<u32> {
    let mut px = Vec::with_capacity((OVERLAY.width * OVERLAY.height) as usize);
    for y in 0..OVERLAY.height {
        for x in 0..OVERLAY.width {
            let pixel = if x < 40 {
                0
            } else if x >= OVERLAY.width - 40 {
                0xFF00_0000 | (y & 0xFF) << 16 | 0x40 << 8 | 0xC0
            } else {
                let a = 1 + (x * 7 + y * 3) % 254;
                let r = a;
                let g = a * y / 255;
                let b = a / 2;
                a << 24 | r << 16 | g << 8 | b
            };
            px.push(pixel);
        }
    }
    px
}

/// The opaque overlay, XRGB8888: a pattern unlike the base's, with the
/// unused byte zero, which the composed frame must not depend on.
fn opaque_overlay_picture() -> Vec<u32> {
    let mut px = Vec::with_capacity((OVERLAY.width * OVERLAY.height) as usize);
    for y in 0..OVERLAY.height {
        for x in 0..OVERLAY.width {
            let r = x & 0xFF;
            let g = 0xFF - (y & 0xFF);
            let b = (x + y) & 0xFF;
            px.push(r << 16 | g << 8 | b);
        }
    }
    px
}

/// What the composed frame must show: the base with `overlay` blended at
/// [`AT`] in `mode` by `composition_blend::blend`.
fn flat_picture(size: Size, overlay: &[u32], mode: cb::SrcMode) -> Vec<u32> {
    let mut px = base_picture(size);
    let written = cb::blend(
        &mut cb::SurfaceMut {
            pixels: &mut px,
            width: size.width,
            height: size.height,
            stride: size.width,
        },
        AT,
        &cb::Surface {
            pixels: overlay,
            width: OVERLAY.width,
            height: OVERLAY.height,
            stride: OVERLAY.width,
        },
        cb::Rect {
            x: 0,
            y: 0,
            w: OVERLAY.width,
            h: OVERLAY.height,
        },
        &cb::Params {
            dst_format: cb::DstFormat::Xrgb8888,
            mode,
            plane_alpha: ALPHA_OPAQUE,
        },
        None,
    )
    .unwrap();
    assert_eq!(written, OVERLAY.width * OVERLAY.height);
    px
}

/// Creates a dumb buffer, copies `picture` into it, registers it with
/// `flags` and marks it ready. Returns its pitch in bytes.
fn buffer(
    engine: &mut Engine<DrmBackend>,
    id: BufferId,
    size: Size,
    format: PixelFormat,
    flags: BufferFlags,
    picture: &[u32],
) -> u32 {
    let info = BufferInfo {
        size,
        format,
        modifier: Modifier::LINEAR,
    };
    engine.backend_mut().create_dumb_buffer(id, info).unwrap();
    engine.register_buffer_with_flags(id, info, flags).unwrap();
    let pitch = engine
        .backend_mut()
        .draw_dumb_buffer(id, |bytes, pitch| {
            for y in 0..size.height as usize {
                for x in 0..size.width as usize {
                    let at = y * pitch + x * 4;
                    let pixel = picture[y * size.width as usize + x];
                    bytes[at..at + 4].copy_from_slice(&pixel.to_le_bytes());
                }
            }
            pitch
        })
        .unwrap();
    engine.finish_write(id).unwrap();
    pitch as u32
}

/// Collects events until `submission` is presented.
fn wait_presented(engine: &mut Engine<DrmBackend>, submission: SubmissionId) -> Vec<DisplayEvent> {
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut events = Vec::new();
    let mut seen = false;
    loop {
        while let Some(event) = engine.poll_event().unwrap() {
            seen |=
                matches!(event, DisplayEvent::Presented { submission: s, .. } if s == submission);
            events.push(event);
        }
        if seen {
            return events;
        }
        assert!(Instant::now() < deadline, "no page flip for {submission:?}");
        engine
            .backend()
            .wait_for_events(Some(Duration::from_millis(100)))
            .unwrap();
    }
}

fn show(engine: &mut Engine<DrmBackend>, out: OutputId, buffer: BufferId, size: Size) {
    let layers = [Layer::new(buffer, whole(size), whole(size), 0)];
    let submission = engine
        .present(&Frame {
            output: out,
            layers: &layers,
        })
        .unwrap();
    wait_presented(engine, submission);
}

/// How the test binds the two buffers to the blender.
#[derive(Clone, Copy, Debug)]
enum Binding {
    /// `DrmBlender::bind_dumb`: `map_dumb_buffer` per blend.
    Dumb,
    /// The dumb buffers exported as DMA-BUFs and bound with
    /// `DrmBlender::bind_dmabuf`: `DmaBufMapping` with `DMA_BUF_IOCTL_SYNC`.
    DmaBuf,
}

/// How the blender is set to write the overlay.
#[derive(Clone, Copy, Debug)]
enum Mode {
    InPlace,
    Direct,
    ShadowS1,
    ShadowS3,
}

impl Mode {
    /// The name in the COMPOSE lines, which is also what
    /// `DrmBlender::last_paths` must show.
    fn name(self) -> &'static str {
        match self {
            Mode::InPlace => "in-place",
            Mode::Direct => "direct",
            Mode::ShadowS1 => "shadow-s1",
            Mode::ShadowS3 => "shadow-s3",
        }
    }

    fn strategy(self) -> BlendStrategy {
        // Just what the overlay needs, so that it cannot grow unnoticed.
        let capacity = (OVERLAY.width * OVERLAY.height) as usize;
        let shadow = |source| BlendStrategy::Shadow { source, capacity };
        match self {
            Mode::InPlace => BlendStrategy::InPlace,
            Mode::Direct => BlendStrategy::Direct,
            Mode::ShadowS1 => shadow(ShadowSource::Mapped),
            Mode::ShadowS3 => shadow(ShadowSource::Copied),
        }
    }

    /// The overlay's format, blend mode and picture, and the source mode of
    /// the flat picture. The direct path only differs from in place for an
    /// opaque overlay, the shadow only for one that reads the destination.
    fn overlay(self) -> (PixelFormat, BlendMode, Vec<u32>, cb::SrcMode) {
        match self {
            Mode::Direct => (
                XRGB,
                BlendMode::Opaque,
                opaque_overlay_picture(),
                cb::SrcMode::Opaque,
            ),
            Mode::InPlace | Mode::ShadowS1 | Mode::ShadowS3 => (
                ARGB,
                BlendMode::Premultiplied,
                overlay_picture(),
                cb::SrcMode::Premultiplied,
            ),
        }
    }
}

const BASE: BufferId = BufferId(1);
const TOP: BufferId = BufferId(2);
const FLAT: BufferId = BufferId(3);
const PLAIN: BufferId = BufferId(4);

fn composed_frame_equals_flat_picture(mode: Mode, binding: Binding) {
    let (top_format, top_blend, top_picture, src_mode) = mode.overlay();
    let name = mode.name();
    let vkms = vkms();
    let (_lessor, mut engine) = vkms.one_plane_engine();
    let (out, size) = output(&engine);
    assert!(
        size.width >= AT.0 + OVERLAY.width && size.height >= AT.1 + OVERLAY.height,
        "mode {size:?} too small for the overlay"
    );

    let base_pitch = buffer(
        &mut engine,
        BASE,
        size,
        XRGB,
        BufferFlags::ENGINE_WRITABLE,
        &base_picture(size),
    );
    let top_pitch = buffer(
        &mut engine,
        TOP,
        OVERLAY,
        top_format,
        BufferFlags::NONE,
        &top_picture,
    );
    buffer(
        &mut engine,
        FLAT,
        size,
        XRGB,
        BufferFlags::NONE,
        &flat_picture(size, &top_picture, src_mode),
    );
    buffer(
        &mut engine,
        PLAIN,
        size,
        XRGB,
        BufferFlags::NONE,
        &base_picture(size),
    );

    let mut blender = DrmBlender::new();
    blender.set_strategy(mode.strategy()).unwrap();
    let mut exported = Vec::new();
    for (id, size, format, pitch) in [
        (BASE, size, XRGB, base_pitch),
        (TOP, OVERLAY, top_format, top_pitch),
    ] {
        match binding {
            Binding::Dumb => blender.bind_dumb(engine.backend(), id).unwrap(),
            Binding::DmaBuf => {
                let fd = engine.backend().export_dmabuf(id).unwrap();
                let layout = BufferLayout {
                    width: size.width,
                    height: size.height,
                    pitch,
                    offset: 0,
                    format,
                };
                blender.bind_dmabuf(id, fd.as_fd(), layout).unwrap();
                exported.push(fd);
            }
        }
    }

    let mut top = Layer::new(
        TOP,
        whole(OVERLAY),
        Rect::new(AT.0 as i32, AT.1 as i32, OVERLAY.width, OVERLAY.height),
        1,
    );
    top.blend = top_blend;
    let layers = [Layer::new(BASE, whole(size), whole(size), 0), top];
    let frame = Frame {
        output: out,
        layers: &layers,
    };
    // With one plane the overlay can only be blended.
    let plan = engine
        .validate_with(&frame, LayerMask::EMPTY.with(1))
        .expect("a one-plane plan with a composition");
    assert_eq!(plan.assignments().len(), 1);
    assert_eq!(plan.assignments()[0].layer, 0);
    let composition = plan.composition().expect("a composition");
    assert_eq!(composition.destination_layer(), 0);
    assert!(composition.blends(1));
    // Without the mask the frame does not fit.
    assert!(engine.validate(&frame).is_err());

    let submission = engine
        .commit_with_blender(&frame, &plan, Some(&mut blender))
        .unwrap();
    assert_eq!(engine.buffer_blended(BASE), Some(true));
    // A fallback (to in place, say) would pass the CRC check: refuse it.
    assert_eq!(blender.last_paths().to_string(), name);
    let events = wait_presented(&mut engine, submission);
    // The overlay is free as soon as the blend returns, before the latch.
    let released = events
        .iter()
        .position(|e| *e == DisplayEvent::Released { buffer: TOP })
        .expect("overlay released");
    let presented = events
        .iter()
        .position(
            |e| matches!(e, DisplayEvent::Presented { submission: s, .. } if *s == submission),
        )
        .unwrap();
    assert!(released < presented, "{events:?}");
    let composed = vkms.crc();
    println!("COMPOSE {name} {binding:?}: composed crc {composed}");

    show(&mut engine, out, FLAT, size);
    let flat = vkms.crc();
    println!("COMPOSE {name} {binding:?}: flat crc {flat}");
    assert_eq!(
        composed, flat,
        "composed frame differs from the flat picture"
    );

    // The CRC sees the overlay: the base alone differs.
    show(&mut engine, out, PLAIN, size);
    let plain = vkms.crc();
    println!("COMPOSE {name} {binding:?}: base-only crc {plain}");
    assert_ne!(plain, composed);

    for id in [BASE, TOP] {
        assert!(blender.unbind(id));
    }
    println!("COMPOSE {name} {binding:?}: PASS (vkms, not a hardware result)");
}

#[test]
#[ignore = "needs root and vkms"]
fn composed_frame_over_dumb_mappings_equals_flat_picture() {
    composed_frame_equals_flat_picture(Mode::InPlace, Binding::Dumb);
}

#[test]
#[ignore = "needs root and vkms"]
fn composed_frame_over_dma_buf_mappings_equals_flat_picture() {
    composed_frame_equals_flat_picture(Mode::InPlace, Binding::DmaBuf);
}

#[test]
#[ignore = "needs root and vkms"]
fn direct_composed_frame_over_dumb_mappings_equals_flat_picture() {
    composed_frame_equals_flat_picture(Mode::Direct, Binding::Dumb);
}

#[test]
#[ignore = "needs root and vkms"]
fn direct_composed_frame_over_dma_buf_mappings_equals_flat_picture() {
    composed_frame_equals_flat_picture(Mode::Direct, Binding::DmaBuf);
}

#[test]
#[ignore = "needs root and vkms"]
fn shadow_s1_composed_frame_over_dumb_mappings_equals_flat_picture() {
    composed_frame_equals_flat_picture(Mode::ShadowS1, Binding::Dumb);
}

#[test]
#[ignore = "needs root and vkms"]
fn shadow_s1_composed_frame_over_dma_buf_mappings_equals_flat_picture() {
    composed_frame_equals_flat_picture(Mode::ShadowS1, Binding::DmaBuf);
}

#[test]
#[ignore = "needs root and vkms"]
fn shadow_s3_composed_frame_over_dumb_mappings_equals_flat_picture() {
    composed_frame_equals_flat_picture(Mode::ShadowS3, Binding::Dumb);
}

#[test]
#[ignore = "needs root and vkms"]
fn shadow_s3_composed_frame_over_dma_buf_mappings_equals_flat_picture() {
    composed_frame_equals_flat_picture(Mode::ShadowS3, Binding::DmaBuf);
}

/// Host check of the pictures, so that a mistake in them shows without
/// the VM: the overlay is valid premultiplied ARGB, covers both
/// transparent and opaque runs, and changes the base where it is not
/// transparent.
#[test]
fn pictures_are_premultiplied_and_the_overlay_shows() {
    let overlay = overlay_picture();
    for &p in &overlay {
        let a = p >> 24;
        for shift in [0, 8, 16] {
            assert!((p >> shift) & 0xFF <= a, "{p:#010x} is not premultiplied");
        }
    }
    assert!(overlay.iter().any(|p| p >> 24 == 0));
    assert!(overlay.iter().any(|p| p >> 24 == 0xFF));
    assert!(overlay.iter().any(|p| (1..0xFF).contains(&(p >> 24))));
    let size = Size::new(640, 480);
    let base = base_picture(size);
    let flat = flat_picture(size, &overlay, cb::SrcMode::Premultiplied);
    assert_ne!(base, flat);
    let row = (AT.1 + 10) as usize * size.width as usize;
    let x = AT.0 as usize;
    // Transparent columns keep the base, opaque ones show the overlay.
    assert_eq!(flat[row + x + 5], base[row + x + 5]);
    let right = x + OVERLAY.width as usize - 5;
    assert_eq!(
        flat[row + right],
        overlay[10 * OVERLAY.width as usize + OVERLAY.width as usize - 5]
    );
}

/// Host check of the opaque overlay of the direct mode: it replaces the
/// base in its rectangle, whatever its unused byte holds, and nowhere else.
#[test]
fn opaque_overlay_replaces_the_base_in_its_rectangle() {
    let overlay = opaque_overlay_picture();
    assert!(overlay.iter().all(|p| p >> 24 == 0));
    let size = Size::new(640, 480);
    let base = base_picture(size);
    let flat = flat_picture(size, &overlay, cb::SrcMode::Opaque);
    for y in 0..size.height {
        for x in 0..size.width {
            let at = (y * size.width + x) as usize;
            let inside = (AT.0..AT.0 + OVERLAY.width).contains(&x)
                && (AT.1..AT.1 + OVERLAY.height).contains(&y);
            if inside {
                let from = ((y - AT.1) * OVERLAY.width + x - AT.0) as usize;
                assert_eq!(flat[at], overlay[from] | 0xFF00_0000, "({x}, {y})");
            } else {
                assert_eq!(flat[at], base[at], "({x}, {y})");
            }
        }
    }
    // It is not the translucent frame, so the two CRC checks are distinct.
    assert_ne!(
        flat,
        flat_picture(size, &overlay_picture(), cb::SrcMode::Premultiplied)
    );
}
