//! Caller-owned memory for a stateful form of [`advise`](crate::advise::advise).
//!
//! `docs/engine-advise-stateful-design.md` proposes an advisor that keeps
//! state between frames: the previous composed run (hysteresis against
//! flapping, §3.2) and candidates the caller's check or a real commit
//! refused (§3.3). This module holds that state and its bookkeeping:
//! [`AdviseMemory`], [`StatefulOptions`], [`Outcome`], [`StatefulError`],
//! [`StatefulAdvice`], the refusal ring of [`MAX_REFUSALS`] entries with its
//! time to live, the assignment signature, the epoch and key checks,
//! [`report_outcome`] and [`reset`], and the call that uses them,
//! [`advise_with_memory`], which runs the candidates of the stateless
//! advisor through the same shared loop in a stateful order.
//!
//! The stateless [`advise`](crate::advise::advise), [`Advice`] and
//! [`Blocker`](crate::advise::Blocker) are unchanged.
//!
//! # The rules of [`advise_with_memory`] (read from source)
//!
//! * **Hysteresis (§3.2), only with `hold_frames > 0`.** If the memory holds
//!   an advice for the same layer keys, its run is tried first. If it is
//!   illegal (the planner or the caller's check refuses it), the stateless
//!   order follows at once (demote at once; legality is never traded for
//!   stability). If it is legal, only the runs that compose fewer layers are
//!   searched, in the stateless order. If one of them is legal, the streak
//!   grows and the previous run is kept ([`StatefulAdvice::held`]) until the
//!   streak reaches `hold_frames`; then the smaller run is taken and the
//!   streak starts over. If none is, the previous run is kept and the streak
//!   starts over (a run of the same size, even a lower one, does not replace
//!   it).
//! * **Refusals (§3.3).** A legal plan whose signature the memory holds as
//!   refused, and not expired, is skipped without calling the check. A plan
//!   the check refuses is recorded for `refusal_ttl_frames` calls (0 records
//!   nothing).
//!
//! With `hold_frames == 0` and `refusal_ttl_frames == 0` the call is the
//! stateless search with hooks that do nothing, so its [`Advice`] equals
//! [`advise`](crate::advise::advise) for the same inputs, counters
//! ([`Advice::candidates`], [`Advice::backend_checks`]) included. This holds
//! on any memory, not only a fresh one, as long as the memory holds no
//! refusal (none is recorded with a time to live of 0, also not by
//! [`report_outcome`]).
//!
//! Open questions of the design note (§8) this module settles. Each is
//! **taken by the implementation, owner may revisit**:
//!
//! * **Q1.** The memory is caller-owned: one [`AdviseMemory`] per output,
//!   stored wherever the caller likes. The engine does not hold it, so
//!   `CE_ENGINE_SIZE` does not grow.
//! * **Q2.** Layer identity is a side array of `u64` keys,
//!   [`StatefulOptions::layer_keys`]; `Layer` is unchanged. An empty array
//!   means matching by index ([`StatefulAdvice::identity_used`] is `false`);
//!   any other length than `frame.layers.len()` is
//!   [`StatefulError::KeyCount`], not a silent fallback.
//! * **Q3.** `hold_frames` and `refusal_ttl_frames` count frames (calls for
//!   one output), not time, and both default to 0. With both at 0 the
//!   advice is exactly the stateless one. No data supports any other value.
//! * **Q5.** A candidate skipped because the memory holds a refusal of it
//!   is reported as [`Blocker::Backend`](crate::advise::Blocker::Backend),
//!   as one refused now is; no new `Blocker` variant and no new
//!   `RejectReasons` bit. The wrapper counts the skips in
//!   [`StatefulAdvice::from_memory_skips`] instead of a per-layer flag.
//! * **Report errors.** [`report_outcome`] takes the time to live of the
//!   refusal as an argument, the same `refusal_ttl_frames` the caller gives
//!   the advise calls; with 0 a failed commit records no refusal but still
//!   resets the streak and drops the previous run.
//! * **Wrong output.** A memory belongs to the first output it is used
//!   with; using it for another one is [`StatefulError::WrongOutput`] until
//!   [`reset`].
//! * **`hold_frames == 0` turns the hysteresis off.** The note's step 4
//!   (keep a run of the same size) would otherwise make a non-fresh memory
//!   differ from the stateless advice with `hold_frames == 0`; the note also
//!   asks that both settings at 0 give exactly the stateless advice. The
//!   implementation takes the second: with 0 the previous run is not tried
//!   first and nothing is sticky; only refusals act. `hold_frames == 1`
//!   switches to a smaller legal run at once but keeps a run of the same
//!   size.
//! * **The streak counts at `>=`.** The streak is incremented on the call
//!   that finds a smaller legal run, then compared: `hold_frames = N` keeps
//!   the previous run on `N - 1` calls and switches on the `N`-th.
//! * **Which previous run is tried.** The remembered run is used only if
//!   the keys match (same layer count and same key, or index, at every
//!   frame position), it lies within the layers now on the output, covers
//!   every layer no plane can take, and every layer it now holds was off
//!   planes in the remembered advice. A previous direct advice (no run) is
//!   tried as the frame as it is. Run positions are stacking positions, so a
//!   layer that moved in `z_order` can make the same positions name other
//!   layers; the run is then still checked for legality, only the
//!   stickiness is weaker.
//! * **Blockers of a kept run.** A kept or held run is built by the same
//!   `build` as the stateless advice; its layers read the blockers the
//!   failed candidates of this call give, `Blocker::Combination` where
//!   none failed. That a smaller
//!   run was legal is told by [`StatefulAdvice::held`], not by the blockers.
//! * **Counters.** With hysteresis, [`Advice::candidates`] and
//!   [`Advice::backend_checks`] count every candidate and check of the call,
//!   the previous run included, under the same budgets as the stateless
//!   call. Skipped plans are not counted as checks.
//! * **Errors.** An error of the stateless advisor before the search
//!   (unknown output, bad layer), a key count error and a wrong output
//!   change nothing. An error of the search itself
//!   ([`AdviceError::LimitExceeded`], [`AdviceError::NoComposePlane`],
//!   [`AdviceError::Aborted`]) keeps the counted call and the refusals
//!   recorded during it, and leaves the remembered advice as it was.
//!
//! Q4 (plane stickiness inside a run), Q6 (header versioning) and Q7 are not
//! touched. Nothing here is measured: no size, timing or glitch figure comes
//! from a board, and no compositor has used this. The size of
//! [`AdviseMemory`] is pinned by a host test only.

use crate::advise::{
    Advice, AdviceError, AdviseOptions, CandidateHooks, Placement, Prepared, SearchState, Step,
};
use crate::caps::Capabilities;
use crate::limits::MAX_LAYERS;
use crate::planner::{Assignment, BufferLookup, Plan, Verdict};
use crate::types::{Frame, OutputId, Rect};

/// Entries of the refusal ring of one [`AdviseMemory`]. A full ring
/// overwrites its oldest entry.
pub const MAX_REFUSALS: usize = 8;

/// Key the signature gives the composition target, which has no layer.
const COMPOSE_KEY: u64 = u64::MAX;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// One layer of the last advice, by the caller's key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RememberedLayer {
    /// The caller's key, or the frame index if no keys were given.
    key: u64,
    /// Plane index of the layer; `None` if composed or hidden.
    plane_index: Option<u8>,
}

/// One refused signature and the last tick it is skipped on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Refusal {
    signature: u64,
    until_tick: u64,
}

/// What the stateful advisor remembers of earlier calls for one output.
///
/// Caller-owned and fixed-size (Q1, taken by the implementation, owner may
/// revisit): no allocation, `Copy`, and [`AdviseMemory::new`] is a `const
/// fn`, so it can live in a `static` or next to the engine. All fields are
/// private; [`reset`] forgets everything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdviseMemory {
    /// Output the memory belongs to; `None` until first used.
    output: Option<OutputId>,
    /// Caller-supplied number, such as the engine generation or a
    /// capability version. A different one clears the memory.
    epoch: u32,
    /// Advise calls for this output since the memory was last cleared.
    tick: u64,
    /// The layers of the last advice, in frame order; entries
    /// `0..layer_len` are in use.
    layers: [RememberedLayer; MAX_LAYERS],
    /// Number of remembered layers.
    layer_len: u8,
    /// Composed run of the last advice, as in [`Advice::compose_run`].
    compose_run: Option<(u8, u8)>,
    /// Calls in a row on which a run with fewer composed layers was legal.
    better_streak: u16,
    /// Refusal ring; entries `0..refusal_len` are in use.
    refusals: [Refusal; MAX_REFUSALS],
    /// Number of entries in use.
    refusal_len: u8,
    /// Slot the next refusal is written to (the oldest once full).
    refusal_next: u8,
    /// Signature of the last advice returned.
    last_advised: Option<u64>,
    /// Whether the last advice matched layers by the caller's keys.
    identity_used: bool,
    /// Set by [`Outcome::CommitFailed`]: the next call does not try the
    /// previous run first (§3.2 step 2).
    drop_previous: bool,
}

impl AdviseMemory {
    /// An empty memory, bound to no output.
    pub const fn new() -> Self {
        Self {
            output: None,
            epoch: 0,
            tick: 0,
            layers: [RememberedLayer {
                key: 0,
                plane_index: None,
            }; MAX_LAYERS],
            layer_len: 0,
            compose_run: None,
            better_streak: 0,
            refusals: [Refusal {
                signature: 0,
                until_tick: 0,
            }; MAX_REFUSALS],
            refusal_len: 0,
            refusal_next: 0,
            last_advised: None,
            identity_used: false,
            drop_previous: false,
        }
    }

    /// Output the memory is bound to, if it has been used.
    pub fn output(&self) -> Option<OutputId> {
        self.output
    }

    /// Advise calls counted since the memory was last cleared.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// `true` if the memory holds an advice that [`report_outcome`] can
    /// refer to.
    pub fn has_advice(&self) -> bool {
        self.last_advised.is_some()
    }

    /// Number of refusals held, expired ones included.
    pub fn refusal_count(&self) -> usize {
        self.refusal_len as usize
    }
}

impl Default for AdviseMemory {
    fn default() -> Self {
        Self::new()
    }
}

// Bookkeeping for `advise_with_memory`.
impl AdviseMemory {
    /// Starts one advise call for `output` under `epoch`: binds an unbound
    /// memory, clears everything if `epoch` differs from the remembered
    /// one, and counts the call. Returns `true` if the memory was cleared.
    ///
    /// A memory bound to another output is left as it is.
    pub(crate) fn begin(&mut self, output: OutputId, epoch: u32) -> Result<bool, StatefulError> {
        let cleared = self.check_output(output, epoch)?;
        self.tick = self.tick.saturating_add(1);
        Ok(cleared)
    }

    /// The output and epoch part of [`begin`](Self::begin), without
    /// counting a call.
    pub(crate) fn check_output(
        &mut self,
        output: OutputId,
        epoch: u32,
    ) -> Result<bool, StatefulError> {
        match self.output {
            Some(bound) if bound != output => Err(StatefulError::WrongOutput {
                memory: bound,
                given: output,
            }),
            Some(_) if self.epoch == epoch => Ok(false),
            Some(_) => {
                *self = Self::new();
                self.output = Some(output);
                self.epoch = epoch;
                Ok(true)
            }
            None => {
                self.output = Some(output);
                self.epoch = epoch;
                Ok(false)
            }
        }
    }

    /// `true` if `signature` was refused and its time to live has not run
    /// out at the current tick.
    pub(crate) fn is_refused(&self, signature: u64) -> bool {
        self.refusals[..self.refusal_len as usize]
            .iter()
            .any(|r| r.signature == signature && self.tick <= r.until_tick)
    }

    /// Records `signature` as refused for the current tick and the next
    /// `ttl` ticks. A `ttl` of 0 records nothing. An entry for the same
    /// signature is renewed in place; otherwise a full ring overwrites its
    /// oldest entry.
    pub(crate) fn refuse(&mut self, signature: u64, ttl: u16) {
        if ttl == 0 {
            return;
        }
        let until_tick = self.tick.saturating_add(ttl as u64);
        let len = self.refusal_len as usize;
        if let Some(entry) = self.refusals[..len]
            .iter_mut()
            .find(|r| r.signature == signature)
        {
            entry.until_tick = entry.until_tick.max(until_tick);
            return;
        }
        let slot = self.refusal_next as usize;
        self.refusals[slot] = Refusal {
            signature,
            until_tick,
        };
        self.refusal_next = ((slot + 1) % MAX_REFUSALS) as u8;
        if len < MAX_REFUSALS {
            self.refusal_len += 1;
        }
    }

    /// `true` if the remembered layers are the frame's layers: the same
    /// count and the same key at every index. `keys` is the validated
    /// [`StatefulOptions::layer_keys`] (empty: keys are the indices).
    pub(crate) fn keys_match(&self, keys: &[u64], count: usize) -> bool {
        self.last_advised.is_some()
            && self.layer_len as usize == count
            && self.identity_used == !keys.is_empty()
            && self
                .remembered()
                .iter()
                .enumerate()
                .all(|(index, l)| l.key == layer_key(keys, index))
    }

    /// The remembered layers in use.
    fn remembered(&self) -> &[RememberedLayer] {
        &self.layers[..self.layer_len as usize]
    }

    /// Appends a remembered layer; one past [`MAX_LAYERS`] is dropped (an
    /// advice never has more).
    fn push_layer(&mut self, layer: RememberedLayer) {
        let len = self.layer_len as usize;
        if len < MAX_LAYERS {
            self.layers[len] = layer;
            self.layer_len += 1;
        }
    }

    /// The run to try first (§3.2 step 1), or `None` if there is none or a
    /// failed commit dropped it.
    pub(crate) fn previous_run(&self) -> Option<(u8, u8)> {
        if self.drop_previous {
            None
        } else {
            self.compose_run
        }
    }

    /// `true` if the last advice put nothing in a run, so the previous
    /// "run" is the frame as it is.
    pub(crate) fn previous_was_direct(&self) -> bool {
        !self.drop_previous && self.last_advised.is_some() && self.compose_run.is_none()
    }

    /// Calls in a row on which a smaller run was legal.
    #[cfg_attr(not(test), allow(dead_code))] // read by the unit tests
    pub(crate) fn better_streak(&self) -> u16 {
        self.better_streak
    }

    /// Counts one more call on which a smaller run was legal; returns the
    /// new streak.
    pub(crate) fn bump_streak(&mut self) -> u16 {
        self.better_streak = self.better_streak.saturating_add(1);
        self.better_streak
    }

    /// Starts the streak over.
    pub(crate) fn reset_streak(&mut self) {
        self.better_streak = 0;
    }

    /// Stores `advice` as the last one returned, with its `signature`
    /// ([`advice_signature`]) and the frame's validated `keys`.
    pub(crate) fn remember(&mut self, advice: &Advice, keys: &[u64], signature: u64) {
        self.layer_len = 0;
        for (index, layer) in advice.layers().iter().enumerate() {
            let plane_index = match layer.placement {
                Placement::Plane(a) => Some(a.plane_index as u8),
                _ => None,
            };
            self.push_layer(RememberedLayer {
                key: layer_key(keys, index),
                plane_index,
            });
        }
        self.compose_run = advice.compose_run().map(|(l, h)| (l as u8, h as u8));
        self.last_advised = Some(signature);
        self.identity_used = !keys.is_empty();
        self.drop_previous = false;
    }
}

/// Validates the key array against the frame's layer count (Q2, taken by
/// the implementation, owner may revisit): empty means matching by index
/// (`Ok(false)`), exactly `count` keys means identity (`Ok(true)`), any
/// other length is an error.
pub(crate) fn check_keys(keys: &[u64], count: usize) -> Result<bool, StatefulError> {
    match keys.len() {
        0 => Ok(false),
        n if n == count => Ok(true),
        got => Err(StatefulError::KeyCount {
            expected: count,
            got,
        }),
    }
}

/// The key of frame layer `index`: the caller's, or the index itself.
fn layer_key(keys: &[u64], index: usize) -> u64 {
    keys.get(index).copied().unwrap_or(index as u64)
}

/// FNV-1a, 64 bit, folded over `bytes` starting from `hash`.
fn fnv1a(mut hash: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

fn fnv_rect(hash: u64, rect: &Rect) -> u64 {
    let hash = fnv1a(hash, &rect.x.to_le_bytes());
    let hash = fnv1a(hash, &rect.y.to_le_bytes());
    let hash = fnv1a(hash, &rect.width.to_le_bytes());
    fnv1a(hash, &rect.height.to_le_bytes())
}

/// Signature of a set of assignments plus a composed run.
///
/// Each assignment is hashed with FNV-1a over (key, plane index, zpos,
/// source, destination); the per-assignment hashes are sorted, so the order
/// the assignments come in does not matter, and folded with the run and
/// whether keys or indices identify the layers. The plane id is left out:
/// the plane index names the same plane within one epoch. Collisions are
/// possible; a colliding candidate is skipped until the refusal expires.
pub(crate) fn signature<'a>(
    assignments: impl Iterator<Item = (u64, &'a Assignment)>,
    compose_run: Option<(u8, u8)>,
    identity: bool,
) -> u64 {
    let mut hashes = [0u64; MAX_LAYERS + 1];
    let mut n = 0;
    for (key, a) in assignments {
        if n == hashes.len() {
            break;
        }
        let mut hash = fnv1a(FNV_OFFSET, &key.to_le_bytes());
        hash = fnv1a(hash, &(a.plane_index as u64).to_le_bytes());
        hash = fnv1a(hash, &a.zpos.to_le_bytes());
        hash = fnv_rect(hash, &a.source);
        hash = fnv_rect(hash, &a.destination);
        hashes[n] = hash;
        n += 1;
    }
    let hashes = &mut hashes[..n];
    hashes.sort_unstable();
    let mut hash = fnv1a(FNV_OFFSET, &[identity as u8]);
    for h in hashes.iter() {
        hash = fnv1a(hash, &h.to_le_bytes());
    }
    match compose_run {
        Some((low, high)) => fnv1a(hash, &[1, low, high]),
        None => fnv1a(hash, &[0]),
    }
}

/// Signature of a candidate plan as the caller's check sees it:
/// `compose_at` is the index in `plan.assignments()` of the composition
/// target (the check's second argument), `keys` the validated layer keys.
/// Equals [`advice_signature`] of the advice built from that plan.
pub(crate) fn plan_signature(
    plan: &Plan,
    compose_at: Option<usize>,
    keys: &[u64],
    compose_run: Option<(u8, u8)>,
) -> u64 {
    signature(
        plan.assignments().iter().enumerate().map(|(i, a)| {
            let key = if Some(i) == compose_at {
                COMPOSE_KEY
            } else {
                layer_key(keys, a.layer)
            };
            (key, a)
        }),
        compose_run,
        !keys.is_empty(),
    )
}

/// Signature of an advice: its plane assignments, its composition target
/// and its run.
pub(crate) fn advice_signature(advice: &Advice, keys: &[u64]) -> u64 {
    let planes = advice
        .layers()
        .iter()
        .enumerate()
        .filter_map(|(index, l)| match &l.placement {
            Placement::Plane(a) => Some((layer_key(keys, index), a)),
            _ => None,
        });
    let target = advice.compose().map(|a| (COMPOSE_KEY, a));
    signature(
        planes.chain(target),
        advice.compose_run().map(|(l, h)| (l as u8, h as u8)),
        !keys.is_empty(),
    )
}

/// Options of the stateful advisor.
///
/// The defaults are **taken by the implementation, owner may revisit
/// (Q3)**: [`AdviseOptions::default`], no keys (matching by index), and
/// `hold_frames` and `refusal_ttl_frames` of 0. With both at 0 the advice
/// is exactly the stateless [`advise`](crate::advise::advise) for the same
/// inputs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatefulOptions<'a> {
    /// Bounds and composition target, as for the stateless advisor.
    pub advise: AdviseOptions,
    /// One key per layer of the frame, in frame order, or empty for
    /// matching by index. Any other length is [`StatefulError::KeyCount`].
    pub layer_keys: &'a [u64],
    /// Calls in a row a run with fewer composed layers must be legal
    /// before the advice switches to it. 0 switches at once; an illegal
    /// previous run is always left at once.
    pub hold_frames: u16,
    /// Calls a refused candidate is skipped for. 0 remembers nothing.
    pub refusal_ttl_frames: u16,
}

/// What became of the last advice, reported by [`report_outcome`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The caller committed a frame built from the advice. Changes nothing.
    Committed,
    /// The real commit failed: the advice is refused for the time to live,
    /// the streak starts over and the next call does not try the previous
    /// run first.
    CommitFailed,
}

/// Errors of the stateful calls.
///
/// A separate type, not new [`AdviceError`] variants, so that code matching
/// on [`AdviceError`] stays exhaustive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatefulError {
    /// An error of the stateless advisor underneath.
    Advise(AdviceError),
    /// [`StatefulOptions::layer_keys`] is neither empty nor one key per
    /// layer (Q2, taken by the implementation, owner may revisit).
    KeyCount {
        /// Number of layers in the frame.
        expected: usize,
        /// Number of keys given.
        got: usize,
    },
    /// [`report_outcome`] with no advice in the memory.
    NoPriorAdvice,
    /// The memory belongs to another output.
    WrongOutput {
        /// Output the memory belongs to.
        memory: OutputId,
        /// Output of the call.
        given: OutputId,
    },
}

impl From<AdviceError> for StatefulError {
    fn from(error: AdviceError) -> Self {
        Self::Advise(error)
    }
}

/// The stateful advice: the [`Advice`] plus what the memory did to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatefulAdvice {
    advice: Advice,
    from_memory_skips: u32,
    identity_used: bool,
    held: bool,
}

impl StatefulAdvice {
    /// Wraps an advice built by the candidate loop.
    pub(crate) fn new(
        advice: Advice,
        from_memory_skips: u32,
        identity_used: bool,
        held: bool,
    ) -> Self {
        Self {
            advice,
            from_memory_skips,
            identity_used,
            held,
        }
    }
}

impl StatefulAdvice {
    /// The advice itself, read as the stateless one.
    pub fn advice(&self) -> &Advice {
        &self.advice
    }

    /// The advice, without the stateful readings.
    pub fn into_advice(self) -> Advice {
        self.advice
    }

    /// Candidates skipped without calling the caller's check because the
    /// memory held a refusal of them (Q5: their layers read
    /// [`Blocker::Backend`](crate::advise::Blocker::Backend)).
    pub fn from_memory_skips(&self) -> u32 {
        self.from_memory_skips
    }

    /// `true` if layers were matched by the caller's keys, `false` if by
    /// index.
    pub fn identity_used(&self) -> bool {
        self.identity_used
    }

    /// `true` if the previous run was kept although a run with fewer
    /// composed layers was legal (§3.2 step 3, before `hold_frames`).
    pub fn held(&self) -> bool {
        self.held
    }
}

/// Reports what became of the last advice for `output`.
///
/// [`Outcome::CommitFailed`] records the last advice in the refusal ring
/// for `refusal_ttl_frames` calls (0 records nothing; pass the same value
/// as [`StatefulOptions::refusal_ttl_frames`]), starts the streak over and
/// makes the next call drop the previous run (§3.2 step 2).
/// [`Outcome::Committed`] changes nothing.
///
/// With no advice in the memory, or for another output than the memory's,
/// returns an error and changes nothing.
pub fn report_outcome(
    memory: &mut AdviseMemory,
    output: OutputId,
    outcome: Outcome,
    refusal_ttl_frames: u16,
) -> Result<(), StatefulError> {
    let bound = memory.output.ok_or(StatefulError::NoPriorAdvice)?;
    if bound != output {
        return Err(StatefulError::WrongOutput {
            memory: bound,
            given: output,
        });
    }
    let last = memory.last_advised.ok_or(StatefulError::NoPriorAdvice)?;
    if outcome == Outcome::CommitFailed {
        memory.refuse(last, refusal_ttl_frames);
        memory.better_streak = 0;
        memory.drop_previous = true;
    }
    Ok(())
}

/// Forgets everything, the output binding included.
pub fn reset(memory: &mut AdviseMemory) {
    *memory = AdviseMemory::new();
}

/// The memory as hooks of the shared candidate loop: skips plans it holds
/// as refused and records the plans the caller's check refuses.
struct MemoryHooks<'m, 'k> {
    memory: &'m mut AdviseMemory,
    keys: &'k [u64],
    ttl: u16,
    skips: u32,
}

/// A run as the signature stores it.
fn run_u8(run: Option<(usize, usize)>) -> Option<(u8, u8)> {
    run.map(|(low, high)| (low as u8, high as u8))
}

impl CandidateHooks for MemoryHooks<'_, '_> {
    fn skip(
        &mut self,
        run: Option<(usize, usize)>,
        plan: &Plan,
        compose_at: Option<usize>,
    ) -> bool {
        if self.memory.refusal_len == 0 {
            return false;
        }
        let signature = plan_signature(plan, compose_at, self.keys, run_u8(run));
        let skip = self.memory.is_refused(signature);
        if skip {
            self.skips = self.skips.saturating_add(1);
        }
        skip
    }

    fn refused(&mut self, run: Option<(usize, usize)>, plan: &Plan, compose_at: Option<usize>) {
        if self.ttl == 0 {
            return;
        }
        let signature = plan_signature(plan, compose_at, self.keys, run_u8(run));
        self.memory.refuse(signature, self.ttl);
    }
}

/// Number of layers a run composes.
fn run_len(run: Option<(usize, usize)>) -> usize {
    run.map_or(0, |(low, high)| high - low + 1)
}

/// Which run to skip in [`stateless_order`].
#[derive(Clone, Copy)]
struct Filter {
    /// Only runs composing fewer layers than this.
    shorter_than: usize,
    /// A run already tried in this call.
    tried: Option<Option<(usize, usize)>>,
}

/// The stateless order of [`Prepared::search`] on a search already under
/// way, restricted by `filter`. Stops at the first accepted candidate or
/// when the budget runs out.
fn stateless_order<L: BufferLookup>(
    prepared: &Prepared<'_, '_, L>,
    state: &mut SearchState,
    plan: &mut Plan,
    accept: &mut impl FnMut(&Plan, Option<usize>) -> Verdict,
    hooks: &mut MemoryHooks<'_, '_>,
    filter: Filter,
) -> Result<(), AdviceError> {
    let n = prepared.len();
    let longest = if prepared.can_compose() { n } else { 0 };
    for length in 0..longest.saturating_add(1).min(filter.shorter_than) {
        let starts = if length == 0 { 1 } else { n - length + 1 };
        for low in 0..starts {
            let run = (length > 0).then(|| (low, low + length - 1));
            if !prepared.covers(run) || filter.tried == Some(run) {
                continue;
            }
            if prepared.try_candidate(state, run, plan, accept, hooks)? == Step::Stop {
                return Ok(());
            }
        }
    }
    Ok(())
}

/// The remembered run as a candidate of this frame, if §3.2 step 1 applies
/// (see the module docs for the conditions).
fn previous_candidate<L: BufferLookup>(
    memory: &AdviseMemory,
    prepared: &Prepared<'_, '_, L>,
    keys: &[u64],
    count: usize,
) -> Option<Option<(usize, usize)>> {
    if !memory.keys_match(keys, count) {
        return None;
    }
    let run = if memory.previous_was_direct() {
        None
    } else {
        let (low, high) = memory.previous_run()?;
        Some((low as usize, high as usize))
    };
    if let Some((low, high)) = run {
        if !prepared.can_compose() || low > high || high >= prepared.len() {
            return None;
        }
        let order = prepared.order();
        if order[low..=high]
            .iter()
            .any(|&index| memory.layers[index].plane_index.is_some())
        {
            return None;
        }
    }
    prepared.covers(run).then_some(run)
}

/// [`advise`](crate::advise::advise) with the memory of earlier calls for
/// the same output: the previous run first, an illegal one left at once, a
/// smaller one taken only after `hold_frames` calls, refused candidates
/// skipped until their time to live runs out (see the module docs).
///
/// `frame`, `caps`, `buffers` and `accept` are as for the stateless call;
/// `options.advise` holds its bounds and composition target. `epoch` is a
/// number the caller changes when the memory no longer applies, such as the
/// engine generation or a capability version: a different one than the
/// memory's clears the memory first. Each call that passes the input checks
/// counts one tick of the memory.
///
/// With `hold_frames == 0` and `refusal_ttl_frames == 0` (and no refusal in
/// the memory) the [`Advice`] equals the stateless one for the same inputs.
///
/// # Errors
///
/// * [`StatefulError::KeyCount`] if `options.layer_keys` is neither empty
///   nor one key per layer; the memory is unchanged.
/// * [`StatefulError::Advise`] with the input errors of the stateless call;
///   the memory is unchanged.
/// * [`StatefulError::WrongOutput`] if the memory belongs to another output;
///   the memory is unchanged.
/// * [`StatefulError::Advise`] with the search errors of the stateless call
///   ([`AdviceError::LimitExceeded`], [`AdviceError::NoComposePlane`],
///   [`AdviceError::Aborted`]); the call is counted, refusals recorded
///   during it stay, the remembered advice does not change.
pub fn advise_with_memory<L: BufferLookup>(
    memory: &mut AdviseMemory,
    frame: &Frame<'_>,
    caps: &Capabilities,
    buffers: &L,
    options: &StatefulOptions<'_>,
    epoch: u32,
    mut accept: impl FnMut(&Plan, Option<usize>) -> Verdict,
) -> Result<StatefulAdvice, StatefulError> {
    let count = frame.layers.len();
    let keys = options.layer_keys;
    let identity_used = check_keys(keys, count)?;
    let prepared = Prepared::new(frame, caps, buffers, &options.advise)?;
    memory.begin(frame.output, epoch)?;

    let previous = if options.hold_frames > 0 {
        previous_candidate(memory, &prepared, keys, count)
    } else {
        None
    };
    let mut hooks = MemoryHooks {
        memory,
        keys,
        ttl: options.refusal_ttl_frames,
        skips: 0,
    };
    let mut plan = Plan::EMPTY;
    let mut smaller_plan = Plan::EMPTY;
    let mut use_smaller = false;
    let mut held = false;

    let state = match previous {
        // No hysteresis: exactly the stateless search.
        None => {
            hooks.memory.reset_streak();
            prepared.search(&mut plan, &mut accept, &mut hooks)?
        }
        Some(previous) => {
            let mut state = SearchState::new();
            prepared.try_candidate(&mut state, previous, &mut plan, &mut accept, &mut hooks)?;
            if state.found.is_some() {
                // Legal: look only for a run that composes fewer layers.
                state.found = None;
                let filter = Filter {
                    shorter_than: run_len(previous),
                    tried: None,
                };
                stateless_order(
                    &prepared,
                    &mut state,
                    &mut smaller_plan,
                    &mut accept,
                    &mut hooks,
                    filter,
                )?;
                if state.found.is_some() {
                    if hooks.memory.bump_streak() >= options.hold_frames {
                        hooks.memory.reset_streak();
                        use_smaller = true;
                    } else {
                        state.found = Some(previous);
                        held = true;
                    }
                } else {
                    // Same size or larger only (or the budget ran out
                    // before a smaller one was found): keep the run.
                    if !state.out_of_budget {
                        hooks.memory.reset_streak();
                    }
                    state.found = Some(previous);
                }
            } else {
                // Demote at once.
                hooks.memory.reset_streak();
                if !state.out_of_budget {
                    let filter = Filter {
                        shorter_than: usize::MAX,
                        tried: Some(previous),
                    };
                    stateless_order(
                        &prepared,
                        &mut state,
                        &mut plan,
                        &mut accept,
                        &mut hooks,
                        filter,
                    )?;
                }
            }
            state
        }
    };

    let skips = hooks.skips;
    let advice = prepared.build(&state, if use_smaller { &smaller_plan } else { &plan })?;
    let signature = advice_signature(&advice, keys);
    memory.remember(&advice, keys, signature);
    Ok(StatefulAdvice::new(advice, skips, identity_used, held))
}

#[cfg(test)]
mod tests {
    use super::*;

    const OUT: OutputId = OutputId(0);
    const OTHER: OutputId = OutputId(1);

    fn assignment(layer: usize, plane_index: usize, x: i32) -> Assignment {
        Assignment {
            layer,
            plane: crate::types::PlaneId(plane_index as u32),
            plane_index,
            zpos: plane_index as i32,
            source: Rect::new(0, 0, 64, 64),
            destination: Rect::new(x, 0, 64, 64),
        }
    }

    /// A memory that holds one advice with signature `sig`.
    fn with_advice(sig: u64) -> AdviseMemory {
        let mut m = AdviseMemory::new();
        m.begin(OUT, 7).unwrap();
        m.last_advised = Some(sig);
        m.compose_run = Some((0, 1));
        m.better_streak = 3;
        m
    }

    #[test]
    fn new_is_empty_and_default() {
        const M: AdviseMemory = AdviseMemory::new();
        assert_eq!(M, AdviseMemory::default());
        assert_eq!(M.output(), None);
        assert_eq!(M.tick(), 0);
        assert!(!M.has_advice());
        assert_eq!(M.refusal_count(), 0);
        assert_eq!(M.previous_run(), None);
    }

    #[test]
    fn ring_overflow_overwrites_the_oldest() {
        let mut m = AdviseMemory::new();
        m.begin(OUT, 0).unwrap();
        for sig in 0..(3 * MAX_REFUSALS as u64) {
            m.refuse(sig, 5);
            assert!(m.refusal_count() <= MAX_REFUSALS);
            assert!(m.is_refused(sig));
        }
        assert_eq!(m.refusal_count(), MAX_REFUSALS);
        let total = 3 * MAX_REFUSALS as u64;
        for sig in 0..total - MAX_REFUSALS as u64 {
            assert!(!m.is_refused(sig), "{sig} should be overwritten");
        }
        for sig in total - MAX_REFUSALS as u64..total {
            assert!(m.is_refused(sig), "{sig} should be kept");
        }
        // One more evicts exactly the oldest kept entry.
        m.refuse(1000, 5);
        assert!(!m.is_refused(total - MAX_REFUSALS as u64));
        assert!(m.is_refused(total - MAX_REFUSALS as u64 + 1));
        assert!(m.is_refused(1000));
    }

    #[test]
    fn refusing_again_renews_in_place() {
        let mut m = AdviseMemory::new();
        m.begin(OUT, 0).unwrap();
        m.refuse(42, 1);
        m.refuse(42, 3);
        assert_eq!(m.refusal_count(), 1);
        for _ in 0..3 {
            m.begin(OUT, 0).unwrap();
            assert!(m.is_refused(42));
        }
        m.begin(OUT, 0).unwrap();
        assert!(!m.is_refused(42));
    }

    #[test]
    fn ttl_expires() {
        let mut m = AdviseMemory::new();
        m.begin(OUT, 0).unwrap();
        m.refuse(9, 2);
        // Refused on this call and on the next two.
        assert!(m.is_refused(9));
        m.begin(OUT, 0).unwrap();
        assert!(m.is_refused(9));
        m.begin(OUT, 0).unwrap();
        assert!(m.is_refused(9));
        m.begin(OUT, 0).unwrap();
        assert!(!m.is_refused(9));
        assert!(!m.is_refused(10));
    }

    #[test]
    fn ttl_zero_records_nothing() {
        let mut m = AdviseMemory::new();
        m.begin(OUT, 0).unwrap();
        m.refuse(9, 0);
        assert_eq!(m.refusal_count(), 0);
        assert!(!m.is_refused(9));
    }

    #[test]
    fn tick_saturates() {
        let mut m = AdviseMemory::new();
        m.begin(OUT, 0).unwrap();
        m.tick = u64::MAX - 1;
        m.refuse(1, u16::MAX);
        m.begin(OUT, 0).unwrap();
        m.begin(OUT, 0).unwrap();
        assert_eq!(m.tick(), u64::MAX);
        assert!(m.is_refused(1));
    }

    #[test]
    fn epoch_change_clears_memory() {
        let mut m = with_advice(5);
        m.refuse(5, 10);
        assert!(!m.begin(OUT, 7).unwrap());
        assert!(m.is_refused(5));
        assert!(m.begin(OUT, 8).unwrap());
        assert_eq!(m.output(), Some(OUT));
        assert_eq!(m.tick(), 1);
        assert!(!m.has_advice());
        assert_eq!(m.refusal_count(), 0);
        assert!(!m.is_refused(5));
        assert_eq!(m.previous_run(), None);
        assert_eq!(m.better_streak(), 0);
        // The new epoch sticks.
        assert!(!m.begin(OUT, 8).unwrap());
    }

    #[test]
    fn other_output_is_refused_and_changes_nothing() {
        let mut m = with_advice(5);
        let before = m;
        assert_eq!(
            m.begin(OTHER, 7),
            Err(StatefulError::WrongOutput {
                memory: OUT,
                given: OTHER
            })
        );
        assert_eq!(m, before);
    }

    #[test]
    fn report_outcome_errors_change_nothing() {
        let mut m = AdviseMemory::new();
        assert_eq!(
            report_outcome(&mut m, OUT, Outcome::CommitFailed, 4),
            Err(StatefulError::NoPriorAdvice)
        );
        assert_eq!(m, AdviseMemory::new());

        // Bound but no advice yet.
        m.begin(OUT, 0).unwrap();
        let before = m;
        assert_eq!(
            report_outcome(&mut m, OUT, Outcome::Committed, 4),
            Err(StatefulError::NoPriorAdvice)
        );
        assert_eq!(m, before);

        let mut m = with_advice(5);
        let before = m;
        assert_eq!(
            report_outcome(&mut m, OTHER, Outcome::CommitFailed, 4),
            Err(StatefulError::WrongOutput {
                memory: OUT,
                given: OTHER
            })
        );
        assert_eq!(m, before);
    }

    #[test]
    fn committed_changes_nothing() {
        let mut m = with_advice(5);
        let before = m;
        report_outcome(&mut m, OUT, Outcome::Committed, 4).unwrap();
        assert_eq!(m, before);
    }

    #[test]
    fn commit_failed_refuses_and_drops_previous() {
        let mut m = with_advice(5);
        assert_eq!(m.previous_run(), Some((0, 1)));
        report_outcome(&mut m, OUT, Outcome::CommitFailed, 2).unwrap();
        assert!(m.is_refused(5));
        assert_eq!(m.better_streak(), 0);
        assert_eq!(m.previous_run(), None);
        assert!(!m.previous_was_direct());
        // Skipped on the next two calls, then retried.
        m.begin(OUT, 7).unwrap();
        assert!(m.is_refused(5));
        m.begin(OUT, 7).unwrap();
        assert!(m.is_refused(5));
        m.begin(OUT, 7).unwrap();
        assert!(!m.is_refused(5));
    }

    #[test]
    fn commit_failed_with_ttl_zero_still_drops_previous() {
        let mut m = with_advice(5);
        report_outcome(&mut m, OUT, Outcome::CommitFailed, 0).unwrap();
        assert_eq!(m.refusal_count(), 0);
        assert_eq!(m.better_streak(), 0);
        assert_eq!(m.previous_run(), None);
    }

    #[test]
    fn reset_forgets_everything() {
        let mut m = with_advice(5);
        m.refuse(5, 3);
        reset(&mut m);
        assert_eq!(m, AdviseMemory::new());
        // Unbound again: another output may use it.
        m.begin(OTHER, 1).unwrap();
        assert_eq!(m.output(), Some(OTHER));
    }

    #[test]
    fn streak_counts_and_resets() {
        let mut m = AdviseMemory::new();
        assert_eq!(m.bump_streak(), 1);
        assert_eq!(m.bump_streak(), 2);
        m.reset_streak();
        assert_eq!(m.better_streak(), 0);
        m.better_streak = u16::MAX;
        assert_eq!(m.bump_streak(), u16::MAX);
    }

    #[test]
    fn key_count_rule() {
        assert_eq!(check_keys(&[], 3), Ok(false));
        assert_eq!(check_keys(&[1, 2, 3], 3), Ok(true));
        assert_eq!(
            check_keys(&[1, 2], 3),
            Err(StatefulError::KeyCount {
                expected: 3,
                got: 2
            })
        );
        assert_eq!(check_keys(&[], 0), Ok(false));
    }

    #[test]
    fn keys_match_compares_remembered_keys() {
        let mut m = AdviseMemory::new();
        // No advice: nothing matches.
        assert!(!m.keys_match(&[], 0));
        m.last_advised = Some(1);
        m.identity_used = true;
        for key in [10, 20, 30] {
            m.push_layer(RememberedLayer {
                key,
                plane_index: None,
            });
        }
        assert!(m.keys_match(&[10, 20, 30], 3));
        assert!(!m.keys_match(&[10, 30, 20], 3));
        assert!(!m.keys_match(&[10, 20], 2));
        assert!(!m.keys_match(&[], 3));

        // Index matching.
        m.identity_used = false;
        m.layer_len = 0;
        for key in 0..3 {
            m.push_layer(RememberedLayer {
                key,
                plane_index: None,
            });
        }
        assert!(m.keys_match(&[], 3));
        assert!(!m.keys_match(&[], 4));
        assert!(!m.keys_match(&[0, 1, 2], 3));
    }

    #[test]
    fn signature_is_order_free_and_sensitive() {
        let a = assignment(0, 0, 0);
        let b = assignment(1, 1, 64);
        let ab = signature([(10, &a), (20, &b)].into_iter(), None, true);
        let ba = signature([(20, &b), (10, &a)].into_iter(), None, true);
        assert_eq!(ab, ba);

        // Key, plane, zpos, geometry, run and identity all count.
        assert_ne!(ab, signature([(11, &a), (20, &b)].into_iter(), None, true));
        let moved = assignment(1, 1, 65);
        assert_ne!(
            ab,
            signature([(10, &a), (20, &moved)].into_iter(), None, true)
        );
        let other_plane = assignment(1, 2, 64);
        assert_ne!(
            ab,
            signature([(10, &a), (20, &other_plane)].into_iter(), None, true)
        );
        let mut other_z = b;
        other_z.zpos = 9;
        assert_ne!(
            ab,
            signature([(10, &a), (20, &other_z)].into_iter(), None, true)
        );
        let mut other_src = b;
        other_src.source = Rect::new(1, 0, 64, 64);
        assert_ne!(
            ab,
            signature([(10, &a), (20, &other_src)].into_iter(), None, true)
        );
        assert_ne!(
            ab,
            signature([(10, &a), (20, &b)].into_iter(), Some((0, 0)), true)
        );
        assert_ne!(
            signature([(10, &a)].into_iter(), Some((0, 1)), true),
            signature([(10, &a)].into_iter(), Some((1, 2)), true)
        );
        assert_ne!(ab, signature([(10, &a), (20, &b)].into_iter(), None, false));
        // Deterministic.
        assert_eq!(ab, signature([(10, &a), (20, &b)].into_iter(), None, true));
        // More than MAX_LAYERS + 1 assignments does not panic.
        let many = [a; MAX_LAYERS + 4];
        let _ = signature(many.iter().map(|x| (0, x)), None, false);
    }

    #[test]
    fn empty_plan_signature_matches_empty_set() {
        assert_eq!(
            plan_signature(&Plan::EMPTY, None, &[], None),
            signature(core::iter::empty(), None, false)
        );
    }

    #[test]
    fn stateful_options_default_is_the_stateless_setting() {
        let o = StatefulOptions::default();
        assert_eq!(o.advise, AdviseOptions::default());
        assert!(o.layer_keys.is_empty());
        assert_eq!(o.hold_frames, 0);
        assert_eq!(o.refusal_ttl_frames, 0);
    }

    #[test]
    fn advice_error_converts() {
        assert_eq!(
            StatefulError::from(AdviceError::Aborted),
            StatefulError::Advise(AdviceError::Aborted)
        );
    }

    // ------------------------------------------------ advise_with_memory

    use crate::advise::{advise, ComposeTarget};
    use crate::caps::{FormatModifier, OutputCaps, PlaneCaps, PlaneKind, Zpos};
    use crate::types::{
        BlendMode, BufferId, BufferInfo, Layer, Modifier, PixelFormat, PlaneId, Size, Transform,
    };

    const W: u32 = 64;

    struct Buffers;
    impl BufferLookup for Buffers {
        fn buffer_info(&self, _: BufferId) -> Option<BufferInfo> {
            Some(BufferInfo {
                size: Size::new(W, W),
                format: PixelFormat::XRGB8888,
                modifier: Modifier::LINEAR,
            })
        }
    }

    /// One output, a full-output primary plane and `overlays` overlays.
    fn caps(overlays: u32) -> Capabilities {
        let mut caps = Capabilities::default();
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: Size::new(W, W),
                refresh_mhz: 60_000,
            })
            .unwrap();
        for i in 0..=overlays {
            let mut plane = PlaneCaps {
                id: PlaneId(i + 1),
                kind: if i == 0 {
                    PlaneKind::Primary
                } else {
                    PlaneKind::Overlay
                },
                outputs: 1,
                blend_modes: BlendMode::Opaque.mask(),
                transforms: Transform::Normal.mask(),
                zpos: Zpos::Fixed(i as i32),
                full_output_only: i == 0,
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

    /// A full-output background plus `small` 16x16 layers at `x`.
    fn layers(small: usize, x: i32) -> [Layer; 4] {
        let full = Rect::new(0, 0, W, W);
        let mut out = [Layer::new(BufferId(1), full, full, 0); 4];
        for (i, l) in out.iter_mut().enumerate().skip(1).take(small) {
            *l = Layer::new(
                BufferId(i as u32 + 1),
                Rect::new(0, 0, 16, 16),
                Rect::new(x + 16 * i as i32, 0, 16, 16),
                i as i32,
            );
        }
        out
    }

    fn options(hold: u16, ttl: u16) -> StatefulOptions<'static> {
        StatefulOptions {
            advise: AdviseOptions {
                compose: Some(ComposeTarget {
                    format: PixelFormat::XRGB8888,
                    modifier: Modifier::LINEAR,
                    blend: BlendMode::Opaque,
                }),
                ..AdviseOptions::default()
            },
            hold_frames: hold,
            refusal_ttl_frames: ttl,
            ..StatefulOptions::default()
        }
    }

    fn accept_all(_: &Plan, _: Option<usize>) -> Verdict {
        Verdict::Accept
    }

    /// Accepts only the composition target alone: forces the whole run.
    fn target_only(p: &Plan, _: Option<usize>) -> Verdict {
        if p.assignments().len() == 1 {
            Verdict::Accept
        } else {
            Verdict::TryNext
        }
    }

    #[test]
    fn zero_settings_equal_the_stateless_advice() {
        let accepts: [fn(&Plan, Option<usize>) -> Verdict; 3] =
            [accept_all, target_only, |_, at| {
                if at.is_some() {
                    Verdict::Accept
                } else {
                    Verdict::TryNext
                }
            }];
        for compose in [true, false] {
            let mut opts = options(0, 0);
            if !compose {
                opts.advise.compose = None;
            }
            let mut kept = AdviseMemory::new();
            for overlays in 0..3 {
                let caps = caps(overlays);
                for small in 0..4 {
                    for (x, accept) in [0, 8, 48].into_iter().zip(accepts.iter().cycle()) {
                        let all = layers(small, x);
                        let frame = Frame {
                            output: OUT,
                            layers: &all[..=small],
                        };
                        let expected = advise(&frame, &caps, &Buffers, &opts.advise, accept);
                        let mut fresh = AdviseMemory::new();
                        let got = advise_with_memory(
                            &mut fresh, &frame, &caps, &Buffers, &opts, 0, accept,
                        );
                        assert_eq!(
                            got.map(StatefulAdvice::into_advice),
                            expected.map_err(StatefulError::from)
                        );
                        // The same on a memory that has seen other frames.
                        let got = advise_with_memory(
                            &mut kept, &frame, &caps, &Buffers, &opts, 0, accept,
                        );
                        assert_eq!(
                            got.map(StatefulAdvice::into_advice),
                            expected.map_err(StatefulError::from)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn advice_signature_equals_accepted_plan_signature() {
        let caps = caps(1);
        let opts = options(0, 0);
        for small in 0..3 {
            let all = layers(small, 0);
            let frame = Frame {
                output: OUT,
                layers: &all[..=small],
            };
            let keys = [11, 22, 33];
            let keys = &keys[..=small];
            let mut accepted = None;
            let advice = advise(&frame, &caps, &Buffers, &opts.advise, |p, at| {
                accepted = Some((*p, at));
                Verdict::Accept
            })
            .unwrap();
            let (p, at) = accepted.unwrap();
            let run = advice.compose_run().map(|(l, h)| (l as u8, h as u8));
            assert_eq!(
                plan_signature(&p, at, keys, run),
                advice_signature(&advice, keys)
            );
            assert_eq!(
                plan_signature(&p, at, &[], run),
                advice_signature(&advice, &[])
            );
        }
    }

    #[test]
    fn smaller_run_is_taken_after_hold_frames() {
        let caps = caps(1);
        let all = layers(1, 0);
        let frame = Frame {
            output: OUT,
            layers: &all[..2],
        };
        let keys = [7, 9];
        let opts = StatefulOptions {
            layer_keys: &keys,
            ..options(3, 0)
        };
        let mut m = AdviseMemory::new();
        let first =
            advise_with_memory(&mut m, &frame, &caps, &Buffers, &opts, 0, target_only).unwrap();
        assert_eq!(first.advice().compose_run(), Some((0, 1)));
        assert!(first.identity_used());
        assert!(!first.held());

        // Now the frame as it is is legal: held twice, taken on the third.
        for _ in 0..2 {
            let a =
                advise_with_memory(&mut m, &frame, &caps, &Buffers, &opts, 0, accept_all).unwrap();
            assert_eq!(a.advice().compose_run(), Some((0, 1)));
            assert!(a.held());
        }
        let a = advise_with_memory(&mut m, &frame, &caps, &Buffers, &opts, 0, accept_all).unwrap();
        assert!(!a.held());
        assert!(a.advice().is_direct());
        let stateless = advise(&frame, &caps, &Buffers, &opts.advise, accept_all).unwrap();
        assert_eq!(a.advice().layers(), stateless.layers());
        assert_eq!(m.better_streak(), 0);

        // Direct is now the previous advice and stays.
        let a = advise_with_memory(&mut m, &frame, &caps, &Buffers, &opts, 0, accept_all).unwrap();
        assert!(a.advice().is_direct());
        assert_eq!(a.advice().candidates(), 1);
    }

    #[test]
    fn same_size_run_is_kept() {
        // Three layers, one overlay: one layer has to be composed with a
        // neighbour. The stateless tie-break is the lowest run.
        let caps = caps(1);
        let all = layers(2, 0);
        let frame = Frame {
            output: OUT,
            layers: &all[..3],
        };
        let opts = options(1, 0);
        let mut m = AdviseMemory::new();
        // Refuse the lowest run (0, 1) on the first call: the plan with the
        // target on the primary plane and layer 2 on the overlay.
        let a = advise_with_memory(&mut m, &frame, &caps, &Buffers, &opts, 0, |p, at| {
            if at.is_some() && p.assignments().iter().any(|a| a.layer == 2) {
                Verdict::TryNext
            } else {
                Verdict::Accept
            }
        })
        .unwrap();
        assert_eq!(a.advice().compose_run(), Some((1, 2)));
        let stateless = advise(&frame, &caps, &Buffers, &opts.advise, accept_all).unwrap();
        assert_eq!(stateless.compose_run(), Some((0, 1)));
        // Both runs are legal now; the stateless advice would flip to the
        // lower one, the stateful one keeps its run.
        let a = advise_with_memory(&mut m, &frame, &caps, &Buffers, &opts, 0, accept_all).unwrap();
        assert_eq!(a.advice().compose_run(), Some((1, 2)));
        assert!(!a.held());
    }

    #[test]
    fn illegal_previous_run_is_left_at_once() {
        let caps = caps(1);
        let all = layers(1, 0);
        let frame = Frame {
            output: OUT,
            layers: &all[..2],
        };
        let opts = options(50, 0);
        let mut m = AdviseMemory::new();
        let first =
            advise_with_memory(&mut m, &frame, &caps, &Buffers, &opts, 0, target_only).unwrap();
        assert_eq!(first.advice().compose_run(), Some((0, 1)));
        // The target alone is now refused.
        let refuse_target = |p: &Plan, _: Option<usize>| {
            if p.assignments().len() == 1 {
                Verdict::TryNext
            } else {
                Verdict::Accept
            }
        };
        let a =
            advise_with_memory(&mut m, &frame, &caps, &Buffers, &opts, 0, refuse_target).unwrap();
        assert!(!a.held());
        let stateless = advise(&frame, &caps, &Buffers, &opts.advise, refuse_target).unwrap();
        assert_eq!(a.advice().layers(), stateless.layers());
        assert_eq!(a.advice().compose_run(), stateless.compose_run());
        // The previous run plus the stateless order without it.
        assert_eq!(a.advice().candidates(), stateless.candidates() + 1);
    }

    #[test]
    fn refused_candidate_is_skipped_until_ttl_or_change() {
        let caps = caps(1);
        let opts = options(0, 2);
        let mut m = AdviseMemory::new();
        let all = layers(1, 0);
        let frame = Frame {
            output: OUT,
            layers: &all[..2],
        };
        // Call 1: the frame as it is is refused and recorded.
        let a = advise_with_memory(&mut m, &frame, &caps, &Buffers, &opts, 0, |_, at| {
            if at.is_none() {
                Verdict::TryNext
            } else {
                Verdict::Accept
            }
        })
        .unwrap();
        assert!(!a.advice().is_direct());
        assert_eq!(m.refusal_count(), 1);
        // Calls 2 and 3: skipped without calling the check.
        for _ in 0..2 {
            let mut checks = 0;
            let a = advise_with_memory(&mut m, &frame, &caps, &Buffers, &opts, 0, |_, at| {
                assert!(at.is_some(), "a refused plan reached the check");
                checks += 1;
                Verdict::Accept
            })
            .unwrap();
            assert_eq!(a.from_memory_skips(), 1);
            assert_eq!(a.advice().backend_checks(), checks);
            assert!(!a.advice().is_direct());
            assert!(a
                .advice()
                .layers()
                .iter()
                .any(|l| l.blocker == crate::advise::Blocker::Backend));
        }
        // A changed frame is a new signature: tried at once.
        let moved = layers(1, 4);
        let other = Frame {
            output: OUT,
            layers: &moved[..2],
        };
        let a = advise_with_memory(&mut m, &other, &caps, &Buffers, &opts, 0, accept_all).unwrap();
        assert!(a.advice().is_direct());
        // Call 5: the time to live of the first refusal ran out.
        let a = advise_with_memory(&mut m, &frame, &caps, &Buffers, &opts, 0, accept_all).unwrap();
        assert_eq!(a.from_memory_skips(), 0);
        assert!(a.advice().is_direct());
    }

    #[test]
    fn errors_leave_memory_unchanged_and_epoch_clears() {
        let caps = caps(1);
        let all = layers(1, 0);
        let frame = Frame {
            output: OUT,
            layers: &all[..2],
        };
        let mut m = AdviseMemory::new();
        advise_with_memory(
            &mut m,
            &frame,
            &caps,
            &Buffers,
            &options(1, 4),
            3,
            |_, at| {
                if at.is_none() {
                    Verdict::TryNext
                } else {
                    Verdict::Accept
                }
            },
        )
        .unwrap();
        let before = m;
        let bad_keys = StatefulOptions {
            layer_keys: &[1],
            ..options(1, 4)
        };
        assert_eq!(
            advise_with_memory(&mut m, &frame, &caps, &Buffers, &bad_keys, 3, accept_all),
            Err(StatefulError::KeyCount {
                expected: 2,
                got: 1
            })
        );
        assert_eq!(m, before);
        let elsewhere = Frame {
            output: OTHER,
            layers: &all[..2],
        };
        assert_eq!(
            advise_with_memory(
                &mut m,
                &elsewhere,
                &caps,
                &Buffers,
                &options(1, 4),
                3,
                accept_all
            ),
            Err(StatefulError::Advise(AdviceError::UnknownOutput(OTHER)))
        );
        assert_eq!(m, before);

        // A new epoch forgets the refusal and the run.
        let a = advise_with_memory(
            &mut m,
            &frame,
            &caps,
            &Buffers,
            &options(1, 4),
            4,
            accept_all,
        )
        .unwrap();
        assert_eq!(a.from_memory_skips(), 0);
        assert!(a.advice().is_direct());
        assert_eq!(m.tick(), 1);
    }

    #[test]
    fn memory_size_is_bounded() {
        // Host figure, not a board measurement. 16 remembered layers of
        // 16 bytes, 8 refusals of 16 bytes and a few dozen bytes more.
        let size = core::mem::size_of::<AdviseMemory>();
        assert!(size <= 512, "AdviseMemory is {size} bytes");
        assert!(size >= 16 * MAX_LAYERS + 16 * MAX_REFUSALS);
    }
}
