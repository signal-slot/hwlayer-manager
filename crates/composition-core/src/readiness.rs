//! Readiness tokens for buffers whose content completes asynchronously.
//!
//! A producer that hands over a buffer before its writes have completed (a
//! GPU job, a DMA transfer, a camera frame) finishes the write with a
//! [`ReadyToken`] instead of declaring the content complete
//! ([`crate::Engine::finish_write_pending`]). The token names "a thing a
//! backend knows how to wait for": a `sync_file` descriptor number on Linux,
//! an index into a flag table on an MCU. The core never interprets it; it
//! stores one token per buffer and hands it to the backend with the frame.
//!
//! While the token is pending, a frame using the buffer is refused with
//! [`crate::PresentError::BufferNotReady`] unless the backend says it waits
//! for readiness itself ([`crate::DisplayBackend::waits_for_readiness`]).
//! The pending state ends when:
//!
//! - the client reports the token signalled
//!   ([`crate::Engine::readiness_signalled`]): the buffer is plainly ready;
//! - a waiting backend latches a submission showing the buffer: it waited,
//!   so the content was complete;
//! - the client reports the token failed ([`crate::Engine::readiness_failed`])
//!   or the readiness timeout expires
//!   ([`crate::Engine::set_readiness_timeout`]): the buffer is refused until
//!   it is written again, and a submission a waiting backend still holds for
//!   it is reported as [`crate::DisplayEvent::Dropped`];
//! - the buffer is written again ([`crate::Engine::begin_write`]) or
//!   unregistered.
//!
//! A signal that arrives after the failure or timeout changes nothing.
//!
//! # Failure, timeout and latch
//!
//! A failure or timeout and the backend's latch can race: the backend may
//! latch a submission waiting on the token (the token signalled at the
//! backend) before the engine has polled that latch. The rule is that the
//! latch the backend has already reported wins, so that the events always
//! match what is scanned out:
//!
//! - Before a failure or timeout withdraws a submission a waiting backend
//!   holds, the engine first records the latches the backend has queued.
//!   A submission found latched is reported [`crate::DisplayEvent::Presented`]
//!   and follows the normal latched and released lifecycle; its buffers'
//!   readiness ends as for any latch, so the failure or timeout no longer
//!   applies to them.
//! - Only a submission still unlatched is withdrawn and reported
//!   [`crate::DisplayEvent::Dropped`], once; the backend is then told
//!   ([`crate::DisplayBackend::readiness_failed`]) and must never latch it.
//!   A latch it still reports for that submission breaks this contract and
//!   is reported as [`crate::PresentError::UnexpectedLatch`], since the
//!   dropped frame's buffers have already been released.
//! - A frame the engine refused before submitting it (a backend that does
//!   not wait for readiness) never reaches the backend, so nothing can
//!   latch it.
//!
//! # Example: a pending buffer refuses submit until it signals
//!
//! ```rust
//! # use composition_core::*;
//! # struct Backend(Option<SubmissionId>);
//! # impl DisplayBackend for Backend {
//! #     fn capabilities(&mut self, caps: &mut Capabilities) {
//! #         let argb = PixelFormat::fourcc(b"AR24");
//! #         let _ = caps.outputs.push(OutputCaps {
//! #             id: OutputId(0),
//! #             size: Size { width: 64, height: 64 },
//! #             refresh_mhz: 60_000,
//! #         });
//! #         let mut plane = PlaneCaps {
//! #             outputs: 1,
//! #             blend_modes: BlendMode::Opaque.mask(),
//! #             transforms: Transform::Normal.mask(),
//! #             ..PlaneCaps::default()
//! #         };
//! #         let _ = plane.formats.push(FormatModifier::linear(argb));
//! #         let _ = caps.planes.push(plane);
//! #     }
//! #     fn check(&mut self, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> { Ok(()) }
//! #     fn commit(&mut self, id: SubmissionId, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
//! #         self.0 = Some(id);
//! #         Ok(())
//! #     }
//! #     fn poll_event(&mut self) -> Option<BackendEvent> {
//! #         self.0.take().map(|submission| BackendEvent::Latched { output: OutputId(0), submission })
//! #     }
//! # }
//! # let info = BufferInfo {
//! #     size: Size { width: 64, height: 64 },
//! #     format: PixelFormat::fourcc(b"AR24"),
//! #     modifier: Modifier::LINEAR,
//! # };
//! # let full = Rect { x: 0, y: 0, width: 64, height: 64 };
//! # let mut engine = Engine::new(Backend(None));
//! # let buffer = BufferId(1);
//! # engine.register_buffer(buffer, info).unwrap();
//! # engine.begin_write(buffer).unwrap();
//! # let layers = [Layer::new(buffer, full, full, 0)];
//! # let frame = Frame { output: OutputId(0), layers: &layers };
//! let token = ReadyToken(7);
//! // The producer hands the buffer over before its GPU job has finished.
//! engine.finish_write_pending(buffer, token).unwrap();
//! assert_eq!(engine.readiness(buffer), Some(ReadinessState::Pending(token)));
//!
//! // The backend does not wait for readiness itself, so the frame is refused.
//! assert_eq!(
//!     engine.present(&frame),
//!     Err(Error::Present(PresentError::BufferNotReady(buffer)))
//! );
//!
//! // The client reports the token signalled; the same frame is now accepted.
//! assert_eq!(engine.readiness_signalled(token), 1);
//! assert_eq!(engine.readiness(buffer), None);
//! let submission = engine.present(&frame).unwrap();
//! assert!(matches!(
//!     engine.poll_event(),
//!     Ok(Some(DisplayEvent::Presented { submission: s, .. })) if s == submission
//! ));
//! ```
//!
//! # Example: a failed or timed-out token is observable
//!
//! ```rust
//! # use composition_core::*;
//! # struct Backend(Option<SubmissionId>);
//! # impl DisplayBackend for Backend {
//! #     fn capabilities(&mut self, caps: &mut Capabilities) {
//! #         let argb = PixelFormat::fourcc(b"AR24");
//! #         let _ = caps.outputs.push(OutputCaps {
//! #             id: OutputId(0),
//! #             size: Size { width: 64, height: 64 },
//! #             refresh_mhz: 60_000,
//! #         });
//! #         let mut plane = PlaneCaps {
//! #             outputs: 1,
//! #             blend_modes: BlendMode::Opaque.mask(),
//! #             transforms: Transform::Normal.mask(),
//! #             ..PlaneCaps::default()
//! #         };
//! #         let _ = plane.formats.push(FormatModifier::linear(argb));
//! #         let _ = caps.planes.push(plane);
//! #     }
//! #     fn check(&mut self, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> { Ok(()) }
//! #     fn commit(&mut self, id: SubmissionId, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
//! #         self.0 = Some(id);
//! #         Ok(())
//! #     }
//! #     fn poll_event(&mut self) -> Option<BackendEvent> {
//! #         self.0.take().map(|submission| BackendEvent::Latched { output: OutputId(0), submission })
//! #     }
//! # }
//! # let info = BufferInfo {
//! #     size: Size { width: 64, height: 64 },
//! #     format: PixelFormat::fourcc(b"AR24"),
//! #     modifier: Modifier::LINEAR,
//! # };
//! # let full = Rect { x: 0, y: 0, width: 64, height: 64 };
//! # let mut engine = Engine::new(Backend(None));
//! # let buffer = BufferId(1);
//! # engine.register_buffer(buffer, info).unwrap();
//! # engine.begin_write(buffer).unwrap();
//! # let layers = [Layer::new(buffer, full, full, 0)];
//! # let frame = Frame { output: OutputId(0), layers: &layers };
//! // A token the client reports as failed.
//! let token = ReadyToken(7);
//! engine.finish_write_pending(buffer, token).unwrap();
//! assert_eq!(engine.readiness_failed(token), Ok(1));
//! assert_eq!(engine.readiness(buffer), Some(ReadinessState::Failed(token)));
//! assert!(engine.present(&frame).is_err());
//! // A late signal changes nothing.
//! assert_eq!(engine.readiness_signalled(token), 0);
//! assert_eq!(engine.readiness(buffer), Some(ReadinessState::Failed(token)));
//!
//! // Writing the buffer again forgets the failure.
//! engine.begin_write(buffer).unwrap();
//! assert_eq!(engine.readiness(buffer), None);
//!
//! // A token that does not signal within the readiness timeout.
//! let token = ReadyToken(8);
//! engine.set_readiness_timeout(Some(10));
//! engine.advance_time(100);
//! engine.finish_write_pending(buffer, token).unwrap();
//! engine.advance_time(105);
//! assert_eq!(engine.readiness(buffer), Some(ReadinessState::Pending(token)));
//! engine.advance_time(110);
//! assert_eq!(engine.readiness(buffer), Some(ReadinessState::TimedOut(token)));
//! assert!(engine.present(&frame).is_err());
//! ```

use crate::fixed::FixedVec;
use crate::limits::MAX_BUFFERS;
use crate::types::BufferId;

/// An opaque name for "the content will be complete once this signals".
///
/// Chosen by the producer-side glue and meaningful only to the backend that
/// waits for it, as a [`BufferId`] is meaningful only to the backend that
/// imported the buffer. The core compares tokens for equality and nothing
/// else; several buffers may share one token.
///
/// ```rust
/// use composition_core::ReadyToken;
///
/// assert_eq!(ReadyToken(3), ReadyToken(3));
/// assert_ne!(ReadyToken(3), ReadyToken(4));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReadyToken(pub u64);

/// Readiness of a buffer that was finished with a token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReadinessState {
    /// The content is complete once the token signals.
    Pending(ReadyToken),
    /// The client reported that the token failed.
    Failed(ReadyToken),
    /// The token did not signal within the readiness timeout.
    TimedOut(ReadyToken),
}

impl ReadinessState {
    /// The token the buffer was finished with.
    ///
    /// ```rust
    /// use composition_core::{ReadinessState, ReadyToken};
    ///
    /// let t = ReadyToken(5);
    /// assert_eq!(ReadinessState::Failed(t).token(), t);
    /// ```
    pub fn token(self) -> ReadyToken {
        match self {
            Self::Pending(token) | Self::Failed(token) | Self::TimedOut(token) => token,
        }
    }

    /// Returns `true` while the token may still signal.
    ///
    /// ```rust
    /// use composition_core::{ReadinessState, ReadyToken};
    ///
    /// let t = ReadyToken(5);
    /// assert!(ReadinessState::Pending(t).is_pending());
    /// assert!(!ReadinessState::Failed(t).is_pending());
    /// assert!(!ReadinessState::TimedOut(t).is_pending());
    /// ```
    pub fn is_pending(self) -> bool {
        matches!(self, Self::Pending(_))
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ReadinessEntry {
    pub(crate) buffer: BufferId,
    pub(crate) state: ReadinessState,
    /// When the buffer was finished with the token, in the client's ticks.
    pub(crate) since: u64,
}

impl Default for ReadinessEntry {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl ReadinessEntry {
    const EMPTY: Self = Self {
        buffer: BufferId(0),
        state: ReadinessState::Pending(ReadyToken(0)),
        since: 0,
    };
}

/// One readiness entry per registered buffer that was finished with a token
/// and has not become plainly ready since. Sized like the buffer table, so
/// it never fills up.
#[derive(Clone, Debug)]
pub(crate) struct Readiness {
    entries: FixedVec<ReadinessEntry, MAX_BUFFERS>,
}

impl Readiness {
    pub(crate) const EMPTY: Self = Self {
        entries: FixedVec::empty_filled(ReadinessEntry::EMPTY),
    };

    fn index(&self, buffer: BufferId) -> Option<usize> {
        self.entries.iter().position(|e| e.buffer == buffer)
    }

    /// Readiness of `buffer`, or `None` if it has no token.
    pub(crate) fn get(&self, buffer: BufferId) -> Option<ReadinessState> {
        self.index(buffer).map(|i| self.entries[i].state)
    }

    /// Records that `buffer` is complete once `token` signals.
    pub(crate) fn set_pending(&mut self, buffer: BufferId, token: ReadyToken, now: u64) {
        let entry = ReadinessEntry {
            buffer,
            state: ReadinessState::Pending(token),
            since: now,
        };
        match self.index(buffer) {
            Some(index) => self.entries.as_mut_slice()[index] = entry,
            // One entry per registered buffer: the table cannot be full.
            None => {
                let pushed = self.entries.push(entry);
                debug_assert!(pushed.is_ok(), "readiness table overflow");
            }
        }
    }

    /// Forgets the token of `buffer`. Returns `true` if it had one.
    pub(crate) fn remove(&mut self, buffer: BufferId) -> bool {
        match self.index(buffer) {
            Some(index) => {
                self.entries.swap_remove(index);
                true
            }
            None => false,
        }
    }

    /// Buffers whose readiness is pending on `token`.
    pub(crate) fn pending_on(&self, token: ReadyToken) -> impl Iterator<Item = BufferId> + '_ {
        self.entries
            .iter()
            .filter(move |e| e.state == ReadinessState::Pending(token))
            .map(|e| e.buffer)
    }

    /// Forgets every pending entry on `token`. Returns how many there were.
    pub(crate) fn signal(&mut self, token: ReadyToken) -> usize {
        let mut count = 0;
        let mut index = 0;
        while index < self.entries.len() {
            if self.entries[index].state == ReadinessState::Pending(token) {
                self.entries.swap_remove(index);
                count += 1;
            } else {
                index += 1;
            }
        }
        count
    }

    /// Turns every pending entry on `token` into `failed`, which is
    /// [`ReadinessState::Failed`] or [`ReadinessState::TimedOut`] of the same
    /// token. Returns how many there were.
    pub(crate) fn fail(&mut self, token: ReadyToken, failed: ReadinessState) -> usize {
        let mut count = 0;
        for entry in self.entries.as_mut_slice() {
            if entry.state == ReadinessState::Pending(token) {
                entry.state = failed;
                count += 1;
            }
        }
        count
    }

    /// A token pending since at least `timeout` ticks before `now`.
    pub(crate) fn expired(&self, now: u64, timeout: u64) -> Option<ReadyToken> {
        self.entries
            .iter()
            .find(|e| e.state.is_pending() && now.saturating_sub(e.since) >= timeout)
            .map(|e| e.state.token())
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use std::vec::Vec;

    const A: BufferId = BufferId(1);
    const B: BufferId = BufferId(2);
    const T: ReadyToken = ReadyToken(7);
    const U: ReadyToken = ReadyToken(8);

    #[test]
    fn readiness_entry_is_pending_until_signalled() {
        let mut r = Readiness::EMPTY;
        assert_eq!(r.get(A), None);
        r.set_pending(A, T, 10);
        assert_eq!(r.get(A), Some(ReadinessState::Pending(T)));
        assert_eq!(r.signal(U), 0);
        assert_eq!(r.signal(T), 1);
        assert_eq!(r.get(A), None);
        // A second signal finds nothing.
        assert_eq!(r.signal(T), 0);
    }

    #[test]
    fn readiness_token_may_be_shared_by_buffers() {
        let mut r = Readiness::EMPTY;
        r.set_pending(A, T, 0);
        r.set_pending(B, T, 0);
        assert_eq!(r.pending_on(T).collect::<Vec<_>>().len(), 2);
        assert_eq!(r.fail(T, ReadinessState::Failed(T)), 2);
        assert_eq!(r.get(A), Some(ReadinessState::Failed(T)));
        assert_eq!(r.get(B), Some(ReadinessState::Failed(T)));
        assert_eq!(r.pending_on(T).count(), 0);
    }

    #[test]
    fn readiness_late_signal_after_failure_changes_nothing() {
        let mut r = Readiness::EMPTY;
        r.set_pending(A, T, 0);
        r.fail(T, ReadinessState::TimedOut(T));
        assert_eq!(r.signal(T), 0);
        assert_eq!(r.get(A), Some(ReadinessState::TimedOut(T)));
        // Only a new write clears it.
        assert!(r.remove(A));
        assert!(!r.remove(A));
        assert_eq!(r.get(A), None);
    }

    #[test]
    fn readiness_expiry_uses_the_time_of_finishing() {
        let mut r = Readiness::EMPTY;
        r.set_pending(A, T, 100);
        r.set_pending(B, U, 120);
        assert_eq!(r.expired(149, 50), None);
        assert_eq!(r.expired(150, 50), Some(T));
        r.fail(T, ReadinessState::TimedOut(T));
        assert_eq!(r.expired(150, 50), None);
        assert_eq!(r.expired(170, 50), Some(U));
    }

    #[test]
    fn readiness_new_token_replaces_the_old_one() {
        let mut r = Readiness::EMPTY;
        r.set_pending(A, T, 0);
        r.fail(T, ReadinessState::Failed(T));
        r.set_pending(A, U, 5);
        assert_eq!(r.get(A), Some(ReadinessState::Pending(U)));
        assert_eq!(r.signal(T), 0);
    }

    #[test]
    fn readiness_table_holds_one_entry_per_buffer() {
        let mut r = Readiness::EMPTY;
        for id in 0..MAX_BUFFERS as u32 {
            r.set_pending(BufferId(id), ReadyToken(u64::from(id)), 0);
        }
        // Setting an existing buffer again takes no new room.
        r.set_pending(BufferId(0), U, 0);
        assert_eq!(r.get(BufferId(0)), Some(ReadinessState::Pending(U)));
        assert_eq!(
            r.get(BufferId(MAX_BUFFERS as u32 - 1)),
            Some(ReadinessState::Pending(ReadyToken(MAX_BUFFERS as u64 - 1)))
        );
    }

    #[test]
    fn readiness_state_reports_its_token() {
        assert_eq!(ReadinessState::Pending(T).token(), T);
        assert_eq!(ReadinessState::Failed(T).token(), T);
        assert_eq!(ReadinessState::TimedOut(U).token(), U);
        assert!(ReadinessState::Pending(T).is_pending());
        assert!(!ReadinessState::Failed(T).is_pending());
    }
}
