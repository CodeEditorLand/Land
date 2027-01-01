//! # Projective::Test::Render::Render_Emits_Deterministic_Header_And_Digest: rendered model contract
//!
//! ## Contract
//!
//! - Rendering is deterministic: the same model rows and revision render the
//!   same text.
//! - Every supplied row and cell appears in the rendered body, a revision
//!   change is reflected, and a body change changes the rendered projection
//!   (including its content digest). No exact whole-document snapshot is
//!   pinned.
//!
//! ## Limits
//!
//! - Pure render contract; no file write and no exact whole-document snapshot.

#[test]
fn Fn() {
	let Columns = ["ID", "Count", "Why"];

	let Rows = [
		vec![
			String::from("alpha"),
			String::from("3"),
			String::from("two words"),
		],
		vec![
			String::from("beta"),
			String::from("12"),
			String::from("plain text"),
		],
	];

	let Text = Render("Probe", "Items", "r1", &Columns, &Rows);

	assert_eq!(
		Text,
		Render("Probe", "Items", "r1", &Columns, &Rows),
		"rendering is deterministic"
	);

	assert!(!Text.is_empty());

	assert!(Text.contains("r1"), "revision is reflected");

	for Row in &Rows {
		for Cell in Row {
			assert!(
				Text.contains(Cell.as_str()),
				"cell {Cell} must be rendered"
			);
		}
	}

	let Changed = Render("Probe", "Items", "r2", &Columns, &Rows);

	assert_ne!(
		Text, Changed,
		"revision must be reflected in the rendered text"
	);

	assert!(Changed.contains("r2"));

	let Mutated_Rows = [
		vec![String::from("alpha"), String::from("3"), String::from("changed")],
		vec![
			String::from("beta"),
			String::from("12"),
			String::from("plain text"),
		],
	];

	let Mutated = Render("Probe", "Items", "r1", &Columns, &Mutated_Rows);

	assert_ne!(
		Text, Mutated,
		"body changes change the rendered projection and digest"
	);

	assert!(Mutated.contains("changed"));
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
