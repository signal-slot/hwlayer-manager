//! Readiness table at capacity, through the public API only.
//!
//! The core keeps one readiness entry per buffer, in a table sized by
//! `limits::MAX_BUFFERS`. These host tests fill every buffer with a pending
//! token (distinct, shared, or a mix) and check that signalling, failing,
//! rewriting and unregistering free entries and lose no state. Host only:
//! nothing here says anything about hardware.

use composition_core::limits::MAX_BUFFERS;
use composition_core::{
    BufferId, BufferInfo, BufferState, OutputId, PresentError, Presentation, ReadinessState,
    ReadyToken,
};

const OUT: OutputId = OutputId(0);

fn id(i: usize) -> BufferId {
    BufferId(i as u32)
}

fn pending(token: u64) -> Option<ReadinessState> {
    Some(ReadinessState::Pending(ReadyToken(token)))
}

fn full() -> Presentation {
    let mut p = Presentation::new();
    for i in 0..MAX_BUFFERS {
        p.register(id(i), BufferInfo::default()).unwrap();
    }
    p
}

/// Every buffer finished with token `token_of(i)`.
fn full_pending(token_of: impl Fn(usize) -> u64) -> Presentation {
    let mut p = full();
    for i in 0..MAX_BUFFERS {
        p.finish_write_pending(id(i), ReadyToken(token_of(i)))
            .unwrap();
    }
    p
}

#[test]
fn every_buffer_holds_its_own_pending_token() {
    let p = full_pending(|i| 1000 + i as u64);
    for i in 0..MAX_BUFFERS {
        assert_eq!(p.readiness(id(i)), pending(1000 + i as u64));
        assert_eq!(p.state(id(i)), Some(BufferState::Ready));
    }
}

#[test]
fn a_full_table_still_refuses_pending_buffers() {
    let mut p = full_pending(|i| i as u64);
    for i in [0, MAX_BUFFERS / 2, MAX_BUFFERS - 1] {
        assert_eq!(
            p.submit(OUT, &[id(i)], false),
            Err(PresentError::BufferNotReady(id(i)))
        );
        assert!(p.check_submit(OUT, &[id(i)], false).is_err());
    }
    assert!(!p.has_pending(OUT));
}

#[test]
fn signalling_one_token_clears_every_buffer_sharing_it() {
    let shared = ReadyToken(99);
    // Even buffers share one token, odd ones have their own.
    let mut p = full_pending(|i| if i % 2 == 0 { 99 } else { i as u64 });
    assert_eq!(p.readiness_signalled(shared), MAX_BUFFERS / 2);
    for i in 0..MAX_BUFFERS {
        if i % 2 == 0 {
            assert_eq!(p.readiness(id(i)), None);
            p.submit(OUT, &[id(i)], true).unwrap();
        } else {
            assert_eq!(p.readiness(id(i)), pending(i as u64));
        }
    }
    // A second signal finds nothing; the others are untouched.
    assert_eq!(p.readiness_signalled(shared), 0);
    assert_eq!(p.readiness(id(1)), pending(1));
}

#[test]
fn all_buffers_on_one_token_clear_with_one_signal() {
    let mut p = full_pending(|_| 5);
    assert_eq!(p.readiness_signalled(ReadyToken(5)), MAX_BUFFERS);
    for i in 0..MAX_BUFFERS {
        assert_eq!(p.readiness(id(i)), None);
    }
    // The table is empty again: it fills a second time.
    for i in 0..MAX_BUFFERS {
        p.begin_write(id(i)).unwrap();
        p.finish_write_pending(id(i), ReadyToken(7)).unwrap();
    }
    assert_eq!(p.readiness_signalled(ReadyToken(7)), MAX_BUFFERS);
}

#[test]
fn failing_a_shared_token_marks_every_buffer_and_loses_none() {
    let t = ReadyToken(5);
    let mut p = full_pending(|i| if i < MAX_BUFFERS - 1 { 5 } else { 6 });
    assert_eq!(p.readiness_failed(t, false), Ok(MAX_BUFFERS - 1));
    for i in 0..MAX_BUFFERS - 1 {
        assert_eq!(p.readiness(id(i)), Some(ReadinessState::Failed(t)));
        assert_eq!(
            p.submit(OUT, &[id(i)], false),
            Err(PresentError::BufferNotReady(id(i)))
        );
    }
    assert_eq!(p.readiness(id(MAX_BUFFERS - 1)), pending(6));
    // A late signal of the failed token changes nothing.
    assert_eq!(p.readiness_signalled(t), 0);
    assert_eq!(p.readiness(id(0)), Some(ReadinessState::Failed(t)));
}

#[test]
fn timeout_state_is_kept_per_buffer_at_capacity() {
    let t = ReadyToken(5);
    let mut p = full_pending(|_| 5);
    assert_eq!(p.readiness_failed(t, true), Ok(MAX_BUFFERS));
    for i in 0..MAX_BUFFERS {
        assert_eq!(p.readiness(id(i)), Some(ReadinessState::TimedOut(t)));
    }
}

#[test]
fn writing_again_frees_the_entry() {
    let mut p = full_pending(|i| i as u64);
    let last = id(MAX_BUFFERS - 1);
    p.begin_write(last).unwrap();
    assert_eq!(p.readiness(last), None);
    assert_eq!(p.state(last), Some(BufferState::Writable));
    // The freed entry is reusable, with a new token, and nothing else moved.
    p.finish_write_pending(last, ReadyToken(500)).unwrap();
    assert_eq!(p.readiness(last), pending(500));
    for i in 0..MAX_BUFFERS - 1 {
        assert_eq!(p.readiness(id(i)), pending(i as u64));
    }
    // A failed buffer written again takes a new token.
    assert_eq!(p.readiness_failed(ReadyToken(0), false), Ok(1));
    p.begin_write(id(0)).unwrap();
    p.finish_write_pending(id(0), ReadyToken(501)).unwrap();
    assert_eq!(p.readiness(id(0)), pending(501));
}

#[test]
fn unregistering_frees_the_entry_and_a_new_buffer_can_take_it() {
    let mut p = full_pending(|i| i as u64);
    // The buffer table is full too.
    assert_eq!(
        p.register(id(MAX_BUFFERS), BufferInfo::default()),
        Err(PresentError::BufferTableFull)
    );
    p.unregister(id(3)).unwrap();
    assert_eq!(p.readiness(id(3)), None);
    let fresh = id(MAX_BUFFERS);
    p.register(fresh, BufferInfo::default()).unwrap();
    assert_eq!(p.readiness(fresh), None);
    p.finish_write_pending(fresh, ReadyToken(777)).unwrap();
    assert_eq!(p.readiness(fresh), pending(777));
    // The old id leaves nothing behind: it re-registers without a token.
    p.unregister(fresh).unwrap();
    p.register(id(3), BufferInfo::default()).unwrap();
    assert_eq!(p.readiness(id(3)), None);
    for i in (0..MAX_BUFFERS).filter(|i| *i != 3) {
        assert_eq!(p.readiness(id(i)), pending(i as u64));
    }
}

#[test]
fn unregistering_every_buffer_in_turn_leaves_the_rest_intact() {
    let mut p = full_pending(|i| (i % 4) as u64);
    for gone in 0..MAX_BUFFERS {
        p.unregister(id(gone)).unwrap();
        assert_eq!(p.readiness(id(gone)), None);
        for i in gone + 1..MAX_BUFFERS {
            assert_eq!(
                p.readiness(id(i)),
                pending((i % 4) as u64),
                "buffer {i} after removing {gone}"
            );
        }
    }
}

#[test]
fn finishing_pending_again_at_capacity_replaces_without_growing() {
    let mut p = full_pending(|i| i as u64);
    // A buffer that is not writable cannot be finished again.
    assert!(p.finish_write_pending(id(0), ReadyToken(9)).is_err());
    assert_eq!(p.readiness(id(0)), pending(0));
    for round in 0..3u64 {
        for i in 0..MAX_BUFFERS {
            p.begin_write(id(i)).unwrap();
            p.finish_write_pending(id(i), ReadyToken(round * 1000 + i as u64))
                .unwrap();
        }
    }
    for i in 0..MAX_BUFFERS {
        assert_eq!(p.readiness(id(i)), pending(2000 + i as u64));
    }
}

#[test]
fn a_submitted_buffer_is_not_unregistered_and_keeps_its_state() {
    let mut p = full_pending(|i| i as u64);
    p.readiness_signalled(ReadyToken(0));
    p.submit(OUT, &[id(0)], false).unwrap();
    assert_eq!(p.unregister(id(0)), Err(PresentError::BufferInUse(id(0))));
    for i in 1..MAX_BUFFERS {
        assert!(p.readiness(id(i)).is_some());
    }
}
