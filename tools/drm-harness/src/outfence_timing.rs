//! `drm-harness out-fence-timing`: per commit, when the page-flip event and
//! the commit's `OUT_FENCE_PTR` `sync_file` become readable, and whether the
//! buffer the commit replaced got its release fence
//! (`docs/fences/out-fence-request.md`, `composition_drm::releasefence`).
//!
//! The program opens the device as DRM master, takes the first output and
//! presents `--frames` full-output dumb buffers in a rotation of three,
//! one frame at a time. After each commit it duplicates the commit's
//! out-fence (`DrmBackend::out_fence`), takes the release fence of the
//! buffer that commit replaced (`DrmBackend::take_release_fence`, at the
//! commit, before the `Released` event), and polls the device descriptor and
//! both fences until the flip was presented and both fences were readable,
//! or 2 s passed. Each wakeup is stamped with `CLOCK_MONOTONIC`.
//!
//! One `out_fence_timing` record per frame:
//!
//! - `t_commit_ns`: just after `Engine::present` returned;
//! - `t_flip_readable_ns`: the poll wakeup that found the device readable
//!   (the page-flip event queued); `t_flip_kernel_ns`: the event's own
//!   timestamp (the kernel's vertical blank time) and `sequence`;
//! - `t_fence_readable_ns`: the wakeup that found the out-fence readable
//!   (signalled); `fence_at_commit=yes` if it already was at `t_commit_ns`
//!   (a blocking modeset commit returns after its flip);
//! - `fence_minus_flip_ns`: `t_fence_readable_ns - t_flip_readable_ns`,
//!   signed; `same_wakeup=yes` when one poll return saw both, which is the
//!   resolution limit of this method (the order inside the kernel is not
//!   visible from here);
//! - `release_fence=yes|no|none` for the replaced buffer (`none`: frame 0
//!   replaced nothing) and `t_release_readable_ns`.
//!
//! Then `out_fence_timing_summary` with counts and the minimum, median and
//! maximum of `fence_minus_flip_ns`, and
//! `VERDICT out-fence-timing PASS|FAIL|BLOCKED <reason>`. PASS means every
//! frame was presented and its out-fence, and every replaced buffer's release
//! fence, became readable within 2 s; the times are reported, not judged.
//! BLOCKED: the output's CRTC lists no `OUT_FENCE_PTR`.
//!
//! The per-frame records and the summary are pure ([`Sample::record`],
//! [`summary`]) and host-tested; [`run`] needs a device and was not run in
//! the item that added it.

use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::Path;
use std::time::{Duration, Instant};

use composition_core::{
    BufferId, BufferInfo, DisplayEvent, Engine, Frame, Layer, Modifier, PixelFormat, Rect,
};
use composition_drm::{DrmBackend, DrmOptions};
use rustix::event::{poll, PollFd, PollFlags, Timespec};

use crate::record::{blocked_line, verdict_line, Record};
use crate::trace::now_ns;

/// Name in `VERDICT` lines.
pub const SCENARIO: &str = "out-fence-timing";
/// Frames when `--frames` is not given.
pub const DEFAULT_FRAMES: u32 = 120;
/// Most frames.
pub const MAX_FRAMES: u32 = 100_000;
/// How long one frame may take to be presented and signal its fences.
const FRAME_TIMEOUT: Duration = Duration::from_secs(2);

/// What one frame showed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sample {
    /// Frame index, from 0.
    pub frame: u32,
    /// The engine's submission id.
    pub submission: u64,
    /// `CLOCK_MONOTONIC` just after the commit returned.
    pub t_commit_ns: u64,
    /// Wakeup that found the page-flip event readable.
    pub t_flip_readable_ns: Option<u64>,
    /// The event's own timestamp (vertical blank).
    pub t_flip_kernel_ns: Option<u64>,
    /// The event's vertical blank sequence.
    pub sequence: Option<u32>,
    /// Wakeup that found the out-fence readable.
    pub t_fence_readable_ns: Option<u64>,
    /// The out-fence was readable already when the commit returned.
    pub fence_at_commit: bool,
    /// The commit had an out-fence.
    pub out_fence: bool,
    /// Release fence of the replaced buffer: `None` when the frame replaced
    /// nothing, `Some(false)` when the backend gave none.
    pub release_fence: Option<bool>,
    /// Wakeup that found the release fence readable.
    pub t_release_readable_ns: Option<u64>,
    /// The kernel's own signal time of the out-fence (`SYNC_IOC_FILE_INFO`
    /// `timestamp_ns`, `CLOCK_MONOTONIC`); `None` when not read.
    pub t_fence_kernel_ns: Option<u64>,
}

impl Sample {
    /// `t_fence_readable_ns - t_flip_readable_ns`.
    pub fn fence_minus_flip_ns(&self) -> Option<i64> {
        let fence = i64::try_from(self.t_fence_readable_ns?).ok()?;
        let flip = i64::try_from(self.t_flip_readable_ns?).ok()?;
        Some(fence - flip)
    }

    /// `t_fence_kernel_ns - t_flip_kernel_ns` (both `CLOCK_MONOTONIC`).
    pub fn kernel_fence_minus_flip_ns(&self) -> Option<i64> {
        let fence = i64::try_from(self.t_fence_kernel_ns?).ok()?;
        let flip = i64::try_from(self.t_flip_kernel_ns?).ok()?;
        Some(fence - flip)
    }

    /// Whether everything this frame should give was seen.
    pub fn complete(&self) -> bool {
        self.t_flip_readable_ns.is_some()
            && self.out_fence
            && self.t_fence_readable_ns.is_some()
            && match self.release_fence {
                None => true,
                Some(given) => given && self.t_release_readable_ns.is_some(),
            }
    }

    /// The `out_fence_timing` record.
    pub fn record(&self) -> Record {
        let yes_no = |b: bool| if b { "yes" } else { "no" };
        Record::new("out_fence_timing")
            .field("frame", self.frame)
            .field("submission", self.submission)
            .field("t_commit_ns", self.t_commit_ns)
            .field_opt("t_flip_readable_ns", self.t_flip_readable_ns)
            .field_opt("t_flip_kernel_ns", self.t_flip_kernel_ns)
            .field_opt("sequence", self.sequence)
            .field("out_fence", yes_no(self.out_fence))
            .field_opt("t_fence_readable_ns", self.t_fence_readable_ns)
            .field("fence_at_commit", yes_no(self.fence_at_commit))
            .field_opt("fence_minus_flip_ns", self.fence_minus_flip_ns())
            .field("same_wakeup", yes_no(self.fence_minus_flip_ns() == Some(0)))
            .field(
                "release_fence",
                match self.release_fence {
                    None => "none",
                    Some(true) => "yes",
                    Some(false) => "no",
                },
            )
            .field_opt("t_release_readable_ns", self.t_release_readable_ns)
            .field("t_fence_kernel_ns", or_none(self.t_fence_kernel_ns))
            .field(
                "kernel_fence_minus_flip_ns",
                or_none(self.kernel_fence_minus_flip_ns()),
            )
    }
}

/// The once-per-run record for a failed `SYNC_IOC_FILE_INFO`.
fn kernel_ts_unavailable(e: &std::io::Error) -> String {
    format!(
        "out_fence_kernel_ts unavailable errno={}",
        e.raw_os_error().unwrap_or(-1)
    )
}

fn or_none<T: std::fmt::Display>(v: Option<T>) -> String {
    v.map_or_else(|| "none".to_string(), |v| v.to_string())
}

/// The `out_fence_timing_summary` record of `samples`.
pub fn summary(samples: &[Sample]) -> Record {
    let count = |f: &dyn Fn(&Sample) -> bool| samples.iter().filter(|s| f(s)).count();
    let mut deltas: Vec<i64> = samples
        .iter()
        .filter_map(Sample::fence_minus_flip_ns)
        .collect();
    deltas.sort_unstable();
    let record = Record::new("out_fence_timing_summary")
        .field("frames", samples.len())
        .field("flips", count(&|s| s.t_flip_readable_ns.is_some()))
        .field("fences", count(&|s| s.t_fence_readable_ns.is_some()))
        .field("fence_at_commit", count(&|s| s.fence_at_commit))
        .field(
            "same_wakeup",
            count(&|s| s.fence_minus_flip_ns() == Some(0)),
        )
        .field(
            "fence_after_flip",
            count(&|s| s.fence_minus_flip_ns().is_some_and(|d| d > 0)),
        )
        .field(
            "fence_before_flip",
            count(&|s| s.fence_minus_flip_ns().is_some_and(|d| d < 0)),
        )
        .field("release_fences", count(&|s| s.release_fence == Some(true)))
        .field(
            "release_missing",
            count(&|s| s.release_fence == Some(false)),
        );
    let record = if deltas.is_empty() {
        record
    } else {
        record
            .field("fence_minus_flip_ns_min", deltas[0])
            .field("fence_minus_flip_ns_median", deltas[deltas.len() / 2])
            .field("fence_minus_flip_ns_max", deltas[deltas.len() - 1])
    };
    let mut kernel: Vec<i64> = samples
        .iter()
        .filter_map(Sample::kernel_fence_minus_flip_ns)
        .collect();
    kernel.sort_unstable();
    if kernel.is_empty() {
        return record;
    }
    record
        .field("kernel_fence_minus_flip_ns_min", kernel[0])
        .field(
            "kernel_fence_minus_flip_ns_median",
            kernel[kernel.len() / 2],
        )
        .field("kernel_fence_minus_flip_ns_max", kernel[kernel.len() - 1])
}

/// The verdict line for `samples`, `frames` asked for.
pub fn verdict(samples: &[Sample], frames: u32) -> (bool, String) {
    let incomplete: Vec<u32> = samples
        .iter()
        .filter(|s| !s.complete())
        .map(|s| s.frame)
        .collect();
    let pass = samples.len() == frames as usize && incomplete.is_empty();
    let reason = if pass {
        format!(
            "{frames} frames: flip, out-fence and release fences seen (times reported, not judged)"
        )
    } else if samples.len() != frames as usize {
        format!("{} of {frames} frames run", samples.len())
    } else {
        format!("incomplete frames {incomplete:?}")
    };
    (pass, verdict_line(SCENARIO, pass, &reason))
}

fn readable(fd: BorrowedFd<'_>) -> bool {
    let mut fds = [PollFd::new(&fd, PollFlags::IN)];
    let zero = Timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    poll(&mut fds, Some(&zero)).is_ok() && fds[0].revents().contains(PollFlags::IN)
}

/// Runs the measurement on `device`. `Ok(true)` if it passed; `Ok(false)` if
/// it failed or was blocked, with the reason printed in the VERDICT line;
/// `Err` when it could not start.
pub fn run(device: &Path, frames: u32) -> Result<Outcome, String> {
    let backend = DrmBackend::open(device, DrmOptions::default())
        .map_err(|e| format!("open {}: {e}", device.display()))?;
    let mut engine = Engine::new(backend);
    let caps = engine.capabilities();
    let first = caps.outputs.first().ok_or("no output")?;
    let (output, size) = (first.id, first.size);
    Record::new("out_fence_timing_output")
        .field("output", output.0)
        .field("width", size.width)
        .field("height", size.height)
        .emit();
    if !engine.backend().output_out_fence_supported(output) {
        println!(
            "{}",
            blocked_line(
                SCENARIO,
                &format!("CRTC {} lists no OUT_FENCE_PTR", output.0)
            )
        );
        return Ok(Outcome::Blocked);
    }
    let card = engine
        .backend()
        .card()
        .as_fd()
        .try_clone_to_owned()
        .map_err(|e| format!("duplicate the device descriptor: {e}"))?;

    let info = BufferInfo {
        size,
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    };
    let whole = Rect::new(0, 0, size.width, size.height);
    let colours = [0xFF80_2020u32, 0xFF20_8020, 0xFF20_2080];
    let mut ids = Vec::new();
    for (n, colour) in colours.iter().enumerate() {
        let id = BufferId(n as u32 + 1);
        engine
            .backend_mut()
            .create_dumb_buffer(id, info)
            .map_err(|e| format!("create buffer: {e}"))?;
        engine
            .register_buffer(id, info)
            .map_err(|e| format!("register buffer: {e:?}"))?;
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

    let mut samples = Vec::new();
    let mut kernel_ts_reported = false;
    for n in 0..frames {
        if crate::stop::check().is_err() {
            break;
        }
        let id = ids[n as usize % ids.len()];
        let layers = [Layer::new(id, whole, whole, 0)];
        let frame = Frame {
            output,
            layers: &layers,
        };
        let submission = match engine.present(&frame) {
            Ok(s) => s,
            Err(e) => {
                Record::new("out_fence_timing_error")
                    .field("frame", n)
                    .field("present", format!("{e:?}"))
                    .emit();
                break;
            }
        };
        let mut sample = Sample {
            frame: n,
            submission: submission.0,
            t_commit_ns: now_ns(),
            ..Sample::default()
        };
        let out: Option<OwnedFd> = engine
            .backend()
            .out_fence(output)
            .and_then(|fd| fd.try_clone_to_owned().ok());
        sample.out_fence = out.is_some();
        sample.fence_at_commit = out.as_ref().is_some_and(|fd| readable(fd.as_fd()));
        let release: Option<OwnedFd> = if n == 0 {
            None
        } else {
            let replaced = ids[(n as usize + ids.len() - 1) % ids.len()];
            let fence = engine
                .backend_mut()
                .take_release_fence(replaced)
                .map_err(|e| format!("take release fence: {e}"))?;
            sample.release_fence = Some(fence.is_some());
            fence
        };

        let deadline = Instant::now() + FRAME_TIMEOUT;
        let mut presented = false;
        loop {
            let fence_open = out.is_some() && sample.t_fence_readable_ns.is_none();
            let release_open = release.is_some() && sample.t_release_readable_ns.is_none();
            if presented && !fence_open && !release_open {
                break;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            let spec = Timespec {
                tv_sec: left.as_secs() as i64,
                tv_nsec: i64::from(left.subsec_nanos()),
            };
            let mut fds = Vec::with_capacity(3);
            fds.push(PollFd::new(&card, PollFlags::IN));
            let fence_index = match (&out, fence_open) {
                (Some(fd), true) => {
                    fds.push(PollFd::new(fd, PollFlags::IN));
                    Some(fds.len() - 1)
                }
                _ => None,
            };
            let release_index = match (&release, release_open) {
                (Some(fd), true) => {
                    fds.push(PollFd::new(fd, PollFlags::IN));
                    Some(fds.len() - 1)
                }
                _ => None,
            };
            match poll(&mut fds, Some(&spec)) {
                Ok(_) | Err(rustix::io::Errno::INTR) => {}
                Err(e) => return Err(format!("poll: {e}")),
            }
            let t = now_ns();
            let ready =
                |i: Option<usize>| i.is_some_and(|i| fds[i].revents().contains(PollFlags::IN));
            let card_ready = fds[0].revents().contains(PollFlags::IN);
            if ready(fence_index) {
                sample.t_fence_readable_ns = Some(t);
            }
            if ready(release_index) {
                sample.t_release_readable_ns = Some(t);
            }
            drop(fds);
            if card_ready && !presented {
                if sample.t_flip_readable_ns.is_none() {
                    sample.t_flip_readable_ns = Some(t);
                }
                while let Some(event) = engine.poll_event().map_err(|e| format!("events: {e:?}"))? {
                    if matches!(event, DisplayEvent::Presented { submission: s, .. } if s == submission)
                    {
                        presented = true;
                    }
                }
            } else if presented {
                // Keep the queue drained (Released events of this latch).
                while engine
                    .poll_event()
                    .map_err(|e| format!("events: {e:?}"))?
                    .is_some()
                {}
            }
        }
        // A blocking modeset commit's latch can be recorded inside present.
        if !presented {
            if let Some(latch) = engine.backend().last_latch(output) {
                if latch.submission == submission && sample.t_flip_readable_ns.is_none() {
                    sample.t_flip_readable_ns = Some(sample.t_commit_ns);
                }
            }
        }
        if let Some(latch) = engine.backend().last_latch(output) {
            if latch.submission == submission {
                sample.t_flip_kernel_ns = u64::try_from(latch.timestamp.as_nanos()).ok();
                sample.sequence = Some(latch.sequence);
            }
        }
        while engine
            .poll_event()
            .map_err(|e| format!("events: {e:?}"))?
            .is_some()
        {}
        if sample.t_fence_readable_ns.is_some() {
            if let Some(fd) = &out {
                match composition_fd::sync_file::signal_time_ns(fd.as_fd()) {
                    Ok(t) => sample.t_fence_kernel_ns = t,
                    Err(e) => {
                        if !kernel_ts_reported {
                            kernel_ts_reported = true;
                            println!("{}", kernel_ts_unavailable(&e));
                        }
                    }
                }
            }
        }
        sample.record().emit();
        samples.push(sample);
    }
    summary(&samples).emit();
    let (pass, line) = verdict(&samples, frames);
    println!("{line}");
    Ok(if pass { Outcome::Pass } else { Outcome::Fail })
}

/// How a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Every frame complete.
    Pass,
    /// A frame incomplete, or the run cut short.
    Fail,
    /// The CRTC lists no `OUT_FENCE_PTR`.
    Blocked,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full(frame: u32, flip: u64, fence: u64) -> Sample {
        Sample {
            frame,
            submission: u64::from(frame) + 1,
            t_commit_ns: 100,
            t_flip_readable_ns: Some(flip),
            t_flip_kernel_ns: Some(flip.saturating_sub(50)),
            sequence: Some(7 + frame),
            t_fence_readable_ns: Some(fence),
            fence_at_commit: false,
            out_fence: true,
            release_fence: (frame > 0).then_some(true),
            t_release_readable_ns: (frame > 0).then_some(fence),
            t_fence_kernel_ns: Some(flip.saturating_sub(50) + 10 * u64::from(frame)),
        }
    }

    #[test]
    fn the_record_carries_every_time_and_the_signed_difference() {
        let line = full(1, 1_000, 900).record().to_string();
        assert_eq!(
            line,
            "out_fence_timing frame=1 submission=2 t_commit_ns=100 t_flip_readable_ns=1000 \
             t_flip_kernel_ns=950 sequence=8 out_fence=yes t_fence_readable_ns=900 \
             fence_at_commit=no fence_minus_flip_ns=-100 same_wakeup=no release_fence=yes \
             t_release_readable_ns=900 t_fence_kernel_ns=960 kernel_fence_minus_flip_ns=10"
        );
        let first = full(0, 1_000, 1_000).record().to_string();
        assert!(
            first.contains(" same_wakeup=yes release_fence=none"),
            "{first}"
        );
    }

    #[test]
    fn missing_times_are_left_out_and_make_the_frame_incomplete() {
        let mut s = full(2, 1_000, 1_000);
        s.t_fence_readable_ns = None;
        assert!(!s.complete());
        assert!(!s.record().to_string().contains("t_fence_readable_ns"));
        assert!(!s.record().to_string().contains(" fence_minus_flip_ns"));
        let mut s = full(2, 1_000, 1_000);
        s.release_fence = Some(false);
        assert!(!s.complete(), "a replaced buffer without a release fence");
        assert!(full(0, 5, 5).complete());
    }

    #[test]
    fn the_summary_counts_and_orders_the_differences() {
        let samples = [
            full(0, 1_000, 1_000),
            full(1, 2_000, 2_300),
            full(2, 3_000, 2_900),
        ];
        let line = summary(&samples).to_string();
        assert!(line.contains(" frames=3 flips=3 fences=3 "), "{line}");
        assert!(
            line.contains(" same_wakeup=1 fence_after_flip=1 fence_before_flip=1 "),
            "{line}"
        );
        assert!(
            line.contains(" release_fences=2 release_missing=0"),
            "{line}"
        );
        assert!(
            line.ends_with(
                "fence_minus_flip_ns_min=-100 fence_minus_flip_ns_median=0 \
                 fence_minus_flip_ns_max=300 kernel_fence_minus_flip_ns_min=0 \
                 kernel_fence_minus_flip_ns_median=10 kernel_fence_minus_flip_ns_max=20"
            ),
            "{line}"
        );
        assert!(!summary(&[]).to_string().contains("_min"));
    }

    #[test]
    fn an_unread_kernel_time_prints_none_and_leaves_the_summary_alone() {
        let mut s = full(1, 1_000, 900);
        s.t_fence_kernel_ns = None;
        assert!(
            s.record().to_string().ends_with(
                " t_release_readable_ns=900 t_fence_kernel_ns=none kernel_fence_minus_flip_ns=none"
            ),
            "{}",
            s.record()
        );
        let mut s2 = full(2, 2_000, 2_000);
        s2.t_flip_kernel_ns = None;
        assert!(s2
            .record()
            .to_string()
            .ends_with("kernel_fence_minus_flip_ns=none"));
        assert!(s.complete(), "the kernel time is not needed for a pass");
        let line = summary(&[s]).to_string();
        assert!(!line.contains("kernel_"), "{line}");
        assert!(line.ends_with("fence_minus_flip_ns_max=-100"), "{line}");
        let neg = Sample {
            t_fence_kernel_ns: Some(10),
            t_flip_kernel_ns: Some(30),
            ..full(1, 1, 1)
        };
        assert_eq!(neg.kernel_fence_minus_flip_ns(), Some(-20));
    }

    #[test]
    fn the_unavailable_record_names_the_errno() {
        let e = std::io::Error::from_raw_os_error(25);
        assert_eq!(
            kernel_ts_unavailable(&e),
            "out_fence_kernel_ts unavailable errno=25"
        );
    }

    #[test]
    fn the_verdict_needs_every_frame_complete() {
        let samples = [full(0, 1, 1), full(1, 2, 2)];
        assert!(verdict(&samples, 2).0);
        assert!(!verdict(&samples, 3).0, "cut short");
        let mut broken = samples;
        broken[1].t_flip_readable_ns = None;
        let (pass, line) = verdict(&broken, 2);
        assert!(!pass);
        assert!(line.contains("incomplete frames [1]"), "{line}");
    }
}
