//! # Lexeme::Test::Support::Rng::New: seed the generator
//!
//! ## Contract
//!
//! - `Struct::New(<Seed>) -> Struct`: a deterministic generator seeded with
//!   `<Seed>`.

impl Struct {

	/// Build a deterministic generator from one seed.
	pub fn New(Seed:u64) -> Self { Self(Seed) }
}

use super::Struct;
