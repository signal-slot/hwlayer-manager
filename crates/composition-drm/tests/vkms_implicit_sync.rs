//! Implicit dma-buf synchronisation against the kernel's virtual KMS driver.
//!
//! A dumb buffer is exported as a dma-buf (`DrmBackend::export_dmabuf`), an
//! unsignalled `sw_sync` fence is attached to it as a write fence
//! (`DMA_BUF_IOCTL_IMPORT_SYNC_FILE`), and the buffer is committed without
//! `IN_FENCE_FD`. The test then observes whether the flip is held until the
//! fence is signalled, and whether an explicit, signalled `IN_FENCE_FD`
//! overrides the implicit fence. When `sw_sync` (debugfs, `CONFIG_SW_SYNC`)
//! or the ioctl is missing it prints a `BLOCKED` line and passes, claiming
//! nothing.
//!
//! vkms may not hold a fence at all: `docs/fences/vkms-source.md` reads that
//! its own commit tail does not wait for fences. When the flip completes
//! while the fence is still unsignalled the test prints `NOT HELD` and
//! passes; that is an observation about vkms, not a failure.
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
//! tests after those of `vkms`, `vkms_fence` and `vkms_outfence`. Do not load vkms on a desktop
//! machine. vkms is virtual: a pass says nothing about
//! any SoC's fence handling or timing.

use std::os::fd::{AsFd, OwnedFd};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use composition_core::{
    BufferId, BufferInfo, DisplayEvent, Engine, Frame, Layer, Modifier, OutputId, PixelFormat,
    Rect, Size, SubmissionId,
};
use composition_drm::{DrmBackend, DrmOptions};
use composition_fd::dma_buf::{import_sync_file, SyncAccess};
use composition_fd::sw_sync::{Timeline, SW_SYNC_PATH};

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

/// Events drained so far, kept so a `Released` is not lost between waits.
#[derive(Default)]
struct Seen {
    presented: Vec<SubmissionId>,
    released: Vec<BufferId>,
}

/// Drains events for up to `timeout`; stops early once `submission` was
/// presented. Returns whether it was.
fn wait_for(
    engine: &mut Engine<DrmBackend>,
    seen: &mut Seen,
    submission: SubmissionId,
    timeout: Duration,
) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        while let Some(event) = engine.poll_event().unwrap() {
            match event {
                DisplayEvent::Presented { submission: s, .. } => seen.presented.push(s),
                DisplayEvent::Released { buffer } => seen.released.push(buffer),
                _ => {}
            }
        }
        if seen.presented.contains(&submission) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        engine
            .backend()
            .wait_for_events(Some(Duration::from_millis(50)))
            .unwrap();
    }
}

/// A timeline, or the reason there is none.
fn timeline() -> Result<Timeline, String> {
    Timeline::open(Path::new(SW_SYNC_PATH)).map_err(|e| format!("sw_sync {SW_SYNC_PATH}: {e}"))
}

/// Attaches an unsignalled write fence to `buffer`'s dma-buf.
fn hold(
    engine: &Engine<DrmBackend>,
    buffer: BufferId,
    tl: &Timeline,
    point: u32,
) -> Result<(), String> {
    let dmabuf = engine
        .backend()
        .export_dmabuf(buffer)
        .map_err(|e| format!("export_dmabuf: {e}"))?;
    let fence = tl
        .create_fence(point, "implicit")
        .map_err(|e| format!("create_fence: {e}"))?;
    import_sync_file(dmabuf.as_fd(), fence.as_fd(), SyncAccess::Write)
        .map_err(|e| format!("DMA_BUF_IOCTL_IMPORT_SYNC_FILE: {e}"))
}

#[test]
#[ignore = "needs root and vkms"]
fn a_write_fence_on_the_dmabuf_is_the_implicit_fence_of_the_flip() {
    let vkms = vkms();
    let mut engine = vkms.engine();
    let (out, size) = output(&engine);
    let tl = match timeline() {
        Ok(tl) => tl,
        Err(why) => {
            println!("VERDICT vkms_implicit_sync: BLOCKED no sync source ({why}); nothing claimed");
            return;
        }
    };
    let a = solid(&mut engine, 1, size, 0xFF20_4080);
    let b = solid(&mut engine, 2, size, 0xFF80_4020);
    let c = solid(&mut engine, 3, size, 0xFF40_8020);
    let mut seen = Seen::default();

    // The first commit is a blocking modeset; B and C carry no fence yet.
    let layers = [background(a, size)];
    let first = engine
        .present(&Frame {
            output: out,
            layers: &layers,
        })
        .unwrap();
    assert!(wait_for(
        &mut engine,
        &mut seen,
        first,
        Duration::from_secs(2)
    ));

    // Write fence on B at point 1; the timeline is at 0, so it is pending.
    if let Err(why) = hold(&engine, b, &tl, 1) {
        println!("VERDICT vkms_implicit_sync: BLOCKED {why}; nothing claimed");
        return;
    }
    let tl = Arc::new(tl);
    let signalled = Arc::new(AtomicBool::new(false));
    // A watchdog: if the commit itself blocks on the fence, it is signalled
    // after 3 s so the test cannot hang.
    let watchdog = {
        let (tl, signalled) = (Arc::clone(&tl), Arc::clone(&signalled));
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(3));
            if !signalled.swap(true, Ordering::SeqCst) {
                let _ = tl.inc(1);
            }
        })
    };
    let layers = [background(b, size)];
    let started = Instant::now();
    let second = engine
        .present(&Frame {
            output: out,
            layers: &layers,
        })
        .unwrap();
    let commit_blocked = signalled.load(Ordering::SeqCst);
    println!(
        "vkms_implicit_sync: commit of B returned after {:?}, commit {}",
        started.elapsed(),
        if commit_blocked {
            "blocked until the fence was signalled"
        } else {
            "did not block"
        }
    );
    let early =
        !commit_blocked && wait_for(&mut engine, &mut seen, second, Duration::from_millis(500));
    let held = if commit_blocked {
        true
    } else if early {
        println!(
            "VERDICT vkms_implicit_sync hold: NOT HELD (the flip of B completed while its write \
             fence was unsignalled; vkms does not wait on the implicit fence here)"
        );
        false
    } else {
        // Previous frame stays: B not presented, A not released.
        assert!(
            !seen.released.contains(&a),
            "A released while the flip is held"
        );
        true
    };
    if !signalled.swap(true, Ordering::SeqCst) {
        tl.inc(1).unwrap();
    }
    watchdog.join().unwrap();
    assert!(
        wait_for(&mut engine, &mut seen, second, Duration::from_secs(3)),
        "B was not presented after its fence signalled"
    );
    if held {
        println!(
            "VERDICT vkms_implicit_sync hold: PASS (the flip of B waited for the write fence and \
             completed after the signal; vkms, not hardware)"
        );
    }

    // Explicit override: C gets an unsignalled write fence (point 2) but an
    // explicit, signalled IN_FENCE_FD (a fence at point 0 is signalled).
    if let Err(why) = hold(&engine, c, &tl, 2) {
        println!("VERDICT vkms_implicit_sync override: BLOCKED {why}; nothing claimed");
        return;
    }
    let explicit: OwnedFd = tl.create_fence(0, "explicit").unwrap();
    engine.backend_mut().set_acquire_fence(c, explicit).unwrap();
    let layers = [background(c, size)];
    let third = engine
        .present(&Frame {
            output: out,
            layers: &layers,
        })
        .unwrap();
    let presented = wait_for(&mut engine, &mut seen, third, Duration::from_secs(2));
    // Release the held fence so nothing outlives the test.
    tl.inc(2).unwrap();
    assert!(
        presented || wait_for(&mut engine, &mut seen, third, Duration::from_secs(3)),
        "C was not presented"
    );
    if presented && held {
        println!(
            "VERDICT vkms_implicit_sync override: PASS (explicit signalled IN_FENCE_FD flipped C \
             while its implicit write fence was unsignalled; vkms, not hardware)"
        );
    } else if presented {
        println!(
            "VERDICT vkms_implicit_sync override: NOT SHOWN (no implicit hold was observed on \
             vkms, so an override cannot be told from no hold)"
        );
    } else {
        println!(
            "VERDICT vkms_implicit_sync override: FAIL C flipped only after the implicit \
             fence was signalled; the explicit fence did not override it"
        );
        panic!("explicit IN_FENCE_FD did not override the implicit fence");
    }
}
