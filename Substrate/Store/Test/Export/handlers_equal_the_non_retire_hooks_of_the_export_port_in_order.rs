//! # LibraryStore::Test::Export::handlers_equal_the_non_retire_hooks_of_the_export_port_in_order: handlers equal the non retire hooks of the export port in order
//!
//! ## Contract
//!
//! - `Fn` pins the
//!   `handlers_equal_the_non_retire_hooks_of_the_export_port_in_order` case as
//!   authored.

#[test]
fn Fn() {

	let Port = LibraryStore::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Export")
		.expect("the export port is declared");

	let Expected:Vec<&str> = Port
		.Hooks
		.iter()
		.filter(|Each| Each.as_str() != "retire")
		.map(|Each| Each.as_str())
		.collect();

	assert_eq!(
		LibraryStore::Workflow::Procedure::Export_Handlers::Const,

		Expected.as_slice(),

		"Handlers is the non-retire hooks of Procedure/Export in port order"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
