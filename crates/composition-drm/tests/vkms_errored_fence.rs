//! An `IN_FENCE_FD` whose fence has ended with an error, against the
//! kernel's virtual KMS driver.
//!
//! Like `tests/vkms_fence.rs`, these need root and a `vkms` device that
//! nothing else drives, so they are ignored by default and run inside a
//! throwaway VM:
//!
//! ```sh
//! scripts/vkms-vm-test.sh
//! ```
//!
//! Do not load vkms on a desktop machine to run them. Only a device whose
//! driver is `vkms` is ever opened. vkms is a virtual device: what these
//! tests print says nothing about any SoC's fence handling or timing.
//!
//! # The errored fence
//!
//! A `sw_sync` timeline is opened, a fence is created at point 1 (the
//! timeline is at 0, so the fence is pending) and the timeline is dropped
//! while the fence is still pending. `sw_sync_debugfs_release`
//! (`drivers/dma-buf/sw_sync.c`, identical at v6.8 and v6.12, read from
//! source) walks the timeline's pending points and calls
//! `dma_fence_set_error(&pt->base, -ENOENT)` then
//! `dma_fence_signal_locked`: closing the timeline ends every pending fence,
//! signalled with error `-ENOENT`. (The module doc of
//! `composition_fd::sw_sync` says that closing signals nothing; the kernel
//! source says otherwise. That doc is not changed here.) Before the fence is
//! used, the test reads its status with `SYNC_IOC_FILE_INFO`
//! (`composition_fd::sync_file::file_info`): 0 while pending, `-2` after the
//! drop. If it is not negative after the drop, the test stops before any
//! commit, since a blocking commit on a fence that never signals would hang.
//!
//! # What the kernel is expected to do (read from source, v6.8 and v6.12)
//!
//! The backend does not look at a fence's status itself (it only passes the
//! descriptor as `IN_FENCE_FD`; `src/fence.rs`), so the kernel path is
//! reached. The first commit of an output is the blocking modeset
//! (`DrmBackend::commit` in `src/lib.rs`: `ALLOW_MODESET` without
//! `NONBLOCK`); later ones are `NONBLOCK` page flips. Before either, the
//! engine runs a `TEST_ONLY` check, which only takes a reference on the
//! fence (`drm_atomic_uapi.c`, `sync_file_get_fence`) and never waits.
//!
//! - Blocking: `drm_atomic_helper_commit` calls
//!   `drm_atomic_helper_wait_for_fences(dev, state, true)` and fails the
//!   commit only if that returns non-zero. It returns what `dma_fence_wait`
//!   returns, which is `ret < 0 ? ret : 0` of `dma_fence_wait_timeout`.
//!   `sw_sync` fences have no `.wait` op, so `dma_fence_default_wait` runs;
//!   it sees `DMA_FENCE_FLAG_SIGNALED_BIT` already set and returns the
//!   (positive) timeout. Nothing on this path reads `fence->error`. So the
//!   expected outcome is: the commit is accepted (ioctl returns 0) and the
//!   frame is presented.
//! - Nonblocking: vkms installs its own `atomic_commit_tail`
//!   (`vkms_drv.c`), which never calls `drm_atomic_helper_wait_for_fences`;
//!   the fence is not waited for at all. Expected: accepted, and the flip
//!   event arrives.
//!
//! Each test prints one `ERRORED-FENCE <path>: committed|refused errno=N`
//! line, what happened to the frame, and a `VERDICT` line that compares the
//! observation with the outcome read from source. A mismatch fails the test
//! after the lines are printed. Without `sw_sync` (no `CONFIG_SW_SYNC`, no
//! debugfs) each test prints a `SKIP` line and passes, claiming nothing.

use std::os::fd::{AsFd, OwnedFd};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use composition_core::{
    BufferId, BufferInfo, DisplayEvent, Engine, Error, Frame, Layer, Modifier, OutputId,
    PixelFormat, Rect, Size, SubmissionId,
};
use composition_drm::{DrmBackend, DrmOptions};
use composition_fd::sw_sync::{Timeline, SW_SYNC_PATH};
use composition_fd::sync_file::file_info;

/// The tests share one device and one DRM master role.
static DEVICE: Mutex<()> = Mutex::new(());

/// `-ENOENT`, the error `sw_sync_debugfs_release` sets on pending fences.
const MINUS_ENOENT: i32 = -2;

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

/// Drains events for up to `timeout`; returns whether `submission` was
/// presented in that time.
fn presented_within(
    engine: &mut Engine<DrmBackend>,
    submission: SubmissionId,
    timeout: Duration,
) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        while let Some(event) = engine.poll_event().unwrap() {
            if matches!(event, DisplayEvent::Presented { submission: s, .. } if s == submission) {
                return true;
            }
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

/// The `SYNC_IOC_FILE_INFO` status of `fence`, with its driver name.
fn status(fence: &OwnedFd) -> Result<(i32, String), String> {
    let info = file_info(fence.as_fd()).map_err(|e| format!("SYNC_IOC_FILE_INFO: {e}"))?;
    let drivers: Vec<String> = info
        .fences
        .iter()
        .map(|f| format!("{}:{}", f.driver_name, f.status))
        .collect();
    Ok((info.status, drivers.join(",")))
}

/// A `sync_file` whose fence ended with an error: a fence at point 1 of a
/// fresh `sw_sync` timeline, then the timeline dropped while the fence is
/// pending. `Err` when there is no `sw_sync` (the caller prints SKIP).
/// Panics, before any commit, if the fence did not end with an error.
fn errored_fence(path: &str) -> Result<OwnedFd, String> {
    let tl = Timeline::open(Path::new(SW_SYNC_PATH))
        .map_err(|e| format!("sw_sync {SW_SYNC_PATH}: {e}"))?;
    let fence = tl
        .create_fence(1, "errored")
        .map_err(|e| format!("create_fence: {e}"))?;
    let (before, drivers) = status(&fence)?;
    drop(tl);
    let (after, drivers_after) = status(&fence)?;
    println!(
        "ERRORED-FENCE {path} source: sw_sync fence at point 1, status {before} ({drivers}) \
         before the timeline was dropped, {after} ({drivers_after}) after"
    );
    assert_eq!(before, 0, "the fence was not pending before the drop");
    assert!(
        after < 0,
        "ERRORED-FENCE {path}: dropping the sw_sync timeline did not end the pending fence with \
         an error (status {after}); stopped before any commit, which could hang on it"
    );
    if after != MINUS_ENOENT {
        println!(
            "ERRORED-FENCE {path} source: status {after}, not -ENOENT ({MINUS_ENOENT}) as \
             sw_sync_debugfs_release sets it"
        );
    }
    Ok(fence)
}

/// `committed` or `refused errno=N`, from the engine's result.
fn outcome(result: &Result<SubmissionId, Error>) -> String {
    match result {
        Ok(_) => "committed".to_string(),
        Err(Error::Backend(composition_core::BackendError::Platform(errno))) => {
            format!("refused errno={errno}")
        }
        Err(error) => format!("refused errno=none ({error:?})"),
    }
}

#[test]
#[ignore = "needs root and vkms"]
fn a_blocking_commit_with_an_errored_in_fence() {
    let vkms = vkms();
    let mut engine = vkms.engine();
    let (out, size) = output(&engine);
    let fence = match errored_fence("blocking") {
        Ok(fence) => fence,
        Err(why) => {
            println!(
                "VERDICT vkms_errored_fence blocking: SKIP no sync source ({why}); nothing claimed"
            );
            return;
        }
    };
    let first = solid(&mut engine, 1, size, 0xFF60_2020);
    let plane = engine.capabilities().planes[0].id;
    assert!(
        engine.backend().plane_in_fence_supported(plane),
        "vkms plane {plane:?} without IN_FENCE_FD"
    );
    engine
        .backend_mut()
        .set_acquire_fence(first, fence)
        .unwrap();

    // The output's first commit: a blocking modeset (no NONBLOCK).
    let layers = [background(first, size)];
    let started = Instant::now();
    let result = engine.present(&Frame {
        output: out,
        layers: &layers,
    });
    let took = started.elapsed();
    let line = outcome(&result);
    println!("ERRORED-FENCE blocking: {line} (present returned after {took:?})");
    let fence_kept = engine.backend().acquire_fence(first).is_some();
    let presented = match result {
        Ok(submission) => presented_within(&mut engine, submission, Duration::from_secs(2)),
        Err(_) => false,
    };
    println!(
        "ERRORED-FENCE blocking frame: {}; acquire fence {} by the backend; last failure {:?}",
        if presented {
            "presented (page-flip event)"
        } else {
            "not presented"
        },
        if fence_kept { "kept" } else { "closed" },
        engine.backend().last_failure()
    );
    // From source: dma_fence_wait on an already signalled fence returns 0
    // whatever its error, so the blocking commit is accepted.
    if line == "committed" && presented {
        println!(
            "VERDICT vkms_errored_fence blocking: PASS (committed and presented, as read from \
             source: the error of a signalled in-fence is not looked at; vkms, not hardware)"
        );
    } else {
        println!(
            "VERDICT vkms_errored_fence blocking: FAIL ({line}, presented {presented}); the \
             source reading expected committed and presented"
        );
        panic!("blocking commit with an errored in-fence: {line}, presented {presented}");
    }
}

#[test]
#[ignore = "needs root and vkms"]
fn a_nonblocking_flip_with_an_errored_in_fence() {
    let vkms = vkms();
    let mut engine = vkms.engine();
    let (out, size) = output(&engine);
    let first = solid(&mut engine, 1, size, 0xFF20_6020);
    let second = solid(&mut engine, 2, size, 0xFF20_2060);

    // Modeset first, without a fence.
    let layers = [background(first, size)];
    let submission = engine
        .present(&Frame {
            output: out,
            layers: &layers,
        })
        .unwrap();
    assert!(presented_within(
        &mut engine,
        submission,
        Duration::from_secs(2)
    ));

    let fence = match errored_fence("nonblocking") {
        Ok(fence) => fence,
        Err(why) => {
            println!(
                "VERDICT vkms_errored_fence nonblocking: SKIP no sync source ({why}); nothing \
                 claimed"
            );
            return;
        }
    };
    engine
        .backend_mut()
        .set_acquire_fence(second, fence)
        .unwrap();
    // A page flip: NONBLOCK | PAGE_FLIP_EVENT.
    let layers = [background(second, size)];
    let result = engine.present(&Frame {
        output: out,
        layers: &layers,
    });
    let line = outcome(&result);
    println!("ERRORED-FENCE nonblocking: {line}");
    let fence_kept = engine.backend().acquire_fence(second).is_some();
    let presented = match result {
        Ok(submission) => presented_within(&mut engine, submission, Duration::from_secs(2)),
        Err(_) => false,
    };
    println!(
        "ERRORED-FENCE nonblocking event: {}; acquire fence {} by the backend; last failure {:?}",
        if presented {
            "arrived (frame presented)"
        } else {
            "none within 2 s"
        },
        if fence_kept { "kept" } else { "closed" },
        engine.backend().last_failure()
    );
    if line == "committed" && presented {
        println!(
            "VERDICT vkms_errored_fence nonblocking: PASS (committed and the flip event arrived, \
             as read from source: vkms's commit tail does not wait for in-fences; vkms, not \
             hardware)"
        );
    } else {
        println!(
            "VERDICT vkms_errored_fence nonblocking: FAIL ({line}, event {presented}); the source \
             reading expected committed and an event"
        );
        panic!("nonblocking flip with an errored in-fence: {line}, event {presented}");
    }
}
