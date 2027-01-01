//! # LibraryStore::Test::Support::Interface::Boundary::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

/// One service row: the same id and symbol, declared in a given module.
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
			Evidence: String::from("createDecorator('...')"),

			Key: String::from("ID"),

			Mechanism: String::from("createDecorator"),

			Module: String::from(
				"vs/platform/instantiation/common/instantiation.ts",
			),
		},

		Side: String::from("both"),

		SourceSHA256: None,

		Symbol: String::from(Symbol),

		Type: String::new(),
	}
}

use crate::Support::Shared::Fixture::SharedFixture as Fixture;
