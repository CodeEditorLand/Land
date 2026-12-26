//! # Reactor::Test::Round::Scratch_Resets_And_Allocates: safe bump allocations
//!
//! ## Contract
//!
//! - `Scratch::new` and `Scratch::with_capacity` MUST start empty.
//! - `alloc_str` MUST copy a string into the arena and return it.
//! - `alloc_slice_copy` MUST copy a slice into the arena and return a mutable
//!   slice.
//! - `reset` MUST reclaim every allocation and leave the arena empty.
//!
//! ## Limits
//!
//! - Single-threaded use; borrow lifetimes are enforced by the compiler.

use Reactor::Scratch;

#[test]
fn Fn() {

	let mut scratch = Scratch::new();

	assert!(scratch.is_empty());

	assert_eq!(scratch.allocated_bytes(), 0);

	let text = scratch.alloc_str("reactor");

	assert_eq!(text, "reactor");

	assert!(!scratch.is_empty());

	assert!(scratch.allocated_bytes() >= "reactor".len());

	let numbers = scratch.alloc_slice_copy(&[1u32, 2, 3, 4]);

	assert_eq!(numbers.to_vec(), vec![1, 2, 3, 4]);

	numbers[1] = 20;

	assert_eq!(numbers.to_vec(), vec![1, 20, 3, 4]);

	assert!(scratch.allocated_bytes() >= "reactor".len() + 16);

	scratch.reset();

	assert!(scratch.is_empty());

	assert_eq!(scratch.allocated_bytes(), 0);

	// The arena is reusable after reset.
	let again = scratch.alloc_str("again");

	assert_eq!(again, "again");

	assert!(!scratch.is_empty());

	// Default and with_capacity both start empty and allocate.
	let mut default = Scratch::default();

	assert!(default.is_empty());

	assert_eq!(default.alloc_str("default"), "default");

	let mut reserved = Scratch::with_capacity(1024);

	assert!(reserved.is_empty());

	assert_eq!(reserved.alloc_slice_copy(&[7u8, 8, 9]).to_vec(), vec![7, 8, 9]);

	assert!(reserved.allocated_bytes() >= 3);

	assert!(format!("{:?}", reserved).contains("Scratch"));
}
