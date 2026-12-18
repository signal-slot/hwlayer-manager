// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Signal Slot, Inc.
//! `am62p-display`: the register logic of the AM62P display path for the
//! MCU R5F -- DSS1 ([`soc::am62p::dss`] over [`ip::ti_dss7`]), the Cadence
//! DSI host and D-PHY ([`ip::cdns_dsi`], [`ip::cdns_dphy`]) and the
//! SN65DSI83/84 bridge ([`ip::sn65dsi8x`]).
//!
//! Copied from yakogl's `driver/rust` (yakogl-drivers) at commit
//! 9975f36e754cb2c6b72e099084afe3f0b758c1ef, which builds for aarch64 only;
//! the copy also builds for the 32-bit R5F (`armv7r-none-eabihf`). What was
//! changed is listed in ../README.md.
//!
//! Zephyr sees C: each driver has a shim in `../drivers/` that registers a
//! device, fills a `#[repr(C)]` configuration from the devicetree and calls
//! the `extern "C"` entry points of [`ffi`]. Kernel objects stay on the C
//! side. The layout of every shared struct is pinned on both sides
//! (`../include/hwlayer_am62p/am62p_display.h` `_Static_assert`s, [`ffi`]
//! `const` asserts), for both 32- and 64-bit pointers.
//!
//! The crate is an rlib with no panic handler: an image links it through
//! `composition-ffi-staticlib` (feature `am62p-display`), so that the image
//! has one copy of `core` and one panic handler.
//!
//! `no_std`, no allocator, no floating point (the code runs at PRE_KERNEL_1
//! and in ISRs), no statics: all state lives in the device's `data` blob, so
//! every instance is independent.
#![cfg_attr(not(test), no_std)]
#![deny(unsafe_op_in_unsafe_fn)]
// As in yakogl-drivers: clippy from 2026-10 flags index loops over parallel
// arrays.
#![allow(clippy::needless_range_loop)]

pub mod env;
pub mod ffi;
pub mod ip;
pub mod mmio;
pub mod soc;
pub mod video;

#[cfg(test)]
pub mod model;
#[cfg(test)]
pub mod model_am62p;

pub mod errno_numbers;

/// The errno values the entry points return (negated): Zephyr's numbering
/// ([`errno_numbers::ZEPHYR`]), because the crate's C callers are built
/// against Zephyr's libc.
pub mod errno {
    use crate::errno_numbers::ZEPHYR as N;

    pub const EIO: i32 = N.eio;
    pub const EAGAIN: i32 = N.eagain;
    pub const ENOMEM: i32 = N.enomem;
    pub const EFAULT: i32 = N.efault;
    pub const ENOSPC: i32 = N.enospc;
    pub const ERANGE: i32 = N.erange;
    pub const ENODEV: i32 = N.enodev;
    pub const EBUSY: i32 = N.ebusy;
    pub const EINVAL: i32 = N.einval;
    pub const ENODATA: i32 = N.enodata;
    pub const EMSGSIZE: i32 = N.emsgsize;
    pub const ETIMEDOUT: i32 = N.etimedout;
    pub const ESHUTDOWN: i32 = N.eshutdown;
    pub const ENOTSUP: i32 = N.enotsup;
    pub const ECANCELED: i32 = N.ecanceled;
}
