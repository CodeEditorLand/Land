//! # Projective::Test::Render::Render_Cells_Types_JSON_Cells_And_Aligns_Numeric_Columns: render cells types JSON and text cells and aligns numeric columns

#[test]
fn Fn() {
	let Text = Render_Cells(
		"Probe",
		"Cells",
		"r1",
		&["JSON", "Text", "Empty", "Score"],
		&[
			vec![
				Cell::New(String::from("[\"a b\"]"), true),
				Cell::New(String::from("two words"), false),
				Cell::New(String::new(), false),
				Cell::New(String::from("7"), false),
			],
			vec![
				Cell::New(String::from("{\"k\": 1}"), true),
				Cell::New(String::from("identifier"), false),
				Cell::New(String::from("   "), false),
				Cell::New(String::from("-"), false),
			],
		],
	);

	let Body = Body_Of(&Text);

	assert!(Body.contains("`[\"a b\"]`"), "JSON array is inline code: {Body}");

	assert!(
		Body.contains("`{\"k\": 1}`"),
		"JSON object is inline code: {Body}"
	);

	assert!(Body.contains("two words"), "prose stays plain: {Body}");

	assert!(!Body.contains("`two words`"), "prose is not code: {Body}");

	assert!(Body.contains("`identifier`"), "bare identifier is code: {Body}");

	assert!(Body.contains("| - "), "empty cells become dash: {Body}");

	let Lines: Vec<&str> = Body.lines().collect();

	assert!(Lines.len() >= 4, "header, rule and two rows: {Body}");

	let JSON_Rule = Lines[1].split('|').nth(1).unwrap_or("");

	assert!(
		!JSON_Rule.contains(':'),
		"JSON column stays plain-aligned: {JSON_Rule}"
	);

	assert!(
		Lines[1].trim_end().ends_with("----: |"),
		"Score column is right-aligned: {}",
		Lines[1]
	);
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
