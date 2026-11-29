//! Misuse of an engine handle after `ce_engine_deinit`: what can be tested.
//!
//! The item asked for four cases: a double deinit, a frame submit after
//! deinit, an event poll after deinit, and a capabilities or advise query
//! after deinit. The C API has no `ce_engine_deinit`. `ce_engine_init` in the
//! header says "There is nothing to destroy": the engine lives in caller
//! storage and no call releases it. So none of the four cases can be written
//! as a call sequence. This file records that fact in one test that fails
//! when a deinit call is added, and lists each case as a `// GAP:` below.
//!
//! No source or header is changed by this file.

/// The header and the exported functions have no deinit, destroy or free
/// call for the engine. When one is added, this test fails and the GAP cases
/// below must be written against the new function's documented behaviour.
#[test]
fn no_engine_deinit_exists_today() {
    let header = include_str!("../include/composition_engine.h");
    let source = include_str!("../src/lib.rs");
    for needle in ["ce_engine_deinit", "ce_engine_destroy", "ce_engine_free"] {
        assert!(!header.contains(needle), "header now declares {needle}");
        assert!(!source.contains(needle), "lib.rs now exports {needle}");
    }
    assert!(
        header.contains("There is nothing to destroy."),
        "the header's statement about teardown changed"
    );
}

// GAP: ce_engine_deinit (twice on the same storage). The function does not
// exist. The header says only "There is nothing to destroy." It does not say
// whether the storage may be reused, overwritten or freed after the last
// call, or whether the backend `ctx` is still called after the caller stops
// using the engine. Not run.
//
// GAP: ce_present after deinit. There is no deinit, so "after" has no
// meaning today. After the caller frees or reuses the storage, any call with
// the old pointer reads freed memory (undefined behaviour). The header does
// not say whether a stale handle is detected; the code cannot detect it
// (no magic value or generation count in `ce_engine`). Not run.
//
// GAP: ce_poll_event after deinit. Same reason as ce_present: a stale
// handle reads caller storage that may be freed. The header leaves open
// whether pending events are lost at teardown. Not run.
//
// GAP: ce_advise / ce_explain_layer after deinit. The header has no
// capabilities getter for an engine. `ce_advise` takes capabilities from the
// caller and does not read an engine handle, so it cannot be misused through
// a stale handle. Nothing to run.
