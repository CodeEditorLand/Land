//! # LibraryStore::Test::Seal::No_Hand_Seal_In_Store_Source: No Hand Seal In Store Source
//!
//! ## Contract
//!
//! - `Fn` pins the `No_Hand_Seal_In_Store_Source` case as authored.

#[test]
fn Fn() {
	let Dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("Source");

	let mut Bad:Vec<String> = Vec::new();

	for At in Hosted::Walk::FilesAny::Fn(&Dir, &["rs"]) {

		let Some(Name) = At.file_name().and_then(|Each| Each.to_str()) else {
			continue;
		};

		if At.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		if Name == "Seal.rs" || Name == "Emit.rs" {
			continue;
		}

		let Text = std::fs::read_to_string(&At).unwrap_or_default();

		for (Index, Line) in Text.lines().enumerate() {
			let Trim = Line.trim_start();

			if Trim.starts_with("//") {
				continue;
			}

			if Line.contains("for (Field, Value) in")
				|| Line.contains("!= Computed")
				|| Line.contains("Model::Digest_Of(&format!")
				|| Line.contains("S!(crate::Foundation::Family::Has_Row")
			{
				Bad.push(format!("{}:{}", At.display(), Index + 1));
			}
		}
	}

	assert!(
		Bad.is_empty(),
		"hand-rolled seal checks in Store code (use LibraryStore::Foundation::Seal): {Bad:?}"
	);
}

use std::path::Path;
use LibraryStore::Inventory::Mechanism;
use LibraryStore::Foundation::Seal;
use crate::Support::Shared::Scratch::Fn as Scratch;
