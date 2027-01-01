//! # LibraryStore::Test::Consumer::the_consumer_checks_name_an_unknown_service_and_context: the consumer checks name an unknown service and context
//!
//! ## Contract
//!
//! - `Fn` pins the `the_consumer_checks_name_an_unknown_service_and_context`
//!   case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("checks");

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

	LibraryStore::Contract::Service::Write(
		&Store,
		&[LibraryStore::Contract::Service::Type {
			Dependents: 1,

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
		}],
	)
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
				"missingService@vs/other/thing.ts",
				"IMissing",
				"vs/platform/terminal/node/terminalProcess.ts",
				"node",
			),
			Row(
				"terminalService@vs/platform/terminal/common/terminal.ts",
				"ITerminalService",
				"vs/workbench/contrib/a/browser/a.ts",
				"cosmic",
			),
		],
	)
	.expect("writes the consumers");

	let Diagnostics =
		LibraryStore::Build::Check::Run::Fn(&Store).expect("runs checks");

	let Bad: Vec<&LibraryStore::Build::Check::Diagnostic::CheckDiagnostic> =
		Diagnostics
			.iter()
			.filter(|Each| {
				Each.Check == "Every_Consumer_Names_A_Service"
					|| Each.Check == "Every_Consumer_Names_A_Context"
			})
			.collect();

	assert_eq!(
		Bad.len(),
		2,
		"one unknown service and one unknown context: {Bad:?}"
	);

	assert!(
		Bad.iter().any(|Each| Each.Check == "Every_Consumer_Names_A_Service")
	);

	assert!(
		Bad.iter().any(|Each| Each.Check == "Every_Consumer_Names_A_Context")
	);
}

use crate::Support::{
	Projection::Consumer::Row::Fn as Row,
	Shared::Fixture::Struct as Fixture,
};
