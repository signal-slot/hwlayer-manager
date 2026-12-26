//! The composition engine for one backend.
//!
//! [`Engine`] is the API a client uses: register buffers, describe a frame,
//! and follow what happens to it through events.

use crate::backend::{BackendError, BackendEvent, DisplayBackend};
use crate::blender::{BlendError, BlendOp, Blender};
use crate::caps::Capabilities;
use crate::fixed::{FixedQueue, FixedVec};
use crate::limits::{MAX_BUFFERS, MAX_LAYERS, MAX_OUTPUTS};
use crate::planner::{self, Plan, PlanError, SearchLimits, Verdict, MAX_BLEND_SOURCES};
use crate::presentation::{BufferState, DisplayEvent, PresentError, Presentation};
use crate::readiness::{ReadinessState, ReadyToken};
use crate::trace::{DropReason, NoTrace, Trace, TraceEvent};
use crate::types::{
    BlendMode, BufferFlags, BufferId, BufferInfo, Frame, LayerMask, OutputId, Rect, SubmissionId,
    ALPHA_OPAQUE,
};

/// Why the engine refused an operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The frame cannot be mapped onto the hardware.
    Plan(PlanError),
    /// The buffer or submission lifecycle forbids the operation.
    Present(PresentError),
    /// The backend refused.
    Backend(BackendError),
    /// The plan was made before the backend's capabilities changed.
    StalePlan,
    /// The plan was made for a different frame.
    PlanMismatch,
    /// The pre-composition of the plan could not be blended: no blender was
    /// given ([`BlendError::NoBlender`], nothing written), or the blender
    /// failed (the destination is then *blended* and refused until redrawn,
    /// see [`PresentError::AlreadyBlended`]). Also the result of
    /// [`Engine::fill_buffer`]: no blender, buffers of different sizes
    /// ([`BlendError::Unsupported`], nothing written), or a failed fill (the
    /// spare is then spoiled until filled again or redrawn).
    Blend(BlendError),
}

impl From<BlendError> for Error {
    fn from(error: BlendError) -> Self {
        Error::Blend(error)
    }
}

impl From<PlanError> for Error {
    fn from(error: PlanError) -> Self {
        Error::Plan(error)
    }
}

impl From<PresentError> for Error {
    fn from(error: PresentError) -> Self {
        Error::Present(error)
    }
}

impl From<BackendError> for Error {
    fn from(error: BackendError) -> Self {
        Error::Backend(error)
    }
}

/// Plans frames, submits them to a backend and tracks buffer lifetimes.
///
/// `T` receives the engine's structured trace (see [`crate::trace`]); the
/// default, [`NoTrace`], keeps nothing and costs nothing.
pub struct Engine<B: DisplayBackend, T: Trace = NoTrace> {
    backend: B,
    caps: Capabilities,
    generation: u32,
    presentation: Presentation,
    limits: SearchLimits,
    /// Most compositions a plan may hold, `1..=MAX_COMPOSITIONS`; see
    /// [`Engine::set_max_compositions`].
    max_compositions: u8,
    latch_timeout: Option<u64>,
    readiness_timeout: Option<u64>,
    /// Latches no pending submission matched, seen while a commit the
    /// backend had already accepted collected its events; reported by
    /// [`Engine::poll_event`].
    unexpected: FixedQueue<(OutputId, SubmissionId), MAX_OUTPUTS>,
    /// Submissions dropped because their output went away. The backend may
    /// still report the latch that was in flight then; it is ignored.
    gone: FixedVec<(OutputId, SubmissionId), MAX_OUTPUTS>,
    /// Whether [`Engine::advance_time`] was ever called, so that the time a
    /// blend took can be traced.
    clock_set: bool,
    trace: T,
}

impl<B: DisplayBackend> Engine<B> {
    /// Creates an engine driving `backend`.
    pub fn new(backend: B) -> Self {
        let mut engine = Self::new_unprobed(backend);
        engine.probe();
        engine
    }

    /// Creates an engine that knows no outputs or planes until
    /// [`Engine::probe`] is called.
    ///
    /// For callers that build the engine in place, such as the C ABI on an
    /// MCU: [`Engine::new`] asks the backend before it returns, so the engine
    /// is assembled on the stack and then moved. Write this one into its
    /// final storage, then probe it there.
    // The large parts come from constants, which are copied straight into
    // the engine, and the function is always inlined: built from calls, or
    // out of line, they are assembled in temporaries on the caller's stack
    // and copied (the engine is about 14 KiB on a 32-bit MCU), whatever the
    // optimisation level.
    #[inline(always)]
    pub fn new_unprobed(backend: B) -> Self {
        Self {
            backend,
            caps: Capabilities::EMPTY,
            generation: 0,
            presentation: Presentation::EMPTY,
            limits: SearchLimits::default(),
            max_compositions: 1,
            latch_timeout: None,
            readiness_timeout: None,
            unexpected: FixedQueue::empty_filled((OutputId(0), SubmissionId(0))),
            gone: FixedVec::empty_filled((OutputId(0), SubmissionId(0))),
            clock_set: false,
            trace: NoTrace,
        }
    }
}

impl<B: DisplayBackend, T: Trace> Engine<B, T> {
    /// The engine with its trace going to `trace` instead.
    ///
    /// This moves the engine; on an MCU, attach the sink before the engine
    /// is written into its final storage.
    pub fn with_trace<U: Trace>(self, trace: U) -> Engine<B, U> {
        Engine {
            backend: self.backend,
            caps: self.caps,
            generation: self.generation,
            presentation: self.presentation,
            limits: self.limits,
            max_compositions: self.max_compositions,
            latch_timeout: self.latch_timeout,
            readiness_timeout: self.readiness_timeout,
            unexpected: self.unexpected,
            gone: self.gone,
            clock_set: self.clock_set,
            trace,
        }
    }

    /// Replaces the trace sink, returning the previous one.
    pub fn set_trace(&mut self, trace: T) -> T {
        core::mem::replace(&mut self.trace, trace)
    }

    /// The trace sink.
    pub fn trace(&self) -> &T {
        &self.trace
    }

    /// The trace sink, for reading out or clearing what it recorded.
    pub fn trace_mut(&mut self) -> &mut T {
        &mut self.trace
    }

    /// Asks the backend for its capabilities again, as
    /// [`BackendEvent::CapabilitiesChanged`] does, without reporting
    /// [`DisplayEvent::CapabilitiesChanged`]. Plans made before are stale.
    pub fn probe(&mut self) {
        self.refresh_capabilities();
    }

    /// The backend.
    pub fn backend(&self) -> &B {
        &self.backend
    }

    /// The backend, for backend-specific operations such as buffer import.
    pub fn backend_mut(&mut self) -> &mut B {
        &mut self.backend
    }

    /// Capabilities the engine currently plans against.
    pub fn capabilities(&self) -> &Capabilities {
        &self.caps
    }

    /// Replaces the bounds of the planning search.
    pub fn set_search_limits(&mut self, limits: SearchLimits) {
        self.limits = limits;
    }

    /// Sets how many pre-compositions [`Engine::validate_with`] may plan
    /// for one frame, clamped to `1..=`[`crate::limits::MAX_COMPOSITIONS`]
    /// (`docs/precomposition-q10-multi.md`). The default, 1, is the
    /// behaviour of every caller that never sets it.
    ///
    /// With 2, a frame that no single composition places may be planned
    /// with two disjoint ones ([`crate::planner::plan_with_compose`]);
    /// a frame one composition places gets the same plan as with 1. The
    /// commit then blends each composition, bottom first
    /// ([`Engine::commit_with_blender`]).
    pub fn set_max_compositions(&mut self, max: usize) {
        // At most `MAX_LAYERS / 2`: it fits.
        self.max_compositions = max.clamp(1, crate::limits::MAX_COMPOSITIONS) as u8;
    }

    /// How many pre-compositions one plan may hold; see
    /// [`Engine::set_max_compositions`].
    pub fn max_compositions(&self) -> usize {
        usize::from(self.max_compositions)
    }

    /// Sets how long a submission may wait for its latch before
    /// [`DisplayEvent::LatchTimeout`] is reported, in the ticks passed to
    /// [`Engine::advance_time`]. `None` turns the report off.
    pub fn set_latch_timeout(&mut self, timeout: Option<u64>) {
        self.latch_timeout = timeout;
    }

    /// Tells the engine the current time, in ticks of the client's choice
    /// (milliseconds, vsync counts, ...). The values must not decrease.
    ///
    /// The engine has no clock of its own. Call this regularly, typically
    /// right before [`Engine::poll_event`], if a latch timeout is set.
    pub fn advance_time(&mut self, now: u64) {
        self.presentation.set_time(now);
        self.clock_set = true;
        if let Some(timeout) = self.latch_timeout {
            let start = self.presentation.events_len();
            self.presentation.report_overdue(timeout);
            self.trace_events(start, None, DropReason::Replaced);
        }
        if let Some(timeout) = self.readiness_timeout {
            // Each pass turns at least one pending token into a timed-out
            // one. Without room for the events the rest waits for the next
            // call, as the latch timeout report does.
            while let Some(token) = self.presentation.expired_readiness(timeout) {
                if self.fail_readiness(token, true).is_err() {
                    break;
                }
            }
        }
    }

    /// Sets how long a buffer finished with a readiness token
    /// ([`Engine::finish_write_pending`]) may stay pending before the token
    /// counts as failed ([`ReadinessState::TimedOut`], with the effects of
    /// [`Engine::readiness_failed`]), in the ticks passed to
    /// [`Engine::advance_time`], counted from the latest time given before
    /// the write was finished. `None`, the default, waits forever.
    pub fn set_readiness_timeout(&mut self, timeout: Option<u64>) {
        self.readiness_timeout = timeout;
    }

    /// Registers a buffer with no flags. It starts out
    /// [`BufferState::Writable`].
    pub fn register_buffer(&mut self, buffer: BufferId, info: BufferInfo) -> Result<(), Error> {
        Ok(self.presentation.register(buffer, info)?)
    }

    /// Registers a buffer with `flags`. It starts out
    /// [`BufferState::Writable`].
    ///
    /// [`BufferFlags::ENGINE_WRITABLE`] allows the engine to blend layers
    /// into the buffer when it is the destination of a pre-composition
    /// ([`Engine::validate_with`]); see the flag for what the producer
    /// promises with it.
    pub fn register_buffer_with_flags(
        &mut self,
        buffer: BufferId,
        info: BufferInfo,
        flags: BufferFlags,
    ) -> Result<(), Error> {
        Ok(self.presentation.register_with_flags(buffer, info, flags)?)
    }

    /// Flags a buffer was registered with, or `None` if it is not
    /// registered.
    pub fn buffer_flags(&self, buffer: BufferId) -> Option<BufferFlags> {
        self.presentation.flags(buffer)
    }

    /// Removes a buffer that is neither submitted nor on screen.
    pub fn unregister_buffer(&mut self, buffer: BufferId) -> Result<(), Error> {
        let had_token = self.presentation.readiness(buffer).is_some();
        self.presentation.unregister(buffer)?;
        self.readiness_cleared(buffer, had_token);
        Ok(())
    }

    /// Hands an idle buffer to the producer for drawing. A readiness token
    /// the buffer was finished with is forgotten, whatever its state.
    pub fn begin_write(&mut self, buffer: BufferId) -> Result<(), Error> {
        let had_token = self.presentation.readiness(buffer).is_some();
        self.presentation.begin_write(buffer)?;
        self.readiness_cleared(buffer, had_token);
        Ok(())
    }

    /// Declares that the producer finished drawing into the buffer.
    pub fn finish_write(&mut self, buffer: BufferId) -> Result<(), Error> {
        Ok(self.presentation.finish_write(buffer)?)
    }

    /// Declares that the producer handed the buffer over with content that
    /// is complete once `token` signals (see [`crate::readiness`]).
    ///
    /// Until then a frame using the buffer is refused with
    /// [`PresentError::BufferNotReady`], unless the backend waits for
    /// readiness itself ([`DisplayBackend::waits_for_readiness`]); it is
    /// then given the token ([`DisplayBackend::set_readiness`]) before the
    /// frame is checked and committed. [`Engine::finish_write`] is the same
    /// without a token.
    pub fn finish_write_pending(
        &mut self,
        buffer: BufferId,
        token: ReadyToken,
    ) -> Result<(), Error> {
        Ok(self.presentation.finish_write_pending(buffer, token)?)
    }

    /// Readiness of a buffer finished with a token, or `None` if it has no
    /// token: unregistered, writable, finished without a token, or its token
    /// signalled.
    ///
    /// A buffer whose token failed or timed out is reported
    /// [`BufferState::Ready`] by [`Engine::buffer_state`] once nothing uses
    /// it, but is refused for display until written again; this tells why.
    pub fn readiness(&self, buffer: BufferId) -> Option<ReadinessState> {
        self.presentation.readiness(buffer)
    }

    /// Reports that `token` signalled: every buffer pending on it is ready,
    /// and a backend that waits for readiness is told that its content no
    /// longer depends on the token ([`DisplayBackend::clear_readiness`]).
    ///
    /// Returns how many buffers were pending on the token. A token that
    /// matches none (unknown, already signalled, failed or timed out)
    /// changes nothing: a signal after a failure or timeout does not make
    /// the buffer ready.
    pub fn readiness_signalled(&mut self, token: ReadyToken) -> usize {
        let mut buffers: FixedVec<BufferId, MAX_BUFFERS> = FixedVec::new();
        for buffer in self.presentation.pending_on(token) {
            // One entry per registered buffer: it fits.
            let _ = buffers.push(buffer);
        }
        let count = self.presentation.readiness_signalled(token);
        for buffer in buffers.iter() {
            self.readiness_cleared(*buffer, true);
        }
        count
    }

    /// Reports that `token` will never signal.
    ///
    /// Every buffer pending on it becomes [`ReadinessState::Failed`] and is
    /// refused for display with [`PresentError::BufferNotReady`] until it is
    /// written again. If the backend waits for readiness it is told first
    /// ([`DisplayBackend::readiness_failed`]); then every submission still
    /// waiting for its latch that shows such a buffer is reported as
    /// [`DisplayEvent::Dropped`], and its buffers nothing else uses as
    /// [`DisplayEvent::Released`]. What is on screen stays.
    ///
    /// Returns how many buffers were pending on the token; 0 changes
    /// nothing. Fails with [`PresentError::EventQueueFull`], changing
    /// nothing, if the events do not fit; drain the queue and retry.
    pub fn readiness_failed(&mut self, token: ReadyToken) -> Result<usize, Error> {
        self.fail_readiness(token, false)
    }

    fn fail_readiness(&mut self, token: ReadyToken, timed_out: bool) -> Result<usize, Error> {
        if self.presentation.pending_on(token).next().is_none() {
            return Ok(0);
        }
        // The backend may already have latched a submission waiting on the
        // token, its latch still queued: it waited, so the content was
        // complete and the frame is on screen. Record those latches first,
        // so that only a submission the backend still holds is withdrawn
        // (see `crate::readiness`, "Failure, timeout and latch").
        if self.backend.waits_for_readiness() && self.presentation.holds_waiting_on(token) {
            if self.collect_latches_before_drop()? {
                // The device was lost: every submission has been dropped.
                return Ok(0);
            }
            if self.presentation.pending_on(token).next().is_none() {
                return Ok(0);
            }
        }
        // Make sure the events fit before the backend forgets the token.
        self.presentation.check_readiness_failed(token)?;
        if self.backend.waits_for_readiness() {
            self.backend.readiness_failed(token);
        }
        let start = self.presentation.events_len();
        let count = self.presentation.readiness_failed(token, timed_out)?;
        // A withdrawn submission is reported as replaced: its buffers are
        // released with it, as for a submission another one replaced.
        self.trace_events(start, None, DropReason::Replaced);
        Ok(count)
    }

    /// Tells a backend that waits for readiness that `buffer` lost its
    /// token, if it `had` one.
    fn readiness_cleared(&mut self, buffer: BufferId, had: bool) {
        if had && self.backend.waits_for_readiness() {
            self.backend.clear_readiness(buffer);
        }
    }

    /// Current state of a buffer, or `None` if it is not registered.
    pub fn buffer_state(&self, buffer: BufferId) -> Option<BufferState> {
        self.presentation.state(buffer)
    }

    /// Whether the engine blended layers into the buffer since its producer
    /// last drew it ([`Engine::begin_write`]), or `None` if it is not
    /// registered. See [`PresentError::AlreadyBlended`].
    pub fn buffer_blended(&self, buffer: BufferId) -> Option<bool> {
        self.presentation.blended(buffer)
    }

    /// Fills `spare` with the whole of `background`, through `blender`, so
    /// that `spare` can be the destination of a composition while the
    /// producer of the usual destination has stopped
    /// (`docs/precomposition-q10-stopped-producer.md`, §5, Option 2a).
    ///
    /// A destination blended once stays refused
    /// ([`PresentError::AlreadyBlended`]) until its producer redraws it: the
    /// engine does not know what it looked like before the blend. When that
    /// producer has stopped and the overlay changes, the client registers
    /// spare buffers [`BufferFlags::ENGINE_WRITABLE`] (two, alternating:
    /// the one on screen cannot be filled) and a background buffer of the
    /// same size (a copy of the destination taken before its first blend,
    /// or a solid colour it owns), fills a spare before each frame, and
    /// presents the frame with the spare in place of the destination.
    ///
    /// The fill is one [`BlendOp`] over the whole spare, `background` as
    /// the source, [`crate::ALPHA_OPAQUE`] and [`crate::BlendMode::Opaque`]:
    /// a copy, given to [`Blender::blend`] as any blend is, so a platform
    /// blender needs nothing new.
    ///
    /// 1. Checked first, writing nothing ([`Presentation::check_fill`]):
    ///    both registered and distinct, `spare` engine-writable, idle and
    ///    finished without a readiness token, `background` ready. Then both
    ///    must have the same size, or the fill is refused with
    ///    [`BlendError::Unsupported`]; and with no blender, with
    ///    [`BlendError::NoBlender`]. A refusal changes nothing.
    /// 2. The blender copies `background` into `spare`.
    /// 3. The spare is recorded as a fresh frame
    ///    ([`Presentation::record_fill`]): ready, a new write stamp, not
    ///    *blended*. If the blender failed it is spoiled instead, refused as
    ///    a destination until filled again or redrawn, and the error is
    ///    returned as [`Error::Blend`].
    ///
    /// Returns the pixels written. The fill emits no display event. It is
    /// traced as [`TraceEvent::Fill`] when it returns, through the trace
    /// sink only (nothing with [`crate::NoTrace`] or a sink that is not
    /// [`Trace::enabled`]): refusals as well as fills, so that a trace
    /// shows why a spare was not filled. `blend_time` is set when the
    /// blender ran and the client set a clock. A client that fills,
    /// validates and commits sees `Fill`, `Validate`, `Compose`, `Commit`.
    pub fn fill_buffer(
        &mut self,
        spare: BufferId,
        background: BufferId,
        blender: Option<&mut dyn Blender>,
    ) -> Result<u32, Error> {
        let mut blend_time = None;
        let result = self.fill_untraced(spare, background, blender, &mut blend_time);
        if self.trace.enabled() {
            let event = TraceEvent::Fill {
                spare,
                background,
                result,
                blend_time,
            };
            self.trace.record(self.presentation.now(), event);
        }
        result
    }

    /// [`Engine::fill_buffer`] without its trace entry. `blend_time` is set
    /// when the blender ran and a clock was set.
    fn fill_untraced(
        &mut self,
        spare: BufferId,
        background: BufferId,
        blender: Option<&mut dyn Blender>,
        blend_time: &mut Option<u64>,
    ) -> Result<u32, Error> {
        self.presentation.check_fill(spare, background)?;
        let size = self
            .presentation
            .size(spare)
            .ok_or(PresentError::UnknownBuffer(spare))?;
        if self.presentation.size(background) != Some(size) {
            return Err(Error::Blend(BlendError::Unsupported));
        }
        let blender = blender.ok_or(Error::Blend(BlendError::NoBlender))?;
        let whole = Rect::new(0, 0, size.width, size.height);
        let op = BlendOp {
            src: background,
            src_rect: whole,
            dst_rect: whole,
            alpha: ALPHA_OPAQUE,
            mode: BlendMode::Opaque,
        };
        // As for a composition, the time is the one last given to
        // `advance_time`, read before and after the blend.
        let before = self.presentation.now();
        let result = blender.blend(spare, core::slice::from_ref(&op));
        if self.clock_set {
            *blend_time = Some(self.presentation.now().saturating_sub(before));
        }
        self.presentation.record_fill(spare, result.is_ok());
        Ok(result?)
    }

    /// Finds a plane assignment for `frame` that the backend accepts.
    ///
    /// Nothing on the display changes. This is [`Engine::validate_with`]
    /// with an empty mask: no layer is pre-composed.
    pub fn validate(&mut self, frame: &Frame<'_>) -> Result<Plan, Error> {
        self.validate_with(frame, LayerMask::EMPTY)
    }

    /// [`Engine::validate`], allowing the layers in `compose` to be
    /// pre-composed if the frame does not fit the planes as it is: a
    /// contiguous run of them may be blended into the buffer of the layer
    /// beneath it, if that buffer was registered
    /// [`BufferFlags::ENGINE_WRITABLE`] (see [`crate::planner`],
    /// "Pre-composition"). [`Plan::composition`] tells whether that
    /// happened; [`Plan::assignments`] holds the hardware planes only.
    ///
    /// Nothing on the display changes. A layer outside the mask gets a
    /// plane or the frame is refused, as with [`Engine::validate`].
    ///
    /// A plan with a composition is committed with
    /// [`Engine::commit_with_blender`].
    pub fn validate_with(&mut self, frame: &Frame<'_>, compose: LayerMask) -> Result<Plan, Error> {
        let mut plan = Plan::EMPTY;
        self.validate_into(frame, compose, &mut plan)?;
        Ok(plan)
    }

    /// [`Engine::validate_with`] into `plan`; see [`planner::plan_into`].
    fn validate_into(
        &mut self,
        frame: &Frame<'_>,
        compose: LayerMask,
        plan: &mut Plan,
    ) -> Result<(), Error> {
        let result = self.plan_frame(frame, compose, plan);
        if self.trace.enabled() {
            let event = TraceEvent::Validate {
                output: frame.output,
                layers: frame.layers.len(),
                result: result.map(|()| plan.assignments()),
            };
            self.trace.record(self.presentation.now(), event);
        }
        result
    }

    /// [`Engine::validate_into`] without its trace entry.
    fn plan_frame(
        &mut self,
        frame: &Frame<'_>,
        compose: LayerMask,
        plan: &mut Plan,
    ) -> Result<(), Error> {
        // A backend that waits checks the frame with the tokens it will
        // wait for. One that does not is given none: the commit refuses
        // the frame instead, as it does for a buffer still being written.
        if self.backend.waits_for_readiness() {
            for layer in frame.layers {
                self.give_readiness(layer.buffer)?;
            }
        }
        let backend = &mut self.backend;
        let trace = &mut self.trace;
        let now = self.presentation.now();
        // An assignment the hardware rejects is worth replacing by another;
        // any other failure would repeat for every assignment.
        let mut fatal = None;
        let planned = planner::plan_with_mask_into(
            frame,
            &self.caps,
            &self.presentation,
            self.limits,
            compose,
            usize::from(self.max_compositions),
            |candidate| {
                let result = backend.check(frame, candidate);
                if trace.enabled() {
                    let event = TraceEvent::Check {
                        output: frame.output,
                        assignments: candidate.assignments(),
                        result,
                    };
                    trace.record(now, event);
                }
                match result {
                    Ok(()) => Verdict::Accept,
                    Err(BackendError::Rejected) => Verdict::TryNext,
                    Err(error) => {
                        fatal = Some(error);
                        Verdict::GiveUp
                    }
                }
            },
            plan,
        );
        match (planned, fatal) {
            (Err(PlanError::Aborted), Some(error)) => return Err(Error::Backend(error)),
            (planned, _) => planned?,
        }
        plan.generation = self.generation;
        Ok(())
    }

    /// Submits `frame` using a plan from [`Engine::validate`].
    ///
    /// On success the frame has been accepted by the hardware, nothing more.
    /// [`DisplayEvent::Presented`] follows once it is on screen. On failure
    /// the display and all buffer states are unchanged.
    ///
    /// The events the backend queued are taken first. If they lost the
    /// device the commit fails with [`BackendError::DeviceLost`]; if they
    /// changed the capabilities, with [`Error::StalePlan`].
    ///
    /// This is [`Engine::commit_with_blender`] without a blender: a plan
    /// with a composition is refused with [`BlendError::NoBlender`].
    pub fn commit(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<SubmissionId, Error> {
        self.commit_with_blender(frame, plan, None)
    }

    /// [`Engine::commit`] for a plan that may have a composition
    /// ([`Plan::composition`]), which `blender` blends before the backend
    /// commits (`docs/precomposition-design.md`, §5):
    ///
    /// 1. The bookkeeping is checked, including the *blended* rule of
    ///    [`Presentation::check_compose`]: the destination buffer and every
    ///    blended layer's buffer must be ready, their readiness tokens
    ///    signalled even if the backend waits for readiness (otherwise
    ///    [`PresentError::BufferNotReady`]), and the destination not
    ///    blended for another plan ([`PresentError::AlreadyBlended`]). A
    ///    failed check writes nothing.
    /// 2. `blender` blends the layers into the destination buffer, unless
    ///    it already holds this very composition (a retry after a failed
    ///    backend commit): it is never blended twice.
    /// 3. The destination is recorded *blended*, even if the blend failed;
    ///    the blended layers' buffers are reported
    ///    [`DisplayEvent::Released`] at once, since nothing reads them any
    ///    more. A failed blend fails the commit with [`Error::Blend`].
    /// 4. The backend commits; if it fails, the destination stays blended.
    /// 5. The submission is recorded, and traced as
    ///    [`TraceEvent::Compose`] before [`TraceEvent::Commit`].
    ///
    /// A plan with a composition and no blender is refused with
    /// [`BlendError::NoBlender`] before anything changes. A plan without one
    /// is committed as [`Engine::commit`] does, and `blender` is not used.
    pub fn commit_with_blender(
        &mut self,
        frame: &Frame<'_>,
        plan: &Plan,
        blender: Option<&mut dyn Blender>,
    ) -> Result<SubmissionId, Error> {
        let result = self.commit_untraced(frame, plan, blender);
        if self.trace.enabled() {
            let event = TraceEvent::Commit {
                output: frame.output,
                result,
            };
            self.trace.record(self.presentation.now(), event);
        }
        result
    }

    /// [`Engine::commit`] without its trace entry; what happens on the way
    /// is traced.
    fn commit_untraced(
        &mut self,
        frame: &Frame<'_>,
        plan: &Plan,
        blender: Option<&mut dyn Blender>,
    ) -> Result<SubmissionId, Error> {
        if plan.generation != self.generation {
            return Err(Error::StalePlan);
        }
        if !plan.matches(frame) {
            return Err(Error::PlanMismatch);
        }
        let blender = match (plan.compositions().is_empty(), blender) {
            (false, None) => return Err(Error::Blend(BlendError::NoBlender)),
            (_, blender) => blender,
        };
        let mut buffers: FixedVec<BufferId, MAX_LAYERS> = FixedVec::new();
        // Only layers that got a plane are shown; a layer entirely off the
        // output does not tie up its buffer.
        for assignment in plan.assignments() {
            buffers
                .push(frame.layers[assignment.layer].buffer)
                .map_err(|_| PresentError::TooManyBuffers)?;
        }
        let replace = self.caps.replace_pending;
        // Latches the backend has already reported are recorded first, so
        // that the check below sees what is really pending.
        if self.collect_backend_events()? {
            return Err(Error::Backend(BackendError::DeviceLost));
        }
        // Among them may be a capability change: the plan was made for the
        // hardware as it was before, and the backend must not be asked to
        // commit it.
        if plan.generation != self.generation {
            return Err(Error::StalePlan);
        }
        // Verify the bookkeeping first so that a commit the hardware accepts
        // can always be recorded. Buffers whose readiness is pending pass
        // only if the backend waits for it.
        let waits = self.backend.waits_for_readiness();
        self.presentation
            .check_submit_with(frame.output, &buffers, replace, waits)?;
        // Every composition is checked before anything is written
        // (`docs/precomposition-q10-multi.md`, §1.5, step 2).
        let mut compose: FixedVec<Composed, { crate::limits::MAX_COMPOSITIONS }> = FixedVec::new();
        let mut needed_sources: FixedVec<BufferId, MAX_LAYERS> = FixedVec::new();
        for composition in plan.compositions() {
            let destination = frame.layers[composition.destination_layer()].buffer;
            // The buffer may have been registered again, without the flag,
            // since the plan was made: the plan no longer fits it.
            let writable = self
                .presentation
                .flags(destination)
                .is_some_and(|f| f.contains(BufferFlags::ENGINE_WRITABLE));
            if !writable {
                return Err(Error::PlanMismatch);
            }
            let mut sources: FixedVec<BufferId, MAX_BLEND_SOURCES> = FixedVec::new();
            let mut blended = 0u32;
            for source in composition.sources() {
                // A composition has at most this many sources.
                let _ = sources.push(frame.layers[source.layer].buffer);
                blended |= 1 << source.layer;
            }
            let needed =
                self.presentation
                    .check_compose(destination, &sources, plan.fingerprint())?;
            if needed {
                for source in sources.iter() {
                    if !needed_sources.contains(source) {
                        // At most one per layer of the frame: it fits.
                        let _ = needed_sources.push(*source);
                    }
                }
            }
            // At most `MAX_COMPOSITIONS` in a plan: it fits.
            let _ = compose.push(Composed {
                destination,
                blended,
                needed,
                pixels: 0,
                blend_time: None,
            });
        }
        // `check_compose` reserved the releases of its own composition;
        // with several, the releases of all of them must fit together.
        if compose.len() > 1 {
            self.presentation.check_compose_room(needed_sources.len())?;
        }
        // The blends, bottom first, before the backend sees the frame. The
        // first failure stops them: the destinations above it are not
        // touched. Each is recorded as it returns; the sources of every
        // blend that ran are released once, after the last of them, so
        // that a source two compositions share is never released before
        // the blend that reads it last.
        if let Some(blender) = blender {
            let mut failure = None;
            let mut ran = 0;
            for (index, composition) in plan.compositions().iter().enumerate() {
                let entry = &mut compose.as_mut_slice()[index];
                if !entry.needed {
                    continue;
                }
                let mut ops: FixedVec<BlendOp, MAX_BLEND_SOURCES> = FixedVec::new();
                let mut sources: FixedVec<BufferId, MAX_BLEND_SOURCES> = FixedVec::new();
                for source in composition.sources() {
                    let layer = &frame.layers[source.layer];
                    // A composition has at most this many sources.
                    let _ = ops.push(BlendOp {
                        src: layer.buffer,
                        src_rect: source.source,
                        dst_rect: source.destination,
                        alpha: layer.alpha,
                        mode: layer.blend,
                    });
                    let _ = sources.push(layer.buffer);
                }
                // The engine has no clock of its own: the time is the one
                // last given to `advance_time`, read before and after the
                // blend.
                let before = self.presentation.now();
                let result = blender.blend(entry.destination, &ops);
                let after = self.presentation.now();
                if self.clock_set {
                    entry.blend_time = Some(after.saturating_sub(before));
                }
                self.presentation.record_blended(
                    entry.destination,
                    &sources,
                    plan.fingerprint(),
                    result.is_ok(),
                );
                ran = index + 1;
                match result {
                    Ok(pixels) => entry.pixels = u64::from(pixels),
                    Err(error) => {
                        failure = Some(error);
                        break;
                    }
                }
            }
            let mut destinations: FixedVec<BufferId, { crate::limits::MAX_COMPOSITIONS }> =
                FixedVec::new();
            let mut released: FixedVec<BufferId, MAX_LAYERS> = FixedVec::new();
            for (composition, entry) in plan.compositions()[..ran].iter().zip(compose.iter()) {
                if !entry.needed {
                    continue;
                }
                let _ = destinations.push(entry.destination);
                for source in composition.sources() {
                    let buffer = frame.layers[source.layer].buffer;
                    if !released.contains(&buffer) {
                        // At most one per layer of the frame: it fits.
                        let _ = released.push(buffer);
                    }
                }
            }
            let start = self.presentation.events_len();
            self.presentation
                .release_blend_sources(&destinations, &released);
            self.trace_events(start, None, DropReason::Replaced);
            if let Some(error) = failure {
                return Err(Error::Blend(error));
            }
        }
        if waits {
            for buffer in buffers.iter() {
                self.give_readiness(*buffer)?;
            }
        }
        let submission = self.presentation.next_submission_id();
        self.backend.commit(submission, frame, plan)?;
        // A pending submission can be latched while the backend commits the
        // one that replaces it. The backend then reports that latch by the
        // time `commit` returns (see `DisplayBackend::commit`), and it must be
        // recorded before the new submission: recorded after it, the latched
        // submission would be counted as dropped and its buffers released
        // while they are being scanned out. The new submission itself may
        // have latched already too (a vertical blank right after its writes,
        // or a commit that changed nothing): that latch is held back and
        // recorded after the submission. `check_submit` reserved the room
        // for all of these.
        let mut own_latch = false;
        let mut lost = false;
        while self.presentation.events_room() > MAX_LAYERS + 1 {
            let Some(event) = self.backend.poll_event() else {
                break;
            };
            match event {
                BackendEvent::Latched {
                    output,
                    submission: latched,
                } if latched == submission && output == frame.output => own_latch = true,
                // The backend holds the new frame now, so the commit must
                // succeed. A latch that matches nothing (a duplicate, say)
                // changes nothing; it is reported by `poll_event` instead.
                BackendEvent::Latched { output, submission } => {
                    match self.latched(output, submission) {
                        Err(Error::Present(PresentError::UnexpectedLatch { .. })) => {
                            // Beyond the queue's room, further ones are
                            // dropped: they would report the same fault.
                            let _ = self.unexpected.push((output, submission));
                        }
                        result => result?,
                    }
                }
                event => {
                    lost |= event == BackendEvent::DeviceLost;
                    self.apply_backend_event(event)?;
                }
            }
        }
        if lost {
            // The display went away during the commit: nothing will latch.
            return Err(Error::Backend(BackendError::DeviceLost));
        }
        let start = self.presentation.events_len();
        let recorded = self
            .presentation
            .submit_with(frame.output, &buffers, replace, waits)?;
        self.trace_events(start, None, DropReason::Replaced);
        debug_assert_eq!(recorded, submission);
        if self.trace.enabled() {
            for (composition, entry) in plan.compositions().iter().zip(compose.iter()) {
                let event = TraceEvent::Compose {
                    output: frame.output,
                    submission: recorded,
                    destination: composition.destination_layer(),
                    blended: entry.blended,
                    pixels: entry.pixels,
                    blend_time: if entry.needed { entry.blend_time } else { None },
                };
                self.trace.record(self.presentation.now(), event);
            }
        }
        if own_latch {
            self.latched(frame.output, recorded)?;
        }
        Ok(recorded)
    }

    /// Gives the backend the token of `buffer` if its readiness is pending.
    fn give_readiness(&mut self, buffer: BufferId) -> Result<(), Error> {
        if let Some(ReadinessState::Pending(token)) = self.presentation.readiness(buffer) {
            self.backend.set_readiness(buffer, token)?;
        }
        Ok(())
    }

    /// Validates and submits `frame` in one step.
    pub fn present(&mut self, frame: &Frame<'_>) -> Result<SubmissionId, Error> {
        // One plan on this stack, filled in place (MCU firmwares present
        // from small thread stacks).
        let mut plan = Plan::EMPTY;
        // What the backend queued is taken first, as `commit` would: a
        // capability change among it would make the plan stale at once.
        self.collect_backend_events()?;
        self.validate_into(frame, LayerMask::EMPTY, &mut plan)?;
        self.commit(frame, &plan)
    }

    /// Takes the next display event, pulling from the backend as needed.
    ///
    /// Returns an error if the backend reports something inconsistent, such
    /// as a latch for a submission that is not pending. Such a latch seen
    /// while [`Engine::commit`] collected the backend's events, after the
    /// backend accepted the frame, does not fail the commit: it is reported
    /// here, after the display events queued by then.
    pub fn poll_event(&mut self) -> Result<Option<DisplayEvent>, Error> {
        loop {
            if let Some(event) = self.presentation.poll_event() {
                return Ok(Some(event));
            }
            // After the events of the commit that saw them, before anything
            // the backend queued later.
            if let Some((output, submission)) = self.unexpected.pop() {
                return Err(PresentError::UnexpectedLatch { output, submission }.into());
            }
            // Outputs that went away while the queue lacked the room for
            // their events are forgotten now that it is empty.
            self.forget_vanished_outputs(0);
            if !self.presentation.events_empty() {
                continue;
            }
            // The queue is empty here, so the events of one backend event
            // always fit.
            match self.backend.poll_event() {
                None => return Ok(None),
                Some(event) => self.apply_backend_event(event)?,
            }
        }
    }

    /// Records the events the backend has queued, leaving the display events
    /// they cause for [`Engine::poll_event`]. Stops while the queue lacks the
    /// room for one more backend event, so that none is taken and lost; the
    /// rest stays with the backend. Returns `true` if the device was lost.
    fn collect_backend_events(&mut self) -> Result<bool, Error> {
        let mut lost = false;
        while self.presentation.events_room() > MAX_LAYERS + 1 {
            let Some(event) = self.backend.poll_event() else {
                break;
            };
            lost |= event == BackendEvent::DeviceLost;
            self.apply_backend_event(event)?;
        }
        Ok(lost)
    }

    /// Records the events the backend has queued before a readiness failure
    /// or timeout withdraws a submission, like
    /// [`Engine::collect_backend_events`]. A latch that matches nothing is
    /// held back for [`Engine::poll_event`], as during a commit, instead of
    /// failing the readiness report. Returns `true` if the device was lost.
    fn collect_latches_before_drop(&mut self) -> Result<bool, Error> {
        let mut lost = false;
        while self.presentation.events_room() > MAX_LAYERS + 1 {
            let Some(event) = self.backend.poll_event() else {
                break;
            };
            match event {
                BackendEvent::Latched { output, submission } => {
                    match self.latched(output, submission) {
                        Err(Error::Present(PresentError::UnexpectedLatch { .. })) => {
                            let _ = self.unexpected.push((output, submission));
                        }
                        result => result?,
                    }
                }
                event => {
                    lost |= event == BackendEvent::DeviceLost;
                    self.apply_backend_event(event)?;
                }
            }
        }
        Ok(lost)
    }

    fn apply_backend_event(&mut self, event: BackendEvent) -> Result<(), Error> {
        match event {
            BackendEvent::Latched { output, submission } => self.latched(output, submission)?,
            BackendEvent::DeviceLost => self.device_lost()?,
            BackendEvent::CapabilitiesChanged => {
                self.refresh_capabilities();
                // The buffers of an output that went away are returned
                // before the change is reported, keeping room for that
                // report.
                self.forget_vanished_outputs(1);
                let start = self.presentation.events_len();
                self.presentation
                    .push_event(DisplayEvent::CapabilitiesChanged)?;
                self.trace_events(start, None, DropReason::Replaced);
            }
        }
        Ok(())
    }

    fn latched(&mut self, output: OutputId, submission: SubmissionId) -> Result<(), Error> {
        // The flip that was in flight when its output went away: its
        // buffers were released then, and nothing is left to record.
        if let Some(index) = self.gone.iter().position(|g| *g == (output, submission)) {
            self.gone.swap_remove(index);
            return Ok(());
        }
        // The buffers a latch releases belonged to the frame it takes off
        // screen.
        let previous = if self.trace.enabled() {
            self.presentation.on_screen(output)
        } else {
            None
        };
        let start = self.presentation.events_len();
        self.presentation.latched(output, submission)?;
        self.trace_events(start, previous, DropReason::Replaced);
        Ok(())
    }

    /// Traces the display events queued since the queue held `start`.
    ///
    /// A [`DisplayEvent::Released`] after a [`DisplayEvent::Presented`] is
    /// attributed to `previous`, the submission the latch took off screen;
    /// after a [`DisplayEvent::Dropped`] for `reason`
    /// [`DropReason::Replaced`], to the dropped submission. A device loss
    /// releases everything at once and attributes nothing.
    fn trace_events(&mut self, start: usize, previous: Option<SubmissionId>, reason: DropReason) {
        if !self.trace.enabled() {
            return;
        }
        let now = self.presentation.now();
        let mut owner = None;
        for index in start..self.presentation.events_len() {
            let Some(event) = self.presentation.queued_event(index) else {
                break;
            };
            let event = match event {
                DisplayEvent::Presented { output, submission } => {
                    owner = previous;
                    TraceEvent::Latched { output, submission }
                }
                DisplayEvent::Dropped { output, submission } => {
                    owner = (reason == DropReason::Replaced).then_some(submission);
                    TraceEvent::Dropped {
                        output,
                        submission,
                        reason,
                    }
                }
                DisplayEvent::Released { buffer } => TraceEvent::Released {
                    buffer,
                    submission: owner,
                },
                DisplayEvent::LatchTimeout { output, submission } => {
                    TraceEvent::LatchTimeout { output, submission }
                }
                DisplayEvent::DeviceLost => TraceEvent::DeviceLost,
                DisplayEvent::CapabilitiesChanged => TraceEvent::CapabilitiesChanged,
            };
            self.trace.record(now, event);
        }
    }

    // Out of line and cold, like refresh_capabilities: forgetting every
    // submission needs a large frame (about 2 KiB on an MCU), which inlined
    // would be reserved by every poll and every commit.
    #[cold]
    #[inline(never)]
    fn device_lost(&mut self) -> Result<(), Error> {
        let start = self.presentation.events_len();
        self.presentation.reset()?;
        self.gone.clear();
        self.refresh_capabilities();
        let pushed = self.presentation.push_event(DisplayEvent::DeviceLost);
        self.trace_events(start, None, DropReason::DeviceLost);
        Ok(pushed?)
    }

    /// Forgets every output the presentation tracks that the capabilities no
    /// longer list: its pending submission is reported as
    /// [`DisplayEvent::Dropped`] and its buffers as [`DisplayEvent::Released`]
    /// (traced as [`DropReason::DeviceLost`]: the output's display resources
    /// are gone). The backend no longer drives such an output, so nothing it
    /// showed or was about to show is still read.
    ///
    /// An output whose events do not fit with `reserve` places left over
    /// stays tracked, and is forgotten by a later call; [`Engine::poll_event`]
    /// makes one whenever the queue is empty.
    fn forget_vanished_outputs(&mut self, reserve: usize) {
        let mut vanished: FixedVec<OutputId, MAX_OUTPUTS> = FixedVec::new();
        for output in self.presentation.tracked_outputs() {
            if !self.caps.outputs.iter().any(|o| o.id == output) {
                // One per tracked output: it fits.
                let _ = vanished.push(output);
            }
        }
        for output in vanished.iter() {
            let start = self.presentation.events_len();
            if let Ok(Some(dropped)) = self.presentation.forget_output(*output, reserve) {
                if self.gone.remaining() == 0 {
                    // The oldest is the least likely to be latched still.
                    self.gone.as_mut_slice().rotate_left(1);
                    self.gone.pop();
                }
                // Room was made above.
                let _ = self.gone.push((*output, dropped));
            }
            self.trace_events(start, None, DropReason::DeviceLost);
        }
    }

    // Out of line and cold: it runs only when the display changes, and the
    // backend's code to describe itself has no place on the stack of every
    // poll and commit. The description itself is written in place.
    #[cold]
    #[inline(never)]
    fn refresh_capabilities(&mut self) {
        self.caps.clear();
        self.backend.capabilities(&mut self.caps);
        self.generation = self.generation.wrapping_add(1);
    }
}

/// One composition of a plan on its way through
/// [`Engine::commit_with_blender`]: checked, then blended if `needed`.
#[derive(Clone, Copy, Debug, Default)]
struct Composed {
    destination: BufferId,
    /// The blended layers, as the [`TraceEvent::Compose`] mask.
    blended: u32,
    /// Whether the blend has to run: `false` for a retry whose destination
    /// already holds this composition.
    needed: bool,
    pixels: u64,
    blend_time: Option<u64>,
}
