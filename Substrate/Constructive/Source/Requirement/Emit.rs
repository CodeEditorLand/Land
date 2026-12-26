//! # Constructive::Requirement::Emit: write the requirement projection
//!
//! ## Contract
//!
//! - `Fn(CrateDir, Revision)` renders and writes
//!   `Substrate/Constructive/Model/Requirement.md`.

/// Render and write `Substrate/Constructive/Model/Requirement.md`.
pub fn Fn(CrateDir:&Path, Revision:&str) -> Result<PathBuf, String> {

	let Rows = Records();

	Projective::File::Write::Fn(
		CrateDir,

		"Requirement.md",

		&Model::Requirement::Fn("Build", Revision, &Rows),
	)
}

use std::path::{Path, PathBuf};

use Store::Build::Model;

use super::Declaration::Records::Fn as Records;
