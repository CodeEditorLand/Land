//! # Reactor::Test::Round::Ring_Helpers_And_Properties: ring helpers and model checks
//!
//! ## Contract
//!
//! - `Ring::peek_front`, `peek_back`, `get`, `is_full` and `IntoIterator` MUST
//!   agree with oldest-first order and the existing eviction contract.
//! - `ByteRing::iter`, `peek_front` and `peek_back` MUST expose retained bytes
//!   oldest-first without changing state.
//! - Randomized sequences of pushes, pops and clears MUST match a `VecDeque`
//!   reference model for length, order, evicted values and dropped counters at
//!   capacities including zero.
//!
//! ## Limits
//!
//! - Deterministic LCG pseudo-random sequences only; no external property
//!   testing dependency and no concurrency coverage (rings are `&mut self`).

use std::collections::VecDeque;

use ::Reactor::{ByteRing, Ring};

/// A tiny deterministic linear-congruential generator for property sequences.
struct Lcg(u64);

impl Lcg {
	/// Advance the generator and return a value in `0..bound`.
	fn below(&mut self, bound: u64) -> u64 {
		self.0 = self
			.0
			.wrapping_mul(6364136223846793005)
			.wrapping_add(1442695040888963407);

		if bound == 0 { 0 } else { (self.0 >> 33) % bound }
	}
}

#[test]
fn Ring_Helpers_Peek_Get_Full_And_IntoIter() {
	let mut ring: Ring<u32> = Ring::new(4);

	assert!(ring.is_empty());

	assert!(!ring.is_full());

	assert_eq!(ring.peek_front(), None);

	assert_eq!(ring.peek_back(), None);

	assert_eq!(ring.get(0), None);

	for value in 1..=4 {
		assert_eq!(ring.push(value), None);
	}

	assert!(ring.is_full());

	assert_eq!(ring.peek_front(), Some(&1));

	assert_eq!(ring.peek_back(), Some(&4));

	assert_eq!(ring.get(0), Some(&1));

	assert_eq!(ring.get(3), Some(&4));

	assert_eq!(ring.get(4), None);

	assert_eq!(ring.push(5), Some(1));

	assert_eq!(ring.dropped(), 1);

	assert_eq!(ring.len(), 4);

	assert_eq!(ring.peek_front(), Some(&2));

	assert_eq!(ring.peek_back(), Some(&5));

	assert_eq!(ring.get(1), Some(&3));

	// Borrowed iteration, `&Ring` IntoIterator and `iter` agree.
	assert_eq!(ring.iter().copied().collect::<Vec<_>>(), vec![2, 3, 4, 5]);

	let borrowed: Vec<u32> = (&ring).into_iter().copied().collect();

	assert_eq!(borrowed, vec![2, 3, 4, 5]);

	// Cloning is independent, and push_front evicts the newest value.
	let mut clone = ring.clone();

	assert_eq!(clone.push_front(0), Some(5));

	assert_eq!(clone.iter().copied().collect::<Vec<_>>(), vec![0, 2, 3, 4]);

	assert_eq!(ring.iter().copied().collect::<Vec<_>>(), vec![2, 3, 4, 5]);

	let owned: Vec<u32> = ring.into_iter().collect();

	assert_eq!(owned, vec![2, 3, 4, 5]);

	let empty: Ring<u32> = Ring::new(0);

	assert!(!empty.is_full());

	assert_eq!(empty.peek_front(), None);

	assert_eq!(empty.peek_back(), None);

	assert_eq!(empty.get(0), None);

	assert!(empty.into_iter().next().is_none());
}

#[test]
fn Ring_Matches_Reference_Model_Under_Random_Operations() {
	let mut rng = Lcg(0x5EED_1234_ABCD_9876);

	for capacity in [0usize, 1, 2, 3, 7] {
		let mut ring: Ring<u32> = Ring::new(capacity);

		let mut model: VecDeque<u32> = VecDeque::new();

		let mut dropped: u64 = 0;

		let mut next_value: u32 = 0;

		for _ in 0..500 {
			match rng.below(5) {
				0 | 1 => {
					next_value = next_value.wrapping_add(1);

					let value = next_value;

					let expected = if capacity == 0 {
						dropped += 1;

						Some(value)
					} else if model.len() >= capacity {
						let evicted = model.pop_front().unwrap();

						dropped += 1;

						model.push_back(value);

						Some(evicted)
					} else {
						model.push_back(value);

						None
					};

					assert_eq!(ring.push(value), expected);
				},

				2 => {
					next_value = next_value.wrapping_add(1);

					let value = next_value;

					let expected = if capacity == 0 {
						dropped += 1;

						Some(value)
					} else if model.len() >= capacity {
						let evicted = model.pop_back().unwrap();

						dropped += 1;

						model.push_front(value);

						Some(evicted)
					} else {
						model.push_front(value);

						None
					};

					assert_eq!(ring.push_front(value), expected);
				},

				3 => {
					assert_eq!(ring.pop_front(), model.pop_front());
				},

				_ => {
					ring.clear();

					model.clear();
				},
			}

			assert_eq!(ring.len(), model.len());

			assert_eq!(ring.is_empty(), model.is_empty());

			assert_eq!(ring.is_full(), capacity > 0 && model.len() >= capacity);

			assert_eq!(ring.dropped(), dropped);

			assert_eq!(ring.peek_front(), model.front());

			assert_eq!(ring.peek_back(), model.back());

			assert_eq!(ring.get(0), model.get(0));

			assert_eq!(ring.get(model.len()), None);

			let actual: Vec<u32> = ring.iter().copied().collect();

			let expected: Vec<u32> = model.iter().copied().collect();

			assert_eq!(actual, expected);
		}
	}
}

#[test]
fn ByteRing_Matches_Reference_Model_Under_Random_Chunks() {
	let mut rng = Lcg(0x0BAD_F00D_DEAD_BEEF);

	for capacity in [0usize, 1, 3, 8, 16] {
		let mut ring = ByteRing::new(capacity);

		let mut model: VecDeque<u8> = VecDeque::new();

		let mut dropped: u64 = 0;

		let mut byte: u8 = 0;

		for _ in 0..300 {
			let length = rng.below(10) as usize;

			let mut chunk = Vec::with_capacity(length);

			for _ in 0..length {
				byte = byte.wrapping_add(1);

				chunk.push(byte);
			}

			ring.push_slice(&chunk);

			if capacity == 0 {
				dropped += chunk.len() as u64;
			} else {
				for &value in &chunk {
					if model.len() >= capacity {
						model.pop_front();

						dropped += 1;
					}

					model.push_back(value);
				}
			}

			assert_eq!(ring.len(), model.len());

			assert_eq!(ring.capacity(), capacity);

			assert_eq!(ring.dropped_bytes(), dropped);

			assert_eq!(ring.peek_front(), model.front());

			assert_eq!(ring.peek_back(), model.back());

			let actual: Vec<u8> = ring.iter().copied().collect();

			let expected: Vec<u8> = model.iter().copied().collect();

			assert_eq!(actual, expected);

			assert_eq!(ring.to_vec(), expected);

			if rng.below(40) == 0 {
				ring.clear();

				model.clear();
			}
		}
	}
}
