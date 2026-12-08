//! A harness-owned [`DisplayBackend`] wrapper for `--provoke replaced` and
//! `--provoke caps-changed`.
//!
//! [`Provoked`] passes every call to the backend it wraps (the DRM backend
//! in a run, a fake in the tests) and adds two things the harness turns on
//! for one step of a run, never by default:
//!
//! * a **replace claim** ([`Provoked::set_replace_claim`]): while it is on,
//!   [`DisplayBackend::capabilities`] reports `replace_pending = true`
//!   whatever the wrapped backend says. The engine reads the capabilities
//!   again on [`Engine::probe`], and with the claim it lets a second commit
//!   reach the backend while the first is still pending, instead of
//!   refusing it itself (`PresentError::Busy`). What the hardware does with
//!   that commit is its own answer: it takes it (the engine then drops the
//!   pending frame, `dropped reason=replaced`), or it refuses it (a DRM
//!   driver with `EBUSY`, `commit result=backend.busy`). The claim is
//!   harness-injected: it says nothing about what the driver supports.
//! * a **capability change** ([`Provoked::arm_caps_change`]): the next
//!   [`DisplayBackend::poll_event`] returns
//!   [`BackendEvent::CapabilitiesChanged`] once, ahead of the wrapped
//!   backend's events. The engine reacts as to any capability change: it
//!   reads the capabilities again, makes earlier plans stale and reports
//!   `DisplayEvent::CapabilitiesChanged` (traced as `caps_changed`). The
//!   change is harness-injected, not DRM-originated: the capabilities the
//!   wrapper reports afterwards are the wrapped backend's, unchanged.
//!
//! The module uses `composition_core` only, so that the host tests can
//! include it with a fake backend.

use core::ops::{Deref, DerefMut};

use composition_core::{
    BackendError, BackendEvent, BufferId, Capabilities, DisplayBackend, DisplayEvent, Engine,
    Error, Frame, Plan, PresentError, ReadyToken, SubmissionId, Trace,
};

/// Where the one capability change of a run stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum CapsChange {
    /// Not asked for.
    #[default]
    Idle,
    /// Asked for: the next `poll_event` reports it.
    Armed,
    /// Reported; never again on this wrapper.
    Sent,
}

/// A display backend with the harness's provoking switches.
#[derive(Debug)]
pub struct Provoked<B> {
    inner: B,
    replace_claim: bool,
    caps_change: CapsChange,
}

impl<B> Provoked<B> {
    /// Wraps `inner` with both switches off: it then behaves exactly as
    /// `inner`.
    pub fn new(inner: B) -> Self {
        Self {
            inner,
            replace_claim: false,
            caps_change: CapsChange::Idle,
        }
    }

    /// Turns the replace claim on or off. The engine sees it only once it
    /// reads the capabilities again ([`Engine::probe`]).
    pub fn set_replace_claim(&mut self, on: bool) {
        self.replace_claim = on;
    }

    /// Asks for the one capability change of this wrapper. Returns `false`
    /// if it was asked for before (it is made once).
    pub fn arm_caps_change(&mut self) -> bool {
        if self.caps_change == CapsChange::Idle {
            self.caps_change = CapsChange::Armed;
            true
        } else {
            false
        }
    }

    /// Whether the capability change was handed to the engine.
    pub fn caps_change_sent(&self) -> bool {
        self.caps_change == CapsChange::Sent
    }
}

impl<B> Deref for Provoked<B> {
    type Target = B;

    fn deref(&self) -> &B {
        &self.inner
    }
}

impl<B> DerefMut for Provoked<B> {
    fn deref_mut(&mut self) -> &mut B {
        &mut self.inner
    }
}

impl<B: DisplayBackend> DisplayBackend for Provoked<B> {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        self.inner.capabilities(caps);
        if self.replace_claim {
            caps.replace_pending = true;
        }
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
        self.inner.commit(submission, frame, plan)
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        if self.caps_change == CapsChange::Armed {
            self.caps_change = CapsChange::Sent;
            return Some(BackendEvent::CapabilitiesChanged);
        }
        self.inner.poll_event()
    }

    fn waits_for_readiness(&self) -> bool {
        self.inner.waits_for_readiness()
    }

    fn set_readiness(&mut self, buffer: BufferId, token: ReadyToken) -> Result<(), BackendError> {
        self.inner.set_readiness(buffer, token)
    }

    fn clear_readiness(&mut self, buffer: BufferId) {
        self.inner.clear_readiness(buffer);
    }

    fn readiness_failed(&mut self, token: ReadyToken) {
        self.inner.readiness_failed(token);
    }
}

/// Two commits made back to back for `--provoke replaced`.
#[derive(Debug)]
pub struct BackToBack {
    /// The first submission (pending when the second was committed, unless
    /// it latched in between).
    pub first: SubmissionId,
    /// What the engine returned for the second commit.
    pub second: Result<SubmissionId, Error>,
}

/// Commits `a`, then at once `b`, with the replace claim on, so that `b`
/// reaches the backend while `a` may still be pending. Both frames are
/// validated before either is committed, to keep the two commits as close
/// as possible. The claim is turned off again before this returns, and the
/// engine has read the capabilities without it.
///
/// An error validating either frame, or committing `a`, is returned as it
/// is; the second commit's result is in [`BackToBack::second`].
pub fn commit_back_to_back<B: DisplayBackend, T: Trace>(
    engine: &mut Engine<Provoked<B>, T>,
    a: &Frame<'_>,
    b: &Frame<'_>,
) -> Result<BackToBack, Error> {
    engine.backend_mut().set_replace_claim(true);
    engine.probe();
    let result = (|| {
        let plan_a = engine.validate(a)?;
        let plan_b = engine.validate(b)?;
        let first = engine.commit(a, &plan_a)?;
        let second = engine.commit(b, &plan_b);
        Ok(BackToBack { first, second })
    })();
    engine.backend_mut().set_replace_claim(false);
    engine.probe();
    result
}

/// What became of `--provoke replaced`'s second commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplaceOutcome {
    /// The backend took the second commit and the engine dropped the first
    /// (`dropped reason=replaced`).
    DroppedReplaced,
    /// The backend refused the second commit as busy (`EBUSY` from a DRM
    /// driver; `commit result=backend.busy`).
    CommitBusy,
    /// The engine refused the second commit itself (`present.busy`): the
    /// replace claim did not reach it.
    EngineBusy,
    /// The first commit latched before the second was committed: nothing
    /// was left to replace.
    FirstLatched,
    /// Anything else, described.
    Other(String),
}

impl ReplaceOutcome {
    /// The `outcome=` word of the record.
    pub fn word(&self) -> &'static str {
        match self {
            ReplaceOutcome::DroppedReplaced => "dropped_replaced",
            ReplaceOutcome::CommitBusy => "commit_err_busy",
            ReplaceOutcome::EngineBusy => "engine_busy",
            ReplaceOutcome::FirstLatched => "first_latched",
            ReplaceOutcome::Other(_) => "other",
        }
    }

    /// Whether this is an answer of the hardware the scenario accepts: the
    /// replace, the busy refusal, or the first frame latching first. The
    /// engine refusing by itself, or anything else, is not.
    pub fn accepted(&self) -> bool {
        matches!(
            self,
            ReplaceOutcome::DroppedReplaced
                | ReplaceOutcome::CommitBusy
                | ReplaceOutcome::FirstLatched
        )
    }

    /// The sentence the scenario's reason carries.
    pub fn reason(&self) -> String {
        match self {
            ReplaceOutcome::DroppedReplaced => {
                "the second commit replaced the pending first: dropped(replaced)".into()
            }
            ReplaceOutcome::CommitBusy => {
                "the backend refused the second commit while the first was pending: \
                 commit_err busy"
                    .into()
            }
            ReplaceOutcome::EngineBusy => {
                "the engine refused the second commit itself (present.busy); \
                 the replace claim did not reach it"
                    .into()
            }
            ReplaceOutcome::FirstLatched => {
                "the first commit latched before the second was committed; \
                 nothing to replace"
                    .into()
            }
            ReplaceOutcome::Other(text) => format!("unexpected: {text}"),
        }
    }
}

/// Classifies a back-to-back attempt from its result and the display events
/// read after it (until the second, or with a refused second the first,
/// ended).
pub fn classify(attempt: &BackToBack, events: &[DisplayEvent]) -> ReplaceOutcome {
    let second = match &attempt.second {
        Ok(second) => *second,
        Err(Error::Backend(BackendError::Busy)) => return ReplaceOutcome::CommitBusy,
        Err(Error::Present(PresentError::Busy(_))) => return ReplaceOutcome::EngineBusy,
        Err(other) => return ReplaceOutcome::Other(format!("second commit: {other:?}")),
    };
    let first = attempt.first;
    let mut first_end = None;
    for event in events {
        match *event {
            DisplayEvent::Dropped { submission, .. } if submission == first => {
                first_end.get_or_insert(ReplaceOutcome::DroppedReplaced);
            }
            DisplayEvent::Presented { submission, .. } if submission == first => {
                first_end.get_or_insert(ReplaceOutcome::FirstLatched);
            }
            DisplayEvent::DeviceLost => {
                first_end.get_or_insert(ReplaceOutcome::Other("device lost".into()));
            }
            _ => {}
        }
    }
    first_end.unwrap_or_else(|| {
        ReplaceOutcome::Other(format!(
            "neither dropped nor latched: submission {} (second {})",
            first.0, second.0
        ))
    })
}

/// What `--provoke caps-changed` saw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CapsOutcome {
    /// `DisplayEvent::CapabilitiesChanged` events read after the change was
    /// armed.
    pub seen: usize,
    /// Whether a frame planned again afterwards latched.
    pub relatched: bool,
}

impl CapsOutcome {
    /// From the events read after arming, and the re-planned frame.
    pub fn new(events: &[DisplayEvent], relatched: bool) -> Self {
        Self {
            seen: events
                .iter()
                .filter(|e| **e == DisplayEvent::CapabilitiesChanged)
                .count(),
            relatched,
        }
    }

    /// The `outcome=` word of the record.
    pub fn word(&self) -> &'static str {
        match (self.seen, self.relatched) {
            (1, true) => "caps_changed_seen",
            (0, _) => "caps_changed_not_seen",
            (1, false) => "caps_changed_no_relatch",
            _ => "caps_changed_repeated",
        }
    }

    /// One change seen, and the engine planned and latched a frame after it.
    pub fn accepted(&self) -> bool {
        self.seen == 1 && self.relatched
    }

    /// The sentence the scenario's reason carries.
    pub fn reason(&self) -> String {
        let label = "harness-injected, not DRM-originated";
        match (self.seen, self.relatched) {
            (1, true) => {
                format!("caps_changed reported once ({label}), the re-planned frame latched")
            }
            (1, false) => {
                format!("caps_changed reported once ({label}), the re-planned frame did not latch")
            }
            (n, _) => format!("caps_changed reported {n} times ({label}), expected once"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use composition_core::OutputId;

    #[test]
    fn outcome_words_and_acceptance() {
        assert!(ReplaceOutcome::DroppedReplaced.accepted());
        assert!(ReplaceOutcome::CommitBusy.accepted());
        assert!(ReplaceOutcome::FirstLatched.accepted());
        assert!(!ReplaceOutcome::EngineBusy.accepted());
        assert!(!ReplaceOutcome::Other("x".into()).accepted());
        assert_eq!(ReplaceOutcome::CommitBusy.word(), "commit_err_busy");
        assert!(ReplaceOutcome::Other("x".into()).reason().contains('x'));
    }

    #[test]
    fn classify_reads_the_errors() {
        let attempt = |second| BackToBack {
            first: SubmissionId(1),
            second,
        };
        assert_eq!(
            classify(&attempt(Err(Error::Backend(BackendError::Busy))), &[]),
            ReplaceOutcome::CommitBusy
        );
        assert_eq!(
            classify(
                &attempt(Err(Error::Present(PresentError::Busy(OutputId(0))))),
                &[]
            ),
            ReplaceOutcome::EngineBusy
        );
        assert_eq!(
            classify(&attempt(Err(Error::Backend(BackendError::Rejected))), &[]).word(),
            "other"
        );
        assert_eq!(classify(&attempt(Ok(SubmissionId(2))), &[]).word(), "other");
    }

    #[test]
    fn caps_words() {
        let one = [DisplayEvent::CapabilitiesChanged];
        assert_eq!(CapsOutcome::new(&one, true).word(), "caps_changed_seen");
        assert!(CapsOutcome::new(&one, true).accepted());
        assert!(!CapsOutcome::new(&one, false).accepted());
        assert!(!CapsOutcome::new(&[], true).accepted());
        assert!(CapsOutcome::new(&one, true)
            .reason()
            .contains("harness-injected"));
    }
}
