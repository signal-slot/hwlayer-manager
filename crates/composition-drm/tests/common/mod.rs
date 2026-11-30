//! Helpers shared by the integration tests of this crate.
//!
//! A test target pulls this in with `mod common;` and uses what it needs, so
//! the items a given target leaves unused are allowed.

#![allow(dead_code)]

pub mod props;
pub mod recorded;
