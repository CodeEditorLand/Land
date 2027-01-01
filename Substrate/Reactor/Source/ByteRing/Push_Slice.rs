//! # Reactor::ByteRing::Push_Slice: append bytes, dropping the oldest on overflow
//!
//! ## Contract
//!
//! - `push_slice(bytes)` MUST append every byte of `bytes` in order and retain
//!   only the newest `capacity` bytes.
//! - Every byte dropped from the front MUST increment `dropped_bytes`.
//! - With zero capacity every byte MUST be counted as dropped and nothing is
//!   retained.
//!
//! ## Limits
//!
//! - Each byte is pushed individually; the final state equals the exact suffix
//!   of the concatenated input of length `min(total, capacity)`.

impl super::ByteRing {
	/// Append `bytes`, dropping the oldest bytes when full.
	pub fn push_slice(&mut self, bytes: &[u8]) {
		if self.capacity == 0 {
			self.dropped += bytes.len() as u64;

			return;
		}

		for &byte in bytes {
			if self.bytes.len() >= self.capacity {
				self.bytes.pop_front();

				self.dropped += 1;
			}

			self.bytes.push_back(byte);
		}
	}
}
