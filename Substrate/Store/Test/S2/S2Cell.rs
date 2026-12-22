//! # LibraryStore::Test::S2Cell: 16-hex keys, level/face/parent/token arithmetic and the store round-trip
//!
//! ## Contract
//!
//! - `S2::Cell::Defaults()` MUST return six level-0 face roots with empty
//!   `Parent`, each valid.
//! - `Spatial::Cell::Child(<Cell>, <Index>)` and
//!   `Spatial::Cell::Parse_Key(<Key>)` MUST compute level, face, parent and
//!   token; `Spatial::Cell::Key_Of(<Text>, <Level>)` MUST deterministically
//!   embed text at a level, and `Child` MUST refuse an index outside 0..3
//!   (mechanism: `Result`/`Option`).
//! - `Spatial::Cell::Contains(<Ancestor>, <Cell>)` and `Range`/`Range_Of` MUST
//!   select the subtree; `Cell_Of_Path(<Parts>)` MUST make each prefix the
//!   ancestor cell and MUST refuse a path exceeding the level limit (mechanism:
//!   `Result`).
//! - `S2::Cell::Validate` MUST refuse a wrong level, face, parent, token or
//!   stale digest (mechanism: `Result`).
//! - `S2::Cell::Write`/`Read` MUST round-trip the six defaults.
//!
//! ## Limits
//!
//! - Fixed keys and paths are used; exhaustive S2 geometry, Hilbert ordering
//!   and every invalid key shape are not covered.
//! - `Parse_Key` refusal is checked for non-hex and wrong-length text only.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::Path;

use LibraryStore::S2;

#[path = "../Support.rs"]
mod Support;

use Support::Scratch;

#[test]
fn The_Six_Face_Roots_Validate() {
	let Row = S2::Cell::Defaults();

	assert_eq!(Row.len(), 6, "one root per S2 face");

	for Each in &Row {
		assert!(
			S2::Cell::Validate(Path::new(""), Each).is_ok(),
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

	let ID =
		Spatial::Cell::Parse_Key(&Spatial::Cell::Key(Child)).expect("parses");

	assert_eq!(Spatial::Cell::Level(ID), 1);

	assert_eq!(Spatial::Cell::Face(ID), 0);

	assert_eq!(
		Spatial::Cell::Parent(ID).map(Spatial::Cell::Key),
		Some(Spatial::Cell::Key(Root))
	);

	assert_eq!(Spatial::Cell::Token(ID), "0c");

	let mut Each = S2::Cell::Type {
		Cell:Spatial::Cell::Key(ID),

		Digest:String::new(),

		Face:0,

		Family:String::from("S2Shape"),

		Kind:String::from("Shape"),

		Level:1,

		Parent:Spatial::Cell::Key(Root),

		Ref:String::from("Shape/1"),

		Token:String::from("0c"),
	};

	Each.Digest = S2::Cell::Digest_For(&Each);

	assert!(S2::Cell::Validate(Path::new(""), &Each).is_ok());
}

#[test]
fn Child_And_Key_Of_Embed_Text_At_A_Level() {
	let Root = 1u64 << 60;

	let Child = Spatial::Cell::Child(Root, 1).expect("root has children");

	assert_eq!(Spatial::Cell::Level(Child), 1);

	assert_eq!(Spatial::Cell::Parent(Child), Some(Root));

	assert!(Spatial::Cell::Child(Root, 4).is_err(), "index 4 is not a child");

	let Key = Spatial::Cell::Key_Of("RendererMain", 1);

	assert_eq!(Key.len(), 16);

	assert_eq!(
		Key,
		Spatial::Cell::Key_Of("RendererMain", 1),
		"the embedding is deterministic"
	);

	let ID = Spatial::Cell::Parse_Key(&Key).expect("key parses");

	assert_eq!(Spatial::Cell::Level(ID), 1);

	assert_eq!(Spatial::Cell::Face(ID), 0);

	let Deeper = Spatial::Cell::Key_Of("RendererMain", 4);

	assert_eq!(
		Spatial::Cell::Level(Spatial::Cell::Parse_Key(&Deeper).unwrap()),
		4
	);

	assert_ne!(Key, Deeper);

	let mut Each = S2::Cell::Defaults().remove(0);

	Each.Cell = Key;

	Each.Parent = Spatial::Cell::Key(Root);

	Each.Level = 1;

	Each.Token = Spatial::Cell::Token(ID);

	Each.Digest = S2::Cell::Digest_For(&Each);

	assert!(S2::Cell::Validate(Path::new(""), &Each).is_ok());
}

#[test]
fn Range_And_Contains_Select_A_Subtree() {
	let Root = 1u64 << 60;

	let Child = Spatial::Cell::Child(Root, 2).expect("root has children");

	let Grandchild =
		Spatial::Cell::Child(Child, 1).expect("child has children");

	assert!(Spatial::Cell::Contains(Root, Child));

	assert!(Spatial::Cell::Contains(Root, Grandchild));

	assert!(Spatial::Cell::Contains(Child, Grandchild));

	assert!(!Spatial::Cell::Contains(Child, Root));

	assert!(!Spatial::Cell::Contains(
		Child,
		Spatial::Cell::Child(Root, 1).unwrap()
	));

	let (Min, Max) = Spatial::Cell::Range(Child);

	let Child_Key = Spatial::Cell::Key(Child);

	let Grandchild_Key = Spatial::Cell::Key(Grandchild);

	assert!(
		Min.as_str() <= Child_Key.as_str()
			&& Child_Key.as_str() <= Max.as_str()
	);

	assert!(
		Min.as_str() <= Grandchild_Key.as_str()
			&& Grandchild_Key.as_str() <= Max.as_str(),
		"a descendant is inside the range"
	);

	let (Root_Min, Root_Max) = Spatial::Cell::Range(Root);

	assert_eq!(Root_Min, "0000000000000001");

	assert_eq!(Root_Max, "1fffffffffffffff");

	let (Text_Min, Text_Max) = Spatial::Cell::Range_Of("RendererMain", 1);

	assert!(Text_Min <= Text_Max);

	assert!(Text_Min <= Spatial::Cell::Key_Of("RendererMain", 1));
}

#[test]
fn Cell_Of_Path_Makes_A_Prefix_The_Ancestor_Cell() {
	let Module = Spatial::Cell::Cell_Of_Path(&["src/statusbar.ts"])
		.expect("one part fits");

	let Declaration =
		Spatial::Cell::Cell_Of_Path(&["src/statusbar.ts", "IStatusbar"])
			.expect("two parts fit");

	assert!(Spatial::Cell::Contains(Module, Declaration));

	assert_eq!(Spatial::Cell::Level(Module), Spatial::Cell::Part_Levels);

	assert_eq!(
		Spatial::Cell::Level(Declaration),
		Spatial::Cell::Part_Levels * 2
	);

	assert_eq!(
		Spatial::Cell::Key_Of_Path(&["src/statusbar.ts", "IStatusbar"])
			.unwrap(),
		Spatial::Cell::Key(Declaration)
	);

	let Too_Deep = vec!["p"; 8];

	assert!(
		Spatial::Cell::Cell_Of_Path(&Too_Deep).is_err(),
		"8 parts * 4 levels exceeds 30"
	);
}

#[test]
fn A_Key_That_Is_Not_16_Hex_Is_Refused() {
	assert!(Spatial::Cell::Parse_Key("xyz").is_err());

	assert!(Spatial::Cell::Parse_Key("000000000000000").is_err());
}

#[test]
fn A_Wrong_Level_Face_Parent_Token_Or_Digest_Is_Refused() {
	let mut Each = S2::Cell::Defaults().remove(0);

	Each.Level = 3;

	assert!(S2::Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Cell::Defaults().remove(0);

	Each.Face = 4;

	assert!(S2::Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Cell::Defaults().remove(0);

	Each.Parent = String::from("1000000000000000");

	assert!(S2::Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Cell::Defaults().remove(0);

	Each.Token = String::from("wrong");

	assert!(S2::Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Cell::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(S2::Cell::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Cells_Round_Trip_Through_The_Store() {
	let At = Scratch("s2-cell");

	S2::Cell::Write(&At, &S2::Cell::Defaults()).expect("writes cells");

	let Back = S2::Cell::Read(&At).expect("reads cells");

	assert_eq!(Back.len(), 6);

	assert_eq!(Back[0].Level, 0);

	let _ = std::fs::remove_file(&At);
}
