//! # LibraryStore::Test::Seal::No_Hand_Scratch_In_Store_Tests: No Hand Scratch In Store Tests
//!
//! ## Contract
//!
//! - `Fn` pins the `No_Hand_Scratch_In_Store_Tests` case as authored.

use std::path::Path;
use LibraryStore::Inventory::Mechanism;
use LibraryStore::Foundation::Seal;
use crate::Support::Shared::Scratch::Fn as Scratch;

#[test]
fn Fn() {
	let Dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("Test");

	let mut Bad:Vec<String> = Vec::new();

	for At in Hosted::Walk::FilesAny::Fn(&Dir, &["rs"]) {

		let Some(Name) = At.file_name().and_then(|Each| Each.to_str()) else {
			continue;
		};

		if At.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		if Name == "Support.rs"
			|| At.components().any(|Each| Each.as_os_str().to_str() == Some("Support"))
		{
			continue;
		}

		let Text = std::fs::read_to_string(&At).unwrap_or_default();

		for (Index, Line) in Text.lines().enumerate() {
			let Trim = Line.trim_start();

			if Trim.starts_with("//") {
				continue;
			}

			let Needle = ["std::env::", "temp_dir"].concat();

			if Line.contains(&Needle) {
				Bad.push(format!("{}:{}", At.display(), Index + 1));
			}
		}
	}

	assert!(
		Bad.is_empty(),
		"hand-rolled temp dirs in Store tests (use Support::Shared::Scratch/Fixture): \
		 {Bad:?}"
	);
}
