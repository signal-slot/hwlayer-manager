//! A fake display backend for deterministic host tests.
//!
//! It models a display controller with shadow registers: a commit is held
//! until the test calls [`FakeBackend::vsync`], which latches it. Tests
//! control time, so delayed or missing vsyncs, failed commits, rejected
//! configurations and device loss are all reproducible.
//!
//! By default the fake does not wait for readiness tokens, so the engine
//! refuses frames whose buffers are pending on one. With
//! [`FakeBackend::set_waits_for_readiness`] it waits: a commit is latched by
//! [`FakeBackend::vsync`] only once every token of its buffers was signalled
//! ([`FakeBackend::signal_token`], or cleared by the engine), the way a
//! kernel waits on an `IN_FENCE_FD`.
//!
//! [`HostBlender`] is a pre-composition blender over images in host memory,
//! for tests of [`composition_core::Engine::commit_with_blender`]. It is a
//! test double, not the reference blend (`composition-blend`).

#![forbid(unsafe_code)]

use std::collections::{HashMap, VecDeque};

use composition_core::{
    BackendError, BackendEvent, BlendError, BlendMode, BlendOp, Blender, BufferId, Capabilities,
    DisplayBackend, Frame, OutputId, Plan, PlaneId, ReadyToken, SubmissionId,
};

/// What one plane shows in a committed frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlaneState {
    /// The plane.
    pub plane: PlaneId,
    /// Buffer scanned out by the plane.
    pub buffer: BufferId,
    /// Programmed stacking position.
    pub zpos: i32,
}

#[derive(Clone, Debug)]
struct Commit {
    submission: SubmissionId,
    planes: Vec<PlaneState>,
    /// Tokens of its buffers that have not signalled yet.
    waiting: Vec<(BufferId, ReadyToken)>,
    /// Every token given for its buffers that the engine has not cleared,
    /// signalled at the fake or not: the engine still counts these buffers
    /// pending, so a failure of any of them withdraws the commit.
    tokens: Vec<(BufferId, ReadyToken)>,
}

#[derive(Clone, Debug, Default)]
struct OutputState {
    pending: Option<Commit>,
    latched: Option<Commit>,
}

/// Decides whether the fake hardware accepts a planned frame.
pub type CheckHook = Box<dyn FnMut(&Frame<'_>, &Plan) -> bool>;

/// The fake backend.
pub struct FakeBackend {
    caps: Capabilities,
    outputs: Vec<(OutputId, OutputState)>,
    events: VecDeque<BackendEvent>,
    check_hook: Option<CheckHook>,
    failing_commits: u32,
    lost: bool,
    checks: u32,
    commits: u32,
    vsync_in_next_commit: bool,
    vsync_after_next_commit: bool,
    event_in_next_commit: Option<BackendEvent>,
    waits_for_readiness: bool,
    /// Token given for each buffer and not cleared yet.
    tokens: Vec<(BufferId, ReadyToken)>,
    /// Tokens signalled at the fake.
    signalled: Vec<ReadyToken>,
    /// Every accepted [`DisplayBackend::set_readiness`] call, in order.
    readiness_log: Vec<(BufferId, ReadyToken)>,
    /// Every [`DisplayBackend::readiness_failed`] call, in order.
    failed_log: Vec<ReadyToken>,
}

impl FakeBackend {
    /// Creates a backend with the given capabilities.
    pub fn new(caps: Capabilities) -> Self {
        Self {
            caps,
            outputs: Vec::new(),
            events: VecDeque::new(),
            check_hook: None,
            failing_commits: 0,
            lost: false,
            checks: 0,
            commits: 0,
            vsync_in_next_commit: false,
            vsync_after_next_commit: false,
            event_in_next_commit: None,
            waits_for_readiness: false,
            tokens: Vec::new(),
            signalled: Vec::new(),
            readiness_log: Vec::new(),
            failed_log: Vec::new(),
        }
    }

    /// Makes the fake wait for readiness tokens (see the crate
    /// documentation), or, with `false`, refuse them as it does by default.
    pub fn set_waits_for_readiness(&mut self, waits: bool) {
        self.waits_for_readiness = waits;
    }

    /// Signals `token` at the fake, as a completed fence would: commits
    /// waiting on it may be latched by the next [`FakeBackend::vsync`]. The
    /// engine is not told; it learns it from the latch.
    pub fn signal_token(&mut self, token: ReadyToken) {
        if !self.signalled.contains(&token) {
            self.signalled.push(token);
        }
        self.tokens.retain(|(_, t)| *t != token);
        for (_, state) in &mut self.outputs {
            if let Some(commit) = &mut state.pending {
                commit.waiting.retain(|(_, t)| *t != token);
            }
        }
    }

    /// Every token the engine gave with [`DisplayBackend::set_readiness`]
    /// and the fake accepted, in order, repetitions included.
    pub fn readiness_log(&self) -> &[(BufferId, ReadyToken)] {
        &self.readiness_log
    }

    /// Every token the engine reported failed, in order.
    pub fn failed_tokens(&self) -> &[ReadyToken] {
        &self.failed_log
    }

    /// Tokens the commit pending on `output` still waits for.
    pub fn waiting_tokens(&self, output: OutputId) -> Vec<ReadyToken> {
        self.state(output)
            .and_then(|s| s.pending.as_ref())
            .map(|c| c.waiting.iter().map(|(_, t)| *t).collect())
            .unwrap_or_default()
    }

    /// Installs a hook that can reject otherwise legal assignments, like a
    /// driver constraint the capability model does not describe.
    pub fn set_check_hook(&mut self, hook: impl FnMut(&Frame<'_>, &Plan) -> bool + 'static) {
        self.check_hook = Some(Box::new(hook));
    }

    /// Makes the next `count` commits fail with a platform error.
    pub fn fail_next_commits(&mut self, count: u32) {
        self.failing_commits = count;
    }

    /// Makes the next commit meet a vertical blank before it takes over
    /// the pending commit, as an interrupt can while a driver writes the new
    /// frame: the pending commit is latched and reported, then replaced.
    pub fn vsync_in_next_commit(&mut self) {
        self.vsync_in_next_commit = true;
    }

    /// Makes the next commit meet a vertical blank right after its writes,
    /// before it returns to the engine: it is latched and reported at once.
    pub fn vsync_after_next_commit(&mut self) {
        self.vsync_after_next_commit = true;
    }

    /// Queues `event` while the next commit runs, after the commit took
    /// effect and before it returns to the engine, as a driver interrupt
    /// would. It is queued only if that commit succeeds.
    pub fn inject_event_in_next_commit(&mut self, event: BackendEvent) {
        self.event_in_next_commit = Some(event);
    }

    /// Simulates a vertical blank: every pending commit is latched, except
    /// one still waiting for a readiness token.
    pub fn vsync(&mut self) {
        for (output, state) in &mut self.outputs {
            if state
                .pending
                .as_ref()
                .is_some_and(|c| !c.waiting.is_empty())
            {
                continue;
            }
            if let Some(commit) = state.pending.take() {
                self.events.push_back(BackendEvent::Latched {
                    output: *output,
                    submission: commit.submission,
                });
                // A latched buffer's token is used up.
                self.tokens
                    .retain(|(b, _)| !commit.planes.iter().any(|p| p.buffer == *b));
                state.latched = Some(commit);
            }
        }
    }

    /// Simulates losing the display: nothing is shown or pending any more,
    /// and every operation fails until [`FakeBackend::restore`].
    pub fn lose_device(&mut self) {
        self.outputs.clear();
        self.lost = true;
        self.events.push_back(BackendEvent::DeviceLost);
    }

    /// Brings a lost device back with the given capabilities.
    pub fn restore(&mut self, caps: Capabilities) {
        self.lost = false;
        self.set_capabilities(caps);
    }

    /// Changes the capabilities and announces it.
    pub fn set_capabilities(&mut self, caps: Capabilities) {
        self.caps = caps;
        self.events.push_back(BackendEvent::CapabilitiesChanged);
    }

    /// Queues an arbitrary event, for tests of misbehaving backends.
    pub fn inject_event(&mut self, event: BackendEvent) {
        self.events.push_back(event);
    }

    /// Planes currently scanned out on `output`, bottom to top.
    pub fn scanout(&self, output: OutputId) -> Option<&[PlaneState]> {
        self.state(output)?.latched.as_ref().map(|c| &c.planes[..])
    }

    /// Submission committed on `output` but not latched yet.
    pub fn pending(&self, output: OutputId) -> Option<SubmissionId> {
        self.state(output)?.pending.as_ref().map(|c| c.submission)
    }

    /// Number of [`DisplayBackend::check`] calls so far.
    pub fn check_count(&self) -> u32 {
        self.checks
    }

    /// Number of successful commits so far.
    pub fn commit_count(&self) -> u32 {
        self.commits
    }

    fn state(&self, output: OutputId) -> Option<&OutputState> {
        self.outputs
            .iter()
            .find(|(id, _)| *id == output)
            .map(|(_, s)| s)
    }
}

impl DisplayBackend for FakeBackend {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        *caps = self.caps;
    }

    fn check(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
        self.checks += 1;
        if self.lost {
            return Err(BackendError::DeviceLost);
        }
        let accepted = self
            .check_hook
            .as_mut()
            .is_none_or(|hook| hook(frame, plan));
        if accepted {
            Ok(())
        } else {
            Err(BackendError::Rejected)
        }
    }

    fn commit(
        &mut self,
        submission: SubmissionId,
        frame: &Frame<'_>,
        plan: &Plan,
    ) -> Result<(), BackendError> {
        if self.lost {
            return Err(BackendError::DeviceLost);
        }
        if self.failing_commits > 0 {
            self.failing_commits -= 1;
            return Err(BackendError::Platform(-5));
        }
        if core::mem::take(&mut self.vsync_in_next_commit) {
            self.vsync();
        }
        let index = match self.outputs.iter().position(|(id, _)| *id == frame.output) {
            Some(index) => index,
            None => {
                self.outputs.push((frame.output, OutputState::default()));
                self.outputs.len() - 1
            }
        };
        let state = &mut self.outputs[index].1;
        if state.pending.is_some() && !self.caps.replace_pending {
            return Err(BackendError::Busy);
        }
        let planes = plan
            .assignments()
            .iter()
            .map(|a| PlaneState {
                plane: a.plane,
                buffer: frame.layers[a.layer].buffer,
                zpos: a.zpos,
            })
            .collect::<Vec<_>>();
        let tokens: Vec<_> = self
            .tokens
            .iter()
            .filter(|(b, _)| planes.iter().any(|p| p.buffer == *b))
            .copied()
            .collect();
        let waiting = tokens
            .iter()
            .filter(|(_, t)| !self.signalled.contains(t))
            .copied()
            .collect();
        state.pending = Some(Commit {
            submission,
            planes,
            waiting,
            tokens,
        });
        self.commits += 1;
        if let Some(event) = self.event_in_next_commit.take() {
            self.events.push_back(event);
        }
        if core::mem::take(&mut self.vsync_after_next_commit) {
            self.vsync();
        }
        Ok(())
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.events.pop_front()
    }

    fn waits_for_readiness(&self) -> bool {
        self.waits_for_readiness
    }

    fn set_readiness(&mut self, buffer: BufferId, token: ReadyToken) -> Result<(), BackendError> {
        if !self.waits_for_readiness {
            return Err(BackendError::Rejected);
        }
        if self.lost {
            return Err(BackendError::DeviceLost);
        }
        self.tokens.retain(|(b, _)| *b != buffer);
        self.tokens.push((buffer, token));
        self.readiness_log.push((buffer, token));
        Ok(())
    }

    fn clear_readiness(&mut self, buffer: BufferId) {
        self.tokens.retain(|(b, _)| *b != buffer);
        for (_, state) in &mut self.outputs {
            if let Some(commit) = &mut state.pending {
                commit.waiting.retain(|(b, _)| *b != buffer);
                commit.tokens.retain(|(b, _)| *b != buffer);
            }
        }
    }

    fn readiness_failed(&mut self, token: ReadyToken) {
        self.failed_log.push(token);
        self.tokens.retain(|(_, t)| *t != token);
        // A commit showing a buffer the engine still counts pending on the
        // token is withdrawn, even if the token signalled at the fake: the
        // engine drops it, so it is never latched, and what was latched
        // before stays on screen.
        for (_, state) in &mut self.outputs {
            if state
                .pending
                .as_ref()
                .is_some_and(|c| c.tokens.iter().any(|(_, t)| *t == token))
            {
                state.pending = None;
            }
        }
    }
}

/// An image in host memory: 32-bit pixels `0xAARRGGBB` (ARGB8888, or
/// XRGB8888 with the top byte unused), row after row, no padding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostImage {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// `width * height` pixels.
    pub pixels: Vec<u32>,
}

impl HostImage {
    /// An image of one colour.
    pub fn filled(width: u32, height: u32, pixel: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![pixel; (width * height) as usize],
        }
    }

    /// An image whose pixel at `(x, y)` is `f(x, y)`.
    pub fn from_fn(width: u32, height: u32, mut f: impl FnMut(u32, u32) -> u32) -> Self {
        let mut pixels = Vec::with_capacity((width * height) as usize);
        for y in 0..height {
            for x in 0..width {
                pixels.push(f(x, y));
            }
        }
        Self {
            width,
            height,
            pixels,
        }
    }

    /// The pixel at `(x, y)`.
    pub fn get(&self, x: u32, y: u32) -> u32 {
        self.pixels[(y * self.width + x) as usize]
    }

    /// Replaces the pixel at `(x, y)`.
    pub fn set(&mut self, x: u32, y: u32, pixel: u32) {
        self.pixels[(y * self.width + x) as usize] = pixel;
    }
}

/// Source-over of one pixel `src` onto `dst` with layer alpha `alpha`
/// (`0xFFFF` opaque), in integer arithmetic rounded to nearest:
///
/// - [`BlendMode::Opaque`]: the source's pixel alpha is ignored (taken as
///   255); `out = s * a + d * (1 - a)` with `a` the layer alpha.
/// - [`BlendMode::Coverage`]: `out = s * sa * a + d * (1 - sa * a)`.
/// - [`BlendMode::Premultiplied`]: `out = s * a + d * (1 - sa * a)`,
///   clamped to 255.
///
/// The alpha byte of the result is `sa * a + da * (1 - sa * a)` (with `sa`
/// 255 for `Opaque`), so it is 255 over an opaque destination.
pub fn blend_pixel(dst: u32, src: u32, alpha: u16, mode: BlendMode) -> u32 {
    const S: u64 = 255 * 0xFFFF;
    let pa = u64::from(alpha);
    let sa = match mode {
        BlendMode::Opaque => 255,
        BlendMode::Premultiplied | BlendMode::Coverage => u64::from(src >> 24),
    };
    // Effective coverage of the source, scaled by S.
    let a = sa * pa;
    let mut out = 0u32;
    for shift in [0u32, 8, 16] {
        let s = u64::from((src >> shift) & 0xFF);
        let d = u64::from((dst >> shift) & 0xFF);
        let source = match mode {
            BlendMode::Premultiplied => s * pa * 255,
            BlendMode::Opaque | BlendMode::Coverage => s * a,
        };
        let c = ((source + d * (S - a) + S / 2) / S).min(255);
        out |= (c as u32) << shift;
    }
    let da = u64::from(dst >> 24);
    let out_alpha = ((255 * a + da * (S - a) + S / 2) / S).min(255);
    out | (out_alpha as u32) << 24
}

/// One call of [`Blender::blend`] seen by a [`HostBlender`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendCall {
    /// The destination buffer.
    pub dst: BufferId,
    /// The operations, in order.
    pub ops: Vec<BlendOp>,
    /// What the call returned.
    pub result: Result<u32, BlendError>,
}

/// A pre-composition blender over [`HostImage`]s, one per buffer, with the
/// math of [`blend_pixel`]. It records every call, and can be made to fail.
#[derive(Clone, Debug, Default)]
pub struct HostBlender {
    images: HashMap<BufferId, HostImage>,
    calls: Vec<BlendCall>,
    fail_next: Option<BlendError>,
}

impl HostBlender {
    /// A blender that knows no buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Binds `buffer` to `image`, replacing what it held: the producer's
    /// drawing.
    pub fn set_image(&mut self, buffer: BufferId, image: HostImage) {
        self.images.insert(buffer, image);
    }

    /// The image bound to `buffer`.
    pub fn image(&self, buffer: BufferId) -> Option<&HostImage> {
        self.images.get(&buffer)
    }

    /// Every call so far, in order.
    pub fn calls(&self) -> &[BlendCall] {
        &self.calls
    }

    /// Makes the next call fail with `error` after it blended its first
    /// operation, so that the destination is partly written, as a blender
    /// that fails half-way leaves it.
    pub fn fail_next(&mut self, error: BlendError) {
        self.fail_next = Some(error);
    }

    fn run(&mut self, dst: BufferId, ops: &[BlendOp]) -> Result<u32, BlendError> {
        let fail = self.fail_next.take();
        let mut target = self
            .images
            .remove(&dst)
            .ok_or(BlendError::UnknownBuffer(dst))?;
        let mut written = 0u32;
        let mut result = Ok(());
        for (index, op) in ops.iter().enumerate() {
            if let (Some(error), 1..) = (fail, index) {
                result = Err(error);
                break;
            }
            if let Err(error) = self.blend_one(&mut target, op) {
                result = Err(error);
                break;
            }
            written += op.dst_rect.width * op.dst_rect.height;
        }
        if let (Some(error), Ok(())) = (fail, result) {
            result = Err(error);
        }
        self.images.insert(dst, target);
        result.map(|()| written)
    }

    fn blend_one(&self, target: &mut HostImage, op: &BlendOp) -> Result<(), BlendError> {
        let source = self
            .images
            .get(&op.src)
            .ok_or(BlendError::UnknownBuffer(op.src))?;
        let inside = |image: &HostImage, r: &composition_core::Rect| {
            r.x >= 0
                && r.y >= 0
                && r.x as u64 + u64::from(r.width) <= u64::from(image.width)
                && r.y as u64 + u64::from(r.height) <= u64::from(image.height)
        };
        if op.src_rect.width != op.dst_rect.width
            || op.src_rect.height != op.dst_rect.height
            || !inside(source, &op.src_rect)
            || !inside(target, &op.dst_rect)
        {
            return Err(BlendError::Unsupported);
        }
        for row in 0..op.dst_rect.height {
            for column in 0..op.dst_rect.width {
                let s = source.get(op.src_rect.x as u32 + column, op.src_rect.y as u32 + row);
                let (x, y) = (op.dst_rect.x as u32 + column, op.dst_rect.y as u32 + row);
                target.set(x, y, blend_pixel(target.get(x, y), s, op.alpha, op.mode));
            }
        }
        Ok(())
    }
}

impl Blender for HostBlender {
    fn blend(&mut self, dst: BufferId, ops: &[BlendOp]) -> Result<u32, BlendError> {
        let result = self.run(dst, ops);
        self.calls.push(BlendCall {
            dst,
            ops: ops.to_vec(),
            result,
        });
        result
    }
}
