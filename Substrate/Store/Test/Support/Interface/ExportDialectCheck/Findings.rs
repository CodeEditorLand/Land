//! # LibraryStore::Test::Support::Interface::ExportDialectCheck::Findings: Findings fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Findings` fixture.

use std::path::Path;
use LibraryStore::Build::Check;
use LibraryStore::Interface::Dialect;
use LibraryStore::Interface::Export;
use crate::Support::Shared::Scratch::Fn as Scratch;

/// The `Every_Export_Has_A_Dialect` diagnostics of one check run.
pub fn Fn(At:&Path) -> Vec<Check::Diagnostic::Struct> {
	Check::Run::Fn(At)
		.expect("check run")
		.into_iter()
		.filter(|Each| Each.Check == "Every_Export_Has_A_Dialect")
		.collect()
}
