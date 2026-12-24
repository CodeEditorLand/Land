//! # Projective::Test::Render::Render_Escapes_Prose_Cells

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
	let Text = Render(
		"Probe",
		"Escape",
		"r1",
		&["Why"],
		&[
			vec![String::from("Element/<X>/ prefix")],
			vec![String::from("a * b ~ c \\ d")],
			vec![String::from("a | b")],
			vec![String::from("bare && entity &amp;")],
		],
	);

	assert!(
		Text.contains("Element/&lt;X>/ prefix"),
		"angle brackets become entities: {Text}"
	);

	assert!(
		Text.contains("a \\* b \\~ c \\\\ d"),
		"inline punctuation is escaped: {Text}"
	);

	assert!(Text.contains("a \\| b"), "table pipe is escaped: {Text}");

	assert!(
		Text.contains("bare && entity &amp;amp;"),
		"bare && stays readable while entities are neutralised: {Text}"
	);
}
