// SPDX-License-Identifier: AGPL-3.0-only
//! The public keys a bootloader may trust. Written by `cargo xtask keygen`; the
//! secret halves never leave Mike's machine (`~/.freally-keys/`).
//!
//! - A **dev** or **e2e** bootloader trusts the dev and staging keys.
//! - A **release** bootloader trusts only the staging key until `v0.8.0`, then
//!   only the release key, made in Phase 7's key ceremony (TASK-109).

/// The dev key: signs dev and e2e images (a release bootloader never trusts it).
#[cfg_attr(feature = "flavour-release", allow(dead_code))]
pub const DEV: [u8; 32] = [
    0x23, 0x55, 0x0e, 0x7a, 0x75, 0xb5, 0x22, 0x1a, 0xa8, 0x0d, 0x8d, 0xe3, 0xb7, 0xea, 0x4c, 0xa5, 0xa9, 0xd3, 0x2c,
    0xc6, 0x4e, 0x41, 0x0e, 0x94, 0xb5, 0xf5, 0x4a, 0x00, 0x6c, 0x93, 0xe7, 0x8c,
];

/// The staging key: signs release-flavour images until the release key exists.
pub const STAGING: [u8; 32] = [
    0x3a, 0x74, 0x09, 0x34, 0xcd, 0x07, 0xab, 0x75, 0x7c, 0x75, 0x8d, 0xab, 0x18, 0x4e, 0x7e, 0xaa, 0x21, 0x8e, 0xa2,
    0xb2, 0x2e, 0xc0, 0xe4, 0xf8, 0x68, 0x51, 0x07, 0x19, 0xf9, 0x9d, 0xe5, 0x9d,
];

/// The release key, from the key ceremony (TASK-109): `None` until then.
/// Once it's here, a release bootloader trusts it alone.
#[cfg_attr(not(feature = "flavour-release"), allow(dead_code))]
pub const RELEASE: Option<[u8; 32]> = None;
