//! S2Cell: the 16-hex key, level/face/parent/token arithmetic and the store
//! round-trip.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::path::Path;

use Store::S2Cell;

mod Support;

use Support::Scratch;

#[test]
fn The_Six_Face_Roots_Validate() {
	let Rows = S2Cell::Defaults();

	assert_eq!(Rows.len(), 6, "one root per S2 face");

	for Each in &Rows {
		assert!(
			S2Cell::Validate(Path::new(""), Each).is_ok(),
			"root `{}` validates",
			Each.Cell
		);

		assert_eq!(Each.Level, 0);

		assert!(Each.Parent.is_empty());
	}
}

#[test]
fn A_Child_Cell_Computes_Its_Level_Parent_And_Token() {
	let Root = (1u64 << 60) | (0u64 << 61);

	let Child = Root - Root + 3 * (Root >> 2);

	let Id = S2Cell::Parse_Key(&S2Cell::Key(Child)).expect("parses");

	assert_eq!(S2Cell::Level(Id), 1);

	assert_eq!(S2Cell::Face(Id), 0);

	assert_eq!(
		S2Cell::Parent(Id).map(S2Cell::Key),
		Some(S2Cell::Key(Root))
	);

	assert_eq!(S2Cell::Token(Id), "c");

	let mut Each = S2Cell::Type {
		Cell:S2Cell::Key(Id),

		Parent:S2Cell::Key(Root),

		Level:1,

		Face:0,

		Token:String::from("c"),

		Kind:String::from("Shape"),

		Family:String::from("S2Shape"),

		Ref:String::from("Shape/1"),

		Digest:String::new(),
	};

	Each.Digest = S2Cell::Digest_For(&Each);

	assert!(S2Cell::Validate(Path::new(""), &Each).is_ok());
}

#[test]
fn A_Key_That_Is_Not_16_Hex_Is_Refused() {
	assert!(S2Cell::Parse_Key("xyz").is_err());

	assert!(S2Cell::Parse_Key("000000000000000").is_err());
}

#[test]
fn A_Wrong_Level_Face_Parent_Token_Or_Digest_Is_Refused() {
	let mut Each = S2Cell::Defaults().remove(0);

	Each.Level = 3;

	assert!(S2Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Cell::Defaults().remove(0);

	Each.Face = 4;

	assert!(S2Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Cell::Defaults().remove(0);

	Each.Parent = String::from("1000000000000000");

	assert!(S2Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Cell::Defaults().remove(0);

	Each.Token = String::from("wrong");

	assert!(S2Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Cell::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(S2Cell::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Cells_Round_Trip_Through_The_Store() {
	let At = Scratch("s2-cell");

	S2Cell::Write(&At, &S2Cell::Defaults()).expect("writes cells");

	let Back = S2Cell::Read(&At).expect("reads cells");

	assert_eq!(Back.len(), 6);

	assert_eq!(Back[0].Level, 0);

	let _ = std::fs::remove_file(&At);
}
