//! # Projective::Test::Render::Render_Cells_Types_JSON_Cells_And_Aligns_Numeric_Columns

use std::path::Path;
use Projective::File::Digest_Of::Fn as Digest_Of;
use Projective::Render::{
	Cell::Enum as Cell,
	Cell_Of::Fn as Cell_Of,
	Column::Struct as Column,
	Family::Fn as Family,
	Plan::Struct as Plan,
	Render::Fn as Render,
	Render_Cells::Fn as Render_Cells,
	Table::Fn as Table,
};
use Tabular::Record::Descriptor::{Key_Mode::Enum as Key_Mode, Struct as Descriptor};

use crate::Support::BodyOf::Fn as Body_Of;
use crate::Support::ZeroCount::Fn as Zero_Count;
use crate::Support::NoIds::Fn as No_Ids;
use crate::Support::NoRows::Fn as No_Rows;
use crate::Support::NoEval::Fn as No_Eval;
use crate::Support::NoConsistent::Fn as No_Consistent;

#[test]
fn Fn() {
	let Text = Render_Cells(
		"Probe",
		"Cells",
		"r1",
		&["JSON", "Text", "Empty", "Score"],
		&[
			vec![
				Cell::Code(String::from("[\"a b\"]")),
				Cell::Auto(String::from("two words")),
				Cell::Auto(String::new()),
				Cell::Auto(String::from("7")),
			],
			vec![
				Cell::Code(String::from("{\"k\": 1}")),
				Cell::Auto(String::from("identifier")),
				Cell::Auto(String::from("   ")),
				Cell::Auto(String::from("-")),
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

	let Lines:Vec<&str> = Body.lines().collect();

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
