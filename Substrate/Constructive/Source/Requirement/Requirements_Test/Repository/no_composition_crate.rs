//! # Constructive::Requirement::Requirements_Test::no_composition_crate: the build reads cfg from rails, with no composition crate or LAND_COMPOSITION input

#[test]
fn Fn() {
	let Root = TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"));

	assert!(
		!Root.join("Substrate/Composition").exists(),
		"Substrate/Composition must not exist: cfg comes from rails, not \
		 a crate"
	);

	assert!(
		!B!(std::fs::read_to_string(Root.join("Element/Mountain/Cargo.toml"))
			|> Default)
		.contains("Substrate/Composition"),
		"Mountain must not depend on Substrate/Composition"
	);

	let Build = B!(std::fs::read_to_string(Root.join(
		"Element/Mountain/Configuration/Build.rs"
	)) |> Default);

	let Composition = B!(std::fs::read_to_string(Root.join(
		"Element/Maintain/Configuration/Source/Build/Mountain.rs"
	)) |> Default);

	let Cfg = B!(std::fs::read_to_string(Root.join(
		"Element/Maintain/Configuration/Source/Build/Mountain/Cfg.rs"
	)) |> Default);

	assert!(
		!Build.contains("LAND_COMPOSITION"),
		"Mountain/Build.rs must not read LAND_COMPOSITION: the Selection \
		 record is the input"
	);

	assert!(
		Build.contains("Maintain::Build::Mountain::Fn"),
		"Mountain/Build.rs must delegate generation to the Maintain-owned \
		 Mountain build composition"
	);

	// The cfg emitter lives in Maintain's Mountain build composition
	// (`Build/Mountain/Cfg.rs`, called from `Build/Mountain.rs`) and
	// delegates to `Constructive::Emit::Cfg` (the `Cfg_Flags_From` query over
	// the rails).
	assert!(
		Composition.contains("EmitCfgFlags")
			&& (Cfg.contains("Emit_Cfg_Flags")
				|| Cfg.contains("Cfg_Flags_From")),
		"Mountain must emit cfg from rails via the store query \
		 (Cfg::EmitCfgFlags -> Constructive::Emit::Cfg::Emit_Cfg_Flags::Fn / \
		 Cfg_Flags_From)"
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
