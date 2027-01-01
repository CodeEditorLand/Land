//! # LibraryStore::Test::Support::Contract::Channel::Channel_Row: Channel Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Channel_Row` fixture.

pub fn Fn(
	ID: &str,

	Service: &str,

	Target: &str,
) -> LibraryStore::Contract::Channel::Type {
	LibraryStore::Contract::Channel::Type {
		Derivation: String::from("test"),

		ID: String::from(ID),

		Line: Some(1),

		Module: String::from("vs/x.ts"),

		Service: String::from(Service),

		Side: String::from("both"),

		SourceSHA256: None,

		Target: String::from(Target),
	}
}
