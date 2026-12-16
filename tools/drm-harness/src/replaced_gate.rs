//! `replaced-gate`: an engine-made `dropped reason=replaced` on a DRM
//! driver that refuses a second nonblocking commit (`EBUSY`) and on a
//! kernel without `sw_sync` or vgem.
//!
//! The engine traces `DropReason::Replaced` in two places
//! (`crates/composition-core/src/engine.rs`): when a commit replaces a
//! pending submission (`Engine::commit`, `submit_with`), and when a
//! readiness failure or timeout withdraws a submission that is still waiting
//! for its readiness token (`fail_readiness`). The first needs the backend
//! to take a second commit while one is pending; vc4 and rockchip refuse it
//! (`--provoke replaced` gives `outcome=commit_err_busy`). The second needs
//! a submission the backend holds unlatched while its token is pending; the
//! DRM backend can only hold one behind a kernel fence (`IN_FENCE_FD`), and
//! a fence the caller holds and never signals needs `sw_sync` or vgem.
//!
//! [`Gated`] is the second route without a kernel fence. It wraps the
//! backend and, once the harness asks it for a token ([`Gated::new_token`]),
//! waits for readiness in software: a frame showing a buffer whose gate
//! token is pending is held here, not given to the wrapped backend. If the
//! token signals ([`composition_core::Engine::readiness_signalled`]) the
//! held frame is committed to the wrapped backend then; if it fails
//! ([`composition_core::Engine::readiness_failed`]) or times out
//! ([`composition_core::Engine::set_readiness_timeout`] and
//! [`composition_core::Engine::advance_time`]), the engine withdraws the
//! submission, reports it `Dropped` (traced `reason=replaced`) and releases
//! its buffers, and the held frame is forgotten. The withdrawn frame never
//! reached DRM, so nothing can latch it later and no second commit is ever
//! made while one is pending: the driver's `EBUSY` does not come into it.
//!
//! The drop is made by the engine's own readiness bookkeeping; the gate
//! and its token are harness-provided (the client side of
//! `finish_write_pending`), not a DRM or kernel fence. Without a gate token
//! the wrapper is the wrapped backend unchanged, so the default runs do not
//! change.
//!
//! The module uses `composition_core` and the harness's
//! [`crate::provoked_backend`] only, so that the host tests can include it
//! with a fake backend.

use core::ops::{Deref, DerefMut};

use composition_core::{
    BackendError, BackendEvent, BufferId, Capabilities, DisplayBackend, DisplayEvent, Engine,
    Error, Frame, Layer, OutputId, Plan, ReadyToken, SubmissionId, Trace,
};

use crate::provoked_backend::Provoked;

/// Gate tokens are numbered from here, far above the DRM backend's own
/// imported-fence tokens (a counter from 1), so the two never meet.
pub const GATE_TOKEN_BASE: u64 = 1 << 63;

/// The readiness timeout of the `timeout` step, in the session's ticks
/// (milliseconds).
pub const GATE_TIMEOUT_MS: u64 = 100;

/// A gate token that has neither signalled nor failed, and the buffers the
/// engine gave it for.
#[derive(Debug)]
struct Pending {
    token: ReadyToken,
    buffers: Vec<BufferId>,
}

/// A frame held back until its gate tokens signal.
#[derive(Debug)]
struct Held {
    submission: SubmissionId,
    output: OutputId,
    layers: Vec<Layer>,
    plan: Plan,
}

impl Held {
    fn shows(&self, buffer: BufferId) -> bool {
        self.plan
            .assignments()
            .iter()
            .any(|a| self.layers.get(a.layer).is_some_and(|l| l.buffer == buffer))
    }
}

/// A display backend with a software readiness gate (see the module).
#[derive(Debug)]
pub struct Gated<B> {
    inner: B,
    /// Set by the first [`Gated::new_token`]; until then every call goes to
    /// the wrapped backend unchanged.
    armed: bool,
    next_token: u64,
    pending: Vec<Pending>,
    held: Option<Held>,
    /// Submissions held here and withdrawn by a readiness failure or
    /// timeout: never given to the wrapped backend.
    withdrawn: Vec<SubmissionId>,
    /// What the wrapped backend said to a held frame committed after its
    /// token signalled, if it refused it.
    late_error: Option<BackendError>,
}

impl<B> Gated<B> {
    /// Wraps `inner`, gate off.
    pub fn new(inner: B) -> Self {
        Self {
            inner,
            armed: false,
            next_token: 0,
            pending: Vec::new(),
            held: None,
            withdrawn: Vec::new(),
            late_error: None,
        }
    }

    /// A new gate token for `Engine::finish_write_pending`; turns the gate
    /// on for the rest of the wrapper's life.
    pub fn new_token(&mut self) -> ReadyToken {
        self.armed = true;
        self.next_token += 1;
        let token = ReadyToken(GATE_TOKEN_BASE + self.next_token);
        self.pending.push(Pending {
            token,
            buffers: Vec::new(),
        });
        token
    }

    /// Whether `token` is one of this gate's.
    pub fn is_gate_token(token: ReadyToken) -> bool {
        token.0 > GATE_TOKEN_BASE
    }

    /// Submissions withdrawn while held: they never reached the wrapped
    /// backend.
    pub fn withdrawn(&self) -> &[SubmissionId] {
        &self.withdrawn
    }

    /// The wrapped backend's refusal of a held frame committed after its
    /// token signalled.
    pub fn late_error(&self) -> Option<BackendError> {
        self.late_error
    }

    fn gated(&self, buffer: BufferId) -> bool {
        self.pending.iter().any(|p| p.buffers.contains(&buffer))
    }
}

impl<B: DisplayBackend> Gated<B> {
    /// Commits the held frame once none of its buffers waits for a gate
    /// token any more.
    fn release_held(&mut self) {
        let Some(held) = self.held.as_ref() else {
            return;
        };
        if held
            .layers
            .iter()
            .any(|l| held.shows(l.buffer) && self.gated(l.buffer))
        {
            return;
        }
        let held = self.held.take().expect("checked above");
        let frame = Frame {
            output: held.output,
            layers: &held.layers,
        };
        if let Err(error) = self.inner.commit(held.submission, &frame, &held.plan) {
            self.late_error = Some(error);
        }
    }
}

impl<B> Deref for Gated<B> {
    type Target = B;

    fn deref(&self) -> &B {
        &self.inner
    }
}

impl<B> DerefMut for Gated<B> {
    fn deref_mut(&mut self) -> &mut B {
        &mut self.inner
    }
}

impl<B: DisplayBackend> DisplayBackend for Gated<B> {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        self.inner.capabilities(caps);
    }

    fn check(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
        self.inner.check(frame, plan)
    }

    fn commit(
        &mut self,
        submission: SubmissionId,
        frame: &Frame<'_>,
        plan: &Plan,
    ) -> Result<(), BackendError> {
        let gated = plan
            .assignments()
            .iter()
            .filter_map(|a| frame.layers.get(a.layer))
            .any(|l| self.gated(l.buffer));
        if !gated {
            return self.inner.commit(submission, frame, plan);
        }
        if self.held.is_some() {
            // The engine refuses a second submission while one is pending
            // (the wrapped backend does not replace); this is not reached.
            return Err(BackendError::Busy);
        }
        self.held = Some(Held {
            submission,
            output: frame.output,
            layers: frame.layers.to_vec(),
            plan: *plan,
        });
        Ok(())
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.inner.poll_event()
    }

    fn waits_for_readiness(&self) -> bool {
        self.armed || self.inner.waits_for_readiness()
    }

    fn set_readiness(&mut self, buffer: BufferId, token: ReadyToken) -> Result<(), BackendError> {
        if !Self::is_gate_token(token) {
            return self.inner.set_readiness(buffer, token);
        }
        let Some(entry) = self.pending.iter_mut().find(|p| p.token == token) else {
            return Err(BackendError::Rejected);
        };
        if !entry.buffers.contains(&buffer) {
            entry.buffers.push(buffer);
        }
        Ok(())
    }

    fn clear_readiness(&mut self, buffer: BufferId) {
        if !self.gated(buffer) {
            self.inner.clear_readiness(buffer);
            return;
        }
        for entry in &mut self.pending {
            entry.buffers.retain(|b| *b != buffer);
        }
        self.pending.retain(|p| !p.buffers.is_empty());
        self.release_held();
    }

    fn readiness_failed(&mut self, token: ReadyToken) {
        if !Self::is_gate_token(token) {
            self.inner.readiness_failed(token);
            return;
        }
        let Some(index) = self.pending.iter().position(|p| p.token == token) else {
            return;
        };
        let entry = self.pending.swap_remove(index);
        let withdrawn = self
            .held
            .as_ref()
            .is_some_and(|h| entry.buffers.iter().any(|b| h.shows(*b)));
        if withdrawn {
            if let Some(held) = self.held.take() {
                self.withdrawn.push(held.submission);
            }
        }
    }
}

/// How the gated submission is made to fail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// The engine's readiness timeout runs out (`set_readiness_timeout`,
    /// `advance_time`): the engine decides the drop from the time it is
    /// told.
    Timeout,
    /// The client declares the token failed (`readiness_failed`).
    Failed,
}

impl Route {
    /// For the records.
    pub fn word(self) -> &'static str {
        match self {
            Route::Timeout => "timeout",
            Route::Failed => "failed",
        }
    }
}

/// The engine of a harness session, with the gate under the provoking
/// wrapper.
pub type GateEngine<B, T> = Engine<Provoked<Gated<B>>, T>;

/// Rewrites `buffer` as pending on a new gate token and commits `frame`
/// (which must show `buffer`). The engine holds the submission as waiting
/// for readiness; the gate holds the frame. Returns the submission and the
/// token.
pub fn commit_gated<B: DisplayBackend, T: Trace>(
    engine: &mut GateEngine<B, T>,
    frame: &Frame<'_>,
    buffer: BufferId,
) -> Result<(SubmissionId, ReadyToken), Error> {
    let token = engine.backend_mut().new_token();
    engine.begin_write(buffer)?;
    engine.finish_write_pending(buffer, token)?;
    let plan = engine.validate(frame)?;
    let submission = engine.commit(frame, &plan)?;
    Ok((submission, token))
}

/// What became of a gated submission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GateOutcome {
    /// The engine dropped it (`dropped reason=replaced`) and released the
    /// gated buffer, and it never reached the wrapped backend.
    DroppedReplaced,
    /// It latched: the gate let it through.
    Latched,
    /// Dropped, but something is off (the reason given).
    Other(String),
    /// Neither dropped nor latched in the events seen.
    Unseen,
}

impl GateOutcome {
    /// Judges `submission` from the events seen and the gate's record.
    pub fn new<B>(
        gate: &Gated<B>,
        submission: SubmissionId,
        buffer: BufferId,
        events: &[DisplayEvent],
    ) -> Self {
        let mut dropped_at = None;
        for (index, event) in events.iter().enumerate() {
            match *event {
                DisplayEvent::Presented { submission: s, .. } if s == submission => {
                    return GateOutcome::Latched;
                }
                DisplayEvent::Dropped { submission: s, .. } if s == submission => {
                    dropped_at = Some(index);
                    break;
                }
                _ => {}
            }
        }
        let Some(at) = dropped_at else {
            return GateOutcome::Unseen;
        };
        let released = events[at..].contains(&DisplayEvent::Released { buffer });
        if !released {
            return GateOutcome::Other(format!("buffer {} not released", buffer.0));
        }
        if !gate.withdrawn().contains(&submission) {
            return GateOutcome::Other("the gate did not withdraw it".into());
        }
        GateOutcome::DroppedReplaced
    }

    /// For the records.
    pub fn word(&self) -> &'static str {
        match self {
            GateOutcome::DroppedReplaced => "dropped_replaced",
            GateOutcome::Latched => "latched",
            GateOutcome::Other(_) => "other",
            GateOutcome::Unseen => "unseen",
        }
    }

    /// Whether the step gave what it is for.
    pub fn accepted(&self) -> bool {
        *self == GateOutcome::DroppedReplaced
    }
}
