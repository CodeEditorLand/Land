//! # LibraryStore::Test::Support::Build::Emit::Capability_Row: Capability Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Capability_Row` fixture.

use LibraryStore::Contract::Capability::Type as Capability;
use LibraryStore::Contract::Composition::Type as Composition;
use LibraryStore::Build::Emit;
use LibraryStore::Flow::Rail::Type as Rail;
use LibraryStore::Projection::Subscription::Type as Subscription;

pub fn Fn(
	ID:&str,

	Compiled:bool,

	Feature:&str,

	Tree:&str,
) -> Capability {
	Capability {
		Compiled,

		Feature:String::from(Feature),

		ID:String::from(ID),

		Provided_By:String::from("Store"),

		Tokens:vec![String::from("token")],

		Tree:String::from(Tree),
	}
}
