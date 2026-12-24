//! # LibraryStore::Test::Support::Build::Emit::Command_Row: Command Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Command_Row` fixture.

pub fn Fn(ID:&str) -> LibraryStore::Contract::Command::Type {
	LibraryStore::Contract::Command::Type {
		ID:String::from(ID),

		Module:String::from("Test"),

		Line:Some(1),

		SourceSha256:None,

		Side:String::from("both"),

		Derivation:String::from("test"),
	}
}

use LibraryStore::Contract::Capability::Type as Capability;
use LibraryStore::Contract::Composition::Type as Composition;
use LibraryStore::Build::Emit;
use LibraryStore::Flow::Rail::Type as Rail;
use LibraryStore::Projection::Subscription::Type as Subscription;
