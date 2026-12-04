// SPDX-License-Identifier: AGPL-3.0-only
//! drv-i8042's logic, host-tested; `main.rs` is the driver.
#![no_std]

extern crate alloc;

pub mod quirks;
