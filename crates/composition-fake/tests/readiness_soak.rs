//! Deterministic soak of readiness tokens (docs/sync-fences.md §3.1) on the
//! fake backend. Host test only.
//!
//! A few thousand frames over three planes and eight buffers. Each frame
//! picks one of four modes, from a fixed seed with a xorshift generator
//! written below: no token, a token that signals, a token that fails, a
//! token that times out (the clock is advanced past the readiness timeout).
//! The fake waits for readiness, so a frame with a pending token is
//! accepted and held back until the token signals.
//!
//! A model fed by the calls' results and the engine's events is checked
//! after every step:
//!
//! * a buffer whose readiness is pending is never latched or scanned out;
//! * every submitted buffer is reported released exactly once, and only
//!   after its submission was latched and superseded, or dropped;
//! * no buffer is shown twice at once or submitted while still in use
//!   (SoW §7.2), and a failed or timed-out buffer is refused until it is
//!   written again;
//! * events for one submission come in the order latched, then released, or
//!   dropped, then released;
//! * after the run no token is left over: no buffer has a readiness and the
//!   fake waits for nothing.
//!
//! A failure panics with the seed and the frame number.

use std::collections::{BTreeMap, BTreeSet};

use composition_core::{
    BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind,
    PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const SEED: u64 = 0x5EED_0000_1234_ABCD;
const FRAMES: u32 = 3000;
const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const BUFFERS: u32 = 8;
const PLANES: u32 = 3;
const TIMEOUT: u64 = 100;

type R = Result<(), String>;

macro_rules! ensure {
    ($cond:expr, $($arg:tt)+) => {
        if !$cond {
            return Err(format!($($arg)+));
        }
    };
}

/// xorshift64.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for i in 0..PLANES {
        let mut plane = PlaneCaps {
            id: PlaneId(i + 1),
            kind: if i == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            zpos: Zpos::Fixed(i as i32),
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.planes.push(plane).unwrap();
    }
    caps
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Status {
    Pending,
    Latched,
    Superseded,
    Dropped,
}

struct Sub {
    status: Status,
    /// Each buffer with the token it waited for.
    buffers: Vec<(BufferId, Option<ReadyToken>)>,
}

struct Soak {
    engine: Engine<FakeBackend>,
    subs: BTreeMap<SubmissionId, Sub>,
    /// Buffer in use by a submission, until its Released.
    in_use: BTreeMap<BufferId, SubmissionId>,
    signalled: BTreeSet<ReadyToken>,
    latched: Option<SubmissionId>,
    clock: u64,
    next_token: u64,
    released: u32,
    dropped: u32,
    presented: u32,
}

impl Soak {
    fn new() -> Self {
        let mut backend = FakeBackend::new(caps());
        backend.set_waits_for_readiness(true);
        let mut engine = Engine::new(backend);
        engine.set_readiness_timeout(Some(TIMEOUT));
        for i in 1..=BUFFERS {
            let info = BufferInfo {
                size: Size::new(640, 480),
                format: PixelFormat::XRGB8888,
                modifier: Modifier::LINEAR,
            };
            engine.register_buffer(BufferId(i), info).unwrap();
        }
        Self {
            engine,
            subs: BTreeMap::new(),
            in_use: BTreeMap::new(),
            signalled: BTreeSet::new(),
            latched: None,
            clock: 0,
            next_token: 1,
            released: 0,
            dropped: 0,
            presented: 0,
        }
    }

    fn tick(&mut self, by: u64) {
        self.clock += by;
        self.engine.advance_time(self.clock);
    }

    /// Reads every event and checks it against the model.
    fn drain(&mut self) -> R {
        while let Some(event) = self.engine.poll_event().map_err(|e| format!("{e:?}"))? {
            match event {
                DisplayEvent::Presented { output, submission } => {
                    ensure!(output == OUT, "Presented on {output:?}");
                    let Some(sub) = self.subs.get(&submission) else {
                        return Err(format!("Presented unknown {submission:?}"));
                    };
                    ensure!(
                        sub.status == Status::Pending,
                        "{submission:?} presented while {:?}",
                        sub.status
                    );
                    for (buffer, token) in &sub.buffers {
                        if let Some(token) = token {
                            ensure!(
                                self.signalled.contains(token),
                                "{submission:?} latched with {buffer:?} still pending on {token:?}"
                            );
                        }
                    }
                    if let Some(old) = self.latched.replace(submission) {
                        self.subs.get_mut(&old).unwrap().status = Status::Superseded;
                    }
                    self.subs.get_mut(&submission).unwrap().status = Status::Latched;
                    self.presented += 1;
                }
                DisplayEvent::Dropped { output, submission } => {
                    ensure!(output == OUT, "Dropped on {output:?}");
                    let Some(sub) = self.subs.get_mut(&submission) else {
                        return Err(format!("Dropped unknown {submission:?}"));
                    };
                    ensure!(
                        sub.status == Status::Pending,
                        "{submission:?} dropped while {:?}",
                        sub.status
                    );
                    sub.status = Status::Dropped;
                    self.dropped += 1;
                }
                DisplayEvent::Released { buffer } => {
                    let Some(owner) = self.in_use.remove(&buffer) else {
                        return Err(format!("{buffer:?} released twice or never used"));
                    };
                    let status = self.subs[&owner].status;
                    ensure!(
                        matches!(status, Status::Superseded | Status::Dropped),
                        "{buffer:?} released while its submission is {status:?}"
                    );
                    self.released += 1;
                }
                other => return Err(format!("unexpected event {other:?}")),
            }
        }
        Ok(())
    }

    /// Checks the state that must hold after every step.
    fn check(&self) -> R {
        let scanout: Vec<BufferId> = self
            .engine
            .backend()
            .scanout(OUT)
            .map(|p| p.iter().map(|s| s.buffer).collect())
            .unwrap_or_default();
        let unique: BTreeSet<_> = scanout.iter().collect();
        ensure!(
            unique.len() == scanout.len(),
            "buffer scanned twice: {scanout:?}"
        );
        for buffer in &scanout {
            ensure!(
                self.engine
                    .readiness(*buffer)
                    .is_none_or(|r| !r.is_pending()),
                "{buffer:?} scanned out while pending"
            );
        }
        for (buffer, sub) in &self.in_use {
            let state = self.engine.buffer_state(*buffer);
            ensure!(
                matches!(state, Some(BufferState::Submitted | BufferState::Scanning)),
                "{buffer:?} used by {sub:?} but {state:?}"
            );
        }
        for i in 1..=BUFFERS {
            let buffer = BufferId(i);
            if self
                .engine
                .readiness(buffer)
                .is_some_and(|r| r.is_pending())
            {
                ensure!(
                    self.engine.buffer_state(buffer) != Some(BufferState::Scanning),
                    "{buffer:?} scanning while pending"
                );
            }
        }
        Ok(())
    }

    fn present(&mut self, buffers: &[BufferId]) -> Result<SubmissionId, Error> {
        let layers: Vec<Layer> = buffers
            .iter()
            .map(|b| Layer::new(*b, FULL, FULL, 0))
            .collect();
        self.engine.present(&Frame {
            output: OUT,
            layers: &layers,
        })
    }

    fn frame(&mut self, rng: &mut Rng) -> R {
        self.tick(1);
        let mut pool: Vec<BufferId> = (1..=BUFFERS)
            .map(BufferId)
            .filter(|b| {
                matches!(
                    self.engine.buffer_state(*b),
                    Some(BufferState::Ready | BufferState::Writable)
                )
            })
            .collect();
        ensure!(pool.len() >= PLANES as usize, "only {pool:?} idle");
        let count = 1 + rng.below(PLANES as u64) as usize;
        let mut chosen = Vec::new();
        while chosen.len() < count {
            chosen.push(pool.remove(rng.below(pool.len() as u64) as usize));
        }

        // 0 no token, 1 signal, 2 fail, 3 time out.
        let mode = rng.below(4);
        let mut buffers = Vec::new();
        for (i, buffer) in chosen.iter().enumerate() {
            if self.engine.buffer_state(*buffer) == Some(BufferState::Ready) {
                self.engine
                    .begin_write(*buffer)
                    .map_err(|e| format!("{e:?}"))?;
            }
            // The first layer carries a token in every token mode; the
            // others sometimes, so one frame mixes ready and pending.
            let token = (mode != 0 && (i == 0 || rng.below(2) == 0)).then(|| {
                let t = ReadyToken(self.next_token);
                self.next_token += 1;
                t
            });
            match token {
                Some(t) => self.engine.finish_write_pending(*buffer, t),
                None => self.engine.finish_write(*buffer),
            }
            .map_err(|e| format!("{e:?}"))?;
            buffers.push((*buffer, token));
        }
        let tokens: Vec<ReadyToken> = buffers.iter().filter_map(|(_, t)| *t).collect();

        let id = self
            .present(&chosen)
            .map_err(|e| format!("present: {e:?}"))?;
        for (buffer, _) in &buffers {
            ensure!(
                !self.in_use.contains_key(buffer),
                "{buffer:?} reused while in use"
            );
            self.in_use.insert(*buffer, id);
        }
        self.subs.insert(
            id,
            Sub {
                status: Status::Pending,
                buffers: buffers.clone(),
            },
        );
        self.drain()?;
        self.check()?;

        // A vertical blank with a token pending latches nothing.
        self.engine.backend_mut().vsync();
        self.drain()?;
        self.check()?;
        if !tokens.is_empty() {
            ensure!(
                self.subs[&id].status == Status::Pending,
                "{id:?} latched while a token is pending"
            );
        }

        // The tokens resolve, all but one of them as signals.
        let odd = tokens.first().copied();
        for t in &tokens {
            if Some(*t) == odd && (mode == 2 || mode == 3) {
                continue;
            }
            self.engine.backend_mut().signal_token(*t);
            ensure!(
                self.engine.readiness_signalled(*t) == 1,
                "{t:?} not signalled"
            );
            self.signalled.insert(*t);
            self.drain()?;
            self.check()?;
        }
        match (mode, odd) {
            (2, Some(t)) => {
                ensure!(
                    self.engine.readiness_failed(t) == Ok(1),
                    "{t:?} failed refused"
                );
            }
            (3, Some(_)) => self.tick(TIMEOUT + 1),
            _ => {}
        }
        self.drain()?;
        self.check()?;

        if mode == 2 || mode == 3 {
            let status = self.subs[&id].status;
            ensure!(status == Status::Dropped, "{id:?} is {status:?}");
            let (buffer, token) = buffers[0];
            let token = token.unwrap();
            let state = self.engine.readiness(buffer);
            let want = if mode == 2 {
                ReadinessState::Failed(token)
            } else {
                ReadinessState::TimedOut(token)
            };
            ensure!(state == Some(want), "{buffer:?} readiness {state:?}");
            // Refused until written again; a late signal changes nothing.
            ensure!(
                self.present(&[buffer])
                    == Err(Error::Present(PresentError::BufferNotReady(buffer))),
                "{buffer:?} not refused"
            );
            ensure!(self.engine.readiness_signalled(token) == 0, "late signal");
            ensure!(
                self.engine.readiness(buffer) == Some(want),
                "late signal changed {buffer:?}"
            );
        } else {
            self.engine.backend_mut().vsync();
            self.drain()?;
            self.check()?;
            let status = self.subs[&id].status;
            ensure!(status == Status::Latched, "{id:?} is {status:?}");
        }
        Ok(())
    }

    /// Blanks the output so the last latched submission is superseded, then
    /// checks that nothing is left over.
    fn finish(&mut self) -> R {
        let id = self.present(&[]).map_err(|e| format!("blank: {e:?}"))?;
        self.subs.insert(
            id,
            Sub {
                status: Status::Pending,
                buffers: Vec::new(),
            },
        );
        self.engine.backend_mut().vsync();
        self.drain()?;
        self.check()?;
        ensure!(self.in_use.is_empty(), "still in use: {:?}", self.in_use);
        ensure!(
            self.subs.values().all(|s| s.status != Status::Pending),
            "a submission is still pending"
        );
        ensure!(
            self.released > 0 && self.dropped > 0 && self.presented > 0,
            "run exercised too little"
        );
        for i in 1..=BUFFERS {
            let buffer = BufferId(i);
            let state = self.engine.readiness(buffer);
            ensure!(
                state.is_none_or(|r| !r.is_pending()),
                "{buffer:?} still pending: {state:?}"
            );
            // Writing again forgets even a failed token.
            self.engine
                .begin_write(buffer)
                .map_err(|e| format!("{buffer:?}: {e:?}"))?;
            ensure!(
                self.engine.readiness(buffer).is_none(),
                "{buffer:?} keeps a token"
            );
        }
        ensure!(
            self.engine.backend().waiting_tokens(OUT).is_empty(),
            "the fake still waits"
        );
        ensure!(self.engine.poll_event() == Ok(None), "events left over");
        Ok(())
    }
}

fn run(seed: u64) -> Result<(), (u32, String)> {
    let mut rng = Rng(seed);
    let mut soak = Soak::new();
    for frame in 0..FRAMES {
        soak.frame(&mut rng).map_err(|e| (frame, e))?;
    }
    soak.finish().map_err(|e| (FRAMES, e))
}

#[test]
fn readiness_soak_holds_its_invariants() {
    if let Err((frame, message)) = run(SEED) {
        panic!("readiness soak failed: seed {SEED:#x}, frame {frame}: {message}");
    }
}

#[test]
fn readiness_soak_is_deterministic() {
    // Two runs of one seed make the same decisions: the same counts.
    let counts = |seed| {
        let mut rng = Rng(seed);
        let mut soak = Soak::new();
        for frame in 0..200 {
            soak.frame(&mut rng)
                .unwrap_or_else(|e| panic!("seed {seed:#x}, frame {frame}: {e}"));
        }
        (soak.presented, soak.dropped, soak.released, soak.next_token)
    };
    assert_eq!(counts(SEED), counts(SEED));
}
