// Copyright 2026 Example Ltd.
// SPDX-License-Identifier: MIT

use std::cell::UnsafeCell;

/// Adds one.
///
/// ```
/// assert_eq!(add_one(1), 2);
/// ```
fn add_one(n: u32) -> u32 {
    n + 1
}

/// Holds a value read across threads.
pub struct Slot(UnsafeCell<u32>);

// SAFETY: nothing writes to the cell after it is built.
unsafe impl Sync for Slot {}

pub fn read(slot: &Slot) -> u32 {
    // SAFETY: nothing writes to the cell after it is built.
    let value = unsafe { *slot.0.get() };
    add_one(value)
}
