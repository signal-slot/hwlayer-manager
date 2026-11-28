//! API-surface tests of the readiness token (docs/sync-fences.md §3.1).
//!
//! Only the public types are used: `ReadyToken` and `ReadinessState`.
//! The table that stores them is crate-private and tested in the crate; the
//! engine-level transitions are covered by other test files. This file
//! needs no dependencies and uses nothing from `std` or `alloc` except the
//! test harness itself.

use composition_core::{ReadinessState, ReadyToken};
use core::fmt::Write;
use core::hash::{Hash, Hasher};

const T: ReadyToken = ReadyToken(7);
const U: ReadyToken = ReadyToken(8);

fn assert_traits<X: Copy + Clone + core::fmt::Debug + PartialEq + Eq + Hash + Send + Sync>() {}

/// A hasher that needs no allocation, to prove `Hash` is usable in `no_std`.
struct Fnv(u64);

impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3);
        }
    }
}

fn hash_of<X: Hash>(x: &X) -> u64 {
    let mut h = Fnv(0xcbf2_9ce4_8422_2325);
    x.hash(&mut h);
    h.finish()
}

#[test]
fn token_is_a_public_u64_newtype_with_the_expected_derives() {
    assert_traits::<ReadyToken>();
    assert_traits::<ReadinessState>();
    assert_eq!(T.0, 7);
    assert_eq!(
        core::mem::size_of::<ReadyToken>(),
        core::mem::size_of::<u64>()
    );
    assert_eq!(T, ReadyToken(7));
    assert_ne!(T, U);
    assert!(T < U);
    assert_eq!(T.max(U), U);
}

#[test]
fn token_default_is_zero() {
    assert_eq!(ReadyToken::default(), ReadyToken(0));
}

#[test]
fn token_is_copy_and_hash_is_consistent_with_eq() {
    let a = T;
    let b = a; // copy; `a` stays usable
    assert_eq!(a, b);
    assert_eq!(hash_of(&a), hash_of(&b));
    assert_ne!(hash_of(&T), hash_of(&U));
}

#[test]
fn every_state_can_be_constructed_and_reports_its_token() {
    for state in [
        ReadinessState::Pending(T),
        ReadinessState::Failed(T),
        ReadinessState::TimedOut(T),
    ] {
        assert_eq!(state.token(), T);
    }
    assert_eq!(ReadinessState::TimedOut(U).token(), U);
}

#[test]
fn only_pending_is_pending() {
    assert!(ReadinessState::Pending(T).is_pending());
    assert!(!ReadinessState::Failed(T).is_pending());
    assert!(!ReadinessState::TimedOut(T).is_pending());
}

#[test]
fn states_are_distinct_even_for_the_same_token() {
    let p = ReadinessState::Pending(T);
    let f = ReadinessState::Failed(T);
    let t = ReadinessState::TimedOut(T);
    assert_ne!(p, f);
    assert_ne!(p, t);
    assert_ne!(f, t);
    assert_ne!(p, ReadinessState::Pending(U));
    assert_eq!(p, ReadinessState::Pending(T));
    assert_ne!(hash_of(&p), hash_of(&f));
    assert_ne!(hash_of(&f), hash_of(&t));
}

#[test]
fn state_has_no_signalled_variant() {
    // Signalled is the absence of an entry: the engine forgets the token, so
    // the public state enum only names the states a token can be in or have
    // ended in. A match without a wildcard proves the set.
    let describe = |s: ReadinessState| match s {
        ReadinessState::Pending(_) => "pending",
        ReadinessState::Failed(_) => "failed",
        ReadinessState::TimedOut(_) => "timed out",
    };
    assert_eq!(describe(ReadinessState::Pending(T)), "pending");
    assert_eq!(describe(ReadinessState::Failed(T)), "failed");
    assert_eq!(describe(ReadinessState::TimedOut(T)), "timed out");
}

/// Fixed buffer: formatting needs no allocation.
struct Buf([u8; 64], usize);

impl Write for Buf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.1 + s.len();
        self.0
            .get_mut(self.1..end)
            .ok_or(core::fmt::Error)?
            .copy_from_slice(s.as_bytes());
        self.1 = end;
        Ok(())
    }
}

#[test]
fn debug_names_the_state_and_the_token() {
    let mut buf = Buf([0; 64], 0);
    write!(buf, "{:?}", ReadinessState::TimedOut(T)).unwrap();
    assert_eq!(
        core::str::from_utf8(&buf.0[..buf.1]).unwrap(),
        "TimedOut(ReadyToken(7))"
    );
}

#[test]
fn types_are_usable_in_const_context() {
    const PENDING: ReadinessState = ReadinessState::Pending(ReadyToken(3));
    const DEFAULT: ReadyToken = ReadyToken(0);
    static TABLE: [ReadinessState; 2] = [PENDING, ReadinessState::Failed(DEFAULT)];
    assert!(TABLE[0].is_pending());
    assert!(!TABLE[1].is_pending());
}
