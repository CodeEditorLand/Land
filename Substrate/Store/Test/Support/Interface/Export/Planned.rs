//! # LibraryStore::Test::Support::Interface::Export::Planned: Planned fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Planned` fixture.

/// The planned steps for `Procedure/Export`.
pub fn Fn() -> Vec<LibraryStore::Workflow::Step::Type> {

	let Port = LibraryStore::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Export")
		.expect("the export port is declared");

	LibraryStore::Workflow::Procedure::Plan::Fn(
		&Port,

		"debug-mountain",

		"input-abc",
	)
	.expect("plans the export steps")
}

use crate::Support::Shared::Fixture::SharedFixture as Fixture;
