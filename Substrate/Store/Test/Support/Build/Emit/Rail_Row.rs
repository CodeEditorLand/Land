//! # LibraryStore::Test::Support::Build::Emit::Rail_Row: Rail Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Rail_Row` fixture.

use LibraryStore::Contract::Capability::Type as Capability;
use LibraryStore::Contract::Composition::Type as Composition;
use LibraryStore::Build::Emit;
use LibraryStore::Flow::Rail::Type as Rail;
use LibraryStore::Projection::Subscription::Type as Subscription;

pub fn Fn(ID:&str, State:&str) -> Rail {
	Rail {
		Digest:String::from("digest"),

		ID:String::from(ID),

		Seq:1,

		State:String::from(State),
	}
}
