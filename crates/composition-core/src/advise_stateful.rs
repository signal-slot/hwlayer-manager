//! Caller-owned memory for a stateful form of [`advise`](crate::advise::advise).
//!
//! `docs/engine-advise-stateful-design.md` proposes an advisor that keeps
//! state between frames: the previous composed run (hysteresis against
//! flapping, §3.2) and candidates the caller's check or a real commit
//! refused (§3.3). This module holds that state and its bookkeeping:
//! [`AdviseMemory`], [`StatefulOptions`], [`Outcome`], [`StatefulError`],
//! [`StatefulAdvice`], the refusal ring of [`MAX_REFUSALS`] entries with its
//! time to live, the assignment signature, the epoch and key checks,
//! [`report_outcome`] and [`reset`]. The call that uses them,
//! `advise_with_memory`, is not here yet: it needs the candidate loop of
//! [`advise`](crate::advise::advise) as a shared helper first. Until then
//! nothing in this module changes what the stateless advisor returns.
//!
//! The stateless [`advise`](crate::advise::advise), [`Advice`] and
//! [`Blocker`](crate::advise::Blocker) are unchanged.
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
//!
//! Q4 (plane stickiness inside a run), Q6 (header versioning) and Q7 are not
//! touched. Nothing here is measured: no size, timing or glitch figure comes
//! from a board, and no compositor has used this. The size of
//! [`AdviseMemory`] is pinned by a host test only.

use crate::advise::{Advice, AdviceError, AdviseOptions, Placement};
use crate::limits::MAX_LAYERS;
use crate::planner::{Assignment, Plan};
use crate::types::{OutputId, Rect};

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

// Bookkeeping for `advise_with_memory`, which arrives with the shared
// candidate loop. Until then only the unit tests call these.
#[allow(dead_code)]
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
#[allow(dead_code)]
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
#[allow(dead_code)]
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
#[allow(dead_code)]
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
#[allow(dead_code)]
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

#[allow(dead_code)]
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

    #[test]
    fn memory_size_is_bounded() {
        // Host figure, not a board measurement. 16 remembered layers of
        // 16 bytes, 8 refusals of 16 bytes and a few dozen bytes more.
        let size = core::mem::size_of::<AdviseMemory>();
        assert!(size <= 512, "AdviseMemory is {size} bytes");
        assert!(size >= 16 * MAX_LAYERS + 16 * MAX_REFUSALS);
    }
}
