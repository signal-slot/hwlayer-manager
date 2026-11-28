//! Two commits in flight on one output: which submission does the
//! backend credit with the page flip events?
//!
//! `Engine` refuses a second commit while one is pending unless the backend
//! says `replace_pending` (the DRM backend does not), so this test drives
//! `DrmBackend::commit` directly for the second commit. Two outcomes are
//! possible on a real driver, and the test reports which one it saw:
//!
//! * (b) the kernel refuses the second nonblocking commit with `EBUSY`;
//!   the backend returns `BackendError::Busy`. Case (c) cannot be expressed.
//! * (c) the kernel accepts both and sends two page flip events. The
//!   backend keeps one pending slot, so the first flip is credited to the
//!   second submission and the second flip is dropped.
//!
//! Ignored by default; it needs root and a `vkms` device that nothing else
//! drives. Run it in the throwaway VM (see `scripts/vkms-vm-test.sh`).
//! vkms is a virtual device: this says nothing about any SoC.

use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use composition_core::{
    BackendError, BackendEvent, BufferId, BufferInfo, DisplayBackend, DisplayEvent, Engine, Frame,
    Layer, Modifier, OutputId, PixelFormat, Rect, Size, SubmissionId,
};
use composition_drm::{DrmBackend, DrmOptions};

static DEVICE: Mutex<()> = Mutex::new(());

struct Vkms {
    _guard: MutexGuard<'static, ()>,
    path: String,
}

fn vkms() -> Vkms {
    let guard = DEVICE.lock().unwrap_or_else(|e| e.into_inner());
    for index in 0..16 {
        let path = format!("/dev/dri/card{index}");
        // Decide from sysfs, without opening anything that is not vkms.
        let is_vkms = std::fs::read_link(format!("/sys/class/drm/card{index}/device/driver"))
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
    panic!("no vkms device; run this test with a copy of scripts/vkms-vm-test.sh");
}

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

fn layer(buffer: BufferId, size: Size) -> Layer {
    let whole = Rect::new(0, 0, size.width, size.height);
    Layer::new(buffer, whole, whole, 0)
}

/// Latches the backend reports until it has been quiet for `quiet`.
fn latches_until_quiet(backend: &mut DrmBackend, quiet: Duration) -> Vec<SubmissionId> {
    let mut seen = Vec::new();
    let mut last = Instant::now();
    let deadline = Instant::now() + Duration::from_secs(3);
    while last.elapsed() < quiet && Instant::now() < deadline {
        while let Some(event) = backend.poll_event() {
            if let BackendEvent::Latched { submission, .. } = event {
                seen.push(submission);
                last = Instant::now();
            }
        }
        backend
            .wait_for_events(Some(Duration::from_millis(50)))
            .unwrap();
    }
    seen
}

#[test]
#[ignore = "needs root and vkms"]
fn two_commits_before_the_first_flip() {
    let vkms = vkms();
    let backend = DrmBackend::open(&vkms.path, DrmOptions::default()).expect("open vkms");
    assert_eq!(backend.driver_name().unwrap(), "vkms");
    let mut engine = Engine::new(backend);
    let out: OutputId = engine.capabilities().outputs[0].id;
    let size = engine.capabilities().outputs[0].size;
    let a = solid(&mut engine, 1, size, 0xFF00_8000);
    let b = solid(&mut engine, 2, size, 0xFF80_0000);
    let c = solid(&mut engine, 3, size, 0xFF00_0080);

    // The first frame sets the mode (blocking); wait until it is on screen.
    let layers_a = [layer(a, size)];
    let frame_a = Frame {
        output: out,
        layers: &layers_a,
    };
    let first = engine.present(&frame_a).expect("present the first frame");
    let deadline = Instant::now() + Duration::from_secs(2);
    'shown: loop {
        while let Some(event) = engine.poll_event().unwrap() {
            if matches!(event, DisplayEvent::Presented { submission, .. } if submission == first) {
                break 'shown;
            }
        }
        assert!(
            Instant::now() < deadline,
            "no page flip for the first frame"
        );
        engine
            .backend()
            .wait_for_events(Some(Duration::from_millis(100)))
            .unwrap();
    }

    // Commit B through the engine, then C straight to the backend before
    // B's flip event could have been read.
    let layers_b = [layer(b, size)];
    let frame_b = Frame {
        output: out,
        layers: &layers_b,
    };
    let plan_b = engine
        .validate(&frame_b)
        .expect("TEST_ONLY check of frame B");
    let layers_c = [layer(c, size)];
    let frame_c = Frame {
        output: out,
        layers: &layers_c,
    };
    let plan_c = engine
        .validate(&frame_c)
        .expect("TEST_ONLY check of frame C");
    let sub_b = engine.commit(&frame_b, &plan_b).expect("commit B");
    let sub_c = SubmissionId(sub_b.0 + 1);
    match engine.backend_mut().commit(sub_c, &frame_c, &plan_c) {
        Err(BackendError::Busy) => {
            println!(
                "VERDICT latch_two_events: (c) not applicable: vkms refused the second \
                 commit with EBUSY (case (b)); (c) cannot be expressed on vkms"
            );
            // B still latches once, as itself.
            let seen = latches_until_quiet(engine.backend_mut(), Duration::from_millis(300));
            assert_eq!(seen, vec![sub_b]);
        }
        Ok(()) => {
            let seen = latches_until_quiet(engine.backend_mut(), Duration::from_millis(300));
            println!(
                "VERDICT latch_two_events: (c) vkms accepted both commits; Latched reported \
                 for {seen:?} (B = {sub_b:?}, C = {sub_c:?})"
            );
            // FINDING (read from source; NOT observed on vkms, which takes
            // the EBUSY branch above, observed 2026-11-29 in the VM): one
            // pending slot. The first flip is credited to C, B's own flip
            // finds the slot empty and is dropped, so B is never reported.
            // A driver that accepts both commits would exercise this.
            assert_eq!(seen, vec![sub_c]);
        }
        Err(other) => panic!("second commit failed with {other:?}"),
    }
}
