//! # LibraryStore::Test::Static::the_tree_groups_modules_and_folds_contributions: the tree groups modules and folds contributions
//!
//! ## Contract
//!
//! - `Fn` pins the `the_tree_groups_modules_and_folds_contributions` case as
//!   authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("tree");

	let Store = Fixture.Store();

	let Row = |ID: &str, Symbol: &str, Module: &str| {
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
	};

	LibraryStore::Contract::Service::Write(
		&Store,
		&[
			Row(
				"terminalService",
				"ITerminalService",
				"vs/platform/terminal/common/terminal.ts",
			),
			Row(
				"terminalChatService",
				"ITerminalChatService",
				"vs/workbench/contrib/terminal/browser/terminal.ts",
			),
			Row(
				"terminalContribService",
				"ITerminalContribService",
				"vs/workbench/contrib/terminalContrib/browser/x.ts",
			),
			Row(
				"commandsService",
				"ICommandsService",
				"vs/platform/commands/common/commands.ts",
			),
		],
	)
	.expect("writes services");

	let Trees = LibraryStore::Knowledge::Tree::Derive::Fn(&Store)
		.expect("derives trees");

	let Terminal =
		Trees.iter().find(|Each| Each.ID == "terminal").expect("terminal tree");

	assert_eq!(
		Terminal.Services, 3,
		"contrib, contribContrib and platform fold"
	);

	assert_eq!(
		Terminal.Prefixes,
		vec![
			String::from("vs/platform/terminal"),
			String::from("vs/workbench/contrib/terminal"),
			String::from("vs/workbench/contrib/terminalContrib"),
		]
	);

	assert_eq!(Terminal.Element, "Sky", "majority of rows are workbench");

	let Commands =
		Trees.iter().find(|Each| Each.ID == "commands").expect("commands tree");

	assert_eq!(Commands.Element, "Wind", "platform rows are Wind");

	assert_eq!(Commands.Services, 1);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
