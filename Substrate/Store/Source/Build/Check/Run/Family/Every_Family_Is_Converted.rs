//! # LibraryStore::Build::Check::Run::Family::Every_Family_Is_Converted: no family module hand-rolls Write or Read
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: scans the Store family
//!   sources for hand-rolled `Write`/`Read` signatures and reports each as
//!   `Every_Family_Is_Converted`.
//!
//! ## Limits
//!
//! - A signature scan, not a parse; an absent directory skips the check.

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;

/// No family module hand-rolls Write or Read.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// No family module hand-rolls Write/Read outside Family!.
	if let Some(Root) = S!(Parented(Store)) {
		let Dir = Root.join("Substrate").join("Store").join("Source");

		for At in ::Hosted::Walk::FilesAny::Fn(&Dir, &["rs"]) {
			if S!(Extension(At)) != Some("rs") {
				continue;
			}

			let Name = S!(Name(At)).unwrap_or("").to_string();

			if Name == "Family.rs" {
				continue;
			}

			let Ok(Text) = std::fs::read_to_string(&At) else {
				continue;
			};

			let Hand = Text
				.contains("\npub fn Write(Store:&Path, Rows:&[Type])")
				|| Text
					.contains("\npub fn Write(Store:&Path, Changes:&[Type])")
				|| Text
					.contains("\npub fn Read(Store:&Path) -> Result<Vec<Type>");

			if Hand {
				Out.push(One(
					"Every_Family_Is_Converted",
					&Name,
					"Error",
					"family module hand-rolls Write/Read outside Family!",
				));
			}
		}
	}

	Ok(Out)
}
