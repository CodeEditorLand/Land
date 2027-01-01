//! # LibraryStore::Test::Support::Build::Emit::Subscription_Row: Subscription Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Subscription_Row` fixture.

pub fn Fn(ID: &str, Rail: &str, Consumer: &str, Detail: &str) -> Subscription {
	Subscription {
		Consumer: String::from(Consumer),

		Detail: String::from(Detail),

		ID: String::from(ID),

		Rail: String::from(Rail),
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
