//! # LibraryStore::Test::Model::no_domain_names_in_store_source: no domain names in store source
//!
//! ## Contract
//!
//! - `Fn` pins the `no_domain_names_in_store_source` case as authored.

use std::path::Path;
use crate::Support::Shared::Scratch::Fn as Scratch;

#[test]
fn Fn() {
	let Dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("Source");

	let mut Bad:Vec<String> = Vec::new();

	for Path in Hosted::Walk::FilesAny::Fn(&Dir, &["rs"]) {

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Text = std::fs::read_to_string(&Path).unwrap_or_default();

		for (Index, Line) in Text.lines().enumerate() {
			let Trim = Line.trim_start();

			if Trim.starts_with("//") {
				continue;
			}

			if Line.contains("createDecorator")
				|| Line.contains("registerChannel")
			{
				Bad.push(format!("{}:{}", Path.display(), Index + 1));
			}
		}
	}

	assert!(Bad.is_empty(), "domain names in Store code: {Bad:?}");
}
