//! `--provoke`: trace events a normal run does not produce, asked for
//! explicitly so that the default run stays as it was.
//!
//! * `latch-timeout`: the engine reports `LatchTimeout` only after
//!   `set_latch_timeout`, and only when told the time (`advance_time`). The
//!   session sets a small timeout and, once, right after the first commit
//!   that is still pending when `commit` returns (a first modeset commit
//!   may latch inside `commit`) and before anything is read, moves its
//!   clock past it. The engine then
//!   reports the overdue submission; the real flip still follows, so the
//!   submission ends as a normal `latched`.
//! * `pending-loss`: `recovery` commits one more frame and loses the
//!   display before reading any event, so that the engine's device-lost
//!   reset finds a pending submission and reports `Dropped(device_lost)`.
//!   If the flip wins the race the submission latches instead; the
//!   scenario's reason says which happened ([`pending_outcome`]).
//! * `replaced`: `two-planes`, after its hold, commits two frames back to
//!   back through the harness's backend wrapper with its replace claim on
//!   ([`crate::provoked_backend`]), and reports what the backend gave:
//!   `dropped(replaced)`, a `commit_err` busy, or the first frame latching
//!   first.
//! * `caps-changed`: `two-planes`, after its hold, has the wrapper report
//!   one capability change (harness-injected, not from DRM), then plans and
//!   commits its frame again.

use composition_core::{DisplayBackend, DisplayEvent, Engine, SubmissionId, Trace};

/// What `--provoke` asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Provoke {
    /// Nothing: the run is as it always was.
    #[default]
    Off,
    /// An engine `LatchTimeout` for the first commit, in any scenario.
    LatchTimeout,
    /// A frame still pending when `recovery` loses the display.
    PendingLoss,
    /// A second frame committed while the first may still be pending
    /// (`two-planes`).
    Replaced,
    /// One harness-injected capability change (`two-planes`).
    CapsChanged,
}

impl Provoke {
    /// The `--provoke` value.
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "latch-timeout" => Ok(Provoke::LatchTimeout),
            "pending-loss" => Ok(Provoke::PendingLoss),
            "replaced" => Ok(Provoke::Replaced),
            "caps-changed" => Ok(Provoke::CapsChanged),
            other => Err(format!(
                "--provoke: unknown trigger {other} \
                 (latch-timeout, pending-loss, replaced or caps-changed)"
            )),
        }
    }
}

/// The engine's latch timeout while provoking, in milliseconds of the
/// session's clock.
pub const LATCH_TIMEOUT_MS: u64 = 100;

/// How far the session's clock jumps to pass any latch timeout in use
/// (this one, or `recovery`'s own).
pub const JUMP_MS: u64 = 10_000;

/// Moves the clock `skew` forward by [`JUMP_MS`] and tells the engine the
/// time `real + skew`, so that a submission still pending is reported as
/// `LatchTimeout`. The time the engine sees never decreases, since `skew`
/// is only ever added to the real clock. Returns the time told.
pub fn expire<B: DisplayBackend, T: Trace>(
    engine: &mut Engine<B, T>,
    skew: &mut u64,
    real: u64,
) -> u64 {
    *skew = skew.saturating_add(JUMP_MS);
    let now = real.saturating_add(*skew);
    engine.advance_time(now);
    now
}

/// What became of the frame that was pending when the display was lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingOutcome {
    /// The engine dropped it (`Dropped`, reason device_lost).
    Dropped,
    /// The flip won the race: it latched.
    Latched,
    /// Neither was seen.
    Unseen,
}

impl PendingOutcome {
    /// For the records.
    pub fn text(self) -> &'static str {
        match self {
            PendingOutcome::Dropped => "dropped",
            PendingOutcome::Latched => "latched",
            PendingOutcome::Unseen => "unseen",
        }
    }
}

/// The first of `Dropped` or `Presented` for `submission` in `events`.
pub fn pending_outcome(submission: SubmissionId, events: &[DisplayEvent]) -> PendingOutcome {
    events
        .iter()
        .find_map(|event| match *event {
            DisplayEvent::Dropped { submission: s, .. } if s == submission => {
                Some(PendingOutcome::Dropped)
            }
            DisplayEvent::Presented { submission: s, .. } if s == submission => {
                Some(PendingOutcome::Latched)
            }
            _ => None,
        })
        .unwrap_or(PendingOutcome::Unseen)
}

/// The sentence the scenario's reason carries for the pending frame.
pub fn pending_reason(outcome: PendingOutcome) -> &'static str {
    match outcome {
        PendingOutcome::Dropped => "the frame pending at the loss was dropped (device_lost)",
        PendingOutcome::Latched => {
            "the frame pending at the loss latched before the loss was seen \
             (the flip won the race; no dropped event)"
        }
        PendingOutcome::Unseen => "the frame pending at the loss was neither dropped nor latched",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use composition_core::{
        BlendMode, BufferId, BufferInfo, Capabilities, FormatModifier, Frame, Layer, Modifier,
        OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size, Zpos,
    };
    use composition_fake::FakeBackend;

    const OUT: OutputId = OutputId(0);
    const FULL: Rect = Rect::new(0, 0, 640, 480);

    fn engine() -> Engine<FakeBackend> {
        let mut caps = Capabilities::default();
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: Size::new(640, 480),
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(31),
            kind: PlaneKind::Primary,
            outputs: 1,
            zpos: Zpos::Fixed(0),
            blend_modes: BlendMode::Opaque.mask(),
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
        let mut engine = Engine::new(FakeBackend::new(caps));
        for id in [1, 2] {
            engine
                .register_buffer(
                    BufferId(id),
                    BufferInfo {
                        size: Size::new(640, 480),
                        format: PixelFormat::XRGB8888,
                        modifier: Modifier::LINEAR,
                    },
                )
                .unwrap();
            engine.finish_write(BufferId(id)).unwrap();
        }
        engine
    }

    fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
        let mut events = Vec::new();
        while let Some(event) = engine.poll_event().unwrap() {
            events.push(event);
        }
        events
    }

    fn commit(engine: &mut Engine<FakeBackend>, buffer: u32) -> SubmissionId {
        let layers = [Layer::new(BufferId(buffer), FULL, FULL, 0)];
        engine
            .present(&Frame {
                output: OUT,
                layers: &layers,
            })
            .unwrap()
    }

    #[test]
    fn parses_its_values() {
        assert_eq!(Provoke::parse("latch-timeout"), Ok(Provoke::LatchTimeout));
        assert_eq!(Provoke::parse("pending-loss"), Ok(Provoke::PendingLoss));
        assert_eq!(Provoke::parse("replaced"), Ok(Provoke::Replaced));
        assert_eq!(Provoke::parse("caps-changed"), Ok(Provoke::CapsChanged));
        assert!(Provoke::parse("caps_changed").is_err());
        assert!(Provoke::parse("").is_err());
        assert_eq!(Provoke::default(), Provoke::Off);
    }

    #[test]
    fn the_jump_outlasts_every_timeout_in_use() {
        const { assert!(JUMP_MS > LATCH_TIMEOUT_MS) };
        const { assert!(JUMP_MS > crate::scenarios::RECOVERY_LATCH_TIMEOUT_MS) };
    }

    /// The new latch-timeout step: commit, tell the time past the timeout
    /// before the first read, then drain: the timeout comes first and the
    /// normal latch still follows.
    #[test]
    fn expiring_before_the_first_read_gives_latch_timeout_then_latched() {
        let mut engine = engine();
        engine.set_latch_timeout(Some(LATCH_TIMEOUT_MS));
        let mut skew = 0;
        engine.advance_time(5);
        let first = commit(&mut engine, 1);
        let now = expire(&mut engine, &mut skew, 6);
        assert_eq!(now, 6 + JUMP_MS);
        assert_eq!(skew, JUMP_MS);
        engine.backend_mut().vsync();
        assert_eq!(
            drain(&mut engine),
            [
                DisplayEvent::LatchTimeout {
                    output: OUT,
                    submission: first
                },
                DisplayEvent::Presented {
                    output: OUT,
                    submission: first
                },
            ]
        );
    }

    #[test]
    fn without_the_step_no_latch_timeout() {
        let mut engine = engine();
        engine.set_latch_timeout(Some(LATCH_TIMEOUT_MS));
        engine.advance_time(5);
        let first = commit(&mut engine, 1);
        engine.advance_time(6);
        engine.backend_mut().vsync();
        assert_eq!(
            drain(&mut engine),
            [DisplayEvent::Presented {
                output: OUT,
                submission: first
            }]
        );
    }

    /// The pending-at-loss path: a frame is committed, the device is lost
    /// before any event is read, and the engine reports it dropped.
    #[test]
    fn a_loss_with_a_frame_pending_drops_it() {
        let mut engine = engine();
        let first = commit(&mut engine, 1);
        engine.backend_mut().vsync();
        assert_eq!(
            pending_outcome(first, &drain(&mut engine)),
            PendingOutcome::Latched
        );
        let second = commit(&mut engine, 2);
        engine.backend_mut().lose_device();
        let events = drain(&mut engine);
        assert_eq!(pending_outcome(second, &events), PendingOutcome::Dropped);
        assert!(events.contains(&DisplayEvent::DeviceLost));
    }

    #[test]
    fn a_flip_that_wins_reports_latched_and_the_reason_says_so() {
        let mut engine = engine();
        let sub = commit(&mut engine, 1);
        engine.backend_mut().vsync();
        engine.backend_mut().lose_device();
        let outcome = pending_outcome(sub, &drain(&mut engine));
        assert_eq!(outcome, PendingOutcome::Latched);
        assert!(pending_reason(outcome).contains("latched"));
        assert!(pending_reason(PendingOutcome::Dropped).contains("dropped"));
        assert_eq!(pending_outcome(sub, &[]), PendingOutcome::Unseen);
        assert!(pending_reason(PendingOutcome::Unseen).contains("neither"));
    }
}
