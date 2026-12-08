//! The step of `revoke` just before the lessor revokes: take the events
//! that earlier frames left queued, so that the window after the
//! revocation holds only what the revocation caused.
//!
//! [`Session::wait_presented`] stops at the awaited `Presented` and keeps
//! the events that followed it in the same batch (often the `Released` of
//! the buffer the frame replaced) for the next [`Session::drain`]. Without
//! this step, `revoke` read them in its window after the revocation and
//! counted a buffer that was not on screen as released by the loss.

use composition_core::DisplayEvent;

use crate::session::Session;

/// What [`drain_then_revoke`] needs: the harness's [`Session`], or a fake
/// engine in tests.
pub trait Revocable {
    /// Takes every display event available now, queued ones first.
    fn drain(&mut self) -> Result<Vec<DisplayEvent>, String>;
    /// Revokes the lease.
    fn revoke(&mut self) -> Result<(), String>;
}

impl Revocable for Session {
    fn drain(&mut self) -> Result<Vec<DisplayEvent>, String> {
        Session::drain(self)
    }

    fn revoke(&mut self) -> Result<(), String> {
        Session::revoke(self)
    }
}

/// Number of `Released` events in `events`.
pub fn releases(events: &[DisplayEvent]) -> u32 {
    let n = events
        .iter()
        .filter(|e| matches!(e, DisplayEvent::Released { .. }))
        .count();
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Drains the events of earlier frames, then calls `between` with the
/// number of releases among them (before anything else is committed, so
/// that `--provoke pending-loss` still commits a frame whose events are
/// never read), then revokes. Returns what `between` returned.
pub fn drain_then_revoke<S: Revocable, T>(
    s: &mut S,
    between: impl FnOnce(&mut S, u32) -> Result<T, String>,
) -> Result<T, String> {
    let drained = releases(&s.drain()?);
    let value = between(s, drained)?;
    s.revoke()?;
    Ok(value)
}

/// `--pre-revoke-ms`: calls `step` (one more committed frame) until `ms`
/// milliseconds have passed, and returns how many times it ran. `ms` 0 does
/// nothing, so the default run is unchanged. `stop` is asked before each
/// step: `Err` from it (a SIGTERM) ends the hold at once and is returned,
/// as it is anywhere else in the run.
pub fn hold_committing(
    ms: u64,
    stop: impl Fn() -> Result<(), String>,
    mut step: impl FnMut() -> Result<(), String>,
) -> Result<u32, String> {
    let mut steps = 0u32;
    if ms == 0 {
        return Ok(steps);
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(ms);
    while std::time::Instant::now() < deadline {
        stop()?;
        step()?;
        steps = steps.saturating_add(1);
    }
    Ok(steps)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::VecDeque;

    use super::*;
    use crate::session::split_at_end;
    use composition_core::{
        BlendMode, BufferId, BufferInfo, Capabilities, Engine, FormatModifier, Frame, Layer,
        Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size,
        SubmissionId, Zpos,
    };
    use composition_fake::FakeBackend;

    const OUT: OutputId = OutputId(0);
    const FULL: Rect = Rect::new(0, 0, 640, 480);

    /// A fake engine whose queue behaves as [`Session`]'s: `drain` returns
    /// the kept events first, and `wait_presented` keeps what follows the
    /// awaited `Presented` (both through [`split_at_end`], as the session).
    pub(crate) struct Fake {
        pub(crate) engine: Engine<FakeBackend>,
        pub(crate) pending: VecDeque<DisplayEvent>,
    }

    impl Revocable for Fake {
        fn drain(&mut self) -> Result<Vec<DisplayEvent>, String> {
            let mut events: Vec<DisplayEvent> = self.pending.drain(..).collect();
            while let Some(event) = self.engine.poll_event().map_err(|e| format!("{e:?}"))? {
                events.push(event);
            }
            Ok(events)
        }

        fn revoke(&mut self) -> Result<(), String> {
            self.engine.backend_mut().lose_device();
            Ok(())
        }
    }

    impl Fake {
        pub(crate) fn new() -> Self {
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
            Self {
                engine,
                pending: VecDeque::new(),
            }
        }

        /// One frame of `buffer`, latched at the next vblank, read as
        /// `Session::present` reads it (through `wait_presented`).
        pub(crate) fn show(&mut self, buffer: u32) -> Vec<DisplayEvent> {
            let id = BufferId(buffer);
            // The scenario's `prepare`: the buffer must be idle again.
            assert_eq!(
                self.engine.buffer_state(id),
                Some(composition_core::BufferState::Ready)
            );
            let layers = [Layer::new(id, FULL, FULL, 0)];
            let submission: SubmissionId = self
                .engine
                .present(&Frame {
                    output: OUT,
                    layers: &layers,
                })
                .unwrap();
            self.engine.backend_mut().vsync();
            let batch = Revocable::drain(self).unwrap();
            let (taken, rest, end) = split_at_end(batch, submission);
            self.pending.extend(rest);
            assert_eq!(end, Some(Ok(())));
            taken
        }
    }

    /// A4 on a fake: frames rotate two buffers, the lease is revoked, and
    /// the window after it must hold only the on-screen buffer's release.
    /// Before the drain, the replaced buffer's `Released`, kept back by
    /// `wait_presented`, landed in that window.
    #[test]
    fn the_window_after_the_revocation_holds_no_earlier_release() {
        let mut fake = Fake::new();
        let mut releases_before = 0;
        for n in 0..4u32 {
            releases_before += releases(&fake.show(1 + n % 2));
        }
        // The last frame showed buffer 2 and replaced buffer 1, whose
        // release followed the awaited `Presented` and was kept back.
        assert!(
            fake.pending.contains(&DisplayEvent::Released {
                buffer: BufferId(1)
            }),
            "the fake must keep a release back as the session does: {:?}",
            fake.pending
        );
        let on_screen = [BufferId(2)];
        drain_then_revoke(&mut fake, |_, drained| {
            releases_before += drained;
            Ok(())
        })
        .unwrap();

        let window = Revocable::drain(&mut fake).unwrap();
        let released: Vec<BufferId> = window
            .iter()
            .filter_map(|e| match e {
                DisplayEvent::Released { buffer } => Some(*buffer),
                _ => None,
            })
            .collect();
        assert_eq!(
            window
                .iter()
                .filter(|e| **e == DisplayEvent::DeviceLost)
                .count(),
            1,
            "{window:?}"
        );
        assert_eq!(released, on_screen, "window after the revoke: {window:?}");
        // Frames 1..3 each replaced one buffer, and each release is counted
        // before the revocation.
        assert_eq!(releases_before, 3);
    }

    /// `between` runs after the drain and before the revocation, and gets
    /// the drained release count.
    #[test]
    fn between_sees_the_drained_count_before_the_revocation() {
        let mut fake = Fake::new();
        fake.show(1);
        fake.show(2);
        let seen = drain_then_revoke(&mut fake, |f, drained| {
            assert!(f.pending.is_empty());
            assert!(
                !f.engine.capabilities().outputs.is_empty(),
                "not revoked yet"
            );
            Ok(drained)
        })
        .unwrap();
        assert_eq!(seen, 1);
    }

    #[test]
    fn counts_releases_only() {
        let events = [
            DisplayEvent::Released {
                buffer: BufferId(1),
            },
            DisplayEvent::DeviceLost,
            DisplayEvent::Released {
                buffer: BufferId(2),
            },
        ];
        assert_eq!(releases(&events), 2);
        assert_eq!(releases(&[]), 0);
    }

    #[test]
    fn zero_ms_runs_no_step_and_asks_no_stop() {
        let steps = hold_committing(0, || Err("stop".into()), || Err("step".into()));
        assert_eq!(steps, Ok(0));
    }

    #[test]
    fn the_hold_steps_until_its_time_is_up() {
        let started = std::time::Instant::now();
        let steps = hold_committing(
            50,
            || Ok(()),
            || {
                std::thread::sleep(std::time::Duration::from_millis(5));
                Ok(())
            },
        )
        .unwrap();
        assert!(steps >= 2, "{steps}");
        assert!(started.elapsed() >= std::time::Duration::from_millis(50));
    }

    #[test]
    fn a_stop_ends_the_hold_with_its_error() {
        let n = std::cell::Cell::new(0);
        let started = std::time::Instant::now();
        let ended = hold_committing(
            3_600_000,
            || {
                if n.get() >= 3 {
                    Err("stopped".into())
                } else {
                    Ok(())
                }
            },
            || {
                n.set(n.get() + 1);
                Ok(())
            },
        );
        assert_eq!(ended, Err("stopped".to_string()));
        assert_eq!(n.get(), 3);
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
    }

    #[test]
    fn a_failing_step_ends_the_hold() {
        let ended = hold_committing(3_600_000, || Ok(()), || Err("commit".into()));
        assert_eq!(ended, Err("commit".to_string()));
    }
}
