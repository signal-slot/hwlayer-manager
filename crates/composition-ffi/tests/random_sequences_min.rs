//! Seeded random call sequences through the C API: not written.
//!
//! The item asks for three seeded sequences that check four invariants, two
//! of which concern `destroy`: calls after destroy must return an error, and
//! the final destroy must succeed or report a documented error. The C API has
//! no destroy entry point: `include/composition_engine.h` says of
//! `ce_engine_init` "There is nothing to destroy", and no `ce_*` function in
//! the header or in `src/` destroys, deinitialises or shuts down an engine.
//! Invariants 3 and 4 therefore have nothing to call.
//!
//! Per the item's stop rule this file holds one ignored test that names the
//! gap, instead of a test that checks only invariants 1 and 2.

#[test]
#[ignore = "missing piece: the C API has no destroy entry point ('There is nothing to destroy' in composition_engine.h), so the use-after-destroy and final-destroy invariants cannot be written"]
fn random_sequences_with_destroy() {}
