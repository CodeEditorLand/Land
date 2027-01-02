//! # Projective::Test::Render::Table_Fills_Templates_And_Types_JSON_Substitutions: table fills templates and types JSON substitutions

#[test]
fn Fn() {
	let Plan = Plan::New(
		"Store",
		"Candidates",
		"",
		"",
		&[
			("ID", "{ID}"),
			("Evidence", "{Evidence}"),
			("Note", "pre {Missing} {Note}"),
		],
	);

	let Rows = vec![
		serde_json::json!({
			"ID":"alpha",
			"Evidence":["one two"],
			"Note":null
		}),
		serde_json::json!({
			"ID":"beta",
			"Evidence":{"k":"v w"},
			"Note":"plain note"
		}),
	];

	let Text = Table(&Plan, "r1", &Rows);

	assert!(Text.contains("# Store - Candidates"), "{Text}");

	assert!(Text.contains("| ID"), "{Text}");

	assert!(Text.contains("| Evidence"), "{Text}");

	assert!(Text.contains("| Note"), "{Text}");

	assert!(Text.contains("`alpha`"), "{Text}");

	assert!(
		Text.contains("`[\"one two\"]`"),
		"array substitution is code: {Text}"
	);

	assert!(
		Text.contains("`{\"k\":\"v w\"}`"),
		"object substitution is code: {Text}"
	);

	assert!(
		Text.contains("pre - -"),
		"missing and null fields become dash: {Text}"
	);

	assert!(Text.contains("plain note"), "prose stays plain: {Text}");
}

use std::path::Path;

use Projective::{
	File::Digest_Of::Fn as Digest_Of,
	Render::{
		Cell::Struct as Cell,
		Cell_Of::Fn as Cell_Of,
		Column::RenderColumn as Column,
		Family::Fn as Family,
		Plan::RenderPlanRow as Plan,
		Render::Fn as Render,
		Render_Cells::Fn as Render_Cells,
		Table::Fn as Table,
	},
};
use Tabular::Record::Descriptor::{
	Key_Mode::DescriptorKey_Mode as Key_Mode,
	RecordDescriptor as Descriptor,
};

use crate::Support::{
	BodyOf::Fn as Body_Of,
	NoConsistent::Fn as No_Consistent,
	NoEval::Fn as No_Eval,
	NoIDs::Fn as No_IDs,
	NoRows::Fn as No_Rows,
	ZeroCount::Fn as Zero_Count,
};
