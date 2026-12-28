//! # Constructive::Requirement::Emit: write the requirement projection
//!
//! ## Contract
//!
//! - `Fn(CrateDir, Revision)` renders and writes
//!   `Substrate/Constructive/Model/Requirement.md` after `Validate::Fn` accepts
//!   the declaration table.

/// Render and write `Substrate/Constructive/Model/Requirement.md`.
pub fn Fn(CrateDir:&Path, Revision:&str) -> Result<PathBuf, String> {

	super::Declaration::Validate::Fn(super::Declaration::Table::Spec::Const)?;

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
