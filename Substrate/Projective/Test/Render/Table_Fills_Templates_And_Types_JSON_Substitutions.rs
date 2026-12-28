//! # Projective::Test::Render::Table_Fills_Templates_And_Types_JSON_Substitutions

#[test]
fn Fn() {

	let Columns = [
		Column { Header:"ID", Template:"{ID}" },

		Column { Header:"Evidence", Template:"{Evidence}" },

		Column { Header:"Note", Template:"pre {Missing} {Note}" },
	];

	let Plan = Plan {
		Element:"Store",

		Title:"Candidates",

		Destination:"",

		Selection:"",

		Columns:&Columns,
	};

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
		Cell::Enum as Cell,
		Cell_Of::Fn as Cell_Of,
		Column::Struct as Column,
		Family::Fn as Family,
		Plan::Struct as Plan,
		Render::Fn as Render,
		Render_Cells::Fn as Render_Cells,
		Table::Fn as Table,
	},
};

use Tabular::Record::Descriptor::{
	Key_Mode::Enum as Key_Mode,
	Struct as Descriptor,
};

use crate::Support::{
	BodyOf::Fn as Body_Of,
	NoConsistent::Fn as No_Consistent,
	NoEval::Fn as No_Eval,
	NoIDs::Fn as No_IDs,
	NoRows::Fn as No_Rows,
	ZeroCount::Fn as Zero_Count,
};
