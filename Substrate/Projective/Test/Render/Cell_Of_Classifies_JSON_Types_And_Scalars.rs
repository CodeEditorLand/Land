//! # Projective::Test::Render::Cell_Of_Classifies_JSON_Types_And_Scalars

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
	let Row = serde_json::json!({
		"Array":["a b"],
		"Object":{"k":"v w"},
		"Text":"two words",
		"Number":3,
		"Bool":true,
		"Null":null
	});

	match Cell_Of(&Row, "Array") {
		Cell::Code(Text) => assert_eq!(Text, "[\"a b\"]"),

		_ => panic!("array must be code"),
	}

	match Cell_Of(&Row, "Object") {
		Cell::Code(Text) => assert_eq!(Text, "{\"k\":\"v w\"}"),

		_ => panic!("object must be code"),
	}

	match Cell_Of(&Row, "Text") {
		Cell::Auto(Text) => assert_eq!(Text, "two words"),

		_ => panic!("text must be auto"),
	}

	match Cell_Of(&Row, "Number") {
		Cell::Auto(Text) => assert_eq!(Text, "3"),

		_ => panic!("number must be auto"),
	}

	match Cell_Of(&Row, "Bool") {
		Cell::Auto(Text) => assert_eq!(Text, "true"),

		_ => panic!("bool must be auto"),
	}

	match Cell_Of(&Row, "Null") {
		Cell::Auto(Text) => assert_eq!(Text, "-"),

		_ => panic!("null must be dash"),
	}

	match Cell_Of(&Row, "Missing") {
		Cell::Auto(Text) => assert_eq!(Text, "-"),

		_ => panic!("missing field must be dash"),
	}
}
