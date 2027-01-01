//! # Lexeme::Test::Support::Rng::Next: the next generator value
//!
//! ## Contract
//!
//! - `Next() -> u64`: the next 33-bit value of the linear congruential
//!   sequence.

impl SupportRng {

	/// The next 33-bit value of the sequence.
	pub fn Next(&mut self) -> u64 {
		self.0 = self
			.0
			.wrapping_mul(6364136223846793005)
			.wrapping_add(1442695040888963407);

		self.0 >> 33
	}
}

use super::SupportRng;
