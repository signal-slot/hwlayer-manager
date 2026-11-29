//! Randomized model test of the readiness token (docs/sync-fences.md §3.1)
//! through the core's public engine API.
//!
//! Deterministic pseudo-random sequences (an inline xorshift generator and
//! fixed seeds, so composition-core keeps no dependency, not even a
//! dev-dependency) register buffers, finish them with a token or plainly,
//! signal, fail, time tokens out by advancing the clock, present, latch,
//! rewrite and unregister. A small reference model runs beside the engine and
//! is compared after every step:
//!
//! - a buffer whose readiness is pending is never accepted for display by a
//!   backend that does not wait for it, and is accepted by one that does;
//! - a signalled (plain) buffer is accepted;
//! - a failed or timed-out buffer is refused with `BufferNotReady`, and a
//!   submission a waiting backend still held for it is reported `Dropped`;
//! - nothing panics, and the number of buffers with a readiness entry never
//!   exceeds the buffer table's capacity.
//!
//! A failure message names the configuration, the seed and the step.
//!
//! Host tests only: they say nothing about any kernel or board. The fixed
//! cases are in `readiness_engine.rs`; this file does not repeat them.

#![forbid(unsafe_code)]

use composition_core::limits::MAX_BUFFERS;
use composition_core::planner::Plan;
use composition_core::{
    BackendError, BackendEvent, BufferId, BufferInfo, Capabilities, DisplayBackend, DisplayEvent,
    Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat,
    PlaneCaps, PlaneId, PlaneKind, PresentError, ReadinessState, ReadyToken, Rect, Size,
    SubmissionId, Zpos,
};

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 64, 48);
const TOKENS: u64 = 5;
const SEEDS: [u64; 6] = [
    1,
    0x9e37_79b9_7f4a_7c15,
    0xdead_beef,
    42,
    0x0123_4567_89ab_cdef,
    7_777_777,
];
const STEPS: usize = 4000;

/// xorshift64*: small, deterministic, good enough for choosing operations.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn below(&mut self, n: u64) -> u64 {
        (self.next() >> 11) % n
    }
}

struct Backend {
    waits: bool,
    events: Vec<BackendEvent>,
}

impl DisplayBackend for Backend {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: Size::new(64, 48),
                refresh_mhz: 60_000,
            })
            .unwrap();
        let mut plane = PlaneCaps {
            id: PlaneId(1),
            kind: PlaneKind::Primary,
            outputs: 1,
            zpos: Zpos::Fixed(0),
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
    }

    fn check(&mut self, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
        Ok(())
    }

    fn commit(&mut self, _: SubmissionId, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
        Ok(())
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        if self.events.is_empty() {
            None
        } else {
            Some(self.events.remove(0))
        }
    }

    fn waits_for_readiness(&self) -> bool {
        self.waits
    }

    fn set_readiness(&mut self, _: BufferId, _: ReadyToken) -> Result<(), BackendError> {
        Ok(())
    }

    fn clear_readiness(&mut self, _: BufferId) {}

    fn readiness_failed(&mut self, _: ReadyToken) {}
}

/// Reference model of one buffer's readiness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R {
    Writable,
    Plain,
    Pending { token: u64, since: u64 },
    Failed(u64),
    TimedOut(u64),
}

#[derive(Clone, Copy, Debug)]
struct Buf {
    registered: bool,
    r: R,
    /// Submitted or on screen, as the released events tell.
    in_use: bool,
}

const FRESH: Buf = Buf {
    registered: true,
    r: R::Writable,
    in_use: false,
};
const GONE: Buf = Buf {
    registered: false,
    r: R::Writable,
    in_use: false,
};

#[derive(Clone, Copy, Debug)]
enum Failure {
    Failed,
    TimedOut,
}

struct Config {
    name: &'static str,
    waits: bool,
    timeout: Option<u64>,
    buffers: usize,
}

const CONFIGS: [Config; 4] = [
    Config {
        name: "plain-backend",
        waits: false,
        timeout: None,
        buffers: 6,
    },
    Config {
        name: "plain-backend-timeout",
        waits: false,
        timeout: Some(20),
        buffers: 6,
    },
    Config {
        name: "waiting-backend",
        waits: true,
        timeout: Some(25),
        buffers: 6,
    },
    Config {
        name: "capacity",
        waits: true,
        timeout: Some(40),
        buffers: MAX_BUFFERS + 6,
    },
];

struct Run {
    ctx: String,
    engine: Engine<Backend>,
    model: Vec<Buf>,
    inflight: Option<(SubmissionId, usize)>,
    now: u64,
    waits: bool,
    timeout: Option<u64>,
    /// How often the run reached the cases the invariants are about.
    drops: usize,
    pending_accepted: usize,
    pending_refused: usize,
    failed_refused: usize,
}

fn id(i: usize) -> BufferId {
    BufferId(i as u32 + 1)
}

fn info() -> BufferInfo {
    BufferInfo {
        size: Size::new(64, 48),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    }
}

fn present_err(e: PresentError) -> Result<(), Error> {
    Err(Error::Present(e))
}

impl Run {
    fn new(config: &Config, seed: u64) -> Self {
        let backend = Backend {
            waits: config.waits,
            events: Vec::new(),
        };
        let mut engine = Engine::new(backend);
        engine.set_readiness_timeout(config.timeout);
        Self {
            ctx: format!("config {} seed {seed:#x}", config.name),
            engine,
            model: vec![GONE; config.buffers],
            inflight: None,
            now: 0,
            waits: config.waits,
            timeout: config.timeout,
            drops: 0,
            pending_accepted: 0,
            pending_refused: 0,
            failed_refused: 0,
        }
    }

    fn registered(&self) -> usize {
        self.model.iter().filter(|b| b.registered).count()
    }

    /// Applies the events the engine reports to the model; returns the
    /// submissions reported dropped.
    fn drain(&mut self, step: usize) -> Vec<SubmissionId> {
        let mut dropped = Vec::new();
        loop {
            let event = self
                .engine
                .poll_event()
                .unwrap_or_else(|e| panic!("{} step {step}: poll_event: {e:?}", self.ctx));
            let Some(event) = event else { break };
            match event {
                DisplayEvent::Presented { submission, .. } => {
                    let Some((sent, buffer)) = self.inflight.take() else {
                        panic!(
                            "{} step {step}: presented {submission:?}, none in flight",
                            self.ctx
                        );
                    };
                    assert_eq!(sent, submission, "{} step {step}: latch", self.ctx);
                    if matches!(self.model[buffer].r, R::Pending { .. }) {
                        assert!(
                            self.waits,
                            "{} step {step}: pending buffer shown by a backend that does not wait",
                            self.ctx
                        );
                        // It waited for the token: the content was complete.
                        self.model[buffer].r = R::Plain;
                    }
                }
                DisplayEvent::Dropped { submission, .. } => {
                    let Some((sent, _)) = self.inflight.take() else {
                        panic!(
                            "{} step {step}: dropped {submission:?}, none in flight",
                            self.ctx
                        );
                    };
                    assert_eq!(sent, submission, "{} step {step}: drop", self.ctx);
                    dropped.push(submission);
                }
                DisplayEvent::Released { buffer } => {
                    let i = buffer.0 as usize - 1;
                    assert!(
                        self.model[i].in_use,
                        "{} step {step}: released {buffer:?}, not in use",
                        self.ctx
                    );
                    self.model[i].in_use = false;
                }
                other => panic!("{} step {step}: unexpected event {other:?}", self.ctx),
            }
        }
        dropped
    }

    /// Moves every buffer pending on `matching` to `how`; returns their
    /// indices.
    fn fail_model(&mut self, matching: impl Fn(u64, u64) -> bool, how: Failure) -> Vec<usize> {
        let mut changed = Vec::new();
        for (i, b) in self.model.iter_mut().enumerate() {
            if let R::Pending { token, since } = b.r {
                if matching(token, since) {
                    b.r = match how {
                        Failure::Failed => R::Failed(token),
                        Failure::TimedOut => R::TimedOut(token),
                    };
                    changed.push(i);
                }
            }
        }
        changed
    }

    /// A drop is reported exactly for an in-flight submission whose buffer
    /// just failed, and the buffer is released with it.
    fn check_drops(
        &self,
        step: usize,
        was_inflight: Option<(SubmissionId, usize)>,
        changed: &[usize],
        dropped: &[SubmissionId],
    ) {
        let hit = was_inflight.filter(|(_, buffer)| changed.contains(buffer));
        let expected: Vec<SubmissionId> = hit.iter().map(|(sub, _)| *sub).collect();
        assert_eq!(
            dropped, expected,
            "{} step {step}: a submission waiting on a failed token is dropped, no other",
            self.ctx
        );
        if let Some((_, buffer)) = hit {
            assert!(
                !self.model[buffer].in_use,
                "{} step {step}: dropped buffer not released",
                self.ctx
            );
        }
    }

    fn present(&mut self, step: usize, b: usize) {
        let model = self.model[b];
        let layers = [Layer::new(id(b), FULL, FULL, 0)];
        let result = self.engine.present(&Frame {
            output: OUT,
            layers: &layers,
        });
        let acceptable = model.registered
            && (model.r == R::Plain || (matches!(model.r, R::Pending { .. }) && self.waits));
        let busy = self.inflight.is_some();
        match result {
            Ok(submission) => {
                assert!(
                    acceptable && !busy,
                    "{} step {step}: buffer {b} accepted in state {:?} (waits {}, busy {busy})",
                    self.ctx,
                    model.r,
                    self.waits
                );
                self.pending_accepted += usize::from(matches!(model.r, R::Pending { .. }));
                self.model[b].in_use = true;
                self.inflight = Some((submission, b));
                if !self.waits {
                    self.engine
                        .backend_mut()
                        .events
                        .push(BackendEvent::Latched {
                            output: OUT,
                            submission,
                        });
                }
            }
            Err(error) => {
                assert!(
                    !(acceptable && !busy),
                    "{} step {step}: buffer {b} in state {:?} refused with {error:?}",
                    self.ctx,
                    model.r
                );
                if model.registered && !busy {
                    self.pending_refused += usize::from(matches!(model.r, R::Pending { .. }));
                    self.failed_refused +=
                        usize::from(matches!(model.r, R::Failed(_) | R::TimedOut(_)));
                    assert_eq!(
                        error,
                        Error::Present(PresentError::BufferNotReady(id(b))),
                        "{} step {step}: buffer {b} in state {:?}",
                        self.ctx,
                        model.r
                    );
                }
            }
        }
    }

    fn step(&mut self, rng: &mut Rng, step: usize) {
        let was_inflight = self.inflight;
        let mut changed: Vec<usize> = Vec::new();
        let b = rng.below(self.model.len() as u64) as usize;
        let token = rng.below(TOKENS);
        let model = self.model[b];
        let ctx = self.ctx.clone();
        match rng.below(100) {
            0..=5 => {
                let result = self.engine.register_buffer(id(b), info());
                if model.registered {
                    let want = present_err(PresentError::DuplicateBuffer(id(b)));
                    assert_eq!(result, want, "{ctx} step {step}");
                } else if self.registered() >= MAX_BUFFERS {
                    let want = present_err(PresentError::BufferTableFull);
                    assert_eq!(result, want, "{ctx} step {step}");
                } else {
                    assert_eq!(result, Ok(()), "{ctx} step {step}");
                    self.model[b] = FRESH;
                }
            }
            6..=7 => {
                let result = self.engine.unregister_buffer(id(b));
                if !model.registered {
                    assert!(result.is_err(), "{ctx} step {step}");
                } else if model.in_use {
                    let want = present_err(PresentError::BufferInUse(id(b)));
                    assert_eq!(result, want, "{ctx} step {step}");
                } else {
                    assert_eq!(result, Ok(()), "{ctx} step {step}");
                    self.model[b] = GONE;
                }
            }
            8..=22 => {
                let result = self.engine.begin_write(id(b));
                if !model.registered {
                    assert!(result.is_err(), "{ctx} step {step}");
                } else if model.in_use {
                    let want = present_err(PresentError::BufferInUse(id(b)));
                    assert_eq!(result, want, "{ctx} step {step}");
                } else {
                    assert_eq!(result, Ok(()), "{ctx} step {step}");
                    // A write forgets any token, whatever its state.
                    self.model[b].r = R::Writable;
                }
            }
            23..=32 => {
                let result = self.engine.finish_write(id(b));
                if model.registered && model.r == R::Writable {
                    assert_eq!(result, Ok(()), "{ctx} step {step}");
                    self.model[b].r = R::Plain;
                } else {
                    assert!(
                        result.is_err(),
                        "{ctx} step {step}: finish_write, {:?}",
                        model.r
                    );
                }
            }
            33..=47 => {
                let result = self.engine.finish_write_pending(id(b), ReadyToken(token));
                if model.registered && model.r == R::Writable {
                    assert_eq!(result, Ok(()), "{ctx} step {step}");
                    self.model[b].r = R::Pending {
                        token,
                        since: self.now,
                    };
                } else {
                    assert!(
                        result.is_err(),
                        "{ctx} step {step}: finish pending, {:?}",
                        model.r
                    );
                }
            }
            48..=57 => {
                let expected: Vec<usize> = (0..self.model.len())
                    .filter(
                        |&i| matches!(self.model[i].r, R::Pending { token: t, .. } if t == token),
                    )
                    .collect();
                let count = self.engine.readiness_signalled(ReadyToken(token));
                assert_eq!(count, expected.len(), "{ctx} step {step}: signal count");
                for i in expected {
                    self.model[i].r = R::Plain;
                }
            }
            58..=64 => {
                changed = self.fail_model(|t, _| t == token, Failure::Failed);
                let count = self
                    .engine
                    .readiness_failed(ReadyToken(token))
                    .unwrap_or_else(|e| panic!("{ctx} step {step}: readiness_failed: {e:?}"));
                assert_eq!(count, changed.len(), "{ctx} step {step}: failure count");
            }
            65..=72 => {
                self.now += rng.below(15);
                if let Some(timeout) = self.timeout {
                    // Time-out is per token: once one buffer waiting on a
                    // token is overdue, the token and all its buffers fail.
                    let now = self.now;
                    let overdue: Vec<u64> = self
                        .model
                        .iter()
                        .filter_map(|m| match m.r {
                            R::Pending { token, since } if now.saturating_sub(since) >= timeout => {
                                Some(token)
                            }
                            _ => None,
                        })
                        .collect();
                    changed = self.fail_model(|t, _| overdue.contains(&t), Failure::TimedOut);
                }
                self.engine.advance_time(self.now);
            }
            73..=94 => self.present(step, b),
            _ => {
                // A waiting backend latches when it likes.
                if let (Some((submission, _)), true) = (self.inflight, self.waits) {
                    self.engine
                        .backend_mut()
                        .events
                        .push(BackendEvent::Latched {
                            output: OUT,
                            submission,
                        });
                }
            }
        }
        let dropped = self.drain(step);
        self.drops += dropped.len();
        self.check_drops(step, was_inflight, &changed, &dropped);
        self.check_state(step);
    }

    fn check_state(&self, step: usize) {
        let mut with_entry = 0;
        for (i, m) in self.model.iter().enumerate() {
            let expected = match m.r {
                R::Pending { token, .. } => Some(ReadinessState::Pending(ReadyToken(token))),
                R::Failed(token) => Some(ReadinessState::Failed(ReadyToken(token))),
                R::TimedOut(token) => Some(ReadinessState::TimedOut(ReadyToken(token))),
                R::Writable | R::Plain => None,
            };
            assert_eq!(
                self.engine.readiness(id(i)),
                expected,
                "{} step {step}: readiness of buffer {i}",
                self.ctx
            );
            assert_eq!(
                self.engine.buffer_state(id(i)).is_some(),
                m.registered,
                "{} step {step}: registration of buffer {i}",
                self.ctx
            );
            with_entry += usize::from(expected.is_some());
        }
        assert!(
            with_entry <= MAX_BUFFERS && with_entry <= self.registered(),
            "{} step {step}: {with_entry} readiness entries",
            self.ctx
        );
        assert!(
            self.registered() <= MAX_BUFFERS,
            "{} step {step}: table over capacity",
            self.ctx
        );
    }
}

fn run(config: &Config, seed: u64) {
    let mut rng = Rng::new(seed);
    let mut run = Run::new(config, seed);
    // Start with every buffer the table takes; the rest meets its limit.
    for b in 0..run.model.len() {
        let result = run.engine.register_buffer(id(b), info());
        if run.registered() >= MAX_BUFFERS {
            assert_eq!(result, present_err(PresentError::BufferTableFull));
        } else {
            assert_eq!(result, Ok(()));
            run.model[b] = FRESH;
        }
    }
    for step in 0..STEPS {
        run.step(&mut rng, step);
    }
    assert!(run.registered() > 0, "{}: nothing left registered", run.ctx);
    // The run must have exercised what the invariants are about.
    assert!(
        run.failed_refused > 0,
        "{}: no failed buffer was refused",
        run.ctx
    );
    if config.waits {
        assert!(
            run.pending_accepted > 0,
            "{}: no pending buffer accepted",
            run.ctx
        );
        assert!(run.drops > 0, "{}: no submission dropped", run.ctx);
    } else {
        assert!(
            run.pending_refused > 0,
            "{}: no pending buffer refused",
            run.ctx
        );
    }
}

#[test]
fn random_readiness_matches_the_model() {
    for config in &CONFIGS {
        for seed in SEEDS {
            run(config, seed);
        }
    }
}

#[test]
fn random_readiness_generator_is_deterministic() {
    // The same seed gives the same sequence, which is what makes a printed
    // seed worth anything.
    let mut a = Rng::new(SEEDS[1]);
    let mut b = Rng::new(SEEDS[1]);
    for _ in 0..1000 {
        assert_eq!(a.next(), b.next());
    }
    assert_ne!(Rng::new(1).next(), Rng::new(2).next());
}
