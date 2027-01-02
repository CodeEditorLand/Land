//! # Projective::Test::Render::Family_Renders_Descriptor_Fields_And_Title: family renders descriptor fields and title

#[test]
fn Fn() {
	let Type = Tabular::Record::Descriptor::Ontology::Build(
		Tabular::Record::Descriptor::Ontology::Inputs {
			Name: "Probe",

			Schema: "Probe@1",

			Table: "Source",

			Subject: "Test",

			Shard: "Foundation",

			Reads: &[],

			Message: "none",

			Title: "Probes",

			Projection: None,

			Visibility: "Public",

			Event: false,

			Field: &["ID", "Tags"],

			Check: "Probe_Consistent",

			Key_Mode: "Full",
		},
	);

	let Family_Descriptor = Descriptor::New(
		Type,
		Tabular::Storage::Table::Structure::Record::Source::Const,
		Tabular::Record::Descriptor::Hooks {
			Count: Zero_Count,

			IDs: No_IDs,

			Rows: No_Rows,

			Eval: No_Eval,

			Consistent: No_Consistent,
		},
	);

	let Rows = vec![serde_json::json!({"ID":"x","Tags":["a b"]})];

	let Text = Family("Probe", "r1", &Family_Descriptor, &Rows);

	assert!(Text.contains("# Probe - Probes"), "{Text}");

	assert!(Text.contains("| ID"), "{Text}");

	assert!(Text.contains("| Tags"), "{Text}");

	assert!(Text.contains("`x`"), "{Text}");

	assert!(Text.contains("`[\"a b\"]`"), "JSON field is code: {Text}");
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
use Tabular::Record::Descriptor::RecordDescriptor as Descriptor;

use crate::Support::{
	BodyOf::Fn as Body_Of,
	NoConsistent::Fn as No_Consistent,
	NoEval::Fn as No_Eval,
	NoIDs::Fn as No_IDs,
	NoRows::Fn as No_Rows,
	ZeroCount::Fn as Zero_Count,
};
