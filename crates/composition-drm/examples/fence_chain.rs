//! Fence chain: present a few frames, each one held back by the fence of
//! the frame before it.
//!
//! ```text
//! cargo run -p composition-drm --example fence_chain -- /dev/dri/cardN [--frames N]
//!
//!   --frames N   frames to present (default 4, at least 2)
//! ```
//!
//! The program opens the device (it needs DRM master), prints whether the
//! planes list `IN_FENCE_FD` and the CRTC lists `OUT_FENCE_PTR`, and exits
//! with status 0 saying so when the driver lists no `IN_FENCE_FD`. Otherwise
//! it presents N full-output dumb buffers, waits for each page flip, and
//! attaches a fence to the buffer of every frame but the first with
//! `DrmBackend::set_acquire_fence`.
//!
//! # Out-fence: requested where listed, taken from the backend
//!
//! The chain is "the `OUT_FENCE_PTR` fd of frame N is the acquire fence of
//! frame N+1". On a real commit the backend requests the out-fence
//! wherever the CRTC lists `OUT_FENCE_PTR` (never on a test-only check), with
//! no call from the example. The example still calls
//! `DrmBackend::require_out_fence` there; that adds only a refusal
//! (`BackendError::Rejected`) if the property were missing, so the chain
//! never runs with a silently absent fence. After each `present` it takes the fence of that commit with
//! `DrmBackend::take_out_fence` (before the latch, which closes it) and
//! attaches it to the next frame's buffer with `set_acquire_fence`. The
//! example owns no descriptor it did not get from the backend. Where the
//! CRTC lists no `OUT_FENCE_PTR` it says so and falls back to a signalled
//! `sync_file` made from a DRM syncobj as a stand-in, which exercises the
//! `IN_FENCE_FD` half only. If the device cannot make one either, the frames
//! are presented without fences and the output says so.
//!
//! Nothing here was run on hardware; it takes the display over, so run it
//! only on a device meant for that.

use std::os::fd::OwnedFd;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use composition_core::{
    BufferId, BufferInfo, DisplayEvent, Engine, Frame, Layer, Modifier, PixelFormat, Rect,
    SubmissionId,
};
use composition_drm::{DrmBackend, DrmOptions};
use drm::control::Device as ControlDevice;

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<(String, u32), String> {
    let mut device = None;
    let mut frames = 4;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == "--frames" {
            let value = args.next().ok_or("--frames needs a value")?;
            frames = value
                .parse()
                .map_err(|_| format!("bad frame count {value:?}"))?;
            if frames < 2 {
                return Err("--frames must be at least 2".into());
            }
        } else if arg.starts_with('-') {
            return Err(format!("unknown option {arg}"));
        } else if device.replace(arg).is_some() {
            return Err("more than one device".into());
        }
    }
    let device = device.ok_or("usage: fence_chain /dev/dri/cardN [--frames N]")?;
    Ok((device, frames))
}

/// A signalled `sync_file` from a syncobj, if the device can make one.
fn stand_in_fence(backend: &DrmBackend) -> Option<OwnedFd> {
    let card = backend.card();
    let handle = card.create_syncobj(true).ok()?;
    let fd = card.syncobj_to_fd(handle, true).ok();
    let _ = card.destroy_syncobj(handle);
    fd
}

fn wait_presented(engine: &mut Engine<DrmBackend>, submission: SubmissionId) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        while let Some(event) = engine.poll_event().map_err(|e| format!("poll: {e:?}"))? {
            if matches!(event, DisplayEvent::Presented { submission: s, .. } if s == submission) {
                return Ok(());
            }
        }
        if Instant::now() >= deadline {
            return Err(format!("no page flip for {submission:?}"));
        }
        engine
            .backend()
            .wait_for_events(Some(Duration::from_millis(100)))
            .map_err(|e| format!("wait: {e}"))?;
    }
}

fn run(device: &str, frames: u32) -> Result<(), String> {
    let backend = DrmBackend::open(device, DrmOptions::default())
        .map_err(|e| format!("cannot open {device}: {e}"))?;
    let mut engine = Engine::new(backend);
    let caps = engine.capabilities();
    let first = caps.outputs.first().ok_or("no output")?;
    let (output, size) = (first.id, first.size);

    let planes = caps.planes.len();
    let in_fence = caps
        .planes
        .iter()
        .filter(|p| engine.backend().plane_in_fence_supported(p.id))
        .count();
    let out_fence = engine.backend().output_out_fence_supported(output);
    println!("IN_FENCE_FD listed on {in_fence} of {planes} planes");
    println!("OUT_FENCE_PTR listed on output {output:?}: {out_fence}");
    if out_fence {
        engine.backend_mut().require_out_fence(output, true);
        println!(
            "OUT_FENCE_PTR is requested on commits for output {output:?} (required: a missing \
             property would be refused): frame N's out-fence feeds frame N+1"
        );
    } else {
        println!("OUT_FENCE_PTR not listed: no out-fence is requested for this CRTC");
    }
    if in_fence == 0 {
        println!("fence_chain: the driver lists no IN_FENCE_FD; nothing to chain, exiting");
        return Ok(());
    }
    if !out_fence {
        println!(
            "fence_chain: the CRTC lists no OUT_FENCE_PTR; frame N has no out-fence to give, \
             using a stand-in fence"
        );
    }

    let info = BufferInfo {
        size,
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    };
    let whole = Rect::new(0, 0, size.width, size.height);
    let mut ids = Vec::new();
    for n in 0..frames {
        let id = BufferId(n + 1);
        engine
            .backend_mut()
            .create_dumb_buffer(id, info)
            .map_err(|e| format!("create buffer: {e}"))?;
        engine
            .register_buffer(id, info)
            .map_err(|e| format!("register buffer: {e:?}"))?;
        let shade = (n * 255 / frames) & 0xff;
        let colour = 0xFF00_0040 | shade << 16 | (255 - shade) << 8;
        engine
            .backend_mut()
            .draw_dumb_buffer(id, |pixels, _| {
                for px in pixels.chunks_exact_mut(4) {
                    px.copy_from_slice(&colour.to_le_bytes());
                }
            })
            .map_err(|e| format!("draw buffer: {e}"))?;
        engine
            .finish_write(id)
            .map_err(|e| format!("finish_write: {e:?}"))?;
        ids.push(id);
    }

    let mut previous_out: Option<OwnedFd> = None;
    for (n, &id) in ids.iter().enumerate() {
        let mut fenced = "none";
        if n > 0 {
            let (fence, kind) = match previous_out.take() {
                Some(fd) => (Some(fd), "frame N-1 out-fence"),
                None => (stand_in_fence(engine.backend()), "stand-in"),
            };
            if let Some(fence) = fence {
                match engine.backend_mut().set_acquire_fence(id, fence) {
                    Ok(()) => fenced = kind,
                    Err(e) => println!("frame {n}: cannot attach fence: {e}"),
                }
            }
        }
        let layers = [Layer::new(id, whole, whole, 0)];
        let frame = Frame {
            output,
            layers: &layers,
        };
        let submission = engine
            .present(&frame)
            .map_err(|e| format!("frame {n}: present refused: {e:?}"))?;
        println!("frame {n}: submitted {submission:?}, in-fence {fenced}");
        if out_fence {
            previous_out = engine.backend_mut().take_out_fence(output);
            if previous_out.is_none() {
                println!("frame {n}: the backend kept no out-fence");
            }
        }
        wait_presented(&mut engine, submission).map_err(|e| format!("frame {n}: {e}"))?;
        println!("frame {n}: latched");
    }
    Ok(())
}

fn main() -> ExitCode {
    let (device, frames) = match parse_args(std::env::args().skip(1)) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("fence_chain: {e}");
            return ExitCode::from(2);
        }
    };
    match run(&device, frames) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("fence_chain: {e}");
            ExitCode::FAILURE
        }
    }
}
