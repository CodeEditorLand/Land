//! # Constructive::Requirement::Requirements_Test::mountain_routes_come_from_store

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

	assert!(
		Bootstrap.contains("super::Registry::Routes()"),
		"Mountain/Bootstrap.rs must register commands from the generated \
		 Routes() table"
	);

	assert!(
		!Bootstrap.contains("claude-vscode.openWalkthrough"),
		"an extension's command must not be pre-registered by Mountain"
	);

	assert!(
		B!(std::fs::read_to_string(Root.join(
			"Element/Mountain/Configuration/Source/Command/Registry.rs"
		)) |> Default)
		.contains("Routes.rs"),
		"Mountain Command/Registry.rs must include the generated Routes.rs"
	);

	// The route projection is a checked-in generated artifact; read it
	// instead of the retired Store inference path.
	let Commands = B!(std::fs::read_to_string(Root.join(
		"Element/Mountain/Model/Commands.md"
	)) |> Default);

	// The table formatter aligns columns, so compare on collapsed
	// whitespace instead of exact padding.
	let Flat = Commands.split_whitespace().collect::<Vec<_>>().join(" ");

	assert!(
		Flat.contains(
			"| `workbench.action.closeActiveEditor` | `CloseDocument` | \
			 `Sky` | `CommandRelay` | `Routed` |"
		),
		"Element/Mountain/Model/Commands.md must carry the closeActiveEditor \
		 route owned by Sky under CommandRelay"
	);
}
