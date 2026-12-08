//! Without `--trace` the sink asks the engine for no entries. Its own test
//! binary: `enable` sets a process-wide sink, so this must never share a
//! process with a test that calls it.
#![forbid(unsafe_code)]
#![allow(dead_code)]

#[path = "../src/trace.rs"]
mod trace;

use composition_core::Trace;

#[test]
fn disabled_sink_asks_for_no_entries() {
    assert!(!trace::SharedTrace.enabled());
}
