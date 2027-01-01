//! # Reactor::Ring: a bounded FIFO ring of typed values
//!
//! ## Contract
//!
//! - `Ring::new(capacity)` MUST bound the ring to `capacity` entries and keep
//!   them oldest-first.
//! - `push` MUST append at the back, evict and return the oldest value when
//!   full, and count every evicted value in `dropped`.
//! - `push_front` MUST prepend at the front, evict and return the newest value
//!   when full, and count every evicted value in `dropped`; a failed retry can
//!   be returned to the front without reordering the ring.
//! - A zero capacity MUST retain nothing: `push` and `push_front` return
//!   `Some(value)` and increment `dropped`.
//! - `pop_front` MUST remove and return the oldest value.
//! - `clear` MUST remove every retained value; `dropped` is cumulative and is
//!   not reset by `clear`.
//! - `iter` MUST yield retained values oldest-first.
//! - `peek_front` and `peek_back` MUST borrow the oldest and newest retained
//!   values without removing them; `get(index)` MUST borrow the value at
//!   oldest-first `index` or return `None`.
//! - `is_full` MUST be true exactly when a non-zero capacity is filled;
//!   `IntoIterator` for `Ring<T>` and `&Ring<T>` MUST yield values
//!   oldest-first.
//!
//! ## Limits
//!
//! - In-process only; values are owned and no storage is shared.
//! - The capacity is fixed at construction and never grows.

#[path = "Ring/Capacity.rs"]
pub mod Capacity;

#[path = "Ring/Clear.rs"]
pub mod Clear;

#[path = "Ring/Dropped.rs"]
pub mod Dropped;

#[path = "Ring/Get.rs"]
pub mod Get;

#[path = "Ring/Into_Iter.rs"]
pub mod Into_Iter;

#[path = "Ring/Is_Empty.rs"]
pub mod Is_Empty;

#[path = "Ring/Is_Full.rs"]
pub mod Is_Full;

#[path = "Ring/Iter.rs"]
pub mod Iter;

#[path = "Ring/Len.rs"]
pub mod Len;

#[path = "Ring/New.rs"]
pub mod New;

#[path = "Ring/Pop_Front.rs"]
pub mod Pop_Front;

#[path = "Ring/Peek_Back.rs"]
pub mod Peek_Back;

#[path = "Ring/Peek_Front.rs"]
pub mod Peek_Front;

#[path = "Ring/Push.rs"]
pub mod Push;

#[path = "Ring/Push_Front.rs"]
pub mod Push_Front;

use std::collections::VecDeque;

/// A bounded FIFO ring that drops the oldest value on overflow.
#[derive(Debug, Clone)]
pub struct Ring<T> {

	/// Maximum values retained.
	capacity: usize,

	/// Retained values, oldest first.
	entries: VecDeque<T>,

	/// Values evicted or refused because the ring was full.
	dropped: u64,
}
