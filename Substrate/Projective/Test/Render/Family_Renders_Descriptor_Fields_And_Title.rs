//! # Projective::Test::Render::Family_Renders_Descriptor_Fields_And_Title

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
	let Family_Descriptor = Descriptor {
		Name:"Probe",

		Schema:"Probe@1",

		Table:Tabular::Storage::Table::Structure::Record::Source::Const,

		Subject:"Test",

		Reads:&[],

		Message:"none",

		Title:"Probes",

		Projection:None,

		Visibility:"Public",

		Event:false,

		Field:&["Id", "Tags"],

		Check:"Probe_Consistent",

		Count:Zero_Count,

		IDs:No_Ids,

		Key_Mode:Key_Mode::Full,

		Rows:No_Rows,

		Eval:No_Eval,

		Consistent:No_Consistent,
	};

	let Rows = vec![serde_json::json!({"Id":"x","Tags":["a b"]})];

	let Text = Family("Probe", "r1", &Family_Descriptor, &Rows);

	assert!(Text.contains("# Probe - Probes"), "{Text}");

	assert!(Text.contains("| Id"), "{Text}");

	assert!(Text.contains("| Tags"), "{Text}");

	assert!(Text.contains("`x`"), "{Text}");

	assert!(Text.contains("`[\"a b\"]`"), "JSON field is code: {Text}");
}
