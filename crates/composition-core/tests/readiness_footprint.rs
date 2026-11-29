//! Memory footprint of the readiness token and of the table behind it.
//!
//! Host measurement only (the host target's layout, 64-bit). It says nothing
//! about hardware and makes no milestone claim. The numbers are recorded in
//! `docs/fences/core-footprint.md`.
//!
//! The readiness table itself (`Readiness`, `ReadinessEntry`) is private to
//! the crate, so only the public types are measured here. The table is
//! `FixedVec<ReadinessEntry, MAX_BUFFERS>`; its size is derived from the
//! source in the note and cross-checked below against the public sizes.
//!
//! Run with `--nocapture` to see the numbers.
//!
//! The assertions are loose upper bounds, about twice today's value. They do
//! not pin the layout: a compiler or field-order change must not break the
//! build. They only catch growth by a large factor, such as a table that
//! stops being bounded by `MAX_BUFFERS` or a token that grows to a buffer.

use composition_core::backend::{BackendError, BackendEvent, DisplayBackend};
use composition_core::caps::Capabilities;
use composition_core::limits::MAX_BUFFERS;
use composition_core::planner::Plan;
use composition_core::presentation::Presentation;
use composition_core::types::{BufferId, Frame, SubmissionId};
use composition_core::{Engine, ReadinessState, ReadyToken};
use core::mem::size_of;

/// A backend with no state: the engine size without a backend's own fields.
struct NullBackend;

impl DisplayBackend for NullBackend {
    fn capabilities(&mut self, _caps: &mut Capabilities) {}
    fn check(&mut self, _f: &Frame<'_>, _p: &Plan) -> Result<(), BackendError> {
        Ok(())
    }
    fn commit(&mut self, _s: SubmissionId, _f: &Frame<'_>, _p: &Plan) -> Result<(), BackendError> {
        Ok(())
    }
    fn poll_event(&mut self) -> Option<BackendEvent> {
        None
    }
}

#[test]
fn readiness_footprint_is_bounded() {
    let token = size_of::<ReadyToken>();
    let state = size_of::<ReadinessState>();
    let buffer_id = size_of::<BufferId>();
    let presentation = size_of::<Presentation>();
    let engine = size_of::<Engine<NullBackend>>();

    // Entry as defined in src/readiness.rs: buffer id, state, `since` (u64),
    // before padding. Real size is at least this, and at most this rounded
    // up to the alignment of `state`/`since`; the sum is a lower bound.
    let entry_min = buffer_id + state + size_of::<u64>();
    // FixedVec adds a `usize` length.
    let table_min = MAX_BUFFERS * entry_min + size_of::<usize>();

    println!("target pointer width       = {} bits", usize::BITS);
    println!("MAX_BUFFERS                = {MAX_BUFFERS}");
    println!("size_of ReadyToken         = {token}");
    println!("size_of ReadinessState     = {state}");
    println!("size_of BufferId           = {buffer_id}");
    println!("readiness entry (>= sum)   = {entry_min}");
    println!("readiness table (>= sum)   = {table_min}");
    println!("size_of Presentation       = {presentation}");
    println!("size_of Engine<NullBackend>= {engine}");
    println!(
        "table share of Engine      >= {:.1} %",
        100.0 * table_min as f64 / engine as f64
    );

    // Loose upper bounds, about 2x the value measured on the host
    // (x86_64: ReadyToken 8, ReadinessState 16).
    assert!(token <= 16, "ReadyToken is {token} bytes");
    assert!(state <= 32, "ReadinessState is {state} bytes");
    // The table lives inside Presentation, which lives inside the Engine.
    assert!(table_min <= presentation, "table does not fit Presentation");
    assert!(presentation <= engine);
    assert!(engine <= 34 * 1024, "Engine<NullBackend> is {engine} bytes");
}
