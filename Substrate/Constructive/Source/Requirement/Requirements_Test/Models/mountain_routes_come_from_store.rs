//! # Constructive::Requirement::Requirements_Test::mountain_routes_come_from_store: Mountain registers routed commands from the generated gateway, not literal command ids

#[test]
fn Fn() {
	let Root = TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"));

	let Registration = B!(std::fs::read_to_string(Root.join(
		"Element/Mountain/Configuration/Source/Command/Bootstrap/Registration/RegisterNativeCommands.rs"
	)) |> Default);

	assert!(
		Registration.contains("Contribution_Gateway_Routed()"),
		"Mountain/RegisterNativeCommands.rs must register commands from the \
		 generated command gateway descriptors"
	);

	assert!(
		!Registration.contains("claude-vscode.openWalkthrough"),
		"an extension's command must not be pre-registered by Mountain"
	);

	assert!(
		B!(std::fs::read_to_string(Root.join(
			"Element/Mountain/Configuration/Source/Command/Registry.rs"
		)) |> Default)
		.contains("ContributionRegistry.rs"),
		"Mountain Command/Registry.rs must include the generated \
		 ContributionRegistry.rs gateway"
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

use std::path::{Path, PathBuf};

use Store::Build::Model;

use crate::Requirement::{
	Declaration::{Records::Fn as Records, Table::Spec::Const as Spec},
	Requirements_Test::Support::{
		Files::Fn as Files,
		StoreLock::Fn as Store_Lock,
	},
};
