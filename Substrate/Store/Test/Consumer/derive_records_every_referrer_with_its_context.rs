//! # LibraryStore::Test::Consumer::derive_records_every_referrer_with_its_context: derive records every referrer with its context
//!
//! ## Contract
//!
//! - `Fn` pins the `derive_records_every_referrer_with_its_context` case as
//!   authored.

#[test]
fn Fn() {
	let One = LibraryStore::Contract::Service::Type {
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

	let mut Files = BBTreeSet::new();

	Files.insert(String::from("vs/platform/terminal/common/terminal.ts"));

	Files.insert(String::from("vs/platform/terminal/node/terminalProcess.ts"));

	Files.insert(String::from(
		"vs/workbench/contrib/terminal/browser/terminalView.ts",
	));

	let mut References = BBTreeMap::new();

	References.insert(String::from("ITerminalService"), Files);

	let Rows =
		LibraryStore::Projection::Consumer::Derive::Fn(&[One], &References);

	assert_eq!(Rows.len(), 2, "the declaring module is not its own consumer");

	assert_eq!(Rows[0].Module, "vs/platform/terminal/node/terminalProcess.ts");

	assert_eq!(Rows[0].Context, "node");

	assert_eq!(
		Rows[0].Service,
		"terminalService@vs/platform/terminal/common/terminal.ts"
	);

	assert_eq!(
		Rows[1].Module,
		"vs/workbench/contrib/terminal/browser/terminalView.ts"
	);

	assert_eq!(Rows[1].Context, "browser/common");
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Support::Shared::Fixture::Struct as Fixture;
