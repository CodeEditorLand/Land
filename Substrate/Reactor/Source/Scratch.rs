//! # Reactor::Scratch: a reset-able bumpalo scratch arena
//!
//! ## Contract
//!
//! - `Scratch::new()` and `Scratch::with_capacity(bytes)` MUST build an empty
//!   arena.
//! - `alloc_str(&str) -> &str` MUST copy the string into the arena and return a
//!   borrow valid until the next `reset` or drop.
//! - `alloc_slice_copy(&[T]) -> &mut [T]` MUST copy the slice into the arena
//!   and return a mutable borrow valid until the next `reset` or drop.
//! - `reset()` MUST reclaim every allocation and leave `allocated_bytes() == 0`
//!   and `is_empty() == true`.
//! - `allocated_bytes()` MUST report the bytes requested from the arena since
//!   construction or the last `reset`.
//!
//! ## Limits
//!
//! - Safe wrapper only; this crate contains no `unsafe`.
//! - Allocations are invalidated by `reset`; the borrow checker prevents use
//!   after reset.
//! - Memory is reclaimed on `reset` or drop, not per allocation.

#[path = "Scratch/Alloc_Slice_Copy.rs"]
pub mod Alloc_Slice_Copy;

#[path = "Scratch/Alloc_Str.rs"]
pub mod Alloc_Str;

#[path = "Scratch/Allocated_Bytes.rs"]
pub mod Allocated_Bytes;

#[path = "Scratch/Is_Empty.rs"]
pub mod Is_Empty;

#[path = "Scratch/New.rs"]
pub mod New;

#[path = "Scratch/Reset.rs"]
pub mod Reset;

#[path = "Scratch/With_Capacity.rs"]
pub mod With_Capacity;

/// A safe, reset-able bump allocation arena.
#[derive(Debug)]
pub struct Scratch {

	/// The underlying bumpalo arena.
	arena: bumpalo::Bump,

	/// Bytes requested from the arena since construction or the last reset.
	used: usize,
}

impl Default for Scratch {

	fn default() -> Self { Self::new() }
}
