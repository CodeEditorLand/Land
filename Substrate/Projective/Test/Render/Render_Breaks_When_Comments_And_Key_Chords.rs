//! # Projective::Test::Render::Render_Breaks_When_Comments_And_Key_Chords: render breaks when cells contain comments and key chords, escaping pipes

#[test]
fn Fn() {
	let Text = Render(
		"Store",
		"Probe",
		"working-tree",
		&["When", "Key"],
		&[
			vec![
				String::from(
					"ContextKeyExpr.and(\n\t// note, with ( paren\n\tA,\n\tB\n)",
				),
				String::from(
					"KeyMod.CtrlCmd | KeyMod.Shift | KeyCode.LeftArrow",
				),
			],
			vec![String::from("negate()"), String::from("KeyA | KeyB")],
		],
	);

	assert!(
		Text.contains(
			"`ContextKeyExpr.and(`<br>&nbsp;&nbsp;&nbsp;&nbsp;`// note, with ( paren`<br>&nbsp;&nbsp;&nbsp;&nbsp;`A,`<br>&nbsp;&nbsp;&nbsp;&nbsp;`B`<br>`)`"
		),

		"When expression lines: {Text}"
	);

	assert!(
		Text.contains(
			"`KeyMod.CtrlCmd`<br>&nbsp;&nbsp;&nbsp;&nbsp;`\\| KeyMod.Shift`<br>&nbsp;&nbsp;&nbsp;&nbsp;`\\| KeyCode.LeftArrow`"
		),

		"Key chord lines: {Text}"
	);

	assert!(
		Text.contains("`negate()`"),
		"empty argument list stays inline: {Text}"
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
