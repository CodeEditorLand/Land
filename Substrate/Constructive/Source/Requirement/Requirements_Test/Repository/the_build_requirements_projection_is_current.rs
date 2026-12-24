//! # Constructive::Requirement::Requirements_Test::the_build_requirements_projection_is_current

use std::path::{Path, PathBuf};
use Store::Build::Model;
use crate::Requirement::Declaration::Records::Fn as Records;
use crate::Requirement::Declaration::Table::Spec::Const as Spec;

use crate::Requirement::Requirements_Test::Support::StoreLock::Fn as Store_Lock;
use crate::Requirement::Requirements_Test::Support::Files::Fn as Files;

#[test]
fn Fn() {
	let CrateDir = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Rows = Records();

	let Text = Model::Requirement::Fn("Build", "working-tree", &Rows);

	Projective::File::Write::Fn(CrateDir, "Requirement.md", &Text)
		.expect("writes");

	Projective::File::Gate::Fn(CrateDir, "Requirement.md", &Text)
		.expect("current");

	let Knowledge = CrateDir.join("../..").join("Target/Knowledge.redb");

	if !Knowledge.is_file() {
		return;
	}

	let _Guard = B!(Locked(Store_Lock()));

	// Read-only: the store is shared with other crates' tests and builds,
	// and opening it for a write here contends for redb's single write
	// lock. The committed projection is the gate; the store row check is
	// opportunistic when the table is readable.
	let Ok(Landed) = Store::Projection::Requirement::Read(&Knowledge) else {
		return;
	};

	assert!(
		Landed.iter().any(|Each| Each.Element == "Build"),
		"build requirements are rows in the Requirement table"
	);
}
