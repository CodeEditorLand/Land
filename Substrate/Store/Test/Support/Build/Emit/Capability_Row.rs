//! # LibraryStore::Test::Support::Build::Emit::Capability_Row: Capability Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Capability_Row` fixture.

pub fn Fn(ID: &str, Compiled: bool, Feature: &str, Tree: &str) -> Capability {
	Capability {
		Compiled,

		Feature: String::from(Feature),

		ID: String::from(ID),

		Provided_By: String::from("Store"),

		Tokens: vec![String::from("token")],

		Tree: String::from(Tree),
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
