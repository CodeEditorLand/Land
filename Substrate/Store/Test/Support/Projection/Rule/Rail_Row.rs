//! # LibraryStore::Test::Support::Projection::Rule::Rail_Row: Rail Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Rail_Row` fixture.

use LibraryStore::Flow::Rail;
use LibraryStore::Projection::Rule;
use crate::Support::Projection::Rule::Rule_Row::Fn as Rule_Row;

pub fn Fn(ID:&str, State:&str) -> Rail::Type {
	Rail::Type {
		Digest:String::from("seed"),

		ID:String::from(ID),

		Seq:1,

		State:String::from(State),
	}
}
