//! # Constructive::Requirement::Requirements_Test::mountain_commands_come_from_store

use std::path::{Path, PathBuf};
use Store::Build::Model;
use crate::Requirement::Declaration::Records::Fn as Records;
use crate::Requirement::Declaration::Table::Spec::Const as Spec;

use crate::Requirement::Requirements_Test::Support::StoreLock::Fn as Store_Lock;
use crate::Requirement::Requirements_Test::Support::Files::Fn as Files;

#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

	let Bootstrap = B!(std::fs::read_to_string(Root.join(
		"Element/Mountain/Configuration/Source/Command/Bootstrap.rs"
	)) |> Default);

	for Forbidden in
		["\"vscode.open\"", "\"vscode.openFolder\"", "\"setContext\""]
	{
		assert!(
			!Bootstrap.contains(Forbidden),
			"literal command id {Forbidden} remains in \
			 Mountain/Bootstrap.rs"
		);
	}

	// A command id is a quoted, whitespace-free literal beginning with
	// `workbench.action.`; prose messages that start with that prefix (for
	// example `"workbench.action.files.save requires ..."`) are not command
	// ids and must not trip the gate.
	for (Index, Line) in Bootstrap.lines().enumerate() {
		let mut Rest = Line;

		while let Some(At) = Rest.find("\"workbench.action.") {
			let After = &Rest[At + 1..];

			let Some(End) = After.find('"') else {
				break;
			};

			let Literal = &After[..End];

			assert!(
				Literal.contains(char::is_whitespace)
					|| Literal.ends_with('.'),
				"literal command id \"{Literal}\" remains in \
				 Mountain/Bootstrap.rs:{}",
				Index + 1
			);

			Rest = &After[End..];
		}
	}

	assert!(
		B!(std::fs::read_to_string(Root.join(
			"Element/Mountain/Configuration/Source/Command/Registry.rs"
		)) |> Default)
		.contains("Generated/Commands.rs"),
		"Mountain Command/Registry.rs must include the generated registry"
	);
}
