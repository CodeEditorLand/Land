//! # LibraryStore::Test::Support::Interface::Export::Planned: Planned fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Planned` fixture.

use crate::Support::Shared::Fixture::Struct as Fixture;

/// The planned steps for `Procedure/Export`.
pub fn Fn() -> Vec<LibraryStore::Workflow::Step::Type> {
	let Port = LibraryStore::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Export")
		.expect("the export port is declared");

	LibraryStore::Workflow::Procedure::Plan::Fn(&Port, "debug-mountain", "input-abc")
		.expect("plans the export steps")
}
