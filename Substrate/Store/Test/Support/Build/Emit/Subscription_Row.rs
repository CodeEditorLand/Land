//! # LibraryStore::Test::Support::Build::Emit::Subscription_Row: Subscription Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Subscription_Row` fixture.

use LibraryStore::Contract::Capability::Type as Capability;
use LibraryStore::Contract::Composition::Type as Composition;
use LibraryStore::Build::Emit;
use LibraryStore::Flow::Rail::Type as Rail;
use LibraryStore::Projection::Subscription::Type as Subscription;

pub fn Fn(
	ID:&str,

	Rail:&str,

	Consumer:&str,

	Detail:&str,
) -> Subscription {
	Subscription {
		Consumer:String::from(Consumer),

		Detail:String::from(Detail),

		ID:String::from(ID),

		Rail:String::from(Rail),
	}
}
