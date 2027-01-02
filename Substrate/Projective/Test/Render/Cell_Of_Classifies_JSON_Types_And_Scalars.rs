//! # Projective::Test::Render::Cell_Of_Classifies_JSON_Types_And_Scalars: cell of classifies JSON types and scalars

#[test]
fn Fn() {
	let Row = serde_json::json!({
		"Array":["a b"],
		"Bool":true,
		"Null":null,
		"Number":3,
		"Object":{"k":"v w"},
		"Text":"two words"
	});

	let Array = Cell_Of(&Row, "Array");

	assert!(Array.Body.Is_Code);

	assert_eq!(Array.Body.Text, "[\"a b\"]");

	let Object = Cell_Of(&Row, "Object");

	assert!(Object.Body.Is_Code);

	assert_eq!(Object.Body.Text, "{\"k\":\"v w\"}");

	let Text = Cell_Of(&Row, "Text");

	assert!(!Text.Body.Is_Code);

	assert_eq!(Text.Body.Text, "two words");

	let Number = Cell_Of(&Row, "Number");

	assert!(!Number.Body.Is_Code);

	assert_eq!(Number.Body.Text, "3");

	let Bool = Cell_Of(&Row, "Bool");

	assert!(!Bool.Body.Is_Code);

	assert_eq!(Bool.Body.Text, "true");

	let Null = Cell_Of(&Row, "Null");

	assert!(!Null.Body.Is_Code);

	assert_eq!(Null.Body.Text, "-");

	let Missing = Cell_Of(&Row, "Missing");

	assert!(!Missing.Body.Is_Code);

	assert_eq!(Missing.Body.Text, "-");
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
