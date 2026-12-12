//! `OUT_FENCE_PTR` against the kernel's virtual KMS driver.
//!
//! Like `tests/vkms_fence.rs`, this needs root and a `vkms` device that
//! nothing else drives, so it is ignored by default and runs inside a
//! throwaway VM:
//!
//! ```sh
//! scripts/vkms-vm-test.sh
//! ```
//!
//! That script builds this binary, copies it into the VM and runs its ignored
//! tests after those of `vkms` and `vkms_fence`. Do not load vkms on a desktop
//! machine. vkms is virtual: a pass says nothing about
//! any SoC's fence handling or timing.

use std::os::fd::AsFd;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use composition_core::{
    BufferId, BufferInfo, DisplayEvent, Engine, Frame, Layer, Modifier, OutputId, PixelFormat,
    Rect, Size, SubmissionId,
};
use composition_drm::{DrmBackend, DrmOptions};
use rustix::event::{poll, PollFd, PollFlags, Timespec};

/// The tests share one device and one DRM master role.
static DEVICE: Mutex<()> = Mutex::new(());

struct Vkms {
    _guard: MutexGuard<'static, ()>,
    path: String,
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
            };
        }
    }
    panic!("no vkms device; run these tests with scripts/vkms-vm-test.sh");
}

impl Vkms {
    fn engine(&self) -> Engine<DrmBackend> {
        let backend = DrmBackend::open(&self.path, DrmOptions::default()).expect("open vkms");
        assert_eq!(backend.driver_name().unwrap(), "vkms");
        Engine::new(backend)
    }
}

fn output(engine: &Engine<DrmBackend>) -> (OutputId, Size) {
    let out = engine.capabilities().outputs[0];
    (out.id, out.size)
}

/// A full-output XRGB dumb buffer painted `colour` and marked ready.
fn solid(engine: &mut Engine<DrmBackend>, id: u32, size: Size, colour: u32) -> BufferId {
    let id = BufferId(id);
    let info = BufferInfo {
        size,
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    };
    engine.backend_mut().create_dumb_buffer(id, info).unwrap();
    engine.register_buffer(id, info).unwrap();
    engine
        .backend_mut()
        .draw_dumb_buffer(id, |pixels, _| {
            for px in pixels.chunks_exact_mut(4) {
                px.copy_from_slice(&colour.to_le_bytes());
            }
        })
        .unwrap();
    engine.finish_write(id).unwrap();
    id
}

fn background(buffer: BufferId, size: Size) -> Layer {
    let whole = Rect::new(0, 0, size.width, size.height);
    Layer::new(buffer, whole, whole, 0)
}

fn wait_presented(engine: &mut Engine<DrmBackend>, submission: SubmissionId) {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        while let Some(event) = engine.poll_event().unwrap() {
            if matches!(event, DisplayEvent::Presented { submission: s, .. } if s == submission) {
                return;
            }
        }
        assert!(Instant::now() < deadline, "no page flip for {submission:?}");
        engine
            .backend()
            .wait_for_events(Some(Duration::from_millis(100)))
            .unwrap();
    }
}

#[test]
#[ignore = "needs root and vkms"]
fn a_commit_with_an_out_fence_signals_after_the_flip() {
    let vkms = vkms();
    let mut engine = vkms.engine();
    let (out, size) = output(&engine);
    if !engine.backend().output_out_fence_supported(out) {
        println!("VERDICT vkms_outfence: SKIP CRTC lists no OUT_FENCE_PTR; nothing claimed");
        return;
    }
    engine.backend_mut().require_out_fence(out, true);
    let buffer = solid(&mut engine, 1, size, 0xFF20_4080);
    let layers = [background(buffer, size)];
    let submission = engine
        .present(&Frame {
            output: out,
            layers: &layers,
        })
        .unwrap();
    // The first commit on an output is a blocking modeset: its page-flip
    // event was already dispatched inside `present`. The backend keeps the
    // out-fence across the latch, until the next commit or this take.
    let fence = engine
        .backend_mut()
        .take_out_fence(out)
        .expect("out-fence requested and kept after an accepted commit");
    wait_presented(&mut engine, submission);

    // The flip has been seen, so the fence has signalled or is about to.
    let fd = fence.as_fd();
    let mut fds = [PollFd::new(&fd, PollFlags::IN)];
    let timeout = Timespec {
        tv_sec: 2,
        tv_nsec: 0,
    };
    let ready = poll(&mut fds, Some(&timeout)).unwrap();
    assert_eq!(ready, 1, "out-fence did not signal within 2 s of the flip");
    assert!(fds[0].revents().contains(PollFlags::IN));
    println!("VERDICT vkms_outfence: PASS (out-fence signalled after the flip)");
}

/// Whether `fd` becomes readable (a `sync_file` has signalled) within 2 s.
fn signals(fd: std::os::fd::BorrowedFd<'_>) -> bool {
    let mut fds = [PollFd::new(&fd, PollFlags::IN)];
    let timeout = Timespec {
        tv_sec: 2,
        tv_nsec: 0,
    };
    poll(&mut fds, Some(&timeout)).unwrap() == 1 && fds[0].revents().contains(PollFlags::IN)
}

/// The release fence of a replaced buffer is handed out at the replacing
/// commit, signals with that commit's flip, is handed out once, and 100
/// rotations leave no descriptor behind (`releasefence`).
#[test]
#[ignore = "needs root and vkms"]
fn a_replaced_buffer_gets_a_release_fence_that_signals_with_the_flip() {
    let vkms = vkms();
    let mut engine = vkms.engine();
    let (out, size) = output(&engine);
    if !engine.backend().output_out_fence_supported(out) {
        println!("VERDICT vkms_release_fence: SKIP CRTC lists no OUT_FENCE_PTR; nothing claimed");
        return;
    }
    let a = solid(&mut engine, 1, size, 0xFF80_2020);
    let b = solid(&mut engine, 2, size, 0xFF20_8020);
    let first = [background(a, size)];
    let s = engine
        .present(&Frame {
            output: out,
            layers: &first,
        })
        .unwrap();
    wait_presented(&mut engine, s);
    assert!(engine
        .backend_mut()
        .take_release_fence(a)
        .unwrap()
        .is_none());

    let second = [background(b, size)];
    let s = engine
        .present(&Frame {
            output: out,
            layers: &second,
        })
        .unwrap();
    // At the replacing commit, before the Released event.
    let fence = engine
        .backend_mut()
        .take_release_fence(a)
        .unwrap()
        .expect("A's release fence at the commit that replaced it");
    assert!(engine
        .backend_mut()
        .take_release_fence(a)
        .unwrap()
        .is_none());
    wait_presented(&mut engine, s);
    assert!(signals(fence.as_fd()), "release fence did not signal");
    drop(fence);

    // Rotate; take every other release fence, leave the rest to be closed.
    let count = || {
        std::fs::read_dir("/proc/self/fd")
            .map(|d| d.count())
            .unwrap_or(0)
    };
    let before = count();
    let mut shown = b;
    for n in 0..100 {
        let next = if shown == a { b } else { a };
        let layers = [background(next, size)];
        let s = engine
            .present(&Frame {
                output: out,
                layers: &layers,
            })
            .unwrap();
        if n % 2 == 0 {
            let fence = engine.backend_mut().take_release_fence(shown).unwrap();
            assert!(fence.is_some(), "rotation {n}: no release fence");
        }
        wait_presented(&mut engine, s);
        shown = next;
    }
    let after = count();
    // At most the out-fence kept for the output, its duplicate for the
    // pending/last release, and one untaken release fence.
    assert!(
        after <= before + 2,
        "descriptors grew from {before} to {after} over 100 commits"
    );
    println!("VERDICT vkms_release_fence: PASS (release fence at the commit, signalled with the flip, fd count {before} -> {after})");
}
