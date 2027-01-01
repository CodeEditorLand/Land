//! # LibraryStore::Test::Consumer::the_dependents_count_matches_the_consumer_rows: the dependents count matches the consumer rows
//!
//! ## Contract
//!
//! - `Fn` pins the `the_dependents_count_matches_the_consumer_rows` case as
//!   authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("dependents");

	let Store = Fixture.Store();

	LibraryStore::Contract::Capability::Write(
		&Store,
		&LibraryStore::Contract::Capability::Defaults(),
	)
	.expect("writes capabilities");

	LibraryStore::Contract::Composition::Write(
		&Store,
		&LibraryStore::Contract::Composition::Defaults(),
	)
	.expect("writes compositions");

	LibraryStore::Contract::Route::Write(
		&Store,
		&LibraryStore::Contract::Route::Defaults(),
	)
	.expect("writes routes");

	LibraryStore::Contract::Selection::Write(
		&Store,
		&LibraryStore::Contract::Selection::Defaults(),
	)
	.expect("writes selections");

	let Service = LibraryStore::Contract::Service::Type {
		Dependents: 2,

		Derivation: String::from("test"),

		ID: String::from("terminalService"),

		Line: Some(10),

		Module: String::from("vs/platform/terminal/common/terminal.ts"),

		Resolution: LibraryStore::Contract::Service::Resolution {
			Evidence: String::from("createDecorator('terminalService')"),

			Key: String::from("ID"),

			Mechanism: String::from("createDecorator"),

			Module: String::from(
				"vs/platform/instantiation/common/instantiation.ts",
			),
		},

		Side: String::from("both"),

		SourceSHA256: None,

		Symbol: String::from("ITerminalService"),

		Type: String::new(),
	};

	LibraryStore::Contract::Service::Write(&Store, &[Service.clone()])
		.expect("writes the service");

	LibraryStore::Projection::Consumer::Write(
		&Store,
		&[
			Row(
				"terminalService@vs/platform/terminal/common/terminal.ts",
				"ITerminalService",
				"vs/platform/terminal/node/terminalProcess.ts",
				"node",
			),
			Row(
				"terminalService@vs/platform/terminal/common/terminal.ts",
				"ITerminalService",
				"vs/workbench/contrib/terminal/browser/terminalView.ts",
				"browser/common",
			),
		],
	)
	.expect("writes the consumers");

	let Diagnostics =
		LibraryStore::Build::Check::Run::Fn(&Store).expect("runs checks");

	let Bad: Vec<&LibraryStore::Build::Check::Diagnostic::CheckDiagnostic> =
		Diagnostics
			.iter()
			.filter(|Each| Each.Check == "Service_Dependents_Match_Consumers")
			.collect();

	assert!(Bad.is_empty(), "two consumers match Dependents=2: {Bad:?}");

	LibraryStore::Contract::Service::Write(
		&Store,
		&[LibraryStore::Contract::Service::Type {
			Dependents: 5,
			..Service.clone()
		}],
	)
	.expect("writes the service");

	let Diagnostics =
		LibraryStore::Build::Check::Run::Fn(&Store).expect("runs checks");

	let Bad: Vec<&LibraryStore::Build::Check::Diagnostic::CheckDiagnostic> =
		Diagnostics
			.iter()
			.filter(|Each| Each.Check == "Service_Dependents_Match_Consumers")
			.collect();

	assert_eq!(Bad.len(), 1, "Dependents=5 vs 2 consumer rows: {Bad:?}");
}

use crate::Support::{
	Projection::Consumer::Row::Fn as Row,
	Shared::Fixture::Struct as Fixture,
};
