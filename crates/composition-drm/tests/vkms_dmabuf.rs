//! The CPU blend with imported DMA-BUFs, against the kernel's drivers.
//!
//! The buffers come from `vgem`, another driver than the display's, as those
//! of a GPU or a camera would, and `vgem` can also leave work on a buffer
//! unfinished (an implicit fence). The pixels are read back from the memory;
//! that a blended buffer is shown is the subject of `tests/vkms.rs` and of
//! the example `blend_bench`, which `scripts/vkms-vm-test.sh` also runs with
//! `--dmabuf`.
//!
//! Like `tests/vkms.rs` this needs root and is ignored by default:
//!
//! ```sh
//! scripts/vkms-vm-test.sh
//! ```
//!
//! Do not load the modules on a desktop machine. All of this is software.

use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use composition_core::{
    BlendError, BlendMode, BlendOp, BufferId, BufferInfo, DisplayBackend, Modifier, PixelFormat,
    Rect, Size, ALPHA_OPAQUE,
};
use composition_dmabuf::Mapping;
use composition_drm::{DmabufPlane, DrmBackend, DrmOptions};
use composition_fd::vgem::{find_card_node, Bo, Vgem, DEV_DRI, SYS_CLASS_DRM};
use drm::buffer::{Buffer, DrmFourcc};
use drm::control::Device as _;

const TARGET: BufferId = BufferId(1);
const SOURCE: BufferId = BufferId(2);
const TARGET_SIZE: Size = Size::new(256, 128);
const SOURCE_SIZE: Size = Size::new(128, 64);
/// Rows of both buffers are longer than their pixels.
const PITCH: u32 = 256 * 4 + 64;
/// The source starts inside its memory.
const OFFSET: u32 = 4096 + 32;

const RED: u32 = 0xFFFF_0000;
const GLASS: u32 = 0x8000_8000;
/// `GLASS` over `RED`.
const BLENDED: u32 = 0xFF7F_8000;
const ETIMEDOUT: i32 = 110;

/// The tests share the devices.
static DEVICE: Mutex<()> = Mutex::new(());

struct Setup {
    backend: DrmBackend,
    vgem: Vgem,
    _guard: MutexGuard<'static, ()>,
}

fn vkms_node() -> String {
    (0..16)
        .find(|index| {
            std::fs::canonicalize(format!("/sys/class/drm/card{index}/device"))
                .is_ok_and(|p| p.ends_with("vkms"))
        })
        .map(|index| format!("/dev/dri/card{index}"))
        .expect("no vkms device; run these tests with scripts/vkms-vm-test.sh")
}

fn setup() -> Setup {
    let guard = DEVICE.lock().unwrap_or_else(|e| e.into_inner());
    let backend = DrmBackend::open(vkms_node(), DrmOptions::default()).unwrap();
    assert_eq!(backend.driver_name().unwrap(), "vkms");
    let vgem = find_card_node(Path::new(SYS_CLASS_DRM), Path::new(DEV_DRI))
        .unwrap()
        .expect("no vgem device; run these tests with scripts/vkms-vm-test.sh");
    Setup {
        backend,
        vgem: Vgem::open(&vgem).unwrap(),
        _guard: guard,
    }
}

/// A buffer of `vgem`, with the producer's own mapping of it.
struct Foreign {
    bo: Bo,
    dmabuf: OwnedFd,
    mapping: Mapping,
    offset: usize,
}

impl Foreign {
    fn new(vgem: &Vgem, rows: u32, offset: u32) -> Self {
        let bytes = offset + rows * PITCH;
        let bo = vgem.create_dumb(1024, bytes.div_ceil(4096), 32).unwrap();
        let dmabuf = bo.export_dmabuf().unwrap();
        let mapping = Mapping::new(dmabuf.as_fd()).unwrap();
        assert!(mapping.writable() && mapping.len() >= bytes as usize);
        Self {
            bo,
            dmabuf,
            mapping,
            offset: offset as usize,
        }
    }

    fn fill(&mut self, rect: Rect, colour: u32) {
        let row = colour.to_le_bytes().repeat(rect.width as usize);
        let mut access = self.mapping.write(Duration::ZERO).unwrap();
        for y in 0..rect.height as usize {
            let at = (rect.y as usize + y) * PITCH as usize + rect.x as usize * 4;
            access.copy_in(self.offset + at, &row);
        }
        access.finish().unwrap();
    }

    /// Every pixel, without the ends of the rows.
    fn pixels(&self, size: Size) -> Vec<u32> {
        let access = self.mapping.read(Duration::ZERO).unwrap();
        let mut row = vec![0; size.width as usize * 4];
        let mut pixels = Vec::new();
        for y in 0..size.height as usize {
            access.copy_out(self.offset + y * PITCH as usize, &mut row);
            pixels.extend(
                row.chunks_exact(4)
                    .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
            );
        }
        access.finish().unwrap();
        pixels
    }
}

fn whole(size: Size) -> Rect {
    Rect::new(0, 0, size.width, size.height)
}

fn import(
    backend: &mut DrmBackend,
    id: BufferId,
    size: Size,
    format: PixelFormat,
    (fd, offset, pitch): (BorrowedFd<'_>, u32, u32),
) {
    let info = BufferInfo {
        size,
        format,
        modifier: Modifier::LINEAR,
    };
    backend
        .import_dmabuf(id, info, &[DmabufPlane { fd, offset, pitch }])
        .unwrap();
}

/// A red target, and a transparent source with a glass square at its origin.
fn pair(setup: &mut Setup) -> (Foreign, Foreign) {
    let mut target = Foreign::new(&setup.vgem, TARGET_SIZE.height, 0);
    target.fill(whole(TARGET_SIZE), RED);
    let mut source = Foreign::new(&setup.vgem, SOURCE_SIZE.height, OFFSET);
    source.fill(whole(SOURCE_SIZE), 0);
    source.fill(Rect::new(0, 0, 32, 32), GLASS);
    import(
        &mut setup.backend,
        TARGET,
        TARGET_SIZE,
        PixelFormat::XRGB8888,
        (target.dmabuf.as_fd(), 0, PITCH),
    );
    import(
        &mut setup.backend,
        SOURCE,
        SOURCE_SIZE,
        PixelFormat::ARGB8888,
        (source.dmabuf.as_fd(), OFFSET, PITCH),
    );
    (target, source)
}

/// All of the source at 100, 50 of the target.
fn op() -> BlendOp {
    BlendOp {
        source: SOURCE,
        source_rect: whole(SOURCE_SIZE),
        target_rect: Rect::new(100, 50, SOURCE_SIZE.width, SOURCE_SIZE.height),
        alpha: ALPHA_OPAQUE,
        blend: BlendMode::Premultiplied,
    }
}

/// What the target holds where `glass`, rectangles of the source, was
/// blended into it by [`op`].
fn expected(glass: &[Rect]) -> Vec<u32> {
    let at = op().target_rect;
    let mut pixels = Vec::new();
    for y in 0..TARGET_SIZE.height as i32 {
        for x in 0..TARGET_SIZE.width as i32 {
            let inside = glass.iter().any(|r| {
                let (x, y) = (x - at.x - r.x, y - at.y - r.y);
                x >= 0 && y >= 0 && x < r.width as i32 && y < r.height as i32
            });
            pixels.push(if inside { BLENDED } else { RED });
        }
    }
    pixels
}

#[test]
#[ignore = "needs root, vkms and vgem"]
fn buffers_of_another_driver_are_blended() {
    let mut setup = setup();
    let (target, _source) = pair(&mut setup);
    assert!(setup.backend.can_blend(TARGET, &op()));
    setup.backend.blend(TARGET, &op()).unwrap();
    let glass = [Rect::new(0, 0, 32, 32)];
    assert_eq!(target.pixels(TARGET_SIZE), expected(&glass));
}

#[test]
#[ignore = "needs root, vkms and vgem"]
fn a_redrawn_source_is_seen_whether_it_is_reported_or_not() {
    let mut setup = setup();
    let (mut target, mut source) = pair(&mut setup);
    let mut glass = vec![Rect::new(0, 0, 32, 32)];
    setup.backend.blend(TARGET, &op()).unwrap();

    // Not reported: all of the source is searched again.
    let mut redraw = |part: Rect, target: &mut Foreign| {
        source.fill(part, GLASS);
        target.fill(whole(TARGET_SIZE), RED);
        glass.push(part);
        expected(&glass)
    };
    let picture = redraw(Rect::new(70, 5, 40, 10), &mut target);
    setup.backend.blend(TARGET, &op()).unwrap();
    assert_eq!(target.pixels(TARGET_SIZE), picture);

    // Reported.
    let part = Rect::new(40, 40, 50, 20);
    let picture = redraw(part, &mut target);
    setup.backend.report_damage(SOURCE, &[part]).unwrap();
    setup.backend.blend(TARGET, &op()).unwrap();
    assert_eq!(target.pixels(TARGET_SIZE), picture);

    // A report covers one blend only: this change is not reported.
    let picture = redraw(Rect::new(96, 40, 32, 24), &mut target);
    setup.backend.blend(TARGET, &op()).unwrap();
    assert_eq!(target.pixels(TARGET_SIZE), picture);
}

#[test]
#[ignore = "needs root, vkms and vgem"]
fn only_the_reported_parts_are_searched() {
    let mut setup = setup();
    let (mut target, mut source) = pair(&mut setup);
    setup.backend.blend(TARGET, &op()).unwrap();
    // A wrong claim shows what is skipped: the new glass is not found.
    source.fill(Rect::new(64, 32, 32, 32), GLASS);
    target.fill(whole(TARGET_SIZE), RED);
    setup.backend.report_damage(SOURCE, &[]).unwrap();
    setup.backend.blend(TARGET, &op()).unwrap();
    let glass = [Rect::new(0, 0, 32, 32)];
    assert_eq!(target.pixels(TARGET_SIZE), expected(&glass));
}

#[test]
#[ignore = "needs root, vkms and vgem"]
fn a_blend_waits_for_the_devices_but_not_for_ever() {
    let mut setup = setup();
    let (target, source) = pair(&mut setup);
    let glass = [Rect::new(0, 0, 32, 32)];
    // Someone still writes to the source; someone still reads the target.
    for (buffer, write) in [(&source, true), (&target, false)] {
        let fence = setup.vgem.attach_fence(&buffer.bo, write).unwrap();
        let start = Instant::now();
        let refused = setup.backend.blend(TARGET, &op());
        let waited = start.elapsed();
        setup.vgem.signal(fence).unwrap();
        assert_eq!(refused, Err(BlendError::Platform(ETIMEDOUT)));
        assert!(
            waited >= Duration::from_millis(100) && waited < Duration::from_secs(2),
            "waited {waited:?}"
        );
        assert_eq!(target.pixels(TARGET_SIZE), expected(&[]));
    }

    // Finished while the blend waits.
    let fence = setup.vgem.attach_fence(&source.bo, true).unwrap();
    let vgem = setup.vgem.clone();
    let producer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(30));
        vgem.signal(fence).unwrap();
    });
    let start = Instant::now();
    setup.backend.blend(TARGET, &op()).unwrap();
    assert!(start.elapsed() >= Duration::from_millis(25));
    producer.join().unwrap();
    assert_eq!(target.pixels(TARGET_SIZE), expected(&glass));
}

/// A device that only makes buffers.
struct Card(std::fs::File);

impl AsFd for Card {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

impl drm::Device for Card {}
impl drm::control::Device for Card {}

#[test]
#[ignore = "needs root, vkms and vgem"]
fn a_buffer_open_for_reading_only_is_a_source_but_no_target() {
    let mut setup = setup();
    let (_target, _source) = pair(&mut setup);
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(vkms_node())
        .unwrap();
    let card = Card(file);
    let dumb = card
        .create_dumb_buffer((128, 64), DrmFourcc::Xrgb8888, 32)
        .unwrap();
    /// `DRM_CLOEXEC` without `DRM_RDWR`.
    const FLAGS: u32 = 0o2_000_000;
    let fd = card.buffer_to_prime_fd(dumb.handle(), FLAGS).unwrap();
    let id = BufferId(3);
    import(
        &mut setup.backend,
        id,
        SOURCE_SIZE,
        PixelFormat::XRGB8888,
        (fd.as_fd(), 0, dumb.pitch()),
    );
    let from_it = BlendOp { source: id, ..op() };
    assert!(setup.backend.can_blend(TARGET, &from_it));
    setup.backend.blend(TARGET, &from_it).unwrap();
    let into_it = BlendOp {
        target_rect: whole(SOURCE_SIZE),
        ..op()
    };
    assert!(!setup.backend.can_blend(id, &into_it));
    card.destroy_dumb_buffer(dumb).unwrap();
}

#[test]
#[ignore = "needs root, vkms and vgem"]
fn a_format_that_cannot_be_blended_is_imported_all_the_same() {
    let mut setup = setup();
    let (target, _source) = pair(&mut setup);
    let id = BufferId(3);
    import(
        &mut setup.backend,
        id,
        TARGET_SIZE,
        PixelFormat::RGB565,
        (target.dmabuf.as_fd(), 0, PITCH),
    );
    assert!(!setup.backend.can_blend(id, &op()));
    setup.backend.report_damage(id, &[]).unwrap();
    setup.backend.remove_buffer(id).unwrap();
    assert!(setup.backend.report_damage(id, &[]).is_err());
}

#[test]
#[ignore = "needs root, vkms and vgem"]
fn a_buffer_exported_and_imported_again_keeps_working() {
    let mut setup = setup();
    let backend = &mut setup.backend;
    let info = BufferInfo {
        size: SOURCE_SIZE,
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    };
    let (own, again) = (BufferId(1), BufferId(2));
    backend.create_dumb_buffer(own, info).unwrap();
    let fd = backend.export_dmabuf(own).unwrap();
    let pitch = backend.draw_dumb_buffer(own, |_, pitch| pitch).unwrap();
    let plane = (fd.as_fd(), 0, pitch as u32);
    import(backend, again, info.size, info.format, plane);
    // Needs the handle, which the import must not have closed.
    backend
        .draw_dumb_buffer(own, |pixels, _| pixels.fill(0x55))
        .unwrap();
    let mapping = Mapping::new(fd.as_fd()).unwrap();
    let mut byte = [0];
    let access = mapping.read(Duration::ZERO).unwrap();
    access.copy_out(0, &mut byte);
    access.finish().unwrap();
    assert_eq!(byte, [0x55]);
    // Either can go first.
    backend.remove_buffer(own).unwrap();
    backend.remove_buffer(again).unwrap();
}
