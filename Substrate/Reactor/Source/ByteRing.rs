//! # Reactor::ByteRing: a bounded newest-bytes ring
//!
//! ## Contract
//!
//! - `ByteRing::new(capacity)` MUST bound retained bytes to `capacity`.
//! - `push_slice(bytes)` MUST append the newest bytes, dropping the oldest
//!   bytes from the front on overflow and counting each dropped byte in
//!   `dropped_bytes`.
//! - When `bytes.len() > capacity`, `to_vec()` MUST equal the last `capacity`
//!   bytes of `bytes`.
//! - `clear` MUST remove every retained byte; `dropped_bytes` is cumulative and
//!   is not reset by `clear`.
//! - `iter` MUST yield retained bytes oldest-first without copying;
//!   `peek_front` and `peek_back` MUST borrow the oldest and newest retained
//!   bytes without removing them.
//!
//! ## Limits
//!
//! - In-process only; retained bytes are a suffix window, not a stream.
//! - The capacity is fixed at construction and never grows.

#[path = "ByteRing/Capacity.rs"]
pub mod Capacity;

#[path = "ByteRing/Clear.rs"]
pub mod Clear;

#[path = "ByteRing/Dropped_Bytes.rs"]
pub mod Dropped_Bytes;

#[path = "ByteRing/Is_Empty.rs"]
pub mod Is_Empty;

#[path = "ByteRing/Iter.rs"]
pub mod Iter;

#[path = "ByteRing/Len.rs"]
pub mod Len;

#[path = "ByteRing/New.rs"]
pub mod New;

#[path = "ByteRing/Push_Slice.rs"]
pub mod Push_Slice;

#[path = "ByteRing/Peek_Back.rs"]
pub mod Peek_Back;

#[path = "ByteRing/Peek_Front.rs"]
pub mod Peek_Front;

#[path = "ByteRing/To_Vec.rs"]
pub mod To_Vec;

use std::collections::VecDeque;

/// A bounded byte ring that retains the newest bytes.
#[derive(Debug, Clone)]
pub struct ByteRing {

	/// Maximum bytes retained.
	capacity: usize,

	/// Retained bytes, oldest first.
	bytes: VecDeque<u8>,

	/// Bytes dropped from the front because the ring was full.
	dropped: u64,
}
