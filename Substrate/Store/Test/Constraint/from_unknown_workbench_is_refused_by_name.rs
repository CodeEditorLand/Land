//! # LibraryStore::Test::Constraint::from_unknown_workbench_is_refused_by_name: from unknown workbench is refused by name
//!
//! ## Contract
//!
//! - `Fn` pins the `from_unknown_workbench_is_refused_by_name` case as
//!   authored.

#[test]
fn Fn() {

	let Features = vec![(String::from("tauri_ipc"), true)];

	let Error =
		LibraryStore::Contract::Constraint::From::Fn("Widget", &Features)
			.expect_err("an unknown workbench is refused");

	assert!(
		Error.contains("Widget"),

		"error names the unknown workbench: {Error}"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
