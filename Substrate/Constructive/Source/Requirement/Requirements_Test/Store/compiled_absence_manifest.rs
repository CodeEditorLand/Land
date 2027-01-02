//! # Constructive::Requirement::Requirements_Test::compiled_absence_manifest: a Headless manifest forbids Sky tokens and the binary scan names forbidden tokens

#[test]
fn Fn() {
	let Root = TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"));

	let Knowledge = Root.join("Target/Knowledge.redb");

	if !Knowledge.is_file() {
		return;
	}

	let _Guard = B!(Locked(Store_Lock()));

	let Capabilities = Store::Contract::Capability::Read(&Knowledge)
		.expect("reads capabilities");

	let Compositions = Store::Contract::Composition::Read(&Knowledge)
		.expect("reads compositions");

	let Routes =
		Store::Contract::Route::Read(&Knowledge).expect("reads routes");

	let Headless = Compositions
		.iter()
		.find(|Each| Each.ID == "Headless")
		.expect("Headless composition must be authored");

	let (Headless_Rails, _) = Store::Flow::Rail::Reduce::Fn(
		&Capabilities,
		&Compositions,
		&Routes,
		&Headless.ID,
		&[],
	)
	.expect("reduces Headless rails");

	let Headless_Manifest = Store::Build::Manifest::Derive_From_Rails::Fn(
		Headless,
		&Headless_Rails,
		&Capabilities,
		&Routes,
	);

	let Manifest = &Headless_Manifest;

	for Token in [
		"sky://command/execute",
		"CommandRelay",
		"SkyCommandRelay",
		"CloseDocument",
		"workbench.action.closeActiveEditor",
	] {
		assert!(
			Manifest.Forbidden.iter().any(|Each| Each == Token),
			"Headless manifest must forbid `{Token}`"
		);
	}

	let Desktop = Compositions
		.iter()
		.find(|Each| Each.ID == "Desktop+Sky")
		.expect("Desktop+Sky composition must be authored");

	let (Desktop_Rails, _) = Store::Flow::Rail::Reduce::Fn(
		&Capabilities,
		&Compositions,
		&Routes,
		&Desktop.ID,
		&[],
	)
	.expect("reduces Desktop rails");

	assert!(
		Store::Build::Manifest::Derive_From_Rails::Fn(
			Desktop,
			&Desktop_Rails,
			&Capabilities,
			&Routes,
		)
		.Included
		.iter()
		.any(|Each| {
			Each == "route:workbench.action.closeActiveEditor|CloseDocument"
		}),
		"Desktop+Sky manifest must include the closeActiveEditor route"
	);

	// Scan_Binary is a plain Rust byte scan: a token present is named,
	// absent is clean.
	let Scratch = std::env::temp_dir().join("land-manifest-scan-probe");

	std::fs::write(&Scratch, b"binary with sky://command/execute inside")
		.expect("writes probe");

	assert!(
		Store::Build::Manifest::Scan_Binary::Fn(
			&Scratch,
			&Headless_Manifest.Forbidden,
		)
		.expect("scans")
		.iter()
		.any(|Each| Each == "sky://command/execute")
	);

	std::fs::write(&Scratch, b"binary with nothing forbidden")
		.expect("writes probe");

	let Hits = Store::Build::Manifest::Scan_Binary::Fn(
		&Scratch,
		&Headless_Manifest.Forbidden,
	)
	.expect("scans");

	assert!(Hits.is_empty(), "clean binary must have no hits: {Hits:?}");

	let _ = std::fs::remove_file(&Scratch);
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
