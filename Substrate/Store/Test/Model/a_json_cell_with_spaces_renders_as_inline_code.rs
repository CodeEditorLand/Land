//! # LibraryStore::Test::Model::a_json_cell_with_spaces_renders_as_inline_code: a json cell with spaces renders as inline code
//!
//! ## Contract
//!
//! - `Fn` pins the `a_json_cell_with_spaces_renders_as_inline_code` case as
//!   authored.

#[test]
fn Fn() {

	let Row = vec![serde_json::json!({
		"ID": "motif-probe",
		"Subject": "probe",
		"Kind": "FactKind",
		"Phase": "review",
		"Score": 0,
		"Why": "proposed during review",
		"Evidence": ["count=15 modules=5 sample=vs/file.ts:89"],
		"Gate": "Rest-facts",
		"Status": "Proposed",
		"Tool": "",
		"Input": "",
		"Output": "",
	})];

	let Text = Projective::Render::Family::Fn(
		"Store",

		"working-tree",

		&LibraryStore::Knowledge::Candidate::Descriptor(),

		&Row,
	);

	assert!(
		Text.contains("`[\"count=15 modules=5 sample=vs/file.ts:89\"]`"),

		"a JSON cell with spaces is inline code: {Text}"
	);

	assert!(
		Text.contains("| proposed during review |"),

		"prose stays plain: {Text}"
	);
}

use std::path::Path;

use crate::Support::Shared::Scratch::Fn as Scratch;
