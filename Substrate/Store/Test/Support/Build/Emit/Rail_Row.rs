//! # LibraryStore::Test::Support::Build::Emit::Rail_Row: Rail Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Rail_Row` fixture.

pub fn Fn(ID: &str, State: &str) -> Rail {
	Rail {
		Digest: String::from("digest"),

		ID: String::from(ID),

		Seq: 1,

		State: String::from(State),
	}
}

use LibraryStore::{
	Build::Emit,
	Contract::{
		Capability::Type as Capability,
		Composition::Type as Composition,
	},
	Flow::Rail::Type as Rail,
	Projection::Subscription::Type as Subscription,
};
