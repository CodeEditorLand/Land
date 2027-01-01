//! # LibraryStore::Test::Support::Contract::Channel::Service_Row: Service Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Service_Row` fixture.

pub fn Fn(
	ID: &str,

	Symbol: &str,

	Module: &str,
) -> LibraryStore::Contract::Service::Type {
	LibraryStore::Contract::Service::Type {
		Dependents: 0,

		Derivation: String::from("test"),

		ID: String::from(ID),

		Line: Some(1),

		Module: String::from(Module),

		Resolution: LibraryStore::Contract::Service::Resolution {
			Evidence: String::from("createDecorator"),

			Key: String::from("ID"),

			Mechanism: String::from("createDecorator"),

			Module: String::from("vs/instantiation.ts"),
		},

		Side: String::from("both"),

		SourceSHA256: None,

		Symbol: String::from(Symbol),

		Type: String::new(),
	}
}
