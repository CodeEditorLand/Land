//! # LibraryStore::Test::Export::export_write_accepts_planned_rows_in_a_scratch_store: export write accepts planned rows in a scratch store
//!
//! ## Contract
//!
//! - `Fn` pins the `export_write_accepts_planned_rows_in_a_scratch_store` case
//!   as authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("plan");

	let Store = Fixture.Store();

	let Port = LibraryStore::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Export")
		.expect("the export port is declared");

	let Steps = LibraryStore::Workflow::Procedure::Plan::Fn(
		&Port,

		"debug-mountain",

		"input-abc",
	)
	.expect("plans the export steps");

	LibraryStore::Workflow::Step::Write(&Store, &Steps)
		.expect("writes the planned steps");

	let Rows = LibraryStore::Workflow::Step::Read(&Store)
		.expect("reads the planned steps");

	assert_eq!(Rows.len(), Steps.len());

	for Each in &Steps {
		assert!(
			Rows.iter().any(|Row| Row == Each),

			"planned step `{}` round-trips",

			Each.ID
		);
	}
}

use crate::Support::{
	Interface::Export::Step::Fn as Step,
	Shared::Fixture::Struct as Fixture,
};
