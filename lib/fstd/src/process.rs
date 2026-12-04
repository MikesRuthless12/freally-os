// SPDX-License-Identifier: AGPL-3.0-only
//! The current process.

/// Ends the process with `code` (conductor sees it).
pub fn exit(code: i64) -> ! {
    crate::sys::process_exit(code)
}
