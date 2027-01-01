//! # Lexeme::Test::Support::Rng::Pick: choose one item
//!
//! ## Contract
//!
//! - `Pick(<Items>) -> &str`: one item selected by the next generator value.

impl SupportRng {

	/// Pick one item by the next generator value.
	pub fn Pick<'A>(&mut self, Item:&'A [&'A str]) -> &'A str {
		Item[(self.Next() as usize) % Item.len()]
	}
}

use super::SupportRng;
